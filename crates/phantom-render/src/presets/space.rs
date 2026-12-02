//! `space` scene — Space what-if: one drawn space scene per line (title, earth, sun,
//! moon, planet, orbit, impact, blackhole, compare, number, clock, surface,
//! astronaut) over a starry sky, with a floating astronaut mascot and line captions.
//! Port of `ufe` (renderer 97559–98543).

use std::f32::consts::PI;

use serde_json::Value;

use super::kit::{self, family, Beat, Fit};
use crate::canvas::{linear_gradient, radial_gradient};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Space;

const W: f32 = kit::W;
const H: f32 = kit::H;
const ZH: f32 = PI / 180.0;
const MN: f32 = W / 2.0;
const DN: f32 = 820.0;
const CAPTION_Y: f32 = 1350.0;

pub(super) fn field_defs() -> Vec<FieldDef> {
    vec![
        FieldDef::lines("beats", "Lines", "1 | What if the Sun *vanished* right now? | title | What if the Sun *vanished*? | right now\n1 | For *8 minutes and 20 seconds*, nothing would happen. | clock | 0:00 | 8:20\n1 | That is how long sunlight takes to reach us. | orbit\n1 | Then the sky goes *dark*, all at once. | sun | gone\n1 | And Earth stops orbiting. It flies off in a *straight line*. | orbit | gone\n1 | The only light left on Earth would be our cities. | earth | dark | | | cam=close\n1 | Within a week the surface falls below *minus 18 degrees*. | number | -18Â°C | average surface temperature\n1 | The tops of the oceans freeze over. | earth | ice\n1 | But deep under the ice, they stay liquid for a *very long time*. | astronaut | point", "One scene per row: seconds | line | scene | a | b | say | flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). A new scene every line or two, a cut on a new idea, 25-40 s in all. Scenes and what a and b are: title (a = the question, big, \"What if the Sun *vanished*?\"; b = a small line) Â· earth (a = normal, dark = no sunlight, only city lights, ice = frozen over, hot = scorched; b = a label) Â· sun (a = normal, gone = it blinks out during the line, giant = a red giant) Â· moon (b = a label) Â· planet (a = mercury, venus, mars, jupiter, saturn, uranus, neptune or pluto; b = a label) Â· orbit (Earth going round the Sun; a = gone = the Sun vanishes halfway and the Earth flies off in a straight line) Â· impact (an asteroid hits the Earth; a = a label for the rock, \"10 km\") Â· blackhole (a = a label) Â· compare (bodies side by side at their real sizes: a = \"earth;jupiter\" or \"moon;earth;mars\", up to 4; b = a caption under them) Â· number (a = a big number or amount, it counts up; b = what it is) Â· clock (a timer counting: a = from, b = to, \"0:00\" and \"8:20\") Â· surface (the astronaut standing on a planet: a = day, night, ice or mars) Â· astronaut (the mascot full size: a = wave, point, shock or float). Flags: cam=close (push in on the scene), cam=far (pull back), cam=drift (slide sideways), astro (the astronaut floats in front of this scene), pause=0.6, speed=0.95, and the effects. Every fact and number said is real and checked; the scenes are drawings, not to scale unless the scene is compare. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: \"zoom@1.2=0.45,0.3 boom@1.2 shake@1.2\". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now."),
        FieldDef::select("sky", "Sky", "navy", &["navy", "purple", "black"]).with_help("The space behind every scene: navy, purple or near black, with stars and two soft clouds in the brand colours."),
        FieldDef::select("highlight", "Highlight colour", "yellow", &["yellow", "orange", "cyan", "white", "accent"]).with_help("The word being said, *marked* words and the big numbers."),
        FieldDef::select("mascot", "Astronaut", "on", &["on", "off"]).with_help("on = the astronaut floats small in the corner of most scenes (the astro flag brings it in front, bigger)."),
        FieldDef::select("captions", "Captions", "words", &["words", "line", "off"]).with_help("words = one to three words popping in; line = a few words at a time with the word being said lit up."),
        FieldDef::number("gap", "Pause between lines (s)", 0.1, 0.0, 1.5, 0.02),
        FieldDef::toggle("voiceover", "Voice-over", true).with_help("On-device AI voice (Kokoro). Generated on preview and render."),
        FieldDef::select("voice", "Voice", "am_michael", &["am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella", "af_nicole", "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy", "bm_george", "bm_daniel", "bm_lewis", "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily"]).with_help("One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is \"el:<voice id>\" or its name: it is bought only at render_reel; previews have no narration until then."),
        FieldDef::text("voice_standin", "Fallback voice", "").with_help("The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). (hidden)"),
        FieldDef::text("voice_free", "Rendered with the free voice", "").with_help("Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. (hidden)"),
        FieldDef::number("voice_speed", "Voice speed", 1.2, 0.7, 1.5, 0.05),
        FieldDef::number("voice_pitch", "Voice pitch", 0.0, -3.0, 3.0, 0.25).with_help("Semitones: below 0 is deeper, above 0 is higher."),
        FieldDef::number("voice_warmth", "Voice warmth", 0.0, -6.0, 6.0, 0.5).with_help("More or less low end, in dB."),
        FieldDef::number("voice_clarity", "Voice clarity", 0.0, -6.0, 6.0, 0.5).with_help("More or less high end, in dB."),
        FieldDef::select("voice_blend", "Blend with", "none", &["none", "am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella", "af_nicole", "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy", "bm_george", "bm_daniel", "bm_lewis", "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily"]).with_help("A second voice mixed into the first (still one voice for the whole reel)."),
        FieldDef::number("voice_blend_amount", "Blend amount", 0.0, 0.0, 0.9, 0.05).with_help("Share of the second voice: 0.3 = 30%."),
        FieldDef::number("voice_volume", "Voice volume", 1.0, 0.0, 1.5, 0.05),
        FieldDef::toggle("sfx", "Sound effects", true).with_help("Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice."),
        FieldDef::number("sfx_volume", "Effects volume", 0.45, 0.0, 1.0, 0.05),
        FieldDef::select("ambience", "Place sound", "auto", &["auto", "off"]).with_help("auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects."),
        FieldDef::select("bed", "Background music", "ambient", &["none", "lofi", "ambient", "pulse", "phonk", "goofy", "creepy"]).with_help("Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel."),
        FieldDef::number("bed_volume", "Music level", 0.3, 0.0, 1.0, 0.05).with_help("Level in the gaps between lines; it drops to about 40% of this while someone talks."),
        FieldDef::long("vo_cache", "Voice cache", "").with_help("(hidden)"),
        FieldDef::number("wps", "Reading speed (words/s)", 2.8, 1.5, 8.0, 0.1).with_help("How fast the captions go when there is no voice."),
        FieldDef::select("motion", "Motion", "calm", &["calm", "kinetic"]).with_help("(hidden)"),
        FieldDef::select("accent", "Accent", "acme", &["brand", "green", "gold", "cyan", "red"]).with_help("Highlight colour. brand = the brand gradient; green reads as \"trading\"."),
        FieldDef::text("logo", "Logo", "").with_help("Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo."),
        FieldDef::text("cta", "End card title", ""),
        FieldDef::text("cta_sub", "End card line", "link in bio"),
        FieldDef::number("cta_seconds", "End card seconds", 2.4, 0.0, 6.0, 0.1).with_help("0 = no end card"),
        FieldDef::text("disclaimer", "Footer disclaimer", "").with_help("Small print on every frame, e.g. \"Not financial advice.\""),
        FieldDef::text("music", "Music", "").with_help("Optional audio file, trimmed to the reel and faded out."),
        FieldDef::number("music_volume", "Music volume", 0.8, 0.0, 1.0, 0.05),
    ]
}

