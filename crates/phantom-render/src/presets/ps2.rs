//! `ps2` scene — PS2 skit: a low-poly, PS2-era cutscene of two or three characters
//! talking in a set (cafe, office, street, living, party, bar, garage), with console
//! subtitles. Port of `rpe` (renderer 103224–104444), three.js rendered with gfx3d.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;

use serde_json::Value;
use tiny_skia::Pixmap;

use super::kit::{self, family, Beat, Fit};
use crate::canvas::radial_gradient;
use crate::gfx3d::{vec3, Color, Fog, Geometry, Light, MatId, Material, NodeId, PerspectiveCamera, Renderer, Scene, Shadow, ShadowType, Texture, Vec3};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Ps2;

const W: f32 = kit::W;
const H: f32 = kit::H;

pub(super) fn field_defs() -> Vec<FieldDef> {
    vec![
        FieldDef::lines("beats", "Lines", "2.4 | So... what are you up to these days? | idle/talk | | B:cup | | who=b shot=two set=cafe\n1.8 | I'm building an app. | smirk | | | | who=a\n2.0 | Oh nice. How many users? | idle/talk | | B:cup | | who=b\n1.6 | Define *users*. | think | | | | who=a push\n2.4 | My mom. And me. On two phones. | shrug/facepalm | | B:cup | | who=a shot=two\n2.0 | Bro... | idle/laugh | | B:cup | | who=b shot=close\n2.6 | We launch next week. | phone | 2:14 AM | phone | | who=a set=living night shot=wide", "One line per row: seconds | subtitle | move | top label | props | say | flags. subtitle = what the speaker says, shown as a console-style subtitle (and read by the voice when there is one). move = what the speaker does: idle, talk, laugh, shock, shrug, point, facepalm, cross, drink, nod, angry, sad, smirk, wave, think, phone; or one move per cast member, \"talk/cross\" (A talks, B crosses arms), \"laugh/facepalm/idle\" for three. top label = a small black label over the shot (\"2:14 AM\", \"RAN INTO MY EX\", \"1 YEAR LATER\"), empty = none. props (; between them, B: / C: = that person's): cup, phone, glass (in the hand). Flags: who=a|b|c (who speaks, default a), shot=two|close|ots|wide|low|group (two = both in frame, close = the speaker's face, ots = over the listener's shoulder, wide = the whole set, low = looking up at the speaker, group = all three; empty = the next shot in a natural order, a hard cut every line), set=cafe|office|street|living|party|bar|garage (stays until the next set=), push (slow move in), night (from this line on), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: \"zoom@1.2=0.45,0.3 boom@1.2 shake@1.2\". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now."),
        FieldDef::text("cast", "Cast", "jay;brad").with_help("Who is in it, A;B(;C), from our own cast: jay, brad, mia, gus, kai, zoe, max, ava (jay = curly hair, grey tee; brad = slick blond hair, navy vest; mia = long blonde hair; gus = bald, beard, flannel; kai = red cap, hoodie; zoe = bun, glasses, coat; max = glasses, black hoodie; ava = long black hair, green tee). Keep one cast per series."),
        FieldDef::select("set", "Set", "cafe", &["cafe", "office", "street", "living", "party", "bar", "garage"]).with_help("Where it starts; a line with set=... moves it."),
        FieldDef::select("time", "Time of day", "day", &["day", "evening", "night"]).with_help("The light; a line with the night flag turns it to night from there on."),
        FieldDef::select("look", "Picture", "ps2", &["ps2", "hd"]).with_help("ps2 = rendered small and scaled up soft, with faint scanlines and grain (the console look); hd = sharp."),
        FieldDef::select("captions", "Captions", "subtitle", &["subtitle", "words", "off"]).with_help("subtitle = the whole line as a console subtitle, low in the frame; words = one to three words popping in; off = none."),
        FieldDef::number("gap", "Pause between lines (s)", 0.1, 0.0, 1.5, 0.02),
        FieldDef::toggle("voiceover", "Voice-over", false).with_help("On-device AI voice (Kokoro). Generated on preview and render."),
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
        FieldDef::number("sfx_volume", "Effects volume", 0.3, 0.0, 1.0, 0.05),
        FieldDef::select("ambience", "Place sound", "auto", &["auto", "off"]).with_help("auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects."),
        FieldDef::select("bed", "Background music", "lofi", &["none", "lofi", "ambient", "pulse", "phonk", "goofy", "creepy"]).with_help("Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel."),
        FieldDef::number("bed_volume", "Music level", 0.45, 0.0, 1.0, 0.05).with_help("Level in the gaps between lines; it drops to about 40% of this while someone talks."),
        FieldDef::long("vo_cache", "Voice cache", "").with_help("(hidden)"),
        FieldDef::number("wps", "Reading speed (words/s)", 2.6, 1.5, 8.0, 0.1).with_help("How fast the captions go when there is no voice."),
        FieldDef::select("motion", "Motion", "calm", &["calm", "kinetic"]).with_help("(hidden)"),
        FieldDef::select("accent", "Accent", "acme", &["brand", "green", "gold", "cyan", "red"]).with_help("Highlight colour. brand = the brand gradient; green reads as \"trading\"."),
        FieldDef::text("logo", "Logo", "").with_help("Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo."),
        FieldDef::text("cta", "End card title", ""),
        FieldDef::text("cta_sub", "End card line", "link in bio"),
        FieldDef::number("cta_seconds", "End card seconds", 0.0, 0.0, 6.0, 0.1).with_help("0 = no end card"),
        FieldDef::text("disclaimer", "Footer disclaimer", "").with_help("Small print on every frame, e.g. \"Not financial advice.\""),
        FieldDef::text("music", "Music", "").with_help("Optional audio file, trimmed to the reel and faded out."),
        FieldDef::number("music_volume", "Music volume", 0.8, 0.0, 1.0, 0.05),
    ]
}

impl Preset for Ps2 {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "ps2" }
    fn name(&self) -> &'static str { "PS2 skit" }
    fn about(&self) -> &'static str { "A low-poly PS2-era cutscene skit: two or three characters talk in a cafe, office, street, bar..." }
    fn fields(&self) -> Vec<FieldDef> { field_defs() }
    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("ps2") }
    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("ps2", ctx.fields).total }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        if !matches!(ctx.fields.get("voiceover"), Some(Value::Bool(true))) {
            return Vec::new();
        }
        kit::beats(ctx.fields).into_iter().filter(|b| !b.say.trim().is_empty()).map(|b| Narration { at: b.start + b.vo_start, text: b.say.clone() }).collect()
    }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        kit::render_frame(ctx, c, "ps2", &assets, draw_ps2);
    }
}

const ZL: f32 = PI / 180.0;
fn ua(x: f32) -> f32 { x.sin() }
fn wl(e: f32) -> f32 {
    let t = (e * 127.1 + 311.7).sin() * 43758.5453;
    t - t.floor()
}

// ───────────────────────── cast (`Db`) ─────────────────────────

#[derive(Clone, Copy)]
struct Look {
    skin: &'static str,
    hair: &'static str,
    hair_color: &'static str,
    top: &'static str,
    top_color: &'static str,
    under: Option<&'static str>,
    pants: &'static str,
    shoes: &'static str,
    beard: bool,
    glasses: bool,
    cap: Option<&'static str>,
}

fn cast_member(name: &str) -> Option<Look> {
    let base = Look { skin: "", hair: "", hair_color: "", top: "", top_color: "", under: None, pants: "", shoes: "", beard: false, glasses: false, cap: None };
    Some(match name {
        "jay" => Look { skin: "#C99A78", hair: "curly", hair_color: "#2A1C14", top: "tee", top_color: "#9A9893", pants: "#2C2F36", shoes: "#E8E4DA", ..base },
        "brad" => Look { skin: "#E2B898", hair: "slick", hair_color: "#C9A86A", top: "vest", top_color: "#1F2A44", under: Some("#A9C4E2"), pants: "#B8A888", shoes: "#4A3424", ..base },
        "mia" => Look { skin: "#EAC3A6", hair: "long", hair_color: "#D9B77A", top: "shirt", top_color: "#EFE7D8", pants: "#E6DDCC", shoes: "#D8CFC0", ..base },
        "gus" => Look { skin: "#B98A68", hair: "bald", hair_color: "#8A8378", beard: true, top: "shirt", top_color: "#3D5A80", pants: "#5A4630", shoes: "#2A2018", ..base },
        "kai" => Look { skin: "#7A5038", hair: "short", hair_color: "#141010", cap: Some("#C0392B"), top: "hoodie", top_color: "#56603C", pants: "#2A2C30", shoes: "#F2F2F2", ..base },
        "zoe" => Look { skin: "#B98868", hair: "bun", hair_color: "#3A2418", glasses: true, top: "coat", top_color: "#8A6440", under: Some("#E8E0D0"), pants: "#2C2A2A", shoes: "#3A2A20", ..base },
        "max" => Look { skin: "#E0B494", hair: "short", hair_color: "#5A3A22", glasses: true, top: "hoodie", top_color: "#26272C", pants: "#3A4658", shoes: "#DADADA", ..base },
        "ava" => Look { skin: "#F0CDB2", hair: "long", hair_color: "#17120F", top: "tee", top_color: "#4E7A5A", pants: "#2E3442", shoes: "#F0F0F0", ..base },
        _ => return None,
    })
}

