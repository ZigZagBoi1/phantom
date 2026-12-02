//! `lecture` scene — Lecture (deobfuscated.js 97297–97558, `ife`).
//!
//! The AI character stands at the right of a big paper / slate / chalk board; each
//! line's story visual lands on the board (on a chosen word with `at=`), captions
//! run underneath.

mod fields;

use super::duo::rig::{mascot, Mascot};
use super::kit::{self, *};
use crate::canvas::{linear_gradient, radial_gradient};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Lecture;

/// `Fa`: the board rect.
const FA: (f32, f32, f32, f32) = (40.0, 196.0, 1000.0, 1010.0);
/// `AI`.
const AI_CY: f32 = 700.0;
const AI_K: f32 = 0.9;
/// `Que`: caption y.
const CAPTION_Y: f32 = 1296.0;

/// `Xue[visual]`.
fn visual_scale(v: &str) -> Option<f32> {
    Some(match v {
        "chart" => 0.8,
        "card" => 0.82,
        "dots" => 0.8,
        "wallet" => 0.84,
        "bars" => 0.86,
        "poll" => 0.84,
        "coin" => 0.8,
        "lag" => 0.82,
        "flow" => 0.82,
        _ => return None,
    })
}

/// `EI[board]`.
struct Board {
    light: bool,
    bg: &'static str,
    board: &'static str,
    rule: &'static str,
}

fn board_look(s: &str) -> Board {
    match s {
        "dark" => Board { light: false, bg: "#0C0E13", board: "#151922", rule: "rgba(255,255,255,0.05)" },
        "chalk" => Board { light: false, bg: "#1C2A22", board: "#22352B", rule: "rgba(255,255,255,0.06)" },
        _ => Board { light: true, bg: "#EDE6D8", board: "#FBF8F1", rule: "rgba(60,50,30,0.07)" },
    }
}

/// `Jue(visual)`: does the line bring a card?
fn lands(v: &str) -> bool {
    !v.is_empty() && v != "none" && v != "end"
}

/// `efe[visual]`: how early a card lands before its word.
fn lead(v: &str) -> f32 {
    match v {
        "stamp" => 0.35,
        "steps" => 0.2,
        "number" => 0.2,
        "bars" => 0.25,
        "coin" => 0.3,
        "flow" => 0.3,
        "wallet" => 0.12,
        _ => 0.08,
    }
}

/// `mS(word)`.
fn norm(e: &str) -> String {
    e.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "$%'+.-".contains(*c)).collect()
}

/// `tte(words, tags)`: the word index named by `at=`, or -1.
fn at_word(e: &[&str], t: &[String]) -> i32 {
    let Some(n) = t.iter().find(|a| a.starts_with("at=")) else { return -1 };
    let s = norm(&n[3..]);
    if let Some(i) = e.iter().position(|a| norm(a) == s) {
        return i as i32;
    }
    let st = s.trim_end_matches(['.', '\'']).to_string();
    e.iter().position(|a| norm(a).trim_end_matches(['.', '\'']).starts_with(&st)).map_or(-1, |i| i as i32)
}

/// `tfe(t, beat)`: when the beat's card lands.
fn land_time(f: &Frame, t: &Beat) -> f32 {
    let words = accent_words(&t.headline);
    let n: Vec<&str> = words.iter().map(|a| a.text.as_str()).collect();
    let s = at_word(&n, &t.tags);
    if s < 0 {
        return t.start + 0.1;
    }
    let i = word_times(t, &n, field_num(f.fields, "wps", 3.0));
    let wt = i.get(s as usize).copied().unwrap_or(0.1);
    t.start + (t.dur - 0.45).max(0.1).min((wt - lead(&t.visual)).max(0.02))
}

/// `wW(t, beats, time)`: the card on the board now (`k`, landed at `at`) and the one before.
#[derive(Clone, Copy)]
struct OnBoard {
    k: i32,
    at: f32,
    was: i32,
    was_at: f32,
}

