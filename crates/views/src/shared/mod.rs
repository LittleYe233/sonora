pub(crate) mod about;
pub(crate) mod adaptive;
pub(crate) mod album_grid;
pub(crate) mod ambient;
pub(crate) mod animation;
pub(crate) mod blend;
pub(crate) mod cards;
pub(crate) mod cells;
pub(crate) mod confirm;
pub(crate) mod cover_viewer;
pub(crate) mod device_code;
pub(crate) mod device_menu;
pub(crate) mod equalizer;
pub(crate) mod hero;
pub(crate) mod local;
pub(crate) mod menus;
pub(crate) mod nav;
pub(crate) mod now_playing;
pub(crate) mod page;
pub(crate) mod part;
pub(crate) mod picks;
pub(crate) mod pins;
pub(crate) mod playlist_editor;
pub(crate) mod popups;
pub(crate) mod powerbar;
pub(crate) mod shelves;
pub(crate) mod smart_playlist;
pub(crate) mod soloist;
pub(crate) mod steps;
pub(crate) mod tag_editor;
pub(crate) mod text;
pub(crate) mod theme_miniature;
pub(crate) mod track_card;
pub(crate) mod tracks;
pub(crate) mod transport;
pub(crate) mod trouble;
pub(crate) mod visualizer;
pub(crate) mod volume;
pub(crate) mod widevine;

pub(crate) use ui::effects;

/// The brand colours of the providers' marks.
const SPOTIFY: u32 = 0x1ed760;
const YOUTUBE: u32 = 0xff0033;
const DEEZER: u32 = 0xa238ff;
const APPLE: u32 = 0xfa2d48;
const SUBSONIC: u32 = 0xffa31a;
const JELLYFIN: u32 = 0x00a4dc;
const PLEX: u32 = 0xe5a00d;
/// The brand colours of the scrobbling services' marks. ListenBrainz's mark is navy and orange
/// and Libre.fm's orange with a red dot, so each takes the colour that holds on a dark page.
const LASTFM: u32 = 0xd51007;
const LIBREFM: u32 = 0xf57900;
const LISTENBRAINZ: u32 = 0xeb743b;
const MALOJA: u32 = 0xdec329;
const TEALFM: u32 = 0x14b8a6;
/// How much of the foreground text keeps where the theme would grey it over the ambient field.
/// The theme's grey is about that share of white over the page colour.
const QUIET: f32 = 0.56;

/// The mark of the provider an account slug belongs to, whichever of its accounts it is.
pub(crate) fn provider_logo(slug: &str) -> &'static str {
    match music::credentials::kind(slug) {
        "spotify" => "icons/spotify.svg",
        "youtube" => "icons/youtubemusic.svg",
        "subsonic" => "icons/subsonic.svg",
        "plex" => "icons/plex.svg",
        "deezer" => "icons/deezer.svg",
        "apple" => "icons/applemusic.svg",
        "tidal" => "icons/tidal.svg",
        "jellyfin" => "icons/jellyfin.svg",
        _ => "icons/music.svg",
    }
}

/// What tells an account apart from its provider's other accounts in a list, numbered when
/// another account of the provider goes by the same label. Never the server's address.
pub(crate) fn account_label(info: &state::ProviderInfo) -> Option<gpui::SharedString> {
    let label = info.label.as_ref()?;
    Some(match info.number {
        Some(number) => i18n::t!("account-label-numbered", label = label, number = number),
        None => gpui::SharedString::from(label.clone()),
    })
}

/// The mark of the scrobbling service `id`, as `assets/icons/common/LICENSE` credits them.
pub(crate) fn scrobbler_logo(id: &str) -> &'static str {
    match id {
        "lastfm" => "icons/lastfm.svg",
        "librefm" => "icons/librefm.svg",
        "listenbrainz" => "icons/listenbrainz.svg",
        "maloja" => "icons/maloja.svg",
        "tealfm" => "icons/tealfm.svg",
        _ => "icons/music.svg",
    }
}

/// The brand colour of the scrobbling service `id`'s mark, or the accent for a service
/// without one.
pub(crate) fn scrobbler_brand(id: &str, cx: &gpui::App) -> gpui::Hsla {
    match id {
        "lastfm" => gpui::rgb(LASTFM).into(),
        "librefm" => gpui::rgb(LIBREFM).into(),
        "listenbrainz" => gpui::rgb(LISTENBRAINZ).into(),
        "maloja" => gpui::rgb(MALOJA).into(),
        "tealfm" => gpui::rgb(TEALFM).into(),
        _ => ui::ActiveTheme::theme(cx).primary,
    }
}

