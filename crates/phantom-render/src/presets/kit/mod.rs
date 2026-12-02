//! Shared drawing kit ported from the v1.5.1 renderer (`deobfuscated.js` ~48786–55640,
//! 83430–86562, 87032–87260, 94073–94313, 56818–56921).
//!
//! Scene porters: read `docs/porting-kit.md` for the full minified-name → Rust map.
//! Everything is re-exported here, so `use super::kit::*;` (or `kit::name`) is enough.
//!
//! - [`math`]: easing, progress, lerp, hash noise
//! - [`text`]: fonts, wrapping, fitting, drawing lines, count-up numbers, accent words
//! - [`draw`]: alpha/scale scopes, round rects, gradients, colours, pill, logo, burst, cursor
//! - [`frame`]: frame driver, background, end card, vignette/grain, accents, timing, camera fx
//! - [`beats`]: beat timeline and flag parsing, word timing, mouth, zoom/area specs
//! - [`captions`]: word/line captions, closing card, mascot backdrop
//! - [`visuals`]: the story beat visuals (title, number, chart, bars, poll, stamp, ...)
//! - [`fields`]: JS-exact field getters and the shared field sets
//! - [`sfx`]: recorded sound tables

pub mod beats;
pub mod ps2look;
pub mod captions;
pub mod draw;
pub mod fields;
pub mod frame;
pub mod math;
pub mod sfx;
pub mod text;
pub mod visuals;

pub use beats::*;
pub use ps2look::*;
pub use captions::*;
pub use draw::*;
pub use fields::*;
pub use frame::*;
pub use math::*;
pub use sfx::*;
pub use text::*;
pub use visuals::*;

use crate::{Canvas, FrameCtx};

/// Stand-in frame for scenes that are not ported yet.
pub fn placeholder(ctx: &FrameCtx, c: &mut Canvas, name: &str) {
    if !ctx.transparent {
        c.set_fill_style("#0d0b16");
        c.fill_rect(0.0, 0.0, W, H);
    }
    c.set_font("700 64px \"Chakra Petch\"");
    c.set_text_align_str("center");
    c.set_fill_style("white");
    c.fill_text(name, W / 2.0, H / 2.0);
}
