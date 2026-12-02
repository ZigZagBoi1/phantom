//! Props of the stickman scene: parsing (`YA`, `u3`, `f3`), the screen panel (`$b`),
//! bubbles / signs (`p3`) and the props behind (`Ahe`) and in front of (`_he`) the figures.

use std::f32::consts::PI;

use super::super::kit::{self, ease_in_out, ease_out, ease_out_back, lerp, progress, Fit};
use super::figure::{ink_rect, kn, la, mo, p, ti, Joints, Look, Slot, FLOOR, OUTLINE, SEATED, TORSO};
use super::figure::P;
use crate::canvas::linear_gradient;
use crate::{Canvas, W};

/// `iU`: prop kinds.
const KINDS: [&str; 29] = [
    "desk", "laptop", "monitor", "screen", "phone", "chart", "sign", "bubble", "think", "bulb", "question", "exclaim", "sweat", "robot", "coffee", "clock", "zzz",
    "fire", "arrow", "rule", "fact", "vote", "torch", "bottle", "bag", "key", "food", "money", "tear",
];
/// `Mhe`: props that push a lone figure to the left.
const WIDE_PROPS: [&str; 7] = ["desk", "laptop", "monitor", "chart", "robot", "fire", "coffee"];

#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub kind: String,
    pub who: usize,
    pub value: String,
}

/// `YA(props)`.
pub fn parse_props(e: &str) -> Vec<Prop> {
    let mut out = Vec::new();
    for n in e.split(';') {
        let mut s = n.trim();
        if s.is_empty() {
            continue;
        }
        let mut who = 0;
        let lower = s.to_ascii_lowercase();
        let b = lower.as_bytes();
        if b.len() >= 2 && matches!(b[0], b'a' | b'b' | b'c') {
            let rest = &s[1..];
            let rt = rest.trim_start();
            if let Some(after) = rt.strip_prefix(':') {
                who = (b[0] - b'a') as usize;
                s = after.trim_start();
            }
        }
        let (k, v) = match s.find('=') {
            Some(r) => (s[..r].trim().to_lowercase(), s[r + 1..].trim().to_string()),
            None => (s.trim().to_lowercase(), String::new()),
        };
        if KINDS.contains(&k.as_str()) {
            out.push(Prop { kind: k, who, value: v });
        }
    }
    out
}

/// `fg(visual)`: the three figures' poses.
pub fn poses(e: &str) -> [String; 3] {
    let parts: Vec<String> = e.split('/').map(|o| o.trim().to_lowercase()).collect();
    let ok = |s: &str| super::figure::POSES.contains(&s);
    let t = parts[0].clone();
    let i = if ok(&t) { t } else { "idle".into() };
    let a = match parts.get(1) {
        None => i.clone(),
        Some(n) if ok(n) => n.clone(),
        _ => "idle".into(),
    };
    let r = match parts.get(2) {
        None => {
            if parts.get(1).is_none() { i.clone() } else { "idle".into() }
        }
        Some(s) if ok(s) => s.clone(),
        _ => "idle".into(),
    };
    [i, a, r]
}

/// `u3(beat, n)`: the beat's props plus the ones its poses bring.
pub fn beat_props(props_col: &str, visual: &str, t: usize) -> Vec<Prop> {
    let mut n = parse_props(props_col);
    let s = poses(visual);
    for i in 0..t.min(3) {
        let has = |n: &Vec<Prop>, k: &str| n.iter().any(|c| c.who == i && c.kind == k);
        let add = |n: &mut Vec<Prop>, k: &str| n.push(Prop { kind: k.into(), who: i, value: String::new() });
        if s[i] == "type" && !has(&n, "desk") && !has(&n, "laptop") && !has(&n, "monitor") {
            add(&mut n, "laptop");
        }
        if s[i] == "phone" && !has(&n, "phone") {
            add(&mut n, "phone");
        }
        if s[i] == "sleep" && !has(&n, "zzz") {
            add(&mut n, "zzz");
        }
        if (has(&n, "laptop") || has(&n, "monitor")) && !has(&n, "desk") {
            add(&mut n, "desk");
        }
    }
    n.into_iter().filter(|i| i.who < t).collect()
}

