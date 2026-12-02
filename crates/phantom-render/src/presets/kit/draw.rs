//! Drawing helpers: alpha/scale scopes, round rects, gradients, colours, pills, logo
//! (`Ye`, `sn`, `Ve`, `Vs`, `Ot`, `is`, `wi`, `oF`, `kh`, `gw`, `Kce`).

use std::f32::consts::PI;

use tiny_skia::Pixmap;

use crate::canvas::{self, Style};
use crate::Canvas;

use super::math::{ease_out, hash01_b, lerp, progress};
use super::text::{family, set_font};

/// `Ye(e, alpha, fn)`: run `f` with `globalAlpha` multiplied by `alpha`, inside
/// save/restore. Skipped entirely when `alpha <= 0.001`.
pub fn with_alpha(c: &mut Canvas, alpha: f32, f: impl FnOnce(&mut Canvas)) {
    if alpha <= 0.001 {
        return;
    }
    c.save();
    let a = c.global_alpha() * alpha;
    c.set_global_alpha(a);
    f(c);
    c.restore();
}

/// `sn(e, scale, cx, cy, fn)`: run `f` scaled by `scale` around `(cx, cy)`, inside save/restore.
pub fn scaled(c: &mut Canvas, scale: f32, cx: f32, cy: f32, f: impl FnOnce(&mut Canvas)) {
    c.save();
    c.translate(cx, cy);
    c.scale(scale, scale);
    c.translate(-cx, -cy);
    f(c);
    c.restore();
}

/// Run `f` inside save/restore.
pub fn saved(c: &mut Canvas, f: impl FnOnce(&mut Canvas)) {
    c.save();
    f(c);
    c.restore();
}

/// `Ve(e, x, y, w, h, r)`: `beginPath()` + `roundRect` with the radius clamped to
/// half the width and height. Call `fill()`/`stroke()`/`clip()` after.
pub fn round_rect_path(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, r: f32) {
    c.begin_path();
    c.round_rect(x, y, w, h, r.min(w / 2.0).min(h / 2.0));
}

/// `Vs(e, x0, y0, x1, y1, colors)`: linear gradient with the colours spread evenly
/// (one colour → a single stop at 0). Usually called with the accent palette:
/// `gradient(c0, 0.0, c1, 0.0, &f.accent)`.
pub fn gradient(x0: f32, y0: f32, x1: f32, y1: f32, colors: &[&str]) -> Style {
    let n = colors.len();
    let stops: Vec<(f32, &str)> =
        colors.iter().enumerate().map(|(i, c)| (if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 }, *c)).collect();
    canvas::linear_gradient(x0, y0, x1, y1, &stops)
}

/// `Ot(hex, alpha)`: `"#RRGGBB"`/`"#RGB"` → `"rgba(r,g,b,alpha)"`. Non-hex input falls
/// back to [`canvas::with_alpha`] (the JS would produce garbage there).
pub fn rgba(hex: &str, alpha: f32) -> String {
    match parse_hex(hex) {
        Some((r, g, b)) => format!("rgba({r},{g},{b},{})", js_num(alpha)),
        None => canvas::with_alpha(hex, alpha),
    }
}

/// Format a number the way JS string interpolation does for typical values
/// (`0.3` → `"0.3"`, `1` → `"1"`).
pub fn js_num(v: f32) -> String {
    if v == v.trunc() && v.abs() < 1e15 { format!("{}", v as i64) } else { format!("{v}") }
}

/// `#RGB` / `#RRGGBB` → (r, g, b).
pub fn parse_hex(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.trim().trim_start_matches('#');
    let full: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
    if full.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(&full, 16).ok()?;
    Some(((v >> 16 & 255) as u8, (v >> 8 & 255) as u8, (v & 255) as u8))
}

/// `is(hex, k)`: lighten towards white (`k > 0`) or darken towards black (`k < 0`)
/// by fraction `|k|`. Returns `#rrggbb`.
pub fn shade(hex: &str, k: f32) -> String {
    let (r, g, b) = parse_hex(hex).unwrap_or((0, 0, 0));
    let f = |v: u8| {
        let v = v as f32;
        let o = if k >= 0.0 { v + (255.0 - v) * k } else { v * (1.0 + k) };
        (o.clamp(0.0, 255.0) + 0.5).floor() as u8
    };
    format!("#{:02x}{:02x}{:02x}", f(r), f(g), f(b))
}

/// `wi(a, b, f)`: mix two `#rrggbb` colours. Returns `#rrggbb`.
pub fn mix(a: &str, b: &str, f: f32) -> String {
    let (ar, ag, ab) = parse_hex(a).unwrap_or((0, 0, 0));
    let (br, bg, bb) = parse_hex(b).unwrap_or((0, 0, 0));
    let m = |x: u8, y: u8| (x as f32 * (1.0 - f) + y as f32 * f + 0.5).floor() as u8;
    format!("#{:02x}{:02x}{:02x}", m(ar, br), m(ag, bg), m(ab, bb))
}

/// Options of [`pill`] (`oF`'s `{size, weight, family, padX, align, fill, stroke, color}`).
#[derive(Clone, Debug)]
pub struct Pill<'a> {
    /// Font size; default 30.
    pub size: f32,
    /// Default 600.
    pub weight: u16,
    /// Default [`family::MONO`].
    pub family: &'a str,
    /// Horizontal padding; default `size * 0.75`.
    pub pad_x: Option<f32>,
    /// `"left"` (x is the left edge, default), `"center"` or `"right"`.
    pub align: &'a str,
    pub fill: Option<Style>,
    /// Stroke colour (3 px).
    pub stroke: Option<Style>,
    /// Text colour; default white.
    pub color: Option<Style>,
}

