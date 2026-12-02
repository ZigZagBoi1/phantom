//! `clip` scene: a video clip framed for 9:16 (blur / cover / full / split) with a
//! hook, stamps, zoom punches and captions. Port of `Rne` (deobfuscated.js 56335–56816).

use super::kit::{self, *};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Clip;

/// `vf`: height of the facecam strip in split framing.
const CAM_H: f32 = 720.0;

/// Size of the built-in stand-in recording (16:9).
pub(crate) const FAKE_W: u32 = 960;
pub(crate) const FAKE_H: u32 = 540;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// `^(\d+(?:\.\d+)?)$`
fn is_num(s: &str) -> bool {
    let mut parts = s.splitn(2, '.');
    let a = parts.next().unwrap_or("");
    let ok_a = !a.is_empty() && a.chars().all(|c| c.is_ascii_digit());
    match parts.next() {
        None => ok_a,
        Some(b) => ok_a && !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()),
    }
}

/// `^(\d+(?:\.\d+)?)\s*\|\s*(rest)$` → (number, rest).
fn timed(line: &str) -> Option<(f32, &str)> {
    let (l, r) = line.split_once('|')?;
    let l = l.trim_end();
    if !is_num(l) {
        return None;
    }
    Some((l.parse().ok()?, r.trim_start()))
}

struct Caption {
    text: String,
    start: f32,
    end: f32,
}

/// `Ane(text, seconds)`: caption lines spread over the clip (or at their own times).
fn parse_captions(text: &str, secs: f32) -> Vec<Caption> {
    let rows: Vec<(f32, String)> = text
        .split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| match timed(l) {
            Some((at, rest)) => (at, rest.to_string()),
            None => (f32::NAN, l.to_string()),
        })
        .collect();
    let s = (secs - 0.6).max(0.5);
    let n = rows.len() as f32;
    let mut out: Vec<Caption> = rows
        .iter()
        .enumerate()
        .map(|(r, (at, t))| Caption { text: t.clone(), start: if at.is_finite() { *at } else { 0.6 + r as f32 * s / n }, end: 0.0 })
        .collect();
    for r in 0..out.len() {
        out[r].end = if r + 1 < out.len() { out[r + 1].start } else { secs };
    }
    out
}

fn js_num_str(s: &str) -> f32 {
    js_number(&serde_json::Value::String(s.to_string()))
}

/// `$u(spec)`: "x,y,w,h" fractions, clamped.
fn parse_rect(spec: &str) -> Option<Area> {
    let t: Vec<f32> = spec.split(|c: char| c.is_whitespace() || c == ',').filter(|s| !s.is_empty()).map(js_num_str).collect();
    if t.len() != 4 || t.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let x = t[0].clamp(0.0, 0.98);
    let y = t[1].clamp(0.0, 0.98);
    let w = t[2].max(0.02).min(1.0 - x);
    let h = t[3].max(0.02).min(1.0 - y);
    Some(Area { x, y, w, h })
}

/// `Ene(spec, t)`: the area to show at `t` (gliding 0.45 s between keyed areas).
fn area_at(spec: &str, t: f32) -> Option<Area> {
    let mut s: Vec<(f32, Area)> = spec
        .split([';', '\n'])
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            let m = timed(l).filter(|(_, r)| !r.is_empty());
            let a = parse_rect(m.map_or(l, |(_, r)| r))?;
            Some((m.map_or(0.0, |(at, _)| at), a))
        })
        .collect();
    s.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    if s.is_empty() {
        return None;
    }
    let mut i = 0;
    while i + 1 < s.len() && s[i + 1].0 <= t {
        i += 1;
    }
    if i == 0 || t < s[i].0 {
        return Some(s[0].1);
    }
    let (a, r) = (s[i], s[i - 1]);
    let o = ease_out(progress(t, a.0, 0.45));
    Some(Area { x: lerp(r.1.x, a.1.x, o), y: lerp(r.1.y, a.1.y, o), w: lerp(r.1.w, a.1.w, o), h: lerp(r.1.h, a.1.h, o) })
}

/// `rz(size, area, dest, zoom)`: source rect of `area` cropped to the dest aspect.
fn src_rect(size: (f32, f32), a: Area, dest: Area, zoom: f32) -> Area {
    let (mut w, mut h, mut x, mut y) = (a.w * size.0, a.h * size.1, a.x * size.0, a.y * size.1);
    let l = dest.w / dest.h;
    if w / h > l {
        let c = h * l;
        x += (w - c) / 2.0;
        w = c;
    } else {
        let c = w / l;
        y += (h - c) / 2.0;
        h = c;
    }
    if zoom > 1.0 {
        let (c, hh) = (w / zoom, h / zoom);
        x += (w - c) / 2.0;
        y += (h - hh) / 2.0;
        w = c;
        h = hh;
    }
    Area { x, y, w, h }
}

