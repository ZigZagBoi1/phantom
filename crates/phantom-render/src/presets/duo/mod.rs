//! `duo` scene — Duo explainer (deobfuscated.js 93249–94313, `wue`).
//!
//! Two characters at a desk in a 3D room (an asker and the AI mascot) trade lines
//! full screen; `part=N` lines bring a board down from the top that shows the part
//! tabs and the story visual the lines name.

mod fields;
pub(crate) mod rig;
mod room;

use tiny_skia::Pixmap;

use super::kit::{self, *};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};
use room::{Actor, RoomIn, Shot};

pub struct Duo;

/// `Ws`: the board rect.
const WS: (f32, f32, f32, f32) = (36.0, 176.0, 1008.0, 836.0);
/// `Uh`.
const UH_TOP: f32 = 400.0;
const UH_CY: f32 = 712.0;
const UH_K: f32 = 0.92;

/// `rue[visual]`: board scale per visual.
fn visual_scale(v: &str) -> Option<f32> {
    Some(match v {
        "chart" => 0.8,
        "card" => 0.82,
        "dots" => 0.8,
        "wallet" => 0.86,
        "bars" => 0.86,
        "poll" => 0.86,
        "coin" => 0.8,
        "lag" => 0.82,
        "flow" => 0.82,
        _ => return None,
    })
}

/// `oue(t)`: the highlight colour.
fn highlight(f: &Frame) -> String {
    match f.text("highlight").as_str() {
        "yellow" => "#FDE047".into(),
        "green" => "#4ADE80".into(),
        "white" => "#FFFFFF".into(),
        "accent" => f.accent[1].to_string(),
        _ => "#FDE047".into(),
    }
}

/// `cI(v, def)`: a #RRGGBB field or the default.
pub(crate) fn hex_or(v: &str, def: &str) -> String {
    if v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|c| c.is_ascii_hexdigit()) { v.to_string() } else { def.to_string() }
}

/// `uW(beat, key)`: a `key=value` tag's value.
fn tag<'a>(b: &'a Beat, k: &str) -> &'a str {
    b.tag_value(k).unwrap_or("")
}

/// `Yee(parts)`.
fn parts(s: &str) -> Vec<String> {
    s.split([';', '\n']).map(str::trim).filter(|x| !x.is_empty()).take(4).map(String::from).collect()
}

/// `yU(beats)` entry.
#[derive(Clone, Copy, Debug)]
struct Info {
    part: i32,
    reached: i32,
    held: i32,
    asker: bool,
    end: bool,
}

/// `yU(beats)`.
fn infos(beats: &[Beat]) -> Vec<Info> {
    let mut t = -1i32;
    let mut n = -1i32;
    beats
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if let Some(l) = s.tags.iter().find_map(|l| l.strip_prefix("part=").and_then(|d| d.parse::<i32>().ok()).filter(|d| (0..=9).contains(d))) {
                let l = l - 1;
                if l != t {
                    n = -1;
                }
                t = l;
            }
            let r = s.visual == "end";
            let o = r || t < 0 || s.has_tag("full");
            if !o && s.visual != "none" && s.visual != "chip" && !s.visual.is_empty() {
                n = i as i32;
            }
            Info { part: if o { -1 } else { t }, reached: t, held: if o { -1 } else { n }, asker: s.has_tag("who=a"), end: r }
        })
        .collect()
}

/// `oM(beat, info)`: what the one talking does.
fn act_of(e: &Beat, t: &Info) -> &'static str {
    let n = tag(e, "act");
    if is_character_action(n) {
        return CHARACTER_ACTIONS.iter().find(|a| **a == n).copied().unwrap_or("talk");
    }
    if t.end {
        "wave"
    } else if t.asker && e.say.is_empty() {
        let h = e.headline.trim_end();
        if h.ends_with('?') {
            "shrug"
        } else if h.ends_with('!') {
            "shock"
        } else {
            "point"
        }
    } else {
        "talk"
    }
}