impl Default for Pill<'_> {
    fn default() -> Self {
        Pill { size: 30.0, weight: 600, family: family::MONO, pad_x: None, align: "left", fill: None, stroke: None, color: None }
    }
}

/// `oF(e, text, x, y, opts)`: the kicker pill: a fully rounded box `size * 1.9` tall
/// with `y` as its top, text vertically centred. Returns the pill width.
pub fn pill(c: &mut Canvas, text: &str, x: f32, y: f32, o: &Pill) -> f32 {
    let a = o.size;
    set_font(c, a, o.weight, o.family);
    let pad = o.pad_x.unwrap_or(a * 0.75);
    let w = c.measure_text(text) + pad * 2.0;
    let h = a * 1.9;
    let left = match o.align {
        "center" => x - w / 2.0,
        "right" => x - w,
        _ => x,
    };
    round_rect_path(c, left, y, w, h, h / 2.0);
    if let Some(f) = &o.fill {
        c.set_fill_style(f.clone());
        c.fill();
    }
    if let Some(s) = &o.stroke {
        c.set_stroke_style(s.clone());
        c.set_line_width(3.0);
        c.stroke();
    }
    c.set_fill_style(o.color.clone().unwrap_or_else(|| "#FFFFFF".into()));
    c.set_text_align_str("left");
    c.set_text_baseline_str("middle");
    c.fill_text(text, left + pad, y + h / 2.0 + a * 0.04);
    c.set_text_baseline_str("alphabetic");
    w
}

/// `kh(e, frame, cx, cy, size)`: the logo centred on `(cx, cy)`, `size` square, with a
/// purple glow (`rgba(168,85,247,0.75)`, blur `size/4`). Nothing when there is no logo.
pub fn draw_logo(c: &mut Canvas, logo: Option<&Pixmap>, cx: f32, cy: f32, size: f32) {
    let Some(img) = logo else { return };
    c.save();
    c.set_shadow_color("rgba(168,85,247,0.75)");
    c.set_shadow_blur(size * 0.25);
    c.draw_image(img, cx - size / 2.0, cy - size / 2.0, size, size);
    c.restore();
}

/// `gw(e, x, y, local, color, r0 = 60, r1 = 280)`: a 0.65 s burst: an expanding ring
/// from `r0` to `r1` plus 16 flying dots, fading out. `local` is seconds since it fired.
pub fn burst(c: &mut Canvas, x: f32, y: f32, local: f32, color: &str, r0: f32, r1: f32) {
    let o = progress(local, 0.0, 0.65);
    if o <= 0.0 || o >= 1.0 {
        return;
    }
    let l = ease_out(o);
    c.save();
    c.begin_path();
    c.arc(x, y, lerp(r0, r1, l), 0.0, PI * 2.0, false);
    c.set_line_width((1.0 - o) * 12.0);
    c.set_stroke_style(rgba(color, (1.0 - o) * 0.55));
    c.stroke();
    c.set_fill_style(rgba(color, 1.0 - o));
    for i in 0..16 {
        let fi = i as f32;
        let ang = fi / 16.0 * PI * 2.0 + hash01_b(fi + 3.0) * 0.5;
        let d = lerp(r0 * 0.8, r1 * (0.75 + hash01_b(fi + 11.0) * 0.6), l);
        let rad = (5.0 + hash01_b(fi + 7.0) * 6.0) * (1.0 - o * 0.8);
        c.begin_path();
        c.arc(x + ang.cos() * d, y + ang.sin() * d, rad, 0.0, PI * 2.0, false);
        c.fill();
    }
    c.restore();
}

/// `Kce(e, x, y, press)`: the mouse cursor arrow (tip at `x, y`), 2.3× scale, shrinking
/// up to 12% while `press` goes 0 → 1.
pub fn cursor(c: &mut Canvas, x: f32, y: f32, press: f32) {
    let s = (1.0 - press * 0.12) * 2.3;
    c.save();
    c.translate(x, y);
    c.scale(s, s);
    c.begin_path();
    c.move_to(0.0, 0.0);
    c.line_to(0.0, 34.0);
    c.line_to(9.0, 26.0);
    c.line_to(15.0, 40.0);
    c.line_to(21.0, 37.0);
    c.line_to(15.0, 24.0);
    c.line_to(26.0, 24.0);
    c.close_path();
    c.set_shadow_color("rgba(0,0,0,0.35)");
    c.set_shadow_blur(6.0);
    c.set_fill_style("#0B0B0F");
    c.fill();
    c.set_shadow_blur(0.0);
    c.set_line_width(2.2);
    c.set_stroke_style("#FFFFFF");
    c.stroke();
    c.restore();
}

/// Run `f` and blur what it draws by `sigma` px (`ctx.filter = "blur(Npx)"` around a
/// block). Shortcut for `set_filter` + restore.
pub fn blurred(c: &mut Canvas, sigma: f32, f: impl FnOnce(&mut Canvas)) {
    c.save();
    if sigma > 0.0 {
        c.set_filter(&format!("blur({sigma}px)"));
    }
    f(c);
    c.restore();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        assert_eq!(rgba("#6366F1", 0.3), "rgba(99,102,241,0.3)");
        assert_eq!(rgba("#fff", 1.0), "rgba(255,255,255,1)");
        assert_eq!(shade("#808080", 0.5), "#c0c0c0");
        assert_eq!(shade("#808080", -0.5), "#404040");
        assert_eq!(mix("#000000", "#ffffff", 0.5), "#808080");
        assert_eq!(parse_hex("nope"), None);
    }
}
