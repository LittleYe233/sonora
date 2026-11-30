//! A few sample lines of lyrics drawn by the lyrics sheet's own renderer the way Now playing
//! draws them, held still in the middle of a karaoke line so every lyrics setting shows the
//! moment it changes. The line being sung is in Japanese, so romanization has something to add.

use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{Context, Div, Pixels, Render, Window, div};
use music::{LaneRole, LyricsLane, LyricsLine, LyricsWord, RomanizedText, WritingSystem};
use state::{RomanizationScripts, Sonora};
use ui::{ActiveTheme as _, Theme};

use super::Stage;
use crate::chrome::{VerseLook, verse, verse_gap, verse_sizes};
use crate::screens::settings::Layout;
use crate::shared::ambient::Landed;

/// How tall the preview stands for its width.
const ASPECT: f32 = 0.4;
/// How many lines show either side of the one being sung.
const AROUND: usize = 2;
/// How far down the preview the line being sung starts, as a share of its height.
const ANCHOR: f32 = 0.36;
/// The haze curve of the sheet, from a line's distance to the one being sung.
const HAZE: f32 = 0.45;
/// How long the sample's sung line takes, and how far into it the preview stands.
const SUNG: Duration = Duration::from_millis(3200);
const STILL: f32 = 0.55;
/// How far the sheet fades in from its top and bottom edges, in verse sizes, as the panel does.
const VERSE_FADE: f32 = 1.25;
/// How far apart the sample's lines start, and which of them is being sung.
const SPACING: Duration = Duration::from_secs(4);
const SUNG_LINE: usize = 2;
/// The sample's lines by their Fluent keys, and the one in Japanese with its romanization.
const SAMPLE: [&str; 5] = [
    "settings-lyrics-sample-first",
    "settings-lyrics-sample-second",
    "settings-lyrics-sample-japanese",
    "settings-lyrics-sample-fourth",
    "settings-lyrics-sample-fifth",
];
const ROMANIZED: &str = "settings-lyrics-sample-romanized";
/// What the sung line means in another language, shown when translations are on.
const TRANSLATION: &str = "settings-lyrics-sample-translation";

/// The Lyrics page's preview: the sample lines as Now playing draws them at its text size, over
/// the ambient field while that is on. It never moves, and the field drifting under it draws only
/// the preview and the page around it.
pub(in crate::screens::settings) struct LyricsPreview {
    stage: Rc<Stage>,
}

/// The lyrics settings the preview follows.
#[derive(Clone, Copy)]
struct Look {
    karaoke: bool,
    blur: bool,
    scripts: Option<RomanizationScripts>,
    translations: bool,
}

impl LyricsPreview {
    pub(in crate::screens::settings) fn new(stage: Rc<Stage>, cx: &mut Context<Self>) -> Self {
        // over the field the lines wear the colours sampled off the cover, so they redraw once
        // those land
        cx.subscribe(&stage.ambient, |_, _, _: &Landed, cx| cx.notify())
            .detach();
        Self { stage }
    }
}

impl Render for LyricsPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = Layout::of(window, cx);
        let height = (layout.width * ASPECT).round();
        let settings = Sonora::global(cx).settings.clone();
        let field = settings.read(cx).ambient().then(|| {
            let cover = self.stage.playing_or_picked(cx).large_cover(cx);
            self.stage.ambient(cover, cx)
        });
        // over the field the lines wear what fullscreen would, not the theme around them
        let theme = match &field {
            Some(field) => field.read(cx).theme(cx),
            None => *cx.theme(),
        };

        let settings = settings.read(cx);
        let look = Look {
            karaoke: settings.karaoke_lyrics(),
            blur: settings.blur_lyrics(),
            scripts: settings
                .romanized_lyrics()
                .then(|| settings.romanization_scripts()),
            translations: settings.translated_lyrics(),
        };
        let sizes = verse_sizes(false, settings.fullscreen_lyrics_scale(), &theme);
        let on = settings.lyrics_enabled();
        let sheet = div()
            .relative()
            .w_full()
            .h(height)
            .bg(theme.background)
            .children(field)
            .child(lines(
                look,
                sizes,
                height,
                layout.width - theme.metrics.inset * 2.,
                window,
                &theme,
            ))
            .when(!on, |sheet| sheet.opacity(super::DIMMED));

        super::framed(sheet, cx)
    }
}

/// Everything the sample verses draw with besides their index: the sample lines, the settings
/// they follow, the sizes and moment they stand at, and the width they wrap against.
struct Sample<'a> {
    lines: Vec<LyricsLine>,
    look: Look,
    sizes: (Pixels, Pixels),
    position: Duration,
    frame: Pixels,
    theme: &'a Theme,
}

