//! `lecture` scene — Lecture. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Lecture;

impl Preset for Lecture {
    fn id(&self) -> &'static str { "lecture" }
    fn name(&self) -> &'static str { "Lecture" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Lecture");
    }
}
