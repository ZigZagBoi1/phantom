//! Art-mode text and reaction overlays: `jce` (cartoon headline), `Dce` (ps2 dialogue
//! box), `Bce` (the big word over a character beat) and `Lce` (reaction props).

use std::f32::consts::PI;

use crate::canvas::linear_gradient;
use crate::Canvas;

use super::super::kit::{self, family, Beat, Frame, H, W};
use super::mascot::Head;

/// `Ice`: top of the cartoon headline.
const CARTOON_TOP: f32 = 340.0;

/// `jce(e, t, beat, local, _, first)`: comic lettering, words slam in with a tilt.
pub fn cartoon_headline(c: &mut Canvas, f: &Frame, b: &Beat, local: f32, first: bool) {
    let words = kit::accent_words(&b.headline);
    if words.is_empty() {
        return;
    }
    let fit = kit::fit_words(c, &words, 900.0, 80.0, 44.0, 3, 800, family::SANS);
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    let times = kit::headline_word_times(f.fields, b, &texts);
    let o = fit.size;
    kit::set_font(c, o, 800, family::SANS);
    c.set_text_align_str("left");
    c.set_text_baseline_str("alphabetic");
    c.set_line_join("round");
    let space = c.measure_text(" ");
    let lh = o * 1.18;
    let mut idx = 0usize;
    for (m, row) in fit.rows.iter().enumerate() {
        let widths: Vec<f32> = row.iter().map(|w| c.measure_text(&w.text)).collect();
        let total = widths.iter().sum::<f32>() + space * (row.len() as f32 - 1.0);
        let mut x = W / 2.0 - total / 2.0;
        let by = CARTOON_TOP + lh * (m as f32 + 0.85);
        for (k, word) in row.iter().enumerate() {
            let since = local - times[idx];
            let dim = if first && since < 0.0 { 0.35 } else { 1.0 };
            let tt = if since < 0.0 { if first { 1.0 } else { 0.0 } } else { kit::progress(since, 0.0, 0.28) };
            if tt > 0.0 {
                let a = if since < 0.0 { 1.0 } else { kit::lerp(0.3, 1.0, kit::ease_out_back(tt)) };
                let rot = (kit::hash01_b(idx as f32 + b.start * 7.0) - 0.5) * 0.12;
                let cx = x + widths[k] / 2.0;
                let cy = by - o * 0.35;
                c.save();
                c.set_global_alpha(c.global_alpha() * dim * kit::clamp01(tt * 3.0));
                c.translate(cx, cy);
                c.rotate(rot);
                c.scale(a, a);
                c.translate(-cx, -cy);
                c.set_fill_style("#0B0B10");
                c.fill_text(&word.text, x + o * 0.05, by + o * 0.09);
                c.set_line_width(o * 0.17);
                c.set_stroke_style("#0B0B10");
                c.stroke_text(&word.text, x, by);
                c.set_fill_style(if word.accent { "#FFE14D" } else { "#FFFFFF" });
                c.fill_text(&word.text, x, by);
                c.restore();
            }
            x += widths[k] + space;
            idx += 1;
        }
    }
}