/// `Gb(beats, infos, i)`: the shot for line `i`.
fn shot_of(e: &[Beat], t: &[Info], n: usize) -> Shot {
    if t[n].end {
        return if n > 0 { shot_of(e, t, n - 1) } else { room::WIDE };
    }
    if t[n].part >= 0 {
        return room::BOARD;
    }
    match tag(&e[n], "cam") {
        "wide" => room::WIDE,
        "a" => room::SHOT_A,
        "b" => room::SHOT_B,
        s if n == 0 && s != "close" => room::WIDE,
        _ => {
            if t[n].asker {
                room::SHOT_A
            } else {
                room::SHOT_B
            }
        }
    }
}

/// `cue(beats, infos, i)`: start of the run of lines with the same speaker and move.
fn run_start(e: &[Beat], t: &[Info], n: usize) -> f32 {
    let mut s = n;
    while s > 0 && t[s - 1].asker == t[n].asker && !t[s - 1].end && act_of(&e[s - 1], &t[s - 1]) == act_of(&e[n], &t[n]) {
        s -= 1;
    }
    e[s].start
}

/// `due(...)`: the 3D room and the bottom shade. Returns the room result and the shot.
#[allow(clippy::too_many_arguments)]
fn draw_room(c: &mut Canvas, f: &Frame, n: &[Beat], s: &[Info], i: usize, a: f32, r: f32, transparent: bool) -> (room::RoomOut, Shot) {
    let o = &n[i];
    let l = &s[i];
    let switch = i > 0 && (l.part >= 0) != (s[i - 1].part >= 0);
    let h = ease_in_out(progress(a, 0.0, if switch { 0.5 } else { 0.16 }));
    let mut u = if i > 0 { room::lerp_shot(&shot_of(n, s, i - 1), &shot_of(n, s, i), h) } else { shot_of(n, s, 0) };
    if l.part < 0 && !l.end {
        u.vis *= 1.0 - clamp01(a / o.dur) * 0.045;
    }
    let fa = act_of(o, l);
    let p = r - run_start(n, s, i);
    let m = if o.vo_dur > 0.0 { o.vo_dur } else { o.say.chars().count() as f32 / 14.0 };
    let g = if !o.say.is_empty() {
        mouth_open(&o.say, a, o.vo_start, m)
    } else if l.asker {
        mouth_open(&o.headline, a, 0.1, (o.dur - 0.2).min(1.1))
    } else {
        0.0
    };
    let talker = (fa, p, g, if l.end { 0.0 } else { 0.3 });
    let listener = (if l.end { "wave" } else { "talk" }, if l.end { p } else { r }, 0.0, if l.end { 0.0 } else { 1.0 });
    let (ta, tb) = if l.asker { (talker, listener) } else { (listener, talker) };
    let asker_color = hex_or(&f.text("asker_color"), "#2F6F6A");
    let char_color = hex_or(&f.text("char_color"), "#8B5CF6");
    let set = f.text("set");
    let set = if ["studio", "diner", "terminal"].contains(&set.as_str()) { set } else { "studio".to_string() };
    let skin = {
        let s = f.text("asker_skin");
        if s.is_empty() { "brown".to_string() } else { s }
    };
    let sign = f.text("sign");
    let out = room::render_room(&RoomIn {
        set: &set,
        t: r,
        shot: u,
        sign: &sign,
        accent: f.accent[1],
        skin: &skin,
        a: Actor { action: ta.0, local: ta.1, talk: ta.2, listen: ta.3, color: &asker_color },
        b: Actor { action: tb.0, local: tb.1, talk: tb.2, listen: tb.3, color: &char_color },
        transparent,
    });
    c.draw_image(&out.pix, 0.0, 0.0, W, H);
    c.set_fill_style(crate::canvas::linear_gradient(0.0, H * 0.62, 0.0, H, &[(0.0, "rgba(6,6,10,0)"), (1.0, "rgba(6,6,10,0.62)")]));
    c.fill_rect(0.0, H * 0.62, W, H * 0.38);
    (out, u)
}

