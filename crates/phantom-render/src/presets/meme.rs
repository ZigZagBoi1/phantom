//! `meme` scene — Meme. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Meme;

impl Preset for Meme {
    fn id(&self) -> &'static str { "meme" }
    fn name(&self) -> &'static str { "Meme" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Meme");
    }
}
