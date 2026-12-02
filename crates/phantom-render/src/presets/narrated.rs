//! `narrated` scene: Reddit-story / greentext narration over a made-up background
//! (runner, bounce, slice) or footage, with word-by-word captions. Port of `Ude`
//! (deobfuscated.js 86563–87031, 87188–87561; captions `ww` come from the kit).

use std::cell::RefCell;
use std::f32::consts::PI;

use super::kit::{self, *};
use crate::canvas::{linear_gradient, radial_gradient};
use crate::{Canvas, FieldDef, FieldKind, FrameCtx, Narration, Preset};
use serde_json::Value;

pub struct Narrated;

// ───────────────────────────── shared field blocks (also used by meme) ─────────────────────────────

const VOICE_LIST: [&str; 27] = [
    "am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella", "af_nicole",
    "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy", "bm_george", "bm_daniel", "bm_lewis",
    "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily",
];

const BED_HELP: &str = "Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.";

/// Defaults that differ between the narrated and meme voice blocks.
pub(crate) struct VoiceDefaults {
    pub voiceover: bool,
    pub sfx_volume: f32,
    pub bed: &'static str,
    pub bed_volume: f32,
    pub wps: f32,
    pub wps_help: &'static str,
    pub loop_default: bool,
    pub loop_label: &'static str,
    pub loop_help: &'static str,
}

/// `voiceover` … `loop` plus the brand tail (`accent` … `music_volume`) of the beat scenes.
pub(crate) fn voice_and_brand_fields(d: &VoiceDefaults) -> Vec<FieldDef> {
    let mut blend: Vec<&str> = vec!["none"];
    blend.extend(VOICE_LIST.iter());
    let hidden = |key: &'static str, label: &'static str, help: &'static str| FieldDef {
        key,
        label,
        kind: FieldKind::Text,
        default: Value::String(String::new()),
        help,
    };
    let mut loop_f = FieldDef::toggle("loop", d.loop_label, d.loop_default);
    if !d.loop_help.is_empty() {
        loop_f = loop_f.with_help(d.loop_help);
    }
    vec![
        FieldDef::toggle("voiceover", "Voice-over", d.voiceover).with_help("On-device AI voice (Kokoro). Generated on preview and render."),
        FieldDef::select("voice", "Voice", "am_michael", &VOICE_LIST).with_help(
            "One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is \"el:<voice id>\" or its name: it is bought only at render_reel; previews have no narration until then.",
        ),
        hidden(
            "voice_standin",
            "Fallback voice",
            "The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). (hidden)",
        ),
        hidden(
            "voice_free",
            "Rendered with the free voice",
            "Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. (hidden)",
        ),
        FieldDef::number("voice_speed", "Voice speed", 1.2, 0.7, 1.5, 0.05),
        FieldDef::number("voice_pitch", "Voice pitch", 0.0, -3.0, 3.0, 0.25).with_help("Semitones: below 0 is deeper, above 0 is higher."),
        FieldDef::number("voice_warmth", "Voice warmth", 0.0, -6.0, 6.0, 0.5).with_help("More or less low end, in dB."),
        FieldDef::number("voice_clarity", "Voice clarity", 0.0, -6.0, 6.0, 0.5).with_help("More or less high end, in dB."),
        FieldDef::select("voice_blend", "Blend with", "none", &blend).with_help("A second voice mixed into the first (still one voice for the whole reel)."),
        FieldDef::number("voice_blend_amount", "Blend amount", 0.0, 0.0, 0.9, 0.05).with_help("Share of the second voice: 0.3 = 30%."),
        FieldDef::number("voice_volume", "Voice volume", 1.0, 0.0, 1.5, 0.05),
        FieldDef::toggle("sfx", "Sound effects", true).with_help(
            "Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.",
        ),
        FieldDef::number("sfx_volume", "Effects volume", d.sfx_volume, 0.0, 1.0, 0.05),
        FieldDef::select("ambience", "Place sound", "auto", &["auto", "off"]).with_help(
            "auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.",
        ),
        FieldDef::select("bed", "Background music", d.bed, &BEDS).with_help(BED_HELP),
        FieldDef::number("bed_volume", "Music level", d.bed_volume, 0.0, 1.0, 0.05)
            .with_help("Level in the gaps between lines; it drops to about 40% of this while someone talks."),
        FieldDef { key: "vo_cache", label: "Voice cache", kind: FieldKind::LongText, default: Value::String(String::new()), help: "(hidden)" },
        FieldDef::number("wps", "Reading speed (words/s)", d.wps, 1.5, 8.0, 0.1).with_help(d.wps_help),
        FieldDef::select("motion", "Motion", "calm", &["calm", "kinetic"]).with_help("(hidden)"),
        loop_f,
        FieldDef::select("accent", "Accent", "acme", &["brand", "green", "gold", "cyan", "red"])
            .with_help("Highlight colour. brand = the brand gradient; green reads as \"trading\"."),
        FieldDef::text("logo", "Logo", "none").with_help(
            "Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo.",
        ),
        FieldDef::text("cta", "End card title", ""),
        FieldDef::text("cta_sub", "End card line", ""),
        FieldDef::number("cta_seconds", "End card seconds", 0.0, 0.0, 6.0, 0.1).with_help("0 = no end card"),
        FieldDef::text("disclaimer", "Footer disclaimer", "").with_help("Small print on every frame, e.g. \"Not financial advice.\""),
        FieldDef::text("music", "Music", "").with_help("Optional audio file, trimmed to the reel and faded out."),
        FieldDef::number("music_volume", "Music volume", 0.8, 0.0, 1.0, 0.05),
    ]
}

/// What the voice reads: each beat's `say` at the moment its voice starts (`cs` + TTS feed).
pub(crate) fn beat_narration(ctx: &FrameCtx) -> Vec<Narration> {
    if !field_is_true(ctx.fields, "voiceover") {
        return Vec::new();
    }
    kit::beats(ctx.fields)
        .into_iter()
        .filter(|b| !b.say.trim().is_empty())
        .map(|b| Narration { at: b.start + b.vo_start, text: b.say })
        .collect()
}

// ───────────────────────────── helpers ─────────────────────────────

/// `Zz(s)`: FNV-1a over UTF-16 units, mod 997.
pub(crate) fn fnv997(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for u in s.encode_utf16() {
        h = (h ^ u as u32).wrapping_mul(16777619);
    }
    h % 997
}