/// `f3(props, n)`: where the figures stand.
pub fn slots(e: &[Prop], t: usize) -> Vec<Slot> {
    let screen = e.iter().any(|a| a.kind == "screen");
    let sl = |x: f32, s: f32| Slot { x, s };
    let v = if t > 2 {
        if screen { vec![sl(130.0, 0.46), sl(540.0, 0.46), sl(950.0, 0.46)] } else { vec![sl(190.0, 0.76), sl(540.0, 0.78), sl(890.0, 0.76)] }
    } else if t > 1 {
        if screen { vec![sl(170.0, 0.55), sl(900.0, 0.55)] } else { vec![sl(250.0, 0.86), sl(740.0, 0.86)] }
    } else if screen {
        vec![sl(190.0, 0.6)]
    } else {
        vec![sl(if e.iter().any(|a| WIDE_PROPS.contains(&a.kind.as_str())) { 320.0 } else { 540.0 }, 1.08)]
    };
    v.into_iter().take(t).collect()
}

/// What the prop painters need (`{env, L, local, t, slots, joints, wasSeated}`).
pub struct Stage<'a> {
    pub l: &'a Look,
    pub local: f32,
    pub t: f32,
    pub boil: f32,
    pub slots: &'a [Slot],
    pub joints: &'a [Joints],
    pub was_seated: [bool; 3],
}

/// `ir(slot, dx, dy)`.
fn ir(e: Slot, t: f32, n: f32) -> P {
    p(e.x + t * e.s, FLOOR - n * e.s)
}

/// `$b`: a screen panel. NOTE: the screen recording frames are not available to the
/// renderer, so the panel always shows the JS fallback (a mock app with text bars).
#[allow(clippy::too_many_arguments)]
fn screen(c: &mut Canvas, st: &Stage, x: f32, y: f32, w: f32, h: f32, _value: &str, seed: f32) {
    let l = st.l;
    c.save();
    kit::round_rect_path(c, x, y, w, h, w.min(h) * 0.05);
    c.clip();
    c.set_fill_style("#12151C");
    c.fill_rect(x, y, w, h);
    c.set_fill_style("rgba(255,255,255,0.08)");
    c.fill_rect(x, y, w, h * 0.12);
    for k in 0..4 {
        let kf = k as f32;
        c.set_fill_style(if k == 1 { l.hi.as_str() } else { "rgba(255,255,255,0.22)" });
        let m = w * (0.35 + mo(seed + kf, 1.0).abs() * 0.4);
        kit::round_rect_path(c, x + w * 0.08, y + h * (0.24 + kf * 0.17), m, h * 0.07, h * 0.03);
        c.fill();
    }
    c.restore();
    ti(c, l.ink, (l.lw * 0.55).max(4.0));
    kit::round_rect_path(c, x, y, w, h, w.min(h) * 0.05);
    c.stroke();
}

/// `oW`: a wobbly ellipse outline.
fn cloud(x: f32, y: f32, rx: f32, ry: f32, n: usize) -> Vec<P> {
    (0..=n)
        .map(|r| {
            let o = r as f32 / n as f32 * PI * 2.0;
            p(x + o.cos() * rx * (1.0 + (o * 5.0).sin() * 0.06), y + o.sin() * ry * (1.0 + (o * 5.0).sin() * 0.06))
        })
        .collect()
}