/// `ote(cast)`.
fn cast_of(s: &str) -> Vec<Look> {
    let v: Vec<Look> = s.split([';', ',']).filter_map(|n| cast_member(&n.trim().to_lowercase())).take(3).collect();
    if v.is_empty() { vec![cast_member("jay").unwrap_or_else(|| unreachable!()), cast_member("brad").unwrap_or_else(|| unreachable!())] } else { v }
}

const MOVES: [&str; 16] = ["idle", "talk", "laugh", "shock", "shrug", "point", "facepalm", "cross", "drink", "nod", "angry", "sad", "smirk", "wave", "think", "phone"];
const SETS: [&str; 7] = ["cafe", "office", "street", "living", "party", "bar", "garage"];

/// `JN(visual, n, speaker)`.
fn moves_of(v: &str, n: usize, h: usize) -> Vec<String> {
    let s: Vec<String> = v.split('/').map(|i| i.trim().to_lowercase()).collect();
    let ok = |m: &str| MOVES.contains(&m);
    (0..n)
        .map(|a| {
            if s.len() == 1 {
                if a == h { if ok(&s[0]) { s[0].clone() } else { "talk".into() } } else { "idle".into() }
            } else {
                match s.get(a) {
                    Some(m) if ok(m) => m.clone(),
                    _ => "idle".into(),
                }
            }
        })
        .collect()
}

// ───────────────────────── scene building ─────────────────────────

struct B {
    s: Scene,
    mats: HashMap<String, MatId>,
}

impl B {
    /// `It(color, {emissive, basic, opacity})`.
    fn it(&mut self, color: &str, emissive: Option<&str>, basic: bool, opacity: f32) -> MatId {
        let k = format!("{color}|{emissive:?}|{basic}|{opacity}");
        if let Some(m) = self.mats.get(&k) {
            return *m;
        }
        let m = if basic {
            Material::basic(Color::css(color))
        } else {
            let mut m = Material::lambert(Color::css(color)).flat().emissive(Color::css(emissive.unwrap_or("#000000")), 1.0);
            if opacity < 1.0 {
                m = m.opacity(opacity);
            }
            m
        };
        let id = self.s.material(m);
        self.mats.insert(k, id);
        id
    }
    fn m(&mut self, color: &str) -> MatId { self.it(color, None, false, 1.0) }
    fn basic(&mut self, color: &str) -> MatId { self.it(color, None, true, 1.0) }
    /// `et(geo, mat, x, y, z, cast)`.
    #[allow(clippy::too_many_arguments)]
    fn et(&mut self, p: NodeId, g: Geometry, m: MatId, x: f32, y: f32, z: f32, cast: bool) -> NodeId {
        let n = self.s.mesh(p, Arc::new(g), m);
        self.s[n].position.set(x, y, z);
        self.s[n].cast_shadow = cast;
        self.s[n].receive_shadow = true;
        n
    }
    fn g(&mut self, p: NodeId) -> NodeId { self.s.group(p) }
    fn point(&mut self, p: NodeId, color: &str, i: f32, d: f32, decay: f32, x: f32, y: f32, z: f32) -> NodeId {
        let n = self.s.light(p, Light::Point { color: Color::css(color), intensity: i, distance: d, decay });
        self.s[n].position.set(x, y, z);
        n
    }
}

fn tn(w: f32, h: f32, d: f32) -> Geometry { Geometry::cube(w, h, d) }
fn oa(r: f32, d: u32) -> Geometry { Geometry::icosahedron(r, d) }
/// `Xf`: a hanging limb segment (cylinder with its top at the origin).
fn xf(rt: f32, rb: f32, h: f32) -> Geometry { Geometry::cylinder(rt, rb, h, 6).translate(0.0, -h / 2.0, 0.0) }
fn cyl(rt: f32, rb: f32, h: f32, s: u32) -> Geometry { Geometry::cylinder(rt, rb, h, s) }

fn tex(w: u32, h: u32, rep: [f32; 2], f: impl FnOnce(&mut Canvas)) -> Arc<Texture> {
    let mut c = Canvas::new(w, h);
    f(&mut c);
    Arc::new(Texture::from_pixmap(&c.pix).repeating(rep[0], rep[1]).nearest())
}

struct Arm {
    sh: NodeId,
    el: NodeId,
}

struct Rig {
    root: NodeId,
    hips: NodeId,
    torso: NodeId,
    head: NodeId,
    arm_l: Arm,
    arm_r: Arm,
    eyes: Vec<NodeId>,
    brow_l: NodeId,
    brow_r: NodeId,
    mouth: NodeId,
    cup: NodeId,
    phone: NodeId,
    glass: NodeId,
}