/// First `n` UTF-16 units of `s` (`s.slice(0, n)`).
fn slice16(s: &str, n: usize) -> String {
    let u: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&u)
}

fn hsl(h: f32, s: u32, l: f32) -> String {
    format!("hsl({}, {}%, {}%)", h.rem_euclid(360.0), s, l)
}
fn hsla(h: f32, s: u32, l: u32, a: f32) -> String {
    format!("hsla({}, {}%, {}%, {})", h.rem_euclid(360.0), s, l, a)
}

// ───────────────────────────── background: runner (`Ade`) ─────────────────────────────

const HORIZON: f32 = 760.0; // ac
const LANES: [f32; 3] = [-180.0, 0.0, 180.0];
const SPEED: f32 = 1500.0;
const SPACING: f32 = 900.0;

/// `er(x, y, depth)`.
fn proj(x: f32, y: f32, d: f32) -> (f32, f32, f32) {
    let s = 900.0 / d.max(1.0);
    (W / 2.0 + x * s, HORIZON + (330.0 - y) * s, s)
}

/// `a3(k)`: obstacle lane and kind.
fn obstacle(k: f32) -> (usize, bool) {
    (((hash01(k) * 3.0).floor() as usize).min(2), hash01(k + 0.5) < 0.3)
}

fn runner(c: &mut Canvas, t: f32, seed: u32) {
    let s = (seed * 47 % 360) as f32;
    c.set_fill_style(linear_gradient(0.0, 0.0, 0.0, HORIZON, &[(0.0, &hsl(s + 250.0, 60, 8.0)), (1.0, &hsl(s + 300.0, 70, 28.0))]));
    c.fill_rect(0.0, 0.0, W, HORIZON);
    let sy = HORIZON - 120.0;
    c.save();
    c.begin_path();
    c.arc(W / 2.0, sy, 260.0, PI, 0.0, false);
    c.clip();
    c.set_fill_style(linear_gradient(0.0, sy - 260.0, 0.0, sy + 260.0, &[(0.0, "#FFE066"), (1.0, "#FF3D81")]));
    c.fill_rect(W / 2.0 - 260.0, sy - 260.0, 520.0, 260.0);
    c.set_fill_style(hsl(s + 300.0, 70, 28.0));
    for n in 0..7 {
        let e = sy - 16.0 - n as f32 * 30.0 + (t * 18.0) % 30.0;
        c.fill_rect(W / 2.0 - 270.0, e, 540.0, 4.0 + n as f32 * 1.2);
    }
    c.restore();
    c.set_fill_style(linear_gradient(0.0, HORIZON, 0.0, H, &[(0.0, &hsl(s + 270.0, 70, 10.0)), (1.0, &hsl(s + 260.0, 60, 4.0))]));
    c.fill_rect(0.0, HORIZON, W, H - HORIZON);
    let l = t * SPEED;
    c.set_stroke_style(rgba("#FF4FD8", 0.5));
    c.set_line_width(2.0);
    for n in 0..40 {
        let e = (n + 1) as f32 * 220.0 - l % 220.0;
        if e < 60.0 {
            continue;
        }
        let j = proj(0.0, 0.0, e);
        c.set_global_alpha(clamp01(1.2 - e / 8000.0));
        c.begin_path();
        c.move_to(0.0, j.1);
        c.line_to(W, j.1);
        c.stroke();
    }
    c.set_global_alpha(1.0);
    let mut n = -2400.0;
    while n <= 2400.0 {
        let a = proj(n, 0.0, 60.0);
        let b = proj(n, 0.0, 9000.0);
        c.set_stroke_style(rgba("#FF4FD8", 0.35));
        c.begin_path();
        c.move_to(a.0, a.1);
        c.line_to(b.0, b.1);
        c.stroke();
        n += 300.0;
    }
    let (h0, u0, f0, p0) = (proj(-280.0, 0.0, 80.0), proj(280.0, 0.0, 80.0), proj(-280.0, 0.0, 9000.0), proj(280.0, 0.0, 9000.0));
    c.set_fill_style("rgba(10,6,30,0.75)");
    c.begin_path();
    c.move_to(h0.0, h0.1);
    c.line_to(f0.0, f0.1);
    c.line_to(p0.0, p0.1);
    c.line_to(u0.0, u0.1);
    c.close_path();
    c.fill();
    for x in [-280.0, 280.0] {
        let a = proj(x, 0.0, 80.0);
        let b = proj(x, 0.0, 9000.0);
        c.save();
        // Glow of `shadowBlur 24` drawn as soft wide strokes (a shadow over this
        // long line's bounding box is too slow per frame).
        for (w, al) in [(34.0, 0.10), (20.0, 0.18), (12.0, 0.3)] {
            c.set_stroke_style(rgba("#22D3EE", al));
            c.set_line_width(w);
            c.begin_path();
            c.move_to(a.0, a.1);
            c.line_to(b.0, b.1);
            c.stroke();
        }
        c.set_stroke_style("#67E8F9");
        c.set_line_width(6.0);
        c.begin_path();
        c.move_to(a.0, a.1);
        c.line_to(b.0, b.1);
        c.stroke();
        c.restore();
    }
    c.set_stroke_style("rgba(255,255,255,0.35)");
    c.set_line_width(4.0);
    for x in [-90.0, 90.0] {
        for e in 0..30 {
            let j = e as f32 * 400.0 - l % 400.0 + 120.0;
            if j < 100.0 {
                continue;
            }
            let a = proj(x, 0.0, j);
            let b = proj(x, 0.0, j + 160.0);
            c.begin_path();
            c.move_to(a.0, a.1);
            c.line_to(b.0, b.1);
            c.stroke();
        }
    }
    let m = 420.0;
    let g = (l / SPACING).floor() + 1.0;
    for k in (0..10).rev() {
        let kk = g + k as f32;
        let d = kk * SPACING - l + m;
        if d < 120.0 {
            continue;
        }
        let (lane, low) = obstacle(kk);
        let x = LANES[lane];
        let hgt = if low { 70.0 } else { 220.0 };
        let base = proj(x, 0.0, d);
        let top = proj(x, hgt, d);
        let w = base.2 * 150.0;
        let col = if low { "#FACC15" } else { "#F43F5E" };
        c.save();
        c.set_global_alpha(clamp01(1.3 - d / 9000.0));
        c.set_shadow_color(col);
        c.set_shadow_blur(base.2 * 30.0 + 6.0);
        c.set_fill_style(rgba(col, 0.25));
        c.set_stroke_style(col);
        c.set_line_width((base.2 * 6.0).max(2.0));
        c.fill_rect(base.0 - w / 2.0, top.1, w, base.1 - top.1);
        c.stroke_rect(base.0 - w / 2.0, top.1, w, base.1 - top.1);
        c.restore();
    }
    let y = ((l + 1.0) / SPACING).floor() + 1.0;
    let dodge = |k: f32| {
        let (lane, low) = obstacle(k);
        if low {
            1
        } else if lane == 1 {
            if hash01(k + 0.9) < 0.5 { 0 } else { 2 }
        } else {
            1
        }
    };
    let (v, x) = (dodge(y - 1.0), dodge(y));
    let k = (l - (y - 1.0) * SPACING) / SPACING;
    let sx = lerp(LANES[v], LANES[x], ease_in_out(clamp01((k - 0.25) / 0.35)));
    let a = if obstacle(y).1 { clamp01((k - 0.62) / 0.36) } else { 0.0 };
    let jump = (a * PI).sin() * 190.0;
    let ground = proj(sx, 0.0, m);
    let body = proj(sx, 100.0 + jump, m);
    let size = ground.2 * 100.0;
    c.set_fill_style("rgba(0,0,0,0.45)");
    c.begin_path();
    c.ellipse(ground.0, ground.1, size * 0.6 * (1.0 - jump / 500.0), size * 0.15, 0.0, 0.0, PI * 2.0, false);
    c.fill();
    let bob = (t * 9.0).sin().abs() * 8.0 * if jump != 0.0 { 0.0 } else { 1.0 };
    c.save();
    c.translate(ground.0, body.1 + size / 2.0 - bob);
    c.rotate(if jump != 0.0 { a * PI * 2.0 } else { (t * 9.0).sin() * 0.05 });
    c.set_shadow_color("#A855F7");
    c.set_shadow_blur(40.0);
    c.set_fill_style(linear_gradient(-size / 2.0, -size / 2.0, size / 2.0, size / 2.0, &[(0.0, "#C084FC"), (1.0, "#6366F1")]));
    c.fill_rect(-size / 2.0, -size / 2.0, size, size);
    c.set_stroke_style("#F5F3FF");
    c.set_line_width(5.0);
    c.stroke_rect(-size / 2.0, -size / 2.0, size, size);
    c.restore();
    c.set_stroke_style("rgba(255,255,255,0.18)");
    c.set_line_width(3.0);
    for n in 0..14 {
        let e = if n % 2 == 1 { 1.0 } else { -1.0 };
        let j = (t * 2.2 + hash01(n as f32)) % 1.0;
        let ly = HORIZON + 80.0 + j * (H - HORIZON);
        let lx = W / 2.0 + e * (420.0 + j * 520.0 + hash01(n as f32 + 3.0) * 80.0);
        c.set_global_alpha(j);
        c.begin_path();
        c.move_to(lx, ly);
        c.line_to(lx + e * 40.0 * j, ly + j * 90.0);
        c.stroke();
    }
    c.set_global_alpha(1.0);
}