/// `Dce(e, t, beat, local, settled, top)`: the ps2 game dialogue box with the
/// character's name tag; the line types out with the voice.
pub fn ps2_dialogue(c: &mut Canvas, f: &Frame, b: &Beat, local: f32, settled: bool, top: bool) {
    let words = kit::accent_words(&b.headline);
    if words.is_empty() {
        return;
    }
    let ox = 60.0;
    let bw = W - 120.0;
    let fit = kit::fit_words(c, &words, bw - 100.0, 60.0, 38.0, 3, 600, family::SANS);
    let size = fit.size;
    let lh = size * 1.3;
    let bh = (fit.rows.len() as f32 * lh + 90.0).max(230.0);
    let py = if top { 330.0 } else { 1500.0 - bh };
    let open = if settled { 1.0 } else { kit::ease_out(kit::progress(local, 0.0, 0.18)) };
    c.save();
    c.translate(W / 2.0, py + bh / 2.0);
    c.scale(1.0, kit::lerp(0.05, 1.0, open));
    c.translate(-W / 2.0, -(py + bh / 2.0));
    kit::round_rect_path(c, ox, py, bw, bh, 22.0);
    c.set_fill_style(linear_gradient(0.0, py, 0.0, py + bh, &[(0.0, "rgba(40,62,170,0.93)"), (1.0, "rgba(10,16,70,0.93)")]));
    c.fill();
    c.set_line_width(6.0);
    c.set_stroke_style("#E8ECFF");
    c.stroke();
    kit::round_rect_path(c, ox + 10.0, py + 10.0, bw - 20.0, bh - 20.0, 14.0);
    c.set_line_width(2.0);
    c.set_stroke_style("rgba(160,180,255,0.6)");
    c.stroke();
    c.restore();
    if open < 0.95 {
        return;
    }
    let name = {
        let n = f.text("char_name");
        if n.is_empty() { "KIP".to_string() } else { n.to_uppercase() }
    };
    kit::set_font(c, 34.0, 700, family::SANS);
    let tw = c.measure_text(&name) + 50.0;
    kit::round_rect_path(c, ox + 30.0, py - 34.0, tw, 58.0, 12.0);
    c.set_fill_style("#F2C94C");
    c.fill();
    c.set_line_width(4.0);
    c.set_stroke_style("#0A1046");
    c.stroke();
    c.set_fill_style("#0A1046");
    c.set_text_align_str("left");
    c.set_text_baseline_str("middle");
    c.fill_text(&name, ox + 55.0, py - 4.0);
    let total: usize = words.iter().map(|w| w.text.chars().count() + 1).sum();
    let secs = if b.vo_dur > 0.0 { b.vo_dur * 0.92 } else { total as f32 / 26.0 };
    let shown = if settled { total as i64 } else { (total as f32 * kit::clamp01((local - b.vo_start) / secs)).floor() as i64 };
    kit::set_font(c, size, 600, family::SANS);
    c.set_text_baseline_str("alphabetic");
    let space = c.measure_text(" ");
    let mut s = 0i64;
    for (a, row) in fit.rows.iter().enumerate() {
        let mut x = ox + 50.0;
        let y = py + 58.0 + lh * (a as f32 + 0.62);
        for w in row {
            let left = shown - s;
            if left > 0 {
                let part: String = w.text.chars().take(left as usize).collect();
                c.set_fill_style("rgba(0,0,0,0.6)");
                c.fill_text(&part, x + 3.0, y + 3.0);
                c.set_fill_style(if w.accent { "#FFD95A" } else { "#FFFFFF" });
                c.fill_text(&part, x, y);
            }
            s += w.text.chars().count() as i64 + 1;
            x += c.measure_text(&w.text) + space;
        }
    }
    if shown >= total as i64 && (f.t * 2.5).floor() as i64 % 2 == 0 {
        let tx = ox + bw - 60.0;
        let ty = py + bh - 40.0;
        c.begin_path();
        c.move_to(tx - 14.0, ty - 10.0);
        c.line_to(tx + 14.0, ty - 10.0);
        c.line_to(tx, ty + 8.0);
        c.close_path();
        c.set_fill_style("#FFFFFF");
        c.fill();
    }
}