/// `s1(e, video, size, area, dest, zoom)`.
fn draw_area(c: &mut Canvas, v: &Canvas, a: Area, dest: Area, zoom: f32) {
    let s = src_rect((v.width(), v.height()), a, dest, zoom);
    c.draw_image_sub(&v.pix, s.x, s.y, s.w, s.h, dest.x, dest.y, dest.w, dest.h);
}

struct Stamp {
    start: f32,
    end: f32,
    text: String,
    sub: String,
}

/// `Pne(text, seconds)`.
fn parse_stamps(text: &str, secs: f32) -> Vec<Stamp> {
    let mut n: Vec<Stamp> = Vec::new();
    for line in text.split('\n') {
        let Some((l, r)) = line.split_once('|') else { continue };
        let l = l.trim();
        let (a, b) = match l.split_once('-') {
            Some((a, b)) => (a.trim(), Some(b.trim())),
            None => (l, None),
        };
        let r = r.trim_start();
        if !is_num(a) || b.is_some_and(|b| !is_num(b)) || r.is_empty() {
            continue;
        }
        let mut parts = split_slash(r).into_iter();
        let main = parts.next().unwrap_or_default();
        let sub = parts.next().unwrap_or_default();
        n.push(Stamp { start: a.parse().unwrap_or(0.0), end: b.and_then(|b| b.parse().ok()).unwrap_or(f32::NAN), text: main.trim().into(), sub: sub.trim().into() });
    }
    n.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal));
    for i in 0..n.len() {
        if !n[i].end.is_finite() || n[i].end <= n[i].start {
            let next = n.get(i + 1).map_or(secs, |s| s.start);
            n[i].end = next.min(n[i].start + 2.5).min(secs);
        }
    }
    n.into_iter().filter(|s| !s.text.is_empty()).collect()
}

/// Split on `/\s+\/\s+/`.
fn split_slash(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '/' && i > 0 && chars[i - 1].is_whitespace() && chars.get(i + 1).is_some_and(|c| c.is_whitespace()) {
            out.push(cur.trim_end().to_string());
            cur.clear();
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            continue;
        }
        cur.push(chars[i]);
        i += 1;
    }
    out.push(cur);
    out
}

struct Punch {
    at: f32,
    x: f32,
    y: f32,
    zoom: f32,
    dur: f32,
}

/// `Nne(text)`.
fn parse_punches(text: &str) -> Vec<Punch> {
    let mut t = Vec::new();
    for line in text.split('\n') {
        let s: Vec<&str> = line.split('|').map(str::trim).collect();
        let i = js_num_str(s[0]);
        let a: Vec<f32> = s.get(1).copied().unwrap_or("").split(|c: char| c.is_whitespace() || c == ',').map(js_num_str).collect();
        if s[0].is_empty() || !i.is_finite() || a.len() != 2 || a.iter().any(|v| !v.is_finite()) {
            continue;
        }
        let or = |k: usize, d: f32| {
            let v = s.get(k).map_or(f32::NAN, |v| js_num_str(v));
            if v.is_finite() && v != 0.0 { v } else { d }
        };
        t.push(Punch { at: i, x: a[0].clamp(0.0, 1.0), y: a[1].clamp(0.0, 1.0), zoom: or(2, 1.7).clamp(1.1, 3.0), dur: or(3, 1.4).clamp(0.6, 6.0) });
    }
    t.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal));
    t
}

/// `Fne(punches, t)` → (z, x, y).
fn punch_at(p: &[Punch], t: f32) -> (f32, f32, f32) {
    let Some(n) = p.iter().find(|a| t >= a.at && t < a.at + a.dur) else { return (1.0, 0.5, 0.5) };
    let s = ease_out(progress(t, n.at, 0.22));
    let i = 1.0 - ease_out(progress(t, n.at + n.dur - 0.3, 0.3));
    (1.0 + (n.zoom - 1.0) * s.min(i), n.x, n.y)
}

/// `xS(e, z, cx, cy, fn)`.
fn zoomed(c: &mut Canvas, z: f32, cx: f32, cy: f32, f: impl FnOnce(&mut Canvas)) {
    if z <= 1.0001 {
        return f(c);
    }
    c.save();
    c.translate(cx, cy);
    c.scale(z, z);
    c.translate(-cx, -cy);
    f(c);
    c.restore();
}

