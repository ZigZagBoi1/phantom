//! Reel rendering. Each preset implements [`Preset`] and draws one frame at a
//! time into a [`tiny_skia::Pixmap`]; [`encode`] streams those frames to ffmpeg
//! as raw RGBA, where they are composited over an optional background clip,
//! mixed with the voice and music, and encoded.

pub mod encode;
pub mod presets;
pub mod text;

use phantom_core::{Reel, Word};
use tiny_skia::Pixmap;

pub use encode::{render_reel, RenderInput, RenderOptions};

/// Everything a preset needs to draw a frame.
pub struct FrameCtx<'a> {
    pub reel: &'a Reel,
    /// Word timeline (from the voice, or spread evenly over the script timings).
    pub words: &'a [Word],
    pub t: f32,
    pub width: u32,
    pub height: u32,
    pub fonts: &'a text::Fonts,
    /// True when a background clip will be composited underneath: draw captions only.
    pub transparent: bool,
}

pub trait Preset: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn draw(&self, ctx: &FrameCtx, frame: &mut Pixmap);
}

/// Index of the script line active at time `t`.
pub fn active_line(reel: &Reel, t: f32) -> Option<usize> {
    reel.script.iter().rposition(|l| l.seconds <= t)
}

/// Spread each line's words evenly across the time until the next line.
/// Used when there is no voice to time them.
pub fn words_from_script(reel: &Reel) -> Vec<Word> {
    let mut out = Vec::new();
    for (i, line) in reel.script.iter().enumerate() {
        let end = reel.script.get(i + 1).map_or(line.seconds + 2.5, |n| n.seconds);
        let toks = tokens(&line.text);
        let step = (end - line.seconds) / toks.len().max(1) as f32;
        for (k, (t, hl)) in toks.into_iter().enumerate() {
            let start = line.seconds + k as f32 * step;
            out.push(Word { text: t, start, end: start + step, line: i, highlight: hl });
        }
    }
    out
}

/// Split a script line into words, noting which were wrapped in `*asterisks*`.
pub fn tokens(line: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut hl = false;
    for (i, part) in line.split('*').enumerate() {
        if i > 0 {
            hl = !hl;
        }
        for w in part.split_whitespace() {
            out.push((w.to_string(), hl));
        }
    }
    out
}