/// `Wfe`: a low-poly character.
fn build_rig(b: &mut B, e: &Look) -> Rig {
    let skin = b.m(e.skin);
    let hairm = b.m(e.hair_color);
    let topm = b.m(e.top_color);
    let under = b.m(e.under.unwrap_or(e.top_color));
    let pants = b.m(e.pants);
    let shoes = b.m(e.shoes);
    let dark = b.m("#1A1414");
    let world = b.s.root();
    let root = b.g(world);
    let hips = b.g(root);
    b.s[hips].position.y = 0.98;
    for side in [-1.0f32, 1.0] {
        let n = b.g(hips);
        b.s[n].position.set(side * 0.1, 0.0, 0.0);
        b.et(n, xf(0.085, 0.07, 0.48), pants, 0.0, 0.0, 0.0, true);
        let knee = b.g(n);
        b.s[knee].position.y = -0.48;
        b.et(knee, xf(0.068, 0.056, 0.44), pants, 0.0, 0.0, 0.0, true);
        b.et(knee, tn(0.12, 0.085, 0.28), shoes, 0.0, -0.47, 0.06, true);
    }
    let torso = b.g(hips);
    b.et(torso, cyl(0.17, 0.165, 0.16, 7), pants, 0.0, 0.02, 0.0, true);
    let open = e.top == "vest" || e.top == "coat";
    b.et(torso, cyl(0.21, 0.17, 0.58, 7).scale(1.0, 1.0, 0.68), if open { under } else { topm }, 0.0, 0.34, 0.0, true);
    if open {
        let shell = b.s.material(Material::lambert(Color::css(e.top_color)).flat().double_sided());
        let g = Geometry::cylinder_full(0.222, 0.182, if e.top == "coat" { 0.6 } else { 0.52 }, 7, 1, true, 0.35, PI * 2.0 - 0.7).scale(1.0, 1.0, 0.7);
        b.et(torso, g, shell, 0.0, 0.33, 0.0, true);
        if e.top == "coat" {
            let g = Geometry::cylinder_full(0.19, 0.22, 0.34, 7, 1, true, 0.35, PI * 2.0 - 0.7).scale(1.0, 1.0, 0.72);
            b.et(torso, g, shell, 0.0, -0.13, 0.0, true);
        }
    }
    if e.top == "hoodie" {
        b.et(torso, Geometry::torus(0.11, 0.05, 4, 8, PI * 2.0).rotate_x(PI / 2.0 - 0.5), topm, 0.0, 0.62, -0.06, true);
        b.et(torso, tn(0.2, 0.1, 0.03), topm, 0.0, 0.16, 0.13, true);
    }
    if e.top == "shirt" {
        b.et(torso, tn(0.09, 0.05, 0.05), topm, 0.0, 0.62, 0.1, true);
    }
    b.et(torso, cyl(0.056, 0.064, 0.12, 6), skin, 0.0, 0.66, 0.0, true);
    let head = b.g(torso);
    b.s[head].position.set(0.0, 0.68, 0.0);
    b.et(head, oa(0.125, 1).scale(0.88, 1.1, 0.98), skin, 0.0, 0.13, 0.0, true);
    b.et(head, oa(0.07, 0), skin, 0.0, 0.045, 0.045, true);
    b.et(head, Geometry::cone(0.022, 0.06, 4).rotate_x(PI / 2.0), skin, 0.0, 0.12, 0.12, true);
    for side in [-1.0f32, 1.0] {
        b.et(head, tn(0.03, 0.06, 0.04), skin, side * 0.108, 0.13, 0.0, true);
    }
    let white = b.m("#F2EEE6");
    let mut eyes = Vec::new();
    let mut brows = Vec::new();
    for side in [-1.0f32, 1.0] {
        let n = b.g(head);
        b.s[n].position.set(side * 0.042, 0.152, 0.098);
        b.et(n, oa(0.022, 0).scale(1.1, 0.8, 0.5), white, 0.0, 0.0, 0.0, false);
        b.et(n, oa(0.012, 0), dark, 0.0, 0.0, 0.011, false);
        eyes.push(n);
        brows.push(b.et(head, tn(0.052, 0.013, 0.016), hairm, side * 0.042, 0.188, 0.108, false));
    }
    let lip = b.m("#3A1614");
    let mouth = b.et(head, tn(0.05, 0.011, 0.014), lip, 0.0, 0.062, if e.beard { 0.128 } else { 0.112 }, false);
    let cap_hair = |b: &mut B, sy: f32| b.et(head, oa(0.132, 1).scale(0.95, sy, 0.98), hairm, 0.0, 0.236, -0.02, true);
    if matches!(e.hair, "short" | "curly" | "bun" | "long") {
        cap_hair(b, 0.55);
    }
    if e.hair == "curly" {
        for p in 0..11 {
            let pf = p as f32;
            let n = pf / 11.0 * PI * 2.0;
            let el = 0.35 + wl(pf + 3.0) * 0.5;
            let j = 0.135;
            let l = n.cos() * el.sin() * j - 0.02;
            if !(l > 0.06) || !(el > 0.6) {
                b.et(head, oa(0.05 + wl(pf) * 0.012, 0), hairm, n.sin() * el.sin() * j * 0.95, 0.15 + el.cos() * j * 1.05, l, true);
            }
        }
    }
    if e.hair == "slick" {
        cap_hair(b, 0.62);
        b.et(head, oa(0.06, 0).scale(1.5, 0.7, 1.0), hairm, 0.02, 0.29, 0.06, true);
    }
    if e.hair == "long" {
        b.et(head, tn(0.24, 0.38, 0.07), hairm, 0.0, 0.04, -0.09, true);
        for side in [-1.0f32, 1.0] {
            b.et(head, tn(0.04, 0.3, 0.12), hairm, side * 0.112, 0.06, -0.02, true);
        }
    }
    if e.hair == "bun" {
        b.et(head, oa(0.062, 1), hairm, 0.0, 0.28, -0.09, true);
    }
    if e.beard {
        b.et(head, Geometry::sphere_full(0.13, 7, 5, 0.0, PI * 2.0, PI * 0.55, PI * 0.45).scale(0.9, 1.05, 0.98), hairm, 0.0, 0.11, 0.0, true);
        b.et(head, tn(0.075, 0.02, 0.02), hairm, 0.0, 0.085, 0.12, true);
    }
    if e.glasses {
        for side in [-1.0f32, 1.0] {
            b.et(head, Geometry::torus(0.03, 0.006, 3, 8, PI * 2.0), dark, side * 0.042, 0.152, 0.118, false);
        }
        b.et(head, tn(0.025, 0.006, 0.006), dark, 0.0, 0.155, 0.12, false);
    }
    if let Some(cap) = e.cap {
        let cm = b.m(cap);
        b.et(head, cyl(0.132, 0.138, 0.085, 8), cm, 0.0, 0.26, -0.005, true);
        b.et(head, tn(0.2, 0.015, 0.12), cm, 0.0, 0.225, 0.12, true);
    }
    let sleeve = if e.top == "vest" { under } else { topm };
    let tee = e.top == "tee";
    let coat = open && e.top == "coat";
    let arm = |b: &mut B, side: f32| {
        let sh = b.g(torso);
        b.s[sh].position.set(side * 0.235, 0.56, 0.0);
        let sm = if coat { topm } else { sleeve };
        b.et(sh, oa(0.075, 0), sm, 0.0, 0.0, 0.0, true);
        if tee {
            b.et(sh, xf(0.066, 0.06, 0.14), sleeve, 0.0, 0.0, 0.0, true);
            b.et(sh, xf(0.048, 0.045, 0.3), skin, 0.0, 0.0, 0.0, true);
        } else {
            b.et(sh, xf(0.06, 0.052, 0.3), sm, 0.0, 0.0, 0.0, true);
        }
        let el = b.g(sh);
        b.s[el].position.y = -0.3;
        b.et(el, xf(if tee { 0.045 } else { 0.052 }, 0.04, 0.27), if tee { skin } else { sm }, 0.0, 0.0, 0.0, true);
        let hand = b.g(el);
        b.s[hand].position.y = -0.3;
        b.et(hand, oa(0.046, 0).scale(0.8, 1.1, 0.9), skin, 0.0, 0.0, 0.0, true);
        (Arm { sh, el }, hand)
    };
    let (arm_l, _) = arm(b, -1.0);
    let (arm_r, hand) = arm(b, 1.0);
    let cup = b.g(hand);
    let (c1, c2, c3) = (b.m("#F0ECE4"), b.m("#8A5A34"), b.m("#FFFFFF"));
    b.et(cup, cyl(0.036, 0.03, 0.1, 8), c1, 0.0, 0.0, 0.0, true);
    b.et(cup, cyl(0.037, 0.034, 0.04, 8), c2, 0.0, -0.005, 0.0, true);
    b.et(cup, cyl(0.038, 0.038, 0.012, 8), c3, 0.0, 0.055, 0.0, true);
    b.s[cup].position.set(0.0, -0.02, 0.05);
    let phone = b.g(hand);
    let (p1, p2) = (b.m("#16161A"), b.basic("#7FB8FF"));
    b.et(phone, tn(0.075, 0.15, 0.012), p1, 0.0, 0.0, 0.0, true);
    b.et(phone, tn(0.065, 0.13, 0.002), p2, 0.0, 0.0, 0.007, false);
    b.s[phone].position.set(0.0, -0.03, 0.05);
    b.s[phone].rotation.x = -1.2;
    let glass = b.g(hand);
    let gm = b.it("#C9862E", None, false, 0.8);
    b.et(glass, cyl(0.036, 0.03, 0.12, 8), gm, 0.0, 0.0, 0.0, true);
    b.s[glass].position.set(0.0, -0.02, 0.05);
    Rig { root, hips, torso, head, arm_l, arm_r, eyes, brow_l: brows[0], brow_r: brows[1], mouth, cup, phone, glass }
}

/// `oR`: a boxy car.
fn car(b: &mut B, p: NodeId, color: &str) -> NodeId {
    let t = b.g(p);
    let n = b.m(color);
    b.et(t, tn(4.0, 0.55, 1.8), n, 0.0, 0.55, 0.0, true);
    b.et(t, tn(2.1, 0.5, 1.6), n, -0.2, 1.05, 0.0, true);
    let win = b.m("#202830");
    b.et(t, tn(2.0, 0.42, 1.62), win, -0.2, 1.06, 0.0, false);
    let tyre = b.m("#1A1A1C");
    for x in [-1.3, 1.3] {
        for z in [-0.85, 0.85] {
            b.et(t, Geometry::cylinder(0.34, 0.34, 0.24, 10).rotate_x(PI / 2.0), tyre, x, 0.34, z, true);
        }
    }
    let lamp = b.basic("#FFF2C0");
    b.et(t, tn(0.05, 0.14, 0.4), lamp, 2.0, 0.65, 0.55, false);
    b.et(t, tn(0.05, 0.14, 0.4), lamp, 2.0, 0.65, -0.55, false);
    t
}

/// `M3`: a potted plant.
fn plant(b: &mut B, p: NodeId, x: f32, z: f32) {
    let n = b.g(p);
    let pot = b.m("#8A5A3C");
    let leaf = b.m("#3F6B3A");
    b.et(n, cyl(0.2, 0.15, 0.4, 7), pot, 0.0, 0.2, 0.0, true);
    for s in 0..6 {
        let sf = s as f32;
        b.et(n, oa(0.2 + wl(sf) * 0.05, 0), leaf, (sf * 2.0).sin() * 0.15, 0.6 + sf * 0.12, (sf * 2.0).cos() * 0.12, true);
    }
    b.s[n].position.set(x, 0.0, z);
}

