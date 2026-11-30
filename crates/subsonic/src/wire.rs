use std::time::Duration;

use music::{
    Album, ArtistRef, Encoding, Playlist, ReleaseType, SavedArtist, Track, UserProfile,
    iso_8601_to_epoch,
};
use opensubsonic::data::{AlbumId3, ArtistId3, Child, ItemDate, ItemGenre, RecordLabel};

pub fn track(song: Child, cover: Option<String>) -> Track {
    // read before the answer's fields are moved into the model below
    let encoding = song_encoding(&song);
    // only an OpenSubsonic server names the album's artists, so a plain one leaves this empty
    let (album_artist, _) = artists_of(
        None,
        None,
        song.album_artists.as_ref(),
        // a blank display name would hide the listed album artists
        song.display_album_artist
            .filter(|name| !name.trim().is_empty()),
    );
    let (artists, artist_refs) = artists_of(
        song.artist,
        song.artist_id,
        song.artists.as_ref(),
        song.display_artist,
    );
    Track {
        id: Some(song.id.clone()),
        name: song.title,
        playable: !song.is_video.unwrap_or(false),
        artists,
        artist_refs,
        album: song.album.unwrap_or_default(),
        album_artist,
        album_id: song.album_id.filter(|id| !id.is_empty()),
        cover,
        duration: Duration::from_secs(song.duration.unwrap_or(0).max(0) as u64),
        encoding,
        added_at: iso_8601_to_epoch(song.created.as_deref()),
        release_date: music::ReleaseDate::from_parts(song.year.unwrap_or_default(), 0, 0),
        playcount: song.play_count.map(|count| count as u64),
        explicit: song.explicit_status.as_deref() == Some("explicit"),
        track_number: song.track.unwrap_or(0).max(0) as u32,
        disc_number: song.disc_number.unwrap_or(1).max(1) as u32,
        genres: genres(song.genres.as_deref(), song.genre),
        tags: song.groupings.unwrap_or_default(),
        moods: song.moods.unwrap_or_default(),
        bpm: song.bpm.filter(|bpm| *bpm > 0).map(|bpm| bpm as f32),
        ..Track::default()
    }
}

/// The genres a song is filed under. An OpenSubsonic server lists each of them, and any other
/// server names one genre at most.
fn genres(listed: Option<&[ItemGenre]>, single: Option<String>) -> Vec<String> {
    let listed: Vec<String> = listed
        .unwrap_or_default()
        .iter()
        .map(|genre| genre.name.trim())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    if !listed.is_empty() {
        return listed;
    }

    single
        .map(|genre| genre.trim().to_owned())
        .filter(|genre| !genre.is_empty())
        .into_iter()
        .collect()
}

/// Reads the date of an OpenSubsonic release, falling back to the legacy year.
pub(super) fn release_date(date: Option<&ItemDate>, year: i32) -> Option<music::ReleaseDate> {
    date.and_then(|date| {
        music::ReleaseDate::from_parts(
            date.year.unwrap_or(year),
            date.month.unwrap_or_default(),
            date.day.unwrap_or_default(),
        )
    })
    .or_else(|| music::ReleaseDate::from_parts(year, 0, 0))
}

pub fn album(source: AlbumId3, cover: Option<String>, cover_large: Option<String>) -> Album {
    let (artists, artist_refs) = artists_of(
        source.artist,
        source.artist_id,
        source.artists.as_ref(),
        source.display_artist,
    );
    let year = source.year.unwrap_or(0);
    let label = labels(source.record_labels.as_deref());
    Album {
        id: source.id,
        name: source.name,
        artists,
        artist_refs,
        cover,
        cover_large,
        release_type: release_type(source.release_types.as_deref(), source.is_compilation),
        year,
        track_count: source.song_count.unwrap_or(0).max(0) as u32,
        release_date: release_date(source.release_date.as_ref(), year),
        label,
        copyrights: Vec::new(),
        added_at: iso_8601_to_epoch(source.created.as_deref()),
    }
}

