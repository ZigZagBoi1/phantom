//! `tv` scene — TV story. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Tv;

impl Preset for Tv {
    fn id(&self) -> &'static str { "tv" }
    fn name(&self) -> &'static str { "TV story" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "TV story");
    }
}