struct Env<'a> {
    time: &'a str,
    practical: f32,
    t: f32,
}

/// A lamp: glowing mesh plus a point light (`s` in `Gfe`).
#[allow(clippy::too_many_arguments)]
fn practical(b: &mut B, env: &Env, p: NodeId, x: f32, y: f32, z: f32, color: &str, power: f32, g: Geometry, always: bool) {
    let on = always || env.time != "day";
    let glow = b.basic(if on { "#FFE2A0" } else { "#8A8578" });
    b.et(p, g, glow, x, y, z, false);
    let i = if on { (if always { 1.0 } else { env.practical }) * (1.0 + ua(env.t * 9.0 + x) * 0.04) } else { 0.0 };
    if i > 0.0 {
        b.point(p, color, power * i, 7.0, 1.6, x, y - 0.1, z + 0.2);
    }
}

/// `a` in `Gfe`: floor, back and side walls and a skirting board.
fn room(b: &mut B, r: NodeId, wall: &str, floor: &str) {
    let fm = b.m(floor);
    let f = b.et(r, Geometry::plane(14.0, 10.0, 1, 1), fm, 0.0, 0.0, 0.0, true);
    b.s[f].rotation.x = -PI / 2.0;
    let wm = b.m(wall);
    b.et(r, tn(12.0, 4.0, 0.2), wm, 0.0, 2.0, -3.1, true);
    b.et(r, tn(0.2, 4.0, 8.0), wm, -4.2, 2.0, 0.0, true);
    b.et(r, tn(0.2, 4.0, 8.0), wm, 4.2, 2.0, 0.0, true);
    let sk = b.m("#F0EAE0");
    b.et(r, tn(12.0, 0.12, 0.06), sk, 0.0, 0.06, -2.98, true);
}

fn window_mat(b: &mut B, env: &Env, color: &str) -> MatId {
    b.s.material(Material::lambert(Color::css(color)).flat().emissive(Color::css("#FFC870"), if env.time == "day" { 0.0 } else { 0.85 }))
}