/// The sample lines around the one being sung, drawn the way the sheet draws them at the verse
/// and lane sizes in `sizes`, over the whole of a parent `height` tall, wrapping against `frame`.
/// The one being sung starts at `ANCHOR` of the height whatever the sizes, so a large text size
/// never pushes it out of view.
fn lines(
    look: Look,
    sizes: (Pixels, Pixels),
    height: Pixels,
    frame: Pixels,
    window: &mut Window,
    theme: &Theme,
) -> Div {
    let lines = sample();
    let (size, _) = sizes;
    let gap = verse_gap(size);
    let position = lines[SUNG_LINE].start + SUNG.mul_f32(STILL);
    let sample = &Sample {
        lines,
        look,
        sizes,
        position,
        frame,
        theme,
    };
    let above: Vec<_> = (SUNG_LINE - AROUND..SUNG_LINE)
        .map(|index| verse_row(index, sample, window))
        .collect();
    let below: Vec<_> = (SUNG_LINE..sample.lines.len())
        .map(|index| verse_row(index, sample, window))
        .collect();
    let fade = size * VERSE_FADE;
    let anchor = height * ANCHOR;

    div()
        .absolute()
        .inset_0()
        .when(ui::effects(), |this| this.fade_edges(fade, fade))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(height - anchor)
                .pb(gap)
                .px(theme.metrics.inset)
                .flex()
                .flex_col()
                .gap(gap)
                .children(above),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(anchor)
                .px(theme.metrics.inset)
                .flex()
                .flex_col()
                .gap(gap)
                .children(below),
        )
}

/// One sample verse drawn the way the sheet draws it, the ones before the sung line over and the
/// ones after it ahead.
fn verse_row(index: usize, sample: &Sample, window: &mut Window) -> Div {
    let (size, lane) = sample.sizes;
    let sung = index == SUNG_LINE;
    let distance = index.abs_diff(SUNG_LINE) as f32;
    let haze = match sample.look.blur && !sung {
        true => (distance / AROUND as f32).min(1.).powf(HAZE),
        false => 0.,
    };
    verse(
        &sample.lines[index],
        VerseLook {
            active: sung,
            size,
            lane,
            karaoke: sample.look.karaoke,
            scripts: sample.look.scripts,
            translations: sample.look.translations,
            haze,
        },
        sample.position,
        sample.frame,
        window,
        sample.theme,
    )
}

/// The sample lines, timed so the third is being sung and the ones before it are over. The sung
/// line carries a romanization and a translation, so both settings show what they add.
fn sample() -> Vec<LyricsLine> {
    SAMPLE
        .iter()
        .enumerate()
        .map(|(index, key)| {
            let text = i18n::lookup(key, None).to_string();
            let start = SPACING * index as u32;
            let romanized = (index == SUNG_LINE).then(|| RomanizedText {
                text: i18n::lookup(ROMANIZED, None).to_string(),
                writing_system: WritingSystem::Japanese,
            });
            let secondary = (index == SUNG_LINE)
                .then(|| {
                    let text = i18n::lookup(TRANSLATION, None).to_string();
                    (!text.is_empty()).then_some(LyricsLane {
                        start,
                        end: Some(start + SUNG),
                        text,
                        romanized: None,
                        words: None,
                        role: LaneRole::Translation,
                    })
                })
                .flatten()
                .map_or_else(Vec::new, |translation| vec![translation]);
            LyricsLine {
                start,
                end: Some(start + SUNG),
                words: Some(timed(&text, start)),
                text,
                romanized,
                secondary,
                ..Default::default()
            }
        })
        .collect()
}

/// Splits a line into words sung one after another across `SUNG`, by its spaces where it has
/// them and letter by letter where it has none, each word taking time for its length.
fn timed(text: &str, start: Duration) -> Vec<LyricsWord> {
    let words: Vec<String> = match text.contains(char::is_whitespace) {
        true => text.split_whitespace().map(str::to_owned).collect(),
        false => text.chars().map(String::from).collect(),
    };
    let letters = words
        .iter()
        .map(|word| word.chars().count())
        .sum::<usize>()
        .max(1);
    let mut at = start;
    words
        .into_iter()
        .map(|word| {
            let length = SUNG.mul_f32(word.chars().count() as f32 / letters as f32);
            let timed = LyricsWord {
                start: at,
                end: at + length,
                text: word,
            };
            at += length;
            timed
        })
        .collect()
}
