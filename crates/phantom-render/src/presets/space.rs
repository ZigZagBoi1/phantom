//! `space` scene — Space what-if. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Space;

impl Preset for Space {
    fn id(&self) -> &'static str { "space" }
    fn name(&self) -> &'static str { "Space what-if" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Space what-if");
    }
}
