//! `post` scene — Post card. (Port in progress.)

use crate::{Canvas, FrameCtx, Preset};

pub struct Post;

impl Preset for Post {
    fn id(&self) -> &'static str { "post" }
    fn name(&self) -> &'static str { "Post card" }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        super::kit::placeholder(ctx, c, "Post card");
    }
}
