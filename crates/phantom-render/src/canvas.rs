//! An HTML-Canvas-2D-style drawing API on top of tiny-skia.
//!
//! The v1.5.1 themes were written against `CanvasRenderingContext2D`; this
//! mirrors that API (snake_case) so they port almost line for line:
//!
//! ```ignore
//! c.save();
//! c.set_fill_style("rgba(17,17,26,0.92)");
//! c.begin_path(); c.round_rect(x, y, w, h, 30.0); c.fill();
//! c.set_font("700 100px Anton"); c.set_text_align(TextAlign::Center);
//! c.fill_text("HELLO", 540.0, 300.0);
//! c.restore();
//! ```
//!
//! Text is converted to vector paths, so transforms, gradients, strokes and
//! shadows apply to it exactly as to shapes.

use std::sync::{Arc, OnceLock};

use ab_glyph::{Font as _, FontArc, OutlineCurve};
use tiny_skia::{
    BlendMode, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder, Pattern,
    Pixmap, PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode, Stroke, StrokeDash, Transform,
};

pub use tiny_skia::Color;

// ───────────────────────────── colours ─────────────────────────────

/// Parse a CSS colour: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`,
/// `hsl()`, `hsla()` and a few names. Unknown strings give opaque black.
pub fn parse_color(s: &str) -> Color {
    try_parse_color(s).unwrap_or(Color::BLACK)
}

pub fn try_parse_color(s: &str) -> Option<Color> {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let h = |i: usize, n: usize| u8::from_str_radix(&hex[i..i + n], 16).ok();
        let d = |v: u8| v * 17;
        return Some(match hex.len() {
            3 => Color::from_rgba8(d(h(0, 1)?), d(h(1, 1)?), d(h(2, 1)?), 255),
            4 => Color::from_rgba8(d(h(0, 1)?), d(h(1, 1)?), d(h(2, 1)?), d(h(3, 1)?)),
            6 => Color::from_rgba8(h(0, 2)?, h(2, 2)?, h(4, 2)?, 255),
            8 => Color::from_rgba8(h(0, 2)?, h(2, 2)?, h(4, 2)?, h(6, 2)?),
            _ => return None,
        });
    }
    let lower = s.to_ascii_lowercase();
    if let Some(open) = lower.find('(') {
        let name = &lower[..open];
        let inner = lower[open + 1..].trim_end_matches(')');
        let parts: Vec<&str> = inner.split(|c| c == ',' || c == '/' || c == ' ').filter(|p| !p.is_empty()).collect();
        let num = |p: &str, scale: f32| -> Option<f32> {
            if let Some(v) = p.strip_suffix('%') { v.parse::<f32>().ok().map(|v| v / 100.0 * scale) } else { p.parse().ok() }
        };
        let alpha = parts.get(3).and_then(|p| num(p, 1.0)).unwrap_or(1.0).clamp(0.0, 1.0);
        return match name {
            "rgb" | "rgba" => {
                let c = |i: usize| num(parts.get(i)?, 255.0).map(|v| v.clamp(0.0, 255.0) / 255.0);
                Color::from_rgba(c(0)?, c(1)?, c(2)?, alpha)
            }
            "hsl" | "hsla" => {
                let hdeg = parts.first()?.trim_end_matches("deg").parse::<f32>().ok()?;
                let sat = num(parts.get(1)?, 1.0)?;
                let lig = num(parts.get(2)?, 1.0)?;
                let (r, g, b) = hsl_to_rgb(hdeg, sat, lig);
                Color::from_rgba(r, g, b, alpha)
            }
            _ => None,
        };
    }
    Some(match lower.as_str() {
        "white" => Color::WHITE,
        "black" => Color::BLACK,
        "transparent" | "none" => Color::TRANSPARENT,
        "red" => Color::from_rgba8(255, 0, 0, 255),
        "green" => Color::from_rgba8(0, 128, 0, 255),
        "blue" => Color::from_rgba8(0, 0, 255, 255),
        "yellow" => Color::from_rgba8(255, 255, 0, 255),
        "orange" => Color::from_rgba8(255, 165, 0, 255),
        "gray" | "grey" => Color::from_rgba8(128, 128, 128, 255),
        _ => return None,
    })
}

pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let h = h.rem_euclid(360.0) / 360.0;
    if s == 0.0 {
        return (l, l, l);
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t } else if t < 0.5 { q } else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 } else { p }
    };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

/// `Ot(color, alpha)` in the old code: same colour with a new alpha.
pub fn with_alpha(c: &str, a: f32) -> String {
    let c = parse_color(c);
    format!("rgba({},{},{},{})", (c.red() * 255.0).round(), (c.green() * 255.0).round(), (c.blue() * 255.0).round(), a.clamp(0.0, 1.0))
}

// ───────────────────────────── fonts ─────────────────────────────

struct FontFace {
    family: &'static str,
    weight: u16,
    italic: bool,
    font: FontArc,
}

macro_rules! face {
    ($fam:literal, $w:literal, $it:literal, $file:literal) => {
        ($fam, $w, $it, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/", $file)) as &'static [u8])
    };
}

fn faces() -> &'static [FontFace] {
    static FACES: OnceLock<Vec<FontFace>> = OnceLock::new();
    FACES.get_or_init(|| {
        let raw: &[(&'static str, u16, bool, &'static [u8])] = &[
            face!("anton", 400, false, "anton-400-normal.ttf"),
            face!("montserrat", 600, false, "montserrat-600-normal.ttf"),
            face!("montserrat", 800, false, "montserrat-800-normal.ttf"),
            face!("montserrat", 900, false, "montserrat-900-normal.ttf"),
            face!("chakra petch", 300, false, "chakra-petch-300-normal.ttf"),
            face!("chakra petch", 400, false, "chakra-petch-400-normal.ttf"),
            face!("chakra petch", 500, false, "chakra-petch-500-normal.ttf"),
            face!("chakra petch", 600, false, "chakra-petch-600-normal.ttf"),
            face!("chakra petch", 700, false, "chakra-petch-700-normal.ttf"),
            face!("chakra petch", 400, true, "chakra-petch-400-italic.ttf"),
            face!("chakra petch", 700, true, "chakra-petch-700-italic.ttf"),
            face!("jetbrains mono", 400, false, "jetbrains-mono-400-normal.ttf"),
            face!("jetbrains mono", 500, false, "jetbrains-mono-500-normal.ttf"),
            face!("jetbrains mono", 600, false, "jetbrains-mono-600-normal.ttf"),
            face!("press start 2p", 400, false, "press-start-2p-400-normal.ttf"),
        ];
        raw.iter()
            .map(|(family, weight, italic, bytes)| FontFace {
                family,
                weight: *weight,
                italic: *italic,
                font: FontArc::try_from_slice(bytes).expect("bundled font"),
            })
            .collect()
    })
}