/// `hue(...)`: the cold-open chips stacked in the top-left corner.
fn chips(c: &mut Canvas, n: &[Beat], s: &[Info], idx: usize, t: f32, color: &str) {
    let mut r = 250.0;
    for o in 0..=idx {
        if s[o].reached >= 0 {
            break;
        }
        let l = &n[o];
        if l.visual != "chip" || l.a.is_empty() {
            continue;
        }
        let k = ease_out_back(progress(t, l.start + 0.15, 0.32));
        let h = fit_text(c, &l.a, &Fit::new(520.0, 110.0, 92.0).min(44.0).max_lines(1).weight(700));
        set_font(c, h.size, 700, family::SANS);
        let u = c.measure_text(&l.a);
        set_font(c, 26.0, 600, family::MONO);
        let fw = if l.b.is_empty() { 0.0 } else { c.measure_text(&l.b.to_uppercase()) + 36.0 };
        let p = u.max(fw) + 56.0;
        let m = h.size * 1.1 + if l.b.is_empty() { 22.0 } else { 62.0 } + 20.0;
        if k > 0.0 {
            scaled(c, lerp(0.6, 1.0, k), 60.0 + p / 2.0, r + m / 2.0, |c| {
                with_alpha(c, clamp01(k), |c| {
                    c.save();
                    c.set_shadow_color("rgba(0,0,0,0.55)");
                    c.set_shadow_blur(30.0);
                    c.set_shadow_offset(0.0, 10.0);
                    round_rect_path(c, 60.0, r, p, m, 24.0);
                    c.set_fill_style("rgba(14,14,20,0.94)");
                    c.fill();
                    c.restore();
                    round_rect_path(c, 60.0, r, p, m, 24.0);
                    c.set_line_width(3.0);
                    c.set_stroke_style(rgba(color, 0.85));
                    c.stroke();
                    set_font(c, h.size, 700, family::SANS);
                    c.set_text_align_str("left");
                    c.set_text_baseline_str("alphabetic");
                    c.set_fill_style("#FFFFFF");
                    c.fill_text(&l.a, 88.0, r + 18.0 + h.size * 0.9);
                    if !l.b.is_empty() {
                        set_font(c, 26.0, 600, family::MONO);
                        let g = r + 18.0 + h.size * 1.1 + 8.0;
                        round_rect_path(c, 88.0, g, fw, 42.0, 12.0);
                        c.set_fill_style(color);
                        c.fill();
                        c.set_fill_style("#0B0B0F");
                        c.fill_text(&l.b.to_uppercase(), 106.0, g + 31.0);
                    }
                })
            });
        }
        r += m + 18.0;
    }
}

/// `uue(x, y, colour)`: a small padlock.
fn padlock(c: &mut Canvas, t: f32, n: f32, s: &str) {
    c.set_stroke_style(s);
    c.set_line_width(3.0);
    c.begin_path();
    c.arc(t, n - 5.0, 6.0, std::f32::consts::PI, 0.0, false);
    c.stroke();
    round_rect_path(c, t - 9.0, n - 5.0, 18.0, 14.0, 3.0);
    c.set_fill_style(s);
    c.fill();
}