/// `Gfe` for one set.
fn build_set(b: &mut B, set: &str, env: &Env) {
    let root = b.s.root();
    let r = b.g(root);
    match set {
        "office" => {
            room(b, r, "#D8D3CA", "#5A6474");
            let blind = tex(32, 64, [8.0, 1.0], |c| {
                c.set_fill_style("#E8EEF2");
                c.fill_rect(0.0, 0.0, 32.0, 64.0);
                c.set_fill_style("#B8C2CA");
                for h in (0..64).step_by(4) {
                    c.fill_rect(0.0, h as f32, 32.0, 1.0);
                }
            });
            let bm = b.s.material(Material::basic(Color::css("#DCE6EE")).map(blind));
            b.et(r, tn(8.0, 1.7, 0.05), bm, 0.0, 2.0, -2.98, false);
            for (x, z) in [(-2.2, -1.4), (2.2, -1.8)] {
                let (d, l, k, s, ch) = (b.m("#C9B898"), b.m("#9A9088"), b.m("#18181C"), b.basic("#6FA8E8"), b.m("#2A2C34"));
                b.et(r, tn(1.5, 0.06, 0.75), d, x, 0.75, z, true);
                for u in [-0.68, 0.68] {
                    b.et(r, tn(0.05, 0.75, 0.6), l, x + u, 0.375, z, true);
                }
                b.et(r, tn(0.6, 0.36, 0.04), k, x, 1.05, z - 0.15, true);
                b.et(r, tn(0.54, 0.3, 0.01), s, x, 1.05, z - 0.125, false);
                b.et(r, tn(0.06, 0.2, 0.06), k, x, 0.85, z - 0.15, true);
                b.et(r, tn(0.5, 0.08, 0.5), ch, x, 0.48, z + 0.6, true);
                b.et(r, tn(0.5, 0.55, 0.08), ch, x, 0.8, z + 0.85, true);
            }
            let wh = b.basic("#FFFFFF");
            for x in [-2.0, 2.0] {
                b.et(r, tn(1.3, 0.04, 0.6), wh, x, 3.6, -0.5, false);
            }
            plant(b, r, 3.2, -2.4);
            plant(b, r, -3.4, -2.2);
            b.point(r, "#FFFFFF", 0.9, 9.0, 1.4, 0.0, 3.4, 0.0);
        }
        "street" => {
            let road = b.m("#3E4046");
            let o = b.et(r, Geometry::plane(40.0, 20.0, 1, 1), road, 0.0, -0.12, 0.0, true);
            b.s[o].rotation.x = -PI / 2.0;
            let walk = b.m("#A8A296");
            b.et(r, tn(40.0, 0.12, 5.0), walk, 0.0, -0.06, -0.8, true);
            for h in -3..=3 {
                let hf = h as f32;
                let u = 7.0 + wl(hf + 9.0) * 3.0;
                let k = (h + 3) as usize;
                let facade = tex(64, 128, [1.0, 1.0], |c| {
                    c.set_fill_style(["#C8B8A0", "#B87858", "#8A9AA8", "#D8CCB0"][k % 4]);
                    c.fill_rect(0.0, 0.0, 64.0, 128.0);
                    for f in 0..4 {
                        for p in 0..2 {
                            c.set_fill_style("#2A3038");
                            c.fill_rect(8.0 + p as f32 * 30.0, 10.0 + f as f32 * 26.0, 18.0, 18.0);
                        }
                    }
                    c.set_fill_style("#1E2228");
                    c.fill_rect(6.0, 112.0, 52.0, 16.0);
                });
                let fm = b.s.material(Material::lambert(Color::WHITE).map(facade));
                b.et(r, tn(3.6, u, 1.0), fm, hf * 3.7, u / 2.0 - 0.1, -4.2, true);
                let wm = window_mat(b, env, "#2A3038");
                b.et(r, tn(3.0, 1.5, 0.06), wm, hf * 3.7, 1.0, -3.68, true);
            }
            let cr = car(b, r, "#B8BCC4");
            b.s[cr].position.set(2.6, -0.12, -2.6);
            let pole = b.m("#2A2C30");
            b.et(r, cyl(0.05, 0.07, 4.0, 6), pole, -2.6, 2.0, -2.9, true);
            practical(b, env, r, -2.6, 4.0, -2.9, "#FFE0A0", 1.5, tn(0.4, 0.15, 0.3), false);
            let (tr, lf) = (b.m("#5A3E2A"), b.m("#4A7038"));
            for x in [-4.5, 5.2] {
                b.et(r, cyl(0.08, 0.1, 2.2, 6), tr, x, 1.1, -2.9, true);
                b.et(r, oa(0.9, 0), lf, x, 2.6, -2.9, true);
            }
        }
        "living" => {
            room(b, r, "#C8B494", "#7A5A40");
            let rug = b.m("#8A3A34");
            b.et(r, tn(3.2, 0.01, 2.2), rug, 0.0, 0.006, -0.6, false);
            let so = b.m("#5E4A6A");
            b.et(r, tn(2.4, 0.45, 0.95), so, 0.0, 0.225, -2.35, true);
            b.et(r, tn(2.4, 0.7, 0.25), so, 0.0, 0.6, -2.75, true);
            for x in [-1.25, 1.25] {
                b.et(r, tn(0.25, 0.65, 0.95), so, x, 0.33, -2.35, true);
            }
            let cu = b.m("#6E5A7A");
            for x in [-0.6, 0.6] {
                b.et(r, tn(0.7, 0.18, 0.6), cu, x, 0.54, -2.3, true);
            }
            let wm = window_mat(b, env, "#1E2A44");
            b.et(r, tn(1.3, 1.3, 0.06), wm, -2.6, 1.9, -2.98, true);
            let st = b.m("#2A2420");
            b.et(r, cyl(0.03, 0.03, 1.6, 6), st, 2.3, 0.8, -2.5, true);
            practical(b, env, r, 2.3, 1.7, -2.5, "#FFD08A", 1.6, Geometry::cylinder_full(0.16, 0.26, 0.3, 8, 1, true, 0.0, PI * 2.0), true);
            for (x, col) in [(-0.6, "#3A5A6A"), (0.7, "#8A6A3A")] {
                let pm = b.m(col);
                b.et(r, tn(0.6, 0.45, 0.04), st, x, 2.1, -2.98, true);
                b.et(r, tn(0.52, 0.37, 0.01), pm, x, 2.1, -2.955, false);
            }
            plant(b, r, -3.3, -2.3);
        }
        "party" => {
            room(b, r, "#E4D4C2", "#B09070");
            let cols = ["#D4AF37", "#F2F0EA", "#B8BCC4", "#D4AF37"];
            let string = b.m("#DDDDDD");
            for k in 0..9 {
                let kf = k as f32;
                let h = (if k < 5 { -1.0 } else { 1.0 }) * (1.4 + wl(kf) * 0.5) + (k % 2) as f32 * 0.3;
                let u = 1.7 + wl(kf + 4.0) * 0.8;
                let z = -1.8 - wl(kf + 7.0) * 0.8;
                let bm = b.it(cols[k % 4], Some("#221A0A"), false, 1.0);
                b.et(r, oa(0.2, 1).scale(1.0, 1.15, 1.0), bm, h, u, z, true);
                b.et(r, cyl(0.004, 0.004, u - 0.9, 3), string, h, (u + 0.9) / 2.0 - 0.2, z, false);
            }
            let cloth = b.m("#7A1E24");
            b.et(r, tn(1.8, 0.05, 0.8), cloth, -2.1, 0.76, -1.9, true);
            b.et(r, tn(1.8, 0.7, 0.02), cloth, -2.1, 0.4, -1.5, true);
            let gl = b.it("#E8E8F0", None, false, 0.75);
            for k in 0..6 {
                b.et(r, cyl(0.035, 0.028, 0.1, 7), gl, -2.7 + k as f32 * 0.12, 0.83, -2.0, true);
            }
            let (bowl, food) = (b.m("#F2F0EA"), b.m("#E0B050"));
            b.et(r, Geometry::sphere_full(0.18, 7, 3, 0.0, PI * 2.0, PI / 2.0, PI / 2.0), bowl, -1.6, 0.96, -1.9, true);
            b.et(r, oa(0.14, 0), food, -1.6, 0.92, -1.9, true);
            for k in 0..=12 {
                let h = k as f32 / 12.0;
                let fm = b.m(["#C0392B", "#F2C230", "#2F6FD6"][k % 3]);
                b.et(r, Geometry::cone(0.12, 0.22, 3).rotate_x(PI), fm, -3.5 + h * 7.0, 3.0 - (PI * h).sin() * 0.4, -2.9, false);
            }
            practical(b, env, r, 0.0, 3.6, -1.0, "#FFF0D8", 1.2, tn(0.8, 0.05, 0.4), true);
        }
        "bar" => {
            room(b, r, "#3A2622", "#2A1C18");
            let shelf = b.m("#5A3A24");
            for l in [1.3f32, 1.75, 2.2] {
                b.et(r, tn(5.0, 0.05, 0.3), shelf, 0.0, l, -2.85, true);
                for k in 0..18 {
                    let kf = k as f32;
                    let col = ["#2E6B3A", "#9A5A1E", "#D8E0E0", "#6A1E2A"][(wl(kf + l * 10.0) * 4.0).floor() as usize % 4];
                    let u = 0.25 + wl(kf * 3.0 + l) * 0.1;
                    let bm = b.it(col, Some("#1A1008"), false, 1.0);
                    b.et(r, cyl(0.045, 0.05, u, 7), bm, -2.3 + kf * 0.27, l + u / 2.0 + 0.025, -2.85, true);
                }
            }
            let (ct, top) = (b.m("#4A2C1C"), b.m("#2A1810"));
            b.et(r, tn(5.0, 1.05, 0.7), ct, 0.0, 0.52, -2.0, true);
            b.et(r, tn(5.1, 0.06, 0.8), top, 0.0, 1.07, -2.0, true);
            let (pink, cyan) = (b.basic("#FF5AA8"), b.basic("#5AD8FF"));
            b.et(r, Geometry::torus(0.35, 0.035, 4, 16, PI * 2.0), pink, 2.6, 2.9, -2.95, false);
            b.et(r, tn(0.9, 0.08, 0.03), cyan, -2.4, 3.0, -2.95, false);
            let metal = b.m("#8A8A8A");
            for x in [-1.6, -0.5, 0.6, 1.7] {
                b.et(r, cyl(0.2, 0.2, 0.06, 8), top, x, 0.75, -1.4, true);
                b.et(r, cyl(0.03, 0.03, 0.75, 6), metal, x, 0.375, -1.4, true);
            }
            for x in [-1.2, 1.2] {
                practical(b, env, r, x, 3.2, -1.6, "#FFB060", 1.4, Geometry::cylinder_full(0.0, 0.2, 0.2, 8, 1, true, 0.0, PI * 2.0), true);
            }
        }
        "garage" => {
            room(b, r, "#A8A090", "#86847E");
            let peg = tex(64, 32, [1.0, 1.0], |c| {
                c.set_fill_style("#C8A878");
                c.fill_rect(0.0, 0.0, 64.0, 32.0);
                c.set_fill_style("#9A7E58");
                for u in (2..64).step_by(4) {
                    for f in (2..32).step_by(4) {
                        c.fill_rect(u as f32, f as f32, 1.0, 1.0);
                    }
                }
            });
            let pm = b.s.material(Material::lambert(Color::WHITE).map(peg));
            b.et(r, tn(2.4, 1.2, 0.04), pm, -2.0, 1.7, -2.97, true);
            let tool = b.m("#3A3A40");
            for h in 0..6 {
                b.et(r, tn(0.05, 0.3 + wl(h as f32) * 0.2, 0.03), tool, -2.9 + h as f32 * 0.35, 1.7, -2.93, true);
            }
            let (bench, chest) = (b.m("#6A4A2E"), b.m("#7A2A2A"));
            b.et(r, tn(2.4, 0.08, 0.7), bench, -2.0, 0.92, -2.55, true);
            b.et(r, tn(2.3, 0.88, 0.6), chest, -2.0, 0.44, -2.55, true);
            let cr = car(b, r, "#8A2A26");
            b.s[cr].position.set(2.3, 0.0, -2.0);
            b.s[cr].rotation.y = -0.35;
            let hood = b.m("#8A2A26");
            let hn = b.et(r, tn(1.1, 0.05, 1.7), hood, 4.0, 1.25, -1.35, true);
            b.s[hn].rotation.z = -1.0;
            for (x, col) in [(3.6, "#2F5FA8"), (-3.4, "#A83A2F")] {
                let m = b.m(col);
                b.et(r, cyl(0.3, 0.3, 0.9, 10), m, x, 0.45, -2.6, true);
            }
            for x in [-1.5, 1.5] {
                practical(b, env, r, x, 3.6, -0.8, "#F0F6FF", 1.0, tn(1.2, 0.05, 0.15), true);
            }
        }
        _ => {
            let floor = tex(64, 64, [14.0, 10.0], |h| {
                h.set_fill_style("#9A8E80");
                h.fill_rect(0.0, 0.0, 64.0, 64.0);
                h.set_stroke_style("#7E7366");
                h.set_line_width(2.0);
                for u in (0..=64).step_by(16) {
                    let u = u as f32;
                    h.begin_path();
                    h.move_to(0.0, u);
                    h.line_to(64.0, u);
                    h.move_to(u, 0.0);
                    h.line_to(u, 64.0);
                    h.stroke();
                }
            });
            let fm = b.s.material(Material::lambert(Color::WHITE).map(floor));
            let l = b.et(r, Geometry::plane(30.0, 20.0, 1, 1), fm, 0.0, 0.0, 0.0, true);
            b.s[l].rotation.x = -PI / 2.0;
            let brick = tex(64, 64, [8.0, 4.0], |h| {
                h.set_fill_style("#A0583E");
                h.fill_rect(0.0, 0.0, 64.0, 64.0);
                h.set_fill_style("#7A3E2C");
                for u in 0..8 {
                    h.fill_rect(0.0, u as f32 * 8.0, 64.0, 1.0);
                    let mut f = (u % 2) * 8;
                    while f < 64 {
                        h.fill_rect(f as f32, u as f32 * 8.0, 1.0, 8.0);
                        f += 16;
                    }
                }
            });
            let bm = b.s.material(Material::lambert(Color::WHITE).map(brick));
            b.et(r, tn(16.0, 6.0, 0.4), bm, 0.0, 3.0, -3.4, true);
            let sill = b.m("#E8E0D0");
            for x in [-3.0, 3.0] {
                let wm = window_mat(b, env, "#2E2A28");
                b.et(r, tn(1.3, 1.8, 0.06), wm, x, 1.9, -3.18, true);
                b.et(r, tn(1.45, 0.1, 0.12), sill, x, 0.95, -3.14, true);
            }
            let door = b.m("#3A2A20");
            b.et(r, tn(1.3, 2.3, 0.06), door, 0.0, 1.15, -3.18, true);
            let (hedge, leaf) = (b.m("#3E6B34"), b.m("#4A7A3E"));
            for x in [-2.4f32, 2.5] {
                b.et(r, tn(1.8, 0.9, 0.7), hedge, x, 0.45, -2.5, true);
                for u in 0..5 {
                    let uf = u as f32;
                    b.et(r, oa(0.3, 0), leaf, x - 0.7 + uf * 0.35, 0.9, -2.5 + uf.sin() * 0.1, true);
                }
            }
            let (tt, iron, cupm) = (b.m("#E6E2DA"), b.m("#2A2A2A"), b.m("#F4F0E8"));
            for (x, z) in [(-1.7, 0.7), (1.9, -1.0), (-2.6, -1.4)] {
                b.et(r, cyl(0.42, 0.42, 0.04, 10), tt, x, 0.74, z, true);
                b.et(r, cyl(0.03, 0.03, 0.72, 6), iron, x, 0.37, z, true);
                b.et(r, cyl(0.22, 0.25, 0.03, 8), iron, x, 0.015, z, true);
                b.et(r, cyl(0.04, 0.035, 0.08, 8), cupm, x + 0.12, 0.8, z + 0.05, true);
            }
            let on = env.time != "day";
            let bulb = b.basic(if on { "#FFE2A0" } else { "#8A8578" });
            for h in 0..=16 {
                let u = h as f32 / 16.0;
                let x = -5.0 + u * 10.0;
                let y = 3.3 - (PI * u).sin() * 0.7;
                b.et(r, oa(0.05, 0), bulb, x, y, -2.6, false);
                if h % 4 == 2 && on {
                    b.point(r, "#FFD08A", 0.6 * env.practical * (1.0 + ua(env.t * 9.0 + x) * 0.04), 5.0, 1.6, x, y - 0.2, -2.3);
                }
            }
        }
    }
}

