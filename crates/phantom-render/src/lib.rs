//! Reel rendering.
//!
//! Every theme is a [`Preset`] that draws one frame at time `t` onto a
//! [`canvas::Canvas`] (an HTML-Canvas-2D-style API). [`encode`] streams those
//! frames to ffmpeg as raw RGBA, where they are composited over an optional
//! background clip, mixed with the voice and music, and encoded.

pub mod audio;
pub mod canvas;
pub mod encode;
pub mod gfx3d;
pub mod presets;
pub mod styles;
pub mod text;

use std::collections::BTreeMap;

use phantom_core::{Reel, Word};
use serde_json::Value;

pub use canvas::Canvas;
pub use encode::{render_reel, RenderInput, RenderOptions};

/// Frame size every preset is designed for (the old app's `D` × `se`).
pub const W: f32 = 1080.0;
pub const H: f32 = 1920.0;

/// Everything a preset needs to draw a frame.
pub struct FrameCtx<'a> {
    pub reel: &'a Reel,
    /// Field values: the reel's own, falling back to the preset's defaults.
    pub fields: &'a BTreeMap<String, Value>,
    /// Word timeline (from the voice, or spread evenly over the script timings).
    pub words: &'a [Word],
    /// Seconds since the start of the reel.
    pub t: f32,
    /// Total length of the reel in seconds.
    pub duration: f32,
    pub width: u32,
    pub height: u32,
    pub fonts: &'a text::Fonts,
    /// True when a background clip will be composited underneath: draw no opaque background.
    pub transparent: bool,
}

impl FrameCtx<'_> {
    /// Text field (`_e(fields, key)` in the old code). Numbers are formatted.
    pub fn text(&self, key: &str) -> String {
        match self.fields.get(key) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => String::new(),
            Some(v) => v.to_string(),
        }
    }
    /// Number field with a default (`cn(fields, key, def)`).
    pub fn num(&self, key: &str, def: f32) -> f32 {
        match self.fields.get(key) {
            Some(Value::Number(n)) => n.as_f64().map_or(def, |v| v as f32),
            Some(Value::String(s)) => s.trim().parse().unwrap_or(def),
            Some(Value::Bool(b)) => *b as u8 as f32,
            _ => def,
        }
    }
    /// Boolean field.
    pub fn flag(&self, key: &str) -> bool {
        match self.fields.get(key) {
            Some(Value::Bool(b)) => *b,
            Some(Value::String(s)) => matches!(s.as_str(), "true" | "1" | "yes" | "on"),
            Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
            _ => false,
        }
    }
    /// Non-empty lines of a multi-line field (`Nc(fields, key)`).
    pub fn lines(&self, key: &str) -> Vec<String> {
        self.text(key).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
    }
    /// Lines of a field split into `|` columns (trimmed).
    pub fn rows(&self, key: &str) -> Vec<Vec<String>> {
        self.lines(key).iter().map(|l| l.split('|').map(|c| c.trim().to_string()).collect()).collect()
    }
}

/// Kind of a preset field, shown as the matching control in the UI.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum FieldKind {
    Text,
    LongText,
    /// One item per line; `help` describes the `|` columns.
    Lines,
    Number { min: f32, max: f32, step: f32 },
    Select { options: Vec<String> },
    Color,
    Toggle,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct FieldDef {
    pub key: &'static str,
    pub label: &'static str,
    #[serde(flatten)]
    pub kind: FieldKind,
    pub default: Value,
    pub help: &'static str,
}

impl FieldDef {
    pub fn text(key: &'static str, label: &'static str, default: &str) -> Self {
        Self { key, label, kind: FieldKind::Text, default: Value::String(default.into()), help: "" }
    }
    pub fn long(key: &'static str, label: &'static str, default: &str) -> Self {
        Self { key, label, kind: FieldKind::LongText, default: Value::String(default.into()), help: "" }
    }
    pub fn lines(key: &'static str, label: &'static str, default: &str, help: &'static str) -> Self {
        Self { key, label, kind: FieldKind::Lines, default: Value::String(default.into()), help }
    }
    pub fn number(key: &'static str, label: &'static str, default: f32, min: f32, max: f32, step: f32) -> Self {
        Self { key, label, kind: FieldKind::Number { min, max, step }, default: serde_json::json!(default), help: "" }
    }
    pub fn select(key: &'static str, label: &'static str, default: &str, options: &[&str]) -> Self {
        Self {
            key,
            label,
            kind: FieldKind::Select { options: options.iter().map(|s| s.to_string()).collect() },
            default: Value::String(default.into()),
            help: "",
        }
    }
    pub fn color(key: &'static str, label: &'static str, default: &str) -> Self {
        Self { key, label, kind: FieldKind::Color, default: Value::String(default.into()), help: "" }
    }
    pub fn toggle(key: &'static str, label: &'static str, default: bool) -> Self {
        Self { key, label, kind: FieldKind::Toggle, default: Value::Bool(default), help: "" }
    }
    pub fn with_help(mut self, help: &'static str) -> Self {
        self.help = help;
        self
    }
}

/// A line the voice reads, and when.
#[derive(Debug, Clone, PartialEq)]
pub struct Narration {
    pub at: f32,
    pub text: String,
}

