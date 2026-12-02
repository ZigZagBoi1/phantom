//! `narrated` scene — Narrated. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Narrated;

impl Preset for Narrated {
    fn id(&self) -> &'static str { "narrated" }
    fn name(&self) -> &'static str { "Narrated" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Narrated");
    }
}