// ───────────────────────── poses (`rR`) ─────────────────────────

#[derive(Clone, Copy)]
struct Pose {
    lean: f32,
    twist: f32,
    hp: f32,
    hy: f32,
    hr: f32,
    l: [f32; 3],
    r: [f32; 3],
    bob: f32,
    sway: f32,
    brow: f32,
    brow_up: f32,
    wide: f32,
    open: f32,
    tilt: f32,
}

fn pose(m: &str, local: f32, n: f32, seed: f32) -> Pose {
    let a = n + seed;
    let mut i = Pose { lean: ua(a * 1.6) * 1.2, twist: 0.0, hp: 0.0, hy: ua(a * 0.45) * 3.0, hr: 0.0, l: [4.0, 7.0, 10.0], r: [4.0, 7.0, 10.0], bob: 0.0, sway: ua(a * 0.7) * 0.012, brow: 0.0, brow_up: 0.0, wide: 1.0, open: 0.0, tilt: 0.0 };
    match m {
        "talk" => {
            i.r = [38.0 + ua(a * 3.1) * 9.0, 14.0, 72.0 + ua(a * 4.7) * 20.0];
            i.l = [22.0 + ua(a * 2.3 + 1.0) * 7.0, 10.0, 52.0 + ua(a * 3.3) * 10.0];
            i.hp = ua(a * 3.7) * 3.0;
        }
        "laugh" => {
            i.l = [32.0, 14.0, 100.0];
            i.r = [32.0, 14.0, 100.0];
            i.hp = -16.0 + ua(a * 14.0) * 6.0;
            i.lean = -4.0 + ua(a * 14.0) * 3.0;
            i.bob = ua(a * 14.0).abs() * 0.012;
            i.open = 0.8;
            i.brow_up = 0.4;
        }
        "shock" => {
            i.lean = -7.0;
            i.hp = -9.0;
            i.l = [42.0, 28.0, 82.0];
            i.r = [42.0, 28.0, 82.0];
            i.wide = 1.45;
            i.open = 0.75;
            i.brow_up = 1.0;
        }
        "shrug" => {
            i.l = [18.0, 34.0, 100.0];
            i.r = [18.0, 34.0, 100.0];
            i.hr = 10.0;
            i.brow_up = 0.8;
            i.tilt = 0.25;
            i.bob = (local * 4.0).min(1.0) * 0.015;
        }
        "point" => {
            i.r = [86.0, 6.0, 6.0];
            i.lean = 3.0;
            i.brow = 0.4;
        }
        "facepalm" => {
            i.r = [90.0, -26.0, 122.0];
            i.hp = 16.0;
            i.lean = 6.0;
            i.brow = -0.6;
        }
        "cross" => {
            i.l = [36.0, -34.0, 112.0];
            i.r = [44.0, -30.0, 104.0];
            i.hr = -5.0;
            i.brow = 0.3;
        }
        "drink" => {
            i.r = [76.0, -12.0, 128.0 - ua(a * 1.2) * 6.0];
            i.hp = -6.0;
        }
        "nod" => {
            i.hp = 6.0 + ua(a * 7.0) * 9.0;
            i.tilt = 0.15;
        }
        "angry" => {
            i.lean = 8.0;
            i.hp = 4.0;
            i.l = [18.0, 20.0, 48.0 + ua(a * 30.0) * 6.0];
            i.r = [18.0, 20.0, 48.0 + ua(a * 30.0 + 1.0) * 6.0];
            i.brow = 1.0;
            i.open = 0.25;
        }
        "sad" => {
            i.lean = 6.0;
            i.hp = 20.0;
            i.l = [2.0, 4.0, 6.0];
            i.r = [2.0, 4.0, 6.0];
            i.brow = -1.0;
        }
        "smirk" => {
            i.hr = 7.0;
            i.hp = -3.0;
            i.l = [10.0, 40.0, 98.0];
            i.tilt = 0.32;
            i.brow = 0.2;
        }
        "wave" => {
            i.r = [12.0, 158.0, 30.0 + ua(a * 9.0) * 28.0];
            i.tilt = 0.1;
            i.brow_up = 0.4;
        }
        "think" => {
            i.r = [80.0, -20.0, 126.0];
            i.hr = -8.0;
            i.hy += 8.0;
            i.brow = 0.25;
        }
        "phone" => {
            i.r = [56.0, -14.0, 96.0];
            i.hp = 18.0;
        }
        _ => {}
    }
    i
}

fn blend_pose(e: Pose, t: Pose, n: f32) -> Pose {
    let s = |a: f32, b: f32| a + (b - a) * n;
    let v = |a: [f32; 3], b: [f32; 3]| [s(a[0], b[0]), s(a[1], b[1]), s(a[2], b[2])];
    Pose {
        lean: s(e.lean, t.lean),
        twist: s(e.twist, t.twist),
        hp: s(e.hp, t.hp),
        hy: s(e.hy, t.hy),
        hr: s(e.hr, t.hr),
        l: v(e.l, t.l),
        r: v(e.r, t.r),
        bob: s(e.bob, t.bob),
        sway: s(e.sway, t.sway),
        brow: s(e.brow, t.brow),
        brow_up: s(e.brow_up, t.brow_up),
        wide: s(e.wide, t.wide),
        open: s(e.open, t.open),
        tilt: s(e.tilt, t.tilt),
    }
}

/// `Hfe`: springy blend.
fn springy(e: f32) -> f32 {
    if e >= 1.0 { 1.0 } else { 1.0 - (e * -5.0).exp() * (e * 6.0).cos() * (1.0 - e) }
}

struct Actor {
    mv: String,
    from: Option<String>,
    blend: f32,
    local: f32,
    talk: f32,
    blink: bool,
    x: f32,
    z: f32,
    yaw: f32,
    prop: String,
    seed: f32,
}

