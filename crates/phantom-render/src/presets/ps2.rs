//! `ps2` scene — PS2 skit. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Ps2;

impl Preset for Ps2 {
    fn id(&self) -> &'static str { "ps2" }
    fn name(&self) -> &'static str { "PS2 skit" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "PS2 skit");
    }
}
