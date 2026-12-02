//! `morph` scene — UI morph. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Morph;

impl Preset for Morph {
    fn id(&self) -> &'static str { "morph" }
    fn name(&self) -> &'static str { "UI morph" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "UI morph");
    }
}
