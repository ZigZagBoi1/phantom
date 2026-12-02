//! `cutaway` scene — Cutaway build. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Cutaway;

impl Preset for Cutaway {
    fn id(&self) -> &'static str { "cutaway" }
    fn name(&self) -> &'static str { "Cutaway build" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Cutaway build");
    }
}
