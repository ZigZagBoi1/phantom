//! All scenes. One file per scene; shared helpers live in [`kit`].
//! To add a scene: create the file, add `pub mod`, and register it in [`all`].

pub mod captions;
pub mod kit;
pub mod list;
pub mod post;
pub mod stats;
pub mod versus;
pub mod terminal;
pub mod clip;
pub mod story;
pub mod narrated;
pub mod meme;
pub mod stickman;
pub mod slides;
pub mod duo;
pub mod blox;
pub mod morph;
pub mod lecture;
pub mod space;
pub mod cutaway;
pub mod diorama;
pub mod ps2;
pub mod ink;
pub mod pixel;
pub mod hose;
pub mod tv;

use crate::Preset;

pub fn all() -> Vec<Box<dyn Preset>> {
    vec![
        Box::new(captions::Captions),
        Box::new(list::List),
        Box::new(post::Post),
        Box::new(stats::Stats),
        Box::new(versus::Versus),
        Box::new(terminal::Terminal),
        Box::new(clip::Clip),
        Box::new(story::Story),
        Box::new(narrated::Narrated),
        Box::new(meme::Meme),
        Box::new(stickman::Stickman),
        Box::new(slides::Slides),
        Box::new(duo::Duo),
        Box::new(blox::Blox),
        Box::new(morph::Morph),
        Box::new(lecture::Lecture),
        Box::new(space::Space),
        Box::new(cutaway::Cutaway),
        Box::new(diorama::Diorama),
        Box::new(ps2::Ps2),
        Box::new(ink::Ink),
        Box::new(pixel::Pixel),
        Box::new(hose::Hose),
        Box::new(tv::Tv),
    ]
}

pub fn by_id(id: &str) -> Option<Box<dyn Preset>> {
    all().into_iter().find(|p| p.id() == id)
}
