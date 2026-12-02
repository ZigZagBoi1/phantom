//! Shared drawing helpers ported from the v1.5.1 renderer's kit.

use crate::{Canvas, FrameCtx, H, W};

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