/// `_ne`: boxed hook lines.
fn boxed_lines(c: &mut Canvas, lines: &[String], top: f32, lh: f32, size: f32, bg: &str) -> f32 {
    c.set_text_align_str("center");
    for (o, line) in lines.iter().enumerate() {
        let l = c.measure_text(line);
        let y = top + o as f32 * lh;
        round_rect_path(c, W / 2.0 - l / 2.0 - size * 0.32, y - size * 0.02, l + size * 0.64, lh * 0.98, size * 0.22);
        c.set_fill_style(bg);
        c.fill();
        c.set_fill_style("#FFFFFF");
        c.fill_text(line, W / 2.0, y + lh * 0.78);
    }
    top + lh * lines.len() as f32
}

/// `Ine`: meme-look outlined lines.
fn outlined_lines(c: &mut Canvas, lines: &[String], top: f32, lh: f32, size: f32) {
    c.set_text_align_str("center");
    c.set_line_join("round");
    for (r, line) in lines.iter().enumerate() {
        let y = top + r as f32 * lh + lh * 0.8;
        c.set_line_width(size * 0.26);
        c.set_stroke_style("rgba(0,0,0,1)");
        c.stroke_text(line, W / 2.0, y);
        c.set_fill_style("#FFFFFF");
        c.fill_text(line, W / 2.0, y);
    }
}