/// `Vfe`.
fn pose_rig(b: &mut B, e: &Rig, t: &Actor, n: f32) {
    let s = pose(&t.mv, t.local, n, t.seed);
    let i = match &t.from {
        Some(f) if t.blend < 1.0 => blend_pose(pose(f, t.local, n, t.seed), s, springy(t.blend)),
        _ => s,
    };
    b.s[e.root].position.set(t.x, 0.0, t.z);
    b.s[e.root].rotation.y = t.yaw * ZL;
    b.s[e.hips].position.set(i.sway, 0.98 + i.bob, 0.0);
    b.s[e.torso].rotation.set(i.lean * ZL, i.twist * ZL, 0.0);
    b.s[e.head].rotation.set(i.hp * ZL, i.hy * ZL, i.hr * ZL);
    for (arm, side, c) in [(&e.arm_l, -1.0, i.l), (&e.arm_r, 1.0, i.r)] {
        b.s[arm.sh].rotation.set(-c[0] * ZL, 0.0, side * c[1] * ZL);
        b.s[arm.el].rotation.set(-c[2] * ZL, 0.0, 0.0);
    }
    for o in &e.eyes {
        b.s[*o].scale = vec3(i.wide, if t.blink { 0.12 } else { i.wide }, 1.0);
    }
    for (br, k) in [(e.brow_l, -0.35), (e.brow_r, 0.35)] {
        b.s[br].position.y = 0.188 + i.brow_up * 0.014;
        b.s[br].rotation.z = i.brow * k;
    }
    let r = i.open.max(t.talk);
    b.s[e.mouth].scale = vec3(if i.open > 0.6 && t.mv == "shock" { 0.75 } else { 0.9 }, 1.0 + r * 2.3, 1.0);
    b.s[e.mouth].rotation.z = i.tilt;
    for (node, kind) in [(e.cup, "cup"), (e.phone, "phone"), (e.glass, "glass")] {
        b.s[node].visible = t.prop == kind || (t.mv == "phone" && kind == "phone" && t.prop.is_empty());
    }
}

struct Cam {
    pos: Vec3,
    at: Vec3,
    fov: f32,
}

/// `Yfe`: build, light and render the set.
fn render_world(set: &str, time: &str, t: f32, looks: &[Look], actors: &[Actor], cam: &Cam, hd: bool) -> Pixmap {
    let (sky, ground, hemi, key, power, at, clear, prac) = match time {
        "evening" => ("#D8A8B8", "#3A2A2A", 0.6f32, "#FFB070", 1.6, [-5.0, 2.6, 4.0], "#E3A07C", 0.8),
        "night" => ("#46567E", "#141420", 0.42, "#8FA8E0", 0.45, [-3.0, 6.0, 3.0], "#0E1220", 1.4),
        _ => ("#DDE6F0", "#6B5B4A", 0.95, "#FFF1DC", 1.7, [3.0, 6.0, 5.0], "#BFD4E6", 0.2),
    };
    let indoor = ["office", "living", "party", "bar", "garage"].contains(&set);
    let mut b = B { s: Scene::new(), mats: HashMap::new() };
    let root = b.s.root();
    b.s.fog = Some(Fog::Linear { color: Color::css(if indoor { "#2A2420" } else { clear }), near: if indoor { 14.0 } else { 12.0 }, far: 40.0 });
    b.s.light(
        root,
        Light::Hemisphere {
            sky: Color::css(if indoor && time == "day" { "#F2EAE0" } else { sky }),
            ground: Color::css(ground),
            intensity: if indoor { if time == "night" { 0.7 } else { f32::max(hemi, 0.6) } } else { hemi },
        },
    );
    let k = b.s.light(
        root,
        Light::Directional {
            color: Color::css(if indoor { if time == "night" { "#FFC890" } else { "#FFE8D0" } } else { key }),
            intensity: if indoor { if time == "night" { 0.85 } else { 1.1 } } else { power },
            target: vec3(0.0, 1.0, 0.0),
            shadow: Shadow { map_size: 1024, left: -5.0, right: 5.0, top: 5.0, bottom: -5.0, far: 30.0, bias: -0.0015, ..Default::default() },
        },
    );
    b.s[k].position.set(at[0], at[1], at[2]);
    b.s[k].cast_shadow = true;
    let fill = b.s.light(
        root,
        Light::Directional {
            color: Color::css(if time == "night" && !indoor { "#B8C8F0" } else { "#FFE6CC" }),
            intensity: if time == "day" { if indoor { 0.35 } else { 0.2 } } else if indoor { 0.75 } else { 0.6 },
            target: cam.at,
            shadow: Shadow::default(),
        },
    );
    b.s[fill].position = vec3(cam.pos.x + 0.4, cam.pos.y + 0.8, cam.pos.z);
    let env = Env { time, practical: prac, t };
    build_set(&mut b, set, &env);
    for (look, a) in looks.iter().zip(actors) {
        let rig = build_rig(&mut b, look);
        pose_rig(&mut b, &rig, a, t);
    }
    let (w, h) = if hd { (720, 1280) } else { (360, 640) };
    let mut c = PerspectiveCamera::new(cam.fov, 9.0 / 16.0, 0.05, 80.0);
    c.position = cam.pos;
    c.look_at(cam.at);
    let mut r = Renderer::new(w, h);
    r.supersample = if hd { 2 } else { 1 };
    r.vertex_snap = !hd;
    r.grit = if hd { 0.0 } else { 0.2 };
    r.set_clear_color(Color::css(clear), 1.0);
    r.shadows = true;
    r.shadow_type = ShadowType::Pcf;
    r.render(&b.s, &c)
}

// ───────────────────────── shots ─────────────────────────

const HEAD_Y: f32 = 1.79;

fn speaker(b: &Beat) -> usize {
    if b.has_tag("who=c") { 2 } else if b.has_tag("who=b") { 1 } else { 0 }
}

/// `Qfe`: blocking for 1–3 people (x, z, yaw).
fn blocking(n: usize) -> Vec<(f32, f32, f32)> {
    match n {
        1 => vec![(0.0, 0.0, 0.0)],
        2 => vec![(-0.52, 0.0, 44.0), (0.52, 0.0, -44.0)],
        _ => vec![(-0.8, 0.15, 40.0), (0.0, -0.25, 0.0), (0.8, 0.15, -40.0)],
    }
}

/// `Zfe`: the last other speaker before beat `t`.
fn last_other(e: &[Beat], t: usize, n: usize) -> i32 {
    (0..t).rev().map(|s| speaker(&e[s])).find(|s| *s != n).map_or(-1, |s| s as i32)
}

/// `Jfe`: the automatic shot order.
fn auto_shot(e: &[Beat], t: usize, n: usize) -> &'static str {
    let wide2 = if n > 2 { "group" } else { "two" };
    if t == 0 {
        return wide2;
    }
    let (s, i) = (speaker(&e[t]), speaker(&e[t - 1]));
    if n == 1 {
        ["close", "low", "close", "wide"][t % 4]
    } else if s != i {
        if t % 3 == 2 { "close" } else { "ots" }
    } else if t % 4 == 3 {
        wide2
    } else if t % 2 == 1 {
        "close"
    } else {
        "low"
    }
}

/// `epe`: camera for a shot.
fn camera_for(e: &str, t: &[(f32, f32, f32)], n: usize, s: f32, i: f32, push: bool, r: i32) -> Cam {
    let o = t.len();
    let l = |w: usize| vec3(t[w].0, HEAD_Y, t[w].1);
    let c = l(n.min(o - 1));
    let h = if o > 1 {
        let k = if r != n as i32 && r >= 0 && (r as usize) < o { r as usize } else if n == 0 || n == 2 { 1 } else { 0 };
        Some(l(k))
    } else {
        None
    };
    let u = |w: f32| w * (s * 0.37).sin() + w * 0.5 * (s * 0.91).sin();
    let f = if push { 1.0 - kit::ease_in_out(i) * 0.16 } else { 1.0 };
    match (e, h) {
        ("close", _) => {
            let w = t[n.min(o - 1)].2 * PI / 180.0;
            let y = w.sin() * 0.6;
            let b = w.cos() * 0.6 + 0.8;
            let v = y.hypot(b);
            let x = f * 1.5;
            Cam { pos: vec3(c.x + y / v * x + u(0.01), c.y + 0.02, c.z + b / v * x), at: vec3(c.x, c.y - 0.13, c.z), fov: 30.0 }
        }
        ("ots", Some(h)) => {
            let (w, y) = (h.x - c.x, h.z - c.z);
            let b = w.hypot(y);
            let b = if b == 0.0 { 1.0 } else { b };
            let v = f * 0.85;
            Cam { pos: vec3(h.x + w / b * v + u(0.008), h.y + 0.1, h.z + y / b * v + 0.55), at: vec3(c.x, c.y - 0.16, c.z), fov: 34.0 }
        }
        ("low", _) => Cam { pos: vec3(c.x + if c.x > 0.0 { -0.35 } else { 0.35 }, 0.95, c.z + f * 1.7), at: vec3(c.x, c.y - 0.02, c.z), fov: 36.0 },
        ("wide", _) => Cam { pos: vec3(u(0.08), 1.85, f * 6.6), at: vec3(0.0, 1.05, -0.4), fov: 34.0 },
        _ => {
            let w = (if o > 2 { 5.2 } else if o > 1 { 4.7 } else { 2.6 }) * f;
            Cam { pos: vec3(u(0.05), 1.6, w), at: vec3(0.0, if o > 1 { 1.36 } else { 1.5 }, 0.0), fov: if o > 2 { 36.0 } else { 31.0 } }
        }
    }
}