impl Preset for Space {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "space" }
    fn name(&self) -> &'static str { "Space what-if" }
    fn about(&self) -> &'static str { "A space what-if told line by line over drawn planets, suns and a floating astronaut." }
    fn fields(&self) -> Vec<FieldDef> { field_defs() }
    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("space") }
    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("space", ctx.fields).total }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> { beat_narration(ctx) }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "space", &assets, |c, f| draw_space(c, f, transparent));
    }
}

/// What the voice reads: each beat's `say` at the beat start plus its voice lead-in.
fn beat_narration(ctx: &FrameCtx) -> Vec<Narration> {
    if matches!(ctx.fields.get("voiceover"), Some(Value::Bool(false))) {
        return Vec::new();
    }
    kit::beats(ctx.fields)
        .into_iter()
        .filter(|b| !b.say.trim().is_empty())
        .map(|b| Narration { at: b.start + b.vo_start, text: b.say.clone() })
        .collect()
}

fn js_hash(e: f32) -> f32 {
    let t = (e * 127.1 + 311.7).sin() * 43758.5453;
    t - t.floor()
}

fn lg(x0: f32, y0: f32, x1: f32, y1: f32, stops: &[(f32, String)]) -> crate::canvas::Style {
    let s: Vec<(f32, &str)> = stops.iter().map(|(o, c)| (*o, c.as_str())).collect();
    linear_gradient(x0, y0, x1, y1, &s)
}
fn rg(x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32, stops: &[(f32, String)]) -> crate::canvas::Style {
    let s: Vec<(f32, &str)> = stops.iter().map(|(o, c)| (*o, c.as_str())).collect();
    radial_gradient(x0, y0, r0, x1, y1, r1, &s)
}
fn circle(c: &mut Canvas, x: f32, y: f32, r: f32) {
    c.begin_path();
    c.arc(x, y, r, 0.0, PI * 2.0, false);
}

const SCENES: [&str; 13] = ["title", "earth", "sun", "moon", "planet", "orbit", "impact", "blackhole", "compare", "number", "clock", "surface", "astronaut"];

/// `bW`: the beat's scene, `title` when unknown.
fn scene_of(b: &Beat) -> &str {
    if SCENES.contains(&b.visual.as_str()) { b.visual.as_str() } else { "title" }
}

fn highlight_of(f: &kit::Frame) -> String {
    match f.text("highlight").as_str() {
        "accent" => f.accent[1].to_string(),
        "orange" => "#FF9F1C".into(),
        "cyan" => "#5EE6FF".into(),
        "white" => "#FFFFFF".into(),
        _ => "#FFD43B".into(),
    }
}

/// `ofe`: sky gradient, two accent nebula glows and 190 twinkling, drifting stars.
fn background(c: &mut Canvas, f: &kit::Frame, t: f32, drift: f32, transparent: bool) {
    let (a, b, cc) = match f.text("sky").as_str() {
        "purple" => ("#12082A", "#2B1257", "#4A1E6B"),
        "black" => ("#030308", "#0B0B18", "#14122A"),
        _ => ("#070A26", "#141A52", "#2A1A5E"),
    };
    if !transparent {
        c.set_fill_style(linear_gradient(0.0, 0.0, 0.0, H, &[(0.0, a), (0.55, b), (1.0, cc)]));
        c.fill_rect(0.0, 0.0, W, H);
        for (x, y, r, col, al) in [(W * 0.15, H * 0.22, 700.0, f.accent[1], 0.16), (W * 0.9, H * 0.7, 760.0, f.accent[2], 0.12)] {
            c.set_fill_style(rg(x + drift * 0.2, y, 0.0, x + drift * 0.2, y, r, &[(0.0, kit::rgba(col, al)), (1.0, kit::rgba(col, 0.0))]));
            c.fill_rect(0.0, 0.0, W, H);
        }
    }
    for l in 0..190 {
        let lf = l as f32;
        let k = (l % 3) as f32;
        let x = ((js_hash(lf) * W + drift * (0.15 + k * 0.2)) % W + W) % W;
        let y = js_hash(lf + 500.0) * H;
        let r = 1.0 + k * 0.8 + js_hash(lf + 900.0) * 1.2;
        let p = 0.45 + (t * (0.8 + js_hash(lf + 77.0) * 2.0) + lf).sin().abs() * 0.55;
        c.set_fill_style(format!("rgba(255,255,255,{})", (0.35 + k * 0.2) * p));
        circle(c, x, y, r);
        c.fill();
    }
}

/// `vW`: night-side shade and a soft highlight over a round body.
fn shade_ball(c: &mut Canvas, x: f32, y: f32, r: f32, a: f32) {
    c.set_fill_style(lg(
        x - r * 0.75,
        y - r * 0.75,
        x + r * 0.75,
        y + r * 0.75,
        &[
            (0.0, "rgba(8,6,40,0)".into()),
            (0.48, "rgba(8,6,40,0)".into()),
            (0.6, format!("rgba(8,6,40,{})", a * 0.8)),
            (1.0, format!("rgba(8,6,40,{})", a)),
        ],
    ));
    c.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
    let (hx, hy) = (x - r * 0.45, y - r * 0.45);
    c.set_fill_style(radial_gradient(hx, hy, 0.0, hx, hy, r * 0.9, &[(0.0, "rgba(255,255,255,0.18)"), (1.0, "rgba(255,255,255,0)")]));
    c.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
}

/// `rc`: a glow ring around a body.
fn glow(c: &mut Canvas, x: f32, y: f32, r: f32, col: &str, k: f32, a: f32) {
    c.set_fill_style(rg(x, y, r * 0.9, x, y, r * k, &[(0.0, kit::rgba(col, a)), (1.0, kit::rgba(col, 0.0))]));
    circle(c, x, y, r * k);
    c.fill();
}

