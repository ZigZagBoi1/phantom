//! `diorama` scene — Diorama. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Diorama;

impl Preset for Diorama {
    fn id(&self) -> &'static str { "diorama" }
    fn name(&self) -> &'static str { "Diorama" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Diorama");
    }
}
