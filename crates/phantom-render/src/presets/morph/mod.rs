//! `morph` scene — UI morph (deobfuscated.js 96315–97296, `Yue`).
//!
//! One rounded shape on a dotted stage springs from UI state to UI state (button,
//! toggle, slider, notification, graph...) on the beat, with a cursor that clicks
//! every change.

mod fields;

use std::f32::consts::{PI, TAU};

use super::kit::{self, *};
use crate::canvas::{linear_gradient, radial_gradient};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Morph;

const UC: f32 = W / 2.0;
const LU: f32 = 930.0;

/// `Uue` / `zue`.
struct Look {
    light: bool,
    bg: &'static str,
    surface: &'static str,
    ink: &'static str,
    sub: &'static str,
    line: &'static str,
}

const DARK: Look = Look { light: false, bg: "#07070B", surface: "#F4F4F7", ink: "#0B0B10", sub: "rgba(255,255,255,0.55)", line: "rgba(255,255,255,0.07)" };
const LIGHT: Look = Look { light: true, bg: "#EEEEF2", surface: "#FFFFFF", ink: "#0B0B10", sub: "rgba(10,10,16,0.5)", line: "rgba(10,10,16,0.07)" };

/// `tU`.
const STATES: [&str; 20] =
    ["button", "pill", "toggle", "checkbox", "slider", "loader", "progress", "search", "input", "notify", "panel", "player", "graph", "message", "avatar", "tabs", "icon", "window", "logo", "word"];

#[derive(Clone, Copy, Debug)]
struct Size {
    w: f32,
    h: f32,
    r: f32,
}

/// `Wue[state]`.
fn base_size(s: &str) -> Size {
    let (w, h, r) = match s {
        "pill" => (300.0, 104.0, 52.0),
        "toggle" => (320.0, 176.0, 88.0),
        "checkbox" => (200.0, 200.0, 52.0),
        "slider" => (800.0, 96.0, 48.0),
        "loader" => (230.0, 230.0, 115.0),
        "progress" => (800.0, 76.0, 38.0),
        "search" => (860.0, 150.0, 75.0),
        "input" => (860.0, 190.0, 40.0),
        "notify" => (900.0, 250.0, 56.0),
        "panel" => (760.0, 900.0, 64.0),
        "player" => (860.0, 440.0, 60.0),
        "graph" => (880.0, 580.0, 52.0),
        "message" => (720.0, 210.0, 72.0),
        "avatar" => (300.0, 300.0, 150.0),
        "tabs" => (880.0, 156.0, 78.0),
        "icon" => (320.0, 320.0, 84.0),
        "window" => (940.0, 620.0, 40.0),
        "logo" => (380.0, 380.0, 96.0),
        "word" => (860.0, 320.0, 64.0),
        _ => (560.0, 156.0, 78.0),
    };
    Size { w, h, r }
}

/// `Ry(beat)`: the beat's state.
fn state(b: &Beat) -> &'static str {
    let t = b.visual.trim().to_lowercase();
    STATES.iter().find(|s| **s == t).copied().unwrap_or("button")
}

/// `ja(s)`: strip the `*`.
fn ja(s: &str) -> String {
    s.replace('*', "")
}

fn or<'a>(a: &'a str, d: &'a str) -> &'a str {
    if a.is_empty() { d } else { a }
}

/// `dM(v, def)`: a 0..100 number from loose text.
fn pct(e: &str, t: f32) -> f32 {
    let digits: String = e.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    let n = js_number(&serde_json::Value::String(digits));
    if n.is_finite() && !e.trim().is_empty() { n.clamp(0.0, 100.0) } else { t }
}

/// `xI(e, beat)`: the shape size for a beat (buttons and pills fit their text).
fn size_of(c: &mut Canvas, t: &Beat) -> Size {
    let n = state(t);
    let mut s = base_size(n);
    if n == "button" || n == "pill" {
        set_font(c, if n == "button" { 62.0 } else { 44.0 }, 800, family::MEME);
        let i = c.measure_text(&ja(or(&t.a, if n == "button" { "Get started" } else { "New" })));
        s.w = 900f32.min((if n == "button" { 380f32 } else { 220.0 }).max(i + if n == "button" { 170.0 } else { 130.0 }));
    }
    s
}

/// `kI`: the springy morph curve.
fn morph_spring(e: f32) -> f32 {
    if e <= 0.0 {
        0.0
    } else if e >= 1.6 {
        1.0
    } else {
        1.0 - (e * -5.2).exp() * (e * 10.5).cos()
    }
}

/// `SI(t, look, beat)`: the shape colour.
fn fill_of(f: &Frame, t: &Look, n: &Beat) -> String {
    let s = n.tag_value("fill").unwrap_or("");
    match s {
        "accent" => return f.accent[0].to_string(),
        "surface" => return t.surface.to_string(),
        "ink" => return if t.light { "#111116" } else { "#1B1B22" }.to_string(),
        _ => {}
    }
    if s.len() == 6 && s.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) {
        return format!("#{s}");
    }
    match state(n) {
        "button" | "pill" | "icon" => f.accent[0].to_string(),
        "logo" => if t.light { "#111116" } else { "#16161D" }.to_string(),
        "window" => "#101015".to_string(),
        _ => t.surface.to_string(),
    }
}