/// `Bce(e, t, art, beat, local, settled)`: a character beat's `a` (big word / number
/// popping in over the mascot) and `b` (small line under it).
pub fn big_word(c: &mut Canvas, art: &str, b: &Beat, local: f32, settled: bool) {
    if b.a.is_empty() {
        return;
    }
    let r = if settled { 1.0 } else { kit::progress(local, kit::KY_DELAY, 0.3) };
    if r <= 0.0 {
        return;
    }
    let oy = if art == "ps2" { 540.0 } else if art == "cartoon" { 800.0 } else { 720.0 };
    let t = b.a.trim_start();
    let neg = t.starts_with('-') || t.starts_with('−');
    let pos = t.starts_with('+');
    let fit = kit::fit_text(c, &b.a, &kit::Fit::new(820.0, 190.0, 170.0).max_lines(1).weight(800));
    let sz = fit.size;
    let u = kit::lerp(0.2, 1.0, kit::ease_out_back(r));
    c.save();
    c.translate(W / 2.0, oy);
    c.scale(u, u);
    c.rotate(if art == "cartoon" { -0.05 } else { 0.0 });
    kit::set_font(c, sz, 800, family::SANS);
    c.set_text_align_str("center");
    c.set_text_baseline_str("middle");
    c.set_line_join("round");
    let tw = c.measure_text(&b.a);
    if art == "cartoon" {
        let p = (tw / 2.0 + 60.0).max(sz * 0.9);
        c.begin_path();
        for m in 0..28 {
            let ang = m as f32 / 28.0 * PI * 2.0;
            let w = if m % 2 == 1 { p * 0.8 } else { p * 1.05 };
            c.line_to(ang.cos() * w, ang.sin() * (w * 0.55).min(sz * 1.05));
        }
        c.close_path();
        c.set_fill_style(if neg { "#FF4D6D" } else if pos { "#38D27A" } else { "#FFFFFF" });
        c.fill();
        c.set_line_width(10.0);
        c.set_stroke_style("#0B0B10");
        c.stroke();
        c.set_line_width(sz * 0.16);
        c.stroke_text(&b.a, 0.0, 0.0);
        c.set_fill_style(if neg || pos { "#FFFFFF" } else { "#FFE14D" });
        c.fill_text(&b.a, 0.0, 0.0);
    } else if art == "ps2" {
        c.set_line_width(sz * 0.14);
        c.set_stroke_style("#1A0B3A");
        c.stroke_text(&b.a, 0.0, 0.0);
        let stops = if neg {
            [(0.0, "#FFB3B3"), (0.5, "#FF4040"), (1.0, "#A01010")]
        } else {
            [(0.0, "#FFF6B0"), (0.5, "#FFC93C"), (1.0, "#C27400")]
        };
        c.set_fill_style(linear_gradient(0.0, -sz / 2.0, 0.0, sz / 2.0, &stops));
        c.fill_text(&b.a, 0.0, 0.0);
    } else {
        c.set_shadow_color("rgba(40,20,90,0.25)");
        c.set_shadow_blur(40.0);
        c.set_shadow_offset(0.0, 14.0);
        kit::round_rect_path(c, -tw / 2.0 - 50.0, -sz * 0.72, tw + 100.0, sz * 1.44, sz * 0.4);
        c.set_fill_style("#FFFFFF");
        c.fill();
        c.set_shadow_color("transparent");
        c.set_shadow_blur(0.0);
        c.set_shadow_offset(0.0, 0.0);
        c.set_fill_style(if neg { "#E11D48" } else if pos { "#16A34A" } else { "#0B0B0F" });
        c.fill_text(&b.a, 0.0, 0.0);
    }
    c.restore();
    if !b.b.is_empty() {
        let e = kit::ease_out(kit::progress(local, kit::KY_DELAY + 0.2, 0.3));
        let alpha = if e != 0.0 { e } else if settled { 1.0 } else { 0.0 };
        kit::with_alpha(c, alpha, |c| {
            let p = kit::fit_text(c, &b.b, &kit::Fit::new(860.0, 90.0, 42.0).max_lines(2).weight(700));
            kit::set_font(c, p.size, 700, family::SANS);
            c.set_text_align_str("center");
            c.set_text_baseline_str("middle");
            c.set_line_join("round");
            for (gi, line) in p.lines.iter().enumerate() {
                let y = oy + sz * 0.75 + 30.0 + gi as f32 * p.lh;
                if art == "cartoon" || art == "ps2" {
                    c.set_line_width(9.0);
                    c.set_stroke_style(if art == "ps2" { "#0A1046" } else { "#0B0B10" });
                    c.stroke_text(line, W / 2.0, y);
                    c.set_fill_style("#FFFFFF");
                } else {
                    c.set_fill_style("rgba(11,11,15,0.6)");
                }
                c.fill_text(line, W / 2.0, y);
            }
        });
    }
}