/// Built-in stand-in for user footage: a 16:9 "screen recording" of a paper-trading
/// app (chart ticking, positions list, cursor), animated by `t`.
/// NOTE: the original drew the user's decoded video frame here.
pub(crate) fn fake_video(t: f32) -> Canvas {
    let (w, h) = (FAKE_W as f32, FAKE_H as f32);
    let mut v = Canvas::new(FAKE_W, FAKE_H);
    let c = &mut v;
    c.set_fill_style("#0D1117");
    c.fill_rect(0.0, 0.0, w, h);
    // title bar
    c.set_fill_style("#161B22");
    c.fill_rect(0.0, 0.0, w, 34.0);
    for (i, col) in ["#FF5F57", "#FEBC2E", "#28C840"].iter().enumerate() {
        c.set_fill_style(*col);
        c.begin_path();
        c.arc(18.0 + i as f32 * 18.0, 17.0, 6.0, 0.0, std::f32::consts::TAU, false);
        c.fill();
    }
    set_font(c, 14.0, 500, family::MONO);
    c.set_text_align_str("center");
    c.set_fill_style("rgba(255,255,255,0.55)");
    c.fill_text("paper desk — markets", w / 2.0, 22.0);
    // sidebar
    c.set_fill_style("#11161D");
    c.fill_rect(0.0, 34.0, 210.0, h - 34.0);
    let markets = ["Fed cuts in Dec", "BTC > 100k", "Rain in NYC", "GDP beats", "CPI under 3%", "Oscars: Best Pic", "Election turnout"];
    let sel = ((t / 2.5) as usize) % markets.len();
    set_font(c, 14.0, 500, family::SANS);
    c.set_text_align_str("left");
    for (i, m) in markets.iter().enumerate() {
        let y = 60.0 + i as f32 * 44.0;
        if i == sel {
            c.set_fill_style("rgba(34,197,94,0.14)");
            c.fill_rect(8.0, y - 8.0, 194.0, 38.0);
            c.set_fill_style("#22C55E");
            c.fill_rect(8.0, y - 8.0, 3.0, 38.0);
        }
        c.set_fill_style(if i == sel { "#E6EDF3" } else { "rgba(230,237,243,0.6)" });
        c.fill_text(m, 20.0, y + 10.0);
        let p = 20.0 + hash01(i as f32 + 3.0) * 70.0;
        c.set_fill_style("rgba(230,237,243,0.35)");
        c.fill_text(&format!("{:.0}¢", p), 20.0, y + 26.0);
    }
    // chart panel
    let (cx, cy, cw, ch) = (232.0, 52.0, 708.0, 300.0);
    round_rect_path(c, cx, cy, cw, ch, 10.0);
    c.set_fill_style("#161B22");
    c.fill();
    c.set_stroke_style("rgba(255,255,255,0.06)");
    c.set_line_width(1.0);
    for i in 1..5 {
        let y = cy + 60.0 + i as f32 * 46.0;
        c.begin_path();
        c.move_to(cx + 16.0, y);
        c.line_to(cx + cw - 16.0, y);
        c.stroke();
    }
    let price = |x: f32| 0.55 + 0.1 * (x * 0.9).sin() + 0.05 * (x * 2.3 + 1.0).sin() + 0.025 * (x * 5.1).sin();
    let n = 90;
    let span = 12.0;
    let base = t * 0.8;
    let pts: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let f = i as f32 / n as f32;
            (cx + 20.0 + f * (cw - 40.0), cy + ch - 20.0 - (price(base + f * span) - 0.35) / 0.4 * (ch - 100.0))
        })
        .collect();
    c.begin_path();
    c.move_to(pts[0].0, cy + ch - 16.0);
    for p in &pts {
        c.line_to(p.0, p.1);
    }
    c.line_to(pts[n].0, cy + ch - 16.0);
    c.close_path();
    c.set_fill_style(crate::canvas::linear_gradient(0.0, cy + 60.0, 0.0, cy + ch, &[(0.0, "rgba(34,197,94,0.35)"), (1.0, "rgba(34,197,94,0)")]));
    c.fill();
    c.begin_path();
    c.move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] {
        c.line_to(p.0, p.1);
    }
    c.set_stroke_style("#22C55E");
    c.set_line_width(3.0);
    c.set_line_join("round");
    c.stroke();
    let last = pts[n];
    let pulse = (t * 4.0).sin() * 0.5 + 0.5;
    c.set_fill_style(format!("rgba(34,197,94,{:.3})", 0.25 * pulse));
    c.begin_path();
    c.arc(last.0, last.1, 10.0 + pulse * 6.0, 0.0, std::f32::consts::TAU, false);
    c.fill();
    c.set_fill_style("#22C55E");
    c.begin_path();
    c.arc(last.0, last.1, 5.0, 0.0, std::f32::consts::TAU, false);
    c.fill();
    set_font(c, 15.0, 500, family::SANS);
    c.set_fill_style("rgba(230,237,243,0.6)");
    c.fill_text(markets[sel], cx + 20.0, cy + 28.0);
    set_font(c, 34.0, 700, family::SANS);
    c.set_fill_style("#E6EDF3");
    let now = price(base + span);
    c.fill_text(&format!("{:.0}¢ YES", now * 100.0), cx + 20.0, cy + 66.0);
    // buttons
    let by = cy + ch + 18.0;
    for (i, (label, col)) in [("BUY YES", "#22C55E"), ("BUY NO", "#EF4444")].iter().enumerate() {
        let bx = cx + i as f32 * 182.0;
        round_rect_path(c, bx, by, 170.0, 46.0, 8.0);
        c.set_fill_style(rgba(col, 0.18));
        c.fill();
        c.set_stroke_style(*col);
        c.set_line_width(2.0);
        c.stroke();
        set_font(c, 16.0, 700, family::SANS);
        c.set_fill_style(*col);
        c.set_text_align_str("center");
        c.fill_text(label, bx + 85.0, by + 29.0);
    }
    // activity log
    let lx = cx + 380.0;
    round_rect_path(c, lx, by, cw - 380.0, h - by - 18.0, 8.0);
    c.set_fill_style("#161B22");
    c.fill();
    set_font(c, 13.0, 400, family::MONO);
    c.set_text_align_str("left");
    let shown = ((t * 1.2) as usize).min(40);
    for k in 0..5usize {
        let Some(idx) = shown.checked_sub(4 - k) else { continue };
        let y = by + 26.0 + k as f32 * 26.0;
        let yes = hash01(idx as f32) > 0.4;
        c.set_fill_style(if yes { "#22C55E" } else { "#F59E0B" });
        c.fill_text(if yes { "+ paper buy" } else { "~ forecast" }, lx + 14.0, y);
        c.set_fill_style("rgba(230,237,243,0.55)");
        c.fill_text(&format!("{} @ {:.0}¢", markets[idx % markets.len()], 30.0 + hash01(idx as f32 + 9.0) * 50.0), lx + 120.0, y);
    }
    // cursor
    let (mx, my) = (cx + 90.0 + (t * 0.7).sin() * 220.0 + 200.0, by - 60.0 + (t * 1.1).cos() * 90.0);
    c.begin_path();
    c.move_to(mx, my);
    c.line_to(mx, my + 22.0);
    c.line_to(mx + 6.0, my + 17.0);
    c.line_to(mx + 11.0, my + 27.0);
    c.line_to(mx + 15.0, my + 25.0);
    c.line_to(mx + 10.0, my + 15.0);
    c.line_to(mx + 17.0, my + 15.0);
    c.close_path();
    c.set_fill_style("#FFFFFF");
    c.fill();
    c.set_stroke_style("#000");
    c.set_line_width(1.5);
    c.stroke();
    v
}