// ───────────────────────────── background: bounce (`Pde`) ─────────────────────────────

const RING: (f64, f64, f64) = (540.0, 980.0, 400.0);
const DT: f64 = 1.0 / 240.0;

#[derive(Clone)]
struct Ball {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    r: f64,
    hits: u32,
}

#[derive(Clone)]
struct Bounce {
    seed: u32,
    t: f64,
    ball: Ball,
    trail: Vec<(f64, f64, f64)>,
    hits: Vec<(f64, f64)>,
}

impl Bounce {
    /// `_de(seed)`.
    fn new(seed: u32) -> Self {
        let a = (hash01(seed as f32) * PI * 2.0) as f64;
        Bounce {
            seed,
            t: 0.0,
            ball: Ball { x: RING.0 + a.cos() * 120.0, y: RING.1 - 180.0, vx: (a * 3.0).cos() * 520.0, vy: 0.0, r: 26.0, hits: 0 },
            trail: Vec::new(),
            hits: Vec::new(),
        }
    }
    /// `Ede(state, t)`: fixed-step physics up to `t`.
    fn step_to(&mut self, t: f64) {
        let n = &mut self.ball;
        while self.t + DT <= t {
            self.t += DT;
            n.vy += DT * 1900.0;
            n.x += n.vx * DT;
            n.y += n.vy * DT;
            let (s, i) = (n.x - RING.0, n.y - RING.1);
            let a = s.hypot(i);
            let r = RING.2 - n.r;
            if a > r {
                let (o, l) = (s / a, i / a);
                n.x = RING.0 + o * r;
                n.y = RING.1 + l * r;
                let c = n.vx * o + n.vy * l;
                n.vx -= c * 2.0 * o;
                n.vy -= c * 2.0 * l;
                let h = n.vx.hypot(n.vy);
                let u = h.max(1150.0);
                n.vx = n.vx / h * u - l * 90.0;
                n.vy = n.vy / h * u + o * 90.0;
                n.hits += 1;
                n.r = if n.hits % 40 == 0 { 26.0 } else { (n.r + 2.4).min(120.0) };
                self.hits.push((self.t, l.atan2(o)));
                if self.hits.len() > 30 {
                    self.hits.remove(0);
                }
            }
            if (self.t / DT).round() as i64 % 4 == 0 {
                self.trail.push((n.x, n.y, self.t));
                if self.trail.len() > 70 {
                    self.trail.remove(0);
                }
            }
        }
    }
}

thread_local! {
    static BOUNCE: RefCell<Option<Bounce>> = const { RefCell::new(None) };
}

