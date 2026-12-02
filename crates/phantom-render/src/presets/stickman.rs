//! `stickman` scene — Stickman. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Stickman;

impl Preset for Stickman {
    fn id(&self) -> &'static str { "stickman" }
    fn name(&self) -> &'static str { "Stickman" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Stickman");
    }
}