/// `TI(hex)`: is the colour dark (white text on it)?
fn is_dark(e: &str) -> bool {
    match parse_hex(e) {
        Some((r, g, b)) => r as f32 * 0.299 + g as f32 * 0.587 + b as f32 * 0.114 < 150.0,
        None => true,
    }
}

/// `Hue(a, b, k)`: blend two hex colours.
fn blend_hex(e: &str, t: &str, n: f32) -> String {
    match (parse_hex(e).filter(|_| e.len() == 7), parse_hex(t).filter(|_| t.len() == 7)) {
        (Some(a), Some(b)) => {
            let l = |x: u8, y: u8| js_round(x as f32 + (y as f32 - x as f32) * n) as i32;
            format!("rgb({},{},{})", l(a.0, b.0), l(a.1, b.1), l(a.2, b.2))
        }
        _ => if n < 0.5 { e } else { t }.to_string(),
    }
}

/// `yW(beat)`: tab names.
fn tab_names(e: &Beat) -> Vec<String> {
    or(&e.a, "Home;Search;Profile").split(';').map(str::trim).filter(|s| !s.is_empty()).take(4).map(String::from).collect()
}

/// `MI(state, size, beat)`: where the cursor clicks on the shape.
fn click_point(e: &str, t: Size, n: &Beat) -> (f32, f32) {
    match e {
        "toggle" => (t.w / 2.0 - t.h / 2.0, 0.0),
        "slider" => (-t.w / 2.0 + t.w * pct(&n.a, 72.0) / 100.0, 0.0),
        "search" | "input" => (t.w / 2.0 - 90.0, 0.0),
        "notify" => (t.w / 2.0 - 120.0, -20.0),
        "panel" => (0.0, t.h / 2.0 - 90.0),
        "player" => (0.0, t.h / 2.0 - 80.0),
        "tabs" => {
            let s = tab_names(n).len().max(1) as f32;
            let i = tab_target(n, s);
            (-t.w / 2.0 + t.w / s * (i + 0.5), 0.0)
        }
        "graph" => (t.w / 2.0 - 110.0, -t.h / 2.0 + 80.0),
        "window" => (t.w / 2.0 - 140.0, t.h / 2.0 - 90.0),
        _ => (t.w * 0.18, t.h * 0.12),
    }
}

/// `Math.min(s, Math.max(1, Number(b) || s)) - 1`.
fn tab_target(n: &Beat, s: f32) -> f32 {
    let b = js_number(&serde_json::Value::String(n.b.clone()));
    let b = if b.is_finite() && b != 0.0 { b } else { s };
    s.min(b.max(1.0)) - 1.0
}

/// `ll(e, text, x, y, size, colour, weight, family)`: centred text.
fn label(c: &mut Canvas, t: &str, x: f32, y: f32, size: f32, color: &str, weight: u16, fam: &str) {
    set_font(c, size, weight, fam);
    c.set_text_align_str("center");
    c.set_text_baseline_str("middle");
    c.set_fill_style(color);
    c.fill_text(t, x, y);
}

/// `Vue(text, t, start, end)`: typed-so-far.
fn typed(e: &str, t: f32, n: f32, s: f32) -> String {
    let len = e.chars().count();
    let i = js_round(len as f32 * clamp01((t - n) / (s - n).max(0.05))) as usize;
    e.chars().take(i).collect()
}