const LAND: [(f32, f32, f32); 32] = [
    (-105.0, 50.0, 0.24), (-95.0, 38.0, 0.2), (-82.0, 30.0, 0.12), (-100.0, 22.0, 0.1), (-122.0, 60.0, 0.18), (-75.0, 62.0, 0.14),
    (-42.0, 72.0, 0.12), (-68.0, -5.0, 0.22), (-60.0, -22.0, 0.2), (-66.0, -40.0, 0.12), (-75.0, 8.0, 0.1), (12.0, 50.0, 0.13),
    (28.0, 56.0, 0.14), (18.0, 12.0, 0.2), (24.0, -8.0, 0.2), (26.0, -26.0, 0.15), (5.0, 22.0, 0.16), (36.0, 30.0, 0.1),
    (46.0, 22.0, 0.1), (80.0, 55.0, 0.24), (105.0, 48.0, 0.24), (125.0, 60.0, 0.2), (78.0, 24.0, 0.14), (102.0, 25.0, 0.14),
    (118.0, 32.0, 0.12), (140.0, 38.0, 0.06), (134.0, -24.0, 0.15), (146.0, -32.0, 0.08), (0.0, -78.0, 0.22), (90.0, -80.0, 0.22),
    (180.0, -78.0, 0.22), (-90.0, -80.0, 0.22),
];

/// `vg`: the Earth (normal, dark with city lights, ice or hot), spinning by `spin`.
fn earth(c: &mut Canvas, x: f32, y: f32, r: f32, spin: f32, kind: &str, t: f32) {
    let (sea, deep, land, land2, air) = match kind {
        "dark" => ("#0B1534", "#081028", "#22346A", "#1A2A56", "#3A4C8F"),
        "ice" => ("#BFE5F6", "#9ACFEA", "#FFFFFF", "#E4F2FA", "#CFF1FF"),
        "hot" => ("#B8492A", "#8F3320", "#6E2414", "#4F1A0E", "#FF8A4A"),
        _ => ("#2D6FD6", "#1D4DB0", "#43C27A", "#2F9F62", "#7FD3FF"),
    };
    glow(c, x, y, r, air, 1.18, if kind == "dark" { 0.25 } else { 0.55 });
    c.save();
    circle(c, x, y, r);
    c.clip();
    c.set_fill_style(radial_gradient(x - r * 0.3, y - r * 0.3, 0.0, x, y, r, &[(0.0, sea), (1.0, deep)]));
    c.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
    let tilt = ZH * 18.0;
    let blob = |c: &mut Canvas, lon: f32, lat: f32, size: f32, col: &str, k: f32| {
        let w = lon * ZH + spin;
        let la = lat * ZH;
        let b = la.cos() * w.cos();
        let v = r * la.cos() * w.sin();
        let kk = -r * la.sin() * tilt.cos() - b * r * tilt.sin() * 0.3;
        if b > -0.05 {
            c.set_fill_style(col);
            c.begin_path();
            c.ellipse(
                x + v,
                y + kk,
                (size * r * k * w.cos().max(0.12)).max(2.0),
                (size * r * k * (la.cos() * 0.6 + 0.4).max(0.2)).max(2.0),
                0.0,
                0.0,
                PI * 2.0,
                false,
            );
            c.fill();
        }
    };
    for (lon, lat, s) in LAND {
        blob(c, lon, lat, s * 1.08, land2, 1.0);
    }
    for (lon, lat, s) in LAND {
        blob(c, lon, lat, s, land, 0.92);
    }
    if kind == "dark" {
        for (m, (u, fl, p)) in LAND.iter().enumerate() {
            if fl.abs() > 65.0 {
                continue;
            }
            let mf = m as f32;
            for g in 0..12 {
                let gf = g as f32;
                let w = u + (js_hash(mf * 9.0 + gf) - 0.5) * p * 70.0;
                let yy = fl + (js_hash(mf * 13.0 + gf) - 0.5) * p * 50.0;
                let b = w * ZH + spin;
                if (yy * ZH).cos() * b.cos() <= 0.05 {
                    continue;
                }
                let px = x + r * (yy * ZH).cos() * b.sin();
                let py = y - r * (yy * ZH).sin();
                let s = 0.6 + (t * 3.0 + mf + gf).sin() * 0.4;
                c.set_fill_style(format!("rgba(255,214,120,{s})"));
                circle(c, px, py, r * 0.012 + 1.5);
                c.fill();
            }
        }
    }
    if kind == "normal" || kind == "ice" {
        for u in 0..14 {
            let uf = u as f32;
            let lon = js_hash(uf + 40.0) * 360.0;
            let lat = (js_hash(uf + 80.0) - 0.5) * 130.0;
            let a0 = c.global_alpha();
            c.set_global_alpha(0.75);
            blob(c, lon + t * 3.0, lat, 0.06 + js_hash(uf + 120.0) * 0.07, "rgba(255,255,255,0.9)", 1.6);
            c.set_global_alpha(a0);
        }
    }
    shade_ball(c, x, y, r, if kind == "dark" { 0.25 } else { 0.55 });
    c.restore();
    c.set_stroke_style(kit::rgba(air, 0.6));
    let lw = (r * 0.025).max(2.0);
    c.set_line_width(lw);
    c.begin_path();
    c.arc(x, y, r - lw / 2.0, PI * 1.05, PI * 1.65, false);
    c.stroke();
}

/// `gp`: the Sun (or a red giant) with a corona, rays and spots.
fn sun(c: &mut Canvas, x: f32, y: f32, r: f32, t: f32, giant: bool) {
    let (hi, mid, lo) = if giant { ("#FFB38A", "#FF5A36", "#C2261A") } else { ("#FFF6C2", "#FFC83A", "#FF8A1E") };
    c.set_fill_style(rg(x, y, r * 0.8, x, y, r * 2.4, &[(0.0, kit::rgba(mid, 0.55)), (0.4, kit::rgba(lo, 0.18)), (1.0, kit::rgba(lo, 0.0))]));
    circle(c, x, y, r * 2.4);
    c.fill();
    c.save();
    c.translate(x, y);
    c.rotate(t * 0.08);
    for u in 0..12 {
        let uf = u as f32;
        c.rotate(PI * 2.0 / 12.0);
        c.set_fill_style(kit::rgba(mid, 0.12 + (t * 2.0 + uf).sin() * 0.06));
        c.begin_path();
        c.move_to(-r * 0.12, r * 0.95);
        c.line_to(0.0, r * (1.45 + (t * 1.7 + uf * 2.0).sin() * 0.12));
        c.line_to(r * 0.12, r * 0.95);
        c.fill();
    }
    c.restore();
    c.set_fill_style(radial_gradient(x - r * 0.25, y - r * 0.25, 0.0, x, y, r, &[(0.0, hi), (0.55, mid), (1.0, lo)]));
    circle(c, x, y, r);
    c.fill();
    c.save();
    circle(c, x, y, r);
    c.clip();
    for u in 0..4 {
        let uf = u as f32;
        let a = js_hash(uf + 3.0) * PI * 2.0 + t * 0.05;
        let p = r * (0.2 + js_hash(uf + 9.0) * 0.5);
        c.set_fill_style(kit::rgba(lo, 0.35));
        c.begin_path();
        c.ellipse(x + a.cos() * p, y + a.sin() * p * 0.7, r * 0.07, r * 0.05, a, 0.0, PI * 2.0, false);
        c.fill();
    }
    c.restore();
}