fn bounce(c: &mut Canvas, t: f32, seed: u32) {
    let st = BOUNCE.with(|b| {
        let mut b = b.borrow_mut();
        let stale = b.as_ref().is_none_or(|s| s.seed != seed || s.t > t as f64 + 1e-6);
        if stale {
            *b = Some(Bounce::new(seed));
        }
        let s = b.as_mut().unwrap();
        s.step_to(t as f64);
        s.clone()
    });
    let n = seed as f32;
    let (bx, by, br) = (RING.0 as f32, RING.1 as f32, RING.2 as f32);
    c.set_fill_style("#07060C");
    c.fill_rect(0.0, 0.0, W, H);
    c.set_fill_style(radial_gradient(bx, by, 0.0, bx, by, 900.0, &[(0.0, &hsla(t * 40.0 + n, 80, 30, 0.35)), (1.0, "rgba(0,0,0,0)")]));
    c.fill_rect(0.0, 0.0, W, H);
    for k in 0..3 {
        let rr = br + 50.0 + k as f32 * 38.0;
        let u = t * (0.6 + k as f32 * 0.35) * if k % 2 == 1 { -1.0 } else { 1.0 };
        c.set_stroke_style(hsla(t * 60.0 + k as f32 * 90.0 + n, 90, 60, 0.5 - k as f32 * 0.12));
        c.set_line_width(10.0 - k as f32 * 2.0);
        c.set_line_cap("round");
        for f in 0..3 {
            let a0 = u + f as f32 * PI * 2.0 / 3.0;
            c.begin_path();
            c.arc(bx, by, rr, a0, a0 + 1.3, false);
            c.stroke();
        }
    }
    let flash = st.hits.last().map_or(0.0, |h| (1.0 - (t - h.0 as f32) / 0.3).max(0.0));
    let hue = (st.ball.hits * 23) as f32 + n;
    c.save();
    c.set_shadow_color(&hsl(hue, 100, 60.0));
    c.set_shadow_blur(30.0 + flash * 50.0);
    c.set_stroke_style(hsl(hue, 100, 65.0 + flash * 20.0));
    c.set_line_width(12.0 + flash * 8.0);
    c.begin_path();
    c.arc(bx, by, br, 0.0, PI * 2.0, false);
    c.stroke();
    c.restore();
    let (ox, oy, or_) = (st.ball.x as f32, st.ball.y as f32, st.ball.r as f32);
    for (ht, ha) in &st.hits {
        let h = t - *ht as f32;
        if h <= 4.0 {
            c.set_stroke_style(hsla(*ht as f32 * 90.0 + n, 90, 65, (1.0 - h / 4.0) * 0.5));
            c.set_line_width(2.0);
            c.begin_path();
            c.move_to(bx + (*ha as f32).cos() * br, by + (*ha as f32).sin() * br);
            c.line_to(ox, oy);
            c.stroke();
        }
    }
    let len = st.trail.len() as f32;
    for (h, (x, y, tt)) in st.trail.iter().enumerate() {
        let u = h as f32 / len;
        c.set_fill_style(hsla(*tt as f32 * 120.0 + n, 95, 60, 0.08 + u * 0.35));
        c.begin_path();
        c.arc(*x as f32, *y as f32, or_ * (0.4 + u * 0.6), 0.0, PI * 2.0, false);
        c.fill();
    }
    c.save();
    c.set_shadow_color("#FFFFFF");
    c.set_shadow_blur(30.0);
    c.set_fill_style(radial_gradient(ox - or_ * 0.3, oy - or_ * 0.3, 2.0, ox, oy, or_, &[(0.0, "#FFFFFF"), (1.0, &hsl(t * 120.0 + n, 95, 60.0))]));
    c.begin_path();
    c.arc(ox, oy, or_, 0.0, PI * 2.0, false);
    c.fill();
    c.restore();
}

// ───────────────────────────── background: slice (`Nde`) ─────────────────────────────

const SLICE_PERIOD: f32 = 1.05;
const SLICE_PALETTES: [[&str; 8]; 4] = [
    ["#FF9AA2", "#FFB7B2", "#FFDAC1", "#E2F0CB", "#B5EAD7", "#C7CEEA", "#A0C4FF", "#BDB2FF"],
    ["#F72585", "#B5179E", "#7209B7", "#560BAD", "#480CA8", "#3A0CA3", "#3F37C9", "#4361EE"],
    ["#FEC5BB", "#FCD5CE", "#FAE1DD", "#F8EDEB", "#E8E8E4", "#D8E2DC", "#ECE4DB", "#FFE5D9"],
    ["#06D6A0", "#1B9AAA", "#EF476F", "#FFC43D", "#F8FFE5", "#06D6A0", "#EF476F", "#FFC43D"],
];

/// `j8`: a striped block face with streaks and an optional shade.
#[allow(clippy::too_many_arguments)]
fn layered_block(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, pal: &[&str], shade: f32, k: f32) {
    let l = pal.len() as f32;
    for (i, col) in pal.iter().enumerate() {
        c.set_fill_style(*col);
        c.fill_rect(x, y + h * i as f32 / l, w, h / l + 1.0);
    }
    c.set_fill_style(format!("rgba(255,255,255,{})", 0.08 + k * 0.04));
    for i in 0..18 {
        c.fill_rect(x + w * hash01(i as f32 + k * 7.0), y, 2.0 + hash01(i as f32 + 9.0) * 3.0, h);
    }
    if shade != 0.0 {
        c.set_fill_style(format!("rgba(0,0,0,{shade})"));
        c.fill_rect(x, y, w, h);
    }
}