fn on_board(f: &Frame, t: &[Beat], n: f32) -> OnBoard {
    let mut s = OnBoard { k: -1, at: 0.0, was: -1, was_at: 0.0 };
    for (i, a) in t.iter().enumerate() {
        if a.start > n {
            break;
        }
        if a.has_tag("clear") {
            s = OnBoard { k: -1, at: a.start, was: s.k, was_at: s.at };
        }
        if !lands(&a.visual) {
            continue;
        }
        let r = land_time(f, a);
        if n >= r {
            s = OnBoard { k: i as i32, at: r, was: s.k, was_at: s.at };
        }
    }
    s
}

/// `nfe(beat, landed, since)`: the teacher's move.
fn action(e: &Beat, t: bool, n: f32) -> &'static str {
    let s = e.tag_value("act").unwrap_or("");
    if let Some(a) = CHARACTER_ACTIONS.iter().find(|a| **a == s) {
        return a;
    }
    if e.visual == "end" {
        "wave"
    } else if t && n < 1.4 {
        if e.visual == "title" { "present" } else { "point" }
    } else {
        "talk"
    }
}

/// `sfe(...)`: the board, its rules, the topic and the cards.
fn draw_board(c: &mut Canvas, f: &Frame, n: &Board, s: &[Beat], i: f32, a: &str) {
    let theme = story_theme(n.light);
    c.save();
    c.set_shadow_color(if n.light { "rgba(60,40,10,0.16)" } else { "rgba(0,0,0,0.55)" });
    c.set_shadow_blur(40.0);
    c.set_shadow_offset(0.0, 12.0);
    round_rect_path(c, FA.0, FA.1, FA.2, FA.3, 30.0);
    c.set_fill_style(n.board);
    c.fill();
    c.restore();
    c.save();
    round_rect_path(c, FA.0, FA.1, FA.2, FA.3, 30.0);
    c.clip();
    c.set_stroke_style(n.rule);
    c.set_line_width(2.0);
    let mut h = FA.1 + 120.0;
    while h < FA.1 + FA.3 {
        c.begin_path();
        c.move_to(FA.0, h);
        c.line_to(FA.0 + FA.2, h);
        c.stroke();
        h += 64.0;
    }
    let r = f.text("topic").to_uppercase();
    if !r.is_empty() {
        c.save();
        c.set_letter_spacing(3.0);
        set_font(c, 26.0, 700, family::MONO);
        c.set_text_align_str("left");
        c.set_text_baseline_str("alphabetic");
        c.set_fill_style(a);
        c.fill_text(&r.chars().take(40).collect::<String>(), FA.0 + 34.0, FA.1 + 54.0);
        c.restore();
    }
    let o = on_board(f, s, i);
    let card = |c: &mut Canvas, h: usize, u: f32, fa: f32, p: bool| {
        let m = &s[h];
        // NOTE: no screen recording is decoded here, so `screen` uses the default scale.
        let y = visual_scale(&m.visual).unwrap_or(AI_K);
        with_alpha(c, fa, |c| {
            c.save();
            c.translate(W / 2.0, AI_CY);
            c.scale(y, y);
            c.translate(-W / 2.0, -1010.0);
            draw_visual(c, f, &theme, s, h, u, if p { ease_out(progress(u, 0.02, 0.35)) } else { 1.0 }, p, None);
            c.restore();
        });
    };
    let cl = i - o.at;
    if o.was >= 0 && cl < 0.4 {
        card(c, o.was as usize, i - o.was_at + 5.0, 1.0 - ease_out(clamp01(cl / 0.4)), false);
    }
    if o.k >= 0 {
        card(c, o.k as usize, cl, 1.0, true);
    }
    c.restore();
}