/// `lfe`: a crater with a lit lower rim.
fn crater(c: &mut Canvas, x: f32, y: f32, r: f32, fill: &str, rim: &str) {
    c.set_fill_style(fill);
    circle(c, x, y, r);
    c.fill();
    c.set_stroke_style(rim);
    c.set_line_width((r * 0.18).max(1.5));
    c.begin_path();
    c.arc(x, y, r, PI * 0.1, PI * 0.9, false);
    c.stroke();
}

struct Body {
    base: &'static str,
    dark: &'static str,
    bands: &'static [&'static str],
}

fn body_of(name: &str) -> Option<Body> {
    Some(match name {
        "mercury" => Body { base: "#A9A3A0", dark: "#8C8683", bands: &[] },
        "venus" => Body { base: "#EFC97E", dark: "#D9A85A", bands: &["#F4D898", "#E6B866"] },
        "moon" => Body { base: "#CED2DC", dark: "#A9AEBB", bands: &[] },
        "mars" => Body { base: "#DB643C", dark: "#B4472A", bands: &[] },
        "jupiter" => Body { base: "#E5C29D", dark: "#B9845C", bands: &["#F2DFC4", "#C98A5B", "#E8C39E", "#A86B45", "#F0D7B5", "#C99467"] },
        "saturn" => Body { base: "#E9D296", dark: "#C9AB6A", bands: &["#F2E1AE", "#D8BC7C", "#EEDBA0"] },
        "uranus" => Body { base: "#A6E6EC", dark: "#7CCAD3", bands: &[] },
        "neptune" => Body { base: "#4277E2", dark: "#2C55B8", bands: &["#4F86F0", "#3A68D0"] },
        "pluto" => Body { base: "#D9BB9C", dark: "#B4927A", bands: &[] },
        _ => return None,
    })
}

/// `x3`: any body by name (earth and sun use their own painters).
fn planet(c: &mut Canvas, name: &str, x: f32, y: f32, r: f32, t: f32) {
    if name == "earth" {
        return earth(c, x, y, r, t * 0.25, "normal", t);
    }
    if name == "sun" {
        return sun(c, x, y, r, t, false);
    }
    let body = body_of(name).or_else(|| body_of("mars")).expect("mars");
    let saturn = name == "saturn";
    let rings = |c: &mut Canvas, front: bool| {
        c.save();
        c.translate(x, y);
        c.rotate(-0.32);
        for (k, col, w) in [(2.15, "#E8D7A8", 0.1), (1.85, "#C9AF78", 0.16), (1.5, "#F0E2B8", 0.12)] {
            c.set_stroke_style(col);
            c.set_line_width(r * w);
            c.begin_path();
            c.ellipse(0.0, 0.0, r * k, r * k * 0.24, 0.0, if front { 0.0 } else { PI }, if front { PI } else { PI * 2.0 }, false);
            c.stroke();
        }
        c.restore();
    };
    if saturn {
        rings(c, false);
    }
    c.save();
    circle(c, x, y, r);
    c.clip();
    c.set_fill_style(body.base);
    c.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
    if !body.bands.is_empty() {
        let n = body.bands.len() * 2 + 1;
        let nf = n as f32;
        for h in 0..n {
            let hf = h as f32;
            c.set_fill_style(body.bands[h % body.bands.len()]);
            let u = y - r + hf / nf * r * 2.0;
            c.begin_path();
            c.ellipse(x, u + r / nf, r * 1.1, r / nf * (0.7 + js_hash(hf + 7.0) * 0.3), (t * 0.2 + hf).sin() * 0.02, 0.0, PI * 2.0, false);
            c.fill();
        }
    }
    if name == "jupiter" {
        c.set_fill_style("#C4553A");
        c.begin_path();
        c.ellipse(x + r * 0.35 * (t * 0.15).cos(), y + r * 0.3, r * 0.2, r * 0.11, 0.0, 0.0, PI * 2.0, false);
        c.fill();
    }
    if name == "mars" {
        c.set_fill_style(body.dark);
        for k in 0..5 {
            let kf = k as f32;
            c.begin_path();
            c.ellipse(
                x + (js_hash(kf) - 0.5) * r * 1.2,
                y + (js_hash(kf + 5.0) - 0.5) * r * 1.1,
                r * (0.12 + js_hash(kf + 2.0) * 0.15),
                r * 0.08,
                js_hash(kf + 1.0),
                0.0,
                PI * 2.0,
                false,
            );
            c.fill();
        }
        c.set_fill_style("#FFFFFF");
        c.begin_path();
        c.ellipse(x, y - r * 0.93, r * 0.35, r * 0.12, 0.0, 0.0, PI * 2.0, false);
        c.fill();
    }
    if name == "neptune" {
        c.set_fill_style("#1C3C8C");
        c.begin_path();
        c.ellipse(x - r * 0.2, y + r * 0.2, r * 0.16, r * 0.09, 0.0, 0.0, PI * 2.0, false);
        c.fill();
    }
    if name == "pluto" {
        c.set_fill_style("#F3E5D3");
        c.begin_path();
        c.ellipse(x + r * 0.15, y + r * 0.2, r * 0.32, r * 0.28, 0.3, 0.0, PI * 2.0, false);
        c.fill();
    }
    if name == "mercury" || name == "moon" {
        let rim = kit::rgba("#FFFFFF", 0.25);
        for k in 0..9 {
            let kf = k as f32;
            crater(c, x + (js_hash(kf + 30.0) - 0.5) * r * 1.5, y + (js_hash(kf + 60.0) - 0.5) * r * 1.5, r * (0.06 + js_hash(kf + 90.0) * 0.1), body.dark, &rim);
        }
    }
    shade_ball(c, x, y, r, 0.55);
    c.restore();
    if saturn {
        rings(c, true);
    }
}

fn rrect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, r: f32) {
    kit::round_rect_path(c, x, y, w, h, r);
}

