//! What the app keeps about how tracks are encoded, keyed by track id and kept in the state
//! database, so a list and the Now playing page name a track the moment it shows rather than
//! when its stream opens. Only the sources whose listings cannot carry the facts land here:
//! the rest name the encoding themselves, and a fill never overwrites what a provider said.

use std::collections::{HashMap, HashSet};

use gpui::Context;
use music::{Encoding, Track};
use rusqlite::params;

use crate::Io;

/// How many ids one read asks for, which keeps the placeholders of the `IN` clause well under
/// the few hundred sqlite answers to.
const PAGE: usize = 256;

/// The encoding facts of every track whose source cannot name them in its listings, read back
/// from the database on demand and kept in memory for the session.
pub struct Encodings {
    database: storage::Database,
    /// Everything the database held and this session learned, keyed by track id.
    known: HashMap<String, Encoding>,
    /// The ids on their way from the database, so a list asking twice for one page asks once.
    asking: HashSet<String>,
    /// The ids the database had nothing for this session, which asking again would not help.
    looked: HashSet<String>,
}

impl Encodings {
    pub fn new(database: storage::Database) -> Self {
        Self {
            database,
            known: HashMap::new(),
            asking: HashSet::new(),
            looked: HashSet::new(),
        }
    }

    /// What the cache holds for `id`, without reaching for the database.
    pub fn encoding_of(&self, id: &str) -> Option<Encoding> {
        self.known.get(id).copied()
    }

    /// Names every track the cache knows, answering with whether anything changed. A track its
    /// source already named is left alone: the provider's own answer outranks the cache.
    pub fn fill(&self, tracks: &mut [Track]) -> bool {
        let mut changed = false;
        for track in tracks {
            changed |= self.fill_track(track);
        }
        changed
    }

    /// Names one track the cache knows, answering with whether anything changed.
    pub fn fill_track(&self, track: &mut Track) -> bool {
        let known = track
            .id
            .as_deref()
            .and_then(|id| self.known.get(id))
            .copied();
        match (track.encoding, known) {
            (None, Some(encoding)) => {
                track.encoding = Some(encoding);
                true
            }
            _ => false,
        }
    }

    /// Keeps what an engine learned about `id` on `provider`. The sources whose listings
    /// carry the facts themselves keep out — a server's own answer is the truth about its
    /// file, and what its engine played may be the transcode of it — and so do the ones
    /// Sonora does not name at all. The write runs behind the sound, so nothing waits on it.
    pub fn learn(
        &mut self,
        id: Option<&str>,
        encoding: Option<Encoding>,
        provider: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = id else {
            return;
        };
        let Some(encoding) = encoding else {
            return;
        };
        if !caches(provider) {
            return;
        }
        self.known.insert(id.to_owned(), encoding);
        let row = (id.to_owned(), serde_json::to_string(&encoding));
        let database = self.database.clone();
        Io::global(cx).spawn_blocking(move || {
            let Ok(encoding) = row.1 else {
                return;
            };
            let kept = database.open().and_then(|connection| {
                connection
                    .execute(
                        "INSERT INTO track_encodings (track_id, encoding) VALUES (?1, ?2)
                         ON CONFLICT(track_id) DO UPDATE SET encoding = excluded.encoding",
                        params![row.0, encoding],
                    )
                    .map_err(Into::into)
                    .map(|_| ())
            });
            if let Err(error) = kept {
                log::warn!("encodings: cannot keep the fact: {error:#}");
            }
        });
        cx.notify();
    }

    /// Asks the database for every id the cache does not hold yet, so a list that just landed
    /// can name its rows the moment the answer comes back. An id the database knows nothing
    /// of is asked for once and then left alone until it is learned the hard way.
    pub fn ask(&mut self, ids: impl Iterator<Item = String>, cx: &mut Context<Self>) {
        let missing: Vec<String> = ids
            .filter(|id| !self.known.contains_key(id))
            .filter(|id| !self.asking.contains(id) && !self.looked.contains(id))
            .collect();
        if missing.is_empty() {
            return;
        }
        self.asking.extend(missing.iter().cloned());
        let database = self.database.clone();
        let io = Io::global(cx);
        cx.spawn(async move |this, cx| {
            // The blocking read runs on the tokio runtime's own blocking threads, which
            // `spawn_blocking` provides; a blocking call made here on the app's thread would
            // find no reactor and bring the app down.
            let read = io
                .spawn_blocking(move || {
                    let mut known = HashMap::new();
                    let Ok(connection) = database.open() else {
                        return known;
                    };
                    for page in missing.chunks(PAGE) {
                        let placeholders = vec!["?"; page.len()].join(", ");
                        let Ok(mut statement) = connection.prepare(&format!(
                            "SELECT track_id, encoding FROM track_encodings WHERE track_id IN ({placeholders})"
                        )) else {
                            continue;
                        };
                        let rows = statement
                            .query_map(rusqlite::params_from_iter(page.iter()), |row| {
                                let id: String = row.get(0)?;
                                let encoding: String = row.get(1)?;
                                Ok((id, encoding))
                            });
                        let Ok(rows) = rows else {
                            continue;
                        };
                        for row in rows.flatten() {
                            if let Ok(encoding) = serde_json::from_str(&row.1) {
                                known.insert(row.0, encoding);
                            }
                        }
                    }
                    known
                })
                .await
                .unwrap_or_default();
            this.update(cx, |this, cx| {
                for id in this.asking.drain() {
                    match read.get(&id) {
                        Some(encoding) => {
                            this.known.insert(id, *encoding);
                        }
                        // Nothing in the database; remember that, so the same page asks once.
                        None => {
                            this.looked.insert(id);
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Asks the database for every id these tracks carry that the cache does not hold yet.
    pub fn ask_tracks<'a>(
        &mut self,
        tracks: impl IntoIterator<Item = &'a Track>,
        cx: &mut Context<Self>,
    ) {
        self.ask(tracks.into_iter().filter_map(|track| track.id.clone()), cx);
    }

    /// Forgets what the session learned, which is how a sign-out keeps one account's facts
    /// from naming another's rows. The database keeps its table: the facts are device-local
    /// and survive a restart.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        let changed = !self.known.is_empty() || !self.asking.is_empty() || !self.looked.is_empty();
        self.known.clear();
        self.asking.clear();
        self.looked.clear();
        if changed {
            cx.notify();
        }
    }
}

/// Whether facts learned on `provider` are worth keeping. Subsonic, Jellyfin and Plex answer
/// their listings with the encoding themselves — a server that keeps the file names it for
/// certain, while what an engine played may be a transcode of it — so their facts come from
/// the lists alone. YouTube and Deezer name no encoding anywhere, and a local file's own tags
/// persist with its scan.
fn caches(provider: Option<&'static str>) -> bool {
    match provider {
        Some("Subsonic" | "Jellyfin" | "Plex" | "YouTube Music" | "Deezer" | "Local Files") => {
            false
        }
        Some(_) => true,
        None => false,
    }
}
