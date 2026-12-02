//! `terminal` scene — Terminal. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Terminal;

impl Preset for Terminal {
    fn id(&self) -> &'static str { "terminal" }
    fn name(&self) -> &'static str { "Terminal" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Terminal");
    }
}