/// `uM`: the astronaut mascot (pose: wave, point, shock or float).
#[allow(clippy::too_many_arguments)]
fn astronaut(c: &mut Canvas, f: &kit::Frame, x: f32, y: f32, s: f32, a: f32, pose: &str, local: f32) {
    let white = "#F3F3F7";
    let grey = "#C9CBD8";
    let acc = f.accent[0];
    let bob = (a * 1.6).sin() * 14.0 * s;
    let rot = if pose == "float" { (a * 0.7).sin() * 0.35 } else { (a * 1.1).sin() * 0.06 };
    c.save();
    c.translate(x, y + bob);
    c.rotate(rot);
    c.scale(s, s);
    c.set_fill_style("#9EA2B6");
    rrect(c, -78.0, -40.0, 156.0, 170.0, 30.0);
    c.fill();
    let leg = |c: &mut Canvas, lx: f32, ang: f32| {
        c.save();
        c.translate(lx, 110.0);
        c.rotate(ang);
        c.set_fill_style(grey);
        rrect(c, -26.0, 0.0, 52.0, 110.0, 24.0);
        c.fill();
        c.set_fill_style(white);
        rrect(c, -26.0, -6.0, 48.0, 100.0, 22.0);
        c.fill();
        c.set_fill_style("#7C8098");
        rrect(c, -30.0, 86.0, 60.0, 34.0, 14.0);
        c.fill();
        c.restore();
    };
    leg(c, -32.0, 0.12 + (a * 1.3).sin() * 0.08);
    leg(c, 32.0, -0.1 - (a * 1.3 + 1.0).sin() * 0.08);
    let arm = |c: &mut Canvas, side: f32, ang: f32| {
        c.save();
        c.translate(side * 70.0, -10.0);
        c.rotate(ang);
        c.set_fill_style(grey);
        rrect(c, -22.0, 0.0, 44.0, 120.0, 22.0);
        c.fill();
        c.set_fill_style(white);
        rrect(c, -22.0, -4.0, 40.0, 108.0, 20.0);
        c.fill();
        c.set_fill_style(acc);
        circle(c, 0.0, 118.0, 22.0);
        c.fill();
        c.restore();
    };
    let g = (local * 9.0).sin() * 0.35;
    match pose {
        "wave" => {
            arm(c, -1.0, 0.35);
            arm(c, 1.0, -2.6 + g);
        }
        "point" => {
            arm(c, -1.0, 0.3);
            arm(c, 1.0, -1.75);
        }
        "shock" => {
            arm(c, -1.0, 2.5 + (local * 14.0).sin() * 0.08);
            arm(c, 1.0, -2.5 - (local * 14.0).sin() * 0.08);
        }
        _ => {
            arm(c, -1.0, 0.9 + a.sin() * 0.2);
            arm(c, 1.0, -0.9 - (a + 1.0).sin() * 0.2);
        }
    }
    c.set_fill_style(grey);
    rrect(c, -76.0, -60.0, 152.0, 190.0, 54.0);
    c.fill();
    c.set_fill_style(white);
    rrect(c, -76.0, -66.0, 146.0, 182.0, 52.0);
    c.fill();
    c.set_fill_style(acc);
    rrect(c, -30.0, 0.0, 60.0, 44.0, 12.0);
    c.fill();
    c.set_fill_style("#FFFFFF");
    circle(c, -12.0, 22.0, 6.0);
    c.fill();
    circle(c, 12.0, 22.0, 6.0);
    c.fill();
    c.set_fill_style(grey);
    circle(c, 0.0, -126.0, 104.0);
    c.fill();
    c.set_fill_style(white);
    circle(c, -4.0, -130.0, 100.0);
    c.fill();
    c.set_fill_style(linear_gradient(0.0, -200.0, 0.0, -60.0, &[(0.0, "#2A1F66"), (1.0, "#120C33")]));
    rrect(c, -76.0, -184.0, 146.0, 112.0, 52.0);
    c.fill();
    let eye = if pose == "shock" {
        40.0
    } else if ((a * 10.0).floor() as i64) % 37 == 0 {
        0.15 * 30.0
    } else {
        30.0
    };
    c.set_fill_style("#5EF2E0");
    rrect(c, -44.0, -128.0 - eye / 2.0, 26.0, eye, 10.0);
    c.fill();
    rrect(c, 14.0, -128.0 - eye / 2.0, 26.0, eye, 10.0);
    c.fill();
    c.set_stroke_style("rgba(255,255,255,0.4)");
    c.set_line_width(8.0);
    c.set_line_cap("round");
    c.begin_path();
    c.arc(-4.0, -128.0, 60.0, PI * 1.15, PI * 1.4, false);
    c.stroke();
    c.restore();
}

/// `jr`: one outlined line of meme text centred on (x, y).
fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, color: &str, alpha: f32) {
    let o = text.replace('*', "");
    let o = o.trim();
    if o.is_empty() || alpha <= 0.0 {
        return;
    }
    kit::with_alpha(c, alpha, |c| {
        kit::set_font(c, size, 800, family::MEME);
        c.set_text_align_str("center");
        c.set_text_baseline_str("middle");
        c.set_line_join("round");
        c.set_line_width(size * 0.18);
        c.set_stroke_style("rgba(6,6,24,0.7)");
        c.stroke_text(o, x, y);
        c.set_fill_style(color);
        c.fill_text(o, x, y);
        c.set_text_baseline_str("alphabetic");
    });
}

/// `cfe`: the big title with `*accent*` words in the highlight colour.
fn title_text(c: &mut Canvas, text: &str, y: f32, max: f32, color: &str, alpha: f32) {
    let words = kit::accent_words(text);
    if words.is_empty() {
        return;
    }
    let joined = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
    let fit = kit::fit_text(c, &joined, &Fit::new(920.0, 420.0, max).min(44.0).max_lines(4).weight(900).family(family::MEME).lh(1.08));
    kit::with_alpha(c, alpha, |c| {
        kit::set_font(c, fit.size, 900, family::MEME);
        c.set_text_align_str("left");
        c.set_text_baseline_str("middle");
        c.set_line_join("round");
        let space = c.measure_text(" ");
        let mut h = 0;
        let top = y - (fit.lines.len() as f32 - 1.0) * fit.lh / 2.0;
        for (p, line) in fit.lines.iter().enumerate() {
            let m = line.split_whitespace().count();
            let g = &words[h.min(words.len())..(h + m).min(words.len())];
            h += m;
            let w = g.iter().map(|b| c.measure_text(&b.text)).sum::<f32>() + space * (g.len() as f32 - 1.0);
            let mut x = MN - w / 2.0;
            let ly = top + p as f32 * fit.lh;
            for b in g {
                c.set_line_width(fit.size * 0.16);
                c.set_stroke_style("rgba(6,6,24,0.75)");
                c.stroke_text(&b.text, x, ly);
                c.set_fill_style(if b.accent { color } else { "#FFFFFF" });
                c.fill_text(&b.text, x, ly);
                x += c.measure_text(&b.text) + space;
            }
        }
        c.set_text_baseline_str("alphabetic");
    });
}

