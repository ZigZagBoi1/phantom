//! The per-frame driver (`rw`) and everything it draws around a scene: the app
//! background (`qU`), the end card (`Gte`), the footer disclaimer (`qte`), vignette
//! and film grain (`Vte`), the channel banner (`Kte`); plus accents (`q2`), the safe
//! area (`Ua`), timing (`no`), images (`ow`/`Vm`), and the beat camera and post
//! effects (`ra`, `Ja`, `oa`, `Ca`).

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::Value;
use tiny_skia::Pixmap;

use crate::canvas::{self, radial_gradient};
use crate::{Canvas, FrameCtx};

use super::beats::{self, Beat};
use super::draw::{draw_logo, gradient, rgba, scaled, with_alpha};
use super::fields::{field_num, field_rows, field_str};
use super::math::{clamp01, ease_out, hash01, lerp, progress};
use super::text::{draw_lines, family, fit_text, set_font, Fit, Lines};

/// `D`: frame width.
pub const W: f32 = 1080.0;
/// `se`: frame height.
pub const H: f32 = 1920.0;
/// `Ho`: intro length of the list/stats/versus scenes (seconds).
pub const INTRO: f32 = 1.1;

/// `Ua`: safe area of the list/stats/versus/terminal/clip scenes (px).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SafeArea {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// `Ua = {left: 80, right: 1000, top: 250, bottom: 1520}`.
pub const SAFE: SafeArea = SafeArea { left: 80.0, right: 1000.0, top: 250.0, bottom: 1520.0 };

/// An accent palette: three colours, dark → light (`q2[name]`).
pub type Accent = [&'static str; 3];

/// `q2`: accent palettes by name.
pub const ACCENTS: [(&str, Accent); 5] = [
    ("krypt", ["#6366F1", "#A855F7", "#EC4899"]),
    ("green", ["#10B981", "#22C55E", "#A3E635"]),
    ("gold", ["#F59E0B", "#FBBF24", "#FDE68A"]),
    ("cyan", ["#06B6D4", "#38BDF8", "#818CF8"]),
    ("red", ["#EF4444", "#F43F5E", "#FB7185"]),
];

/// `q2[name] ?? q2.krypt`.
pub fn accent(name: &str) -> Accent {
    ACCENTS.iter().find(|(n, _)| *n == name).map_or(ACCENTS[0].1, |(_, a)| *a)
}

/// Scenes that run on the beat timeline (`Dte`, checked with `na`).
pub const BEAT_SCENES: [&str; 17] =
    ["story", "narrated", "meme", "stickman", "blox", "slides", "duo", "morph", "lecture", "space", "cutaway", "diorama", "ps2", "ink", "tv", "hose", "pixel"];

/// `na(id)`.
pub fn is_beat_scene(id: &str) -> bool {
    BEAT_SCENES.contains(&id)
}

/// Reel timing (`no` result): the scene body, the end card, and the total.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    pub body: f32,
    pub cta: f32,
    pub total: f32,
}

/// `OU(fields)`: typing time of the `post` scene's text (`len / cps`, cps default 42).
pub fn post_typing_seconds(fields: &BTreeMap<String, Value>) -> f32 {
    field_str(fields, "text").chars().count() as f32 / field_num(fields, "cps", 42.0).max(1.0)
}

/// One line of the `terminal` scene script (`UU`).
#[derive(Clone, Debug, PartialEq)]
pub struct TermLine {
    /// `"cmd"` (`$ `), `"ok"` (`✓ `), `"hi"` (`! `), `"out"` (`> `) or `"plain"`.
    pub kind: &'static str,
    pub text: String,
    pub start: f32,
    pub end: f32,
}