/// `Lce(e, art, action, head, local)`: shock lines, thought bubbles, confetti, a tear,
/// a sweat drop or "HA"s around the mascot's head.
pub fn reaction(c: &mut Canvas, art: &str, action: &str, s: Head, local: f32) {
    let ink = if art == "cartoon" { "#0B0B10" } else if art == "ps2" { "#0A1046" } else { "rgba(40,20,90,0.55)" };
    let r = s.size * 0.6;
    let flat3d = art == "3d";
    let shape = |c: &mut Canvas, path: &dyn Fn(&mut Canvas), fill: &str| {
        c.set_line_join("round");
        c.set_line_width(if flat3d { 0.0 } else { 7.0 });
        c.set_stroke_style(ink);
        c.set_fill_style(fill);
        path(c);
        c.fill();
        if !flat3d {
            c.stroke();
        }
    };
    c.save();
    match action {
        "shock" => {
            let l = kit::progress(local, 0.02, 0.35);
            c.set_stroke_style(if flat3d { "#7C3AED" } else { ink });
            c.set_line_cap("round");
            c.set_line_width(12.0);
            for k in 0..7 {
                let h = -PI * (0.15 + k as f32 * 0.7 / 6.0);
                let u = r * 1.15;
                let fl = u + r * 0.55 * kit::ease_out(l);
                c.begin_path();
                c.move_to(s.x + h.cos() * u, s.y + h.sin() * u);
                c.line_to(s.x + h.cos() * fl, s.y + h.sin() * fl);
                c.stroke();
            }
        }
        "think" => {
            let l = kit::progress(local, 0.25, 0.5);
            let dir = if s.x > W / 2.0 { -1.0 } else { 1.0 };
            let clampx = |u: f32| (W - 90.0).min(u.max(90.0));
            for u in 0..3 {
                let uf = u as f32;
                let fa = kit::clamp01(l * 3.0 - uf);
                if fa <= 0.0 {
                    continue;
                }
                let px = clampx(s.x + dir * r * (0.9 + uf * 0.32));
                let py = (760.0 - uf * 40.0).max(s.y - r * (0.9 + uf * 0.42)) + (local * 3.0 + uf).sin() * 6.0;
                let rr = r * (0.09 + uf * 0.06);
                kit::with_alpha(c, fa, |c| {
                    shape(
                        c,
                        &|c: &mut Canvas| {
                            c.begin_path();
                            c.arc(px, py, rr, 0.0, PI * 2.0, false);
                        },
                        "#FFFFFF",
                    )
                });
            }
            if l >= 1.0 {
                kit::set_font(c, r * 0.6, 800, family::SANS);
                c.set_text_align_str("center");
                c.set_text_baseline_str("middle");
                let u = clampx(s.x + dir * r * 1.55);
                let fy = 680.0f32.max(s.y - r * 2.05);
                c.set_line_width(8.0);
                c.set_stroke_style(ink);
                if !flat3d {
                    c.stroke_text("?", u, fy);
                }
                c.set_fill_style(if flat3d { "#7C3AED" } else { "#FFE14D" });
                c.fill_text("?", u, fy);
            }
        }
        "cheer" => {
            let cols = ["#FF4D6D", "#FFE14D", "#4CC9F0", "#38D27A", "#B79CFF"];
            for k in 0..46 {
                let kf = k as f32;
                let u = local - kit::hash01_b(kf) * 0.6;
                if u < 0.0 {
                    continue;
                }
                let fx = (kit::hash01_b(kf + 50.0) * 1.2 - 0.1) * W + (u * 3.0 + kf).sin() * 30.0;
                let fy = -40.0 + u * (260.0 + kit::hash01_b(kf + 9.0) * 220.0);
                if fy <= H {
                    c.save();
                    c.translate(fx, fy);
                    c.rotate(u * (4.0 + kit::hash01_b(kf + 3.0) * 4.0));
                    c.set_fill_style(cols[k % cols.len()]);
                    c.fill_rect(-10.0, -5.0, 20.0, 10.0);
                    c.restore();
                }
            }
        }
        "sad" => {
            let l = kit::progress(local, 0.4, 1.2);
            if l > 0.0 {
                let cx = s.x + r * 0.45;
                let cy = s.y + r * 0.1 + l * r * 0.9;
                kit::with_alpha(c, 1.0 - l * 0.4, |c| {
                    shape(
                        c,
                        &|c: &mut Canvas| {
                            c.begin_path();
                            c.move_to(cx, cy - r * 0.22);
                            c.quadratic_curve_to(cx + r * 0.13, cy, cx, cy + r * 0.08);
                            c.quadratic_curve_to(cx - r * 0.13, cy, cx, cy - r * 0.22);
                        },
                        "#7CC8FF",
                    )
                });
            }
        }
        "facepalm" | "shrug" => {
            let l = kit::progress(local, 0.35, 0.3);
            if l > 0.0 {
                let cx = s.x + r * 0.95;
                let cy = s.y - r * 0.75 + (1.0 - kit::ease_out(l)) * -20.0;
                shape(
                    c,
                    &|c: &mut Canvas| {
                        c.begin_path();
                        c.move_to(cx, cy - r * 0.2);
                        c.quadratic_curve_to(cx + r * 0.12, cy, cx, cy + r * 0.08);
                        c.quadratic_curve_to(cx - r * 0.12, cy, cx, cy - r * 0.2);
                    },
                    "#BDE6FF",
                );
            }
        }
        "laugh" => {
            kit::set_font(c, r * 0.42, 800, family::SANS);
            c.set_text_align_str("center");
            c.set_text_baseline_str("middle");
            c.set_line_join("round");
            for (k, start) in [0.2f32, 0.5, 0.8].iter().enumerate() {
                let h = kit::progress(local, *start, 0.2);
                if h <= 0.0 {
                    continue;
                }
                let sign = if k % 2 == 1 { -1.0 } else { 1.0 };
                let u = s.x + sign * r * (1.1 + k as f32 * 0.15);
                let fy = s.y - r * (0.6 + k as f32 * 0.35);
                c.save();
                c.translate(u, fy);
                c.rotate(sign * 0.2);
                let sc = kit::ease_out_back(h);
                c.scale(sc, sc);
                c.set_line_width(8.0);
                c.set_stroke_style(ink);
                if !flat3d {
                    c.stroke_text("HA", 0.0, 0.0);
                }
                c.set_fill_style(if flat3d { "#7C3AED" } else { "#FFFFFF" });
                c.fill_text("HA", 0.0, 0.0);
                c.restore();
            }
        }
        _ => {}
    }
    c.restore();
}
