//! `story` scene: the main brand story (`Sde`, deobfuscated.js 83290–86562).
//!
//! Beats from the `beats` field, each with a headline and a visual (from
//! [`kit::visuals`]) or a character action acted out by the 3D mascot. Art modes:
//! flat (motion graphics; the mascot only appears on character beats), cartoon
//! (toon-shaded mascot with outlines, comic lettering), ps2 (low-res dithered
//! low-poly world with a game dialogue box) and 3d (glossy toy in a soft studio).

mod fields;
mod mascot;
mod overlays;

use serde_json::Value;

use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

use super::kit::{self, Beat, Frame, StoryTheme, VISUAL_Y as SN, W, H};

pub struct Story;

/// `F8`: the loop cross-fade into the first frame.
const LOOP_FADE: f32 = 0.45;
/// `I8`: zoom-through length on kinetic cuts.
const ZOOM_THROUGH: f32 = 0.32;

/// `Fce`, without needing a `Frame`.
fn art_of(f: &Frame) -> &'static str {
    kit::art_style(f)
}

/// `Q4(e, t, beats, i, local, {animateIn, exit})`: one beat's full picture.
#[allow(clippy::too_many_arguments)]
fn draw_beat(c: &mut Canvas, f: &Frame, beats: &[Beat], i: usize, local: f32, animate_in: bool, exit: f32, transparent: bool) -> StoryTheme {
    let r = &beats[i];
    let art = art_of(f);
    let character = kit::is_character_action(&r.visual);
    let th = if art == "flat" { kit::story_theme(r.theme == "light") } else { kit::story_theme(art != "ps2") };
    let mut head = None;
    if art != "flat" {
        if !transparent {
            kit::mascot_backdrop(c, f.t, art, i);
        }
        kit::with_alpha(c, 1.0 - exit, |c| head = Some(mascot::draw_mascot(c, f, art, r, i, local, if character { "stage" } else { "corner" })));
    } else {
        if !transparent {
            if th.light {
                kit::story_light_background(c, f.t);
            } else {
                kit::story_dark_background(c, f);
            }
        }
        if r.kinetic {
            kit::dot_grid(c, &th, f.t);
        }
        if character {
            kit::with_alpha(c, 1.0 - exit, |c| head = Some(mascot::draw_mascot(c, f, "3d", r, i, local, "stage")));
        }
    }
    if i == 0 && art != "ps2" {
        kit::story_kicker(c, f, &th);
    }
    let u = if animate_in { kit::ease_out(kit::progress(local, 0.0, if r.kinetic { 0.18 } else { 0.28 })) } else { 1.0 };
    let zoom = if r.kinetic {
        kit::lerp(1.0, 1.04, kit::clamp01(local / r.dur))
            * if animate_in { kit::lerp(0.86, 1.0, kit::ease_out(kit::progress(local, 0.0, 0.4))) } else { 1.0 }
    } else {
        1.0
    };
    c.save();
    c.translate(W / 2.0, SN);
    c.scale(zoom, zoom);
    c.translate(-W / 2.0, -SN);
    kit::with_alpha(c, u * (1.0 - exit), |c| {
        match art {
            "cartoon" => overlays::cartoon_headline(c, f, r, local, i == 0),
            "ps2" => overlays::ps2_dialogue(c, f, r, local, i == 0 && !animate_in, !character),
            _ => kit::story_headline(c, f, &th, r, local, i == 0),
        }
        let appear = if animate_in { kit::ease_out(kit::progress(local, 0.12, 0.45)) } else { 1.0 };
        if character {
            if let Some(h) = head {
                overlays::reaction(c, art, &r.visual, h, local);
            }
            overlays::big_word(c, art, r, local, !animate_in && i == 0);
            return;
        }
        // NOTE: the `screen` visual showed frames of the `video` field; decoding user
        // footage is not available here, so the kit draws its placeholder frame.
        kit::draw_visual(c, f, &th, beats, i, local, appear, animate_in, None);
    });
    c.restore();
    th
}

/// `kde(e, t, beats, prev, p)`: the previous beat's last frame zooming through and
/// blurring away at the start of a kinetic beat.
fn zoom_through(c: &mut Canvas, f: &Frame, beats: &[Beat], prev: usize, p: f32, transparent: bool) {
    let mut off = Canvas::new(W as u32, H as u32);
    let r = &beats[prev];
    draw_beat(&mut off, &f.at(r.start + r.dur), beats, prev, r.dur, prev != 0, 0.0, transparent);
    let o = p * p;
    c.save();
    c.set_global_alpha(1.0 - kit::ease_out(p));
    c.set_filter(&format!("blur({}px)", kit::to_fixed((o * 18.0) as f64, 1)));
    c.translate(W / 2.0, SN);
    c.scale(1.0 + o * 0.45, 1.0 + o * 0.45);
    c.draw_canvas(&off, -W / 2.0, -SN);
    c.restore();
}

/// `Sde(e, t)`.
fn draw_story(c: &mut Canvas, f: &Frame, transparent: bool) {
    let beats = f.beats();
    if beats.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let i = beats.iter().position(|b| s >= b.start && s < b.start + b.dur).unwrap_or(0);
    let a = &beats[i];
    let r = s - a.start;
    let looping = f.is_true("loop");
    let last = i == beats.len() - 1;
    let exit = if last || a.kinetic { 0.0 } else { kit::progress(r, a.dur - 0.2, 0.2) };
    let cam = kit::camera(a, r, kit::Rect::FRAME);
    c.save();
    if kit::camera_moved(&cam) {
        kit::apply_camera(c, &cam, kit::Rect::FRAME);
    }
    let th = draw_beat(c, f, &beats, i, r, i != 0, exit, transparent);
    if a.wipe {
        kit::wipe(c, &th, r);
    } else if a.kinetic && i > 0 && r < ZOOM_THROUGH {
        zoom_through(c, f, &beats, i - 1, kit::progress(r, 0.0, ZOOM_THROUGH), transparent);
    }
    c.restore();
    kit::post_effects(c, a, r);
    f.set_light(th.light);
    if looping && last {
        let p = kit::progress(f.t, f.timing.body - LOOP_FADE, LOOP_FADE);
        if p > 0.0 {
            let first = f.at(0.0);
            kit::with_alpha(c, kit::ease_out(p), |c| {
                draw_beat(c, &first, &beats, 0, 0.0, false, 0.0, transparent);
            });
        }
    }
}

impl Preset for Story {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str {
        "story"
    }
    fn name(&self) -> &'static str {
        "Story"
    }
    fn about(&self) -> &'static str {
        "Brand story in beats: headlines, live charts, numbers and cards, or a 3D mascot acting the lines out."
    }
    fn fields(&self) -> Vec<FieldDef> {
        fields::fields()
    }
    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("story")
    }
    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("story", ctx.fields).total
    }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        if matches!(ctx.fields.get("voiceover"), Some(Value::Bool(false))) {
            return Vec::new();
        }
        kit::beats(ctx.fields)
            .into_iter()
            .filter(|b| !b.say.trim().is_empty())
            .map(|b| Narration { at: b.start + b.vo_start, text: b.say })
            .collect()
    }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "story", &assets, |c, f| draw_story(c, f, transparent));
    }
}
