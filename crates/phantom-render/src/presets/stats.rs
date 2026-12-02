//! `stats` scene — Stats. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Stats;

impl Preset for Stats {
    fn id(&self) -> &'static str { "stats" }
    fn name(&self) -> &'static str { "Stats" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Stats");
    }
}