/// `tpe`/`npe`: the prop person `who` holds this beat.
fn prop_of(b: &Beat, who: usize) -> String {
    for part in b.b.split(';') {
        let p = part.trim().to_lowercase();
        let (w, k) = match p.split_once(':') {
            Some((a, k)) if ["a", "b", "c"].contains(&a.trim()) => ("abc".find(a.trim()).unwrap_or(0), k.trim().to_string()),
            _ => (0, p.clone()),
        };
        if ["cup", "phone", "glass"].contains(&k.as_str()) && w == who {
            return k;
        }
    }
    String::new()
}

// ───────────────────────── 2D overlays ─────────────────────────

/// `spe`: console subtitle.
fn subtitle(c: &mut Canvas, t: &str, y: f32) {
    let s = t.trim();
    if s.is_empty() {
        return;
    }
    let i = s.replace('*', "").to_uppercase();
    let a = kit::fit_text(c, &i, &Fit::new(900.0, 230.0, 46.0).min(28.0).max_lines(4).weight(400).family(family::PIXEL).lh(1.5));
    kit::set_font(c, a.size, 400, family::PIXEL);
    c.set_text_align_str("center");
    c.set_text_baseline_str("middle");
    c.set_line_join("miter");
    let top = y - (a.lines.len() as f32 - 1.0) * a.lh / 2.0;
    for (l, o) in a.lines.iter().enumerate() {
        let ly = top + l as f32 * a.lh;
        c.set_line_width(a.size * 0.32);
        c.set_stroke_style("#000000");
        c.stroke_text(o, W / 2.0, ly);
        c.set_fill_style("#FFFFFF");
        c.fill_text(o, W / 2.0, ly);
    }
    c.set_text_baseline_str("alphabetic");
}

/// `ipe`: the black label at the top.
fn top_label(c: &mut Canvas, t: &str) {
    let n = t.replace('*', "").trim().to_uppercase();
    if n.is_empty() {
        return;
    }
    kit::set_font(c, 38.0, 400, family::PIXEL);
    let s = (W - 120.0).min(c.measure_text(&n) + 48.0);
    c.set_fill_style("rgba(0,0,0,0.82)");
    kit::round_rect_path(c, W / 2.0 - s / 2.0, 262.0, s, 74.0, 4.0);
    c.fill();
    c.set_fill_style("#FFFFFF");
    c.set_text_align_str("center");
    c.set_text_baseline_str("middle");
    c.fill_text(&n, W / 2.0, 301.0);
    c.set_text_baseline_str("alphabetic");
}

/// `ape`: scanlines, sparkle noise and a vignette (v1.5.1's mild PS2 look; superseded by `kit::ps2_crt`).
#[allow(dead_code)]
fn ps2_filter(c: &mut Canvas, frame: u64) {
    let mut tile = Canvas::new(4, 6);
    tile.set_fill_style("rgba(0,0,0,0.10)");
    tile.fill_rect(0.0, 0.0, 4.0, 2.0);
    c.set_fill_style(crate::canvas::pattern(&tile.pix));
    c.fill_rect(0.0, 0.0, W, H);
    let t = frame as f32;
    for s in 0..260 {
        let sf = (s + 1) as f32;
        let i = ((sf * 91.7 + t * 13.1) as f64).sin() * 43758.5;
        let a = ((sf * 17.3 + t * 7.9) as f64).sin() * 12345.6;
        c.set_fill_style(if s % 2 == 1 { "rgba(255,255,255,0.05)" } else { "rgba(0,0,0,0.06)" });
        c.fill_rect((i - i.floor()) as f32 * W, (a - a.floor()) as f32 * H, 3.0, 3.0);
    }
    c.set_fill_style(radial_gradient(W / 2.0, H / 2.0, H * 0.32, W / 2.0, H / 2.0, H * 0.72, &[(0.0, "rgba(0,0,0,0)"), (1.0, "rgba(0,0,0,0.42)")]));
    c.fill_rect(0.0, 0.0, W, H);
}

fn draw_ps2(c: &mut Canvas, f: &kit::Frame) {
    // NOTE: ps2 renders an opaque 3D set, so a background clip is covered as in the JS.
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let i = n.iter().position(|b| s >= b.start && s < b.start + b.dur).unwrap_or(0);
    let a = &n[i];
    let r = s - a.start;
    let cast_field = f.text("cast");
    let looks = cast_of(if cast_field.is_empty() { "jay;brad" } else { &cast_field });
    let l = looks.len();
    let spots = blocking(l);
    let h = speaker(a).min(l - 1);
    let mut set_tag = String::new();
    let mut night = false;
    for b in &n[..=i] {
        for tag in &b.tags {
            if let Some(v) = tag.strip_prefix("set=") {
                set_tag = v.to_string();
            }
            if tag == "night" {
                night = true;
            }
        }
    }
    let field_set = f.text("set");
    let set = if SETS.contains(&set_tag.as_str()) { set_tag } else if SETS.contains(&field_set.as_str()) { field_set } else { "cafe".into() };
    let ft = f.text("time");
    let time = if night { "night".to_string() } else if ["day", "evening", "night"].contains(&ft.as_str()) { ft } else { "day".into() };
    let hd = f.text("look") == "hd";
    let say = if a.say.is_empty() { a.headline.replace('*', "") } else { a.say.clone() };
    let voiced = a.vo_dur > 0.0;
    let mv = moves_of(&a.visual, l, h);
    let prev = if i > 0 { Some(&n[i - 1]) } else { None };
    let pmv = prev.map(|k| moves_of(&k.visual, l, speaker(k).min(l - 1)));
    let actors: Vec<Actor> = (0..l)
        .map(|e| {
            let talk = if e == h {
                if voiced {
                    kit::mouth_open(&say, r, a.vo_start, a.vo_dur)
                } else {
                    kit::mouth_open(&say, r, 0.1, (a.dur - 0.3).min(say.chars().count() as f32 * 0.06).max(0.4))
                }
            } else {
                0.0
            };
            let ef = e as f32;
            Actor {
                mv: mv[e].clone(),
                from: pmv.as_ref().map(|p| p[e].clone()),
                blend: kit::clamp01(r / 0.45),
                local: r,
                talk,
                blink: (s + ef * 1.7) % (3.1 + ef * 0.9) < 0.12,
                x: spots[e].0,
                z: spots[e].1,
                yaw: spots[e].2 * if e == h { 0.72 } else { 1.0 },
                prop: prop_of(a, e),
                seed: ef * 3.7,
            }
        })
        .collect();
    let shot = a.tag_value("shot").map(String::from).unwrap_or_else(|| auto_shot(&n, i, l).to_string());
    let cam = camera_for(&shot, &spots, h, s, kit::clamp01(r / a.dur), a.has_tag("push"), last_other(&n, i, h));
    let mut pix = render_world(&set, &time, s, &looks, &actors, &cam, hd);
    if !hd {
        kit::ps2_grade(&mut pix);
    }
    let cm = kit::camera(a, r, kit::Rect::FRAME);
    c.save();
    if kit::camera_moved(&cm) {
        kit::apply_camera(c, &cm, kit::Rect::FRAME);
    }
    if hd {
        c.set_image_smoothing(true);
        c.draw_image(&pix, 0.0, 0.0, W, H);
    } else {
        kit::ps2_present(c, &pix);
    }
    c.restore();
    top_label(c, &a.a);
    let mode = {
        let m = f.text("captions");
        if m.is_empty() { "subtitle".to_string() } else { m }
    };
    if mode == "subtitle" {
        subtitle(c, &a.headline, 1430.0);
    } else if mode != "off" {
        kit::word_captions(c, f, a, r, 1400.0, Some("#FFE14A"));
    }
    kit::post_effects(c, a, r);
    if !hd {
        kit::ps2_crt(c, f.frame);
    }
    f.set_light(false);
}