/// Blurred, darkened cover copy (`blur(38px) brightness(0.45)`), done by down- and
/// up-sampling instead of a full-frame filter.
fn blurred_backdrop(c: &mut Canvas, v: &Canvas, scale: f32) {
    let (vw, vh) = (v.width(), v.height());
    let mut small = Canvas::new(48, 27);
    small.draw_image(&v.pix, 0.0, 0.0, 48.0, 27.0);
    crate::canvas::blur_pixmap(&mut small.pix, 1.6);
    let (dw, dh) = (vw * scale * 1.1, vh * scale * 1.1);
    c.draw_image(&small.pix, W / 2.0 - dw / 2.0, H / 2.0 - dh / 2.0, dw, dh);
    c.set_fill_style("rgba(0,0,0,0.55)");
    c.fill_rect(0.0, 0.0, W, H);
}

fn draw_clip(c: &mut Canvas, f: &Frame, transparent: bool) {
    let n = f.t;
    let accent = f.accent;
    let a = f.num("seconds", 12.0);
    let r = n.min(a);
    let fit = f.text("fit");
    let zoom = if f.is_true("zoom") && fit != "full" { lerp(1.0, 1.08, ease_out(r / a.max(1.0))) } else { 1.0 };
    let meme = f.text("look") == "meme";
    let (pz, px, py) = punch_at(&parse_punches(&f.text("punches")), r);
    let mut bottom = 1300.0;
    let mut cap_y: Option<f32> = None;
    let mut cam_y: Option<f32> = None;

    if transparent {
        // NOTE: the user's clip is composited underneath at full frame by the encoder,
        // so the framing modes cannot crop it; keep the layout of a full-frame video.
        if fit == "split" {
            cap_y = Some(1060.0);
            bottom = H;
        } else if fit == "cover" {
            c.set_fill_style("rgba(0,0,0,0.18)");
            c.fill_rect(0.0, 0.0, W, H);
        }
    } else {
        // NOTE: stand-in footage (see fake_video) instead of the decoded user video.
        let v = fake_video(f.t + f.num("start", 0.0));
        let (lw, lh) = (v.width(), v.height());
        let cover = (W / lw).max(H / lh);
        if fit == "split" {
            let game = parse_rect(&f.text("game")).unwrap_or(Area { x: 0.0, y: 0.0, w: 1.0, h: 1.0 });
            if let Some(cam) = parse_rect(&f.text("cam")) {
                draw_area(c, &v, cam, Area { x: 0.0, y: 0.0, w: W, h: CAM_H }, 1.0);
                draw_area(c, &v, game, Area { x: 0.0, y: CAM_H, w: W, h: H - CAM_H }, zoom);
                c.set_fill_style(gradient(0.0, 0.0, W, 0.0, &accent));
                c.fill_rect(0.0, CAM_H - 3.0, W, 6.0);
                cam_y = Some(CAM_H);
                cap_y = Some(CAM_H + 40.0);
            } else {
                draw_area(c, &v, game, Area { x: 0.0, y: 0.0, w: W, h: H }, zoom);
                cap_y = Some(1060.0);
            }
            bottom = H;
        } else if fit == "cover" || fit == "full" {
            if let Some(k) = area_at(&f.text("game"), r) {
                let dest = Area { x: 0.0, y: 0.0, w: W, h: H };
                let t = src_rect((lw, lh), k, dest, zoom);
                let ax = (px * lw - t.x) / t.w * W;
                let ay = (py * lh - t.y) / t.h * H;
                zoomed(c, pz, ax, ay, |c| draw_area(c, &v, k, dest, zoom));
            } else {
                let sc = cover * zoom;
                let tx = W / 2.0 - lw * sc / 2.0;
                let ty = H / 2.0 - lh * sc / 2.0;
                zoomed(c, pz, tx + px * lw * sc, ty + py * lh * sc, |c| c.draw_image(&v.pix, tx, ty, lw * sc, lh * sc));
            }
            if fit == "cover" {
                c.set_fill_style("rgba(0,0,0,0.18)");
                c.fill_rect(0.0, 0.0, W, H);
            }
            bottom = 1300.0;
        } else {
            c.save();
            blurred_backdrop(c, &v, cover);
            c.restore();
            let k = (W / lw).min(1100.0 / lh) * zoom;
            let (sw, sh) = (lw * k, lh * k);
            let cy = 1000.0;
            let rad = if sw >= W - 2.0 { 0.0 } else { 24.0 };
            zoomed(c, pz, W / 2.0 - sw / 2.0 + px * sw, cy - sh / 2.0 + py * sh, |c| {
                c.save();
                c.set_shadow_color(&rgba(accent[1], 0.35));
                c.set_shadow_blur(60.0);
                round_rect_path(c, W / 2.0 - sw / 2.0, cy - sh / 2.0, sw, sh, rad);
                c.set_fill_style("#000");
                c.fill();
                c.restore();
                c.save();
                round_rect_path(c, W / 2.0 - sw / 2.0, cy - sh / 2.0, sw, sh, rad);
                c.clip();
                c.draw_image(&v.pix, W / 2.0 - sw / 2.0, cy - sh / 2.0, sw, sh);
                c.restore();
            });
            bottom = cy + sh / 2.0;
        }
    }

    // Hook.
    let g = f.text("headline").trim().to_string();
    if !g.is_empty() {
        let fit_o = if cam_y.is_some() {
            Fit::new(940.0, 200.0, 62.0).max_lines(2)
        } else if meme {
            Fit::new(960.0, 380.0, 84.0).max_lines(3).weight(800)
        } else {
            Fit::new(900.0, 360.0, 78.0).max_lines(3)
        };
        let v = fit_text(c, &g, &fit_o);
        let x = ease_out(progress(n, 0.0, 0.3));
        let nl = v.lines.len() as f32;
        if meme && cam_y.is_none() {
            let sy = SAFE.top + 10.0 + nl * v.lh * 1.08 + 220.0;
            c.set_fill_style(crate::canvas::linear_gradient(0.0, 0.0, 0.0, sy, &[(0.0, "rgba(0,0,0,0.78)"), (0.65, "rgba(0,0,0,0.55)"), (1.0, "rgba(0,0,0,0)")]));
            c.fill_rect(0.0, 0.0, W, sy);
        }
        let k = match cam_y {
            Some(m) => m - nl * v.lh * 1.12 / 2.0,
            None => SAFE.top + 10.0,
        };
        if cam_y.is_some() {
            cap_y = Some(k + nl * v.lh * 1.12 + 38.0);
        }
        scaled(c, lerp(0.92, 1.0, x), W / 2.0, k + 110.0, |c| {
            with_alpha(c, lerp(0.5, 1.0, x), |c| {
                if meme && cam_y.is_none() {
                    set_font(c, v.size, 800, family::SANS);
                    outlined_lines(c, &v.lines, k, v.lh * 1.08, v.size);
                } else {
                    set_font(c, v.size, 700, family::SANS);
                    boxed_lines(c, &v.lines, k, v.lh * 1.12, v.size, if cam_y.is_some() { "rgba(0,0,0,0.88)" } else { "rgba(0,0,0,0.78)" });
                }
            })
        });
    }

    // Stamp.
    if let Some(w) = parse_stamps(&f.text("stamps"), a).into_iter().find(|v| r >= v.start && r < v.end) {
        let v = progress(r, w.start, 0.18);
        let x = 1.0 - ease_out(progress(r, w.end - 0.15, 0.15));
        let k = fit_text(c, &w.text, &Fit::new(860.0, 300.0, 170.0).max_lines(2).weight(900));
        let jit = if v < 1.0 { (r * 90.0).sin() * 10.0 * (1.0 - v) } else { 0.0 };
        c.save();
        c.translate(W / 2.0 + jit, 860.0);
        c.rotate(-0.06);
        scaled(c, lerp(1.7, 1.0, ease_out_back(v)), 0.0, 0.0, |c| {
            with_alpha(c, ease_out(progress(r, w.start, 0.08)).min(x), |c| {
                set_font(c, k.size, 900, family::SANS);
                let mw = k.lines.iter().map(|l| c.measure_text(l)).fold(f32::MIN, f32::max) + k.size * 0.7;
                let mh = k.lines.len() as f32 * k.lh * 1.02 + k.size * 0.3;
                round_rect_path(c, -mw / 2.0, -mh / 2.0, mw, mh, k.size * 0.2);
                c.set_fill_style(gradient(-mw / 2.0, 0.0, mw / 2.0, 0.0, &accent));
                c.fill();
                c.set_line_width(8.0);
                c.set_stroke_style("rgba(255,255,255,0.9)");
                c.stroke();
                c.set_text_align_str("center");
                c.set_fill_style("#FFFFFF");
                for (i, l) in k.lines.iter().enumerate() {
                    c.fill_text(l, 0.0, -mh / 2.0 + k.size * 0.15 + i as f32 * k.lh * 1.02 + k.lh * 0.8);
                }
                if !w.sub.is_empty() {
                    set_font(c, 46.0, 800, family::SANS);
                    let sw = c.measure_text(&w.sub);
                    round_rect_path(c, -sw / 2.0 - 22.0, mh / 2.0 + 14.0, sw + 44.0, 66.0, 14.0);
                    c.set_fill_style("rgba(0,0,0,0.85)");
                    c.fill();
                    c.set_fill_style("#FFFFFF");
                    c.fill_text(&w.sub, 0.0, mh / 2.0 + 62.0);
                }
            })
        });
        c.restore();
    }

    // Captions.
    let caps = parse_captions(&f.text("captions"), a);
    let Some(b) = caps.into_iter().find(|v| r >= v.start && r < v.end && !v.text.trim().is_empty()) else { return };
    if fit == "split" || meme {
        let v = progress(r, b.start, 0.12);
        let x = fit_text(c, &b.text, &Fit::new(940.0, 240.0, 88.0).max_lines(2).weight(800));
        let nl = x.lines.len() as f32;
        let mut k = cap_y.unwrap_or(if meme { 1280.0 } else { 1060.0 });
        if let Some(bt) = f.banner_top {
            k = k.min(bt - 30.0 - x.lh * nl * 1.1);
        }
        let words: Vec<&str> = b.text.split_whitespace().collect();
        let per = ((b.end - b.start) / (words.len() as f32).max(1.0)).min(0.4);
        let active = ((words.len() as f32 - 1.0).min(((r - b.start) / per.max(0.05)).floor())) as i64;
        scaled(c, lerp(0.9, 1.0, ease_out_back(v)), W / 2.0, k + 40.0, |c| {
            with_alpha(c, ease_out(v), |c| {
                set_font(c, x.size, 800, family::SANS);
                c.set_text_align_str("left");
                c.set_line_join("round");
                let sp = c.measure_text(" ");
                let mut ci: i64 = 0;
                for (i, line) in x.lines.iter().enumerate() {
                    let ws: Vec<&str> = line.split_whitespace().collect();
                    let widths: Vec<f32> = ws.iter().map(|w| c.measure_text(w)).collect();
                    let mut nx = W / 2.0 - (widths.iter().sum::<f32>() + sp * (ws.len() as f32 - 1.0)) / 2.0;
                    let y = k + i as f32 * x.lh * 1.1 + x.lh * 0.8;
                    for (l, w) in ws.iter().enumerate() {
                        c.set_line_width(x.size * 0.16);
                        c.set_stroke_style("rgba(0,0,0,0.92)");
                        c.stroke_text(w, nx, y);
                        c.set_fill_style(if ci == active { "#FFE03D" } else { "#FFFFFF" });
                        c.fill_text(w, nx, y);
                        nx += widths[l] + sp;
                        ci += 1;
                    }
                }
            })
        });
    } else {
        let v = progress(r, b.start, 0.22);
        let x = fit_text(c, &b.text, &Fit::new(860.0, 200.0, 64.0).max_lines(2));
        let nl = x.lines.len() as f32;
        let mut k = cap_y.unwrap_or_else(|| (bottom + 50.0).max(1300.0).min(1500.0 - x.lh * nl));
        if let Some(bt) = f.banner_top {
            k = k.min(bt - 30.0 - x.lh * nl * 1.15);
        }
        scaled(c, lerp(0.8, 1.0, ease_out_back(v)), W / 2.0, k + 40.0, |c| {
            with_alpha(c, ease_out(v), |c| {
                set_font(c, x.size, 700, family::SANS);
                c.set_text_align_str("center");
                for (i, line) in x.lines.iter().enumerate() {
                    let lw = c.measure_text(line);
                    let y = k + i as f32 * x.lh * 1.15;
                    round_rect_path(c, W / 2.0 - lw / 2.0 - 26.0, y, lw + 52.0, x.lh * 1.08, 18.0);
                    c.set_fill_style(gradient(W / 2.0 - lw / 2.0, 0.0, W / 2.0 + lw / 2.0, 0.0, &accent));
                    c.fill();
                    c.set_fill_style("#FFFFFF");
                    c.fill_text(line, W / 2.0, y + x.lh * 0.82);
                }
            })
        });
    }
}

