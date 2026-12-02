//! `slides` scene — Slides: text / image / screen / photo / end slides, one per beat
//! (port of `eue` and its helpers `Jhe`, `Qhe`, `im`, `$g`, `m3`, `g3`, `iI`, ...).

use std::sync::Arc;

use tiny_skia::Pixmap;

use super::kit::{self, family, Beat, Frame};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset, H, W};

pub struct Slides;

const VR: f32 = 90.0; // vr
const DW: f32 = 990.0; // dW
const OI: f32 = DW - VR; // Oi
const HO: f32 = 300.0; // ho
const VU: f32 = 1500.0; // vu
const NM: f32 = 1548.0; // nM

impl Preset for Slides {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "slides" }
    fn name(&self) -> &'static str { "Slides" }
    fn about(&self) -> &'static str { "A carousel of clean text, picture and photo slides, one idea per slide." }

    fn fields(&self) -> Vec<FieldDef> {
        vec![
        FieldDef::lines("beats", r##"Slides"##, r##"3 | 4 Windows settings to turn *off* today | text | WINDOWS 11 | Each one takes ten seconds
3.5 | 1. Startup apps | text | | Open Task Manager / Go to Startup apps / Turn off what you never use
3.5 | 2. Background recording | text | | Settings / Gaming / Captures / Record what happened: off
3.5 | 3. Visual effects | text | | Search "performance" / Adjust the appearance of Windows / Adjust for best performance
3.5 | 4. Pointer precision | text | | Mouse settings / Additional mouse settings / Untick Enhance pointer precision
3 | Save this for your next *fresh install* | end | Save it | One PC tip a day"##, r##"One slide per line: seconds | title | kind | a | b | say | flags. seconds = how long it shows in the video version. *word* = highlight colour. Kinds: text (a = a small caps line above the title, like "STEP 1" or the topic; b = the text under it; " / " between parts makes a list) · image (a = a picture file; b = the text under it) · screen (one frame of the screen recording in the video field: a = its second; b = the text under it). A picture or a frame can show only a part of itself, so the panel that matters reads on a phone: after the file or the second, "@0.7,0.3 x2" = 2x around that point, or "@0.05,0.2,0.4,0.7" = that area (x,y of its top-left corner, then its width and height), all as fractions of the frame · photo (the TikTok photo-slideshow look: a = a picture file that fills the whole slide, the title written on it the way TikTok's own text looks, b = a smaller line under it; flags: pos=30 puts the text 30% down the slide (default 50), style=outline / shadow / plain / box for this slide, and to make the picture your own: "@..." crop, flip (mirrored), bw, warm, cool, grain, dim=0.3 (darker, 0-0.8), blur=8) · end (the closing slide: a = a button-like word such as "Save it", b = a line under it; the logo shows above when the reel has one). The first slide is the cover: its title is drawn biggest and is what people see in the feed, so it carries the hook. Flag over = the picture fills the whole slide with the text on top (image and screen slides). Keep each slide to one idea: a title of 2-8 words and at most 3 short lines. say = what the voice reads on that slide when voice-over is on (default: the title). Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now."##),
        FieldDef::select("look", r##"Look"##, r##"dark"##, &["dark", "light", "color"]).with_help(r##"dark = white text on near-black with the accent glow; light = dark text on off-white; color = white text on the accent colour."##),
        FieldDef::select("font", r##"Lettering"##, r##"bold"##, &["bold", "brand"]).with_help(r##"bold = a heavy round sans, the way text reads on TikTok and Instagram; brand = the squarer brand face."##),
        FieldDef::select("align", r##"Text"##, r##"left"##, &["left", "center"]),
        FieldDef::select("text_style", r##"Text on photos"##, r##"outline"##, &["outline", "shadow", "plain", "box"]).with_help(r##"How the words sit on photo slides, like TikTok's own text: outline = a dark edge around each letter; shadow = a soft shadow; plain = nothing; box = each line on a solid label."##),
        FieldDef::text("text_color", r##"Photo text colour"##, r##"#FFFFFF"##).with_help(r##"The colour of the words on photo slides (hex). With box it is the label's colour."##),
        FieldDef::select("text_size", r##"Photo text size"##, r##"medium"##, &["small", "medium", "large"]),
        FieldDef::text("footer", r##"Footer"##, r##""##).with_help(r##"A small line at the bottom of every slide: the account's handle ("@name"), so a slide that gets sent around still says whose it is."##),
        FieldDef::toggle("counter", r##"Slide numbers"##, true).with_help(r##""2/6" in the bottom corner."##),
        FieldDef::text("video", r##"Screen recording"##, r##""##).with_help(r##"The recording screen slides take their frame from (record_screen makes one; the user's brand profile names a tool's bundled one)."##),
        FieldDef::number("gap", r##"Pause after a line (s)"##, 0.35, 0.0, 1.5, 0.05),
        FieldDef::toggle("voiceover", r##"Voice-over"##, false).with_help(r##"On-device AI voice (Kokoro). Generated on preview and render."##),
        FieldDef::select("voice", r##"Voice"##, r##"am_michael"##, &["am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella", "af_nicole", "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy", "bm_george", "bm_daniel", "bm_lewis", "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily"]).with_help(r##"One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then."##),
        FieldDef::text("voice_standin", r##"Fallback voice"##, r##""##).with_help(r##"The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael)."##),
        FieldDef::text("voice_free", r##"Rendered with the free voice"##, r##""##).with_help(r##"Set by the hub when a render could not buy the ElevenLabs lines and used the free voice."##),
        FieldDef::number("voice_speed", r##"Voice speed"##, 1.2, 0.7, 1.5, 0.05),
        FieldDef::number("voice_pitch", r##"Voice pitch"##, 0.0, -3.0, 3.0, 0.25).with_help(r##"Semitones: below 0 is deeper, above 0 is higher."##),
        FieldDef::number("voice_warmth", r##"Voice warmth"##, 0.0, -6.0, 6.0, 0.5).with_help(r##"More or less low end, in dB."##),
        FieldDef::number("voice_clarity", r##"Voice clarity"##, 0.0, -6.0, 6.0, 0.5).with_help(r##"More or less high end, in dB."##),
        FieldDef::select("voice_blend", r##"Blend with"##, r##"none"##, &["none", "am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella", "af_nicole", "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy", "bm_george", "bm_daniel", "bm_lewis", "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily"]).with_help(r##"A second voice mixed into the first (still one voice for the whole reel)."##),
        FieldDef::number("voice_blend_amount", r##"Blend amount"##, 0.0, 0.0, 0.9, 0.05).with_help(r##"Share of the second voice: 0.3 = 30%."##),
        FieldDef::number("voice_volume", r##"Voice volume"##, 1.0, 0.0, 1.5, 0.05),
        FieldDef::toggle("sfx", r##"Sound effects"##, true).with_help(r##"Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice."##),
        FieldDef::number("sfx_volume", r##"Effects volume"##, 0.4, 0.0, 1.0, 0.05),
        FieldDef::select("ambience", r##"Place sound"##, r##"auto"##, &["auto", "off"]).with_help(r##"auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects."##),
        FieldDef::select("bed", r##"Background music"##, r##"lofi"##, &["none", "lofi", "ambient", "pulse", "phonk", "goofy", "creepy"]).with_help(r##"Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel."##),
        FieldDef::number("bed_volume", r##"Music level"##, 0.5, 0.0, 1.0, 0.05).with_help(r##"Level in the gaps between lines; it drops to about 40% of this while someone talks."##),
        FieldDef::long("vo_cache", r##"Voice cache"##, r##""##),
        FieldDef::number("wps", r##"Reading speed (words/s)"##, 3.4, 1.5, 8.0, 0.1),
        FieldDef::select("motion", r##"Motion"##, r##"calm"##, &["calm", "kinetic"]),
        FieldDef::toggle("loop", r##"Loop"##, true).with_help(r##"The video version replays from the cover (no end card: the closing slide is the end)."##),
        FieldDef::select("accent", r##"Accent"##, r##"acme"##, &["brand", "green", "gold", "cyan", "red"]).with_help(r##"Highlight colour. brand = the brand gradient; green reads as "trading"."##),
        FieldDef::text("logo", r##"Logo"##, r##""##).with_help(r##"Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo."##),
        FieldDef::text("cta", r##"End card title"##, r##""##),
        FieldDef::text("cta_sub", r##"End card line"##, r##"link in bio"##),
        FieldDef::number("cta_seconds", r##"End card seconds"##, 0.0, 0.0, 6.0, 0.1).with_help(r##"0 = no end card"##),
        FieldDef::text("disclaimer", r##"Footer disclaimer"##, r##""##).with_help(r##"Small print on every frame, e.g. "Not financial advice.""##),
        FieldDef::text("music", r##"Music"##, r##""##).with_help(r##"Optional audio file, trimmed to the reel and faded out."##),
        FieldDef::number("music_volume", r##"Music volume"##, 0.8, 0.0, 1.0, 0.05),
        ]
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("slides") }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("slides", ctx.fields).total }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        if !kit::field_is_true(ctx.fields, "voiceover") {
            return Vec::new();
        }
        kit::beats(ctx.fields)
            .into_iter()
            .filter(|b| !b.say.trim().is_empty())
            .map(|b| Narration { at: b.start + b.vo_start, text: b.say.clone() })
            .collect()
    }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "slides", &assets, |c, f| draw_slides(c, f, transparent));
    }
}

/// `eue`.
fn draw_slides(c: &mut Canvas, f: &Frame, transparent: bool) {
    let beats = f.beats();
    if beats.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let (i, r) = kit::beat_at(&beats, s).unwrap();
    let a = &beats[i];
    let cam = kit::camera(a, r, kit::Rect::FRAME);
    c.save();
    if kit::camera_moved(&cam) {
        kit::apply_camera(c, &cam, kit::Rect::FRAME);
    }
    slide(c, f, &beats, i, r, transparent);
    c.restore();
    kit::post_effects(c, a, r);
}

/// `fillText(s, x, y, maxW)`: squeeze horizontally when wider than `max`.
fn fill_text_max(c: &mut Canvas, s: &str, x: f32, y: f32, max: f32) {
    let w = c.measure_text(s);
    if w <= max || w <= 0.0 {
        c.fill_text(s, x, y);
    } else {
        c.save();
        c.translate(x, y);
        c.scale(max / w, 1.0);
        c.fill_text(s, 0.0, 0.0);
        c.restore();
    }
}

struct Palette {
    text: &'static str,
    sub: &'static str,
    hi: String,
    edge: &'static str,
    on_hi: &'static str,
    light: bool,
}

/// `Vhe` (its `card` colour is unused by the scene).
fn palette(f: &Frame, over: bool) -> Palette {
    let look = f.text("look");
    if over {
        Palette { text: "#FFFFFF", sub: "rgba(255,255,255,0.92)", hi: "#FDE047".into(), edge: "rgba(255,255,255,0.25)", on_hi: "#111114", light: false }
    } else if look == "light" {
        Palette { text: "#111114", sub: "rgba(17,17,20,0.72)", hi: f.accent[0].into(), edge: "rgba(0,0,0,0.12)", on_hi: "#FFFFFF", light: true }
    } else if look == "color" {
        Palette { text: "#FFFFFF", sub: "rgba(255,255,255,0.9)", hi: "#FDE047".into(), edge: "rgba(255,255,255,0.28)", on_hi: "#111114", light: false }
    } else {
        Palette { text: "#FFFFFF", sub: "rgba(255,255,255,0.78)", hi: f.accent[1].into(), edge: "rgba(255,255,255,0.16)", on_hi: "#FFFFFF", light: false }
    }
}

/// `Ghe`: light / colour backgrounds (dark keeps the app background).
fn background(c: &mut Canvas, f: &Frame) {
    let look = f.text("look");
    if look == "light" {
        c.set_fill_style("#F4F2EC");
        c.fill_rect(0.0, 0.0, W, H);
        let a = kit::rgba(f.accent[1], 0.16);
        let b = kit::rgba(f.accent[1], 0.0);
        c.set_fill_style(crate::canvas::radial_gradient(W * 0.95, H * 0.16, 0.0, W * 0.95, H * 0.16, 900.0, &[(0.0, &a), (1.0, &b)]));
        c.fill_rect(0.0, 0.0, W, H);
    } else if look == "color" {
        c.set_fill_style(kit::gradient(0.0, 200.0, W, H - 200.0, &f.accent));
        c.fill_rect(0.0, 0.0, W, H);
        c.set_fill_style(crate::canvas::radial_gradient(W * 0.1, H * 0.85, 0.0, W * 0.1, H * 0.85, 1100.0, &[(0.0, "rgba(0,0,0,0.3)"), (1.0, "rgba(0,0,0,0)")]));
        c.fill_rect(0.0, 0.0, W, H);
    }
}

#[derive(Clone)]
struct Word {
    s: String,
    hi: bool,
}

/// `qhe`: words, with `*...*` spans marked.
fn star_words(text: &str) -> Vec<Word> {
    let mut out = Vec::new();
    let mut hi = false;
    for part in text.split('*') {
        for w in part.split_whitespace() {
            out.push(Word { s: w.to_string(), hi });
        }
        hi = !hi;
    }
    out
}

struct FitOpts {
    max_w: f32,
    max_h: f32,
    max: f32,
    min: f32,
    max_lines: Option<usize>,
    weight: u16,
    family: &'static str,
    lh: f32,
}

struct Fitted {
    size: f32,
    lh: f32,
    lines: Vec<Vec<Word>>,
    widths: Vec<f32>,
    h: f32,
    weight: u16,
    family: &'static str,
}

/// `im`: greedy word wrap, shrinking by 6% until it fits.
fn fit(c: &mut Canvas, text: &str, o: &FitOpts) -> Option<Fitted> {
    let words = star_words(text);
    if words.is_empty() {
        return None;
    }
    let mut i = o.max;
    loop {
        kit::set_font(c, i, o.weight, o.family);
        let space = c.measure_text(" ");
        let mut lines: Vec<Vec<Word>> = vec![vec![]];
        let mut widths = vec![0.0f32];
        for w in &words {
            let u = c.measure_text(&w.s);
            let f = lines.len() - 1;
            let p = widths[f] + if lines[f].is_empty() { 0.0 } else { space } + u;
            if !lines[f].is_empty() && p > o.max_w {
                lines.push(vec![w.clone()]);
                widths.push(u);
            } else {
                lines[f].push(w.clone());
                widths[f] = p;
            }
        }
        let lh = i * o.lh;
        let ok = lines.len() as f32 * lh <= o.max_h && o.max_lines.map_or(true, |m| lines.len() <= m) && widths.iter().all(|w| *w <= o.max_w);
        if ok || i <= o.min {
            let h = lines.len() as f32 * lh;
            return Some(Fitted { size: i, lh, lines, widths, h, weight: o.weight, family: o.family });
        }
        i = o.min.max((i * 0.94).floor());
    }
}

/// `$g`: draw fitted lines, highlighted words in `hi`.
#[allow(clippy::too_many_arguments)]
fn draw_fitted(c: &mut Canvas, t: &Fitted, x: f32, top: f32, w: f32, center: bool, fill: &str, hi: &str) {
    kit::set_font(c, t.size, t.weight, t.family);
    c.set_text_align_str("left");
    c.set_text_baseline_str("alphabetic");
    let space = c.measure_text(" ");
    for (h, line) in t.lines.iter().enumerate() {
        let mut u = if center { x + (w - t.widths[h]) / 2.0 } else { x };
        let y = top + t.lh * (h as f32 + 0.8);
        for p in line {
            c.set_fill_style(if p.hi { hi } else { fill });
            c.fill_text(&p.s, u, y);
            u += c.measure_text(&p.s) + space;
        }
    }
}

struct Body {
    items: Vec<Fitted>,
    list: bool,
    gap: f32,
    h: f32,
}

/// `m3`: the text under the title; " / " makes a bullet list.
fn fit_body(c: &mut Canvas, text: &str, max_h: f32, max: f32, min: f32, fam: &'static str) -> Option<Body> {
    let parts = split_slash(text);
    if parts.is_empty() {
        return None;
    }
    let list = parts.len() > 1;
    let mut a = max;
    loop {
        let items: Vec<Fitted> = parts
            .iter()
            .filter_map(|p| {
                fit(c, p, &FitOpts { max_w: OI - if list { 52.0 } else { 0.0 }, max_h: 4000.0, max: a, min: a, max_lines: None, weight: 600, family: fam, lh: 1.28 })
            })
            .collect();
        let gap = if list { a * 0.5 } else { 0.0 };
        let h = items.iter().map(|i| i.h).sum::<f32>() + gap * (items.len() as f32 - 1.0);
        if h <= max_h || a <= min {
            return Some(Body { items, list, gap, h });
        }
        a = min.max((a * 0.94).floor());
    }
}

/// `split(/\s+\/\s+/)`, trimmed, empties dropped.
fn split_slash(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for w in text.split_whitespace() {
        if w == "/" {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `g3`.
fn draw_body(c: &mut Canvas, t: &Body, top: f32, center: bool, pal: &Palette) {
    let mut a = top;
    let r = if t.list { t.items.iter().flat_map(|l| l.widths.iter().copied()).fold(f32::MIN, f32::max) + 52.0 } else { 0.0 };
    let o = if t.list && center { VR + ((OI - r) / 2.0).max(0.0) } else { VR };
    for l in &t.items {
        if t.list {
            c.set_fill_style(pal.hi.as_str());
            c.begin_path();
            c.arc(o + 12.0, a + l.lh * 0.5, l.size * 0.17, 0.0, std::f32::consts::TAU, false);
            c.fill();
            draw_fitted(c, l, o + 52.0, a, OI - 52.0, false, pal.sub, &pal.hi);
        } else {
            draw_fitted(c, l, VR, a, OI, center, pal.sub, &pal.hi);
        }
        a += l.h + t.gap;
    }
}

/// `sM`: a source rect of a picture.
struct Src {
    img: Arc<Pixmap>,
    sx: f32,
    sy: f32,
    sw: f32,
    sh: f32,
}

fn src(img: Arc<Pixmap>, area: kit::Area) -> Src {
    let (w, h) = (img.width() as f32, img.height() as f32);
    Src { sx: area.x * w, sy: area.y * h, sw: (area.w * w).max(2.0), sh: (area.h * h).max(2.0), img }
}

enum Media {
    None,
    Missing,
    Pic(Src),
}

/// `Khe`.
fn media(b: &Beat) -> Media {
    match b.visual.as_str() {
        "image" => {
            let (path, area) = kit::parse_image_ref(&b.a);
            match kit::load_image(&path) {
                Some(img) => Media::Pic(src(img, area)),
                None => Media::Missing,
            }
        }
        // NOTE: the frame has no decoded screen-recording frame, so screen slides
        // draw the placeholder card the JS showed while the video was loading.
        "screen" => Media::Missing,
        _ => Media::None,
    }
}

/// `hW`: a dark placeholder card.
fn placeholder_card(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, label: &str) {
    kit::round_rect_path(c, x, y, w, h, 28.0);
    c.set_fill_style("#16161C");
    c.fill();
    kit::set_font(c, 34.0, 600, family::MONO);
    c.set_fill_style("rgba(255,255,255,0.4)");
    c.set_text_align_str("center");
    c.fill_text(label, x + w / 2.0, y + h / 2.0);
}

/// `Yhe`: the picture fills the slide (layout `over`).
fn full_bleed(c: &mut Canvas, m: &Media, local: f32, dur: f32) {
    c.set_fill_style("#0B0B10");
    c.fill_rect(0.0, 0.0, W, H);
    if let Media::Pic(s) = m {
        let a = (W / s.sw).max(H / s.sh) * (1.0 + (local / dur.max(1.0)).min(1.0) * 0.04);
        let (r, o) = (s.sw * a, s.sh * a);
        c.draw_image_sub(&s.img, s.sx, s.sy, s.sw, s.sh, (W - r) / 2.0, (H - o) / 2.0, r, o);
    }
    c.set_fill_style("rgba(0,0,0,0.4)");
    c.fill_rect(0.0, 0.0, W, H);
    c.set_fill_style(crate::canvas::linear_gradient(0.0, 0.0, 0.0, H, &[(0.0, "rgba(0,0,0,0.35)"), (0.5, "rgba(0,0,0,0.05)"), (1.0, "rgba(0,0,0,0.5)")]));
    c.fill_rect(0.0, 0.0, W, H);
}

/// `/^#?([0-9a-f]{6}|[0-9a-f]{3})$/i` → the hex digits.
fn hex_ok(s: &str) -> Option<String> {
    let s = s.trim();
    let t = s.strip_prefix('#').unwrap_or(s);
    ((t.len() == 6 || t.len() == 3) && t.chars().all(|c| c.is_ascii_hexdigit())).then(|| t.to_string())
}

/// `sI`: a light colour (or not a colour at all).
fn is_light_color(s: &str) -> bool {
    let Some(h) = hex_ok(s) else { return true };
    let h: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h };
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32;
    p(0) * 0.299 + p(2) * 0.587 + p(4) * 0.114 > 150.0
}

/// `Xhe`: film grain (overlay, 14%) from the JS LCG noise tile.
fn grain(c: &mut Canvas) {
    static TILE: std::sync::OnceLock<Pixmap> = std::sync::OnceLock::new();
    let tile = TILE.get_or_init(|| {
        let mut p = Pixmap::new(256, 256).unwrap();
        let mut s: i64 = 1234567;
        for px in p.data_mut().chunks_exact_mut(4) {
            s = (s.wrapping_mul(1103515245).wrapping_add(12345)) & 2147483647;
            let a = ((s >> 16) & 255) as u8;
            px.copy_from_slice(&[a, a, a, 255]);
        }
        p
    });
    c.save();
    c.set_global_alpha(0.14);
    c.set_composite("overlay");
    c.set_fill_style(crate::canvas::pattern(tile));
    c.fill_rect(0.0, 0.0, W, H);
    c.restore();
}

/// `iI`: TikTok-style text on a photo.
fn photo_text(c: &mut Canvas, t: &Fitted, top: f32, style: &str, color: &str, hi: &str) {
    kit::set_font(c, t.size, t.weight, t.family);
    c.set_text_align_str("left");
    c.set_text_baseline_str("alphabetic");
    c.set_line_join("round");
    let space = c.measure_text(" ");
    let edge = if is_light_color(color) { "#000000" } else { "#FFFFFF" };
    for (ci, line) in t.lines.iter().enumerate() {
        let h = (W - t.widths[ci]) / 2.0;
        let u = top + t.lh * (ci as f32 + 0.8);
        if style == "box" {
            let p = t.size * 0.34;
            kit::round_rect_path(c, h - p, top + t.lh * ci as f32 + t.lh * 0.02, t.widths[ci] + p * 2.0, t.lh * 0.98, t.size * 0.22);
            c.set_fill_style(color);
            c.fill();
        }
        let mut m = h;
        let xs: Vec<f32> = line
            .iter()
            .map(|g| {
                let x = m;
                m += c.measure_text(&g.s) + space;
                x
            })
            .collect();
        if style == "outline" {
            c.set_stroke_style(edge);
            c.set_line_width(t.size * 0.17);
            for (g, x) in line.iter().zip(&xs) {
                c.stroke_text(&g.s, *x, u);
            }
        }
        c.save();
        if style == "shadow" {
            c.set_shadow_color(if is_light_color(color) { "rgba(0,0,0,0.85)" } else { "rgba(255,255,255,0.8)" });
            c.set_shadow_blur(t.size * 0.22);
            c.set_shadow_offset(0.0, t.size * 0.04);
        }
        for _ in 0..(if style == "shadow" { 2 } else { 1 }) {
            for (g, x) in line.iter().zip(&xs) {
                let fill = if style == "box" {
                    if g.hi { hi } else { edge }
                } else if g.hi {
                    hi
                } else {
                    color
                };
                c.set_fill_style(fill);
                c.fill_text(&g.s, *x, u);
            }
        }
        c.restore();
    }
}

/// JS `Number(v) || 0` for a flag value.
fn flag_num(v: &str) -> f32 {
    let v = v.trim();
    if v.is_empty() { 0.0 } else { v.parse::<f32>().ok().filter(|x| x.is_finite()).unwrap_or(0.0) }
}

/// `Qhe`: a photo slide.
fn photo_slide(c: &mut Canvas, f: &Frame, n: &Beat, cover: bool, local: f32) {
    let tag = |k: &str| n.tag_value(k).map(str::to_string);
    let has = |k: &str| n.has_tag(k);
    let style = tag("style").unwrap_or_else(|| {
        let s = f.text("text_style");
        if s.is_empty() { "outline".into() } else { s }
    });
    let color = hex_ok(&f.text("text_color")).map_or("#FFFFFF".to_string(), |h| format!("#{h}"));
    let blur = tag("blur").map_or(0.0, |v| flag_num(&v)).clamp(0.0, 40.0);
    let dim = tag("dim").map_or(0.1, |v| flag_num(&v)).clamp(0.0, 0.8);
    f.set_light(false);
    c.set_fill_style("#0B0B10");
    c.fill_rect(0.0, 0.0, W, H);
    let (path, area) = kit::parse_image_ref(&n.a);
    let pic = if n.a.is_empty() { None } else { kit::load_image(&path) };
    if let Some(img) = pic {
        let s = src(img, area);
        let a = (W / s.sw).max(H / s.sh) * (1.0 + (local / n.dur.max(1.0)).min(1.0) * 0.04) * if blur > 0.0 { 1.08 } else { 1.0 };
        c.save();
        c.translate(W / 2.0, H / 2.0);
        if has("flip") {
            c.scale(-1.0, 1.0);
        }
        let mut filt = Vec::new();
        if has("bw") {
            filt.push("grayscale(1) contrast(1.08)".to_string());
        }
        if blur > 0.0 {
            filt.push(format!("blur({}px)", kit::js_num(blur)));
        }
        if !filt.is_empty() {
            c.set_filter(&filt.join(" "));
        }
        c.draw_image_sub(&s.img, s.sx, s.sy, s.sw, s.sh, -s.sw * a / 2.0, -s.sh * a / 2.0, s.sw * a, s.sh * a);
        c.restore();
        for (k, col) in [("warm", "rgba(255,150,60,0.22)"), ("cool", "rgba(60,125,255,0.22)")] {
            if has(k) {
                c.save();
                c.set_composite("soft-light");
                c.set_fill_style(col);
                c.fill_rect(0.0, 0.0, W, H);
                c.restore();
            }
        }
        if has("grain") {
            grain(c);
        }
    } else {
        placeholder_card(c, VR, HO, OI, VU - HO, if n.a.is_empty() { "picture goes here" } else { "loading picture…" });
    }
    if dim > 0.0 {
        c.set_fill_style(format!("rgba(0,0,0,{})", kit::js_num(dim)));
        c.fill_rect(0.0, 0.0, W, H);
    }
    let m = match f.text("text_size").as_str() {
        "small" => 58.0,
        "large" => 86.0,
        _ => 70.0,
    };
    let boxy = style == "box";
    let g = fit(c, &n.headline, &FitOpts {
        max_w: 880.0,
        max_h: 620.0,
        max: if cover { kit::js_round(m * 1.12) } else { m },
        min: kit::js_round(m * 0.62),
        max_lines: None,
        weight: 700,
        family: family::MEME,
        lh: if boxy { 1.42 } else { 1.22 },
    });
    let w: Vec<Fitted> = split_slash(&n.b)
        .iter()
        .filter_map(|t| {
            fit(c, t, &FitOpts {
                max_w: 880.0,
                max_h: 400.0,
                max: kit::js_round(m * 0.72),
                min: kit::js_round(m * 0.5),
                max_lines: None,
                weight: 600,
                family: family::MEME,
                lh: if boxy { 1.42 } else { 1.25 },
            })
        })
        .collect();
    let y = m * 0.45;
    let b = g.as_ref().map_or(0.0, |g| g.h) + w.iter().map(|a| y * 0.6 + a.h).sum::<f32>() + if g.is_some() && !w.is_empty() { y * 0.4 } else { 0.0 };
    let pos = tag("pos").map_or(50.0, |v| {
        let x = flag_num(&v);
        if x == 0.0 { 50.0 } else { x }
    });
    let v = pos.clamp(5.0, 95.0) / 100.0;
    let mut x = (VU - b).min(HO.max(HO + (VU - HO) * v - b / 2.0));
    let hi = if boxy { f.accent[0] } else { "#FDE047" };
    let alpha = if cover { 1.0 } else { kit::ease_out(kit::progress(local, 0.0, 0.25)) };
    kit::with_alpha(c, alpha, |c| {
        if let Some(g) = &g {
            photo_text(c, g, x, &style, &color, hi);
            x += g.h + if w.is_empty() { 0.0 } else { y * 0.4 };
        }
        for t in &w {
            x += y * 0.6;
            photo_text(c, t, x, &style, &color, hi);
            x += t.h;
        }
    });
    let foot = footer_text(f);
    if !foot.is_empty() {
        c.save();
        kit::set_font(c, 26.0, 600, family::MEME);
        c.set_text_align_str("center");
        c.set_text_baseline_str("alphabetic");
        c.set_shadow_color("rgba(0,0,0,0.8)");
        c.set_shadow_blur(10.0);
        c.set_fill_style("rgba(255,255,255,0.85)");
        fill_text_max(c, &foot, W / 2.0, NM, OI);
        c.restore();
    }
}

fn footer_text(f: &Frame) -> String {
    [f.text("footer").trim().to_string(), f.text("disclaimer").trim().to_string()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

/// `Zhe`: footer and slide counter.
fn footer(c: &mut Canvas, f: &Frame, idx: usize, count: usize, pal: &Palette) {
    let r = footer_text(f);
    kit::set_font(c, 26.0, 500, family::MONO);
    c.set_text_baseline_str("alphabetic");
    kit::with_alpha(c, 0.75, |c| {
        c.set_fill_style(pal.sub);
        if !r.is_empty() {
            c.set_text_align_str("left");
            fill_text_max(c, &r, VR, NM, OI - 120.0);
        }
        if f.is_true("counter") && count > 1 {
            c.set_text_align_str("right");
            c.fill_text(&format!("{}/{}", idx + 1, count), DW, NM);
        }
    });
}

/// `w` in `Jhe`: a soft shadow under text on a full-bleed picture.
fn shadowed(c: &mut Canvas, over: bool, draw: impl FnOnce(&mut Canvas)) {
    if !over {
        return draw(c);
    }
    c.save();
    c.set_shadow_color("rgba(0,0,0,0.55)");
    c.set_shadow_blur(22.0);
    c.set_shadow_offset(0.0, 3.0);
    draw(c);
    c.restore();
}

/// `Jhe`: one slide.
fn slide(c: &mut Canvas, f: &Frame, beats: &[Beat], idx: usize, local: f32, transparent: bool) {
    let a = &beats[idx];
    let cover = idx == 0;
    if a.visual == "photo" {
        photo_slide(c, f, a, cover, local);
        return;
    }
    let l = media(a);
    let over = !matches!(l, Media::None) && a.layout == "over";
    let pal = palette(f, over);
    let center = f.text("align") == "center";
    let bold = f.text("font") != "brand";
    let fam = if bold { family::MEME } else { family::SANS };
    let weight = if bold { 800 } else { 700 };
    f.set_light(pal.light);
    if over {
        full_bleed(c, &l, local, a.dur);
    } else if !transparent {
        background(c, f);
    }
    let g = if cover { 1.0 } else { kit::ease_out(kit::progress(local, 0.0, 0.3)) };
    kit::with_alpha(c, g, |c| {
        c.save();
        c.translate(kit::lerp(70.0, 0.0, g), 0.0);
        if a.visual == "end" {
            let y = if f.logo().is_some() { 170.0 } else { 0.0 };
            let b = fit(c, &a.headline, &FitOpts { max_w: OI, max_h: 460.0, max: 108.0, min: 54.0, max_lines: Some(4), weight, family: fam, lh: 1.1 });
            let v = a.a.replace('*', "").trim().to_string();
            let x = fit_body(c, &a.b, 200.0, 46.0, 32.0, fam);
            let k = if v.is_empty() { 0.0 } else { 104.0 };
            let s = (if y > 0.0 { y + 56.0 } else { 0.0 })
                + b.as_ref().map_or(0.0, |b| b.h)
                + if v.is_empty() { 0.0 } else { 56.0 + k }
                + x.as_ref().map_or(0.0, |x| 44.0 + x.h);
            let mut t = HO + ((VU - HO - s) / 2.0).max(0.0);
            if y > 0.0 {
                kit::logo(c, f, if center { W / 2.0 } else { VR + y / 2.0 }, t + y / 2.0, y);
                t += y + 56.0;
            }
            if let Some(b) = &b {
                shadowed(c, over, |c| draw_fitted(c, b, VR, t, OI, center, pal.text, &pal.hi));
                t += b.h;
            }
            if !v.is_empty() {
                t += 56.0;
                kit::set_font(c, 46.0, 800, fam);
                let bw = OI.min(c.measure_text(&v) + 110.0);
                let m = if center { (W - bw) / 2.0 } else { VR };
                kit::round_rect_path(c, m, t, bw, k, k / 2.0);
                c.set_fill_style(pal.hi.as_str());
                c.fill();
                c.set_fill_style(pal.on_hi);
                c.set_text_align_str("center");
                c.set_text_baseline_str("middle");
                fill_text_max(c, &v, m + bw / 2.0, t + k / 2.0 + 3.0, bw - 60.0);
                c.set_text_baseline_str("alphabetic");
                t += k;
            }
            if let Some(x) = &x {
                shadowed(c, over, |c| draw_body(c, x, t + 44.0, center, &pal));
            }
        } else if !matches!(l, Media::None) && !over {
            let y = fit(c, &a.headline, &FitOpts { max_w: OI, max_h: 280.0, max: if cover { 96.0 } else { 84.0 }, min: 46.0, max_lines: Some(3), weight, family: fam, lh: 1.1 });
            let b = fit_body(c, &a.b, 300.0, 46.0, 32.0, fam);
            let v = 48.0;
            let x = VU - HO - y.as_ref().map_or(0.0, |y| y.h + v) - b.as_ref().map_or(0.0, |b| b.h + v);
            let k = match &l {
                Media::Pic(s) => s.sh / s.sw,
                _ => 9.0 / 16.0,
            };
            let s = 120.0f32.max(x.min(OI * k));
            let tw = OI.min(s / k);
            let total = y.as_ref().map_or(0.0, |y| y.h + v) + s + b.as_ref().map_or(0.0, |b| b.h + v);
            let mut m = HO + ((VU - HO - total) / 2.0).max(0.0);
            if let Some(y) = &y {
                draw_fitted(c, y, VR, m, OI, center, pal.text, &pal.hi);
                m += y.h + v;
            }
            let cx = VR + (OI - tw) / 2.0;
            match &l {
                Media::Pic(src) => {
                    c.save();
                    c.set_shadow_color("rgba(0,0,0,0.35)");
                    c.set_shadow_blur(40.0);
                    c.set_shadow_offset(0.0, 14.0);
                    kit::round_rect_path(c, cx, m, tw, s, 28.0);
                    c.set_fill_style("#000");
                    c.fill();
                    c.restore();
                    c.save();
                    kit::round_rect_path(c, cx, m, tw, s, 28.0);
                    c.clip();
                    c.draw_image_sub(&src.img, src.sx, src.sy, src.sw, src.sh, cx, m, tw, s);
                    c.restore();
                    kit::round_rect_path(c, cx, m, tw, s, 28.0);
                    c.set_stroke_style(pal.edge);
                    c.set_line_width(3.0);
                    c.stroke();
                }
                _ => {
                    let label = if a.visual == "screen" {
                        if f.text("video").is_empty() { "screen recording goes here" } else { "loading video…" }
                    } else if a.a.is_empty() {
                        "picture goes here"
                    } else {
                        "loading picture…"
                    };
                    placeholder_card(c, cx, m, tw, s, label);
                }
            }
            m += s + v;
            if let Some(b) = &b {
                draw_body(c, b, m, center, &pal);
            }
        } else {
            let y = if a.visual == "text" { a.a.replace('*', "").trim().to_uppercase() } else { String::new() };
            let b = if cover {
                fit(c, &a.headline, &FitOpts { max_w: OI, max_h: 660.0, max: 150.0, min: 64.0, max_lines: Some(5), weight, family: fam, lh: 1.06 })
            } else {
                fit(c, &a.headline, &FitOpts { max_w: OI, max_h: 440.0, max: 104.0, min: 54.0, max_lines: Some(4), weight, family: fam, lh: 1.08 })
            };
            let v = fit_body(c, &a.b, if cover { 240.0 } else { 520.0 }, if cover { 50.0 } else { 56.0 }, 34.0, fam);
            let x = if y.is_empty() { 0.0 } else { 44.0 };
            let k = if cover && b.is_some() { 12.0 } else { 0.0 };
            let s = (if y.is_empty() { 0.0 } else { x + 30.0 })
                + b.as_ref().map_or(0.0, |b| b.h)
                + if k > 0.0 { 40.0 + k } else { 0.0 }
                + v.as_ref().map_or(0.0, |v| (if k > 0.0 { 44.0 } else { 52.0 }) + v.h);
            let mut t = HO + ((VU - HO - s) / 2.0).max(0.0);
            if !y.is_empty() {
                kit::set_font(c, 34.0, 700, if bold { family::MEME } else { family::MONO });
                c.set_letter_spacing(4.0);
                let aw = c.measure_text(&y);
                c.set_fill_style(pal.hi.as_str());
                c.set_text_align_str("left");
                let yy = t + 34.0;
                shadowed(c, over, |c| fill_text_max(c, &y, if center { (W - aw) / 2.0 } else { VR }, yy, OI));
                c.set_letter_spacing(0.0);
                t += x + 30.0;
            }
            if let Some(b) = &b {
                shadowed(c, over, |c| draw_fitted(c, b, VR, t, OI, center, pal.text, &pal.hi));
                t += b.h;
            }
            if k > 0.0 {
                t += 40.0;
                kit::round_rect_path(c, if center { W / 2.0 - 80.0 } else { VR }, t, 160.0, k, k / 2.0);
                c.set_fill_style(pal.hi.as_str());
                c.fill();
                t += k;
            }
            if let Some(v) = &v {
                let top = t + if k > 0.0 { 44.0 } else { 52.0 };
                shadowed(c, over, |c| draw_body(c, v, top, center, &pal));
            }
        }
        c.restore();
    });
    footer(c, f, idx, beats.len(), &pal);
}