/// `UU(fields)`: the terminal script timing: commands type at `cps` (default 30)
/// after 0.25 s and pause 0.35 s; other lines appear every 0.45 s.
pub fn terminal_script(fields: &BTreeMap<String, Value>) -> (Vec<TermLine>, f32) {
    let cps = field_num(fields, "cps", 30.0).max(1.0);
    let mut n = 0.0;
    let mut out = Vec::new();
    for line in field_str(fields, "lines").split('\n') {
        if line.trim().is_empty() {
            continue;
        }
        let kind = if line.starts_with("$ ") {
            "cmd"
        } else if line.starts_with("✓ ") {
            "ok"
        } else if line.starts_with("! ") {
            "hi"
        } else if line.starts_with("> ") {
            "out"
        } else {
            "plain"
        };
        // JS slices 2 UTF-16 units; all four markers are 2 units.
        let text: String = if kind == "plain" { line.to_string() } else { line.chars().skip(2).collect() };
        if kind == "cmd" {
            let start = n + 0.25;
            let end = start + text.chars().count() as f32 / cps;
            out.push(TermLine { kind, text, start, end });
            n = end + 0.35;
        } else {
            out.push(TermLine { kind, text, start: n, end: n });
            n += 0.45;
        }
    }
    (out, n)
}

/// `no(preset, fields)`: body length per scene, plus the end card (`cta_seconds`,
/// default 2.4). Beat scenes with `loop: true` get no end card.
pub fn timing(preset: &str, fields: &BTreeMap<String, Value>) -> Timing {
    let cta = field_num(fields, "cta_seconds", 2.4).max(0.0);
    let rows = |k: &str| field_rows(fields, k).len() as f32;
    let body = match preset {
        "list" => INTRO + rows("items") * field_num(fields, "beat", 1.7) + field_num(fields, "hold", 1.6),
        "stats" => INTRO + rows("stats") * field_num(fields, "beat", 1.9),
        "versus" => INTRO + 0.6 + rows("rows") * field_num(fields, "beat", 0.9) + 0.4 + field_num(fields, "hold", 2.0),
        "post" => 0.7 + post_typing_seconds(fields) + 1.0 + field_num(fields, "hold", 2.2),
        "terminal" => 0.6 + terminal_script(fields).1 + 0.8 + field_num(fields, "hold", 2.4),
        "clip" => field_num(fields, "seconds", 12.0),
        p if is_beat_scene(p) => {
            let s = beats::beats_length(&beats::beats(fields));
            if matches!(fields.get("loop"), Some(Value::Bool(true))) {
                return Timing { body: s, cta: 0.0, total: s };
            }
            s
        }
        _ => 6.0,
    };
    let body = body.max(1.0);
    Timing { body, cta, total: body + cta }
}

/// Images a frame can show (loaded once per reel; see [`load_image`]).
#[derive(Clone, Default)]
pub struct FrameAssets {
    /// The `logo` field's image ([`load_logo`]).
    pub logo: Option<Arc<Pixmap>>,
    /// Channel banner drawn at the bottom of every frame (`t.banner`).
    pub banner: Option<Arc<Pixmap>>,
}

impl FrameAssets {
    /// Logo from the fields, no banner.
    pub fn from_fields(fields: &BTreeMap<String, Value>) -> Self {
        FrameAssets { logo: load_logo(fields), banner: None }
    }
}

/// What a scene's draw function receives (the JS `t` object of `rw`).
#[derive(Clone)]
pub struct Frame<'a> {
    pub fields: &'a BTreeMap<String, Value>,
    /// Scene id (`t.preset`).
    pub preset: &'a str,
    /// Seconds. Scenes see it capped at `timing.body + 0.3`.
    pub t: f32,
    pub timing: Timing,
    pub accent: Accent,
    pub logo: Option<Arc<Pixmap>>,
    /// Frame number (`t.frame`): `round(t * fps)` of the outer time.
    pub frame: u64,
    /// Top edge of the banner, when there is one (`t.bannerTop`).
    pub banner_top: Option<f32>,
    light: Rc<Cell<Option<bool>>>,
}

/// Frame rate used to number frames (only the grain uses it).
pub const FPS: f32 = 30.0;