fn slice(c: &mut Canvas, t: f32, seed: u32) {
    let s = &SLICE_PALETTES[seed as usize % SLICE_PALETTES.len()];
    c.set_fill_style(linear_gradient(0.0, 0.0, 0.0, H, &[(0.0, "#1A1622"), (1.0, "#0B0A10")]));
    c.fill_rect(0.0, 0.0, W, H);
    c.set_fill_style("#2A2433");
    c.fill_rect(0.0, 1330.0, W, H - 1330.0);
    let a = (t / SLICE_PERIOD).floor();
    let r = t % SLICE_PERIOD / SLICE_PERIOD;
    let (o, l, cy, h) = (200.0, 680.0, 760.0, 560.0);
    let u = 120.0 + (1.0 - (a % 12.0) / 12.0) * 160.0;
    let f = 70.0;
    c.set_fill_style(s[0]);
    c.begin_path();
    c.move_to(o, cy);
    c.line_to(o + f, cy - u * 0.45);
    c.line_to(o + l + f, cy - u * 0.45);
    c.line_to(o + l, cy);
    c.close_path();
    c.fill();
    c.set_fill_style("rgba(255,255,255,0.25)");
    c.fill();
    c.set_fill_style(s[s.len() - 1]);
    c.begin_path();
    c.move_to(o + l, cy);
    c.line_to(o + l + f, cy - u * 0.45);
    c.line_to(o + l + f, cy + h - u * 0.45);
    c.line_to(o + l, cy + h);
    c.close_path();
    c.fill();
    c.set_fill_style("rgba(0,0,0,0.3)");
    c.fill();
    layered_block(c, o, cy, l, h, s, 0.0, a);
    let p = ease_in_out(clamp01(r / 0.4));
    let m = clamp01((r - 0.55) / 0.3);
    let g = lerp(cy - 420.0, cy + h - 20.0, p) - lerp(0.0, h + 400.0, ease_in_out(m));
    c.save();
    c.set_fill_style(linear_gradient(0.0, g - 300.0, 0.0, g, &[(0.0, "#6B7280"), (0.7, "#E5E7EB"), (1.0, "#FFFFFF")]));
    c.set_shadow_color("rgba(0,0,0,0.5)");
    c.set_shadow_blur(20.0);
    c.fill_rect(o - 40.0, g - 300.0, l + 80.0, 300.0);
    c.set_fill_style("#374151");
    c.fill_rect(o - 40.0, g - 320.0, l + 80.0, 26.0);
    c.restore();
    let y = clamp01((r - 0.38) / 0.62);
    if y > 0.0 {
        let b = ease_out(clamp01(y * 1.6)) * 1.25;
        let v = (y - 0.4).max(0.0) * 1400.0;
        c.save();
        c.translate(o + l / 2.0, cy + h + v);
        let x = b.cos();
        c.scale(1.0 + b.sin() * 0.08, x.max(0.04));
        c.set_global_alpha(clamp01(1.6 - y * 1.4));
        layered_block(c, -l / 2.0, -h, l, h, s, 0.1 + (1.0 - x) * 0.35, a + 1.0);
        c.restore();
    }
    for b in 0..16 {
        let v = clamp01((r - 0.36) / 0.4);
        if v <= 0.0 || v >= 1.0 {
            continue;
        }
        c.set_fill_style(s[b % s.len()]);
        let x = o + l * hash01(b as f32 + a * 3.0);
        let k = cy + h - 10.0 + v * v * 300.0 * (0.5 + hash01(b as f32 + 1.0));
        c.set_global_alpha(1.0 - v);
        c.fill_rect(x, k, 8.0, 8.0);
    }
    c.set_global_alpha(1.0);
    c.set_fill_style("rgba(255,255,255,0.04)");
    c.fill_rect(o, cy + h + 4.0, l, 60.0);
}

/// `U8(e, t)`: the background (made-up, footage or plain) and the dim.
fn background(c: &mut Canvas, f: &Frame, t: f32, transparent: bool) {
    let mut bg = f.text("bg");
    if bg.is_empty() {
        bg = "runner".into();
    }
    if !transparent {
        let seed = fnv997(&slice16(&f.text("beats"), 80));
        match bg.as_str() {
            // NOTE: the original filled the frame with the background video (cover).
            // Without the decoded footage the neon runner stands in for it.
            "video" => runner(c, t, seed),
            "none" => {
                c.set_fill_style("#0B0B10");
                c.fill_rect(0.0, 0.0, W, H);
            }
            "bounce" => bounce(c, t, seed),
            "slice" => slice(c, t, seed),
            _ => runner(c, t, seed),
        }
    }
    let dim = f.num("bg_dim", 0.15);
    if dim > 0.0 {
        c.set_fill_style(format!("rgba(0,0,0,{dim})"));
        c.fill_rect(0.0, 0.0, W, H);
    }
}

// ───────────────────────────── post card (`O8`, `L8`) ─────────────────────────────

/// `L8`: up / down vote arrow outline.
fn vote_arrow(c: &mut Canvas, x: f32, y: f32, s: f32, up: bool, color: &str) {
    c.save();
    c.translate(x, y);
    if !up {
        c.rotate(PI);
    }
    c.begin_path();
    c.move_to(0.0, -s * 0.55);
    c.line_to(s * 0.5, 0.0);
    c.line_to(s * 0.22, 0.0);
    c.line_to(s * 0.22, s * 0.5);
    c.line_to(-s * 0.22, s * 0.5);
    c.line_to(-s * 0.22, 0.0);
    c.line_to(-s * 0.5, 0.0);
    c.close_path();
    c.set_line_width(3.5);
    c.set_stroke_style(color);
    c.stroke();
    c.restore();
}

/// `O8(e, t, beat, local)`: the Reddit post card (`local < 0` = fully shown).
fn post_card(c: &mut Canvas, f: &Frame, b: &Beat, s: f32) {
    let meta: Vec<String> = b.a.split('·').map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect();
    let sub = meta.first().cloned().unwrap_or_else(|| "r/stories".into());
    let user = if meta.len() > 1 { meta[1..].join(" · ") } else { "u/anonymous".into() };
    let counts = split_semi(&b.b);
    let ups = counts.first().cloned().unwrap_or_default();
    let comments = counts.get(1).cloned().unwrap_or_default();
    let title = strip_stars(&b.headline);
    let part = f.text("part");
    let fi = if s < 0.0 { 1.0 } else { ease_out_back(progress(s, 0.0, 0.32)) };
    let p = ease_out(progress(s, b.dur - 0.22, 0.22));
    let m = 940.0;
    let g = W / 2.0 - m / 2.0;
    let w = fit_text(c, &title, &Fit::new(m - 96.0, 520.0, 58.0).min(34.0).max_lines(7).weight(700).family(family::BOARD).lh(1.22));
    let y = 150.0 + w.lines.len() as f32 * w.lh + 130.0;
    let top = 860.0 - y / 2.0;
    with_alpha(c, clamp01(fi) * (1.0 - p), |c| {
        scaled(c, lerp(0.86, 1.0, fi) * lerp(1.0, 0.94, p), W / 2.0, top + y / 2.0, |c| {
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.45)");
            c.set_shadow_blur(50.0);
            c.set_shadow_offset(0.0, 12.0);
            round_rect_path(c, g, top, m, y, 34.0);
            c.set_fill_style("#FFFFFF");
            c.fill();
            c.restore();
            let (v, x) = (g + 48.0 + 34.0, top + 48.0 + 34.0);
            c.set_fill_style("#FF4500");
            c.begin_path();
            c.arc(v, x, 34.0, 0.0, PI * 2.0, false);
            c.fill();
            set_font(c, 34.0, 700, family::BOARD);
            c.set_fill_style("#FFFFFF");
            c.set_text_align_str("center");
            let lower = sub.strip_prefix("r/").or_else(|| sub.strip_prefix("R/")).unwrap_or(&sub);
            let initial = lower.chars().next().map_or("R".to_string(), |ch| ch.to_uppercase().collect());
            c.fill_text(&initial, v, x + 12.0);
            c.set_text_align_str("left");
            set_font(c, 34.0, 700, family::BOARD);
            c.set_fill_style("#1A1A1B");
            c.fill_text(&sub, v + 52.0, x - 6.0);
            set_font(c, 28.0, 400, family::BOARD);
            c.set_fill_style("#787C7E");
            c.fill_text(&user, v + 52.0, x + 30.0);
            if !part.is_empty() {
                set_font(c, 28.0, 700, family::BOARD);
                let sw = c.measure_text(&part) + 36.0;
                round_rect_path(c, g + m - 48.0 - sw, x - 26.0, sw, 52.0, 26.0);
                c.set_fill_style("#FF4500");
                c.fill();
                c.set_fill_style("#FFFFFF");
                c.fill_text(&part, g + m - 48.0 - sw + 18.0, x + 10.0);
            }
            set_font(c, w.size, 700, family::BOARD);
            c.set_fill_style("#1A1A1B");
            for (i, line) in w.lines.iter().enumerate() {
                c.fill_text(line, g + 48.0, top + 160.0 + w.lh * (i as f32 + 0.8));
            }
            let k = top + y - 64.0;
            round_rect_path(c, g + 40.0, k - 32.0, 250.0, 64.0, 32.0);
            c.set_fill_style("#F2F3F5");
            c.fill();
            vote_arrow(c, g + 84.0, k, 34.0, true, "#FF4500");
            set_font(c, 30.0, 700, family::BOARD);
            c.set_fill_style("#1A1A1B");
            c.fill_text(if ups.is_empty() { "1" } else { &ups }, g + 112.0, k + 11.0);
            vote_arrow(c, g + 250.0, k, 34.0, false, "#878A8C");
            round_rect_path(c, g + 310.0, k - 32.0, 200.0, 64.0, 32.0);
            c.set_fill_style("#F2F3F5");
            c.fill();
            c.set_stroke_style("#1A1A1B");
            c.set_line_width(3.5);
            round_rect_path(c, g + 340.0, k - 15.0, 40.0, 28.0, 8.0);
            c.stroke();
            c.set_fill_style("#1A1A1B");
            c.fill_text(if comments.is_empty() { "0" } else { &comments }, g + 394.0, k + 11.0);
        })
    });
}