/// `FI`: "8:20" / "1:02:03" → seconds (0 when a part is not a number).
fn clock_seconds(s: &str) -> f32 {
    let mut total = 0.0;
    for p in s.trim().split(':') {
        let v = kit::js_number(&Value::String(p.to_string()));
        if !v.is_finite() {
            return 0.0;
        }
        total = total * 60.0 + v;
    }
    total
}

/// `dfe`: seconds → "m:ss" or "h:mm:ss".
fn clock_text(v: f32, hours: bool) -> String {
    let n = kit::js_round(v).max(0.0) as i64;
    let (h, m, s) = (n / 3600, n % 3600 / 60, n % 60);
    if hours { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// `QN`: real radii relative to the Earth.
fn size_of(name: &str) -> Option<f32> {
    Some(match name {
        "mercury" => 0.38,
        "venus" => 0.95,
        "earth" => 1.0,
        "moon" => 0.27,
        "mars" => 0.53,
        "jupiter" => 11.2,
        "saturn" => 9.45,
        "uranus" => 4.0,
        "neptune" => 3.88,
        "pluto" => 0.19,
        "sun" => 109.0,
        _ => return None,
    })
}

fn opt_label(c: &mut Canvas, text: &str, y: f32, size: f32, s: f32, start: f32) {
    if !text.is_empty() {
        label(c, text, MN, y, size, "#FFFFFF", kit::ease_out(kit::progress(s, start, 0.4)));
    }
}

/// `hfe`: draw one beat's scene, `s` seconds into it.
fn scene(c: &mut Canvas, f: &kit::Frame, b: &Beat, s: f32, t: f32, hi: &str) {
    use kit::{ease_in_out as dn, ease_out as le, ease_out_back as nn, lerp, progress as pe};
    let kind = scene_of(b);
    let o = b.a.trim().to_lowercase();
    let l = le(pe(s, 0.0, 0.5));
    match kind {
        "title" => {
            let r = 260.0 + t.sin() * 20.0;
            glow(c, MN, DN, r, f.accent[1], 1.6, 0.25);
            title_text(c, if b.a.is_empty() { &b.headline } else { &b.a }, DN - 30.0, 120.0, hi, l);
            if !b.b.is_empty() {
                label(c, &b.b, MN, DN + 230.0, 44.0, "rgba(255,255,255,0.75)", le(pe(s, 0.35, 0.4)));
            }
        }
        "earth" => {
            let k = if matches!(o.as_str(), "dark" | "ice" | "hot") { o.as_str() } else { "normal" };
            earth(c, MN, DN, 330.0, t * 0.22, k, t);
            opt_label(c, &b.b, DN + 430.0, 54.0, s, 0.3);
        }
        "sun" => {
            if o == "gone" {
                let at = b.dur * 0.42;
                let before = s < at;
                if before {
                    sun(c, MN, DN, 260.0, t, false);
                }
                let u = pe(s, at, 0.6);
                if !before && u < 1.0 {
                    kit::with_alpha(c, 1.0 - u, |c| glow(c, MN, DN, 40.0 + le(u) * 600.0, "#FFFFFF", 1.2, 0.9));
                    c.set_stroke_style(format!("rgba(255,230,170,{})", (1.0 - u) * 0.8));
                    c.set_line_width((1.0 - u) * 16.0 + 2.0);
                    circle(c, MN, DN, 260.0 + le(u) * 500.0);
                    c.stroke();
                }
            } else {
                sun(c, MN, DN, if o == "giant" { 380.0 } else { 260.0 }, t, o == "giant");
            }
            opt_label(c, &b.b, DN + 470.0, 54.0, s, 0.3);
        }
        "moon" => {
            glow(c, MN, DN, 260.0, "#FFFFFF", 1.15, 0.18);
            planet(c, "moon", MN, DN, 260.0, t);
            opt_label(c, &b.b, DN + 380.0, 54.0, s, 0.3);
        }
        "planet" => {
            let name = if body_of(&o).is_some() { o.clone() } else { "mars".to_string() };
            planet(c, &name, MN, DN, if name == "saturn" { 220.0 } else { 290.0 }, t);
            let text = if b.b.is_empty() { name.to_uppercase() } else { b.b.clone() };
            label(c, &text, MN, DN + 420.0, 54.0, "#FFFFFF", le(pe(s, 0.3, 0.4)));
        }
        "orbit" => {
            let gone = o == "gone";
            let at = b.dur * 0.42;
            let speed = 0.9;
            let ang = |x: f32| -0.6 + x * speed;
            let pos = |x: f32| (MN + ang(x).cos() * 380.0, DN + ang(x).sin() * 150.0);
            let flying = gone && s >= at;
            kit::with_alpha(c, if flying { 1.0 - pe(s, at, 0.8) } else { 1.0 }, |c| {
                c.set_line_dash(&[14.0, 16.0]);
                c.set_line_dash_offset(-t * 20.0);
                c.set_stroke_style("rgba(255,255,255,0.35)");
                c.set_line_width(4.0);
                c.begin_path();
                c.ellipse(MN, DN, 380.0, 150.0, 0.0, 0.0, PI * 2.0, false);
                c.stroke();
                c.set_line_dash(&[]);
            });
            let mut p = pos(s);
            if flying {
                let x = pos(at);
                let k = (-ang(at).sin() * 380.0 * speed, ang(at).cos() * 150.0 * speed);
                p = (x.0 + k.0 * (s - at), x.1 + k.1 * (s - at));
            }
            let behind = ang(s).sin() < 0.0 && !flying;
            let draw_earth = |c: &mut Canvas| earth(c, p.0, p.1, 46.0, t * 0.6, if flying { "dark" } else { "normal" }, t);
            if behind {
                draw_earth(c);
            }
            if !flying {
                sun(c, MN, DN, 120.0, t, false);
            } else {
                let x = pe(s, at, 0.6);
                if x < 1.0 {
                    kit::with_alpha(c, 1.0 - x, |c| glow(c, MN, DN, 30.0 + le(x) * 400.0, "#FFFFFF", 1.2, 0.9));
                }
            }
            if !behind {
                draw_earth(c);
            }
            if !b.b.is_empty() {
                label(c, &b.b, MN, DN + 380.0, 50.0, "#FFFFFF", le(pe(s, 0.3, 0.4)));
            }
        }
        "impact" => {
            let (h, u) = (MN, DN + 420.0);
            earth(c, h, u, 380.0, t * 0.1, "normal", t);
            let fall = (b.dur * 0.55).min(1.6);
            let p = (h + (-2.2f32).cos() * 380.0, u + (-2.2f32).sin() * 380.0);
            let m = (W + 140.0, 160.0);
            let g = dn(pe(s, 0.1, fall - 0.1));
            if s < fall {
                let w = lerp(m.0, p.0, g);
                let y = lerp(m.1, p.1, g);
                let (bx, vy) = (m.0 - p.0, m.1 - p.1);
                let x = bx.hypot(vy);
                c.set_stroke_style(linear_gradient(w, y, w + bx / x * 260.0, y + vy / x * 260.0, &[(0.0, "rgba(255,190,90,0.9)"), (1.0, "rgba(255,90,40,0)")]));
                c.set_line_cap("round");
                c.set_line_width(46.0);
                c.begin_path();
                c.move_to(w, y);
                c.line_to(w + bx / x * 260.0, y + vy / x * 260.0);
                c.stroke();
                c.set_fill_style("#6E5A50");
                circle(c, w, y, 30.0);
                c.fill();
                c.set_fill_style("#8C766A");
                circle(c, w - 8.0, y - 8.0, 14.0);
                c.fill();
                if !b.a.is_empty() {
                    label(c, &b.a, w - 40.0, y - 80.0, 44.0, hi, le(pe(s, 0.2, 0.3)));
                }
            } else {
                let w = pe(s, fall, 1.2);
                kit::with_alpha(c, 1.0 - pe(s, fall, 0.5), |c| {
                    c.set_fill_style("#FFFFFF");
                    c.fill_rect(0.0, 0.0, W, H);
                });
                glow(c, p.0, p.1, 40.0 + le(w) * 220.0, "#FFB347", 1.4, (1.0 - w) * 0.8);
                c.set_stroke_style(format!("rgba(255,220,160,{})", (1.0 - w) * 0.9));
                c.set_line_width(14.0);
                c.begin_path();
                let rr = 60.0 + le(w) * 420.0;
                c.ellipse(p.0, p.1, rr, rr * 0.5, -0.6, 0.0, PI * 2.0, false);
                c.stroke();
                for y in 0..18 {
                    let yf = y as f32;
                    let a = -2.2 + (js_hash(yf) - 0.5) * 2.2;
                    let v = 40.0 + le(w) * 380.0 * (0.5 + js_hash(yf + 20.0));
                    c.set_fill_style(format!("rgba(255,{},90,{})", 150.0 + kit::js_round(js_hash(yf + 40.0) * 80.0), 1.0 - w));
                    circle(c, p.0 + a.cos() * v, p.1 + a.sin() * v, 8.0 + js_hash(yf + 60.0) * 8.0);
                    c.fill();
                }
            }
        }
        "blackhole" => {
            let h = t * 0.6;
            let disk = |c: &mut Canvas, a0: f32, a1: f32| {
                let cols = ["#FFE3A3", "#FFB451", "#FF8A2A", "#E85D1C", "#9C3412"];
                for (m, col) in cols.iter().enumerate() {
                    let mf = m as f32;
                    c.set_stroke_style(kit::rgba(col, 0.85 - mf * 0.12));
                    c.set_line_width(26.0 - mf * 3.0);
                    c.set_line_dash(&[60.0 + mf * 20.0, 18.0]);
                    c.set_line_dash_offset(-h * (120.0 - mf * 15.0));
                    c.begin_path();
                    c.ellipse(MN, DN, (1.6 + mf * 0.32) * 170.0, (0.34 + mf * 0.07) * 170.0, -0.12, a0, a1, false);
                    c.stroke();
                }
                c.set_line_dash(&[]);
            };
            glow(c, MN, DN, 170.0, "#FF9A3C", 2.6, 0.35);
            disk(c, PI, PI * 2.0);
            c.set_stroke_style("rgba(255,214,150,0.85)");
            c.set_line_width(14.0);
            c.begin_path();
            c.ellipse(MN, DN - 25.5, 200.6, 178.5, 0.0, PI * 1.02, PI * 1.98, false);
            c.stroke();
            c.set_fill_style("#000000");
            circle(c, MN, DN, 170.0);
            c.fill();
            c.set_stroke_style("rgba(255,236,200,0.9)");
            c.set_line_width(5.0);
            circle(c, MN, DN, 174.0);
            c.stroke();
            disk(c, 0.0, PI);
            opt_label(c, &b.a, DN + 400.0, 54.0, s, 0.3);
        }
        "compare" => {
            let src = if b.a.is_empty() { "earth;jupiter".to_string() } else { b.a.clone() };
            let mut names: Vec<String> = src.split([';', ',']).map(|v| v.trim().to_lowercase()).filter(|v| size_of(v).is_some()).take(4).collect();
            if names.is_empty() {
                names = vec!["earth".into(), "jupiter".into()];
            }
            let sizes: Vec<f32> = names.iter().filter_map(|v| size_of(v)).collect();
            let gap = 50.0;
            let n = names.len() as f32;
            let biggest = sizes.iter().cloned().fold(f32::MIN, f32::max);
            let k = (300.0 / biggest).min((960.0 - gap * (n - 1.0)) / sizes.iter().map(|v| v * 2.0).sum::<f32>());
            let radii: Vec<f32> = sizes.iter().map(|v| (v * k).max(5.0)).collect();
            let total = radii.iter().map(|x| x * 2.0).sum::<f32>() + gap * (n - 1.0);
            let mut y = MN - total / 2.0;
            let base = DN + 200.0;
            for (x, v) in names.iter().enumerate() {
                let xf = x as f32;
                let r = radii[x];
                let pop = nn(pe(s, 0.1 + xf * 0.35, 0.45));
                let (cx, cy) = (y + r, base - r);
                if pop > 0.0 {
                    let sc = kit::clamp01(pop) * if pop > 1.0 { pop } else { 1.0 };
                    kit::scaled(c, sc, cx, cy, |c| {
                        if v == "sun" {
                            sun(c, cx, cy, r, t, false)
                        } else {
                            planet(c, v, cx, cy, r, t)
                        }
                    });
                }
                label(c, &v.to_uppercase(), cx, base + 70.0, 40.0, if x == names.len() - 1 { hi } else { "#FFFFFF" }, le(pe(s, 0.3 + xf * 0.35, 0.3)));
                y += r * 2.0 + gap;
            }
            opt_label(c, &b.b, base + 170.0, 50.0, s, 0.4 + n * 0.35);
        }
        "number" => {
            glow(c, MN, DN, 220.0, f.accent[1], 1.8, 0.3);
            let p = le(pe(s, 0.15, (b.dur * 0.6).min(1.4)));
            let h = kit::count_up(if b.a.is_empty() { "0" } else { &b.a }, p);
            let fit = kit::fit_text(c, &h, &Fit::new(940.0, 300.0, 230.0).min(70.0).max_lines(1).weight(900).family(family::MEME));
            label(c, &h, MN, DN, fit.size, hi, 1.0);
            opt_label(c, &b.b, DN + 180.0, 52.0, s, 0.4);
        }
        "clock" => {
            let from = clock_seconds(if b.a.is_empty() { "0:00" } else { &b.a });
            let to = clock_seconds(if b.b.is_empty() { "8:20" } else { &b.b });
            let hours = from.max(to) >= 3600.0;
            let p = dn(pe(s, 0.2, (b.dur * 0.7).max(0.6)));
            let v = lerp(from, to, p);
            let r = 250.0;
            c.set_stroke_style("rgba(255,255,255,0.12)");
            c.set_line_width(26.0);
            circle(c, MN, DN, r);
            c.stroke();
            c.set_stroke_style(hi);
            c.set_line_cap("round");
            c.begin_path();
            c.arc(MN, DN, r, -PI / 2.0, -PI / 2.0 + PI * 2.0 * p.max(0.001), false);
            c.stroke();
            c.set_line_cap("butt");
            let g = clock_text(v, hours);
            let fit = kit::fit_text(c, &g, &Fit::new(400.0, 200.0, 150.0).min(60.0).max_lines(1).weight(800).family(family::MONO));
            label(c, &g, MN, DN + 6.0, fit.size, "#FFFFFF", 1.0);
        }
        "surface" => {
            let k = if matches!(o.as_str(), "night" | "ice" | "mars") { o.as_str() } else { "day" };
            let (sky, ground) = match k {
                "night" => (["#070A26", "#1B2160"], ["#2A3B66", "#141E3C"]),
                "ice" => (["#8FC4E6", "#E3F3FF"], ["#F4FBFF", "#BFDDF0"]),
                "mars" => (["#D88A62", "#F2C29F"], ["#C4552F", "#8E3A1E"]),
                _ => (["#4D9BEA", "#BFE4FF"], ["#5CC27E", "#2F8F55"]),
            };
            if k != "night" {
                c.set_fill_style(linear_gradient(0.0, 0.0, 0.0, H * 0.75, &[(0.0, sky[0]), (1.0, sky[1])]));
                c.fill_rect(0.0, 0.0, W, H);
            }
            if k == "night" {
                earth(c, W * 0.75, 420.0, 110.0, t * 0.2, "normal", t);
            }
            if k == "day" || k == "mars" {
                sun(c, W * 0.78, 380.0, 70.0, t, false);
            }
            c.set_fill_style(linear_gradient(0.0, 1130.0, 0.0, H, &[(0.0, ground[0]), (1.0, ground[1])]));
            c.begin_path();
            c.ellipse(MN, 3730.0, 2700.0, 2600.0, 0.0, 0.0, PI * 2.0, false);
            c.fill();
            astronaut(c, f, MN - 40.0, 1000.0, 0.95, t * 0.3, "wave", s);
        }
        "astronaut" => {
            let pose = ["wave", "point", "shock", "float"].into_iter().find(|p| *p == o).unwrap_or("wave");
            glow(c, MN, DN, 260.0, f.accent[1], 1.5, 0.22);
            astronaut(c, f, MN, DN + 40.0, 1.35, t, pose, s);
        }
        _ => {}
    }
}

/// `II`: per-beat camera (cam=close push in, cam=far pull back, cam=drift slide).
fn beat_cam(b: &Beat, local: f32) -> (f32, f32) {
    let n = kit::ease_in_out(kit::clamp01(local / b.dur.max(0.5)));
    match b.tag_value("cam").unwrap_or("") {
        "close" => (kit::lerp(1.0, 1.28, n), 0.0),
        "far" => (kit::lerp(1.25, 1.0, n), 0.0),
        "drift" => (1.04, kit::lerp(-70.0, 70.0, n)),
        _ => (1.0 + n * 0.05, 0.0),
    }
}

/// `ffe`: first beat of the run showing the same scene as beat `i`.
fn run_start(beats: &[Beat], i: usize) -> usize {
    let mut n = i;
    while n > 0 && beats[n - 1].visual == beats[i].visual && beats[n - 1].a == beats[i].a {
        n -= 1;
    }
    n
}

fn draw_space(c: &mut Canvas, f: &kit::Frame, transparent: bool) {
    let beats = f.beats();
    if beats.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let i = beats.iter().position(|b| s >= b.start && s < b.start + b.dur).unwrap_or(0);
    let a = &beats[i];
    let r = s - a.start;
    let hi = highlight_of(f);
    let prev = if i > 0 { Some(&beats[i - 1]) } else { None };
    let cam = kit::camera(a, r, kit::Rect::FRAME);
    c.save();
    if kit::camera_moved(&cam) {
        kit::apply_camera(c, &cam, kit::Rect::FRAME);
    }
    let (_, dx) = beat_cam(a, r);
    background(c, f, s, dx * 2.0 + s * 6.0, transparent);
    let draw_beat = |c: &mut Canvas, b: &Beat, local: f32| {
        let (z, dx) = beat_cam(b, local);
        c.save();
        c.translate(MN + dx, DN);
        c.scale(z, z);
        c.translate(-MN, -DN);
        scene(c, f, b, local, s, &hi);
        c.restore();
    };
    let p = kit::ease_out(kit::progress(r, 0.0, 0.35));
    let changed = prev.is_some_and(|c| c.visual != a.visual || c.a != a.a);
    match prev {
        Some(pb) if changed && p < 1.0 => {
            kit::with_alpha(c, 1.0 - p, |c| draw_beat(c, pb, pb.dur));
            kit::with_alpha(c, p, |c| kit::scaled(c, kit::lerp(1.06, 1.0, p), MN, DN, |c| draw_beat(c, a, r)));
        }
        _ => {
            let local = if changed {
                r
            } else if prev.is_some() {
                s - beats[run_start(&beats, i)].start
            } else {
                r
            };
            draw_beat(c, a, local);
        }
    }
    let g = scene_of(a);
    let astro = a.has_tag("astro");
    if (f.text("mascot") != "off" && g != "surface" && g != "astronaut") || astro {
        let pose = if !astro {
            "float"
        } else if g == "impact" || a.a.contains("gone") {
            "shock"
        } else {
            "point"
        };
        astronaut(c, f, if astro { 820.0 } else { 900.0 }, if astro { 1120.0 } else { 1160.0 }, if astro { 0.72 } else { 0.42 }, s, pose, r);
    }
    if g != "title" {
        kit::line_captions(c, f, a, r, CAPTION_Y, &hi);
    }
    c.restore();
    kit::post_effects(c, a, r);
    f.set_light(false);
}