impl<'a> Frame<'a> {
    /// A frame for `ctx` (no end card wrapper; see [`render_frame`]).
    pub fn new(ctx: &'a FrameCtx<'a>, preset: &'a str, assets: &FrameAssets) -> Self {
        let fields = ctx.fields;
        let banner_top = assets.banner.as_ref().filter(|b| b.width() > 0).map(|b| banner_rect(b).1);
        Frame {
            fields,
            preset,
            t: ctx.t,
            timing: timing(preset, fields),
            accent: accent(&field_str(fields, "accent")),
            logo: assets.logo.clone(),
            frame: (ctx.t * FPS).round().max(0.0) as u64,
            banner_top,
            light: Rc::new(Cell::new(None)),
        }
    }
    /// The same frame at another time (`{...t, t: x}`), sharing the light flag.
    pub fn at(&self, t: f32) -> Self {
        Frame { t, ..self.clone() }
    }
    /// `_e(fields, key)`.
    pub fn text(&self, key: &str) -> String {
        field_str(self.fields, key)
    }
    /// `cn(fields, key, def)`.
    pub fn num(&self, key: &str, def: f32) -> f32 {
        field_num(self.fields, key, def)
    }
    /// `Nc(fields, key)`.
    pub fn rows(&self, key: &str) -> Vec<Vec<String>> {
        field_rows(self.fields, key)
    }
    /// `fields[key] === true`.
    pub fn is_true(&self, key: &str) -> bool {
        super::fields::field_is_true(self.fields, key)
    }
    /// `cs(fields)`: the beat timeline (without voice clips).
    pub fn beats(&self) -> Vec<Beat> {
        beats::beats(self.fields)
    }
    /// `Di(light)`: tell the frame driver the scene is light (dark footer, softer vignette).
    pub fn set_light(&self, light: bool) {
        self.light.set(Some(light));
    }
    /// `GU(t)`: the light flag a scene set, else `theme == "light"`.
    pub fn is_light(&self) -> bool {
        self.light.get().unwrap_or_else(|| field_str(self.fields, "theme") == "light")
    }
    /// The logo pixmap, if any.
    pub fn logo(&self) -> Option<&Pixmap> {
        self.logo.as_deref()
    }
}

/// `kh(e, t, x, y, size)` with the frame's logo.
pub fn logo(c: &mut Canvas, f: &Frame, cx: f32, cy: f32, size: f32) {
    draw_logo(c, f.logo(), cx, cy, size);
}

// ───────────────────────────── images ─────────────────────────────

fn image_cache() -> &'static Mutex<HashMap<String, Option<Arc<Pixmap>>>> {
    static C: OnceLock<Mutex<HashMap<String, Option<Arc<Pixmap>>>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// `ow(path)` / `b_` / `Vm`: load an image file once (cached). PNG only (tiny-skia);
/// other formats give `None`, as does a missing file.
pub fn load_image(path: &str) -> Option<Arc<Pixmap>> {
    let path = path.trim();
    if path.is_empty() {
        return None;
    }
    let mut cache = image_cache().lock().unwrap_or_else(|e| e.into_inner());
    cache.entry(path.to_string()).or_insert_with(|| Pixmap::load_png(path).ok().map(Arc::new)).clone()
}

