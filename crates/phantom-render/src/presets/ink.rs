//! `ink` scene — Ink story. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Ink;

impl Preset for Ink {
    fn id(&self) -> &'static str { "ink" }
    fn name(&self) -> &'static str { "Ink story" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Ink story");
    }
}