/// A resolved CSS font: face plus pixel size.
#[derive(Clone)]
pub struct FontSpec {
    pub font: FontArc,
    pub size: f32,
    pub css: String,
}

impl FontSpec {
    /// Parse a CSS font shorthand like `"italic 700 100px \"Chakra Petch\", sans-serif"`.
    /// Families map onto the bundled fonts; generic families fall back sensibly
    /// (monospace → JetBrains Mono, everything else → Chakra Petch / Montserrat).
    pub fn parse(css: &str) -> FontSpec {
        let lower = css.to_ascii_lowercase();
        let italic = lower.contains("italic") || lower.contains("oblique");
        let mut weight = 400u16;
        let mut size = 16.0f32;
        let mut rest = lower.as_str();
        for tok in lower.split_whitespace() {
            if let Some(px) = tok.strip_suffix("px") {
                if let Ok(v) = px.parse::<f32>() {
                    size = v;
                    rest = &lower[lower.find(tok).unwrap() + tok.len()..];
                    break;
                }
            }
            match tok {
                "bold" | "bolder" => weight = 700,
                "lighter" => weight = 300,
                t => {
                    if let Ok(w) = t.parse::<u16>() {
                        weight = w;
                    }
                }
            }
        }
        let families: Vec<String> = rest
            .split(',')
            .map(|f| f.trim().trim_matches(|c| c == '"' || c == '\'').trim().to_string())
            .filter(|f| !f.is_empty())
            .collect();
        let fallback = |f: &str| -> Option<&'static str> {
            Some(match f {
                "monospace" | "ui-monospace" | "menlo" | "consolas" | "courier new" => "jetbrains mono",
                "impact" | "bebas neue" | "oswald" => "anton",
                "sans-serif" | "system-ui" | "-apple-system" | "segoe ui" | "inter" | "arial" | "helvetica" => "montserrat",
                "pixel" | "vt323" => "press start 2p",
                _ => return None,
            })
        };
        let want: Vec<String> = families
            .iter()
            .map(|f| f.clone())
            .chain(families.iter().filter_map(|f| fallback(f).map(String::from)))
            .chain(["chakra petch".to_string()])
            .collect();
        let all = faces();
        for fam in want {
            let cands: Vec<&FontFace> = all.iter().filter(|f| f.family == fam).collect();
            if cands.is_empty() {
                continue;
            }
            let best = cands
                .iter()
                .min_by_key(|f| (f.italic != italic) as i32 * 1000 + (f.weight as i32 - weight as i32).abs())
                .unwrap();
            return FontSpec { font: best.font.clone(), size, css: css.to_string() };
        }
        FontSpec { font: all[0].font.clone(), size, css: css.to_string() }
    }

    pub fn measure(&self, s: &str) -> f32 {
        let scale = self.size / self.font.units_per_em().unwrap_or(1000.0);
        let mut w = 0.0;
        let mut prev = None;
        for ch in s.chars() {
            let g = self.font.glyph_id(ch);
            if let Some(p) = prev {
                w += self.font.kern_unscaled(p, g) * scale;
            }
            w += self.font.h_advance_unscaled(g) * scale;
            prev = Some(g);
        }
        w
    }

    pub fn ascent(&self) -> f32 {
        self.font.ascent_unscaled() / self.font.units_per_em().unwrap_or(1000.0) * self.size
    }

    pub fn descent(&self) -> f32 {
        -self.font.descent_unscaled() / self.font.units_per_em().unwrap_or(1000.0) * self.size
    }

    /// Text as a path, left edge at x=0 on the alphabetic baseline y=0.
    fn path(&self, s: &str, letter_spacing: f32) -> Option<Path> {
        let upem = self.font.units_per_em().unwrap_or(1000.0);
        let k = self.size / upem;
        let mut pb = PathBuilder::new();
        let mut pen = 0.0f32;
        let mut prev = None;
        for ch in s.chars() {
            let g = self.font.glyph_id(ch);
            if let Some(p) = prev {
                pen += self.font.kern_unscaled(p, g) * k;
            }
            if let Some(outline) = self.font.outline(g) {
                let mut last: Option<ab_glyph::Point> = None;
                let tp = |p: ab_glyph::Point| (pen + p.x * k, -p.y * k);
                for c in &outline.curves {
                    let (start, end) = match c {
                        OutlineCurve::Line(a, b) => (*a, *b),
                        OutlineCurve::Quad(a, _, b) => (*a, *b),
                        OutlineCurve::Cubic(a, _, _, b) => (*a, *b),
                    };
                    if last.map_or(true, |l| (l.x - start.x).abs() > 1e-3 || (l.y - start.y).abs() > 1e-3) {
                        if last.is_some() {
                            pb.close();
                        }
                        let (x, y) = tp(start);
                        pb.move_to(x, y);
                    }
                    match c {
                        OutlineCurve::Line(_, b) => { let (x, y) = tp(*b); pb.line_to(x, y) }
                        OutlineCurve::Quad(_, c1, b) => { let (cx, cy) = tp(*c1); let (x, y) = tp(*b); pb.quad_to(cx, cy, x, y) }
                        OutlineCurve::Cubic(_, c1, c2, b) => {
                            let (ax, ay) = tp(*c1); let (bx, by) = tp(*c2); let (x, y) = tp(*b);
                            pb.cubic_to(ax, ay, bx, by, x, y)
                        }
                    }
                    last = Some(end);
                }
                if last.is_some() {
                    pb.close();
                }
            }
            pen += self.font.h_advance_unscaled(g) * k + letter_spacing;
            prev = Some(g);
        }
        pb.finish()
    }
}

// ───────────────────────────── styles ─────────────────────────────