/// The record labels an OpenSubsonic server lists for an album, joined into one credit. A
/// server without the extension lists none, which leaves the label empty.
pub fn labels(labels: Option<&[RecordLabel]>) -> String {
    labels
        .unwrap_or_default()
        .iter()
        .map(|label| label.name.trim())
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The kind of release an OpenSubsonic server lists for an album. A server without the extension
/// lists no types, which leaves every album an album unless it is flagged as a compilation.
pub fn release_type(types: Option<&[String]>, compilation: Option<bool>) -> ReleaseType {
    ReleaseType::from_musicbrainz(
        types.unwrap_or_default().iter().map(String::as_str),
        compilation.unwrap_or(false),
    )
}

pub fn playlist(
    id: &str,
    name: &str,
    owner: Option<&str>,
    public: bool,
    track_count: u32,
    cover: Option<String>,
    username: &str,
) -> Playlist {
    let owner = owner.unwrap_or_default().to_owned();
    Playlist {
        revision: None,
        id: id.to_owned(),
        name: name.to_owned(),
        owner: owner.clone(),
        owner_id: owner.clone(),
        owned: !owner.is_empty() && owner == username,
        collaborative: false,
        blend: false,
        public,
        cover,
        track_count,
        modified_at: None,
        read_only: false,
    }
}

pub fn saved_artist(source: &ArtistId3, cover: Option<String>) -> SavedArtist {
    SavedArtist {
        id: source.id.clone(),
        name: source.name.clone(),
        cover,
        added_at: None,
    }
}

pub fn profile(username: String) -> UserProfile {
    UserProfile {
        id: username.clone(),
        display_name: username,
        avatar: None,
    }
}

pub(crate) fn artists_of(
    artist: Option<String>,
    artist_id: Option<String>,
    many: Option<&Vec<ArtistId3>>,
    display: Option<String>,
) -> (String, Vec<ArtistRef>) {
    if let Some(list) = many.filter(|list| !list.is_empty()) {
        let refs = list
            .iter()
            .map(|item| ArtistRef {
                name: item.name.clone(),
                id: Some(item.id.clone()),
                channel: false,
            })
            .collect();
        return match display {
            Some(name) => (name, refs),
            None => {
                let joined = list
                    .iter()
                    .map(|item| item.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                (joined, refs)
            }
        };
    }
    let name = display.or(artist).unwrap_or_default();
    let id = artist_id.filter(|id| !id.is_empty());
    let refs = match (name.is_empty(), id) {
        (true, _) => Vec::new(),
        (false, id) => vec![ArtistRef {
            name: name.clone(),
            id,
            channel: false,
        }],
    };
    (name, refs)
}

/// How the file the server keeps is encoded, from its suffix and the figures an OpenSubsonic
/// server such as Navidrome records beside it. A plain Subsonic server names only the suffix
/// and a bit rate, so a lossless one without a bit depth or a rate is left unnamed rather
/// than guessed at. `None` when the answer says too little.
pub(crate) fn song_encoding(song: &Child) -> Option<Encoding> {
    // a bit rate the server never learned of, which some answers spell as zero
    let kbps = |kbps: Option<i32>| kbps.filter(|kbps| *kbps > 0).map(|kbps| kbps as u32);
    // what the stream is heard at: the server's own figure, or the size and the length a
    // plain answer carries instead
    let average = || {
        kbps(song.bit_rate).or_else(|| match (song.size, song.duration) {
            (Some(bytes), Some(seconds)) if bytes > 0 && seconds > 0 => {
                (bytes * 8 / seconds / 1000)
                    .try_into()
                    .ok()
                    .filter(|kbps: &u32| *kbps > 0)
            }
            _ => None,
        })
    };
    let depth = || song.bit_depth.and_then(|depth| u8::try_from(depth).ok());
    let rate = || song.sampling_rate.and_then(|rate| u32::try_from(rate).ok());
    match song.suffix.as_deref()?.to_ascii_lowercase().as_str() {
        "flac" => Some(Encoding::Flac {
            depth: depth(),
            rate: rate(),
            kbps: average(),
        }),
        "alac" => Some(Encoding::Alac { depth: depth()? }),
        "wav" | "aiff" => Some(Encoding::Pcm { depth: depth()? }),
        "mp3" => Some(Encoding::Mp3 { kbps: average()? }),
        "aac" => Some(Encoding::Aac { kbps: average()? }),
        "opus" => Some(Encoding::Opus { kbps: average()? }),
        "ogg" | "oga" => Some(Encoding::Vorbis { kbps: average()? }),
        // an mp4 container holds ALAC when a bit depth names it, and AAC otherwise
        "m4a" | "mp4" => match song.bit_depth {
            Some(_) => Some(Encoding::Alac { depth: depth()? }),
            None => Some(Encoding::Aac { kbps: average()? }),
        },
        _ => Some(Encoding::Other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(extra: serde_json::Value) -> Child {
        let mut value = serde_json::json!({
            "id": "1",
            "isDir": false,
            "title": "Blue Monday",
            "artist": "New Order, Arthur Baker",
        });
        value
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn an_opensubsonic_song_names_its_album_artist() {
        let shown = track(
            song(serde_json::json!({ "displayAlbumArtist": "New Order" })),
            None,
        );
        assert_eq!(shown.album_artist, "New Order");
        let listed = serde_json::json!({ "albumArtists": [{ "id": "a", "name": "New Order" }] });
        assert_eq!(track(song(listed), None).album_artist, "New Order");
        let blank = serde_json::json!({
            "displayAlbumArtist": " ",
            "albumArtists": [{ "id": "a", "name": "New Order" }],
        });
        assert_eq!(track(song(blank), None).album_artist, "New Order");
    }

    #[test]
    fn a_plain_subsonic_song_leaves_the_album_artist_empty() {
        let plain = track(song(serde_json::json!({})), None);
        assert_eq!(plain.album_artist, "");
        assert_eq!(plain.artists, "New Order, Arthur Baker");
    }
}