/// The brand colour of the provider `slug`'s mark. Tidal's mark is plain black or white, so it
/// takes the foreground, as does any provider without a colour of its own.
pub(crate) fn provider_brand(slug: &str, cx: &gpui::App) -> gpui::Hsla {
    match music::credentials::kind(slug) {
        "spotify" => gpui::rgb(SPOTIFY).into(),
        "youtube" => gpui::rgb(YOUTUBE).into(),
        "deezer" => gpui::rgb(DEEZER).into(),
        "apple" => gpui::rgb(APPLE).into(),
        "subsonic" => gpui::rgb(SUBSONIC).into(),
        "jellyfin" => gpui::rgb(JELLYFIN).into(),
        "plex" => gpui::rgb(PLEX).into(),
        _ => ui::ActiveTheme::theme(cx).foreground,
    }
}

/// The foreground at `QUIET`, in place of the theme's grey for text over the ambient field:
/// unsung lyrics, quieter lanes and the artist line. A flat grey stands apart from the colours
/// behind it, while translucent light takes them on.
pub(crate) fn quiet(theme: &ui::Theme) -> gpui::Hsla {
    theme.foreground.opacity(QUIET)
}

/// How a list names the format of a track, from what its own metadata carried: "FLAC 998k" or
/// "FLAC 24-bit 96 kHz", or the quality tier a streaming service named, "Hi-Res Lossless". A
/// codec whose figures the metadata left out stands by its name alone. `None` while nothing
/// says how the track is encoded.
pub(crate) fn track_format_list(encoding: Option<music::Encoding>) -> Option<gpui::SharedString> {
    named_encoding(encoding, true)
}

/// How the Now playing page names the sound of a track: "FLAC · 998 kbps" or
/// "FLAC · 24-bit · 96 kHz". `None` while nothing says how the track is encoded.
pub(crate) fn track_format(encoding: Option<music::Encoding>) -> Option<gpui::SharedString> {
    named_encoding(encoding, false)
}

/// The two share one spelling. `compact` — a list column — shortens the bit rate to its
/// figure and parts the pieces with a single space; the Now playing line spells "kbps" and
/// keeps the dots its Fluent keys carry.
fn named_encoding(encoding: Option<music::Encoding>, compact: bool) -> Option<gpui::SharedString> {
    let khz = |rate_hz: u32| match rate_hz % 1000 {
        0 => (rate_hz / 1000).to_string(),
        _ => format!("{:.1}", f64::from(rate_hz) / 1000.),
    };
    let whole = |format: &str, quality: String| match compact {
        true => Some(gpui::SharedString::from(format!("{format} {quality}"))),
        false => Some(i18n::t!(
            "fullscreen-quality",
            format = format,
            quality = quality
        )),
    };
    let lossy = |format: &str, kbps: u32| {
        let quality = match compact {
            true => format!("{kbps}k"),
            false => i18n::t!("unit-kbps", value = i64::from(kbps)).to_string(),
        };
        whole(format, quality)
    };
    let lossless = |format: &str, depth: u8, rate: u32| {
        // the localized figures, read as they are but for the dot a column leaves out
        let quality = match compact {
            true => i18n::t!(
                "fullscreen-quality-lossless",
                depth = i64::from(depth),
                rate = i18n::t!("unit-khz", value = khz(rate)).to_string()
            )
            .to_string()
            .replace(" · ", " "),
            false => i18n::t!(
                "fullscreen-quality-lossless",
                depth = i64::from(depth),
                rate = i18n::t!("unit-khz", value = khz(rate)).to_string()
            )
            .to_string(),
        };
        whole(format, quality)
    };
    match encoding {
        Some(music::Encoding::Flac {
            kbps: Some(kbps), ..
        }) => lossy("FLAC", kbps),
        Some(music::Encoding::Flac { depth, rate, .. }) => match (depth, rate) {
            (Some(depth), Some(rate)) => lossless("FLAC", depth, rate),
            _ => Some("FLAC".into()),
        },
        Some(music::Encoding::Alac { .. }) => Some(i18n::t!("signal-path-codec-alac")),
        Some(music::Encoding::Pcm { .. }) => Some(i18n::t!("signal-path-codec-pcm")),
        Some(music::Encoding::Aac { kbps }) => lossy("AAC", kbps),
        Some(music::Encoding::Vorbis { kbps }) => lossy("Ogg Vorbis", kbps),
        Some(music::Encoding::Mp3 { kbps }) => lossy("MP3", kbps),
        Some(music::Encoding::Opus { kbps }) => lossy("Opus", kbps),
        Some(music::Encoding::Tier(tier)) => Some(tier_label(tier)),
        // a codec no server named beyond "something else" still says so
        Some(music::Encoding::Other) => Some(i18n::t!("signal-path-codec-other")),
        None => None,
    }
}

/// How a quality tier a streaming service names reads in this locale, "Hi-Res Lossless" or
/// "Dolby Atmos". The keys spell the tiers the way [`music::Tier::id`] does.
pub(crate) fn tier_label(tier: music::Tier) -> gpui::SharedString {
    i18n::lookup(&format!("format-tier-{}", tier.id()), None)
}