// ───────────────────────────── greentext board (`Jz`, `Dde`, `Bde`) ─────────────────────────────

struct BoardRow {
    text: String,
    beat: usize,
    green: bool,
}

struct Board {
    s: usize,
    rows: Vec<BoardRow>,
    x: f32,
    w: f32,
    top: f32,
    size: f32,
    lh: f32,
    h: f32,
}

/// `Jz(e, beats, i)`: the board's rows (the run of green beats up to `i`, last 13 rows).
fn board_layout(c: &mut Canvas, beats: &[Beat], n: usize) -> Board {
    let mut s = n;
    while s > 0 && beats[s - 1].visual == "green" {
        s -= 1;
    }
    let mut items: Vec<(String, usize)> = Vec::new();
    for (p, b) in beats.iter().enumerate().take(n + 1).skip(s) {
        for m in slash_parts(&b.headline) {
            if !m.trim().is_empty() {
                items.push((strip_stars(m.trim()), p));
            }
        }
    }
    let (x, w, top, size) = (70.0, W - 140.0, 330.0, 56.0);
    set_font(c, size, 400, family::BOARD);
    let lh = size * 1.3;
    let mut rows: Vec<BoardRow> = Vec::new();
    for (text, beat) in &items {
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for word in text.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if !cur.is_empty() && c.measure_text(&cand) > w - 90.0 {
                lines.push(std::mem::replace(&mut cur, word.to_string()));
            } else {
                cur = cand;
            }
        }
        lines.push(cur);
        for l in lines {
            rows.push(BoardRow { text: l, beat: *beat, green: text.starts_with('>') });
        }
    }
    let skip = rows.len().saturating_sub(13);
    let rows: Vec<BoardRow> = rows.into_iter().skip(skip).collect();
    let h = 150.0 + rows.len().max(4) as f32 * lh + 50.0;
    Board { s, rows, x, w, top, size, lh, h }
}

/// Split on `/\s+\/\s+/`.
fn slash_parts(s: &str) -> Vec<String> {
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

/// `Dde`: y of the current beat's rows (zoom focus on a green beat).
fn board_focus_y(c: &mut Canvas, beats: &[Beat], n: usize) -> f32 {
    let s = board_layout(c, beats, n);
    let idx: Vec<usize> = s.rows.iter().enumerate().filter(|(_, r)| r.beat == n).map(|(o, _)| o).collect();
    if idx.is_empty() {
        return H / 2.0;
    }
    let a = (idx[0] + idx[idx.len() - 1]) as f32 / 2.0;
    s.top + 150.0 + a * s.lh - s.size * 0.35
}

/// Today's date as (month, day, year, weekday) (UTC; the JS used local time).
fn today() -> (u32, u32, i64, usize) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let days = secs.div_euclid(86400);
    let wd = (days + 4).rem_euclid(7) as usize;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (m, d, y, wd)
}