/// `fue(...)`: the part tabs.
fn tabs(c: &mut Canvas, t: &[String], n: i32, s: f32, col: &str) {
    let a = t.len() as f32;
    let r = 12.0;
    let o = WS.0 + 24.0;
    let l = (WS.2 - 48.0 - r * (a - 1.0)) / a;
    let cy = WS.1 + 62.0;
    let h = 84.0;
    for (fi, u) in t.iter().enumerate() {
        let fi = fi as i32;
        let p = o + fi as f32 * (l + r);
        let done = fi < n;
        let cur = fi == n;
        let w = if cur { 1.0 + (1.0 - ease_out(progress(s, 0.0, 0.45))) * 0.07 } else { 1.0 };
        scaled(c, w, p + l / 2.0, cy + h / 2.0, |c| {
            round_rect_path(c, p, cy, l, h, 16.0);
            c.set_fill_style(if done { rgba(col, 0.92) } else if cur { rgba(col, 0.16) } else { "rgba(255,255,255,0.05)".to_string() });
            c.fill();
            if !done {
                c.set_line_width(if cur { 3.0 } else { 2.0 });
                c.set_stroke_style(if cur { col.to_string() } else { "rgba(255,255,255,0.12)".to_string() });
                c.stroke();
            }
            let y = fit_text(c, &u.to_uppercase(), &Fit::new(l - 70.0, h - 14.0, 28.0).min(18.0).max_lines(2).weight(700).lh(1.05));
            set_font(c, y.size, 700, family::SANS);
            c.set_text_align_str("left");
            c.set_text_baseline_str("middle");
            let b = p + 26.0;
            let v = cy + h / 2.0;
            if done {
                c.set_stroke_style("#0B0B0F");
                c.set_line_width(4.0);
                c.set_line_cap("round");
                c.begin_path();
                c.move_to(b - 8.0, v);
                c.line_to(b - 2.0, v + 7.0);
                c.line_to(b + 9.0, v - 7.0);
                c.stroke();
                c.set_line_cap("butt");
            } else if cur {
                c.begin_path();
                c.arc(b, v, 6.0, 0.0, std::f32::consts::TAU, false);
                c.set_fill_style(col);
                c.fill();
            } else {
                padlock(c, b, v, "rgba(255,255,255,0.4)");
            }
            c.set_fill_style(if done { "#0B0B0F" } else if cur { "#FFFFFF" } else { "rgba(255,255,255,0.45)" });
            let nl = y.lines.len() as f32;
            for (k, x) in y.lines.iter().enumerate() {
                c.fill_text(x, p + 48.0, v + 2.0 + (k as f32 - (nl - 1.0) / 2.0) * y.lh);
            }
            c.set_text_baseline_str("alphabetic");
        });
    }
}

