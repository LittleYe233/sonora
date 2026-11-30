//! The JSON a Plex Media Server and plex.tv answer with. Plex describes artists, albums, tracks
//! and playlists with one shape, so one [`Item`] holds all four and each reader takes the
//! fields its kind has.

use std::str::FromStr;

use music::Encoding;
use serde::{Deserialize, Deserializer};

/// Every answer of a media server is one `MediaContainer`.
#[derive(Debug, Default, Deserialize)]
pub struct Envelope {
    #[serde(rename = "MediaContainer", default)]
    pub container: Container,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Container {
    /// How many items the whole listing has, which only a paged listing says.
    pub total_size: Option<usize>,
    pub size: Option<usize>,
    #[serde(rename = "Metadata")]
    pub metadata: Vec<Item>,
    #[serde(rename = "Directory")]
    pub directory: Vec<Directory>,
}

/// A library section, or one entry of a filter listing such as the genres.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Directory {
    pub key: String,
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
}

/// An artist, an album, a track or a playlist.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Item {
    pub rating_key: String,
    pub title: String,
    pub summary: Option<String>,
    pub thumb: Option<String>,
    /// The picture a playlist is drawn as.
    pub composite: Option<String>,
    pub parent_rating_key: Option<String>,
    pub parent_title: Option<String>,
    pub parent_thumb: Option<String>,
    pub grandparent_rating_key: Option<String>,
    pub grandparent_title: Option<String>,
    pub grandparent_thumb: Option<String>,
    /// The artist a track is credited to when that is not its album's artist.
    pub original_title: Option<String>,
    /// The track number of a track, or the position in the library of anything else.
    pub index: Option<u32>,
    /// The disc number of a track.
    pub parent_index: Option<u32>,
    /// Milliseconds.
    pub duration: Option<u64>,
    pub year: Option<i32>,
    pub added_at: Option<i64>,
    pub updated_at: Option<i64>,
    pub last_viewed_at: Option<i64>,
    pub leaf_count: Option<u32>,
    /// Whether a playlist is a smart one, which the server fills from rules and no track can be
    /// added to or taken from by hand.
    #[serde(deserialize_with = "flag")]
    pub smart: bool,
    #[serde(deserialize_with = "number")]
    pub user_rating: Option<f32>,
    pub view_count: Option<u64>,
    pub studio: Option<String>,
    pub originally_available_at: Option<String>,
    #[serde(rename = "playlistItemID")]
    pub playlist_item_id: Option<i64>,
    #[serde(rename = "Media")]
    pub media: Vec<Media>,
    #[serde(rename = "Format")]
    pub format: Vec<Tag>,
    /// The broad genres of an artist or an album.
    #[serde(rename = "Genre")]
    pub genre: Vec<Tag>,
    /// The narrower styles of an artist, such as metalcore, which say more about how it sounds.
    #[serde(rename = "Style")]
    pub style: Vec<Tag>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Tag {
    pub tag: String,
    /// What a filter on this tag names it by. A format has none.
    pub id: Option<u64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Media {
    /// The codec every part of this file plays, as `flac` or `mp3`, which the server repeats
    /// above its parts for readers that never open them.
    pub audio_codec: Option<String>,
    /// The average kilobits a second the file is heard at, as the server measured at its scan.
    pub bitrate: Option<u64>,
    /// The file's container, as `flac` or `mp4`, which for a bare `flac` file names the codec.
    pub container: Option<String>,
    #[serde(rename = "Part")]
    pub part: Vec<Part>,
}

/// One file of a track.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Part {
    /// Where the file is served from, on the server.
    pub key: String,
    /// The file's container, as `flac` or `mp4`, which for a bare `flac` file names the codec.
    pub container: Option<String>,
    #[serde(rename = "Stream")]
    pub stream: Vec<Stream>,
}

/// One stream of a file: the audio, or the lyrics that belong to it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stream {
    pub id: Option<u64>,
    /// 2 is audio and 4 is lyrics.
    pub stream_type: Option<u32>,
    /// The audio codec, as `flac` or `mp3`, which only an audio stream names.
    pub codec: Option<String>,
    /// `lrc` for timed lyrics, `txt` for plain ones.
    pub format: Option<String>,
    pub bit_depth: Option<u8>,
    /// Bits a second, a thousandth of which is the average kilobits a second.
    pub bit_rate: Option<u32>,
    pub sampling_rate: Option<u32>,
    #[serde(deserialize_with = "number")]
    pub loudness: Option<f32>,
    #[serde(deserialize_with = "number")]
    pub gain: Option<f32>,
    #[serde(deserialize_with = "number")]
    pub peak: Option<f32>,
    #[serde(deserialize_with = "number")]
    pub album_gain: Option<f32>,
    #[serde(deserialize_with = "number")]
    pub album_peak: Option<f32>,
}