/// `Bde(e, t, beats, i, local)`: the greentext board.
fn greentext(c: &mut Canvas, f: &Frame, beats: &[Beat], n: usize, local: f32) {
    let dark = f.text("board_look") == "dark";
    let (bg, page, text, green, name, meta) = if dark {
        ("#1D1F21", "rgba(16,17,19,0.94)", "#C5C8C6", "#B5BD68", "#5F89AC", "#81A2BE")
    } else {
        ("#F0E0D6", "rgba(255,255,238,0.96)", "#800000", "#789922", "#117743", "#000000")
    };
    let bd = board_layout(c, beats, n);
    let a = if n == bd.s && n > 0 { ease_out(progress(local, 0.0, 0.3)) } else { 1.0 };
    with_alpha(c, a, |c| {
        c.save();
        c.set_shadow_color("rgba(0,0,0,0.5)");
        c.set_shadow_blur(40.0);
        round_rect_path(c, bd.x - 20.0, bd.top - 20.0, bd.w + 40.0, bd.h + 40.0, 18.0);
        c.set_fill_style(page);
        c.fill();
        c.restore();
        round_rect_path(c, bd.x, bd.top, bd.w, bd.h, 10.0);
        c.set_fill_style(bg);
        c.fill();
        let y = fnv997(&f.text("beats"));
        let (mo, d, yr, wd) = today();
        let p2 = |v: u32| format!("{v:02}");
        let day = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][wd];
        set_font(c, 34.0, 700, family::BOARD);
        c.set_text_align_str("left");
        c.set_fill_style(name);
        let mut who = f.text("board");
        if who.is_empty() {
            who = "Anonymous".into();
        }
        c.fill_text(&who, bd.x + 36.0, bd.top + 66.0);
        let sw = c.measure_text(&who);
        set_font(c, 30.0, 400, family::BOARD);
        c.set_fill_style(meta);
        let stamp = format!(
            "{}/{}/{}({}){}:{}:{} No.{}",
            p2(mo),
            p2(d),
            &format!("{yr}")[2..],
            day,
            p2(y % 24),
            p2(y * 7 % 60),
            p2(y * 13 % 60),
            48213372 + y as u64 * 911
        );
        c.fill_text(&stamp, bd.x + 36.0 + sw + 18.0, bd.top + 66.0);
        set_font(c, bd.size, 400, family::BOARD);
        for (i, row) in bd.rows.iter().enumerate() {
            let ry = bd.top + 150.0 + i as f32 * bd.lh;
            let cur = row.beat == n;
            let p = ease_out(progress(if cur { local } else { 5.0 }, 0.0, 0.18));
            with_alpha(c, p, |c| {
                if cur {
                    c.set_fill_style(if dark { "rgba(181,189,104,0.12)" } else { "rgba(120,153,34,0.12)" });
                    c.fill_rect(bd.x + 20.0, ry - bd.size * 0.95, bd.w - 40.0, bd.lh);
                }
                c.set_fill_style(if row.green { green } else { text });
                c.fill_text(&row.text, bd.x + 36.0 + (1.0 - p) * 20.0, ry);
            });
        }
    });
}

// ───────────────────────────── image beat (`Lde`) ─────────────────────────────

/// Stand-in picture for an image beat whose file cannot be loaded.
/// NOTE: the original drew the user's image (`ow(beat.a)`); without it, a soft
/// photo-like placeholder (sky, sun, hills) is drawn instead.
pub(crate) fn picture_standin(seed: u32) -> Canvas {
    let mut v = Canvas::new(720, 720);
    let c = &mut v;
    let hue = (seed * 53 % 360) as f32;
    c.set_fill_style(linear_gradient(0.0, 0.0, 0.0, 720.0, &[(0.0, &hsl(hue + 200.0, 70, 62.0)), (1.0, &hsl(hue + 230.0, 60, 82.0))]));
    c.fill_rect(0.0, 0.0, 720.0, 720.0);
    c.set_fill_style(radial_gradient(520.0, 210.0, 0.0, 520.0, 210.0, 170.0, &[(0.0, "rgba(255,244,200,0.95)"), (1.0, "rgba(255,244,200,0)")]));
    c.fill_rect(0.0, 0.0, 720.0, 720.0);
    c.set_fill_style("#FFF4C8");
    c.begin_path();
    c.arc(520.0, 210.0, 62.0, 0.0, PI * 2.0, false);
    c.fill();
    for (k, (col, base, amp)) in [(hsl(hue + 140.0, 35, 48.0), 470.0, 70.0), (hsl(hue + 130.0, 40, 34.0), 560.0, 50.0)].iter().enumerate() {
        c.set_fill_style(col.as_str());
        c.begin_path();
        c.move_to(0.0, 720.0);
        let mut x = 0.0;
        while x <= 720.0 {
            c.line_to(x, base - amp * ((x / 720.0 * PI * (1.6 + k as f32)) + k as f32 * 1.3).sin().abs());
            x += 24.0;
        }
        c.line_to(720.0, 720.0);
        c.close_path();
        c.fill();
    }
    v
}

fn image_beat(c: &mut Canvas, b: &Beat, local: f32) -> f32 {
    let (bw, bh) = (900.0, 760.0);
    let cy = 700.0;
    let r = ease_out_back(progress(local, 0.0, 0.3));
    let (path, _) = parse_image_ref(&b.a);
    let img = load_image(&path);
    let stand;
    let pix = match &img {
        Some(p) => p.as_ref(),
        None => {
            stand = picture_standin(fnv997(&b.a));
            &stand.pix
        }
    };
    let o = (bw / pix.width() as f32).min(bh / pix.height() as f32);
    let (l, h) = (pix.width() as f32 * o, pix.height() as f32 * o);
    with_alpha(c, clamp01(r), |c| {
        scaled(c, lerp(0.85, 1.0, r), W / 2.0, cy, |c| {
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.5)");
            c.set_shadow_blur(40.0);
            round_rect_path(c, W / 2.0 - l / 2.0, cy - h / 2.0, l, h, 24.0);
            c.set_fill_style("#000");
            c.fill();
            c.restore();
            c.save();
            round_rect_path(c, W / 2.0 - l / 2.0, cy - h / 2.0, l, h, 24.0);
            c.clip();
            c.draw_image(pix, W / 2.0 - l / 2.0, cy - h / 2.0, l, h);
            c.restore();
        })
    });
    if !b.b.is_empty() {
        let ft = fit_text(c, &b.b, &Fit::new(860.0, 120.0, 44.0).max_lines(2).weight(700).family(family::MEME));
        set_font(c, ft.size, 700, family::MEME);
        c.set_text_align_str("center");
        c.set_line_join("round");
        for (i, line) in ft.lines.iter().enumerate() {
            let y = cy + h / 2.0 + 60.0 + i as f32 * ft.lh;
            c.set_line_width(8.0);
            c.set_stroke_style("#000");
            c.stroke_text(line, W / 2.0, y);
            c.set_fill_style("#FFF");
            c.fill_text(line, W / 2.0, y);
        }
    }
    cy + h / 2.0 + if b.b.is_empty() { 0.0 } else { 140.0 }
}

/// `Ode`: the "Part N" badge in the top corner (not on the post card).
fn part_badge(c: &mut Canvas, f: &Frame, b: &Beat) {
    let s = f.text("part");
    if s.is_empty() || b.visual == "post" {
        return;
    }
    set_font(c, 34.0, 800, family::MEME);
    let w = c.measure_text(&s) + 44.0;
    round_rect_path(c, 70.0, 250.0, w, 64.0, 32.0);
    c.set_fill_style("rgba(0,0,0,0.6)");
    c.fill();
    c.set_fill_style("#FFFFFF");
    c.set_text_align_str("left");
    c.fill_text(&s, 92.0, 294.0);
}

/// `Rde`: caption centre y with no visual.
const CAPTION_Y: f32 = 960.0;