/// `Vm(fields.logo)`: `"none"` → no logo; empty → the bundled Krypt logo
/// (`assets/krypt.png`, if present); else the file.
pub fn load_logo(fields: &BTreeMap<String, Value>) -> Option<Arc<Pixmap>> {
    let v = field_str(fields, "logo");
    let v = v.trim();
    if v.eq_ignore_ascii_case("none") {
        return None;
    }
    if v.is_empty() {
        return load_image(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/krypt.png"));
    }
    load_image(v).or_else(|| load_image(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/krypt.png")))
}

// ───────────────────────────── backgrounds ─────────────────────────────

/// `qU(e, t)`: the default dark background: near-black, two drifting accent glows
/// (accent[1] top-left, accent[0] bottom-right) and a faint 72 px grid scrolling down.
pub fn app_background(c: &mut Canvas, t: f32, accent: &Accent) {
    c.set_fill_style("#060609");
    c.fill_rect(0.0, 0.0, W, H);
    let blobs = [
        (W * (0.18 + (t * 0.35).sin() * 0.05), H * (0.08 + (t * 0.3).cos() * 0.03), 900.0, accent[1], 0.3),
        (W * (0.92 + (t * 0.27).cos() * 0.04), H * (0.78 + (t * 0.33).sin() * 0.04), 820.0, accent[0], 0.2),
    ];
    for (x, y, r, col, a) in blobs {
        c.set_fill_style(radial_gradient(x, y, 0.0, x, y, r, &[(0.0, &rgba(col, a)), (1.0, &rgba(col, 0.0))]));
        c.fill_rect(0.0, 0.0, W, H);
    }
    c.save();
    c.set_stroke_style("rgba(255,255,255,0.035)");
    c.set_line_width(1.0);
    let step = 72.0;
    let off = (t * 12.0) % step;
    c.begin_path();
    let mut x = 0.0;
    while x <= W {
        c.move_to(x + 0.5, 0.0);
        c.line_to(x + 0.5, H);
        x += step;
    }
    let mut y = -step;
    while y <= H {
        c.move_to(0.0, y + off + 0.5);
        c.line_to(W, y + off + 0.5);
        y += step;
    }
    c.stroke();
    c.restore();
}

/// `Hte()`: the 256×256 grey noise tile used for film grain.
pub fn noise_tile() -> &'static Pixmap {
    static TILE: OnceLock<Pixmap> = OnceLock::new();
    TILE.get_or_init(|| {
        let mut p = Pixmap::new(256, 256).expect("tile");
        for (k, px) in p.data_mut().chunks_exact_mut(4).enumerate() {
            let v = (hash01((k * 4) as f32) * 255.0).round() as u8;
            px.copy_from_slice(&[v, v, v, 255]);
        }
        p
    })
}

/// `Vte(e, t)`: radial vignette (0.12 dark when the scene is light, else 0.55) and
/// 5% overlay film grain whose offset jumps every frame.
pub fn vignette_and_grain(c: &mut Canvas, f: &Frame) {
    let edge = if f.is_light() { "rgba(0,0,0,0.12)" } else { "rgba(0,0,0,0.55)" };
    c.set_fill_style(radial_gradient(W / 2.0, H / 2.0, H * 0.3, W / 2.0, H / 2.0, H * 0.75, &[(0.0, "rgba(0,0,0,0)"), (1.0, edge)]));
    c.fill_rect(0.0, 0.0, W, H);
    c.save();
    c.set_global_alpha(0.05);
    c.set_composite("overlay");
    let ox = (hash01(f.frame as f32) * 256.0).floor();
    let oy = (hash01(f.frame as f32 + 7.0) * 256.0).floor();
    c.translate(-ox, -oy);
    let tile = noise_tile();
    // Whole-pixel offsets at 1:1 scale: nearest sampling is exact and much faster.
    c.set_image_smoothing(false);
    // Same as fillStyle = createPattern(tile, "repeat"); fillRect(0, 0, W+256, H+256).
    let mut y = 0.0;
    while y < H + 256.0 {
        let mut x = 0.0;
        while x < W + 256.0 {
            c.draw_image(tile, x, y, 256.0, 256.0);
            x += 256.0;
        }
        y += 256.0;
    }
    c.restore();
}

/// `qte(e, t, y = 1585)`: the `disclaimer` field as small mono text centred at `y`.
pub fn disclaimer(c: &mut Canvas, f: &Frame, y: f32) {
    let s = f.text("disclaimer");
    if s.is_empty() {
        return;
    }
    set_font(c, 26.0, 500, family::MONO);
    c.set_text_align_str("center");
    c.set_fill_style(if f.is_light() { "rgba(0,0,0,0.45)" } else { "rgba(255,255,255,0.5)" });
    c.fill_text(&s, W / 2.0, y);
}

/// Footer y of [`disclaimer`] per scene (`None`: slides and lecture draw none).
pub fn disclaimer_y(preset: &str) -> Option<f32> {
    match preset {
        "slides" | "lecture" => None,
        "duo" => Some(1672.0),
        "pixel" => Some(1884.0),
        "hose" => Some(1770.0),
        "tv" => Some(1700.0),
        _ => Some(1585.0),
    }
}

/// `YU(img)`: the banner fitted into 900×200, centred, bottom at 1520 → (x, y, w, h).
pub fn banner_rect(img: &Pixmap) -> (f32, f32, f32, f32) {
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let k = (900.0 / iw).min(200.0 / ih);
    let (w, h) = (iw * k, ih * k);
    (W / 2.0 - w / 2.0, 1520.0 - h, w, h)
}

/// `Kte(e, img)`: the banner with rounded corners (14) and a soft shadow.
pub fn banner(c: &mut Canvas, img: &Pixmap) {
    let (x, y, w, h) = banner_rect(img);
    c.save();
    c.set_shadow_color("rgba(0,0,0,0.45)");
    c.set_shadow_blur(24.0);
    c.set_shadow_offset(0.0, 6.0);
    super::draw::round_rect_path(c, x, y, w, h, 14.0);
    c.set_fill_style("rgba(0,0,0,0.001)");
    c.fill();
    c.set_shadow_color("transparent");
    c.clip();
    c.draw_image(img, x, y, w, h);
    c.restore();
}

/// `Gte(e, t, local)`: the end card: dark veil, pulsing logo at y 700, the `cta`
/// title (default "krypt.cc") in the accent gradient at y 900, `cta_sub` under it.
pub fn end_card(c: &mut Canvas, f: &Frame, local: f32) {
    let i = ease_out(progress(local, 0.0, 0.35));
    with_alpha(c, i, |c| {
        c.set_fill_style("rgba(4,4,8,0.82)");
        c.fill_rect(0.0, 0.0, W, H);
        scaled(c, lerp(0.92, 1.0, i), W / 2.0, 900.0, |c| {
            let pulse = 1.0 + (local * 4.0).sin() * 0.03;
            scaled(c, pulse, W / 2.0, 700.0, |c| logo(c, f, W / 2.0, 700.0, 260.0));
            let title = {
                let s = f.text("cta");
                if s.is_empty() { "krypt.cc".to_string() } else { s }
            };
            let o = fit_text(c, &title, &Fit::new(900.0, 160.0, 130.0).max_lines(1));
            draw_lines(c, &o.lines, W / 2.0, 900.0, o.lh, &Lines::fill(gradient(160.0, 0.0, 920.0, 0.0, &f.accent)).with_glow(rgba(f.accent[1], 0.5)));
            let sub = f.text("cta_sub");
            if !sub.is_empty() {
                let s = fit_text(c, &sub, &Fit::new(860.0, 120.0, 46.0).weight(500).max_lines(2));
                draw_lines(c, &s.lines, W / 2.0, 1080.0, s.lh, &Lines::fill("rgba(255,255,255,0.78)"));
            }
        });
    });
}

/// `rw(e, opts)`: draw one whole frame of `preset`: background (unless
/// `ctx.transparent`), the scene (time capped at `body + 0.3`, fading and shrinking
/// to 94% over 0.3 s as the end card comes), the end card from `body + 0.2`, the
/// disclaimer, vignette + grain, and the banner. Returns the timing.
///
/// ```ignore
/// fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
///     kit::render_frame(ctx, c, "list", &kit::FrameAssets::from_fields(ctx.fields), |c, f| draw_list(c, f));
/// }
/// ```
pub fn render_frame(ctx: &FrameCtx, c: &mut Canvas, preset: &str, assets: &FrameAssets, scene: impl FnOnce(&mut Canvas, &Frame)) -> Timing {
    let f = Frame::new(ctx, preset, assets);
    let n = f.timing;
    c.save();
    if ctx.transparent {
        c.clear_rect(0.0, 0.0, W, H);
    } else {
        c.clear_rect(0.0, 0.0, W, H);
        app_background(c, f.t, &f.accent);
    }
    let o = if n.cta > 0.0 { progress(f.t, n.body, 0.3) } else { 0.0 };
    if o < 1.0 {
        let sf = f.at(f.t.min(n.body + 0.3));
        with_alpha(c, 1.0 - o, |c| scaled(c, lerp(1.0, 0.94, ease_out(o)), W / 2.0, H / 2.0, |c| scene(c, &sf)));
    }
    if n.cta > 0.0 && f.t >= n.body + 0.2 {
        end_card(c, &f, f.t - n.body - 0.2);
    }
    if let Some(y) = disclaimer_y(preset) {
        disclaimer(c, &f, y);
    }
    vignette_and_grain(c, &f);
    if let Some(b) = assets.banner.as_deref().filter(|b| b.width() > 0) {
        banner(c, b);
    }
    c.restore();
    n
}

// ───────────────────────────── beat camera & effects ─────────────────────────────

/// Camera state from a beat's picture effects (`ra` result).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Zoom.
    pub z: f32,
    /// Focus point (px) that ends up at the area centre.
    pub fx: f32,
    pub fy: f32,
    /// Shake offset (px) and roll (rad).
    pub dx: f32,
    pub dy: f32,
    pub rot: f32,
}

/// A rect in px (`{x, y, w, h}`); the whole frame by default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const FRAME: Rect = Rect { x: 0.0, y: 0.0, w: W, h: H };
}