/// `CI(...)`: a state's content, drawn centred on (0, 0).
#[allow(clippy::too_many_arguments)]
fn content(c: &mut Canvas, f: &Frame, n: &Look, s: &Beat, i: Size, a: &str, r: f32, o: f32) {
    let l = state(s);
    let acc = f.accent;
    let h = if is_dark(a) { "#FFFFFF" } else { n.ink };
    let u = if is_dark(a) { "rgba(255,255,255,0.6)" } else { "rgba(11,11,16,0.5)" };
    let fd = o * 0.3;
    let meme = family::MEME;
    c.set_text_baseline_str("middle");
    match l {
        "button" => label(c, &ja(or(&s.a, "Get started")), 0.0, 3.0, 62.0, h, 800, meme),
        "pill" => {
            c.set_fill_style(h);
            c.begin_path();
            c.arc(-i.w / 2.0 + 52.0, 0.0, 11.0, 0.0, TAU, false);
            c.fill();
            label(c, &ja(or(&s.a, "New")), 18.0, 2.0, 44.0, h, 800, meme);
        }
        "toggle" => {
            let p = ease_in_out(progress(r, fd, 0.28));
            let m = 16.0;
            let g = i.h / 2.0 - m;
            c.set_fill_style(rgba(acc[0], p * 0.92));
            round_rect_path(c, -i.w / 2.0 + 6.0, -i.h / 2.0 + 6.0, i.w - 12.0, i.h - 12.0, i.h / 2.0);
            c.fill();
            let w = lerp(-i.w / 2.0 + m + g, i.w / 2.0 - m - g, p);
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.25)");
            c.set_shadow_blur(18.0);
            c.set_shadow_offset(0.0, 6.0);
            c.set_fill_style(if p > 0.5 { "#FFFFFF" } else if n.light { "#D9D9E0" } else { "#CFCFD8" });
            c.begin_path();
            c.arc(w, 0.0, g, 0.0, TAU, false);
            c.fill();
            c.restore();
        }
        "checkbox" => {
            let p = progress(r, fd, 0.3);
            c.set_fill_style(rgba(acc[0], ease_out(clamp01(p * 2.2))));
            round_rect_path(c, -i.w / 2.0 + 8.0, -i.h / 2.0 + 8.0, i.w - 16.0, i.h - 16.0, i.r - 8.0);
            c.fill();
            c.set_stroke_style("#FFFFFF");
            c.set_line_width(20.0);
            c.set_line_cap("round");
            c.set_line_join("round");
            let m = [[-46.0, 4.0], [-12.0, 38.0], [52.0, -36.0]];
            let g = 34f32.hypot(34.0);
            let w = 64f32.hypot(74.0);
            let y = ease_out(p) * (g + w);
            c.begin_path();
            c.move_to(m[0][0], m[0][1]);
            if y > 0.0 {
                let b = (y / g).min(1.0);
                c.line_to(lerp(m[0][0], m[1][0], b), lerp(m[0][1], m[1][1], b));
                if y > g {
                    let v = (y - g) / w;
                    c.line_to(lerp(m[1][0], m[2][0], v), lerp(m[1][1], m[2][1], v));
                }
                c.stroke();
            }
        }
        "slider" => {
            let p = pct(&s.a, 72.0) / 100.0;
            let m = lerp(0.18, p, ease_in_out(progress(r, o * 0.15, o * 0.6)));
            let g = -i.w / 2.0 + i.h / 2.0;
            let w = i.w / 2.0 - i.h / 2.0;
            let y = lerp(g, w, m);
            c.set_fill_style(if n.light { "rgba(10,10,16,0.08)" } else { "rgba(10,10,16,0.1)" });
            round_rect_path(c, g, -9.0, w - g, 18.0, 9.0);
            c.fill();
            c.set_fill_style(acc[0]);
            round_rect_path(c, g, -9.0, y - g, 18.0, 9.0);
            c.fill();
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.25)");
            c.set_shadow_blur(16.0);
            c.set_fill_style("#FFFFFF");
            c.begin_path();
            c.arc(y, 0.0, 34.0, 0.0, TAU, false);
            c.fill();
            c.restore();
            c.set_stroke_style(acc[0]);
            c.set_line_width(8.0);
            c.begin_path();
            c.arc(y, 0.0, 30.0, 0.0, TAU, false);
            c.stroke();
            label(c, &format!("{}", js_round(m * 100.0) as i32), y, -i.h / 2.0 - 54.0, 46.0, if n.light { n.ink } else { "#FFFFFF" }, 800, family::MONO);
        }
        "loader" => {
            let p = r * 7.0;
            let m = 1.1 + (r * 4.5).sin() * 0.9;
            c.set_stroke_style(if n.light { "rgba(10,10,16,0.08)" } else { "rgba(10,10,16,0.1)" });
            c.set_line_width(20.0);
            c.begin_path();
            c.arc(0.0, 0.0, i.w / 2.0 - 44.0, 0.0, TAU, false);
            c.stroke();
            c.set_stroke_style(acc[0]);
            c.set_line_cap("round");
            c.begin_path();
            c.arc(0.0, 0.0, i.w / 2.0 - 44.0, p, p + m, false);
            c.stroke();
        }
        "progress" => {
            let m = pct(&s.a, 100.0) / 100.0 * ease_in_out(progress(r, o * 0.08, o * 0.8));
            c.set_fill_style(acc[0]);
            round_rect_path(c, -i.w / 2.0 + 10.0, -i.h / 2.0 + 10.0, (i.h - 20.0).max((i.w - 20.0) * m), i.h - 20.0, (i.h - 20.0) / 2.0);
            c.fill();
            label(c, &format!("{}%", js_round(m * 100.0) as i32), 0.0, -i.h / 2.0 - 56.0, 50.0, if n.light { n.ink } else { "#FFFFFF" }, 800, family::MONO);
        }
        "search" | "input" => {
            let p = ja(or(&s.a, if l == "search" { "krypt.cc" } else { "you@mail.com" }));
            let m = typed(&p, r, o * 0.12, o * 0.7);
            let mut g = -i.w / 2.0 + 64.0;
            if l == "search" {
                c.set_stroke_style(u);
                c.set_line_width(9.0);
                c.set_line_cap("round");
                c.begin_path();
                c.arc(g + 20.0, -6.0, 22.0, 0.0, TAU, false);
                c.move_to(g + 36.0, 10.0);
                c.line_to(g + 52.0, 26.0);
                c.stroke();
                g += 92.0;
            } else if !s.b.is_empty() {
                set_font(c, 30.0, 600, meme);
                c.set_text_align_str("left");
                c.set_fill_style(u);
                c.fill_text(&ja(&s.b), g, -i.h / 2.0 + 48.0);
            }
            let w = if l == "input" && !s.b.is_empty() { 22.0 } else { 2.0 };
            set_font(c, 52.0, 700, meme);
            c.set_text_align_str("left");
            c.set_fill_style(h);
            c.fill_text(&m, g, w);
            let y = g + c.measure_text(&m) + 8.0;
            if ((r * 2.4).floor() as i64) % 2 == 0 || m.chars().count() < p.chars().count() {
                c.set_fill_style(acc[0]);
                c.fill_rect(y, w - 32.0, 6.0, 64.0);
            }
        }
        "notify" => {
            let p = -i.w / 2.0 + 48.0;
            c.set_fill_style(linear_gradient(p, -60.0, p + 120.0, 60.0, &[(0.0, acc[0]), (1.0, acc[2])]));
            round_rect_path(c, p, -60.0, 120.0, 120.0, 30.0);
            c.fill();
            let first: String = ja(or(&s.a, "K")).chars().take(1).collect::<String>().to_uppercase();
            label(c, &first, p + 60.0, 2.0, 64.0, "#FFFFFF", 900, meme);
            let g = p + 156.0;
            set_font(c, 46.0, 800, meme);
            c.set_text_align_str("left");
            c.set_fill_style(h);
            c.fill_text(&ja(or(&s.a, "Krypt")).chars().take(26).collect::<String>(), g, -30.0);
            set_font(c, 36.0, 500, meme);
            c.set_fill_style(u);
            let w = fit_text(
                c,
                &ja(or(&s.b, "Your setup is ready.")),
                &Fit::new(i.w / 2.0 + 120.0 - (g + i.w / 2.0) + 200.0, 90.0, 36.0).min(26.0).max_lines(2).weight(500).family(meme).lh(1.15),
            );
            // Xt leaves the font at the fitted size (JS keeps drawing at that font).
            set_font(c, w.size, 500, meme);
            c.set_text_align_str("left");
            c.set_fill_style(u);
            for (b, y) in w.lines.iter().enumerate() {
                c.fill_text(y, g, 26.0 + b as f32 * w.lh);
            }
            set_font(c, 30.0, 600, meme);
            c.set_text_align_str("right");
            c.fill_text("now", i.w / 2.0 - 44.0, -30.0);
        }
        "panel" => {
            let p = i.h * 0.52;
            c.save();
            round_rect_path(c, -i.w / 2.0 + 22.0, -i.h / 2.0 + 22.0, i.w - 44.0, p, i.r - 18.0);
            c.clip();
            c.set_fill_style(linear_gradient(-i.w / 2.0, -i.h / 2.0, i.w / 2.0, -i.h / 2.0 + p, &[(0.0, acc[0]), (0.55, acc[1]), (1.0, acc[2])]));
            c.fill_rect(-i.w / 2.0, -i.h / 2.0, i.w, p + 40.0);
            let g = lerp(-i.w, i.w, (r / o.max(0.5)) % 1.0);
            c.set_fill_style(linear_gradient(g - 200.0, 0.0, g + 200.0, 0.0, &[(0.0, "rgba(255,255,255,0)"), (0.5, "rgba(255,255,255,0.22)"), (1.0, "rgba(255,255,255,0)")]));
            c.fill_rect(-i.w / 2.0, -i.h / 2.0, i.w, p + 40.0);
            c.restore();
            let y = -i.h / 2.0 + p + 100.0;
            let b = fit_text(c, &ja(or(&s.a, "Your new setup")), &Fit::new(i.w - 110.0, 140.0, 60.0).min(36.0).max_lines(2).weight(800).family(meme).lh(1.1));
            set_font(c, b.size, 800, meme);
            c.set_text_align_str("left");
            c.set_text_baseline_str("middle");
            c.set_fill_style(h);
            for (x, v) in b.lines.iter().enumerate() {
                c.fill_text(v, -i.w / 2.0 + 56.0, y + x as f32 * b.lh);
            }
            set_font(c, 36.0, 500, meme);
            c.set_fill_style(u);
            c.fill_text(&ja(or(&s.b, "Ready in one click")), -i.w / 2.0 + 56.0, y + b.lines.len() as f32 * b.lh + 16.0);
            c.set_fill_style(acc[0]);
            round_rect_path(c, -i.w / 2.0 + 40.0, i.h / 2.0 - 140.0, i.w - 80.0, 100.0, 50.0);
            c.fill();
            label(c, "Open", 0.0, i.h / 2.0 - 88.0, 44.0, "#FFFFFF", 800, meme);
        }
        "player" => {
            let p = i.h - 150.0;
            let m = -i.w / 2.0 + 44.0;
            c.set_fill_style(linear_gradient(m, -i.h / 2.0, m + p, -i.h / 2.0 + p, &[(0.0, acc[2]), (1.0, acc[0])]));
            round_rect_path(c, m, -i.h / 2.0 + 40.0, p, p, 28.0);
            c.fill();
            let w = m + p + 40.0;
            set_font(c, 48.0, 800, meme);
            c.set_text_align_str("left");
            c.set_fill_style(h);
            c.fill_text(&ja(or(&s.a, "Night drive")).chars().take(18).collect::<String>(), w, -i.h / 2.0 + 100.0);
            set_font(c, 36.0, 500, meme);
            c.set_fill_style(u);
            c.fill_text(&ja(or(&s.b, "Krypt")).chars().take(22).collect::<String>(), w, -i.h / 2.0 + 152.0);
            for v in 0..4 {
                let vf = v as f32;
                let x = 18.0 + (r * (5.0 + vf * 1.7) + vf).sin().abs() * 34.0;
                c.set_fill_style(acc[0]);
                round_rect_path(c, w + vf * 26.0, -i.h / 2.0 + 250.0 - x, 16.0, x, 6.0);
                c.fill();
            }
            let y = i.h / 2.0 - 62.0;
            let b = (0.2 + r / (o * 3.0).max(1.0)) % 1.0;
            c.set_fill_style(if n.light { "rgba(10,10,16,0.1)" } else { "rgba(10,10,16,0.12)" });
            round_rect_path(c, -i.w / 2.0 + 44.0, y - 7.0, i.w - 88.0, 14.0, 7.0);
            c.fill();
            c.set_fill_style(acc[0]);
            round_rect_path(c, -i.w / 2.0 + 44.0, y - 7.0, (i.w - 88.0) * b, 14.0, 7.0);
            c.fill();
            c.begin_path();
            c.arc(-i.w / 2.0 + 44.0 + (i.w - 88.0) * b, y, 16.0, 0.0, TAU, false);
            c.fill();
        }
        "graph" => {
            let p: Vec<f32> = or(&s.a, "3,5,4,8,12")
                .split(|ch: char| ch == ',' || ch == ';' || ch.is_whitespace())
                .map(|x| js_number(&serde_json::Value::String(x.to_string())))
                .filter(|x| x.is_finite())
                .take(12)
                .collect();
            let m = if p.len() >= 2 { p } else { vec![3.0, 5.0, 4.0, 8.0, 12.0] };
            let g = m.iter().copied().fold(f32::INFINITY, f32::min);
            let w = m.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let (y0, b0) = (-i.w / 2.0 + 70.0, i.w / 2.0 - 70.0);
            let v = i.h / 2.0 - 70.0;
            let x = -i.h / 2.0 + 120.0;
            let k: Vec<(f32, f32)> = m
                .iter()
                .enumerate()
                .map(|(pi, fv)| (lerp(y0, b0, pi as f32 / (m.len() - 1) as f32), lerp(v, x, if w > g { (fv - g) / (w - g) } else { 0.5 })))
                .collect();
            let sp = ease_in_out(progress(r, o * 0.05, o * 0.75));
            let tt = sp * (k.len() - 1) as f32;
            c.set_stroke_style(if n.light { "rgba(10,10,16,0.07)" } else { "rgba(10,10,16,0.09)" });
            c.set_line_width(3.0);
            for fi in 0..4 {
                let py = lerp(v, x, fi as f32 / 3.0);
                c.begin_path();
                c.move_to(y0, py);
                c.line_to(b0, py);
                c.stroke();
            }
            let trace = |c: &mut Canvas| -> f32 {
                c.begin_path();
                c.move_to(k[0].0, k[0].1);
                let mut fpos = 0.0;
                for pi in 1..k.len() {
                    if (pi - 1) as f32 >= tt {
                        break;
                    }
                    let nn = (tt - (pi - 1) as f32).min(1.0);
                    c.line_to(lerp(k[pi - 1].0, k[pi].0, nn), lerp(k[pi - 1].1, k[pi].1, nn));
                    fpos = (pi - 1) as f32 + nn;
                }
                fpos
            };
            let mm = trace(c);
            let cx = lerp(k[mm.floor() as usize].0, k[(mm.ceil() as usize).min(k.len() - 1)].0, mm % 1.0);
            c.line_to(cx, v);
            c.line_to(k[0].0, v);
            c.close_path();
            c.set_fill_style(linear_gradient(0.0, x, 0.0, v, &[(0.0, &rgba(acc[0], 0.3)), (1.0, &rgba(acc[0], 0.0))]));
            c.fill();
            trace(c);
            c.set_stroke_style(acc[0]);
            c.set_line_width(12.0);
            c.set_line_join("round");
            c.set_line_cap("round");
            c.stroke();
            let ip = k[(js_round(mm) as usize).min(k.len() - 1)];
            if sp > 0.98 {
                c.set_fill_style("#FFFFFF");
                c.begin_path();
                c.arc(ip.0, ip.1, 18.0, 0.0, TAU, false);
                c.fill();
                c.set_stroke_style(acc[0]);
                c.set_line_width(8.0);
                c.stroke();
            }
            set_font(c, 40.0, 800, family::MONO);
            c.set_text_align_str("left");
            c.set_fill_style(h);
            c.fill_text(&format!("{}", js_round(lerp(m[0], m[m.len() - 1], sp)) as i64), y0, -i.h / 2.0 + 62.0);
        }
        "message" => {
            if r < o * 0.32 {
                for mi in 0..3 {
                    let mf = mi as f32;
                    let g = -(r * 12.0 - mf * 0.9).sin().max(0.0) * 14.0;
                    c.set_fill_style(u);
                    c.begin_path();
                    c.arc(-40.0 + mf * 40.0, g, 14.0, 0.0, TAU, false);
                    c.fill();
                }
            } else {
                let m = fit_text(c, &ja(or(&s.a, "did you try it yet?")), &Fit::new(i.w - 110.0, i.h - 60.0, 54.0).min(32.0).max_lines(2).weight(700).family(meme).lh(1.15));
                set_font(c, m.size, 700, meme);
                c.set_text_baseline_str("middle");
                c.set_text_align_str("center");
                c.set_fill_style(h);
                let g = -((m.lines.len() as f32 - 1.0) * m.lh) / 2.0;
                for (y, w) in m.lines.iter().enumerate() {
                    c.fill_text(w, 0.0, g + y as f32 * m.lh);
                }
            }
        }
        "avatar" => {
            c.set_fill_style(linear_gradient(-i.w / 2.0, -i.h / 2.0, i.w / 2.0, i.h / 2.0, &[(0.0, acc[1]), (1.0, acc[0])]));
            c.begin_path();
            c.arc(0.0, 0.0, i.w / 2.0 - 14.0, 0.0, TAU, false);
            c.fill();
            label(c, &ja(or(&s.a, "KR")).chars().take(2).collect::<String>().to_uppercase(), 0.0, 4.0, 104.0, "#FFFFFF", 900, meme);
            let m = ease_out(progress(r, fd, 0.25));
            c.set_fill_style("#22C55E");
            c.set_stroke_style(a);
            c.set_line_width(12.0);
            c.begin_path();
            c.arc(i.w * 0.33, i.h * 0.33, m * 34.0, 0.0, TAU, false);
            c.fill();
            if m > 0.01 {
                c.stroke();
            }
        }
        "tabs" => {
            let p = tab_names(s);
            let m = p.len().max(1) as f32;
            let g = tab_target(s, m);
            let w = (i.w - 24.0) / m;
            let y = ease_in_out(progress(r, fd, 0.3));
            let b = lerp(0.0, g, y);
            c.set_fill_style(acc[0]);
            round_rect_path(c, -i.w / 2.0 + 12.0 + b * w, -i.h / 2.0 + 12.0, w, i.h - 24.0, (i.h - 24.0) / 2.0);
            c.fill();
            for (x, v) in p.iter().enumerate() {
                let k = (1.0 - (b - x as f32).abs()).max(0.0);
                label(c, v, -i.w / 2.0 + 12.0 + w * (x as f32 + 0.5), 2.0, 42.0, if k > 0.5 { "#FFFFFF" } else { u }, 800, meme);
            }
        }
        "icon" => {
            c.set_fill_style(linear_gradient(0.0, -i.h / 2.0, 0.0, i.h / 2.0, &[(0.0, "rgba(255,255,255,0.22)"), (0.5, "rgba(255,255,255,0)")]));
            round_rect_path(c, -i.w / 2.0, -i.h / 2.0, i.w, i.h, i.r);
            c.fill();
            let m = ja(or(&s.a, "K"));
            let g = fit_text(c, &m, &Fit::new(i.w - 70.0, i.h - 80.0, if m.chars().count() <= 2 { 190.0 } else { 90.0 }).min(40.0).max_lines(1).weight(900).family(meme));
            label(c, &m, 0.0, 8.0, g.size, "#FFFFFF", 900, meme);
        }
        "window" => {
            // NOTE: the screen recording (video field) is not decoded here; the
            // original's no-video fallback (placeholder rows) is drawn instead.
            for p in 0..4 {
                c.set_fill_style("rgba(255,255,255,0.08)");
                round_rect_path(c, -i.w / 2.0 + 50.0, -i.h / 2.0 + 110.0 + p as f32 * 120.0, (i.w - 100.0) * if p % 2 == 1 { 0.6 } else { 0.85 }, 70.0, 20.0);
                c.fill();
            }
            for (m, p) in ["#FF5F57", "#FEBC2E", "#28C840"].iter().enumerate() {
                c.set_fill_style(*p);
                c.begin_path();
                c.arc(-i.w / 2.0 + 40.0 + m as f32 * 34.0, -i.h / 2.0 + 28.0, 11.0, 0.0, TAU, false);
                c.fill();
            }
        }
        "logo" => {
            if f.logo.is_some() {
                logo(c, f, 0.0, 0.0, i.w * 0.62);
            } else {
                label(c, &ja(or(&s.a, "K")).chars().take(2).collect::<String>(), 0.0, 6.0, 180.0, "#FFFFFF", 900, meme);
            }
        }
        "word" => {
            let p = accent_words(or(&s.a, "DONE"));
            let m = p.iter().map(|y| y.text.as_str()).collect::<Vec<_>>().join(" ");
            let g = fit_text(c, &m, &Fit::new(i.w - 90.0, i.h - 70.0, 200.0).min(60.0).max_lines(2).weight(900).family(meme).lh(1.02));
            c.set_text_align_str("center");
            c.set_text_baseline_str("middle");
            let w = -((g.lines.len() as f32 - 1.0) * g.lh) / 2.0;
            for (b, y) in g.lines.iter().enumerate() {
                set_font(c, g.size, 900, meme);
                let v = p.iter().any(|x| x.accent && y.contains(&x.text));
                c.set_fill_style(if v { acc[0] } else { h });
                c.fill_text(y, 0.0, w + b as f32 * g.lh + 4.0);
            }
        }
        _ => {}
    }
}