fn draw_narrated(c: &mut Canvas, f: &Frame, transparent: bool) {
    let beats = f.beats();
    if beats.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let (i, r) = beat_at(&beats, s).unwrap_or((0, s));
    let a = &beats[i];
    let mut cam = camera(a, r, Rect::FRAME);
    if a.visual == "green" && cam.z > 1.0 {
        let k = clamp01((cam.z - 1.0) / 0.85);
        cam.z = 1.0 + k * 0.2;
        cam.fx = W / 2.0;
        cam.fy = lerp(H / 2.0, board_focus_y(c, &beats, i), k);
    }
    c.save();
    if camera_moved(&cam) {
        apply_camera(c, &cam, Rect::FRAME);
    }
    background(c, f, f.t, transparent);
    let mut cap_y = CAPTION_Y;
    match a.visual.as_str() {
        "post" => {
            post_card(c, f, a, r);
            cap_y = -1.0;
        }
        "green" => {
            greentext(c, f, &beats, i, r);
            cap_y = -1.0;
        }
        "image" => cap_y = (image_beat(c, a, r) + 120.0).min(1420.0),
        _ => {}
    }
    c.restore();
    if cap_y > 0.0 {
        c.save();
        let shake = Camera { z: 1.0, fx: W / 2.0, fy: H / 2.0, ..cam };
        if camera_moved(&shake) {
            apply_camera(c, &shake, Rect::FRAME);
        }
        word_captions(c, f, a, r, cap_y, None);
        c.restore();
    }
    part_badge(c, f, a);
    post_effects(c, a, r);
    if f.is_true("loop") && i == beats.len() - 1 {
        let p = progress(f.t, f.timing.body - 0.4, 0.4);
        if p > 0.0 {
            with_alpha(c, p, |c| {
                background(c, &f.at(0.0), 0.0, transparent);
                if beats[0].visual == "post" {
                    post_card(c, f, &beats[0], -1.0);
                }
            });
        }
    }
}

impl Preset for Narrated {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "narrated" }
    fn name(&self) -> &'static str { "Narrated" }
    fn about(&self) -> &'static str { "Reddit-story and greentext narration over a satisfying background, with word-by-word captions." }

    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![
            FieldDef::lines("beats", "Lines", NARRATED_BEATS_DEFAULT, NARRATED_BEATS_HELP),
            FieldDef::text("part", "Part", "")
                .with_help("A long story split into parts: \"Part 1\" shows on the post card and in the top corner. Empty = one video."),
            FieldDef::text("board", "Board name", "Anonymous").with_help("Greentext: the poster name at the top of the board."),
            FieldDef::select("board_look", "Board look", "classic", &["classic", "dark"])
                .with_help("Greentext: classic = the pale board with green text; dark = a dark board."),
            FieldDef::select("bg", "Background", "runner", &["runner", "bounce", "slice", "video", "none"]).with_help(
                "What plays behind the captions. Made by Phantom itself (no footage needed, nothing to claim): runner = a neon endless-runner track, bounce = a ball bouncing inside a spinning ring, slice = colour layers sliced off a block one by one (satisfying). video = the background video file (gameplay, parkour, soap cutting: the user's own from the Backgrounds folder, or a part saved from a YouTube video with save_clip), muted and looped. none = plain dark.",
            ),
            FieldDef::text("video", "Background video", "")
                .with_help("With background \"video\": the footage behind the story (muted, loops, fills the screen)."),
            FieldDef::number("bg_start", "Background starts at (s)", 0.0, 0.0, 36000.0, 0.5),
            FieldDef::number("bg_dim", "Background dim", 0.15, 0.0, 0.8, 0.05).with_help("Darkens the background so the captions read."),
            FieldDef::select("captions", "Captions", "words", &["words", "line", "off"]).with_help(
                "words = 1-3 words at a time, big in the middle, popping in as they are said (the Reddit-story look); line = the whole line, the word being said lit up; off = none.",
            ),
            FieldDef::select("caption_color", "Word colour", "yellow", &["yellow", "green", "white", "accent"])
                .with_help("Colour of the word being said."),
            FieldDef::number("gap", "Pause between lines (s)", 0.12, 0.0, 1.5, 0.02)
                .with_help("Story channels read fast: a short gap keeps it moving."),
        ];
        f.extend(voice_and_brand_fields(&VoiceDefaults {
            voiceover: true,
            sfx_volume: 0.35,
            bed: "none",
            bed_volume: 0.35,
            wps: 3.2,
            wps_help: "How fast the captions go when there is no voice.",
            loop_default: false,
            loop_label: "Loop back to the opening",
            loop_help: "",
        }));
        f
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("narrated") }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("narrated", ctx.fields).total }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> { beat_narration(ctx) }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "narrated", &assets, |c, f| draw_narrated(c, f, transparent));
    }
}

const NARRATED_BEATS_DEFAULT: &str = "1 | AITA for eating my roommate's \"labelled\" leftovers after she ate mine for a month? | post | r/AmItheAsshole · u/fridge_wars_22 · 6h | 18.4K;2,113 | Am I the jerk for eating my roommate's labelled leftovers, after she ate mine for a month?\n1 | So my roommate labels everything. Milk, eggs, even one single lemon. | none\n1 | For a month my leftovers kept disappearing. She swore it wasn't her. | none\n1 | Then I found my lasagna container in HER room. Licked clean. | none | | | | zoom boom\n1 | So last night I ate her labelled curry. All of it. | none\n1 | Now she's telling the whole building I'm a thief. | none\n1 | So, am I the jerk? | none";

const NARRATED_BEATS_HELP: &str = "One line per sentence or two: seconds | text | visual | a | b | say | flags. The text is what the captions show and, by default, what the voice reads (say = something else to read, - = silent); write numbers the way they are said. A line lasts as long as its voice (seconds is the least). Visuals: post (the opening post card: text = the post title, a = \"r/sub · u/name · 7h\", b = \"upvotes;comments\" like \"18.4K;2,113\"; the card stays up while the title is read) · green (greentext: the text is one or more lines of the post, each starting \">\", separated by \" / \"; the lines stack up on one board across green lines in a row, the newest lit; the voice reads them without the \">\") · image (a = an image file shown above the captions, b = an optional line under it) · none (just the captions over the background). Flags: pause=0.8 (silence before the line), speed=0.95. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: \"zoom@1.2=0.45,0.3 boom@1.2 shake@1.2\". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.";
