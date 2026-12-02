//! Reel rendering. Each preset implements [`Preset`] and draws one frame at a
//! time into a [`tiny_skia::Pixmap`]; [`encode`] streams those frames to ffmpeg
//! as raw RGBA, so no intermediate images touch the disk.

pub mod encode;
pub mod presets;
pub mod text;

use phantom_core::Reel;
use tiny_skia::Pixmap;

pub use encode::{render_reel, RenderOptions};

/// Everything a preset needs to draw a frame.
pub struct FrameCtx<'a> {
    pub reel: &'a Reel,
    pub t: f32,
    pub width: u32,
    pub height: u32,
    pub fonts: &'a text::Fonts,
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
