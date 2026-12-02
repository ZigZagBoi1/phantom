//! `clip` scene — Clip. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Clip;

impl Preset for Clip {
    fn id(&self) -> &'static str { "clip" }
    fn name(&self) -> &'static str { "Clip" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Clip");
    }
}
