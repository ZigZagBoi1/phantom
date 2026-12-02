//! `slides` scene — Slides. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Slides;

impl Preset for Slides {
    fn id(&self) -> &'static str { "slides" }
    fn name(&self) -> &'static str { "Slides" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Slides");
    }
}