#[derive(Clone, Debug)]
pub enum Style {
    Color(Color),
    Linear { x0: f32, y0: f32, x1: f32, y1: f32, stops: Vec<(f32, Color)> },
    Radial { x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32, stops: Vec<(f32, Color)> },
    /// `ctx.createPattern(img, "repeat")`: the image tiled from the user-space origin.
    Pattern { image: Arc<Pixmap>, smoothing: bool },
}

impl From<&str> for Style {
    fn from(s: &str) -> Self { Style::Color(parse_color(s)) }
}
impl From<String> for Style {
    fn from(s: String) -> Self { Style::Color(parse_color(&s)) }
}
impl From<&String> for Style {
    fn from(s: &String) -> Self { Style::Color(parse_color(s)) }
}
impl From<Color> for Style {
    fn from(c: Color) -> Self { Style::Color(c) }
}

/// Like `ctx.createLinearGradient(...)` followed by `addColorStop`s.
pub fn linear_gradient(x0: f32, y0: f32, x1: f32, y1: f32, stops: &[(f32, &str)]) -> Style {
    Style::Linear { x0, y0, x1, y1, stops: stops.iter().map(|(o, c)| (*o, parse_color(c))).collect() }
}

/// Like `ctx.createPattern(img, "repeat")`. The image is tiled in user space
/// (so `translate` before filling shifts the tiles, as in the browser).
pub fn pattern(img: &Pixmap) -> Style {
    Style::Pattern { image: Arc::new(img.clone()), smoothing: true }
}

/// [`pattern`] from an already shared image (no copy).
pub fn pattern_shared(img: Arc<Pixmap>) -> Style {
    Style::Pattern { image: img, smoothing: true }
}

/// One step of a CSS `filter` (`ctx.filter = "blur(4px) saturate(2)"`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FilterOp {
    Blur(f32),
    Brightness(f32),
    Contrast(f32),
    Saturate(f32),
    Grayscale(f32),
    Sepia(f32),
    Invert(f32),
    /// Degrees.
    HueRotate(f32),
    Opacity(f32),
}

/// Parse a CSS filter list. `"none"`/empty gives an empty list; unknown functions are skipped.
pub fn parse_filter(css: &str) -> Vec<FilterOp> {
    let mut out = Vec::new();
    let mut rest = css.trim();
    while let Some(open) = rest.find('(') {
        let name = rest[..open].trim().to_ascii_lowercase();
        let Some(close) = rest[open..].find(')') else { break };
        let arg = rest[open + 1..open + close].trim().to_string();
        rest = &rest[open + close + 1..];
        let num = |s: &str| -> Option<f32> {
            let s = s.trim();
            if let Some(v) = s.strip_suffix('%') {
                v.trim().parse::<f32>().ok().map(|v| v / 100.0)
            } else {
                s.trim_end_matches("px").trim_end_matches("deg").trim().parse().ok()
            }
        };
        let v = if arg.is_empty() { None } else { num(&arg) };
        out.push(match name.as_str() {
            "blur" => FilterOp::Blur(v.unwrap_or(0.0)),
            "brightness" => FilterOp::Brightness(v.unwrap_or(1.0)),
            "contrast" => FilterOp::Contrast(v.unwrap_or(1.0)),
            "saturate" => FilterOp::Saturate(v.unwrap_or(1.0)),
            "grayscale" => FilterOp::Grayscale(v.unwrap_or(1.0)),
            "sepia" => FilterOp::Sepia(v.unwrap_or(1.0)),
            "invert" => FilterOp::Invert(v.unwrap_or(1.0)),
            "hue-rotate" => FilterOp::HueRotate(v.unwrap_or(0.0)),
            "opacity" => FilterOp::Opacity(v.unwrap_or(1.0)),
            _ => continue,
        });
    }
    out
}

/// Apply colour filters (everything except blur, which is [`blur_pixmap`]) to
/// premultiplied pixels, using the CSS Filter Effects matrices.
pub fn apply_color_filters(p: &mut Pixmap, ops: &[FilterOp]) {
    let mats: Vec<[f32; 12]> = ops.iter().filter_map(|op| color_matrix(*op)).collect();
    let opacity: f32 = ops.iter().map(|op| if let FilterOp::Opacity(a) = op { a.clamp(0.0, 1.0) } else { 1.0 }).product();
    if mats.is_empty() && opacity >= 1.0 {
        return;
    }
    for px in p.data_mut().chunks_exact_mut(4) {
        let a = px[3] as f32 / 255.0;
        if a <= 0.0 {
            continue;
        }
        let (mut r, mut g, mut b) = (px[0] as f32 / 255.0 / a, px[1] as f32 / 255.0 / a, px[2] as f32 / 255.0 / a);
        for m in &mats {
            let nr = m[0] * r + m[1] * g + m[2] * b + m[3];
            let ng = m[4] * r + m[5] * g + m[6] * b + m[7];
            let nb = m[8] * r + m[9] * g + m[10] * b + m[11];
            r = nr.clamp(0.0, 1.0);
            g = ng.clamp(0.0, 1.0);
            b = nb.clamp(0.0, 1.0);
        }
        let a2 = a * opacity;
        px[0] = (r * a2 * 255.0).round() as u8;
        px[1] = (g * a2 * 255.0).round() as u8;
        px[2] = (b * a2 * 255.0).round() as u8;
        px[3] = (a2 * 255.0).round() as u8;
    }
}