impl Preset for Clip {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "clip" }
    fn name(&self) -> &'static str { "Clip" }
    fn about(&self) -> &'static str { "A clip or screen recording framed for 9:16, with a hook, stamps, zoom punches and captions." }

    fn fields(&self) -> Vec<FieldDef> {
        vec![
            FieldDef::text("video", "Video", "").with_help("Screen recording or any clip."),
            FieldDef::number("start", "Start at (s)", 0.0, 0.0, 3600.0, 0.1),
            FieldDef::number("seconds", "Length (s)", 12.0, 2.0, 90.0, 0.5),
            FieldDef::select("fit", "Framing", "blur", &["blur", "cover", "full", "split"]).with_help(
                "blur = whole frame over a blurred copy (landscape recordings). cover = fill 9:16, slightly dimmed for the hook. full = fill 9:16 untouched (a finished vertical video made elsewhere). split = a stream clip: the facecam on top, the gameplay below.",
            ),
            FieldDef::text("cam", "Facecam area", "").with_help(
                "Split framing: where the streamer's camera is in the video, as \"x,y,w,h\" fractions of the frame (0.72,0.05,0.26,0.3 = top right). Empty = no camera: the gameplay fills the screen.",
            ),
            FieldDef::text("game", "Area to show", "").with_help(
                "Split framing: the part of the frame to show below the camera (the gameplay). Cover framing: the part of the recording that fills the screen, e.g. the one panel that matters in a wide app window (desktop text is too small to read at phone width otherwise); it can move: \"0 | x,y,w,h; 8.5 | x,y,w,h\" glides to each area at its time (follow the action). \"x,y,w,h\" fractions of the frame. Empty = the middle of the whole frame.",
            ),
            FieldDef::text("source", "Source clip", "").with_help(
                "The Twitch / Kick clip, or the YouTube video at the part's start (…&t=123s), this reel is cut from (clipping style): keeps the same clip from being used twice.",
            ),
            FieldDef::toggle("sound", "Keep the clip's sound", false)
                .with_help("Use the audio that is in the video file (a finished video with its own voice and music)."),
            FieldDef::toggle("zoom", "Slow punch-in", true),
            FieldDef::select("look", "Text look", "box", &["box", "meme"]).with_help(
                "box = the hook and captions in solid boxes. meme = white heavy text with a black outline and no box, the way TikTok and meme pages write on video (POV reels).",
            ),
            FieldDef::long("headline", "Hook", "This app lets Claude\ntrade Kalshi on paper first"),
            FieldDef::lines(
                "stamps",
                "Stamps",
                "",
                "Big text slammed onto the middle of the video at a moment: \"2.1 | 41 FPS\", \"7.5 | 144 FPS / after\". \"2.1-4 | text\" sets how long it stays (else until the next one, at most 2.5 s); \" / \" adds a small line under it. Only numbers and words that are on the recording itself.",
            ),
            FieldDef::lines(
                "punches",
                "Zoom punches",
                "",
                "A quick zoom onto a spot of the video: \"3.2 | 0.7,0.4\" zooms at 3.2 s onto the point 70% across and 40% down (fractions of the video), \"3.2 | 0.7,0.4 | 2 | 1.8\" = 2x for 1.8 s (default 1.7x for 1.4 s). Not in split framing.",
            ),
            FieldDef::lines(
                "captions",
                "Captions",
                "connect your AI\nit researches + forecasts\npaper trades only\nscored against the market",
                "One per line; spread evenly over the clip. Prefix \"4.5 | text\" to set a start time; a line with only a time (\"6.2 |\") clears the caption until the next one. Split framing shows them stream style: white outlined text, the word being said lit up.",
            ),
            FieldDef::select("accent", "Accent", "acme", &["brand", "green", "gold", "cyan", "red"])
                .with_help("Highlight colour. brand = the brand gradient; green reads as \"trading\"."),
            FieldDef::text("logo", "Logo", "").with_help(
                "Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.",
            ),
            FieldDef::text("cta", "End card title", ""),
            FieldDef::text("cta_sub", "End card line", "link in bio"),
            FieldDef::number("cta_seconds", "End card seconds", 2.4, 0.0, 6.0, 0.1).with_help("0 = no end card"),
            FieldDef::text("disclaimer", "Footer disclaimer", "Not financial advice.")
                .with_help("Small print on every frame, e.g. \"Not financial advice.\""),
            FieldDef::text("music", "Music", "").with_help("Optional audio file, trimmed to the reel and faded out."),
            FieldDef::number("music_volume", "Music volume", 0.8, 0.0, 1.0, 0.05),
        ]
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("clip") }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("clip", ctx.fields).total }

    /// The clip scene has no voice-over (its sound is the clip's own or the music).
    fn narration(&self, _ctx: &FrameCtx) -> Vec<Narration> { Vec::new() }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "clip", &assets, |c, f| draw_clip(c, f, transparent));
    }
}