/// `pue(...)`: the board (slides down by `r`).
#[allow(clippy::too_many_arguments)]
fn board(c: &mut Canvas, f: &Frame, n: &[Beat], s: &[Info], i: usize, a: f32, r: f32, o: &str, video: Option<&Pixmap>) {
    let l = if s[i].part >= 0 { i as i32 } else { i as i32 - 1 };
    if l < 0 || s[l as usize].part < 0 {
        return;
    }
    let l = l as usize;
    let cinfo = s[l];
    let h = parts(&f.text("parts"));
    let mut u = l;
    while u > 0 && s[u - 1].reached == cinfo.reached {
        u -= 1;
    }
    let fl = a - n[u].start;
    c.save();
    c.translate(0.0, lerp(-1052.0, 0.0, r));
    c.save();
    c.set_shadow_color("rgba(0,0,0,0.6)");
    c.set_shadow_blur(50.0);
    c.set_shadow_offset(0.0, 14.0);
    round_rect_path(c, WS.0, WS.1, WS.2, WS.3, 34.0);
    c.set_fill_style("rgba(13,13,19,0.95)");
    c.fill();
    c.restore();
    round_rect_path(c, WS.0, WS.1, WS.2, WS.3, 34.0);
    c.set_line_width(2.5);
    c.set_stroke_style(rgba(o, 0.45));
    c.stroke();
    c.save();
    c.set_letter_spacing(3.0);
    set_font(c, 24.0, 600, family::MONO);
    c.set_text_baseline_str("alphabetic");
    c.set_text_align_str("left");
    c.set_fill_style(o);
    c.fill_text(&f.text("board_title").to_uppercase(), WS.0 + 30.0, WS.1 + 42.0);
    if !h.is_empty() {
        c.set_text_align_str("right");
        c.set_fill_style("rgba(255,255,255,0.5)");
        c.fill_text(&format!("PART {} OF {}", (h.len() as i32).min(cinfo.reached + 1), h.len()), WS.0 + WS.2 - 30.0, WS.1 + 42.0);
    }
    c.restore();
    if !h.is_empty() {
        tabs(c, &h, cinfo.reached, fl, o);
    }
    let g = h.get(cinfo.reached.max(0) as usize).filter(|_| cinfo.reached >= 0).cloned().unwrap_or_default();
    let w = cinfo.held;
    c.save();
    round_rect_path(c, WS.0 + 8.0, UH_TOP - 50.0, WS.2 - 16.0, WS.1 + WS.3 - UH_TOP + 42.0, 26.0);
    c.clip();
    if w < 0 {
        let y = ease_out(progress(fl, 0.1, 0.4));
        let b = fit_text(c, &g.to_uppercase(), &Fit::new(880.0, 260.0, 104.0).min(48.0).max_lines(2).weight(700));
        with_alpha(c, y, |c| {
            set_font(c, 26.0, 600, family::MONO);
            c.set_text_align_str("center");
            c.set_fill_style(o);
            let nl = b.lines.len() as f32;
            c.fill_text(&format!("PART {}", cinfo.reached + 1), W / 2.0, UH_CY - nl * b.lh / 2.0 - 34.0 + (1.0 - y) * 20.0);
            set_font(c, b.size, 700, family::SANS);
            c.set_fill_style("#FFFFFF");
            for (x, v) in b.lines.iter().enumerate() {
                c.fill_text(v, W / 2.0, UH_CY - nl * b.lh / 2.0 + b.lh * (x as f32 + 0.84) + (1.0 - y) * 30.0);
            }
        });
    } else {
        set_font(c, 36.0, 700, family::SANS);
        c.set_text_align_str("center");
        c.set_fill_style("rgba(255,255,255,0.92)");
        c.fill_text(&g.to_uppercase(), W / 2.0, UH_TOP - 4.0);
        let w = w as usize;
        let y = &n[w];
        let b = a - y.start;
        // NOTE: no screen recording is decoded here; `screen` lines use the kit's stand-in.
        let x = match (y.visual.as_str(), video) {
            ("screen", Some(v)) if v.width() > 0 => {
                let (vw, vh) = (v.width() as f32, v.height() as f32);
                vh * (1000.0 / vw).min(1080.0 / vh) + if y.b.is_empty() { 0.0 } else { 190.0 }
            }
            _ => 0.0,
        };
        let k = if x > 0.0 { (540.0 / x).min(0.95) } else { visual_scale(&y.visual).unwrap_or(UH_K) };
        c.translate(W / 2.0, UH_CY + 22.0 - if x > 0.0 { k * 30.0 } else { 0.0 });
        c.scale(k, k);
        c.translate(-W / 2.0, -1010.0);
        draw_visual(c, f, &STORY_DARK, n, w, b, ease_out(progress(b, 0.08, 0.4)), true, video);
    }
    c.restore();
    c.restore();
}

/// `gue(...)`: the asker's speech bubble over their head.
fn bubble(c: &mut Canvas, text: &str, head: (f32, f32), lift: f32, local: f32, min_top: f32) {
    let r = ease_out_back(progress(local, 0.08, 0.3));
    if r <= 0.0 {
        return;
    }
    let o = fit_text(c, &text.replace('*', ""), &Fit::new(560.0, 200.0, 54.0).min(34.0).max_lines(3).weight(700));
    set_font(c, o.size, 700, family::SANS);
    let cw = o.lines.iter().map(|m| c.measure_text(m)).fold(f32::MIN, f32::max) + 64.0;
    let h = o.lines.len() as f32 * o.lh + 44.0;
    let u = (W - 40.0 - cw / 2.0).min((40.0 + cw / 2.0).max(head.0 * W + 30.0));
    let fy = (min_top + h).max(head.1 * H - lift - 26.0);
    let p = fy - h;
    scaled(c, lerp(0.5, 1.0, r), u, fy, |c| {
        with_alpha(c, clamp01(r * 1.4), |c| {
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.45)");
            c.set_shadow_blur(24.0);
            c.set_shadow_offset(0.0, 8.0);
            c.set_fill_style("#FFFFFF");
            round_rect_path(c, u - cw / 2.0, p, cw, h, 30.0);
            c.fill();
            c.restore();
            let m = (u + cw / 2.0 - 50.0).min((u - cw / 2.0 + 50.0).max(head.0 * W));
            c.begin_path();
            c.move_to(m - 20.0, fy - 2.0);
            c.line_to(m + 20.0, fy - 2.0);
            c.line_to(m - 4.0, fy + 26.0);
            c.close_path();
            c.set_fill_style("#FFFFFF");
            c.fill();
            set_font(c, o.size, 700, family::SANS);
            c.set_text_align_str("center");
            c.set_text_baseline_str("alphabetic");
            c.set_fill_style("#0B0B0F");
            for (w, g) in o.lines.iter().enumerate() {
                c.fill_text(g, u, p + 22.0 + o.lh * (w as f32 + 0.8));
            }
        })
    });
}