/// `Gue(x, y, press)`: the pointer.
fn pointer(c: &mut Canvas, t: f32, n: f32, s: f32) {
    c.save();
    c.translate(t, n);
    let i = (1.0 - s * 0.16) * 1.35;
    c.scale(i, i);
    c.begin_path();
    c.move_to(0.0, 0.0);
    c.line_to(0.0, 62.0);
    c.line_to(15.0, 48.0);
    c.line_to(26.0, 72.0);
    c.line_to(37.0, 67.0);
    c.line_to(26.0, 44.0);
    c.line_to(46.0, 44.0);
    c.close_path();
    c.set_shadow_color("rgba(0,0,0,0.35)");
    c.set_shadow_blur(14.0);
    c.set_shadow_offset(0.0, 5.0);
    c.set_fill_style("#FFFFFF");
    c.fill();
    c.set_shadow_color("transparent");
    c.set_line_width(4.0);
    c.set_line_join("round");
    c.set_stroke_style("#0B0B10");
    c.stroke();
    c.restore();
}

/// `que(...)`: the stage: flat colour, drifting dot grid, accent glow behind the shape.
fn stage(c: &mut Canvas, f: &Frame, n: &Look, s: Size, i: f32, transparent: bool) {
    if !transparent {
        c.set_fill_style(n.bg);
        c.fill_rect(0.0, 0.0, W, H);
    }
    c.set_fill_style(n.line);
    let a = 54.0;
    let r = f.t * 6.0 % a;
    let mut cy = -a;
    while cy < H + a {
        let mut h = 0.0;
        while h < W + a {
            c.fill_rect(h - r, cy + r, 4.0, 4.0);
            h += a;
        }
        cy += a;
    }
    let o = s.w.max(s.h) * (0.9 + i * 0.06);
    c.set_fill_style(radial_gradient(UC, LU, 0.0, UC, LU, o, &[(0.0, &rgba(f.accent[1], if n.light { 0.18 } else { 0.26 })), (1.0, &rgba(f.accent[1], 0.0))]));
    c.fill_rect(0.0, 0.0, W, H);
}

