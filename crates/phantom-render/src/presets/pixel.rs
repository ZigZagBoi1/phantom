//! `pixel` scene — Pixel story. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Pixel;

impl Preset for Pixel {
    fn id(&self) -> &'static str { "pixel" }
    fn name(&self) -> &'static str { "Pixel story" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Pixel story");
    }
}