/// `ife(e, t)`.
fn draw_lecture(c: &mut Canvas, f: &Frame, transparent: bool) {
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let i = n.iter().position(|k| s >= k.start && s < k.start + k.dur).unwrap_or(0);
    let a = &n[i];
    let r = s - a.start;
    let o = board_look(&f.text("board"));
    let l = f.text("highlight");
    let col = match l.as_str() {
        "accent" => f.accent[1].to_string(),
        "green" => "#22C55E".into(),
        "orange" => "#F97316".into(),
        _ => "#FACC15".into(),
    };
    let cam = camera(a, r, Rect::FRAME);
    c.save();
    if camera_moved(&cam) {
        apply_camera(c, &cam, Rect::FRAME);
    }
    if !transparent {
        c.set_fill_style(o.bg);
        c.fill_rect(0.0, 0.0, W, H);
        let g0 = if o.light { "rgba(255,255,255,0.55)".to_string() } else { rgba(f.accent[1], 0.12) };
        c.set_fill_style(radial_gradient(W * 0.2, H * 0.1, 0.0, W * 0.2, H * 0.1, H * 0.8, &[(0.0, &g0), (1.0, "rgba(255,255,255,0)")]));
        c.fill_rect(0.0, 0.0, W, H);
    }
    draw_board(c, f, &o, &n, s, &col);
    let fb = on_board(f, &n, s);
    let p = fb.k == i as i32;
    let m = action(a, p, s - fb.at);
    let g = if a.vo_dur > 0.0 { a.vo_dur } else { a.say.chars().count() as f32 / 14.0 };
    let art = if f.text("art") == "3d" { "3d" } else { "cartoon" };
    let color = super::duo::hex_or(&f.text("char_color"), "#8B5CF6");
    let y = mascot(&Mascot {
        art,
        action: m,
        local: if p { (s - fb.at).max(0.0) } else { r },
        t: s,
        talk: mouth_open(&a.say, r, a.vo_start, g),
        place: "right",
        side: -0.35,
        zoom: 0.0,
        low: false,
        accent: &col,
        color: &color,
    });
    c.set_fill_style(linear_gradient(0.0, H - 420.0, 0.0, H, &[(0.0, "rgba(0,0,0,0)"), (1.0, if o.light { "rgba(60,40,10,0.12)" } else { "rgba(0,0,0,0.4)" })]));
    c.fill_rect(0.0, H - 420.0, W, 420.0);
    c.draw_image(&y.pix, 0.0, 0.0, W, H);
    let v = f.text("char_name");
    if !v.is_empty() {
        let k = y.head.0 * W;
        let sy = (H - 120.0).min(y.head.1 * H + y.head_size * H * 1.9);
        set_font(c, 30.0, 800, family::MONO);
        let up = v.to_uppercase();
        let tw = c.measure_text(&up) + 40.0;
        round_rect_path(c, k - tw / 2.0, sy - 26.0, tw, 52.0, 26.0);
        c.set_fill_style(if o.light { "rgba(20,16,10,0.85)" } else { "rgba(255,255,255,0.92)" });
        c.fill();
        c.set_text_align_str("center");
        c.set_text_baseline_str("middle");
        c.set_fill_style(if o.light { "#FFFFFF" } else { "#0B0B10" });
        c.fill_text(&up, k, sy + 1.0);
        c.set_text_baseline_str("alphabetic");
    }
    if a.visual != "end" {
        line_captions(c, f, a, r, CAPTION_Y, &col);
    }
    c.restore();
    if a.visual == "end" {
        closing_card(c, f, a, r, &col);
    }
    let x = f.text("disclaimer");
    if !x.is_empty() {
        set_font(c, 26.0, 500, family::MONO);
        c.set_text_align_str("center");
        c.set_text_baseline_str("alphabetic");
        c.set_fill_style(if o.light && a.visual != "end" { "rgba(0,0,0,0.45)" } else { "rgba(255,255,255,0.5)" });
        c.fill_text(&x, W / 2.0, if a.visual == "end" { 1560.0 } else { 1246.0 });
    }
    post_effects(c, a, r);
    f.set_light(o.light && a.visual != "end");
}

impl Preset for Lecture {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "lecture" }
    fn name(&self) -> &'static str { "Lecture" }
    fn about(&self) -> &'static str { "The AI character teaches at a board; each line's diagram lands on the board as it is said." }

    fn fields(&self) -> Vec<FieldDef> {
        fields::fields()
    }

    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("lecture")
    }

    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("lecture", ctx.fields).total
    }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        super::duo::beat_narration(ctx.fields)
    }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        let tr = ctx.transparent;
        render_frame(ctx, c, "lecture", &assets, |c, f| draw_lecture(c, f, tr));
    }
}