/// `Kue(...)`: the optional title at the top.
fn title(c: &mut Canvas, f: &Frame, n: &Look, s: &str) {
    let i = accent_words(s);
    if i.is_empty() {
        return;
    }
    let a = i.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
    let r = fit_text(c, &a, &Fit::new(900.0, 240.0, 74.0).min(40.0).max_lines(3).weight(800).family(family::MEME).lh(1.12));
    set_font(c, r.size, 800, family::MEME);
    c.set_text_align_str("left");
    c.set_text_baseline_str("middle");
    let o = c.measure_text(" ");
    let mut l = 0;
    for (h, line) in r.lines.iter().enumerate() {
        let u = line.split_whitespace().count();
        let fw = &i[l.min(i.len())..(l + u).min(i.len())];
        l += u;
        let p = fw.iter().map(|w| c.measure_text(&w.text)).sum::<f32>() + o * (fw.len() as f32 - 1.0);
        let mut m = UC - p / 2.0;
        for g in fw {
            c.set_fill_style(if g.accent { f.accent[1] } else if n.light { n.ink } else { "#FFFFFF" });
            c.fill_text(&g.text, m, 330.0 + h as f32 * r.lh);
            m += c.measure_text(&g.text) + o;
        }
    }
}

/// `Yue(e, t)`.
fn draw_morph(c: &mut Canvas, f: &Frame, transparent: bool) {
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let i = n.iter().position(|b| s >= b.start && s < b.start + b.dur).unwrap_or(0);
    let a = &n[i];
    let r = s - a.start;
    let o = if f.text("look") == "light" { &LIGHT } else { &DARK };
    let l = f.is_true("loop");
    let cprev = if i > 0 { Some(&n[i - 1]) } else if l && n.len() > 1 { n.last() } else { None };
    let bpm = field_num(f.fields, "bpm", 120.0);
    let bpm = if bpm == 0.0 { 120.0 } else { bpm };
    let u = 60.0 / bpm.clamp(50.0, 200.0);
    let fb = (-(s % u / 0.11)).exp();
    let p = size_of(c, a);
    let m = cprev.map_or(Size { w: 0.0, h: 0.0, r: 0.0 }, |b| size_of(c, b));
    let g = cprev.is_some() && (i != 0 || l);
    let w = if g { morph_spring(r / 0.5) } else { ease_out(progress(r, 0.0, 0.45)) };
    let y = if g { morph_spring((r - 0.04).max(0.0) / 0.5) } else { w };
    let b = if g { ease_in_out(progress(r, 0.0, 0.36)) } else { 1.0 };
    let v = Size { w: lerp(m.w, p.w, w), h: lerp(m.h, p.h, y), r: lerp(m.r, p.r, b) };
    let x = fill_of(f, o, a);
    let k = cprev.map_or(x.clone(), |b| fill_of(f, o, b));
    let sfill = blend_hex(&k, &x, ease_in_out(progress(r, 0.02, 0.3)));
    let cam = camera(a, r, Rect::FRAME);
    c.save();
    if camera_moved(&cam) {
        apply_camera(c, &cam, Rect::FRAME);
    }
    stage(c, f, o, v, fb, transparent);
    let sc = 1.0 + fb * 0.012;
    c.save();
    c.translate(UC, LU);
    c.scale(sc, 2.0 - sc);
    c.save();
    c.set_shadow_color(if o.light { "rgba(20,20,40,0.18)" } else { "rgba(0,0,0,0.6)" });
    c.set_shadow_blur(70.0);
    c.set_shadow_offset(0.0, 26.0);
    c.set_fill_style(sfill.as_str());
    // JS roundRect clamps a radius larger than half the side; keep it valid here.
    let rr = v.r.max(0.0).min(v.w.max(1.0) / 2.0).min(v.h.max(1.0) / 2.0);
    round_rect_path(c, -v.w / 2.0, -v.h / 2.0, v.w.max(1.0), v.h.max(1.0), rr);
    c.fill();
    c.restore();
    c.save();
    round_rect_path(c, -v.w / 2.0, -v.h / 2.0, v.w.max(1.0), v.h.max(1.0), rr);
    c.clip();
    if let (Some(pb), true) = (cprev, g) {
        let q = progress(r, 0.0, 0.14);
        if q < 1.0 {
            with_alpha(c, 1.0 - q, |c| {
                c.save();
                c.scale(lerp(1.0, 0.86, q), lerp(1.0, 0.86, q));
                content(c, f, o, pb, m, &k, pb.dur, pb.dur);
                c.restore();
            });
        }
    }
    let mm = ease_out(progress(r, if g { 0.14 } else { 0.2 }, 0.24));
    with_alpha(c, mm, |c| {
        c.save();
        let q = lerp(0.9, 1.0, mm);
        c.scale(q, q);
        content(c, f, o, a, p, &x, r, a.dur);
        c.restore();
    });
    c.restore();
    c.restore();
    let cw = accent_words(&a.headline);
    if !cw.is_empty() {
        let txt = cw.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
        let ia = ease_out(progress(r, 0.18, 0.25));
        with_alpha(c, ia, |c| {
            set_font(c, 46.0, 700, family::MEME);
            c.set_text_align_str("center");
            c.set_text_baseline_str("middle");
            c.set_fill_style(if cw.iter().any(|w| w.accent) { f.accent[1] } else { o.sub });
            c.fill_text(&txt, UC, LU + p.h / 2.0 + 96.0 + (1.0 - ia) * 16.0);
        });
    }
    title(c, f, o, &f.text("title"));
    if f.is_true("counter") {
        set_font(c, 32.0, 700, family::MONO);
        c.set_text_align_str("center");
        c.set_text_baseline_str("middle");
        c.set_fill_style(o.sub);
        c.fill_text(&format!("{:02} / {:02}", i + 1, n.len()), UC, 1520.0);
    }
    if !matches!(f.fields.get("cursor"), Some(serde_json::Value::Bool(false))) {
        let cp = click_point(state(a), p, a);
        let target = (UC + cp.0, LU + cp.1);
        let fp = match cprev {
            Some(pb) if g => {
                let q = click_point(state(pb), m, pb);
                Some((UC + q.0, LU + q.1))
            }
            _ => None,
        };
        let pp = fp.unwrap_or((UC + 300.0, LU + 520.0));
        let clicked = fp.is_some() && !a.has_tag("noclick");
        let e = ease_out(progress(r, 0.1, 0.4));
        let j = (pp.0 + e * 70.0, pp.1 + e * 90.0);
        let z = if i == n.len() - 1 && !l { 0.0 } else { ease_in_out(progress(r, (a.dur - 0.5).max(0.15), 0.42)) };
        let hx = lerp(j.0, target.0, z);
        let gy = lerp(j.1, target.1, z);
        if clicked {
            let wq = progress(r, 0.0, 0.42);
            if wq < 1.0 {
                c.set_stroke_style(rgba(if o.light { "#0B0B10" } else { "#FFFFFF" }, (1.0 - wq) * 0.5));
                c.set_line_width(6.0);
                c.begin_path();
                c.arc(pp.0, pp.1, lerp(16.0, 96.0, ease_out(wq)), 0.0, TAU, false);
                c.stroke();
            }
        }
        let press = if clicked { (PI * clamp01(r / 0.14)).sin() } else { 0.0 };
        with_alpha(c, if i == 0 && !g { ease_out(progress(r, 0.15, 0.3)) } else { 1.0 }, |c| pointer(c, hx, gy, press));
    }
    c.restore();
    post_effects(c, a, r);
    f.set_light(o.light);
}

impl Preset for Morph {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "morph" }
    fn name(&self) -> &'static str { "UI morph" }
    fn about(&self) -> &'static str { "One shape springs through UI states on the beat while a cursor clicks each change." }

    fn fields(&self) -> Vec<FieldDef> {
        fields::fields()
    }

    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("morph")
    }

    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("morph", ctx.fields).total
    }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        super::duo::beat_narration(ctx.fields)
    }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        let tr = ctx.transparent;
        render_frame(ctx, c, "morph", &assets, |c, f| draw_morph(c, f, tr));
    }
}