fn color_matrix(op: FilterOp) -> Option<[f32; 12]> {
    Some(match op {
        FilterOp::Brightness(k) => [k, 0.0, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, 0.0, k, 0.0],
        FilterOp::Contrast(k) => {
            let o = 0.5 - 0.5 * k;
            [k, 0.0, 0.0, o, 0.0, k, 0.0, o, 0.0, 0.0, k, o]
        }
        FilterOp::Saturate(s) => [
            0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s, 0.0,
            0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s, 0.0,
            0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s, 0.0,
        ],
        FilterOp::Grayscale(k) => return color_matrix(FilterOp::Saturate(1.0 - k.clamp(0.0, 1.0))),
        FilterOp::Sepia(k) => {
            let i = 1.0 - k.clamp(0.0, 1.0);
            [
                0.393 + 0.607 * i, 0.769 - 0.769 * i, 0.189 - 0.189 * i, 0.0,
                0.349 - 0.349 * i, 0.686 + 0.314 * i, 0.168 - 0.168 * i, 0.0,
                0.272 - 0.272 * i, 0.534 - 0.534 * i, 0.131 + 0.869 * i, 0.0,
            ]
        }
        FilterOp::Invert(k) => {
            let k = k.clamp(0.0, 1.0);
            let m = 1.0 - 2.0 * k;
            [m, 0.0, 0.0, k, 0.0, m, 0.0, k, 0.0, 0.0, m, k]
        }
        FilterOp::HueRotate(deg) => {
            let (s, c) = deg.to_radians().sin_cos();
            [
                0.213 + c * 0.787 - s * 0.213, 0.715 - c * 0.715 - s * 0.715, 0.072 - c * 0.072 + s * 0.928, 0.0,
                0.213 - c * 0.213 + s * 0.143, 0.715 + c * 0.285 + s * 0.140, 0.072 - c * 0.072 - s * 0.283, 0.0,
                0.213 - c * 0.213 - s * 0.787, 0.715 - c * 0.715 + s * 0.715, 0.072 + c * 0.928 + s * 0.072, 0.0,
            ]
        }
        FilterOp::Blur(_) | FilterOp::Opacity(_) => return None,
    })
}

