//! `versus` scene — Versus. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Versus;

impl Preset for Versus {
    fn id(&self) -> &'static str { "versus" }
    fn name(&self) -> &'static str { "Versus" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Versus");
    }
}