/// What `plex.tv` hands out for a sign-in that is waiting for the user.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pin {
    pub id: u64,
    pub code: String,
    /// Set once the user has approved the pin.
    pub auth_token: Option<String>,
}

/// A server or a player of the account.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Resource {
    pub name: String,
    /// What the device is, comma separated, `server` among them for a media server.
    pub provides: String,
    pub client_identifier: String,
    /// The token that opens this one server, which a shared server has apart from the account.
    pub access_token: Option<String>,
    pub owned: bool,
    pub source_title: Option<String>,
    pub connections: Vec<Connection>,
}

/// One address a server can be reached at.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Connection {
    pub uri: String,
    pub local: bool,
    pub relay: bool,
    #[serde(rename = "IPv6")]
    pub ipv6: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Account {
    pub id: u64,
    pub username: String,
    pub title: String,
    pub thumb: Option<String>,
}

/// A number that Plex sometimes writes as a string, as it does for stream measurements. The
/// type it becomes is the field's own: `f32` for the loudness figures, integers for the rest.
fn number<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(match value {
        Some(serde_json::Value::Number(number)) => number.to_string().parse().ok(),
        Some(serde_json::Value::String(text)) => text.trim().parse().ok(),
        _ => None,
    })
}

/// A flag that Plex writes as a boolean in some answers and as `0` or `1` in others.
fn flag<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(match value {
        Some(serde_json::Value::Bool(flag)) => flag,
        Some(serde_json::Value::Number(number)) => number.as_i64().is_some_and(|n| n != 0),
        Some(serde_json::Value::String(text)) => matches!(text.trim(), "1" | "true"),
        _ => false,
    })
}

/// The encoding a track's first media answer names, its audio stream's figures included. Plex
/// spells the codec at three levels: the stream's own is the one the figures belong to, the
/// media repeats it above the parts, and a part's bare container, for a `flac` or an `mp3`
/// file, names the codec just as well. `None` only when nothing named either.
pub(crate) fn encoding(media: &[Media]) -> Option<Encoding> {
    let media = media.first()?;
    // The audio stream is stream type 2; another stream that names a codec, such as a second
    // audio one the server lists beside it, still beats the container alone.
    let stream = media.part.iter().find_map(|part| {
        let audio = part
            .stream
            .iter()
            .find(|stream| stream.stream_type == Some(2))
            .filter(|stream| stream.codec.is_some());
        audio.or_else(|| part.stream.iter().find(|stream| stream.codec.is_some()))
    });
    let depth = stream.and_then(|stream| stream.bit_depth);
    let rate = stream.and_then(|stream| stream.sampling_rate);
    // The stream's bit rate counts bits a second and the media's kilobits a second, and the
    // average counts only above zero, since zero means nobody measured it.
    let kbps = stream
        .and_then(|stream| stream.bit_rate)
        .map(|rate| rate / 1000)
        .or_else(|| u32::try_from(media.bitrate.unwrap_or(0)).ok())
        .filter(|kbps| *kbps > 0);
    let codec = stream
        .and_then(|stream| stream.codec.as_deref())
        .or(media.audio_codec.as_deref())
        .or_else(|| {
            media
                .part
                .first()
                .and_then(|part| part.container.as_deref())
        })?
        .to_ascii_lowercase();
    Some(match codec.as_str() {
        "flac" => Encoding::Flac { depth, rate, kbps },
        "alac" => Encoding::Alac {
            depth: depth.unwrap_or(16),
        },
        codec if codec.starts_with("pcm") => Encoding::Pcm {
            depth: depth.unwrap_or(16),
        },
        "aac" => Encoding::Aac {
            kbps: kbps.unwrap_or(0),
        },
        "vorbis" => Encoding::Vorbis {
            kbps: kbps.unwrap_or(0),
        },
        "mp3" => Encoding::Mp3 {
            kbps: kbps.unwrap_or(0),
        },
        "opus" => Encoding::Opus {
            kbps: kbps.unwrap_or(0),
        },
        _ => Encoding::Other,
    })
}