/// `ra(beat, local, area = frame)`: zoom (punch in 1.85× over 0.07 s towards the
/// fx point), slowzoom (+25% over the rest of the beat) and shake (0.65 s decay).
pub fn camera(beat: &Beat, local: f32, area: Rect) -> Camera {
    let mut s = Camera { z: 1.0, fx: area.x + area.w / 2.0, fy: area.y + area.h / 2.0, dx: 0.0, dy: 0.0, rot: 0.0 };
    for fx in &beat.fx {
        let a = local - fx.at;
        if a < 0.0 {
            continue;
        }
        match fx.kind.as_str() {
            "zoom" => {
                let r = ease_out(progress(a, 0.0, 0.07));
                s.z *= lerp(1.0, 1.85, r);
                s.fx = lerp(s.fx, area.x + fx.x * area.w, r);
                s.fy = lerp(s.fy, area.y + fx.y * area.h, r);
            }
            "slowzoom" => s.z *= 1.0 + clamp01(a / (beat.dur - fx.at).max(0.6)) * 0.25,
            "shake" => {
                let r = (1.0 - a / 0.65).max(0.0);
                if r > 0.0 {
                    s.dx += ((a * 93.0).sin() * 30.0 + (a * 41.0).sin() * 14.0) * r;
                    s.dy += ((a * 79.0).cos() * 26.0 + (a * 57.0).sin() * 10.0) * r;
                    s.rot += (a * 61.0).sin() * 0.03 * r;
                }
            }
            _ => {}
        }
    }
    s
}