pub trait Preset: Send + Sync {
    /// Scene id, e.g. `"list"`, `"story"`, `"diorama"`.
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    /// One-line description for the gallery.
    fn about(&self) -> &'static str { "" }
    /// Editable fields with their defaults.
    fn fields(&self) -> Vec<FieldDef> { Vec::new() }
    /// Instructions for the AI on how to fill the fields (formats of `lines` fields etc.).
    fn ai_help(&self) -> &'static str { "" }
    /// Length of the reel in seconds for these field values.
    fn duration(&self, ctx: &FrameCtx) -> f32 { ctx.reel.duration().max(3.0) }
    /// What the voice reads. Default: the reel's script lines.
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        ctx.reel.script.iter().map(|l| Narration { at: l.seconds, text: l.say.clone().unwrap_or_else(|| l.text.replace('*', "")) }).collect()
    }
    /// Sound effects, music bed and ambience for this reel (voice is separate).
    fn audio(&self, _ctx: &FrameCtx) -> audio::AudioPlan { audio::AudioPlan::default() }
    /// Draw the frame at `ctx.t`.
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas);
}

/// Merge `reel.fields` over the preset's defaults.
pub fn resolve_fields(preset: &dyn Preset, reel: &Reel) -> BTreeMap<String, Value> {
    let mut m: BTreeMap<String, Value> = preset.fields().into_iter().map(|f| (f.key.to_string(), f.default)).collect();
    for (k, v) in &reel.fields {
        m.insert(k.clone(), v.clone());
    }
    m
}

/// What a reel's scene says about itself before rendering: its length and what the voice reads.
pub struct SceneInfo {
    pub duration: f32,
    pub narration: Vec<Narration>,
    pub audio: audio::AudioPlan,
}

/// Ask the reel's scene for its duration and narration (with fields resolved).
pub fn scene_info(reel: &Reel) -> anyhow::Result<SceneInfo> {
    let preset = presets::by_id(&reel.preset).ok_or_else(|| anyhow::anyhow!("unknown scene '{}'", reel.preset))?;
    let fields = resolve_fields(preset.as_ref(), reel);
    let fonts = text::Fonts::load()?;
    let words = words_from_script(reel);
    let (w, h) = reel.aspect.size();
    let ctx = FrameCtx { reel, fields: &fields, words: &words, t: 0.0, duration: 0.0, width: w, height: h, fonts: &fonts, transparent: false };
    let duration = preset.duration(&ctx);
    let ctx = FrameCtx { duration, ..ctx };
    Ok(SceneInfo { duration, narration: preset.narration(&ctx), audio: preset.audio(&ctx) })
}

/// Render one frame of `reel` (at `t`, or 40% of the way through) to a PNG `width` px wide.
pub fn render_still(reel: &Reel, t: Option<f32>, width: u32, out: &std::path::Path) -> anyhow::Result<()> {
    let preset = presets::by_id(&reel.preset).ok_or_else(|| anyhow::anyhow!("unknown scene '{}'", reel.preset))?;
    let fields = resolve_fields(preset.as_ref(), reel);
    let fonts = text::Fonts::load()?;
    let words = words_from_script(reel);
    let (w, h) = reel.aspect.size();
    let probe = FrameCtx { reel, fields: &fields, words: &words, t: 0.0, duration: 0.0, width: w, height: h, fonts: &fonts, transparent: false };
    let duration = preset.duration(&probe);
    let ctx = FrameCtx { t: t.unwrap_or(duration * 0.4), duration, ..probe };
    let mut c = Canvas::new(w, h);
    c.clear(tiny_skia::Color::BLACK);
    preset.draw(&ctx, &mut c);
    let height = (h as f32 * width as f32 / w as f32).round() as u32;
    let mut small = Canvas::new(width, height);
    small.draw_image(&c.pix, 0.0, 0.0, width as f32, height as f32);
    small.pix.save_png(out)?;
    Ok(())
}

/// Index of the script line active at time `t`.
pub fn active_line(reel: &Reel, t: f32) -> Option<usize> {
    reel.script.iter().rposition(|l| l.seconds <= t)
}

/// Spread each line's words evenly across the time until the next line.
/// Used when there is no voice to time them.
pub fn words_from_script(reel: &Reel) -> Vec<Word> {
    let mut out = Vec::new();
    for (i, line) in reel.script.iter().enumerate() {
        let end = reel.script.get(i + 1).map_or(line.seconds + 2.5, |n| n.seconds);
        let toks = tokens(&line.text);
        let step = (end - line.seconds) / toks.len().max(1) as f32;
        for (k, (t, hl)) in toks.into_iter().enumerate() {
            let start = line.seconds + k as f32 * step;
            out.push(Word { text: t, start, end: start + step, line: i, highlight: hl });
        }
    }
    out
}

/// Split a script line into words, noting which were wrapped in `*asterisks*`.
pub fn tokens(line: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut hl = false;
    for (i, part) in line.split('*').enumerate() {
        if i > 0 {
            hl = !hl;
        }
        for w in part.split_whitespace() {
            out.push((w.to_string(), hl));
        }
    }
    out
}