/// `wue(e, t)`.
fn draw_duo(c: &mut Canvas, f: &Frame, transparent: bool) {
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let s = infos(&n);
    let i = f.t.min(f.timing.body - 0.001);
    let a = n.iter().position(|g| i >= g.start && i < g.start + g.dur).unwrap_or(0);
    let r = &n[a];
    let o = s[a];
    let l = i - r.start;
    let col = highlight(f);
    let hp = |g: i32| if g >= 0 && s[g as usize].part >= 0 { 1.0 } else { 0.0 };
    let u = lerp(hp(a as i32 - 1), hp(a as i32), ease_in_out(progress(l, 0.0, 0.5)));
    let cam = camera(r, l, Rect::FRAME);
    c.save();
    if camera_moved(&cam) {
        apply_camera(c, &cam, Rect::FRAME);
    }
    let (p, m) = draw_room(c, f, &n, &s, a, l, i, transparent);
    if u < 1.0 && !o.end && (o.reached < 0 || (a > 0 && s[a - 1].reached < 0)) {
        with_alpha(c, 1.0 - u, |c| chips(c, &n, &s, a, i, &col));
    }
    if u > 0.001 {
        board(c, f, &n, &s, a, i, u, &col, None);
    }
    if o.end {
        closing_card(c, f, r, l, &col);
    } else if o.asker && r.say.is_empty() {
        bubble(c, &r.headline, p.a, H * 0.5 / m.vis, l, if u > 0.5 { WS.1 + WS.3 + 14.0 } else { 230.0 });
    } else {
        let mut g = lerp(1500.0, WS.1 + WS.3 + 62.0, u);
        if let Some(bt) = f.banner_top {
            g = g.min(bt - 70.0);
        }
        line_captions(c, f, r, l, g, &col);
    }
    c.restore();
    post_effects(c, r, l);
    f.set_light(false);
}

/// What the voice reads and when: each line's `say` at its voice start (the
/// asker's bubble lines are silent unless they have a voice; `beats()` handles that).
pub(crate) fn beat_narration(fields: &std::collections::BTreeMap<String, serde_json::Value>) -> Vec<Narration> {
    if !field_is_true(fields, "voiceover") {
        return Vec::new();
    }
    beats(fields).into_iter().filter(|b| !b.say.is_empty()).map(|b| Narration { at: b.start + b.vo_start, text: b.say.clone() }).collect()
}

impl Preset for Duo {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "duo" }
    fn name(&self) -> &'static str { "Duo explainer" }
    fn about(&self) -> &'static str { "An asker and the AI character trade lines at a desk; a board drops down with the parts." }

    fn fields(&self) -> Vec<FieldDef> {
        fields::fields()
    }

    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("duo")
    }

    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("duo", ctx.fields).total
    }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        beat_narration(ctx.fields)
    }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        let tr = ctx.transparent;
        render_frame(ctx, c, "duo", &assets, |c, f| draw_duo(c, f, tr));
    }
}