/// Like `ctx.createRadialGradient(...)` followed by `addColorStop`s.
pub fn radial_gradient(x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32, stops: &[(f32, &str)]) -> Style {
    Style::Radial { x0, y0, r0, x1, y1, r1, stops: stops.iter().map(|(o, c)| (*o, parse_color(c))).collect() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextAlign { #[default] Left, Center, Right }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextBaseline { #[default] Alphabetic, Top, Middle, Bottom, Hanging, Ideographic }

#[derive(Clone)]
struct State {
    transform: Transform,
    alpha: f32,
    fill: Style,
    stroke: Style,
    line_width: f32,
    cap: LineCap,
    join: LineJoin,
    miter: f32,
    dash: Vec<f32>,
    dash_offset: f32,
    font: FontSpec,
    align: TextAlign,
    baseline: TextBaseline,
    letter_spacing: f32,
    shadow_color: Color,
    shadow_blur: f32,
    shadow_x: f32,
    shadow_y: f32,
    blend: BlendMode,
    clip: Option<Arc<Mask>>,
    smoothing: bool,
    filter: Vec<FilterOp>,
}

/// A drawing surface with the Canvas 2D API.
pub struct Canvas {
    pub pix: Pixmap,
    state: State,
    stack: Vec<State>,
    path: PathBuilder,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Canvas {
        Canvas::from_pixmap(Pixmap::new(width.max(1), height.max(1)).expect("canvas size"))
    }

    pub fn from_pixmap(pix: Pixmap) -> Canvas {
        Canvas {
            pix,
            state: State {
                transform: Transform::identity(),
                alpha: 1.0,
                fill: Style::Color(Color::BLACK),
                stroke: Style::Color(Color::BLACK),
                line_width: 1.0,
                cap: LineCap::Butt,
                join: LineJoin::Miter,
                miter: 10.0,
                dash: Vec::new(),
                dash_offset: 0.0,
                font: FontSpec::parse("10px sans-serif"),
                align: TextAlign::Left,
                baseline: TextBaseline::Alphabetic,
                letter_spacing: 0.0,
                shadow_color: Color::TRANSPARENT,
                shadow_blur: 0.0,
                shadow_x: 0.0,
                shadow_y: 0.0,
                blend: BlendMode::SourceOver,
                clip: None,
                smoothing: true,
                filter: Vec::new(),
            },
            stack: Vec::new(),
            path: PathBuilder::new(),
        }
    }

    pub fn width(&self) -> f32 { self.pix.width() as f32 }
    pub fn height(&self) -> f32 { self.pix.height() as f32 }

    // ── state ──
    pub fn save(&mut self) { self.stack.push(self.state.clone()); }
    pub fn restore(&mut self) {
        if let Some(s) = self.stack.pop() {
            self.state = s;
        }
    }
    pub fn translate(&mut self, x: f32, y: f32) { self.state.transform = self.state.transform.pre_translate(x, y); }
    pub fn scale(&mut self, x: f32, y: f32) { self.state.transform = self.state.transform.pre_scale(x, y); }
    pub fn rotate(&mut self, rad: f32) {
        self.state.transform = self.state.transform.pre_concat(Transform::from_rotate(rad.to_degrees()));
    }
    /// `ctx.transform(a,b,c,d,e,f)`
    pub fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.state.transform = self.state.transform.pre_concat(Transform::from_row(a, b, c, d, e, f));
    }
    pub fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.state.transform = Transform::from_row(a, b, c, d, e, f);
    }
    pub fn reset_transform(&mut self) { self.state.transform = Transform::identity(); }
    pub fn get_transform(&self) -> Transform { self.state.transform }

    pub fn global_alpha(&self) -> f32 { self.state.alpha }
    pub fn set_global_alpha(&mut self, a: f32) { self.state.alpha = a.clamp(0.0, 1.0); }
    pub fn set_fill_style(&mut self, s: impl Into<Style>) { self.state.fill = s.into(); }
    pub fn set_stroke_style(&mut self, s: impl Into<Style>) { self.state.stroke = s.into(); }
    pub fn set_line_width(&mut self, w: f32) { if w > 0.0 && w.is_finite() { self.state.line_width = w; } }
    pub fn line_width(&self) -> f32 { self.state.line_width }
    pub fn set_line_cap(&mut self, cap: &str) {
        self.state.cap = match cap { "round" => LineCap::Round, "square" => LineCap::Square, _ => LineCap::Butt };
    }
    pub fn set_line_join(&mut self, join: &str) {
        self.state.join = match join { "round" => LineJoin::Round, "bevel" => LineJoin::Bevel, _ => LineJoin::Miter };
    }
    pub fn set_miter_limit(&mut self, m: f32) { self.state.miter = m; }
    pub fn set_line_dash(&mut self, dash: &[f32]) { self.state.dash = dash.to_vec(); }
    pub fn set_line_dash_offset(&mut self, o: f32) { self.state.dash_offset = o; }
    pub fn set_font(&mut self, css: &str) {
        if self.state.font.css != css {
            self.state.font = FontSpec::parse(css);
        }
    }
    pub fn font(&self) -> &FontSpec { &self.state.font }
    pub fn set_text_align(&mut self, a: TextAlign) { self.state.align = a; }
    /// Accepts the CSS strings: left/start, center, right/end.
    pub fn set_text_align_str(&mut self, a: &str) {
        self.state.align = match a { "center" => TextAlign::Center, "right" | "end" => TextAlign::Right, _ => TextAlign::Left };
    }
    pub fn set_text_baseline(&mut self, b: TextBaseline) { self.state.baseline = b; }
    pub fn set_text_baseline_str(&mut self, b: &str) {
        self.state.baseline = match b {
            "top" => TextBaseline::Top,
            "middle" => TextBaseline::Middle,
            "bottom" => TextBaseline::Bottom,
            "hanging" => TextBaseline::Hanging,
            "ideographic" => TextBaseline::Ideographic,
            _ => TextBaseline::Alphabetic,
        };
    }
    /// `ctx.letterSpacing = "4px"`
    pub fn set_letter_spacing(&mut self, px: f32) { self.state.letter_spacing = px; }
    pub fn set_shadow_color(&mut self, c: &str) { self.state.shadow_color = parse_color(c); }
    pub fn set_shadow_blur(&mut self, b: f32) { self.state.shadow_blur = b.max(0.0); }
    pub fn set_shadow_offset(&mut self, x: f32, y: f32) { self.state.shadow_x = x; self.state.shadow_y = y; }
    pub fn set_image_smoothing(&mut self, on: bool) { self.state.smoothing = on; }
    /// `ctx.filter = "blur(10px) saturate(2)"`; `"none"` clears it. While a filter is
    /// set, every fill/stroke/text/image is drawn to a layer, filtered, then composited.
    pub fn set_filter(&mut self, css: &str) { self.state.filter = parse_filter(css); }
    pub fn filter(&self) -> &[FilterOp] { &self.state.filter }
    /// `ctx.globalCompositeOperation`
    pub fn set_composite(&mut self, op: &str) {
        self.state.blend = match op {
            "lighter" => BlendMode::Plus,
            "multiply" => BlendMode::Multiply,
            "screen" => BlendMode::Screen,
            "overlay" => BlendMode::Overlay,
            "darken" => BlendMode::Darken,
            "lighten" => BlendMode::Lighten,
            "color-dodge" => BlendMode::ColorDodge,
            "color-burn" => BlendMode::ColorBurn,
            "hard-light" => BlendMode::HardLight,
            "soft-light" => BlendMode::SoftLight,
            "difference" => BlendMode::Difference,
            "exclusion" => BlendMode::Exclusion,
            "destination-out" => BlendMode::DestinationOut,
            "destination-in" => BlendMode::DestinationIn,
            "destination-over" => BlendMode::DestinationOver,
            "source-atop" => BlendMode::SourceAtop,
            "source-in" => BlendMode::SourceIn,
            "source-out" => BlendMode::SourceOut,
            "xor" => BlendMode::Xor,
            "copy" => BlendMode::Source,
            _ => BlendMode::SourceOver,
        };
    }

    // ── path ──
    pub fn begin_path(&mut self) { self.path = PathBuilder::new(); }
    pub fn move_to(&mut self, x: f32, y: f32) { self.path.move_to(x, y); }
    pub fn line_to(&mut self, x: f32, y: f32) {
        if self.path.is_empty() { self.path.move_to(x, y) } else { self.path.line_to(x, y) }
    }
    pub fn quadratic_curve_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        if self.path.is_empty() { self.path.move_to(cx, cy) }
        self.path.quad_to(cx, cy, x, y);
    }
    pub fn bezier_curve_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        if self.path.is_empty() { self.path.move_to(c1x, c1y) }
        self.path.cubic_to(c1x, c1y, c2x, c2y, x, y);
    }
    pub fn close_path(&mut self) { self.path.close(); }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.path.move_to(x, y);
        self.path.line_to(x + w, y);
        self.path.line_to(x + w, y + h);
        self.path.line_to(x, y + h);
        self.path.close();
    }
    /// `ctx.roundRect(x, y, w, h, r)` with one radius for all corners.
    pub fn round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        self.round_rect4(x, y, w, h, [r; 4]);
    }
    /// Radii in order top-left, top-right, bottom-right, bottom-left.
    pub fn round_rect4(&mut self, x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) {
        let (x, w) = if w < 0.0 { (x + w, -w) } else { (x, w) };
        let (y, h) = if h < 0.0 { (y + h, -h) } else { (y, h) };
        let m = w.min(h) / 2.0;
        let [tl, tr, br, bl] = r.map(|v| v.clamp(0.0, m));
        const K: f32 = 0.552_284_8;
        let p = &mut self.path;
        p.move_to(x + tl, y);
        p.line_to(x + w - tr, y);
        p.cubic_to(x + w - tr + tr * K, y, x + w, y + tr - tr * K, x + w, y + tr);
        p.line_to(x + w, y + h - br);
        p.cubic_to(x + w, y + h - br + br * K, x + w - br + br * K, y + h, x + w - br, y + h);
        p.line_to(x + bl, y + h);
        p.cubic_to(x + bl - bl * K, y + h, x, y + h - bl + bl * K, x, y + h - bl);
        p.line_to(x, y + tl);
        p.cubic_to(x, y + tl - tl * K, x + tl - tl * K, y, x + tl, y);
        p.close();
    }
    /// `ctx.arc(x, y, r, start, end, anticlockwise)`
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, start: f32, end: f32, ccw: bool) {
        self.ellipse(cx, cy, r, r, 0.0, start, end, ccw);
    }
    /// `ctx.ellipse(...)`
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, start: f32, end: f32, ccw: bool) {
        use std::f32::consts::TAU;
        let mut sweep = end - start;
        if !ccw {
            if sweep >= TAU { sweep = TAU } else { sweep = sweep.rem_euclid(TAU); if sweep == 0.0 && end != start { sweep = TAU } }
        } else if -sweep >= TAU {
            sweep = -TAU
        } else {
            sweep = -((-sweep).rem_euclid(TAU));
            if sweep == 0.0 && end != start { sweep = -TAU }
        }
        let (sr, cr) = rot.sin_cos();
        let pt = |a: f32| {
            let (s, c) = a.sin_cos();
            let (x, y) = (rx * c, ry * s);
            (cx + x * cr - y * sr, cy + x * sr + y * cr)
        };
        let segs = ((sweep.abs() / (std::f32::consts::FRAC_PI_2)).ceil() as usize).max(1);
        let step = sweep / segs as f32;
        let (x0, y0) = pt(start);
        if self.path.is_empty() { self.path.move_to(x0, y0) } else { self.path.line_to(x0, y0) }
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let mut a = start;
        for _ in 0..segs {
            let b = a + step;
            let (sa, ca) = a.sin_cos();
            let (sb, cb) = b.sin_cos();
            let d = |x: f32, y: f32| (cx + x * cr - y * sr, cy + x * sr + y * cr);
            let c1 = d(rx * (ca - k * sa), ry * (sa + k * ca));
            let c2 = d(rx * (cb + k * sb), ry * (sb - k * cb));
            let e = d(rx * cb, ry * sb);
            self.path.cubic_to(c1.0, c1.1, c2.0, c2.1, e.0, e.1);
            a = b;
        }
    }

    fn take_path(&self) -> Option<Path> { self.path.clone().finish() }

    // ── painting ──
    fn shader<'a>(&self, style: &'a Style) -> Shader<'a> {
        let stops = |s: &[(f32, Color)]| s.iter().map(|(o, c)| GradientStop::new(o.clamp(0.0, 1.0), *c)).collect::<Vec<_>>();
        match style {
            Style::Color(c) => Shader::SolidColor(*c),
            Style::Linear { x0, y0, x1, y1, stops: s } => {
                if s.len() == 1 { return Shader::SolidColor(s[0].1) }
                LinearGradient::new(Point::from_xy(*x0, *y0), Point::from_xy(*x1, *y1), stops(s), SpreadMode::Pad, Transform::identity())
                    .unwrap_or(Shader::SolidColor(s.first().map_or(Color::TRANSPARENT, |x| x.1)))
            }
            Style::Radial { x0, y0, r0, x1, y1, r1, stops: s } => {
                if s.len() == 1 { return Shader::SolidColor(s[0].1) }
                // tiny-skia's radial starts at radius 0: map the stops onto r0..r1 so an
                // inner radius (createRadialGradient(x, y, r0, x, y, r1)) works.
                let mapped: Vec<(f32, Color)>;
                let s: &[(f32, Color)] = if *r0 > 0.0 && *r1 > *r0 {
                    let k = |o: f32| (r0 + o.clamp(0.0, 1.0) * (r1 - r0)) / r1;
                    mapped = std::iter::once((0.0, s[0].1)).chain(s.iter().map(|(o, c)| (k(*o), *c))).collect();
                    &mapped
                } else {
                    s
                };
                RadialGradient::new(Point::from_xy(*x0, *y0), Point::from_xy(*x1, *y1), *r1, stops(s), SpreadMode::Pad, Transform::identity())
                    .unwrap_or(Shader::SolidColor(s.last().map_or(Color::TRANSPARENT, |x| x.1)))
            }
            Style::Pattern { image, smoothing } => {
                let q = if *smoothing && self.state.smoothing { tiny_skia::FilterQuality::Bilinear } else { tiny_skia::FilterQuality::Nearest };
                Pattern::new(image.as_ref().as_ref(), SpreadMode::Repeat, q, 1.0, Transform::identity())
            }
        }
    }

    fn paint<'a>(&self, style: &'a Style) -> Paint<'a> {
        let mut p = Paint { shader: self.shader(style), anti_alias: true, blend_mode: self.state.blend, ..Default::default() };
        if self.state.alpha < 1.0 {
            p.shader.apply_opacity(self.state.alpha);
        }
        p
    }

    fn stroke_props(&self) -> Stroke {
        Stroke {
            width: self.state.line_width,
            miter_limit: self.state.miter,
            line_cap: self.state.cap,
            line_join: self.state.join,
            dash: if self.state.dash.len() >= 2 {
                let mut d = self.state.dash.clone();
                if d.len() % 2 == 1 { d.extend(d.clone()) }
                StrokeDash::new(d, self.state.dash_offset)
            } else {
                None
            },
        }
    }

    fn has_shadow(&self) -> bool {
        self.state.shadow_color.alpha() > 0.0 && (self.state.shadow_blur > 0.0 || self.state.shadow_x != 0.0 || self.state.shadow_y != 0.0)
    }

    /// Draw `path` (already in user space) filled or stroked, with shadow if set.
    fn draw_path(&mut self, path: &Path, stroke: bool, rule: FillRule) {
        if !self.state.filter.is_empty() {
            self.draw_filtered(path, stroke, rule, None);
            return;
        }
        let ts = self.state.transform;
        if self.has_shadow() {
            self.draw_shadow(path, stroke, rule);
        }
        let clip = self.state.clip.clone();
        if stroke {
            let style = self.state.stroke.clone();
            let paint = self.paint(&style);
            let st = self.stroke_props();
            self.pix.stroke_path(path, &paint, &st, ts, clip.as_deref());
        } else {
            let style = self.state.fill.clone();
            let paint = self.paint(&style);
            self.pix.fill_path(path, &paint, rule, ts, clip.as_deref());
        }
    }

    /// Filtered drawing: render `path` (filled with `image` when given) into a
    /// device-space layer around its bounds, run the filter, composite the layer.
    /// The shadow is skipped while a filter is set.
    fn draw_filtered(&mut self, path: &Path, stroke: bool, rule: FillRule, image: Option<Paint<'_>>) {
        let ts = self.state.transform;
        let Some(dev) = path.clone().transform(ts) else { return };
        let mut b = dev.bounds();
        if stroke {
            let pad = self.state.line_width * ts.get_scale().0.abs().max(ts.get_scale().1.abs());
            b = Rect::from_ltrb(b.left() - pad, b.top() - pad, b.right() + pad, b.bottom() + pad).unwrap_or(b);
        }
        let blur: f32 = self.state.filter.iter().map(|f| if let FilterOp::Blur(r) = f { *r } else { 0.0 }).sum();
        let pad = (blur * 1.5).ceil() + 2.0;
        let (cw, ch) = (self.pix.width() as f32, self.pix.height() as f32);
        let l = (b.left() - pad).max(-pad).floor();
        let t = (b.top() - pad).max(-pad).floor();
        let r = (b.right() + pad).min(cw + pad).ceil();
        let btm = (b.bottom() + pad).min(ch + pad).ceil();
        if r <= l || btm <= t {
            return;
        }
        let (w, h) = ((r - l) as u32, (btm - t) as u32);
        if w == 0 || h == 0 || w > 8192 || h > 8192 {
            return;
        }
        let Some(mut layer) = Pixmap::new(w, h) else { return };
        let lt = ts.post_translate(-l, -t);
        if let Some(mut p) = image {
            p.blend_mode = BlendMode::SourceOver;
            layer.fill_path(path, &p, rule, lt, None);
        } else if stroke {
            let style = self.state.stroke.clone();
            let mut paint = self.paint(&style);
            paint.blend_mode = BlendMode::SourceOver;
            layer.stroke_path(path, &paint, &self.stroke_props(), lt, None);
        } else {
            let style = self.state.fill.clone();
            let mut paint = self.paint(&style);
            paint.blend_mode = BlendMode::SourceOver;
            layer.fill_path(path, &paint, rule, lt, None);
        }
        for op in self.state.filter.clone() {
            match op {
                // CSS blur(r) is a Gaussian with standard deviation r.
                FilterOp::Blur(s) => blur_pixmap(&mut layer, s),
                other => apply_color_filters(&mut layer, &[other]),
            }
        }
        let pp = PixmapPaint { opacity: 1.0, blend_mode: self.state.blend, quality: tiny_skia::FilterQuality::Nearest };
        let clip = self.state.clip.clone();
        self.pix.draw_pixmap(l as i32, t as i32, layer.as_ref(), &pp, Transform::identity(), clip.as_deref());
    }

    fn draw_shadow(&mut self, path: &Path, stroke: bool, rule: FillRule) {
        let ts = self.state.transform;
        let Some(dev) = path.clone().transform(ts) else { return };
        let mut b = dev.bounds();
        if stroke {
            let pad = self.state.line_width * ts.get_scale().0.abs().max(ts.get_scale().1.abs());
            b = Rect::from_ltrb(b.left() - pad, b.top() - pad, b.right() + pad, b.bottom() + pad).unwrap_or(b);
        }
        let blur = self.state.shadow_blur;
        let pad = (blur * 1.5).ceil() + 2.0;
        let (ox, oy) = (b.left() - pad, b.top() - pad);
        let (w, h) = ((b.width() + pad * 2.0).ceil() as u32, (b.height() + pad * 2.0).ceil() as u32);
        if w == 0 || h == 0 || w > 8192 || h > 8192 { return }
        let Some(mut layer) = Pixmap::new(w, h) else { return };
        let mut paint = Paint { shader: Shader::SolidColor(self.state.shadow_color), anti_alias: true, ..Default::default() };
        paint.shader.apply_opacity(self.state.alpha);
        let lt = ts.post_translate(-ox, -oy);
        if stroke {
            layer.stroke_path(path, &paint, &self.stroke_props(), lt, None);
        } else {
            layer.fill_path(path, &paint, rule, lt, None);
        }
        if blur > 0.0 {
            blur_pixmap(&mut layer, blur / 2.0);
        }
        let pp = PixmapPaint { opacity: 1.0, blend_mode: self.state.blend, quality: tiny_skia::FilterQuality::Nearest };
        let clip = self.state.clip.clone();
        self.pix.draw_pixmap(
            (ox + self.state.shadow_x).round() as i32,
            (oy + self.state.shadow_y).round() as i32,
            layer.as_ref(),
            &pp,
            Transform::identity(),
            clip.as_deref(),
        );
    }

    pub fn fill(&mut self) {
        if let Some(p) = self.take_path() { self.draw_path(&p, false, FillRule::Winding) }
    }
    pub fn fill_even_odd(&mut self) {
        if let Some(p) = self.take_path() { self.draw_path(&p, false, FillRule::EvenOdd) }
    }
    pub fn stroke(&mut self) {
        if let Some(p) = self.take_path() { self.draw_path(&p, true, FillRule::Winding) }
    }
    /// Intersect the clip with the current path (`ctx.clip()`).
    pub fn clip(&mut self) {
        let Some(p) = self.take_path() else { return };
        let (w, h) = (self.pix.width(), self.pix.height());
        let mut m = Mask::new(w, h).expect("mask");
        m.fill_path(&p, FillRule::Winding, true, self.state.transform);
        if let Some(old) = &self.state.clip {
            let (a, b) = (m.data_mut(), old.data());
            for (x, y) in a.iter_mut().zip(b) {
                *x = ((*x as u16 * *y as u16) / 255) as u8;
            }
        }
        self.state.clip = Some(Arc::new(m));
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let saved = std::mem::replace(&mut self.path, PathBuilder::new());
        self.rect(x, y, w, h);
        self.fill();
        self.path = saved;
    }
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let saved = std::mem::replace(&mut self.path, PathBuilder::new());
        self.rect(x, y, w, h);
        self.stroke();
        self.path = saved;
    }
    pub fn clear_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.save();
        self.set_composite("copy");
        self.set_global_alpha(1.0);
        self.state.shadow_color = Color::TRANSPARENT;
        self.set_fill_style(Color::TRANSPARENT);
        self.fill_rect(x, y, w, h);
        self.restore();
    }
    /// Fill the whole surface ignoring transform/clip.
    pub fn clear(&mut self, c: Color) { self.pix.fill(c); }

    // ── text ──
    pub fn measure_text(&self, s: &str) -> f32 {
        self.state.font.measure(s) + self.state.letter_spacing * s.chars().count() as f32
    }

    fn text_origin(&self, s: &str, x: f32, y: f32) -> (f32, f32) {
        let f = &self.state.font;
        let w = self.measure_text(s);
        let dx = match self.state.align { TextAlign::Left => 0.0, TextAlign::Center => -w / 2.0, TextAlign::Right => -w };
        let (asc, desc) = (f.ascent(), f.descent());
        let dy = match self.state.baseline {
            TextBaseline::Alphabetic => 0.0,
            TextBaseline::Top | TextBaseline::Hanging => asc,
            TextBaseline::Middle => (asc - desc) / 2.0,
            TextBaseline::Bottom | TextBaseline::Ideographic => -desc,
        };
        (x + dx, y + dy)
    }

    fn text_path(&self, s: &str, x: f32, y: f32) -> Option<Path> {
        let (ox, oy) = self.text_origin(s, x, y);
        self.state.font.path(s, self.state.letter_spacing)?.transform(Transform::from_translate(ox, oy))
    }

    pub fn fill_text(&mut self, s: &str, x: f32, y: f32) {
        if let Some(p) = self.text_path(s, x, y) { self.draw_path(&p, false, FillRule::Winding) }
    }
    pub fn stroke_text(&mut self, s: &str, x: f32, y: f32) {
        if let Some(p) = self.text_path(s, x, y) { self.draw_path(&p, true, FillRule::Winding) }
    }

    // ── images ──
    /// `ctx.drawImage(img, dx, dy, dw, dh)`
    pub fn draw_image(&mut self, img: &Pixmap, dx: f32, dy: f32, dw: f32, dh: f32) {
        self.draw_image_sub(img, 0.0, 0.0, img.width() as f32, img.height() as f32, dx, dy, dw, dh);
    }
    /// `ctx.drawImage(img, sx, sy, sw, sh, dx, dy, dw, dh)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_image_sub(&mut self, img: &Pixmap, sx: f32, sy: f32, sw: f32, sh: f32, dx: f32, dy: f32, dw: f32, dh: f32) {
        if sw <= 0.0 || sh <= 0.0 || dw == 0.0 || dh == 0.0 { return }
        let quality = if self.state.smoothing { tiny_skia::FilterQuality::Bicubic } else { tiny_skia::FilterQuality::Nearest };
        let (kx, ky) = (dw / sw, dh / sh);
        let pat = Transform::from_row(kx, 0.0, 0.0, ky, dx - sx * kx, dy - sy * ky);
        let mut paint = Paint {
            shader: Pattern::new(img.as_ref(), SpreadMode::Pad, quality, self.state.alpha, pat),
            anti_alias: true,
            blend_mode: self.state.blend,
            ..Default::default()
        };
        paint.anti_alias = self.state.smoothing;
        let Some(rect) = Rect::from_xywh(dx.min(dx + dw), dy.min(dy + dh), dw.abs(), dh.abs()) else { return };
        let path = PathBuilder::from_rect(rect);
        if !self.state.filter.is_empty() {
            self.draw_filtered(&path, false, FillRule::Winding, Some(paint));
            return;
        }
        if self.has_shadow() {
            self.draw_shadow(&path, false, FillRule::Winding);
        }
        let clip = self.state.clip.clone();
        self.pix.fill_path(&path, &paint, FillRule::Winding, self.state.transform, clip.as_deref());
    }
    /// Draw another canvas (offscreen buffers in the old code).
    pub fn draw_canvas(&mut self, other: &Canvas, dx: f32, dy: f32) {
        self.draw_image(&other.pix, dx, dy, other.width(), other.height());
    }
}

