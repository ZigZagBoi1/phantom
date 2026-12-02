//! `stickman` scene — Stickman: hand-drawn ink figures (stick or cartoon) acting
//! out each beat in flat ink places, with props, captions and a pop word
//! (port of `Hhe` and its helpers, deobfuscated.js 87890–92601).

mod figure;
mod props;
mod sets;

use std::f32::consts::PI;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use tiny_skia::Pixmap;

use super::kit::{self, clamp01, ease_in_out, ease_out, ease_out_back, lerp, progress, Beat, Fit, Frame};
use crate::canvas::radial_gradient;
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset, H, W};
use figure::{big_head, draw_figure, h3, j4, kl, kn, mo, ti, wg, Figure, Look, Slot, FLOOR, SEATED};
use props::{beat_props, poses, props_behind, props_front, slots, Stage};
use sets::{draw_set, li, night_sky, set_palette, weather, whip_lines, Set, SetPal};

pub struct Stickman;

impl Preset for Stickman {
    /// The shared builder over this scene's voiced timeline (stick-figure props, knocks, entrances).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::plan_from_beats(ctx, &voiced_beats(ctx.fields), &crate::audio::Style::detect(ctx.fields))
    }
    fn id(&self) -> &'static str { "stickman" }
    fn name(&self) -> &'static str { "Stickman" }
    fn about(&self) -> &'static str { "Hand-drawn ink figures act out each line in simple places, with props, captions and a pop word." }

    fn fields(&self) -> Vec<FieldDef> {
        vec![
        FieldDef::lines("beats", r##"Beats"##, r##"1 | Why does your aim feel like it's on ice? | shock | ?! | desk;monitor | | cam=close
1 | Same hand speed. But move fast, and the cursor flies further. | point | | chart=up
1 | That's Windows' "Enhance pointer precision". Mouse acceleration. | think | | think=why?
1 | Mouse settings, additional mouse settings, pointer options. Untick it. | type | | | | push
1 | Now the same move lands in the same spot. Every time. | cheer | STEADY | | | win
1 | Save this for your next match. | thumbsup"##, r##"One beat per line: seconds | caption | pose | word | props | say | flags. caption = the on-screen text (captions setting) and, by default, what the voice reads (say = something else to read, - = silent). pose = what the figure does: idle, talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh, thumbsup, angry, walk, run, sit, type, phone, sleep, fall (sit, type, sleep and phone bring their chair, desk, laptop or phone; type with a desk and laptop). Two figures (versus): "poseA/poseB", e.g. "think/type"; three: "talk/laugh/shock" (C: props, who=c, cam=c); the labels field names them; one pose = all do it. A third figure reacting in some scenes keeps the frame alive. The pose changes with a quick anticipation and overshoot, the mouth moves while the line is read. word = a big word that pops in above the figure ("FREE", "WHY?", "3 AM"), empty = none. props (; between them, B: = figure B's): desk, laptop, monitor, screen, phone, chart, sign, bubble, think, bulb, question, exclaim, sweat, robot, coffee, clock, zzz, fire, arrow, rule, fact, vote, torch, bottle, bag, key, food, money, tear. =value sets its text: sign=FREE (a sign the figure holds), bubble=text (speech bubble), think=text (thought bubble), arrow=text (an arrow at the figure with a label), chart=up|down|flat (a line chart that draws itself, no numbers). laptop, monitor, phone and screen show the screen recording (video field) from a second: laptop=12.5, screen=4 (screen = a big wall screen the figure points at: use it for real app footage people must read). robot = a little helper robot (for "the AI does it"). rule=text and fact=text = a card at the top instead of the captions ("rule=Never answer the door after dark", "fact=A person can last about 3 days without water"): the survival series' rule card and fact card. vote=option A/option B = the part's last beat, two choices at the top and "Comment A or B" ("vote=Break the door/Wait for help"). set=<place> puts the scene in a place: a real 3D set the flat figures stand in, with ink outlines and small things moving (world field: 3d, or flat for 2D ink lines) (it stays until the next set=; set=none clears it): bedroom, kitchen, office, classroom, hospital, store, street, city, door, forest, park, camp (door = the front of a house, camp = a tent and a campfire). Give every reel places: a new place every few lines keeps it moving, and changing place whips the camera across. weather=<kind> (stays until weather=clear): rain, snow, storm, wind, fog, night (storm flashes lightning on the beat that sets it). enter=left|right = the figure walks in from that side; exit=left|right = it walks out at the end of the line. knock = the door (set=door) shakes three times. crowd = people walk by in the back (street, city, park; leave it off for an empty street). More props: torch (a flashlight with a beam), bottle (water), bag (a backpack), key, food, money, tear (crying). Flags: cam=close (zoom on the speaker) / cam=a / cam=b (zoom on one figure) / cam=wide, push (slow push-in), win or win=a / win=b (that figure lights up in the highlight colour: the payoff), who=b (figure B speaks), day=3 / clock=06:40 / battery=40 (change the survival HUD from this beat on; the hud field turns it on), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now."##),
        FieldDef::text("labels", r##"Figure names"##, r##""##).with_help(r##"Two figures (versus): their names over their heads, "Overthinker;Doer". Empty = one figure, or two without names."##),
        FieldDef::select("figure", r##"Figure"##, r##"cartoon"##, &["cartoon", "stick"]).with_help(r##"cartoon = a big white head with real eyes, a coloured T-shirt, trousers, shoes and round hands (the polished stickman-cartoon look); stick = plain ink lines."##),
        FieldDef::select("world", r##"Places"##, r##"3d"##, &["3d", "flat"]).with_help(r##"3d = every place (set=...) is a real 3D set with ink outlines and moving details, the flat figures acting inside it, the camera always gliding (the 2.5D stickman look); flat = places drawn in 2D ink lines behind the figures."##),
        FieldDef::text("shirts", r##"Shirt colours"##, r##"blue;orange"##).with_help(r##"The cartoon figures' T-shirts, A;B: blue, orange, red, green, yellow, purple, black, white, grey, pink or a #hex colour."##),
        FieldDef::text("gear", r##"Gear"##, r##""##).with_help(r##"What the figures wear, so a channel's figure is its own: "A:headphones;B:cap;B:bun". Choices: cap, headphones, glasses, tie, hair, bun (bun = a hair bun)."##),
        FieldDef::select("bg", r##"Look"##, r##"paper"##, &["paper", "white", "dark", "chalk", "dusk"]).with_help(r##"paper = black ink on warm paper; white = black on white; dark = white figures on black; chalk = chalk on a green board; dusk = dark figures against a sunset sky (the "what if" cartoon look)."##),
        FieldDef::text("hud", r##"Survival HUD"##, r##""##).with_help(r##"A bar at the top with the day, the time and a phone battery: "Day 1;06:40;100%" (empty = none). Beats change it with the flags day=2, clock=07:15, battery=40. For the survival series."##),
        FieldDef::select("highlight", r##"Highlight colour"##, r##"orange"##, &["orange", "yellow", "red", "green", "cyan", "accent"]).with_help(r##"The one colour on screen: the big word, the spoken word in the captions, the winner (win flag), charts and screens. Keep everything else ink."##),
        FieldDef::number("line", r##"Line weight"##, 16.0, 8.0, 28.0, 1.0).with_help(r##"Ink thickness at full size."##),
        FieldDef::select("captions", r##"Captions"##, r##"words"##, &["words", "line", "title", "box", "off"]).with_help(r##"words = 1-3 words at a time popping in as they are said; line = the whole line, the word being said lit up; title = the caption as plain text at the top (wordless versus clips); box = the line in a white box at the top (the relatable-skit look); off = none."##),
        FieldDef::text("video", r##"Screen recording"##, r##""##).with_help(r##"The recording laptop, monitor, phone and screen props show (record_screen or a tool's bundled recording)."##),
        FieldDef::number("gap", r##"Pause between lines (s)"##, 0.08, 0.0, 1.5, 0.02),
        FieldDef::toggle("voiceover", r##"Voice-over"##, true).with_help(r##"On-device AI voice (Kokoro). Generated on preview and render."##),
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
        FieldDef::number("sfx_volume", r##"Effects volume"##, 0.45, 0.0, 1.0, 0.05),
        FieldDef::select("ambience", r##"Place sound"##, r##"auto"##, &["auto", "off"]).with_help(r##"auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects."##),
        FieldDef::select("bed", r##"Background music"##, r##"lofi"##, &["none", "lofi", "ambient", "pulse", "phonk", "goofy", "creepy"]).with_help(r##"Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel."##),
        FieldDef::number("bed_volume", r##"Music level"##, 0.35, 0.0, 1.0, 0.05).with_help(r##"Level in the gaps between lines; it drops to about 40% of this while someone talks."##),
        FieldDef::long("vo_cache", r##"Voice cache"##, r##""##),
        FieldDef::number("wps", r##"Reading speed (words/s)"##, 3.0, 1.5, 8.0, 0.1).with_help(r##"How fast the captions go when there is no voice."##),
        FieldDef::select("motion", r##"Motion"##, r##"calm"##, &["calm", "kinetic"]),
        FieldDef::toggle("loop", r##"Loop back to the opening"##, true).with_help(r##"The last beat runs back into the first (no end card)."##),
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

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("stickman") }

    fn duration(&self, ctx: &FrameCtx) -> f32 { timing(ctx.fields).total }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        if !kit::field_is_true(ctx.fields, "voiceover") {
            return Vec::new();
        }
        voiced_beats(ctx.fields)
            .into_iter()
            .filter(|b| !b.say.trim().is_empty())
            .map(|b| Narration { at: b.start + b.vo_start, text: b.say.clone() })
            .collect()
    }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let mut f = Frame::new(ctx, "stickman", &assets);
        f.timing = timing(ctx.fields);
        let n = f.timing;
        let transparent = ctx.transparent;
        // Same frame driver as `kit::render_frame` (`rw`), with the voiced timing.
        c.save();
        c.clear_rect(0.0, 0.0, W, H);
        if !transparent {
            kit::app_background(c, f.t, &f.accent);
        }
        let o = if n.cta > 0.0 { progress(f.t, n.body, 0.3) } else { 0.0 };
        if o < 1.0 {
            let sf = f.at(f.t.min(n.body + 0.3));
            kit::with_alpha(c, 1.0 - o, |c| kit::scaled(c, lerp(1.0, 0.94, ease_out(o)), W / 2.0, H / 2.0, |c| scene(c, &sf, transparent)));
        }
        if n.cta > 0.0 && f.t >= n.body + 0.2 {
            kit::end_card(c, &f, f.t - n.body - 0.2);
        }
        if let Some(y) = kit::disclaimer_y("stickman") {
            kit::disclaimer(c, &f, y);
        }
        kit::vignette_and_grain(c, &f);
        if let Some(b) = assets.banner.as_deref().filter(|b| b.width() > 0) {
            kit::banner(c, b);
        }
        c.restore();
    }
}

/// The beat timeline with voice lengths. The JS stretched each beat to its cached
/// TTS clip; the renderer has no clips, so the length is estimated from the text.
fn voiced_beats(fields: &std::collections::BTreeMap<String, Value>) -> Vec<Beat> {
    kit::beats_with_voice(fields, &|l| Some(kit::VoiceClip { dur: kit::estimate_say_seconds(l.say, l.speed), words: None }))
}

/// `no("stickman", fields)` with the voiced beats.
fn timing(fields: &std::collections::BTreeMap<String, Value>) -> kit::Timing {
    let body = kit::beats_length(&voiced_beats(fields)).max(1.0);
    if matches!(fields.get("loop"), Some(Value::Bool(true))) {
        return kit::Timing { body, cta: 0.0, total: body };
    }
    let cta = kit::field_num(fields, "cta_seconds", 2.4).max(0.0);
    kit::Timing { body, cta, total: body + cta }
}

/// `tI`: highlight colours.
fn highlight(name: &str) -> &'static str {
    match name {
        "yellow" => "#FFC400",
        "red" => "#FF3B30",
        "green" => "#22C55E",
        "cyan" => "#06B6D4",
        _ => "#FF6B1A",
    }
}

/// `The(t)`: the ink look.
fn look(f: &Frame) -> Look {
    let bg = f.text("bg");
    let hn = f.text("highlight");
    let hi = if hn == "accent" { f.accent[1].to_string() } else { highlight(&hn).to_string() };
    let lw = f.num("line", 16.0).clamp(8.0, 28.0);
    match bg.as_str() {
        "dark" => Look { bg: "#0B0B0E", ink: "#F4F4F2", hi, light: false, lw, text: "#F4F4F2", dusk: false },
        "chalk" => Look { bg: "#21392E", ink: "#F0F0E8", hi, light: false, lw, text: "#F0F0E8", dusk: false },
        "white" => Look { bg: "#FFFFFF", ink: "#111111", hi, light: true, lw, text: "#111111", dusk: false },
        "dusk" => Look { bg: "#E9825F", ink: "#1A1020", hi, light: false, lw, text: "#FFF4E8", dusk: true },
        _ => Look { bg: "#F3EFE6", ink: "#161514", hi, light: true, lw, text: "#161514", dusk: false },
    }
}

/// `pp`: shirt colours.
fn shirt_named(k: &str) -> Option<&'static str> {
    Some(match k {
        "blue" => "#2F6FD6",
        "orange" => "#F28C28",
        "red" => "#D94A3A",
        "green" => "#3F9B5A",
        "yellow" => "#F2C230",
        "purple" => "#7B5AC9",
        "black" => "#2A2A30",
        "white" => "#F4F4F2",
        "grey" => "#8A8F98",
        "pink" => "#E77FA8",
        _ => return None,
    })
}

/// `fS(tags, key)`: the last `key=` value so far (`none`/`clear` = nothing).
fn sticky(tags: &[&Vec<String>], key: &str) -> String {
    let mut n = String::new();
    for s in tags {
        for i in s.iter() {
            if let Some(a) = i.strip_prefix(key).and_then(|r| r.strip_prefix('=')) {
                if key != "set" || a == "none" || sets::PLACES.contains(&a) {
                    n = a.to_string();
                }
            }
        }
    }
    if n == "none" || n == "clear" { String::new() } else { n }
}

/// `zhe`: gear per figure.
fn gear(f: &Frame) -> [Vec<String>; 3] {
    let mut t: [Vec<String>; 3] = Default::default();
    for s in f.text("gear").split([';', ',']) {
        let s = s.trim();
        let (who, name) = match s.split_once(':') {
            Some((w, n)) => (w.trim().to_lowercase(), n.trim()),
            None => ("a".to_string(), s),
        };
        if !matches!(who.as_str(), "a" | "b" | "c") || name.is_empty() || !name.chars().all(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        let a = name.to_lowercase();
        if ["cap", "headphones", "glasses", "tie", "hair", "bun"].contains(&a.as_str()) {
            t["abc".find(&who).unwrap_or(0)].push(a);
        }
    }
    t
}

/// `Uhe`: FNV-1a of the first 60 UTF-16 units, mod 997.
fn seed_of(s: &str) -> f32 {
    let mut t: u32 = 2166136261;
    for u in s.encode_utf16().take(60) {
        t = (t ^ u as u32).wrapping_mul(16777619);
    }
    (t % 997) as f32
}

/// `B1`.
fn b1(e: f32) -> f32 {
    kit::hash01(e)
}

struct Hud {
    day: String,
    clock: String,
    battery: i32,
}

/// `_ee(hud, tags)`.
fn hud(field: &str, tags: &[&Vec<String>]) -> Option<Hud> {
    if field.trim().is_empty() {
        return None;
    }
    let parts: Vec<&str> = field.split(';').map(str::trim).collect();
    let g = |i: usize| parts.get(i).copied().unwrap_or("");
    let day0 = if g(0).is_empty() { "1" } else { g(0) };
    let day0 = if day0.len() >= 3 && day0[..3].eq_ignore_ascii_case("day") { day0[3..].trim_start() } else { day0 };
    let digits: String = g(2).chars().filter(char::is_ascii_digit).collect();
    let mut a = Hud { day: day0.to_string(), clock: g(1).to_string(), battery: digits.parse::<i32>().unwrap_or(0).clamp(0, 100) };
    let has_battery = !g(2).is_empty();
    let mut battery_tag = false;
    for o in tags {
        for l in o.iter() {
            if let Some(v) = l.strip_prefix("day=") {
                a.day = v.to_string();
            } else if let Some(v) = l.strip_prefix("clock=") {
                a.clock = v.to_string();
            } else if let Some(v) = l.strip_prefix("battery=") {
                a.battery = v.parse::<i32>().unwrap_or(0).min(100);
                battery_tag = true;
            }
        }
    }
    if !(has_battery || battery_tag) {
        a.battery = -1;
    }
    Some(a)
}

/// `Ehe`: the paper tile.
fn paper_tile(l: &Look) -> Arc<Pixmap> {
    static CACHE: Mutex<Option<(String, Arc<Pixmap>)>> = Mutex::new(None);
    let key = format!("{}{}", l.bg, l.light);
    let mut g = CACHE.lock().unwrap();
    if let Some((k, t)) = g.as_ref() {
        if *k == key {
            return t.clone();
        }
    }
    let mut s = Canvas::new(256, 256);
    s.set_fill_style(l.bg);
    s.fill_rect(0.0, 0.0, 256.0, 256.0);
    for i in 0..900 {
        let f = i as f32;
        let a = (mo(f, 1.0) + 1.0) / 2.0 * 256.0;
        let r = (mo(f, 2.0) + 1.0) / 2.0 * 256.0;
        s.set_fill_style(if l.light {
            format!("rgba(90,70,40,{})", 0.03 + mo(f, 3.0).abs() * 0.03)
        } else {
            format!("rgba(255,255,255,{})", 0.015 + mo(f, 3.0).abs() * 0.02)
        });
        s.fill_rect(a, r, 1.0 + mo(f, 4.0).abs() * 2.0, 1.0 + mo(f, 5.0).abs() * 2.0);
    }
    let t = Arc::new(s.pix);
    *g = Some((key, t.clone()));
    t
}

/// `lW`: the dusk sky and hills.
fn dusk_sky(c: &mut Canvas, t: f32) {
    c.set_fill_style(crate::canvas::linear_gradient(
        0.0,
        -H,
        0.0,
        FLOOR,
        &[(0.0, "#160E2E"), (0.45, "#3A1F55"), (0.75, "#B14E6A"), (0.93, "#F08A5D"), (1.0, "#FFC27A")],
    ));
    c.fill_rect(-W, -H, W * 3.0, FLOOR + H);
    let (s, i) = (W * 0.72, FLOOR - 150.0);
    c.set_fill_style(radial_gradient(s, i, 0.0, s, i, 520.0, &[(0.0, "rgba(255,214,150,0.85)"), (0.25, "rgba(255,170,110,0.35)"), (1.0, "rgba(255,150,100,0)")]));
    c.fill_rect(-W, -H, W * 3.0, FLOOR + H);
    c.set_fill_style("#FFE3B0");
    c.begin_path();
    c.arc(s, i, 120.0, 0.0, PI * 2.0, false);
    c.fill();
    for o in 0..40 {
        let f = o as f32;
        let x = (mo(f, 11.0) + 1.0) / 2.0 * W;
        let y = (mo(f, 12.0) + 1.0) / 2.0 * FLOOR * 0.55;
        c.set_fill_style(format!("rgba(255,240,220,{})", 0.25 + (t * 1.3 + f).sin().abs() * 0.35));
        c.fill_rect(x, y, 3.0, 3.0);
    }
    c.set_fill_style("#4A2440");
    c.begin_path();
    c.move_to(-W, FLOOR);
    let mut o = -W;
    while o <= W * 2.0 {
        c.line_to(o, FLOOR - 70.0 - (o * 0.006).sin() * 40.0 - (o * 0.017).sin() * 25.0);
        o += 60.0;
    }
    c.line_to(W * 2.0, FLOOR);
    c.close_path();
    c.fill();
    c.set_fill_style(crate::canvas::linear_gradient(0.0, FLOOR, 0.0, H, &[(0.0, "#2A1530"), (1.0, "#120A18")]));
    c.fill_rect(-W, FLOOR, W * 3.0, H * 2.0);
}

/// `Phe`: paper (or chalkboard / dusk) background.
fn background(c: &mut Canvas, l: &Look, chalk: bool, t: f32) {
    if l.dusk {
        dusk_sky(c, t);
        return;
    }
    c.set_fill_style(crate::canvas::pattern_shared(paper_tile(l)));
    c.fill_rect(-W, -H, W * 3.0, H * 3.0);
    if chalk {
        for (x, y, r) in [(260.0, 500.0, 500.0), (800.0, 1300.0, 600.0)] {
            c.set_fill_style(radial_gradient(x, y, 0.0, x, y, r, &[(0.0, "rgba(255,255,255,0.05)"), (1.0, "rgba(255,255,255,0)")]));
            c.fill_rect(0.0, 0.0, W, H);
        }
    }
}

/// `Nhe`: the floor line, moving dashes while someone walks, and shadows.
fn ground(c: &mut Canvas, l: &Look, slots: &[Slot], moving: bool, t: f32, boil: f32) {
    ti(c, l.ink, (l.lw * 0.6).max(4.0));
    kn(c, &[figure::p(-60.0, FLOOR + 2.0), figure::p(W / 2.0, FLOOR - 2.0), figure::p(W + 60.0, FLOOR + 3.0)], 200.0, 2.0, boil);
    if moving {
        c.set_line_width((l.lw * 0.35).max(3.0));
        let a = (t * 420.0) % 180.0;
        let mut r = -a;
        while r < W + 40.0 {
            kn(c, &[figure::p(r, FLOOR + 26.0), figure::p(r + 50.0, FLOOR + 26.0)], 201.0 + kit::js_round(r), 0.0, boil);
            r += 180.0;
        }
    }
    for a in slots {
        c.set_fill_style(if l.light { "rgba(0,0,0,0.08)" } else { "rgba(0,0,0,0.35)" });
        c.begin_path();
        c.ellipse(a.x, FLOOR + 6.0, a.s * 110.0, a.s * 14.0, 0.0, 0.0, PI * 2.0, false);
        c.fill();
    }
}

/// `Fhe`: the beat's big pop word.
fn pop_word(c: &mut Canvas, l: &Look, word: &str, local: f32, y: f32) {
    let a = word.replace('*', "").trim().to_string();
    if a.is_empty() {
        return;
    }
    let r = progress(local, kit::KY_DELAY, 0.3);
    if r <= 0.0 {
        return;
    }
    let o = kit::fit_text(c, &a, &Fit::new(900.0, 200.0, 150.0).min(60.0).max_lines(2).weight(900).family(kit::family::MEME).lh(1.02));
    let total = o.lines.len() as f32 * o.lh;
    kit::with_alpha(c, clamp01(r * 2.5), |c| {
        kit::scaled(c, lerp(0.55, 1.0, ease_out_back(r)), W / 2.0, y, |c| {
            c.save();
            c.translate(W / 2.0, y);
            c.rotate(-0.04);
            kit::set_font(c, o.size, 900, kit::family::MEME);
            c.set_text_align_str("center");
            c.set_line_join("round");
            for (h, line) in o.lines.iter().enumerate() {
                let u = -total / 2.0 + o.lh * (h as f32 + 0.82);
                c.set_line_width(o.size * 0.16);
                c.set_stroke_style(if l.light { l.ink } else { "#000" });
                c.stroke_text(line, 0.0, u);
                c.set_fill_style(l.hi.as_str());
                c.fill_text(line, 0.0, u);
            }
            c.restore();
        })
    });
}

/// `cW`: the caption as a title (starred words highlighted).
fn title_caption(c: &mut Canvas, l: &Look, text_col: &str, n: &str, s: f32, top: f32) {
    let a = n.trim();
    if a.is_empty() {
        return;
    }
    let r = a.replace('*', "");
    let o = kit::fit_text(c, &r, &Fit::new(920.0, 300.0, 78.0).min(40.0).max_lines(3).weight(800).family(kit::family::MEME).lh(1.14));
    let mut flags = Vec::new();
    let mut on = false;
    for u in a.split_whitespace() {
        if u.starts_with('*') {
            on = true;
        }
        flags.push(on || u.contains('*'));
        if u.ends_with('*') && (u.chars().count() > 1 || !u.starts_with('*')) {
            on = false;
        }
    }
    let mut h = 0;
    kit::with_alpha(c, s, |c| {
        kit::set_font(c, o.size, 800, kit::family::MEME);
        c.set_text_align_str("left");
        let sp = c.measure_text(" ");
        for (pi, line) in o.lines.iter().enumerate() {
            let m: Vec<&str> = line.split(' ').collect();
            let g: Vec<f32> = m.iter().map(|b| c.measure_text(b)).collect();
            let mut w = W / 2.0 - (g.iter().sum::<f32>() + sp * (m.len() as f32 - 1.0)) / 2.0;
            let y = top + o.lh * (pi as f32 + 0.8);
            for (v, b) in m.iter().enumerate() {
                let hi = flags.get(h).copied().unwrap_or(false);
                h += 1;
                c.set_fill_style(if hi { l.hi.as_str() } else { text_col });
                c.fill_text(b, w, y);
                w += g[v] + sp;
            }
        }
    });
}

/// `Ihe`: the caption on a white card.
fn box_caption(c: &mut Canvas, l: &Look, n: &str, s: f32, i: f32) {
    let a = n.trim().replace('*', "");
    if a.is_empty() {
        return;
    }
    let r = kit::fit_text(c, &a, &Fit::new(920.0, 300.0, 78.0).min(40.0).max_lines(3).weight(800).family(kit::family::MEME).lh(1.14));
    kit::set_font(c, r.size, 800, kit::family::MEME);
    let o = r.lines.iter().map(|h| c.measure_text(h)).fold(0.0f32, f32::max);
    let w = (W - 80.0).min(o + 80.0);
    let h = r.lines.len() as f32 * r.lh + 44.0;
    kit::with_alpha(c, s, |c| {
        c.save();
        c.set_shadow_color("rgba(0,0,0,0.28)");
        c.set_shadow_blur(18.0);
        c.set_shadow_offset(0.0, 6.0);
        kit::round_rect_path(c, W / 2.0 - w / 2.0, i - 22.0, w, h, 26.0);
        c.set_fill_style("#FFFFFF");
        c.fill();
        c.restore();
        c.set_line_width(4.0);
        c.set_stroke_style("#141414");
        kit::round_rect_path(c, W / 2.0 - w / 2.0, i - 22.0, w, h, 26.0);
        c.stroke();
    });
    title_caption(c, l, "#141414", n, s, i - 4.0);
}

/// `Rhe`: name labels over the figures.
fn labels(c: &mut Canvas, l: &Look, f: &Frame, slots: &[Slot], winner: i32) {
    let names: Vec<String> = f.text("labels").split(';').map(|r| r.trim().to_string()).collect();
    for (o, r) in slots.iter().enumerate() {
        let Some(name) = names.get(o).filter(|s| !s.is_empty()) else { continue };
        let fit = kit::fit_text(c, &name.to_uppercase(), &Fit::new(440.0, 120.0, 54.0).min(30.0).max_lines(2).weight(900).family(kit::family::MEME));
        kit::set_font(c, fit.size, 900, kit::family::MEME);
        c.set_text_align_str("center");
        c.set_fill_style(if winner == o as i32 { l.hi.as_str() } else { l.text });
        let h = FLOOR - 650.0 * r.s - 60.0 - (fit.lines.len() as f32 - 1.0) * fit.lh;
        for (i, u) in fit.lines.iter().enumerate() {
            c.fill_text(u, r.x, h + i as f32 * fit.lh);
        }
    }
}

const HUD_Y: f32 = 268.0; // ol

/// `jhe`: the survival HUD (day, clock, battery).
fn draw_hud(c: &mut Canvas, l: &Look, n: &Hud, bump: bool, i: f32) {
    let a = if bump { 1.0 + (PI * clamp01(i / 0.35)).sin() * 0.12 } else { 1.0 };
    let panel = "rgba(10,10,14,0.82)";
    kit::scaled(c, a, 190.0, HUD_Y, |c| {
        kit::set_font(c, 54.0, 900, kit::family::MEME);
        let o = format!("DAY {}", n.day);
        let w = c.measure_text(&o) + 56.0;
        kit::round_rect_path(c, 80.0, HUD_Y - 42.0, w, 84.0, 20.0);
        c.set_fill_style(l.hi.as_str());
        c.fill();
        c.set_text_align_str("left");
        c.set_text_baseline_str("middle");
        c.set_fill_style("#111111");
        c.fill_text(&o, 108.0, HUD_Y + 3.0);
    });
    if !n.clock.is_empty() {
        kit::set_font(c, 46.0, 700, kit::family::MONO);
        let o = c.measure_text(&n.clock) + 48.0;
        kit::round_rect_path(c, W / 2.0 - o / 2.0 + 40.0, HUD_Y - 36.0, o, 72.0, 18.0);
        c.set_fill_style(panel);
        c.fill();
        c.set_text_align_str("center");
        c.set_text_baseline_str("middle");
        c.set_fill_style("#FFFFFF");
        c.fill_text(&n.clock, W / 2.0 + 40.0, HUD_Y + 2.0);
    }
    if n.battery >= 0 {
        let low = n.battery <= 20;
        kit::round_rect_path(c, 810.0, HUD_Y - 36.0, 190.0, 72.0, 18.0);
        c.set_fill_style(panel);
        c.fill();
        c.set_stroke_style("#FFFFFF");
        c.set_line_width(5.0);
        kit::round_rect_path(c, 830.0, HUD_Y - 18.0, 70.0, 36.0, 8.0);
        c.stroke();
        c.set_fill_style("#FFFFFF");
        c.fill_rect(902.0, HUD_Y - 8.0, 7.0, 16.0);
        if !low || (i * 3.0).floor() as i64 % 2 == 0 {
            c.set_fill_style(if low { "#FF3B30" } else if n.battery <= 50 { "#FFC400" } else { "#34C759" });
            kit::round_rect_path(c, 836.0, HUD_Y - 12.0, (n.battery as f32 / 100.0 * 58.0).max(4.0), 24.0, 4.0);
            c.fill();
        }
        kit::set_font(c, 34.0, 700, kit::family::MONO);
        c.set_text_align_str("left");
        c.set_text_baseline_str("middle");
        c.set_fill_style(if low { "#FF6B60" } else { "#FFFFFF" });
        c.fill_text(&format!("{}%", n.battery), 922.0, HUD_Y + 2.0);
    }
    c.set_text_baseline_str("alphabetic");
}

/// `Dhe`: rule / fact card.
#[allow(clippy::too_many_arguments)]
fn card(c: &mut Canvas, l: &Look, kind: &str, text: &str, num: usize, local: f32, r: f32) {
    let o = ease_out_back(progress(local, 0.05, 0.35));
    if o <= 0.0 {
        return;
    }
    let rule = kind == "rule";
    let label = if rule {
        if num > 0 { format!("RULE #{num}") } else { "RULE".into() }
    } else {
        "FACT".into()
    };
    let fit = kit::fit_text(c, text, &Fit::new(820.0, 220.0, 58.0).min(34.0).max_lines(4).weight(800).family(kit::family::MEME).lh(1.15));
    let h = fit.lines.len() as f32 * fit.lh + 110.0;
    c.save();
    c.translate(0.0, (1.0 - clamp01(o)) * -60.0);
    kit::with_alpha(c, clamp01(o * 1.6), |c| {
        c.save();
        c.set_shadow_color("rgba(0,0,0,0.35)");
        c.set_shadow_blur(24.0);
        c.set_shadow_offset(0.0, 8.0);
        kit::round_rect_path(c, 80.0, r, W - 160.0, h, 26.0);
        c.set_fill_style(if rule { "#FFF7E6" } else { "#ECF6FF" });
        c.fill();
        c.restore();
        c.set_line_width(6.0);
        c.set_stroke_style(if rule { "#111111" } else { "#0B4A86" });
        kit::round_rect_path(c, 80.0, r, W - 160.0, h, 26.0);
        c.stroke();
        kit::set_font(c, 34.0, 900, kit::family::MEME);
        let u = c.measure_text(&label) + 40.0;
        kit::round_rect_path(c, 110.0, r - 26.0, u, 52.0, 14.0);
        c.set_fill_style(if rule { l.hi.as_str() } else { "#2F80ED" });
        c.fill();
        c.set_text_align_str("left");
        c.set_text_baseline_str("middle");
        c.set_fill_style(if rule { "#111111" } else { "#FFFFFF" });
        c.fill_text(&label, 130.0, r + 1.0);
        kit::set_font(c, fit.size, 800, kit::family::MEME);
        c.set_text_align_str("center");
        c.set_text_baseline_str("alphabetic");
        c.set_fill_style("#111111");
        for (p, line) in fit.lines.iter().enumerate() {
            c.fill_text(line, W / 2.0, r + 62.0 + fit.lh * (p as f32 + 0.8));
        }
    });
    c.restore();
}

/// `Bhe`: the A / B vote.
fn vote(c: &mut Canvas, l: &Look, value: &str, s: f32, i: f32) {
    let parts: Vec<String> = value.split('/').map(|c| c.trim().to_string()).collect();
    let opts = [
        parts.first().filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| "Option A".into()),
        parts.get(1).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| "Option B".into()),
    ];
    for (h, text) in opts.iter().enumerate() {
        let hf = h as f32;
        let u = ease_out_back(progress(s, 0.15 + hf * 0.25, 0.35));
        if u <= 0.0 {
            continue;
        }
        let f = i + hf * 170.0;
        let p = kit::fit_text(c, text, &Fit::new(700.0, 110.0, 52.0).min(30.0).max_lines(2).weight(800).family(kit::family::MEME).lh(1.1));
        kit::scaled(c, lerp(0.8, 1.0, clamp01(u)), W / 2.0, f + 70.0, |c| {
            kit::with_alpha(c, clamp01(u * 1.6), |c| {
                kit::round_rect_path(c, 80.0, f, W - 160.0, 140.0, 28.0);
                c.set_fill_style("rgba(12,12,16,0.88)");
                c.fill();
                c.begin_path();
                c.arc(160.0, f + 70.0, 46.0, 0.0, PI * 2.0, false);
                c.set_fill_style(if h == 1 { "#2F80ED" } else { l.hi.as_str() });
                c.fill();
                kit::set_font(c, 56.0, 900, kit::family::MEME);
                c.set_text_align_str("center");
                c.set_text_baseline_str("middle");
                c.set_fill_style(if h == 1 { "#FFFFFF" } else { "#111111" });
                c.fill_text(if h == 1 { "B" } else { "A" }, 160.0, f + 72.0);
                kit::set_font(c, p.size, 800, kit::family::MEME);
                c.set_text_align_str("left");
                c.set_fill_style("#FFFFFF");
                let m = p.lines.len() as f32 * p.lh;
                for (w, g) in p.lines.iter().enumerate() {
                    c.fill_text(g, 236.0, f + 70.0 - m / 2.0 + p.lh * (w as f32 + 0.5));
                }
            })
        });
    }
    let a = ease_out(progress(s, 0.75, 0.3));
    kit::with_alpha(c, a, |c| {
        kit::set_font(c, 46.0, 900, kit::family::MEME);
        c.set_text_align_str("center");
        c.set_text_baseline_str("middle");
        c.set_line_width(10.0);
        c.set_line_join("round");
        c.set_stroke_style("rgba(0,0,0,0.75)");
        c.stroke_text("COMMENT A OR B", W / 2.0, i + 380.0);
        c.set_fill_style(l.hi.as_str());
        c.fill_text("COMMENT A OR B", W / 2.0, i + 380.0);
    });
    c.set_text_baseline_str("alphabetic");
}

/// `nI`: passers-by in the back.
#[allow(clippy::too_many_arguments)]
fn crowd(c: &mut Canvas, l: &Look, sp: &SetPal, s: f32, seed: f32, cartoon: bool, place: &str, boil: f32) {
    let o = if place == "park" { 110.0 } else { 150.0 };
    let cols = ["#2F6FD6", "#D94A3A", "#3F9B5A", "#F2C230"];
    for k in 0..3 {
        let kf = k as f32;
        let h = 0.4 + kf * 0.05;
        let u = 95.0 + kf * 35.0;
        let dir = if k % 2 == 1 { -1.0 } else { 1.0 };
        let span = W + 500.0;
        let m = (s * u + kf * 611.0 + seed * 7.0) % span - 250.0;
        let g = if dir > 0.0 { m } else { W - m };
        let w = ((s + kf * 0.37) * 15.0).floor() / 15.0;
        let mut y = j4(&wg("walk", w + kf, false), Slot { x: g, s: h });
        if cartoon {
            y = big_head(y);
        }
        let fig = Figure {
            j: y,
            pose: "walk".into(),
            face: "neutral",
            mouth: 0.0,
            blink: false,
            color: sp.line.clone(),
            gear: if k == 1 { vec!["bun".into()] } else { vec![] },
            seed: 700.0 + kf * 13.0,
            shirt: cartoon.then(|| li(cols[(k + seed as usize) % 4], l.bg, 0.4)),
            tear: false,
            dart: None,
            brow_up: 0.0,
        };
        c.save();
        c.set_global_alpha(c.global_alpha() * 0.85);
        c.translate(0.0, -o);
        if dir < 0.0 {
            c.translate(g * 2.0, 0.0);
            c.scale(-1.0, 1.0);
        }
        let thin = Look { lw: l.lw * 0.8, ..l.clone() };
        draw_figure(c, &thin, &fig, boil);
        c.restore();
    }
}

/// `Lhe`: dust behind runners and from a fall.
fn dust(c: &mut Canvas, l: &Look, figs: &[Figure], poses: &[String], i: f32, a: f32) {
    let rgb = if l.light { "150,130,100" } else if l.dusk { "255,200,170" } else { "220,220,220" };
    let puff = |c: &mut Canvas, x: f32, y: f32, r: f32, al: f32| {
        c.set_fill_style(format!("rgba({rgb},{al})"));
        c.begin_path();
        c.arc(x, y, r.max(0.0), 0.0, PI * 2.0, false);
        c.fill();
    };
    for (k, fg) in figs.iter().enumerate() {
        let h = fg.j.s;
        if poses[k] == "run" {
            for u in 0..4 {
                let f = (a * 2.4 + u as f32 / 4.0) % 1.0;
                puff(c, fg.j.f1.x.min(fg.j.f2.x) - f * 150.0 * h, FLOOR - h * 12.0 - f * 40.0 * h, (12.0 + f * 30.0) * h, (1.0 - f) * 0.45);
            }
        }
        if poses[k] == "fall" && i > 0.28 && i < 1.0 {
            let u = (i - 0.28) / 0.72;
            for f in 0..6 {
                let pa = PI + f as f32 / 5.0 * PI;
                puff(c, fg.j.hip.x + pa.cos() * (60.0 + u * 160.0) * h, FLOOR - 10.0 + pa.sin() * 50.0 * u * h, (18.0 + u * 26.0) * h, (1.0 - u) * 0.5);
            }
        }
    }
}

/// `Hhe`: one frame of the scene.
fn scene(c: &mut Canvas, f: &Frame, transparent: bool) {
    let n = voiced_beats(f.fields);
    if n.is_empty() {
        return;
    }
    let s = look(f);
    f.set_light(s.light);
    let i = f.t.min(f.timing.body - 0.001);
    let (a, _) = kit::beat_at(&n, i).unwrap();
    let r = &n[a];
    let o = i - r.start;
    let l = (i * 15.0).floor() / 15.0;
    let cq = l - r.start;
    let boil = (i * 8.0).floor();
    let label_count = f.text("labels").split(';').filter(|r| !r.trim().is_empty()).count();
    let u = if n.iter().any(|b| b.visual.split('/').count() > 2) || label_count > 2 {
        3
    } else if n.iter().any(|b| b.visual.contains('/')) || label_count > 1 {
        2
    } else {
        1
    };
    let multi = u > 1;
    let p = beat_props(&r.b, &r.visual, u);
    let m = slots(&p, u);
    let g = if a > 0 { Some(&n[a - 1]) } else { None };
    let restaged = g.map_or(true, |g| slots(&beat_props(&g.b, &g.visual, u), u) != m);
    let y = seed_of(&f.text("beats").chars().take(60).collect::<String>());
    let who_of = |b: &Beat| -> usize {
        (u - 1).min(if b.has_tag("who=c") {
            2
        } else if b.has_tag("who=b") {
            1
        } else {
            0
        })
    };
    let v = who_of(r);
    let win_tag = r.tags.iter().find(|t| *t == "win" || t.starts_with("win="));
    let k: i32 = win_tag.map_or(-1, |x| (u as i32 - 1).min(if x == "win=c" { 2 } else if x == "win=b" { 1 } else { 0 }));
    let won = k >= 0 && o >= 0.15;
    let gear_of = gear(f);
    let pz = poses(&r.visual);
    let voiced = !r.say.is_empty() && r.vo_dur > 0.0 && o >= r.vo_start && o <= r.vo_start + r.vo_dur;
    let tags: Vec<&Vec<String>> = n[..=a].iter().map(|b| &b.tags).collect();
    let place = sticky(&tags, "set");
    let prev_place = if a > 0 { sticky(&tags[..tags.len() - 1], "set") } else { place.clone() };
    let wx = sticky(&tags, "weather");
    let sp = set_palette(&s, wx == "night");
    let whip = if place != prev_place { 1.0 - ease_out(progress(o, 0.0, 0.34)) } else { 0.0 };
    let cartoon = {
        let fg = f.text("figure");
        (if fg.is_empty() { "cartoon".to_string() } else { fg }) != "stick"
    };
    let shirts: Vec<String> = {
        let sh = f.text("shirts");
        let sh = if sh.is_empty() { "blue;orange".to_string() } else { sh };
        sh.split(';')
            .map(|r| {
                let k = r.trim().to_lowercase();
                if k.len() == 7 && k.starts_with('#') && k[1..].chars().all(|c| c.is_ascii_hexdigit()) {
                    k
                } else {
                    shirt_named(&k).unwrap_or("").to_string()
                }
            })
            .collect()
    };
    let shirt_for = |ri: usize| -> String {
        shirts.get(ri).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| ["#2F6FD6", "#F28C28", "#3F9B5A"].get(ri).unwrap_or(&"#2F6FD6").to_string())
    };
    let enter = r.tags.iter().find_map(|t| t.strip_prefix("enter=")).map(str::to_string);
    let exit = r.tags.iter().find_map(|t| t.strip_prefix("exit=")).map(str::to_string);
    let gdur = (r.dur * 0.45).min(1.0);

    let mut figs: Vec<Figure> = Vec::new();
    let mut flips: Vec<Option<f32>> = Vec::new();
    let mut walking: Vec<bool> = Vec::new();
    for ri in 0..u {
        let rf = ri as f32;
        let kpose = pz[ri].as_str();
        let talking = voiced && ri == v;
        let fe = wg(kpose, l, talking);
        let mut ye = fe.clone();
        if let Some(g) = g {
            if !restaged {
                let tt = &poses(&g.visual)[ri];
                if tt != kpose {
                    let from = wg(tt, l, false);
                    ye = h3(&from, &fe, kl(progress(cq, 0.0, 0.3)), kl(progress(cq, 0.05, 0.3)), kl(progress(cq, 0.08, 0.28)));
                }
            }
        }
        let mut ue = m[ri];
        let mut je = None;
        let mut ke = false;
        if ri == v && (enter.is_some() || exit.is_some()) {
            let tt = wg("walk", l, false);
            if let Some(z) = &enter {
                if cq < gdur + 0.3 {
                    let ut = progress(cq, 0.0, gdur);
                    let en = if z == "left" { -1.0 } else { 1.0 };
                    let vn = if en < 0.0 { ue.x + ue.s * 260.0 } else { W - ue.x + ue.s * 260.0 };
                    ue = Slot { x: ue.x + en * vn * (1.0 - ease_out(ut) * 0.15 - ut * 0.85), ..ue };
                    ke = ut < 1.0;
                    ye = h3(&tt, &fe, kl(progress(cq, gdur - 0.08, 0.3)), kl(progress(cq, gdur - 0.04, 0.3)), kl(progress(cq, gdur, 0.28)));
                    if ke && en > 0.0 {
                        je = Some(ue.x);
                    }
                }
            }
            if let Some(hx) = &exit {
                if cq > r.dur - gdur - 0.25 {
                    let ut = progress(cq, r.dur - gdur, gdur);
                    let en = if hx == "left" { -1.0 } else { 1.0 };
                    let vn = if en < 0.0 { ue.x + ue.s * 260.0 } else { W - ue.x + ue.s * 260.0 };
                    ue = Slot { x: ue.x + en * vn * ut * ut * 0.4 + en * vn * ut * 0.6, ..ue };
                    ke = ut > 0.0;
                    ye = h3(&fe, &tt, kl(progress(cq, r.dur - gdur - 0.25, 0.25)), kl(progress(cq, r.dur - gdur - 0.22, 0.25)), kl(progress(cq, r.dur - gdur - 0.2, 0.25)));
                    if ke && en < 0.0 {
                        je = Some(ue.x);
                    }
                }
            }
        }
        if !ke && !SEATED.contains(&kpose) && kpose != "fall" {
            let kinds: Vec<&str> = p.iter().filter(|e| e.who == ri).map(|e| e.kind.as_str()).collect();
            let toward = |a: [f32; 2], b: [f32; 2]| [lerp(a[0], b[0], 0.85), lerp(a[1], b[1], 0.85)];
            if kinds.contains(&"torch") {
                ye.a1 = toward(ye.a1, [78.0, 86.0]);
            } else if kinds.contains(&"key") || kinds.contains(&"money") {
                ye.a1 = toward(ye.a1, [38.0, 128.0]);
            }
            if kinds.contains(&"bottle") || kinds.contains(&"food") {
                ye.a2 = toward(ye.a2, [28.0, 118.0]);
            }
        }
        let mut j = j4(&ye, ue);
        if cartoon {
            j = big_head(j);
        }
        let rt = 3.3 + rf * 0.7;
        let blink = (l + y % 7.0 + rf * 1.3) % rt < 0.13;
        let mouth = if talking { kit::mouth_open(&r.say, cq, r.vo_start, r.vo_dur) } else { 0.0 };
        let tear = p.iter().any(|t| t.kind == "tear" && t.who == ri) || (cartoon && ye.face == "sad" && kpose == "sad");
        let it = l + rf * 0.37;
        let et = it / 0.55 + (it * 1.7 + y + rf).sin() * 0.35;
        let we = et.floor();
        let ht = et - we;
        let dart = figure::p((b1(we * 3.1 + rf * 7.0 + y) - 0.4) * 7.0, (b1(we * 5.7 + rf * 3.0 + y) - 0.5) * 4.0);
        let brow = if b1(we * 9.3 + rf + y) > 0.7 { (PI * (ht * 2.2).min(1.0)).sin() } else { 0.0 };
        let mut face = ye.face;
        if cartoon && !ke && (face == "neutral" || face == "happy") {
            let tt = b1(we * 2.3 + rf * 5.0 + y);
            if talking {
                face = if tt > 0.6 {
                    "happy"
                } else if tt > 0.45 {
                    "focus"
                } else {
                    face
                };
            } else if ri != v {
                face = if tt > 0.8 { "happy" } else { face };
            }
        }
        let lit = won && k == ri as i32;
        figs.push(Figure {
            j,
            pose: if ke { "walk".into() } else { kpose.to_string() },
            face,
            mouth,
            blink,
            color: if lit { s.hi.clone() } else { s.ink.to_string() },
            gear: gear_of[ri].clone(),
            seed: y + rf * 50.0,
            shirt: cartoon.then(|| if lit { s.hi.clone() } else { shirt_for(ri) }),
            tear,
            dart: cartoon.then_some(dart),
            brow_up: if cartoon { brow } else { 0.0 },
        });
        flips.push(je);
        walking.push(ke);
    }

    // `Y`: camera framing for a beat.
    let frame_of = |b: &Beat, settled: bool| -> (f32, f32, f32, i32) {
        let q = slots(&beat_props(&b.b, &b.visual, u), u);
        let fe = b.tag_value("cam").unwrap_or("wide");
        let target: i32 = if fe == "c" && u > 2 {
            2
        } else if fe == "b" && multi {
            1
        } else if fe == "a" {
            0
        } else if fe == "close" {
            who_of(b) as i32
        } else {
            -1
        };
        let (mut z, mut fx, mut fy) = (1.0, W / 2.0, H / 2.0);
        if target >= 0 && (target as usize) < q.len() {
            let tq = q[target as usize];
            z = if u > 2 {
                1.55
            } else if multi {
                1.35
            } else {
                1.5
            };
            fx = tq.x;
            let mut rt = j4(&wg(&poses(&b.visual)[target as usize], 0.0, false), tq);
            if cartoon {
                rt = big_head(rt);
            }
            fy = rt.head.y - rt.r + (H / 2.0 - 770.0) / z;
        }
        if b.has_tag("push") {
            z *= 1.0 + ease_in_out(if settled { 1.0 } else { progress(o, 0.0, b.dur) }) * 0.1;
        }
        (z, fx, fy, target)
    };
    let (mut ge, mut de, mut ce, target) = frame_of(r, false);
    if let Some(g) = g {
        if whip == 0.0 {
            let (pz0, px0, py0, _) = frame_of(g, true);
            let kk = ease_in_out(progress(o, 0.0, 0.6));
            ge = lerp(pz0, ge, kk);
            de = lerp(px0, de, kk);
            ce = lerp(py0, ce, kk);
        }
    }
    ge *= 1.04 + (i * 0.31 + y).sin() * 0.025;
    de += (i * 0.23 + y).sin() * 26.0;
    ce += (i * 0.17).sin() * 10.0;
    let punch = if restaged && a > 0 && whip == 0.0 { lerp(1.045, 1.0, ease_out(progress(o, 0.0, 0.18))) } else { 1.0 };
    let cam = kit::camera(r, o, kit::Rect::FRAME);
    let moving = pz.iter().take(u).enumerate().any(|(kk, rr)| (rr == "walk" || rr == "run") && !walking[kk]);

    // NOTE: the JS drew `set=` places as a three.js diorama when world=3d (`xhe`);
    // here every place uses the flat ink set the JS drew for world=flat.
    c.save();
    if !transparent {
        background(c, &s, f.text("bg") == "chalk", i);
        if wx == "night" && !sets::INDOOR.contains(&place.as_str()) {
            night_sky(c, &sp, i);
        }
    }
    c.restore();
    c.save();
    c.translate(W / 2.0, H / 2.0);
    c.scale(ge * punch, ge * punch);
    let rx = de.clamp(W / (ge * 2.0), W - W / (ge * 2.0));
    let ky = ce.clamp(H / (ge * 2.0), H - H / (ge * 2.0));
    c.translate(-rx, -ky);
    kit::apply_camera(c, &cam, kit::Rect::FRAME);
    if whip > 0.0 {
        c.translate(whip * W * 0.95, 0.0);
    }
    if !place.is_empty() {
        draw_set(c, &place, &Set { p: &sp, t: i, boil, pan: rx - W / 2.0, local: o, knock: r.has_tag("knock") });
    }
    if r.has_tag("crowd") {
        let cp = if sets::OUTDOOR_CROWD.contains(&place.as_str()) { place.as_str() } else { "street" };
        crowd(c, &s, &sp, i, y, cartoon, cp, boil);
    }
    ground(c, &s, &m, moving, i, boil);
    let pose_list: Vec<String> = pz.iter().take(u).cloned().collect();
    dust(c, &s, &figs, &pose_list, cq, i);
    let was_seated = [0, 1, 2].map(|ri| g.is_some_and(|g| !restaged && SEATED.contains(&poses(&g.visual)[ri].as_str())));
    let joints: Vec<figure::Joints> = figs.iter().map(|r| r.j).collect();
    let stage = Stage { l: &s, local: o, t: i, boil, slots: &m, joints: &joints, was_seated };
    props_behind(c, &stage, &p, &pose_list);
    if won {
        let rr = &figs[k as usize];
        let kk = progress(o, 0.15, 0.5);
        if kk < 1.0 {
            kit::with_alpha(c, 1.0 - kk, |c| {
                ti(c, &s.hi, s.lw * 0.6);
                for q in 0..10 {
                    let fe = q as f32 / 10.0 * PI * 2.0;
                    let at = rr.j.neck;
                    let r0 = (200.0 + kk * 80.0) * rr.j.s;
                    let r1 = (260.0 + kk * 160.0) * rr.j.s;
                    kn(c, &[figure::p(at.x + fe.cos() * r0, at.y + fe.sin() * r0), figure::p(at.x + fe.cos() * r1, at.y + fe.sin() * r1)], 300.0 + q as f32, 0.0, boil);
                }
            });
        }
    }
    for (kk, rr) in figs.iter().enumerate() {
        match flips[kk] {
            None => draw_figure(c, &s, rr, boil),
            Some(q) => {
                c.save();
                c.translate(q * 2.0, 0.0);
                c.scale(-1.0, 1.0);
                draw_figure(c, &s, rr, boil);
                c.restore();
            }
        }
    }
    props_front(c, &stage, &p);
    if multi {
        labels(c, &s, f, &m, if won { k } else { -1 });
    }
    c.restore();
    if !wx.is_empty() && wx != "night" {
        weather(c, &wx, &sp, i, o, r.has_tag("weather=storm"));
    }
    whip_lines(c, &sp, whip);

    let mode = {
        let m = f.text("captions");
        if m.is_empty() { "words".to_string() } else { m }
    };
    let has_screen = p.iter().any(|r| r.kind == "screen");
    let hud_state = hud(&f.text("hud"), &tags);
    if let Some(h) = &hud_state {
        let bump = r.tags.iter().any(|t| t.starts_with("day=") || t.starts_with("clock=") || t.starts_with("battery=")) && a > 0;
        draw_hud(c, &s, h, bump, o);
    }
    let dt = if hud_state.is_some() { 380.0 } else { 300.0 };
    let fact = p.iter().find(|r| r.kind == "rule" || r.kind == "fact");
    let vt = p.iter().find(|r| r.kind == "vote");
    if let Some(vt) = vt {
        vote(c, &s, &vt.value, o, dt);
    } else if let Some(le) = fact {
        let num = if le.kind == "rule" { n[..=a].iter().filter(|b| props::parse_props(&b.b).iter().any(|q| q.kind == "rule")).count() } else { 0 };
        card(c, &s, &le.kind, &le.value.replace('*', ""), num, o, dt + 20.0);
    } else if mode == "title" || mode == "box" {
        let kk = if g.is_some_and(|g| g.headline.trim() == r.headline.trim()) || a == 0 { 1.0 } else { ease_out(progress(o, 0.0, 0.2)) };
        if mode == "box" {
            box_caption(c, &s, &r.headline, kk, if hud_state.is_some() { 390.0 } else { 300.0 });
        } else {
            title_caption(c, &s, s.text, &r.headline, kk, if hud_state.is_some() { 370.0 } else { 300.0 });
        }
    } else if mode != "off" {
        let yy = if has_screen {
            400.0
        } else if hud_state.is_some() {
            470.0
        } else {
            430.0
        };
        kit::word_captions(c, f, r, o, yy, Some(&s.hi));
    }
    let wy = if has_screen {
        1250.0
    } else if multi {
        590.0
    } else if target >= 0 {
        650.0
    } else {
        620.0
    };
    pop_word(c, &s, &r.a, o, wy);
    kit::post_effects(c, r, o);
}
