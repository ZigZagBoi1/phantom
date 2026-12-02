//! `story` scene — Story. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Story;

impl Preset for Story {
    fn id(&self) -> &'static str { "story" }
    fn name(&self) -> &'static str { "Story" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Story");
    }
}