/// `p3`: speech bubble, thought bubble or held sign.
#[allow(clippy::too_many_arguments)]
fn bubble(c: &mut Canvas, st: &Stage, text: &str, at: P, max_w: f32, kind: &str, tail: Option<P>, o: f32) {
    let l = st.l;
    let mut s = text.replace('*', "").trim().to_string();
    if s.is_empty() && kind == "think" {
        s = "...".into();
    }
    if s.is_empty() {
        return;
    }
    let h = kit::fit_text(c, &s, &Fit::new(max_w, 220.0, 60.0).min(30.0).max_lines(3).weight(800).family(kit::family::MEME).lh(1.12));
    kit::set_font(c, h.size, 800, kit::family::MEME);
    let f = h.lines.iter().map(|m| c.measure_text(m)).fold(0.0f32, f32::max) + 70.0;
    let ph = h.lines.len() as f32 * h.lh + 46.0;
    let boil = st.boil;
    kit::with_alpha(c, kit::clamp01(o * 3.0), |c| {
        kit::scaled(c, lerp(0.6, 1.0, ease_out_back(kit::clamp01(o))), at.x, at.y, |c| {
            ti(c, l.ink, (l.lw * 0.5).max(5.0));
            c.set_fill_style(if kind == "sign" { l.hi.as_str() } else { l.bg });
            if kind == "think" {
                c.begin_path();
                c.ellipse(at.x, at.y, f / 2.0 + 24.0, ph / 2.0 + 18.0, 0.0, 0.0, PI * 2.0, false);
                c.fill();
                kn(c, &cloud(at.x, at.y, f / 2.0 + 24.0, ph / 2.0 + 18.0, 14), 31.0, 3.0, boil);
                if let Some(r) = tail {
                    for m in 1..=2 {
                        let mf = m as f32;
                        let g = p(lerp(at.x, r.x, 0.55 + mf * 0.18), lerp(at.y + ph / 2.0, r.y, 0.55 + mf * 0.18));
                        c.begin_path();
                        c.arc(g.x, g.y, 16.0 - mf * 5.0, 0.0, PI * 2.0, false);
                        c.set_fill_style(l.bg);
                        c.fill();
                        c.stroke();
                    }
                }
            } else {
                kit::round_rect_path(c, at.x - f / 2.0, at.y - ph / 2.0, f, ph, if kind == "sign" { 10.0 } else { 30.0 });
                c.fill();
                if let (Some(r), "bubble") = (tail, kind) {
                    c.begin_path();
                    c.move_to(at.x - 26.0, at.y + ph / 2.0 - 4.0);
                    c.line_to(r.x, r.y);
                    c.line_to(at.x + 14.0, at.y + ph / 2.0 - 4.0);
                    c.fill();
                    kn(c, &[p(at.x - 26.0, at.y + ph / 2.0), r, p(at.x + 14.0, at.y + ph / 2.0)], 33.0, 1.5, boil);
                }
                ink_rect(c, at.x - f / 2.0, at.y - ph / 2.0, f, ph, 32.0, 2.5, boil);
            }
            kit::set_font(c, h.size, 800, kit::family::MEME);
            c.set_fill_style(if kind == "sign" { "#111" } else { l.ink });
            c.set_text_align_str("center");
            for (g, m) in h.lines.iter().enumerate() {
                c.fill_text(m, at.x, at.y - ph / 2.0 + 23.0 + h.lh * (g as f32 + 0.8));
            }
        })
    });
}

fn find<'a>(n: &'a [Prop], who: usize, k: &str) -> Option<&'a Prop> {
    n.iter().find(|y| y.who == who && y.kind == k)
}

