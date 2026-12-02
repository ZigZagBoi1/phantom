//! `blox` scene — Blox. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Blox;

impl Preset for Blox {
    fn id(&self) -> &'static str { "blox" }
    fn name(&self) -> &'static str { "Blox" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Blox");
    }
}