/// `Ja(cam)`: the camera moved at all.
pub fn camera_moved(cam: &Camera) -> bool {
    cam.z != 1.0 || cam.dx != 0.0 || cam.dy != 0.0 || cam.rot != 0.0
}

/// `oa(e, cam, area)`: apply the camera transform (call between save/restore).
pub fn apply_camera(c: &mut Canvas, cam: &Camera, area: Rect) {
    let cx = area.x + area.w / 2.0;
    let cy = area.y + area.h / 2.0;
    c.translate(cx + cam.dx, cy + cam.dy);
    if cam.rot != 0.0 {
        c.rotate(cam.rot);
    }
    c.scale(cam.z, cam.z);
    c.translate(-cam.fx, -cam.fy);
}

/// `Ca(e, beat, local)`: whole-frame post effects of a beat: `fry` (deep-fried:
/// contrast/saturation boost, 1/3.2 pixelation, orange overlay, glow) and `flash`
/// (white flash fading over 0.35 s). Works on the device pixels.
pub fn post_effects(c: &mut Canvas, beat: &Beat, local: f32) {
    if let Some(fry) = beat.fx.iter().find(|f| f.kind == "fry" && local >= f.at) {
        let (w, h) = (c.pix.width(), c.pix.height());
        let mut hot = c.pix.clone();
        canvas::apply_color_filters(&mut hot, &[canvas::FilterOp::Contrast(1.9), canvas::FilterOp::Saturate(2.8), canvas::FilterOp::Brightness(1.06)]);
        let (sw, sh) = (((w as f32) / 3.2).round() as u32, ((h as f32) / 3.2).round() as u32);
        let mut small = Canvas::new(sw, sh);
        small.draw_image(&hot, 0.0, 0.0, sw as f32, sh as f32);
        let l = ease_out(progress(local, fry.at, 0.08));
        c.save();
        c.reset_transform();
        c.set_global_alpha(l);
        c.set_image_smoothing(false);
        c.draw_image(&small.pix, 0.0, 0.0, w as f32, h as f32);
        c.set_image_smoothing(true);
        c.set_composite("overlay");
        c.set_fill_style("rgba(255,110,0,0.35)");
        c.fill_rect(0.0, 0.0, w as f32, h as f32);
        c.set_composite("lighter");
        c.set_global_alpha(l * 0.12);
        canvas::blur_pixmap(&mut hot, 10.0);
        c.draw_image(&hot, 0.0, 0.0, w as f32, h as f32);
        c.restore();
    }
    for fx in beat.fx.iter().filter(|f| f.kind == "flash") {
        let a = progress(local, fx.at, 0.35);
        if local >= fx.at && a < 1.0 {
            c.save();
            c.reset_transform();
            c.set_fill_style(format!("rgba(255,255,255,{:.3})", (1.0 - a) * 0.92));
            c.fill_rect(0.0, 0.0, c.width(), c.height());
            c.restore();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fields(v: Value) -> BTreeMap<String, Value> {
        v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    #[test]
    fn timings() {
        let f = fields(json!({"items": "a\nb\nc"}));
        let t = timing("list", &f);
        assert!((t.body - (1.1 + 3.0 * 1.7 + 1.6)).abs() < 1e-4);
        assert_eq!(t.cta, 2.4);
        let t = timing("stats", &fields(json!({"stats": "", "cta_seconds": 0})));
        assert_eq!(t.body, 1.1);
        assert_eq!(t.total, 1.1);
        let t = timing("story", &fields(json!({"beats": "2 | a\n3 | b", "loop": true})));
        assert_eq!((t.body, t.cta), (5.0, 0.0));
        let (lines, end) = terminal_script(&fields(json!({"lines": "$ ls\n> out\n\nplain"})));
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].kind, "cmd");
        assert!((lines[0].end - (0.25 + 2.0 / 30.0)).abs() < 1e-5);
        assert!((end - (lines[0].end + 0.35 + 0.9)).abs() < 1e-5);
        assert_eq!(accent("nope"), ACCENTS[0].1);
        assert_eq!(accent("gold")[0], "#F59E0B");
    }

    #[test]
    fn camera_fx() {
        let b = &beats::beats(&fields(json!({"beats": "3 | x | none | | | | zoom@1=0.25,0.25 shake@2"})))[0];
        let c0 = camera(b, 0.5, Rect::FRAME);
        assert!(!camera_moved(&c0));
        let c1 = camera(b, 1.5, Rect::FRAME);
        assert!((c1.z - 1.85).abs() < 1e-5 && (c1.fx - 270.0).abs() < 1e-3);
        assert!(camera_moved(&camera(b, 2.1, Rect::FRAME)));
    }
}