/// `Ahe`: wall screen, clock, chairs, backpack, chart, desk, monitor, laptop.
pub fn props_behind(c: &mut Canvas, st: &Stage, n: &[Prop], poses: &[String]) {
    let (i, a, boil) = (st.l, st.local, st.boil);
    let r = (i.lw * 0.7).max(5.0);
    if let Some(sc) = n.iter().find(|h| h.kind == "screen") {
        let k = ease_out(progress(a, 0.0, 0.25));
        kit::scaled(c, lerp(0.94, 1.0, k), W / 2.0, 790.0, |c| screen(c, st, 60.0, 520.0, 960.0, 540.0, &sc.value, 3.0));
    }
    if n.iter().any(|l| l.kind == "clock") {
        let l = p(905.0, 700.0);
        ti(c, i.ink, r);
        c.set_fill_style(i.bg);
        c.begin_path();
        c.arc(l.x, l.y, 70.0, 0.0, PI * 2.0, false);
        c.fill();
        kn(c, &cloud(l.x, l.y, 70.0, 70.0, 16), 41.0, 2.0, boil);
        let k = st.t * 6.0;
        kn(c, &[l, p(l.x + k.sin() * 52.0, l.y - k.cos() * 52.0)], 42.0, 0.0, boil);
        kn(c, &[l, p(l.x + (k / 12.0).sin() * 34.0, l.y - (k / 12.0).cos() * 34.0)], 43.0, 0.0, boil);
    }
    for (ci, l) in st.slots.iter().enumerate() {
        let l = *l;
        let cf = ci as f32;
        let u = |k: &str| find(n, ci, k);
        ti(c, i.ink, r * l.s);
        if poses.get(ci).is_some_and(|s| SEATED.contains(&s.as_str())) || (st.was_seated[ci] && a < 0.25) {
            let w = ir(l, 0.0, 122.0);
            kn(c, &[p(w.x - l.s * 70.0, w.y), p(w.x + l.s * 60.0, w.y)], 50.0 + cf, 1.5, boil);
            kn(c, &[p(w.x - l.s * 66.0, w.y), ir(l, -70.0, 0.0)], 51.0 + cf, 1.5, boil);
            kn(c, &[p(w.x + l.s * 52.0, w.y), ir(l, 56.0, 0.0)], 52.0 + cf, 1.5, boil);
            kn(c, &[p(w.x - l.s * 70.0, w.y), ir(l, -80.0, 330.0)], 53.0 + cf, 1.5, boil);
        }
        let f = st.joints.get(ci);
        if let (Some(_), Some(f)) = (u("bag"), f) {
            let w = (f.neck.x - f.hip.x) / TORSO / l.s;
            let y = (f.neck.y - f.hip.y) / TORSO / l.s;
            let b = p(lerp(f.hip.x, f.neck.x, 0.55) - l.s * 62.0, lerp(f.hip.y, f.neck.y, 0.55));
            c.save();
            c.translate(b.x, b.y);
            c.rotate(w.atan2(-y));
            kit::round_rect_path(c, l.s * -52.0, l.s * -95.0, l.s * 92.0, l.s * 190.0, l.s * 26.0);
            c.set_fill_style("#7A5230");
            c.fill();
            c.set_line_width((r * 0.6 * l.s).max(3.0));
            c.set_stroke_style(OUTLINE);
            c.stroke();
            kit::round_rect_path(c, l.s * -44.0, l.s * 10.0, l.s * 76.0, l.s * 60.0, l.s * 12.0);
            c.set_fill_style("#5E3E22");
            c.fill();
            c.stroke();
            c.restore();
        }
        if let Some(pc) = u("chart") {
            let (w, y, b, v) = (l.x + l.s * 150.0, FLOOR - l.s * 620.0, l.s * 330.0, l.s * 230.0);
            c.set_fill_style(i.bg);
            c.fill_rect(w, y, b, v);
            ink_rect(c, w, y, b, v, 60.0 + cf, 2.0, boil);
            let x = pc.value.to_lowercase();
            let k: [f32; 7] = if x == "down" {
                [0.2, 0.3, 0.25, 0.5, 0.45, 0.7, 0.85]
            } else if x == "flat" {
                [0.5, 0.45, 0.55, 0.48, 0.52, 0.47, 0.5]
            } else {
                [0.85, 0.7, 0.75, 0.5, 0.55, 0.3, 0.15]
            };
            let s = ease_in_out(progress(a, 0.2, 1.2));
            let t = (k.len() - 1) as f32 * s;
            let mut pts = Vec::new();
            for m in 0..=(t.ceil() as usize) {
                let cc = (m as f32).min(t);
                let lo = k[cc.floor() as usize];
                let hi = k[(cc.floor() as usize + 1).min(k.len() - 1)];
                let fv = lerp(lo, hi, cc - cc.floor());
                pts.push(p(w + l.s * 24.0 + cc / (k.len() - 1) as f32 * (b - l.s * 48.0), y + l.s * 20.0 + fv * (v - l.s * 40.0)));
            }
            if pts.len() > 1 {
                ti(c, &i.hi, r * 1.1 * l.s);
                kn(c, &pts, 62.0 + cf, 0.0, boil);
            }
        }
        if u("desk").is_some() {
            ti(c, i.ink, r * l.s);
            kn(c, &[ir(l, 70.0, 205.0), ir(l, 340.0, 205.0)], 70.0 + cf, 1.5, boil);
            kn(c, &[ir(l, 95.0, 205.0), ir(l, 95.0, 0.0)], 71.0 + cf, 1.5, boil);
            kn(c, &[ir(l, 315.0, 205.0), ir(l, 315.0, 0.0)], 72.0 + cf, 1.5, boil);
        }
        if let Some(m) = u("monitor") {
            let w = ir(l, 260.0, 205.0);
            ti(c, i.ink, r * l.s);
            kn(c, &[w, p(w.x, w.y - l.s * 40.0)], 80.0 + cf, 0.0, boil);
            kn(c, &[p(w.x - l.s * 50.0, w.y), p(w.x + l.s * 50.0, w.y)], 81.0 + cf, 0.0, boil);
            screen(c, st, w.x - l.s * 150.0, w.y - l.s * 240.0, l.s * 300.0, l.s * 200.0, &m.value, 82.0 + cf);
        }
        if let Some(g) = u("laptop") {
            let w = ir(l, 230.0, 205.0);
            ti(c, i.ink, r * l.s);
            kn(c, &[p(w.x - l.s * 95.0, w.y - l.s * 4.0), p(w.x + l.s * 95.0, w.y - l.s * 4.0)], 90.0 + cf, 0.0, boil);
            screen(c, st, w.x - l.s * 85.0, w.y - l.s * 140.0, l.s * 170.0, l.s * 128.0, &g.value, 91.0 + cf);
        }
    }
}

