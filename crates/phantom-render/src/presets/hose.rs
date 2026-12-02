//! `hose` scene — Hose story. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Hose;

impl Preset for Hose {
    fn id(&self) -> &'static str { "hose" }
    fn name(&self) -> &'static str { "Hose story" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Hose story");
    }
}
