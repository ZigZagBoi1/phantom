//! `duo` scene — Duo explainer. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Duo;

impl Preset for Duo {
    fn id(&self) -> &'static str { "duo" }
    fn name(&self) -> &'static str { "Duo explainer" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Duo explainer");
    }
}