/// Three-pass box blur approximating a Gaussian with standard deviation `sigma`.
pub fn blur_pixmap(p: &mut Pixmap, sigma: f32) {
    if sigma < 0.5 { return }
    let (w, h) = (p.width() as usize, p.height() as usize);
    let r = ((sigma * 3.0_f32.sqrt()).round() as usize).max(1);
    let data = p.data_mut();
    let mut buf = vec![0u8; data.len()];
    for _ in 0..3 {
        box_pass(data, &mut buf, w, h, r, true);
        box_pass(&buf.clone(), data, w, h, r, false);
    }
}

fn box_pass(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize, horizontal: bool) {
    let (outer, inner) = if horizontal { (h, w) } else { (w, h) };
    let idx = |o: usize, i: usize| if horizontal { (o * w + i) * 4 } else { (i * w + o) * 4 };
    let div = (2 * r + 1) as u32;
    for o in 0..outer {
        let mut acc = [0u32; 4];
        for k in 0..=r.min(inner - 1) {
            for c in 0..4 { acc[c] += src[idx(o, k) + c] as u32 }
        }
        for i in 0..inner {
            for c in 0..4 { dst[idx(o, i) + c] = (acc[c] / div) as u8 }
            if i + r + 1 < inner { for c in 0..4 { acc[c] += src[idx(o, i + r + 1) + c] as u32 } }
            if i >= r { for c in 0..4 { acc[c] -= src[idx(o, i - r) + c] as u32 } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        let c = parse_color("rgba(255, 0, 0, 0.5)");
        assert!((c.red() - 1.0).abs() < 1e-3 && (c.alpha() - 0.5).abs() < 1e-3);
        assert_eq!(parse_color("#fff"), Color::WHITE);
        let g = parse_color("#00ff0080");
        assert!((g.green() - 1.0).abs() < 1e-3 && (g.alpha() - 128.0 / 255.0).abs() < 1e-3);
        let h = parse_color("hsl(0, 100%, 50%)");
        assert!((h.red() - 1.0).abs() < 1e-3 && h.green() < 1e-3);
    }

    #[test]
    fn fonts_resolve() {
        let f = FontSpec::parse("800 90px Montserrat, sans-serif");
        assert_eq!(f.size, 90.0);
        assert!(f.measure("HELLO") > 100.0);
        let m = FontSpec::parse("500 24px \"JetBrains Mono\"");
        assert!((m.measure("ii") - m.measure("WW")).abs() < 0.01, "monospace");
    }

    #[test]
    fn draws() {
        let mut c = Canvas::new(200, 100);
        c.set_fill_style("#ff0000");
        c.begin_path();
        c.round_rect(10.0, 10.0, 100.0, 50.0, 12.0);
        c.fill();
        c.set_shadow_color("rgba(0,0,0,0.5)");
        c.set_shadow_blur(10.0);
        c.set_font("700 40px Anton");
        c.set_fill_style("white");
        c.set_text_align(TextAlign::Center);
        c.fill_text("Hi", 100.0, 80.0);
        c.begin_path();
        c.arc(150.0, 50.0, 20.0, 0.0, std::f32::consts::TAU, false);
        c.stroke();
        let px = c.pix.pixel(50, 30).unwrap();
        assert_eq!(px.red(), 255);
    }
}
