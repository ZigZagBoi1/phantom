//! `list` scene — Top-N list. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct List;

impl Preset for List {
    fn id(&self) -> &'static str { "list" }
    fn name(&self) -> &'static str { "Top-N list" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Top-N list");
    }
}