/// `_he`: props held or floating in front of the figures.
pub fn props_front(c: &mut Canvas, st: &Stage, n: &[Prop]) {
    let (s, i, a, boil) = (st.l, st.local, st.t, st.boil);
    let r = (s.lw * 0.7).max(5.0);
    let appear = |l: f32| progress(i, l, 0.3);
    for (ci, l) in st.slots.iter().enumerate() {
        let l = *l;
        let cf = ci as f32;
        let Some(h) = st.joints.get(ci).copied() else { continue };
        let f = |k: &str| find(n, ci, k);
        let top = p(h.head.x, h.head.y - h.r);
        if f("coffee").is_some() {
            let m = if f("desk").is_some() { ir(l, 110.0, 205.0) } else { p(h.h2.x, h.h2.y + l.s * 20.0) };
            ti(c, s.ink, r * 0.8 * l.s);
            c.set_fill_style(s.bg);
            c.fill_rect(m.x - l.s * 20.0, m.y - l.s * 48.0, l.s * 40.0, l.s * 48.0);
            ink_rect(c, m.x - l.s * 20.0, m.y - l.s * 48.0, l.s * 40.0, l.s * 48.0, 100.0 + cf, 1.0, boil);
            for k in 0..2 {
                let kf = k as f32;
                let y = m.y - l.s * 60.0 - ((a * 30.0 + kf * 20.0) % 40.0) * l.s;
                kit::with_alpha(c, 0.5, |c| kn(c, &[p(m.x - l.s * 6.0 + kf * 12.0 * l.s, y), p(m.x + kf * 12.0 * l.s, y - l.s * 18.0)], 101.0 + kf, 3.0, boil));
            }
        }
        if f("robot").is_some() {
            let m = l.s * 1.1;
            let bob = (a * 3.0).sin() * 6.0 * m;
            let x = l.x + if f("desk").is_some() { 300.0 } else { 230.0 } * l.s;
            let base = FLOOR;
            let fy = base - m * 90.0 + bob;
            let py = fy - m * 80.0;
            ti(c, s.ink, r * m);
            kn(c, &[p(x - m * 18.0, base), p(x - m * 10.0, fy), p(x + m * 10.0, fy), p(x + m * 18.0, base)], 110.0, 1.0, boil);
            kn(c, &[p(x, fy), p(x, py)], 111.0, 1.0, boil);
            let dir = if f("laptop").is_some() || f("monitor").is_some() { -1.0 } else { 1.0 };
            kn(c, &[p(x, py + m * 14.0), p(x + dir * 46.0 * m, py + m * 40.0 + (a * 18.0).sin() * 5.0 * m)], 112.0, 1.0, boil);
            kn(c, &[p(x, py + m * 14.0), p(x - dir * 40.0 * m, py + m * 56.0)], 113.0, 1.0, boil);
            c.set_fill_style(s.bg);
            kit::round_rect_path(c, x - m * 52.0, py - m * 80.0, m * 104.0, m * 80.0, m * 16.0);
            c.fill();
            c.stroke();
            kn(c, &[p(x, py - m * 80.0), p(x, py - m * 112.0)], 114.0, 0.0, boil);
            c.set_fill_style(s.hi.as_str());
            c.begin_path();
            c.arc(x, py - m * 118.0, m * 10.0, 0.0, PI * 2.0, false);
            c.fill();
            let blink = a % 2.7 < 0.12;
            for j in [-20.0f32, 20.0] {
                c.begin_path();
                if blink {
                    c.fill_rect(x + j * m - m * 9.0, py - m * 42.0, m * 18.0, m * 4.0);
                } else {
                    c.arc(x + j * m, py - m * 40.0, m * 9.0, 0.0, PI * 2.0, false);
                    c.fill();
                }
            }
        }
        if f("fire").is_some() {
            let m = if f("desk").is_some() { ir(l, 230.0, 205.0) } else { ir(l, 200.0, 0.0) };
            for k in 0..3 {
                let kf = k as f32;
                let x = m.x + (kf - 1.0) * 46.0 * l.s;
                let hgt = (110.0 + (a * 9.0 + kf * 2.0).sin() * 40.0) * l.s;
                c.set_fill_style(if k == 1 { s.hi.as_str() } else { "#FFB020" });
                c.begin_path();
                c.move_to(x - l.s * 30.0, m.y);
                c.quadratic_curve_to(x - l.s * 34.0, m.y - hgt * 0.6, x + mo(kf, boil) * 10.0 * l.s, m.y - hgt);
                c.quadratic_curve_to(x + l.s * 34.0, m.y - hgt * 0.6, x + l.s * 30.0, m.y);
                c.fill();
            }
        }
        if let Some(w) = f("phone") {
            let m = h.h1;
            let (pw, ph) = (l.s * 54.0, l.s * 96.0);
            screen(c, st, m.x - pw / 2.0, m.y - ph * 0.8, pw, ph, &w.value, 120.0 + cf);
        }
        let y = l.s;
        if f("torch").is_some() {
            let m = (h.h1.y - h.e1.y).atan2(h.h1.x - h.e1.x);
            let d = p(m.cos(), m.sin());
            let tip = la(h.h1, d, y * 34.0);
            let flick = 0.75 + (a * 31.0).sin() * 0.25 * if (a * 1.7).sin() > 0.8 { 1.0 } else { 0.0 };
            let len = y * 620.0;
            let nrm = p(-d.y, d.x);
            let c0 = format!("rgba(255,236,150,{})", (if s.light { 0.85 } else { 0.55 }) * flick);
            let g = linear_gradient(tip.x, tip.y, tip.x + d.x * len, tip.y + d.y * len, &[(0.0, &c0), (1.0, "rgba(255,240,170,0)")]);
            c.save();
            if !s.light {
                c.set_composite("lighter");
            }
            c.set_fill_style(g);
            c.begin_path();
            c.move_to(tip.x + nrm.x * 14.0 * y, tip.y + nrm.y * 14.0 * y);
            c.line_to(tip.x + d.x * len + nrm.x * 170.0 * y, tip.y + d.y * len + nrm.y * 170.0 * y);
            c.line_to(tip.x + d.x * len - nrm.x * 170.0 * y, tip.y + d.y * len - nrm.y * 170.0 * y);
            c.line_to(tip.x - nrm.x * 14.0 * y, tip.y - nrm.y * 14.0 * y);
            c.fill();
            c.restore();
            ti(c, OUTLINE, y * 30.0);
            kn(c, &[la(h.h1, d, y * -18.0), tip], 160.0 + cf, 0.0, boil);
            ti(c, "#FFE68A", y * 14.0);
            kn(c, &[la(tip, d, y * -4.0), tip], 161.0 + cf, 0.0, boil);
        }
        let held = |c: &mut Canvas, at: P, draw: &dyn Fn(&mut Canvas)| {
            c.save();
            c.translate(at.x, at.y);
            c.scale(y, y);
            c.set_line_width(5.0);
            c.set_stroke_style(OUTLINE);
            draw(c);
            c.restore();
        };
        if f("bottle").is_some() {
            held(c, h.h2, &|c| {
                kit::round_rect_path(c, -16.0, -72.0, 32.0, 84.0, 10.0);
                c.set_fill_style("rgba(120,200,255,0.85)");
                c.fill();
                c.stroke();
                c.set_fill_style("#2F6FD6");
                c.fill_rect(-10.0, -88.0, 20.0, 16.0);
                c.stroke_rect(-10.0, -88.0, 20.0, 16.0);
                c.set_fill_style("rgba(255,255,255,0.7)");
                c.fill_rect(-9.0, -60.0, 6.0, 50.0);
            });
        }
        if f("food").is_some() {
            let hi = s.hi.clone();
            held(c, h.h2, &|c| {
                kit::round_rect_path(c, -26.0, -60.0, 52.0, 66.0, 8.0);
                c.set_fill_style("#C8CDD4");
                c.fill();
                c.stroke();
                c.set_fill_style(hi.as_str());
                c.fill_rect(-26.0, -46.0, 52.0, 32.0);
                c.stroke_rect(-26.0, -46.0, 52.0, 32.0);
            });
        }
        if f("key").is_some() {
            held(c, h.h1, &|c| {
                c.translate(0.0, -24.0);
                c.rotate(-0.6 + (a * 3.0).sin() * 0.08);
                c.set_fill_style("#F2C230");
                c.begin_path();
                c.arc(0.0, -26.0, 18.0, 0.0, PI * 2.0, false);
                c.fill();
                c.stroke();
                c.fill_rect(-5.0, -10.0, 10.0, 52.0);
                c.stroke_rect(-5.0, -10.0, 10.0, 52.0);
                c.fill_rect(5.0, 24.0, 14.0, 8.0);
                c.fill_rect(5.0, 36.0, 10.0, 6.0);
                if (a * 0.8) % 1.0 < 0.2 {
                    c.set_stroke_style("#FFFFFF");
                    c.set_line_width(4.0);
                    c.begin_path();
                    c.move_to(-14.0, -40.0);
                    c.line_to(2.0, -24.0);
                    c.move_to(2.0, -40.0);
                    c.line_to(-14.0, -24.0);
                    c.stroke();
                }
            });
        }
        if f("money").is_some() {
            held(c, h.h1, &|c| {
                for m in 0..4 {
                    c.save();
                    c.rotate(-0.5 + m as f32 * 0.22);
                    kit::round_rect_path(c, -6.0, -86.0, 46.0, 82.0, 5.0);
                    c.set_fill_style("#5FB26A");
                    c.fill();
                    c.stroke();
                    c.set_fill_style("#2E7D3B");
                    kit::set_font(c, 30.0, 900, kit::family::SANS);
                    c.set_text_align_str("center");
                    c.fill_text("$", 17.0, -36.0);
                    c.restore();
                }
            });
        }
        if let Some(x) = f("sign") {
            let m = p(h.h1.x + l.s * 10.0, h.h1.y - l.s * 120.0);
            ti(c, s.ink, r * l.s);
            kn(c, &[h.h1, m], 130.0 + cf, 0.0, boil);
            bubble(c, st, if x.value.is_empty() { "FREE" } else { &x.value }, m, l.s * 300.0 + 60.0, "sign", None, 1.0);
        }
        if let Some(k) = f("bubble") {
            bubble(
                c,
                st,
                &k.value,
                p((h.head.x + l.s * 150.0).clamp(250.0, W - 250.0), top.y - 130.0),
                420.0,
                "bubble",
                Some(p(h.head.x + h.r * 0.6, h.head.y - h.r * 0.4)),
                appear(0.15),
            );
        }
        if let Some(sv) = f("think") {
            let bulb = f("bulb").is_some();
            bubble(
                c,
                st,
                &sv.value,
                p((h.head.x + if bulb { 230.0 } else { 110.0 } * l.s).clamp(250.0, W - 250.0), top.y - if bulb { 250.0 } else { 160.0 }),
                400.0,
                "think",
                Some(p(h.head.x + 20.0, top.y)),
                appear(0.15),
            );
        }
        let pop = |c: &mut Canvas, txt: &str, col: &str, delay: f32| {
            let k = ease_out_back(appear(delay));
            if k <= 0.0 {
                return;
            }
            let at = p(h.head.x + l.s * 30.0, top.y - l.s * 70.0 + (a * 5.0).sin() * 6.0);
            kit::with_alpha(c, kit::clamp01(k * 2.0), |c| {
                kit::scaled(c, k, at.x, at.y, |c| {
                    kit::set_font(c, l.s * 130.0, 900, kit::family::MEME);
                    c.set_text_align_str("center");
                    c.set_line_join("round");
                    c.set_line_width(l.s * 12.0);
                    c.set_stroke_style(s.ink);
                    c.stroke_text(txt, at.x, at.y + l.s * 40.0);
                    c.set_fill_style(col);
                    c.fill_text(txt, at.x, at.y + l.s * 40.0);
                })
            });
        };
        if f("question").is_some() {
            pop(c, "?", &s.hi, 0.1);
        }
        if f("exclaim").is_some() {
            pop(c, "!", &s.hi, 0.05);
        }
        if f("bulb").is_some() {
            let m = ease_out_back(appear(0.2));
            let at = p(h.head.x, top.y - l.s * 110.0);
            if m > 0.0 {
                kit::scaled(c, m, at.x, at.y, |c| {
                    c.set_fill_style(s.hi.as_str());
                    c.begin_path();
                    c.arc(at.x, at.y, l.s * 42.0, 0.0, PI * 2.0, false);
                    c.fill();
                    ti(c, s.ink, r * 0.8 * l.s);
                    c.stroke();
                    c.stroke_rect(at.x - l.s * 18.0, at.y + l.s * 42.0, l.s * 36.0, l.s * 22.0);
                    for k in 0..6 {
                        let kf = k as f32;
                        let ang = kf / 6.0 * PI * 2.0 + 0.3;
                        let r0 = l.s * 60.0;
                        let r1 = (78.0 + (a * 8.0 + kf).sin() * 10.0) * l.s;
                        kn(c, &[p(at.x + ang.cos() * r0, at.y + ang.sin() * r0), p(at.x + ang.cos() * r1, at.y + ang.sin() * r1)], 140.0 + kf, 0.0, boil);
                    }
                });
            }
        }
        if f("sweat").is_some() {
            for m in 0..2 {
                let mf = m as f32;
                let k = (a * 0.6 + mf * 0.5) % 1.0;
                let d = p(h.head.x - h.r * (0.9 + mf * 0.25), h.head.y - h.r * 0.3 + k * 60.0 * l.s);
                kit::with_alpha(c, 1.0 - k, |c| {
                    c.set_fill_style("#4FB3FF");
                    c.begin_path();
                    c.move_to(d.x, d.y - l.s * 16.0);
                    c.quadratic_curve_to(d.x + l.s * 12.0, d.y + l.s * 4.0, d.x, d.y + l.s * 8.0);
                    c.quadratic_curve_to(d.x - l.s * 12.0, d.y + l.s * 4.0, d.x, d.y - l.s * 16.0);
                    c.fill();
                });
            }
        }
        if f("zzz").is_some() {
            for m in 0..3 {
                let k = (a * 0.45 + m as f32 / 3.0) % 1.0;
                kit::with_alpha(c, (k * PI).sin(), |c| {
                    kit::set_font(c, (40.0 + k * 30.0) * l.s, 900, kit::family::MEME);
                    c.set_fill_style(s.ink);
                    c.set_text_align_str("center");
                    c.fill_text("z", h.head.x + (40.0 + k * 60.0) * l.s, top.y - (20.0 + k * 160.0) * l.s);
                });
            }
        }
        if let Some(ar) = f("arrow") {
            let right = h.head.x > W / 2.0;
            let sg = if right { -1.0 } else { 1.0 };
            let to = p(h.head.x + sg * (h.r + 20.0), h.head.y - 10.0);
            let from = p(to.x + sg * 230.0, to.y - 230.0);
            let k = ease_out(appear(0.1));
            let cur = p(lerp(from.x, to.x, k), lerp(from.y, to.y, k));
            ti(c, &s.hi, r * 1.1);
            kn(c, &[from, cur], 150.0, 2.0, boil);
            if k > 0.95 {
                let pa = (to.y - from.y).atan2(to.x - from.x);
                kn(
                    c,
                    &[p(to.x - (pa - 0.5).cos() * 40.0, to.y - (pa - 0.5).sin() * 40.0), to, p(to.x - (pa + 0.5).cos() * 40.0, to.y - (pa + 0.5).sin() * 40.0)],
                    151.0,
                    1.0,
                    boil,
                );
            }
            if !ar.value.is_empty() {
                let pf = kit::fit_text(c, &ar.value, &Fit::new(380.0, 150.0, 68.0).min(34.0).max_lines(2).weight(900).family(kit::family::MEME));
                kit::set_font(c, pf.size, 900, kit::family::MEME);
                c.set_fill_style(s.ink);
                c.set_text_align_str("center");
                let n = pf.lines.len();
                for (e, line) in pf.lines.iter().enumerate() {
                    c.fill_text(line, from.x.clamp(200.0, W - 200.0), from.y - 20.0 - (n - 1 - e) as f32 * pf.lh);
                }
            }
        }
    }
}
