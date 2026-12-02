//! `blox` scene — Blox: blocky 3D avatars act each beat out in a brick world
//! (baseplate, park, obby, city), with bubbles, signs, name tags and pop words.
//! Port of `Oue` (renderer 94314–96314), the three.js world rendered with gfx3d.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;

use serde_json::Value;
use tiny_skia::Pixmap;

use super::kit::{self, family, Beat, Fit};
use crate::canvas::linear_gradient;
use crate::gfx3d::{self, linear_to_srgb, vec3, Color, EulerOrder, Fog, Geometry, Light, MatId, Material, NodeId, NodeKind, PerspectiveCamera, Renderer, Scene, Shadow, ShadowType, Side, Texture, Vec3};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Blox;

const W: f32 = kit::W;
const H: f32 = kit::H;

pub(super) fn field_defs() -> Vec<FieldDef> {
    vec![
        FieldDef::lines("beats", "Beats", "1 | Your PC is not slow. It is *busy*. | shrug | BRO? | question | | cam=close\n1 | Every app you install asks to start with Windows. | point | | sign=START ME\n1 | Launchers. Updaters. Chat apps. They all said yes for you. | angry | | | | cam=low\n1 | So your PC starts twenty things before it starts you. | run | | | | cam=far\n1 | Open Task Manager. Startup apps. Turn off what you never use. | type | | | | push\n1 | Same PC. Faster start. | cheer | FAST | trophy | | win\n1 | Save this for your next fresh install. | thumbsup", "One beat per line: seconds | caption | move | word | props | say | flags. caption = the on-screen text (captions setting) and, by default, what the voice reads (say = something else to read, - = silent). move = what the avatar does: idle, talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh, thumbsup, angry, walk, run, jump, dance, groove, spin, sit, type, phone, sleep, fall. The moves are stiff and snappy on purpose (straight arms and legs, a quick snap into each one); the face changes with the move and the mouth moves while the line is read. walk and run turn the avatar sideways and slide the world past; sit brings a block to sit on, type a desk and a laptop, phone a phone, sleep lies down. Two avatars: \"moveA/moveB\", e.g. \"sad/dance\"; the names field puts a name tag over each head; one move = both do it. word = a big word that pops in over the scene (\"FREE\", \"BRO?\", \"3 AM\"), empty = none. props (; between them, B: = avatar B's): sign, bubble, think, question, exclaim, screen, coin, robot, crate, trophy, zzz. sign=TEXT (a sign held over the head), bubble=text (a chat bubble over the head: what that avatar says, never read out), think=text (a thought bubble), question / exclaim (a big ? or ! over the head), coin (a spinning coin beside the avatar), robot (a little helper robot hovering beside it, for \"the AI does it\"), crate, trophy (on the ground next to the avatar, or between the two), zzz. screen=second shows the screen recording (video field) on a big panel over the scene from that second, \"screen=12.5 @0.7,0.3 x2\" zoomed on a point: use it for real app footage people must read (point + screen = the avatar points up at it). Flags: cam=close (on the one talking) / cam=a / cam=b / cam=wide / cam=low (from below, looking up: the big moment) / cam=far (small avatar, big world: openers and walking), orbit (the camera circles slowly), push (slow push-in), win or win=a / win=b (that avatar wins: a burst behind it and its name lights up), who=b (avatar B speaks), pause=0.6, speed=0.95, and the effects. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: \"zoom@1.2=0.45,0.3 boom@1.2 shake@1.2\". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now."),
        FieldDef::text("names", "Name tags", "").with_help("The name over each head: \"Me;My PC\" for two avatars, or one name. Empty = none. A ; here, or a \"moveA/moveB\" beat, puts two avatars on stage."),
        FieldDef::text("avatar", "Avatar", "skin=tan;shirt=#F97316;pants=#1F2937;hair=swoop:#2B1B10;print=bolt").with_help("What avatar A looks like, ; between the parts: skin=light|tan|brown|dark (or #RRGGBB), shirt=#RRGGBB, pants=#RRGGBB, hair=none|short|swoop|long|spiky with its colour after a colon (hair=swoop:#2B1B10), hat=none|cap|beanie|crown|tophat|headphones (hat=cap:#F97316), print=none|stripe|star|bolt (on the shirt), wear=shades+backpack+cape (any of them, + between). Keep one look per series so the account is recognisable."),
        FieldDef::text("avatar_b", "Second avatar", "skin=brown;shirt=#22B8A6;pants=#111827;hair=short:#15121C;hat=headphones:#EDEDF2").with_help("Avatar B (two-avatar reels), written the same way."),
        FieldDef::select("set", "World", "baseplate", &["baseplate", "park", "obby", "city"]).with_help("baseplate = a studded grey plate with a few big coloured blocks; park = grass, blocky trees, a path and a bench; obby = a rainbow path over lava with floating platforms; city = a pavement, buildings and a road."),
        FieldDef::select("time", "Time of day", "day", &["day", "sunset", "night"]).with_help("day, sunset, or night (stars, lit windows)."),
        FieldDef::select("highlight", "Highlight colour", "yellow", &["yellow", "green", "orange", "red", "cyan", "white", "accent"]).with_help("The big word, the spoken word in the captions, signs, the winner's burst and name."),
        FieldDef::select("captions", "Captions", "words", &["words", "line", "title", "off"]).with_help("words = 1-3 words at a time popping in as they are said; line = the whole line, the word being said lit up; title = the caption as plain text at the top (wordless skits and dances); off = none."),
        FieldDef::text("video", "Screen recording", "").with_help("The recording a screen prop shows (record_screen or a tool's bundled recording)."),
        FieldDef::number("gap", "Pause between lines (s)", 0.15, 0.0, 1.5, 0.02),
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
        FieldDef::number("sfx_volume", "Effects volume", 0.5, 0.0, 1.0, 0.05),
        FieldDef::select("ambience", "Place sound", "auto", &["auto", "off"]).with_help("auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects."),
        FieldDef::select("bed", "Background music", "goofy", &["none", "lofi", "ambient", "pulse", "phonk", "goofy", "creepy"]).with_help("Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel."),
        FieldDef::number("bed_volume", "Music level", 0.3, 0.0, 1.0, 0.05).with_help("Level in the gaps between lines; it drops to about 40% of this while someone talks."),
        FieldDef::long("vo_cache", "Voice cache", "").with_help("(hidden)"),
        FieldDef::number("wps", "Reading speed (words/s)", 3.0, 1.5, 8.0, 0.1).with_help("How fast the captions go when there is no voice."),
        FieldDef::select("motion", "Motion", "calm", &["calm", "kinetic"]).with_help("(hidden)"),
        FieldDef::toggle("loop", "Loop back to the opening", true).with_help("The last beat runs back into the first (no end card)."),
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

impl Preset for Blox {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "blox" }
    fn name(&self) -> &'static str { "Blox" }
    fn about(&self) -> &'static str { "A blocky 3D avatar (or two) acts each line out in a brick world, with bubbles, signs and big pop words." }
    fn fields(&self) -> Vec<FieldDef> { field_defs() }
    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("blox") }
    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("blox", ctx.fields).total }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        if matches!(ctx.fields.get("voiceover"), Some(Value::Bool(false))) {
            return Vec::new();
        }
        kit::beats(ctx.fields).into_iter().filter(|b| !b.say.trim().is_empty()).map(|b| Narration { at: b.start + b.vo_start, text: b.say.clone() }).collect()
    }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "blox", &assets, |c, f| draw_blox(c, f, transparent));
    }
}

const DEG: f32 = PI / 180.0;
const RW: u32 = 810;
const RH: u32 = 1440;
const BA: f32 = 12.0;
fn zt(x: f32) -> f32 { x.sin() }
fn ei(e: f32) -> f32 {
    let t = (e * 127.1 + 311.7).sin() * 43758.5453;
    t - t.floor()
}

// ───────────────────────── poses (`dI`) ─────────────────────────

#[derive(Clone, Copy, Default)]
struct Pose {
    x: f32, y: f32, z: f32, yaw: f32, pitch: f32, roll: f32, lean: f32, twist: f32, tilt: f32,
    hp: f32, hy: f32, hr: f32, la: f32, lo: f32, ra: f32, ro: f32, ll: f32, lso: f32, rl: f32, rso: f32,
}
impl Pose {
    fn arr(&self) -> [f32; 20] {
        [self.x, self.y, self.z, self.yaw, self.pitch, self.roll, self.lean, self.twist, self.tilt, self.hp, self.hy, self.hr, self.la, self.lo, self.ra, self.ro, self.ll, self.lso, self.rl, self.rso]
    }
    fn from_arr(a: [f32; 20]) -> Pose {
        Pose { x: a[0], y: a[1], z: a[2], yaw: a[3], pitch: a[4], roll: a[5], lean: a[6], twist: a[7], tilt: a[8], hp: a[9], hy: a[10], hr: a[11], la: a[12], lo: a[13], ra: a[14], ro: a[15], ll: a[16], lso: a[17], rl: a[18], rso: a[19] }
    }
    /// `Eue`: mirror for the second avatar.
    fn mirror(self) -> Pose {
        Pose { x: -self.x, yaw: -self.yaw, roll: -self.roll, twist: -self.twist, tilt: -self.tilt, hy: -self.hy, hr: -self.hr, la: self.ra, ra: self.la, lo: self.ro, ro: self.lo, ll: self.rl, rl: self.ll, lso: self.rso, rso: self.lso, ..self }
    }
}

struct Act {
    p: Pose,
    eyes: &'static str,
    mouth: &'static str,
    seat: bool,
    desk: bool,
    phone: bool,
}

/// `dI(move, t, talk, pointUp)` merged over the rest pose (`hI`: lo = ro = 4).
fn act(m: &str, t: f32, talk: f32, up: bool) -> Act {
    let base = Pose { lo: 4.0, ro: 4.0, ..Default::default() };
    let mut seat = false;
    let mut desk = false;
    let mut phone = false;
    let (p, eyes, mouth) = match m {
        "talk" => (Pose { ra: 20.0 + zt(t * 2.3) * 12.0, ro: 12.0, la: 6.0 + zt(t * 1.9 + 1.0) * 7.0, lo: 7.0, hy: zt(t * 0.9) * 6.0, hr: zt(t * 1.3) * 2.5, twist: zt(t * 0.8) * 3.0, hp: talk * 3.0 * zt(t * 7.0), ..base }, "open", "smile"),
        "point" if up => (Pose { lo: 152.0, la: 6.0, hp: -16.0, hy: 10.0, lean: -4.0, ro: 8.0, ..base }, "open", "smile"),
        "point" => (Pose { lo: 98.0, la: 6.0, hy: 24.0, twist: 8.0, ro: 6.0, y: zt(t * 3.0) * 0.012, ..base }, "open", "smile"),
        "present" => (Pose { lo: 62.0 + zt(t * 2.0) * 3.0, ro: 62.0 - zt(t * 2.0) * 3.0, la: 12.0, ra: 12.0, lean: -5.0, hy: zt(t * 0.9) * 5.0, ..base }, "open", "grin"),
        "shrug" => (Pose { lo: 40.0, ro: 40.0, la: 14.0, ra: 14.0, y: 0.035 + zt(t * 3.0) * 0.012, hr: 12.0, hy: -6.0, ..base }, "open", "flat"),
        "shock" => (Pose { y: if t < 0.4 { zt(PI * t / 0.4) * 0.34 } else { 0.0 }, lean: -11.0, lo: 122.0, ro: 122.0, hp: -6.0, hr: zt(t * 40.0) * 3.0 * (1.0 - t * 2.0).max(0.0), lso: 8.0, rso: 8.0, ..base }, "wide", "o"),
        "cheer" => {
            let i = zt(t * 5.2).abs();
            (Pose { lo: 166.0 + zt(t * 10.4) * 8.0, ro: 166.0 - zt(t * 10.4) * 8.0, y: i * 0.24, hr: zt(t * 5.2) * 5.0, ll: i * -10.0, rl: i * 12.0, ..base }, "happy", "grin")
        }
        "think" => (Pose { ro: 150.0 + zt(t * 6.0) * 4.0, ra: 8.0, lo: 6.0, hr: -9.0, hp: -9.0, hy: 12.0, tilt: 2.0, ..base }, "open", "flat"),
        "wave" => (Pose { ro: 150.0 + zt(t * 10.0) * 18.0, ra: 4.0, hr: 6.0, tilt: -2.0, ..base }, "happy", "grin"),
        "facepalm" => (Pose { hp: 30.0, lean: 9.0, hy: zt(t * 6.0) * 14.0 * (1.0 - t / 1.3).max(0.0), lo: 7.0, ro: 7.0, y: -0.01, ..base }, "shut", "frown"),
        "sad" => (Pose { hp: 24.0, lean: 11.0, la: -5.0, ra: -5.0, lo: 2.0, ro: 2.0, hy: zt(t * 1.2) * 3.0, y: -0.01, ..base }, "sad", "frown"),
        "laugh" => {
            let i = zt(t * 18.0);
            (Pose { lean: -13.0, tilt: i * 3.0, y: i.abs() * 0.03, lo: 22.0, ro: 22.0, la: 22.0, ra: 22.0, hp: -8.0, ..base }, "happy", "wide")
        }
        "thumbsup" => (Pose { ra: 80.0, ro: 10.0, twist: -7.0, hp: zt(t * 5.0) * 5.0 * (1.0 - t * 0.8).max(0.0), lo: 5.0, ..base }, "happy", "grin"),
        "angry" => {
            let i = zt(t * 8.5);
            (Pose { lo: 16.0, ro: 16.0, la: -14.0, ra: -14.0, lean: 7.0, hy: zt(t * 22.0) * 4.0 * (1.0 - t).max(0.25), ll: (i * 24.0).max(0.0), rl: (i * -24.0).max(0.0), hp: 6.0, ..base }, "angry", "frown")
        }
        "walk" => {
            let i = t * 7.0;
            (Pose { yaw: 62.0, ll: zt(i) * 32.0, rl: zt(i) * -32.0, la: zt(i) * -28.0, ra: zt(i) * 28.0, y: zt(i).abs() * 0.03, lean: 3.0, lo: 3.0, ro: 3.0, ..base }, "open", "smile")
        }
        "run" => {
            let i = t * 12.0;
            (Pose { yaw: 66.0, ll: zt(i) * 54.0, rl: zt(i) * -54.0, la: zt(i) * -62.0, ra: zt(i) * 62.0, y: zt(i).abs() * 0.07, lean: 15.0, lo: 5.0, ro: 5.0, ..base }, "wide", "open")
        }
        "jump" => {
            let i = t % 0.95 / 0.95;
            let a = if i < 0.72 { zt(PI * i / 0.72) } else { 0.0 };
            (Pose { y: a * 0.6, lo: 14.0 + a * 140.0, ro: 14.0 + a * 140.0, ll: a * -20.0, rl: a * 24.0, lean: (1.0 - a) * 4.0, ..base }, if a > 0.4 { "happy" } else { "open" }, "grin")
        }
        "dance" => {
            let i = t * PI * 2.0 * 1.05;
            (Pose { x: zt(i) * 0.12, tilt: zt(i) * 7.0, lo: 92.0 + zt(i) * 72.0, ro: 92.0 - zt(i) * 72.0, y: zt(i * 2.0).abs() * 0.055, lso: 6.0 + zt(i).max(0.0) * 9.0, rso: 6.0 + (-zt(i)).max(0.0) * 9.0, hr: zt(i) * -7.0, ..base }, "happy", "grin")
        }
        "groove" => {
            let i = t * PI * 2.0 * 1.9;
            (Pose { la: 58.0 + zt(i) * 36.0, ra: 58.0 - zt(i) * 36.0, twist: zt(i) * 15.0, y: zt(i).abs() * 0.04, hp: zt(i * 2.0) * 7.0, lean: 6.0, ll: zt(i) * 8.0, rl: zt(i) * -8.0, lo: 8.0, ro: 8.0, ..base }, "open", "smile")
        }
        "spin" => (Pose { yaw: t * 430.0 % 360.0, lo: 90.0, ro: 90.0, y: zt(t * 10.0).abs() * 0.04, ..base }, "happy", "wide"),
        "sit" => {
            seat = true;
            (Pose { y: -0.36, ll: 88.0, rl: 88.0, la: 34.0, ra: 34.0, lo: 2.0, ro: 2.0, lean: -2.0, hy: zt(t * 0.8) * 5.0, ..base }, "open", "smile")
        }
        "type" => {
            seat = true;
            desk = true;
            (Pose { y: -0.36, yaw: 40.0, ll: 88.0, rl: 88.0, la: 54.0 + zt(t * 17.0) * 6.0, ra: 54.0 - zt(t * 17.0) * 6.0, lo: -3.0, ro: -3.0, hp: 13.0, lean: 7.0, ..base }, "open", "flat")
        }
        "phone" => {
            phone = true;
            (Pose { ra: 64.0 + zt(t * 9.0) * 2.0, ro: -9.0, hp: 21.0, lean: 4.0, hy: -6.0, lo: 3.0, ..base }, "open", "flat")
        }
        "sleep" => (Pose { pitch: -90.0, yaw: 90.0, x: 1.2, y: 0.2 + zt(t * 1.5) * 0.012, lo: 6.0, ro: 6.0, lso: 4.0, rso: 4.0, ..base }, "shut", "flat"),
        "fall" => {
            let i = kit::clamp01(t / 0.3);
            let a = i * i;
            let r = (t - 0.3).max(0.0);
            let o = (-r * 9.0).exp() * zt(r * 15.0).abs();
            let land = if i >= 1.0 { 1.0 } else { 0.0 };
            (Pose { pitch: a * -90.0 + o * 9.0 * land, yaw: a * 82.0, x: a * 1.2, y: a * 0.2 + o * 0.1 * land, lo: 20.0 + a * 55.0, ro: 20.0 + a * 55.0, lso: a * 14.0, rso: a * 14.0, la: (1.0 - a) * 30.0, ..base }, if t > 0.7 { "shut" } else { "wide" }, "o")
        }
        _ => (Pose { la: zt(t * 1.6) * 3.0, ra: zt(t * 1.6) * -3.0, y: zt(t * 2.1) * 0.008, hy: zt(t * 0.7) * 5.0, hr: zt(t * 0.5) * 1.5, ..base }, "open", "smile"),
    };
    Act { p, eyes, mouth, seat, desk, phone }
}

/// `kue`: the snappy blend into a new move.
fn snap(e: f32) -> f32 {
    let t = kit::clamp01(e);
    1.0 + (t - 1.0).powi(3) * 1.7 + (t - 1.0).powi(2) * 0.7
}

const MOVES: [&str; 25] = ["idle", "talk", "point", "present", "shrug", "shock", "cheer", "think", "wave", "facepalm", "sad", "laugh", "thumbsup", "angry", "walk", "run", "jump", "dance", "groove", "spin", "sit", "type", "phone", "sleep", "fall"];

/// `Sy(visual)`: the two avatars' moves.
fn moves_of(v: &str) -> [String; 2] {
    let mut it = v.split('/').map(|a| a.trim().to_lowercase());
    let a = it.next().unwrap_or_default();
    let b = it.next();
    let ok = |s: &str| MOVES.contains(&s);
    let s = if ok(&a) { a } else { "idle".to_string() };
    let i = match b {
        None => s.clone(),
        Some(b) if ok(&b) => b,
        _ => "idle".to_string(),
    };
    [s, i]
}

#[derive(Clone)]
struct Prop {
    kind: String,
    who: usize,
    value: String,
}

/// `Xee(props)`.
fn props_of(s: &str) -> Vec<Prop> {
    const KINDS: [&str; 11] = ["sign", "bubble", "think", "question", "exclaim", "screen", "coin", "robot", "crate", "trophy", "zzz"];
    let mut out = Vec::new();
    for part in s.split(';') {
        let mut p = part.trim();
        if p.is_empty() {
            continue;
        }
        let mut who = 0;
        let lower = p.to_lowercase();
        if (lower.starts_with('a') || lower.starts_with('b')) && p[1..].trim_start().starts_with(':') {
            who = if lower.starts_with('b') { 1 } else { 0 };
            p = p[1..].trim_start()[1..].trim_start();
        }
        let eq = p.find('=');
        let key = eq.map_or(p, |r| &p[..r]).trim().to_lowercase();
        if KINDS.contains(&key.as_str()) {
            out.push(Prop { kind: key, who, value: eq.map_or(String::new(), |r| p[r + 1..].trim().to_string()) });
        }
    }
    out
}

#[derive(Clone)]
struct Look {
    skin: String,
    shirt: String,
    pants: String,
    hair: String,
    hair_color: String,
    hat: String,
    hat_color: String,
    print: String,
    wear: Vec<String>,
}

/// `XN(text, defaults)`.
fn look_of(e: &str, def: &str) -> Look {
    let parse = |h: &str| {
        let mut m = std::collections::HashMap::new();
        for f in h.split([';', '\n']) {
            if let Some(p) = f.find('=').filter(|p| *p > 0) {
                m.insert(f[..p].trim().to_lowercase(), f[p + 1..].trim().to_string());
            }
        }
        m
    };
    let mut s = parse(def);
    s.extend(parse(e));
    let get = |k: &str| s.get(k).cloned().unwrap_or_default();
    let hex = |v: &str, d: &str| {
        let v = v.trim();
        if v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit()) { v.to_string() } else { d.to_string() }
    };
    let hair_s = get("hair").to_lowercase();
    let (hair, hc) = hair_s.split_once(':').map_or((hair_s.as_str(), ""), |(a, b)| (a, b));
    let hat_s = get("hat").to_lowercase();
    let (hat, hatc) = hat_s.split_once(':').map_or((hat_s.as_str(), ""), |(a, b)| (a, b));
    let skin = get("skin").to_lowercase();
    let shirt = hex(&get("shirt"), "#F97316");
    let one = |v: &str, list: &[&str], d: &str| if list.contains(&v) { v.to_string() } else { d.to_string() };
    Look {
        skin: match skin.as_str() {
            "light" => "#F2CDA8".into(),
            "tan" => "#DDA872".into(),
            "brown" => "#9A6240".into(),
            "dark" => "#5E3A24".into(),
            _ => hex(&skin, "#DDA872"),
        },
        pants: hex(&get("pants"), "#1F2937"),
        hair: one(hair.trim(), &["none", "short", "swoop", "long", "spiky"], "none"),
        hair_color: hex(hc, "#2B1B10"),
        hat: one(hat.trim(), &["none", "cap", "beanie", "crown", "tophat", "headphones"], "none"),
        hat_color: hex(hatc, &shirt),
        print: one(&get("print").to_lowercase(), &["none", "stripe", "star", "bolt"], "none"),
        wear: get("wear").to_lowercase().split(['+', ',', ' ']).filter(|h| ["shades", "backpack", "cape"].contains(h)).map(String::from).collect(),
        shirt,
    }
}

// ───────────────────────── 3D world (`Aue`) ─────────────────────────

struct Builder {
    s: Scene,
    mats: HashMap<String, MatId>,
}

impl Builder {
    fn mat(&mut self, color: &str, rough: f32, metal: f32) -> MatId {
        let k = format!("{color}|{rough}|{metal}");
        if let Some(m) = self.mats.get(&k) {
            return *m;
        }
        let m = self.s.material(Material::standard(Color::css(color)).roughness(rough).metalness(metal.min(0.1)));
        self.mats.insert(k, m);
        m
    }
    fn m(&mut self, color: &str) -> MatId { self.mat(color, 0.7, 0.0) }
    #[allow(clippy::too_many_arguments)]
    fn bx(&mut self, parent: NodeId, w: f32, h: f32, d: f32, mat: MatId, x: f32, y: f32, z: f32, r: f32) -> NodeId {
        let g = if r > 0.0 { Geometry::rounded_box(w, h, d, 3, r.min(w / 2.0).min(h / 2.0).min(d / 2.0)) } else { Geometry::cube(w, h, d) };
        let n = self.s.mesh(parent, Arc::new(g), mat);
        self.s[n].position.set(x, y, z);
        self.s[n].cast_shadow = true;
        self.s[n].receive_shadow = true;
        n
    }
    fn geo(&mut self, parent: NodeId, g: Geometry, mat: MatId, x: f32, y: f32, z: f32) -> NodeId {
        let n = self.s.mesh(parent, Arc::new(g), mat);
        self.s[n].position.set(x, y, z);
        self.s[n].cast_shadow = true;
        self.s[n].receive_shadow = true;
        n
    }
}

fn tex(w: u32, h: u32, f: impl FnOnce(&mut Canvas)) -> Texture {
    let mut c = Canvas::new(w, h);
    f(&mut c);
    Texture::from_pixmap(&c.pix)
}

/// `Tue`: the face decal for an eyes/mouth pair.
fn face_tex(eyes: &str, mouth: &str) -> Texture {
    tex(256, 256, |r| {
        let ink = "#17141D";
        r.set_line_cap("round");
        r.set_line_join("round");
        for side in [-1.0f32, 1.0] {
            let h = 128.0 + side * 42.0;
            let u = 104.0;
            r.set_fill_style(ink);
            r.set_stroke_style(ink);
            match eyes {
                "happy" => {
                    r.set_line_width(11.0);
                    r.begin_path();
                    r.arc(h, u + 10.0, 17.0, PI * 1.12, PI * 1.88, false);
                    r.stroke();
                }
                "shut" => {
                    r.set_line_width(10.0);
                    r.begin_path();
                    r.move_to(h - 16.0, u + 4.0);
                    r.line_to(h + 16.0, u + 4.0);
                    r.stroke();
                }
                "wide" => {
                    r.begin_path();
                    r.arc(h, u, 25.0, 0.0, PI * 2.0, false);
                    r.set_fill_style("#FFFFFF");
                    r.fill();
                    r.set_line_width(5.0);
                    r.stroke();
                    r.begin_path();
                    r.arc(h, u, 10.0, 0.0, PI * 2.0, false);
                    r.set_fill_style(ink);
                    r.fill();
                }
                _ => {
                    let sad = eyes == "sad";
                    r.begin_path();
                    r.ellipse(h, u + if sad { 4.0 } else { 0.0 }, 13.0, if sad { 19.0 } else { 23.0 }, 0.0, 0.0, PI * 2.0, false);
                    r.fill();
                    r.begin_path();
                    r.arc(h - 4.0, u - 9.0, 5.0, 0.0, PI * 2.0, false);
                    r.set_fill_style("#FFFFFF");
                    r.fill();
                    if eyes == "angry" || sad {
                        let angry = eyes == "angry";
                        let p = if angry { 14.0 } else { -10.0 };
                        r.set_stroke_style(ink);
                        r.set_line_width(10.0);
                        r.begin_path();
                        r.move_to(h - side * 22.0, u - 40.0 - p + if angry { 0.0 } else { 20.0 });
                        r.line_to(h + side * 18.0, u - 40.0 + if angry { 0.0 } else { -6.0 } + if sad { 16.0 } else { 0.0 } - if angry { 14.0 } else { 0.0 });
                        r.stroke();
                    }
                }
            }
        }
        r.set_stroke_style(ink);
        r.set_fill_style(ink);
        r.set_line_width(10.0);
        let (o, l) = (128.0, 178.0);
        r.begin_path();
        match mouth {
            "smile" => {
                r.arc(o, l - 26.0, 40.0, PI * 0.2, PI * 0.8, false);
                r.stroke();
            }
            "frown" => {
                r.arc(o, l + 34.0, 40.0, PI * 1.22, PI * 1.78, false);
                r.stroke();
            }
            "flat" => {
                r.move_to(o - 24.0, l);
                r.line_to(o + 24.0, l);
                r.stroke();
            }
            "o" => {
                r.arc(o, l, 15.0, 0.0, PI * 2.0, false);
                r.fill();
            }
            "grin" => {
                r.move_to(o - 40.0, l - 12.0);
                r.line_to(o + 40.0, l - 12.0);
                r.arc(o, l - 12.0, 40.0, 0.0, PI, false);
                r.close_path();
                r.fill();
                r.set_fill_style("#FFFFFF");
                r.fill_rect(o - 31.0, l - 8.0, 62.0, 11.0);
            }
            _ => {
                let wide = mouth == "wide";
                r.ellipse(o, l, if wide { 26.0 } else { 22.0 }, if wide { 26.0 } else { 14.0 }, 0.0, 0.0, PI * 2.0, false);
                r.fill();
                if wide {
                    r.begin_path();
                    r.ellipse(o, l + 14.0, 15.0, 9.0, 0.0, 0.0, PI * 2.0, false);
                    r.set_fill_style("#E2556B");
                    r.fill();
                }
            }
        }
    })
}

/// `Mue`: the shirt print decal.
fn print_tex(kind: &str) -> Option<Texture> {
    if kind == "none" {
        return None;
    }
    Some(tex(128, 128, |t| match kind {
        "stripe" => {
            t.set_fill_style("rgba(255,255,255,0.9)");
            t.fill_rect(0.0, 40.0, 128.0, 16.0);
            t.set_fill_style("rgba(0,0,0,0.3)");
            t.fill_rect(0.0, 66.0, 128.0, 16.0);
        }
        "star" => {
            t.set_fill_style("rgba(255,255,255,0.94)");
            t.begin_path();
            for n in 0..10 {
                let s = if n % 2 == 1 { 22.0 } else { 52.0 };
                let i = -PI / 2.0 + n as f32 * PI / 5.0;
                let (x, y) = (64.0 + i.cos() * s, 66.0 + i.sin() * s);
                if n == 0 { t.move_to(x, y) } else { t.line_to(x, y) }
            }
            t.close_path();
            t.fill();
        }
        _ => {
            t.set_fill_style("#FDE047");
            t.set_stroke_style("rgba(0,0,0,0.35)");
            t.set_line_width(5.0);
            t.set_line_join("round");
            t.begin_path();
            for (i, (x, y)) in [(76.0, 8.0), (34.0, 70.0), (60.0, 70.0), (48.0, 120.0), (96.0, 52.0), (68.0, 52.0)].into_iter().enumerate() {
                if i == 0 { t.move_to(x, y) } else { t.line_to(x, y) }
            }
            t.close_path();
            t.stroke();
            t.fill();
        }
    }))
}

/// `Cue`: the held sign's face.
fn sign_tex(text: &str, color: &str) -> Texture {
    tex(520, 224, |n| {
        n.set_fill_style(color);
        n.fill_rect(0.0, 0.0, 520.0, 224.0);
        n.set_stroke_style("rgba(0,0,0,0.28)");
        n.set_line_width(12.0);
        n.stroke_rect(6.0, 6.0, 508.0, 212.0);
        let mut s = 120.0;
        kit::set_font(n, s, 900, family::MEME);
        let a = n.measure_text(text);
        if a > 450.0 {
            s = (s * 450.0 / a).floor().max(40.0);
        }
        kit::set_font(n, s, 900, family::MEME);
        n.set_text_align_str("center");
        n.set_text_baseline_str("middle");
        n.set_fill_style("#111016");
        n.fill_text(text, 260.0, 118.0);
    })
}

/// `fI`: building windows (lit at night).
fn window_tex(seed: f32, lit: bool) -> Texture {
    tex(128, 256, |a| {
        a.set_fill_style(if lit { "#000000" } else { "#ffffff" });
        a.fill_rect(0.0, 0.0, 128.0, 256.0);
        for r in 0..10 {
            for o in 0..4 {
                let on = ei(seed + r as f32 * 7.0 + o as f32 * 13.0) > 0.42;
                a.set_fill_style(if lit { if on { "#ffffff" } else { "#141414" } } else if on { "#bcd4ea" } else { "#7f93a8" });
                a.fill_rect(12.0 + o as f32 * 29.0, 10.0 + r as f32 * 25.0, 19.0, 15.0);
            }
        }
    })
}

/// One avatar's rig (`pI`).
struct Rig {
    stand: NodeId,
    root: NodeId,
    torso: NodeId,
    head: NodeId,
    l_arm: NodeId,
    r_arm: NodeId,
    l_leg: NodeId,
    r_leg: NodeId,
    face: MatId,
    head_mid: NodeId,
    head_top: NodeId,
    sign_top: NodeId,
    sign: NodeId,
    sign_mat: MatId,
    phone: NodeId,
    seat: NodeId,
    desk: NodeId,
    cape: Option<NodeId>,
    coin: NodeId,
    robot: NodeId,
}

fn build_rig(b: &mut Builder, look: &Look) -> Rig {
    let skin = b.mat(&look.skin, 0.55, 0.0);
    let shirt = b.mat(&look.shirt, 0.6, 0.0);
    let pants = b.mat(&look.pants, 0.65, 0.0);
    let hair = b.mat(&look.hair_color, 0.8, 0.0);
    let world = b.s.root();
    let stand = b.s.group(world);
    let root = b.s.group(stand);
    let hips = b.s.group(root);
    b.s[hips].position.y = 0.8;
    let leg = |b: &mut Builder, side: f32| {
        let g = b.s.group(hips);
        b.s[g].position.set(side * 0.2, 0.0, 0.0);
        b.bx(g, 0.39, 0.8, 0.39, pants, 0.0, -0.4, 0.0, 0.035);
        g
    };
    let l_leg = leg(b, 1.0);
    let r_leg = leg(b, -1.0);
    let torso = b.s.group(hips);
    b.bx(torso, 0.8, 0.8, 0.4, shirt, 0.0, 0.4, 0.0, 0.04);
    if let Some(t) = print_tex(&look.print) {
        let m = b.s.material(Material::basic(Color::WHITE).map(Arc::new(t)).transparent(true).depth_write(false));
        let n = b.s.mesh(torso, Arc::new(Geometry::plane(0.5, 0.5, 1, 1)), m);
        b.s[n].position.set(0.0, 0.42, 0.203);
    }
    let has = |w: &str| look.wear.iter().any(|x| x == w);
    if has("backpack") {
        let m1 = b.mat("#3A4252", 0.8, 0.0);
        let m2 = b.mat("#566178", 0.8, 0.0);
        b.bx(torso, 0.56, 0.6, 0.22, m1, 0.0, 0.42, -0.31, 0.04);
        b.bx(torso, 0.4, 0.2, 0.06, m2, 0.0, 0.3, -0.44, 0.02);
    }
    let mut cape = None;
    if has("cape") {
        let g = b.s.group(torso);
        b.s[g].position.set(0.0, 0.78, -0.215);
        let m = b.mat(&look.hat_color, 0.7, 0.0);
        b.bx(g, 0.78, 1.05, 0.03, m, 0.0, -0.52, 0.0, 0.0);
        cape = Some(g);
    }
    let arm = |b: &mut Builder, side: f32| {
        let g = b.s.group(torso);
        b.s[g].position.set(side * 0.6, 0.7, 0.0);
        b.bx(g, 0.39, 0.5, 0.39, shirt, 0.0, -0.15, 0.0, 0.035);
        b.bx(g, 0.385, 0.32, 0.385, skin, 0.0, -0.54, 0.0, 0.035);
        g
    };
    let l_arm = arm(b, 1.0);
    let r_arm = arm(b, -1.0);
    let pm = b.mat("#15161C", 0.3, 0.0);
    let phone = b.bx(r_arm, 0.15, 0.26, 0.03, pm, 0.0, -0.6, 0.215, 0.0);
    let scr = b.s.material(Material::basic(Color::css("#9FD8FF")));
    let sn = b.s.mesh(phone, Arc::new(Geometry::plane(0.12, 0.22, 1, 1)), scr);
    b.s[sn].position.z = -0.0155;
    b.s[sn].rotation.y = PI;
    b.s[phone].visible = false;
    let head = b.s.group(torso);
    b.s[head].position.y = 0.8;
    b.bx(head, 0.52, 0.5, 0.52, skin, 0.0, 0.25, 0.0, 0.11);
    let face = b.s.material(Material::basic(Color::WHITE).transparent(true).depth_write(false));
    let fnode = b.s.mesh(head, Arc::new(Geometry::plane(0.46, 0.46, 1, 1)), face);
    b.s[fnode].position.set(0.0, 0.25, 0.2615);
    if has("shades") {
        let m = b.mat("#0E0E14", 0.15, 0.4);
        for (w, h, d, x, y, z, r) in [(0.2, 0.13, 0.04, -0.115, 0.3, 0.275, 0.015), (0.2, 0.13, 0.04, 0.115, 0.3, 0.275, 0.015), (0.06, 0.03, 0.04, 0.0, 0.32, 0.275, 0.0), (0.02, 0.03, 0.3, -0.265, 0.32, 0.14, 0.0), (0.02, 0.03, 0.3, 0.265, 0.32, 0.14, 0.0)] {
            b.bx(head, w, h, d, m, x, y, z, r);
        }
    }
    let covered = matches!(look.hat.as_str(), "cap" | "beanie" | "tophat");
    if look.hair != "none" {
        if !covered {
            b.bx(head, 0.56, 0.14, 0.56, hair, 0.0, 0.49, 0.0, 0.04);
        }
        b.bx(head, 0.56, 0.3, 0.12, hair, 0.0, 0.33, -0.235, 0.03);
        if look.hair == "swoop" && !covered {
            b.bx(head, 0.56, 0.11, 0.1, hair, 0.0, 0.44, 0.25, 0.03);
            b.bx(head, 0.1, 0.24, 0.32, hair, 0.265, 0.36, 0.1, 0.03);
        }
        if look.hair == "long" {
            b.bx(head, 0.58, 0.66, 0.12, hair, 0.0, 0.12, -0.25, 0.03);
            b.bx(head, 0.08, 0.5, 0.3, hair, -0.275, 0.2, -0.1, 0.03);
            b.bx(head, 0.08, 0.5, 0.3, hair, 0.275, 0.2, -0.1, 0.03);
        }
        if look.hair == "spiky" && !covered {
            for k in 0..9 {
                let kf = k as f32;
                let n = b.geo(head, Geometry::cone(0.1, 0.26, 4), hair, -0.17 + (k % 3) as f32 * 0.17, 0.62 + ei(kf) * 0.03, -0.17 + (k / 3) as f32 * 0.17);
                b.s[n].rotation.set((ei(kf + 3.0) - 0.5) * 0.7, ei(kf) * 3.0, (ei(kf + 6.0) - 0.5) * 0.7);
            }
        }
    }
    let crown = look.hat == "crown";
    let hat = if crown { b.mat("#F6C343", 0.3, 0.55) } else { b.mat(&look.hat_color, 0.7, 0.0) };
    let mut top = if look.hair == "spiky" && !covered { 0.76 } else if look.hair != "none" { 0.57 } else { 0.5 };
    match look.hat.as_str() {
        "cap" => {
            b.bx(head, 0.57, 0.18, 0.57, hat, 0.0, 0.52, 0.0, 0.05);
            b.bx(head, 0.5, 0.04, 0.3, hat, 0.0, 0.45, 0.37, 0.015);
            top = 0.62;
        }
        "beanie" => {
            let w = b.mat("#F4F4F6", 0.9, 0.0);
            b.bx(head, 0.58, 0.26, 0.58, hat, 0.0, 0.54, 0.0, 0.08);
            b.bx(head, 0.61, 0.09, 0.61, w, 0.0, 0.43, 0.0, 0.03);
            b.bx(head, 0.15, 0.15, 0.15, w, 0.0, 0.73, 0.0, 0.05);
            top = 0.82;
        }
        "crown" => {
            for (x, z, w, d) in [(0.0, 0.24, 0.52, 0.04), (0.0, -0.24, 0.52, 0.04), (0.24, 0.0, 0.04, 0.52), (-0.24, 0.0, 0.04, 0.52)] {
                b.bx(head, w, 0.13, d, hat, x, 0.565, z, 0.0);
            }
            for (x, z) in [(0.24, 0.24), (-0.24, 0.24), (0.24, -0.24), (-0.24, -0.24), (0.0, 0.24), (0.0, -0.24)] {
                let n = b.geo(head, Geometry::cone(0.055, 0.14, 4), hat, x, 0.7, z);
                b.s[n].rotation.y = PI / 4.0;
            }
            top = 0.78;
        }
        "tophat" => {
            b.geo(head, Geometry::cylinder(0.4, 0.4, 0.04, 20), hat, 0.0, 0.51, 0.0);
            b.geo(head, Geometry::cylinder(0.25, 0.25, 0.42, 20), hat, 0.0, 0.73, 0.0);
            let band = b.mat("#E7E7EC", 0.7, 0.0);
            b.geo(head, Geometry::cylinder(0.256, 0.256, 0.07, 20), band, 0.0, 0.58, 0.0);
            top = 0.95;
        }
        "headphones" => {
            let cup = b.mat("#1B1C22", 0.5, 0.0);
            b.bx(head, 0.62, 0.06, 0.1, hat, 0.0, 0.6, 0.0, 0.02);
            b.bx(head, 0.05, 0.34, 0.1, hat, -0.305, 0.44, 0.0, 0.02);
            b.bx(head, 0.05, 0.34, 0.1, hat, 0.305, 0.44, 0.0, 0.02);
            b.bx(head, 0.1, 0.24, 0.24, cup, -0.315, 0.26, 0.0, 0.04);
            b.bx(head, 0.1, 0.24, 0.24, cup, 0.315, 0.26, 0.0, 0.04);
            top = 0.64;
        }
        _ => {}
    }
    let head_mid = b.s.group(head);
    b.s[head_mid].position.y = 0.25;
    let head_top = b.s.group(head);
    b.s[head_top].position.y = top;
    let sign = b.s.group(root);
    let sm = b.mat("#2A2530", 0.8, 0.0);
    b.bx(sign, 1.4, 0.64, 0.05, sm, 0.0, 2.5, 0.0, 0.02);
    let sign_mat = b.s.material(Material::basic(Color::WHITE));
    let face_n = b.s.mesh(sign, Arc::new(Geometry::plane(1.32, 0.57, 1, 1)), sign_mat);
    b.s[face_n].position.set(0.0, 2.5, 0.027);
    let sign_top = b.s.group(sign);
    b.s[sign_top].position.y = 2.86;
    b.s[sign].visible = false;
    let wood = b.mat("#A9743F", 0.85, 0.0);
    let seat = b.bx(stand, 0.86, 0.24, 0.62, wood, 0.0, 0.12, 0.14, 0.03);
    b.s[seat].visible = false;
    let desk = b.s.group(stand);
    let dm = b.mat("#D9D2C4", 0.7, 0.0);
    b.bx(desk, 1.5, 0.07, 0.74, dm, 0.0, 0.745, 0.97, 0.02);
    b.bx(desk, 0.07, 0.72, 0.66, dm, -0.68, 0.36, 0.97, 0.0);
    b.bx(desk, 0.07, 0.72, 0.66, dm, 0.68, 0.36, 0.97, 0.0);
    let lap = b.mat("#3B3F49", 0.35, 0.5);
    b.bx(desk, 0.52, 0.03, 0.34, lap, 0.0, 0.795, 0.9, 0.01);
    let lid = b.s.group(desk);
    b.s[lid].position.set(0.0, 0.8, 1.07);
    b.s[lid].rotation.x = 0.26;
    b.bx(lid, 0.52, 0.34, 0.025, lap, 0.0, 0.17, 0.0, 0.01);
    let lsm = b.s.material(Material::basic(Color::css("#BFE3FF")));
    let ls = b.s.mesh(lid, Arc::new(Geometry::plane(0.47, 0.29, 1, 1)), lsm);
    b.s[ls].position.set(0.0, 0.17, -0.0135);
    b.s[ls].rotation.y = PI;
    b.s[desk].visible = false;
    let gold = b.mat("#F6C343", 0.28, 0.65);
    let coin = b.geo(world, Geometry::cylinder(0.21, 0.21, 0.05, 24), gold, 0.0, 0.0, 0.0);
    b.s[coin].rotation.order = EulerOrder::YXZ;
    b.s[coin].visible = false;
    let robot = b.s.group(world);
    let re = b.mat("#DCE3EE", 0.4, 0.2);
    let ant = b.mat("#3B3F49", 0.4, 0.0);
    b.bx(robot, 0.3, 0.26, 0.24, re, 0.0, 0.0, 0.0, 0.05);
    b.bx(robot, 0.26, 0.2, 0.22, re, 0.0, 0.26, 0.0, 0.05);
    b.bx(robot, 0.02, 0.1, 0.02, ant, 0.0, 0.41, 0.0, 0.0);
    let glowm = b.s.material(Material::basic(Color::css("#5CF2E0")));
    for x in [-0.06, 0.06] {
        let n = b.s.mesh(robot, Arc::new(Geometry::plane(0.06, 0.07, 1, 1)), glowm);
        b.s[n].position.set(x, 0.27, 0.112);
    }
    let bulb = b.s.mesh(robot, Arc::new(Geometry::sphere(0.035, 10, 8)), glowm);
    b.s[bulb].position.y = 0.47;
    b.bx(robot, 0.07, 0.16, 0.07, re, -0.2, -0.02, 0.0, 0.02);
    b.bx(robot, 0.07, 0.16, 0.07, re, 0.2, -0.02, 0.0, 0.02);
    b.s[robot].visible = false;
    Rig { stand, root, torso, head, l_arm, r_arm, l_leg, r_leg, face, head_mid, head_top, sign_top, sign, sign_mat, phone, seat, desk, cape, coin, robot }
}

/// One repeated tile of a world set, cloned at x = −18, −6, 6, 18 (`T`).
fn build_set(b: &mut Builder, parent: NodeId, set: &str, windows: f32, lamp_on: bool) {
    for i in -1..=2 {
        let g = b.s.group(parent);
        b.s[g].position.x = i as f32 * BA - BA / 2.0;
        set_tile(b, g, set, windows, lamp_on);
    }
}

fn set_tile(b: &mut Builder, w: NodeId, set: &str, windows: f32, lamp_on: bool) {
    match set {
        "park" => {
            let trunk = b.mat("#7A5230", 0.9, 0.0);
            let leaves = [b.mat("#2F8F3A", 0.9, 0.0), b.mat("#3FA548", 0.9, 0.0), b.mat("#57B85A", 0.9, 0.0)];
            for (x, z, o) in [(1.4, -5.5, 1.0), (6.6, -8.0, 1.35), (10.4, -4.8, 0.85)] {
                b.bx(w, o * 0.5, o * 1.9, o * 0.5, trunk, x, o * 0.95, z, 0.0);
                b.bx(w, o * 2.3, o * 1.1, o * 2.3, leaves[0], x, o * 2.3, z, 0.12);
                b.bx(w, o * 1.7, o * 0.9, o * 1.7, leaves[1], x, o * 3.25, z, 0.12);
                b.bx(w, o, o * 0.7, o, leaves[2], x, o * 4.0, z, 0.1);
            }
            let path = b.mat("#DCC591", 0.95, 0.0);
            let p = b.bx(w, BA, 0.03, 1.5, path, BA / 2.0, 0.015, -2.6, 0.0);
            b.s[p].cast_shadow = false;
            let bench = b.mat("#B0773F", 0.85, 0.0);
            let leg = b.mat("#4A4F58", 0.7, 0.0);
            b.bx(w, 1.6, 0.1, 0.5, bench, 4.2, 0.5, -3.9, 0.0);
            b.bx(w, 1.6, 0.5, 0.1, bench, 4.2, 0.85, -4.15, 0.0);
            b.bx(w, 0.1, 0.5, 0.5, leg, 3.5, 0.25, -3.9, 0.0);
            b.bx(w, 0.1, 0.5, 0.5, leg, 4.9, 0.25, -3.9, 0.0);
            let fence = b.mat("#F2EEE6", 0.9, 0.0);
            for k in 0..8 {
                b.bx(w, 0.16, 0.9, 0.16, fence, k as f32 * 1.5 + 0.4, 0.45, -11.0, 0.0);
            }
            b.bx(w, BA, 0.12, 0.08, fence, BA / 2.0, 0.7, -11.0, 0.0);
            b.bx(w, BA, 0.12, 0.08, fence, BA / 2.0, 0.35, -11.0, 0.0);
            let flowers = ["#F472B6", "#FDE047", "#F4F4F6", "#FB7185", "#A78BFA"];
            for k in 0..14 {
                let kf = k as f32;
                let x = ei(kf + 70.0) * BA;
                let z = -3.6 - ei(kf + 90.0) * 5.5;
                let fm = b.mat(flowers[k % 5], 0.8, 0.0);
                b.bx(w, 0.05, 0.22, 0.05, leaves[0], x, 0.11, z, 0.0);
                b.bx(w, 0.16, 0.16, 0.16, fm, x, 0.28, z, 0.0);
            }
            let h1 = b.mat("#4E9A44", 0.95, 0.0);
            let h2 = b.mat("#448A3C", 0.95, 0.0);
            b.bx(w, 11.0, 5.0, 7.0, h1, 3.0, 1.2, -30.0, 0.6);
            b.bx(w, 9.0, 7.0, 7.0, h2, 10.0, 1.5, -36.0, 0.6);
        }
        "city" => {
            let cols = ["#C96F4A", "#8D99AE", "#D9C7A3", "#6C7A89"];
            let mut x0 = 0.0;
            for (k, (bw, bh)) in [(3.4f32, 8.0f32), (2.6, 12.0), (3.2, 6.5), (2.8, 9.5)].into_iter().enumerate() {
                let seed = if k % 2 == 0 { 3.0 } else { 41.0 };
                let rep = ((bw / 2.4).round().max(1.0), (bh / 5.0).round().max(1.0));
                let map = window_tex(seed, false).repeating(rep.0, rep.1);
                let lit = window_tex(seed, true).repeating(rep.0, rep.1);
                // NOTE: gfx3d has no emissiveMap; the lit-window glow is mixed into the map at night instead.
                let map = if windows > 0.0 { blend_tex(&map, &lit, windows * 0.95) } else { map };
                let m = b.s.material(Material::standard(Color::css(cols[k])).roughness(0.85).map(Arc::new(map)));
                b.bx(w, bw, bh, 3.0, m, x0 + bw / 2.0, bh / 2.0, -7.5, 0.0);
                let roof = b.mat("#3A3D45", 0.9, 0.0);
                b.bx(w, bw + 0.2, 0.25, 3.2, roof, x0 + bw / 2.0, bh + 0.12, -7.5, 0.0);
                x0 += bw;
            }
            let pole = b.mat("#2E3138", 0.5, 0.4);
            let lamp = b.s.material(Material::basic(Color::css(if lamp_on { "#FFE7A8" } else { "#8A8D96" })));
            b.bx(w, 0.14, 3.9, 0.14, pole, 3.0, 1.95, -3.0, 0.0);
            b.bx(w, 0.8, 0.1, 0.14, pole, 3.35, 3.85, -3.0, 0.0);
            let l = b.s.mesh(w, Arc::new(Geometry::cube(0.5, 0.14, 0.3)), lamp);
            b.s[l].position.set(3.4, 3.72, -3.0);
            let bin = b.mat("#2F7D4F", 0.7, 0.0);
            let hyd = b.mat("#E5484D", 0.6, 0.0);
            b.bx(w, 0.5, 0.75, 0.5, bin, 8.2, 0.375, -3.4, 0.04);
            b.bx(w, 0.26, 0.5, 0.26, hyd, 10.6, 0.25, -2.9, 0.05);
            b.bx(w, 0.4, 0.1, 0.16, hyd, 10.6, 0.36, -2.9, 0.0);
            let road = b.mat("#3B3E46", 0.95, 0.0);
            let curb = b.mat("#D5D6DB", 0.9, 0.0);
            let r1 = b.bx(w, BA, 0.02, 9.0, road, BA / 2.0, 0.012, 6.3, 0.0);
            let r2 = b.bx(w, BA, 0.12, 0.3, curb, BA / 2.0, 0.06, 1.75, 0.0);
            b.s[r1].cast_shadow = false;
            b.s[r2].cast_shadow = false;
            let line = b.mat("#F2D34A", 0.9, 0.0);
            for k in 0..4 {
                let n = b.bx(w, 1.5, 0.024, 0.16, line, k as f32 * 3.0 + 0.9, 0.014, 4.4, 0.0);
                b.s[n].cast_shadow = false;
            }
        }
        "obby" => {
            let cols = ["#E5484D", "#F97316", "#F5C518", "#3FB950", "#3B82F6", "#A855F7"];
            for (k, col) in cols.iter().enumerate() {
                let m = b.mat(col, 0.6, 0.0);
                b.bx(w, 1.96, 0.5, 3.4, m, k as f32 * 2.0 + 1.0, -0.25, 0.0, 0.03);
            }
            for (sw, sd, col, x, y, z) in [(2.2, 2.2, "#22D3EE", 1.6, 1.6, -6.0), (2.0, 2.0, "#F472B6", 5.2, 3.4, -9.0), (1.8, 1.8, "#A3E635", 8.6, 0.9, -5.4), (2.6, 2.6, "#F4F4F6", 10.6, 4.8, -12.0)] {
                let m = b.mat(col, 0.6, 0.0);
                b.bx(w, sw, 0.4, sd, m, x, y, z, 0.03);
            }
            let pole = b.mat("#3A3F4B", 0.8, 0.0);
            b.bx(w, 0.6, 12.0, 0.6, pole, 1.6, -4.6, -6.0, 0.0);
            b.bx(w, 0.6, 14.0, 0.6, pole, 5.2, -3.8, -9.0, 0.0);
            b.bx(w, 0.6, 12.0, 0.6, pole, 8.6, -5.3, -5.4, 0.0);
            // spinner: rotation set per frame through the name "spin"
            let sp = b.s.group(w);
            b.s[sp].name = "spin".into();
            b.s[sp].position.set(8.6, 1.4, -5.4);
            let red = b.s.material(Material::basic(Color::css("#FF3B4E")));
            b.s.mesh(sp, Arc::new(Geometry::cube(2.6, 0.22, 0.22)), red);
            b.bx(sp, 0.24, 0.6, 0.24, pole, 0.0, -0.2, 0.0, 0.0);
            let flagpole = b.mat("#E7E7EC", 0.5, 0.0);
            b.bx(w, 0.08, 1.5, 0.08, flagpole, 1.6, 2.55, -6.0, 0.0);
            let flag = b.s.material(Material::basic(Color::css("#39E57A")));
            let fl = b.s.mesh(w, Arc::new(Geometry::cube(0.7, 0.42, 0.03)), flag);
            b.s[fl].position.set(1.98, 3.06, -6.0);
            for k in 0..5 {
                let kf = k as f32;
                let m = b.mat(cols[(k + 2) % 6], 0.6, 0.0);
                b.bx(w, 0.9, 0.3, 1.6, m, 9.2 + kf * 0.6, 5.2 + kf * 0.42, -12.0 - kf * 0.2, 0.0);
            }
        }
        _ => {
            let red = b.m("#E5484D");
            b.bx(w, 2.3, 2.3, 2.3, red, 1.5, 1.15, -9.0, 0.0);
            let yel = b.m("#F5C518");
            b.geo(w, Geometry::cylinder(1.0, 1.0, 3.4, 20), yel, 4.6, 1.7, -12.0);
            let grn = b.m("#3FB950");
            b.geo(w, Geometry::sphere(1.25, 20, 14), grn, 10.2, 1.25, -13.0);
            let blu = b.m("#3B82F6");
            let ramp = b.bx(w, 3.2, 0.3, 2.0, blu, 7.6, 0.72, -8.4, 0.0);
            b.s[ramp].rotation.z = 0.42;
            b.bx(w, 0.3, 1.3, 2.0, blu, 8.9, 0.65, -8.4, 0.0);
            let wh = b.m("#F4F4F6");
            let or = b.m("#F97316");
            b.bx(w, 1.6, 0.5, 0.8, wh, 5.6, 0.25, -6.2, 0.0);
            b.bx(w, 1.6, 0.5, 0.8, or, 5.9, 0.75, -6.2, 0.0);
            b.bx(w, 0.8, 0.5, 0.8, wh, 5.5, 1.25, -6.2, 0.0);
            let pu = b.m("#A855F7");
            b.bx(w, 1.0, 1.0, 1.0, pu, 11.3, 0.5, -6.8, 0.0);
        }
    }
}

/// Mix the lit-window texture into the day map (stand-in for `emissiveMap`).
fn blend_tex(day: &Texture, lit: &Texture, k: f32) -> Texture {
    let (w, h) = (day.width(), day.height());
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let v = (y as f32 + 0.5) / h as f32;
            let a = day.sample(u, v, 0.0);
            let l = lit.sample(u, v, 0.0);
            for c in 0..3 {
                let lin = a[c] * (1.0 - l[c] * k * 0.6) + l[c] * k * 1.6;
                rgba.push((linear_to_srgb(lin.min(1.0)) * 255.0).round() as u8);
            }
            rgba.push(255);
        }
    }
    Texture::from_rgba8(w, h, &rgba, true).repeating(day.repeat[0], day.repeat[1])
}

#[derive(Clone, Copy)]
struct Shot {
    x: f32,
    y: f32,
    z: f32,
    orbit: f32,
    vis: f32,
    fy: f32,
    rise: f32,
}
impl Shot {
    fn lerp(a: Shot, b: Shot, n: f32) -> Shot {
        let l = |p: f32, q: f32| p + (q - p) * n;
        Shot { x: l(a.x, b.x), y: l(a.y, b.y), z: l(a.z, b.z), orbit: l(a.orbit, b.orbit), vis: l(a.vis, b.vis), fy: l(a.fy, b.fy), rise: l(a.rise, b.rise) }
    }
}

struct Actor {
    mv: String,
    local: f32,
    from: Option<String>,
    from_local: f32,
    blend: f32,
    talk: f32,
    x: f32,
    face: f32,
    mirror: bool,
    sign: String,
    point_up: bool,
    coin: bool,
    robot: bool,
    side: f32,
}

#[derive(Clone, Copy)]
struct Head {
    x: f32,
    y: f32,
    top: f32,
    r: f32,
}

struct Floor {
    kind: String,
    x: f32,
    z: f32,
}

struct World<'a> {
    set: &'a str,
    time: &'a str,
    t: f32,
    travel: f32,
    shot: Shot,
    looks: [Look; 2],
    actors: &'a [Actor],
    floor: Option<Floor>,
    hi: &'a str,
}

/// `Nue` + `Pue`: build the world, pose the avatars, render, project the heads.
fn render_world(wd: &World) -> (Pixmap, Vec<Head>) {
    let (top, mid, low, sun, sun_power, sun_at, hemi_sky, hemi_ground, hemi, cloud, windows) = match wd.time {
        "sunset" => ("#2B2C78", "#E58A62", "#FFD9A6", "#FFB877", 2.3, [-8.0, 4.5, 5.0], "#FFC9A3", "#5B4A63", 0.8, "#FFC6A8", 0.5),
        "night" => ("#050817", "#141C4A", "#2C3A78", "#B9CCFF", 1.5, [5.0, 8.0, 6.0], "#7C8CC4", "#23263A", 1.0, "#3A467A", 1.0),
        _ => ("#1F6FDB", "#62B4F7", "#C4E6FF", "#FFF6E0", 2.5, [-5.0, 9.0, 7.0], "#E6F2FF", "#8C9485", 1.05, "#FFFFFF", 0.0),
    };
    let mut b = Builder { s: Scene::new(), mats: HashMap::new() };
    let root = b.s.root();
    b.s.fog = Some(Fog::Linear { color: Color::css(low), near: 28.0, far: if wd.set == "obby" { 190.0 } else { 120.0 } });
    let sky = b.s.material(Material::sky_gradient(Color::css(top), Color::css(mid), Color::css(low)).side(Side::Back).depth_write(false).no_fog());
    b.s.mesh(root, Arc::new(Geometry::sphere(200.0, 24, 12)), sky);
    let cm = b.s.material(Material::basic(Color::css(cloud)).no_fog());
    for k in 0..7 {
        let kf = k as f32;
        let g = b.s.group(root);
        let n = 3 + (ei(kf) * 3.0).floor() as usize;
        for ie in 0..n {
            let i = ie as f32;
            let wdt = 5.0 + ei(kf * 9.0 + i) * 6.0;
            let m = b.s.mesh(g, Arc::new(Geometry::cube(wdt, 1.6 + ei(kf + i * 5.0) * 1.4, 4.0)), cm);
            b.s[m].position.set(i * 3.2 - n as f32 * 1.6, ei(kf * 3.0 + i) * 1.2, ei(kf + i) * 2.0);
        }
        let x0 = -60.0 + kf * 19.0;
        b.s[g].position.set(((x0 + wd.t * 0.5 + 70.0) % 140.0 + 140.0) % 140.0 - 70.0, 15.0 + ei(kf + 40.0) * 16.0, -70.0 - ei(kf + 50.0) * 40.0);
    }
    if wd.time == "night" {
        let mut pts = Vec::new();
        for k in 0..260 {
            let kf = k as f32;
            let v = ei(kf) * PI * 2.0;
            let y = 0.08 + ei(kf + 500.0) * 1.3;
            pts.push(vec3(v.cos() * y.cos() * 180.0, y.sin() * 180.0, v.sin() * y.cos() * 180.0));
        }
        let p = b.s.points(root, pts, Color::WHITE, 2.2, false);
        if let NodeKind::Points { fog, .. } = &mut b.s[p].kind {
            *fog = false;
        }
    }
    if wd.set != "obby" {
        let studs = tex(128, 128, |t| {
            t.set_fill_style("#e9e9e9");
            t.fill_rect(0.0, 0.0, 128.0, 128.0);
            t.set_stroke_style("rgba(0,0,0,0.10)");
            t.set_line_width(2.0);
            t.stroke_rect(0.0, 0.0, 128.0, 128.0);
            for (n, s) in [(32.0, 32.0), (96.0, 32.0), (32.0, 96.0), (96.0, 96.0)] {
                t.begin_path();
                t.arc(n + 2.0, s + 3.0, 19.0, 0.0, PI * 2.0, false);
                t.set_fill_style("rgba(0,0,0,0.20)");
                t.fill();
                t.begin_path();
                t.arc(n, s, 18.0, 0.0, PI * 2.0, false);
                t.set_fill_style("#ffffff");
                t.fill();
                t.set_stroke_style("rgba(0,0,0,0.12)");
                t.set_line_width(2.0);
                t.stroke();
            }
        });
        let mut studs = studs.repeating(300.0, 300.0);
        studs.offset[0] = wd.travel / 0.8 % 1.0;
        let gc = match wd.set { "park" => "#63B34C", "city" => "#A4A6AD", _ => "#A9ADB5" };
        let gm = b.s.material(Material::standard(Color::css(gc)).roughness(0.85).map(Arc::new(studs)));
        let g = b.s.mesh(root, Arc::new(Geometry::plane(240.0, 240.0, 1, 1)), gm);
        b.s[g].rotation.x = -PI / 2.0;
        b.s[g].receive_shadow = true;
    } else {
        let lava = tex(128, 128, |w| {
            w.set_fill_style("#FF7A1A");
            w.fill_rect(0.0, 0.0, 128.0, 128.0);
            for v in 0..46 {
                let vf = v as f32;
                w.set_fill_style(if ei(vf) > 0.5 { "rgba(255,214,90,0.9)" } else { "rgba(214,52,20,0.85)" });
                w.fill_rect((ei(vf + 11.0) * 8.0).floor() * 16.0, (ei(vf + 23.0) * 8.0).floor() * 16.0, 16.0, 16.0);
            }
        });
        let mut lava = lava.repeating(40.0, 40.0);
        lava.mag_filter = gfx3d::Filter::Nearest;
        lava.offset = [wd.t * 0.01 + wd.travel / 10.0, wd.t * 0.006];
        let lm = b.s.material(Material::basic(Color::WHITE).map(Arc::new(lava)));
        let l = b.s.mesh(root, Arc::new(Geometry::plane(400.0, 400.0, 1, 1)), lm);
        b.s[l].rotation.x = -PI / 2.0;
        b.s[l].position.y = -9.0;
    }
    let sets = b.s.group(root);
    b.s[sets].position.x = -((wd.travel % BA + BA) % BA);
    build_set(&mut b, sets, wd.set, windows, windows > 0.0);
    // spinners
    for k in 0..b.s.nodes_len() {
        if b.s[NodeId(k)].name == "spin" {
            b.s[NodeId(k)].rotation.y = wd.t * 2.2;
        }
    }
    if let Some(fl) = &wd.floor {
        if fl.kind == "crate" {
            let cm = b.mat("#B98548", 0.85, 0.0);
            let n = b.bx(root, 0.8, 0.8, 0.8, cm, fl.x, 0.4, fl.z, 0.03);
            b.s[n].rotation.y = 0.35;
            let e = b.mat("#8F6233", 0.85, 0.0);
            for z in [0.405, -0.405] {
                b.bx(n, 0.84, 0.1, 0.02, e, 0.0, 0.3, z, 0.0);
                b.bx(n, 0.84, 0.1, 0.02, e, 0.0, -0.3, z, 0.0);
                b.bx(n, 0.1, 0.7, 0.02, e, -0.33, 0.0, z, 0.0);
                b.bx(n, 0.1, 0.7, 0.02, e, 0.33, 0.0, z, 0.0);
            }
        } else {
            let j = b.s.group(root);
            b.s[j].position.set(fl.x, 0.0, fl.z);
            b.s[j].rotation.y = wd.t * 0.6;
            let base = b.mat("#3A3F4B", 0.6, 0.0);
            let g = b.mat("#F6C343", 0.25, 0.7);
            b.bx(j, 0.7, 0.34, 0.7, base, 0.0, 0.17, 0.0, 0.03);
            b.bx(j, 0.36, 0.12, 0.36, g, 0.0, 0.4, 0.0, 0.0);
            b.bx(j, 0.1, 0.3, 0.1, g, 0.0, 0.6, 0.0, 0.0);
            b.geo(j, Geometry::cylinder(0.3, 0.16, 0.46, 20), g, 0.0, 1.0, 0.0);
            b.bx(j, 0.1, 0.24, 0.06, g, -0.36, 1.02, 0.0, 0.0);
            b.bx(j, 0.1, 0.24, 0.06, g, 0.36, 1.02, 0.0, 0.0);
        }
    }
    let mut rigs = Vec::new();
    for (k, a) in wd.actors.iter().enumerate() {
        let rig = build_rig(&mut b, &wd.looks[k]);
        pose_rig(&mut b, &rig, a, wd.t, wd.hi);
        rigs.push(rig);
    }
    let sh = wd.shot;
    let sun_n = b.s.light(
        root,
        Light::Directional {
            color: Color::css(sun),
            intensity: sun_power,
            target: vec3(sh.x, 0.0, 0.0),
            shadow: Shadow { map_size: 2048, radius: 3.0, left: -9.0, right: 9.0, top: 10.0, bottom: -6.0, far: 60.0, bias: -0.0005, normal_bias: 0.02, ..Default::default() },
        },
    );
    b.s[sun_n].position.set(sh.x + sun_at[0], sun_at[1], sun_at[2]);
    b.s[sun_n].cast_shadow = true;
    b.s.light(root, Light::Hemisphere { sky: Color::css(hemi_sky), ground: Color::css(hemi_ground), intensity: hemi });

    // camera with setViewOffset(0, (0.5 - fy)·H): render a taller frame and crop.
    let fov = 32.0f32;
    let dist = sh.vis / 2.0 / (fov * DEG / 2.0).tan();
    let off = (0.5 - sh.fy) * RH as f32;
    let ext = off.abs().ceil() as u32;
    let eh = RH + 2 * ext;
    let efov = 2.0 * ((fov * DEG / 2.0).tan() * eh as f32 / RH as f32).atan() / DEG;
    let mut cam = PerspectiveCamera::new(efov, RW as f32 / eh as f32, 0.1, 260.0);
    cam.position = vec3(sh.x + sh.orbit.sin() * dist, (sh.y + sh.rise).max(0.12), sh.z + sh.orbit.cos() * dist);
    cam.look_at(vec3(sh.x, sh.y, sh.z));
    let mut r = Renderer::new(RW, eh);
    r.set_clear_color(Color::css(low), 1.0);
    r.shadows = true;
    r.shadow_type = ShadowType::PcfSoft;
    let full = r.render(&b.s, &cam);
    let crop_y = ext as f32 + off;
    let mut out = Pixmap::new(RW, RH).expect("pixmap");
    out.draw_pixmap(0, -(crop_y.round() as i32), full.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    let ny = |p: Vec3| {
        let v = cam.project(p);
        ((1.0 - v.y) / 2.0 * eh as f32 - crop_y) / RH as f32
    };
    let heads = wd
        .actors
        .iter()
        .zip(&rigs)
        .map(|(a, rig)| {
            let m = b.s.world_position(rig.head_mid);
            let v = cam.project(m);
            let x = (v.x + 1.0) / 2.0;
            let y = ny(m);
            let tp = ny(b.s.world_position(if a.sign.is_empty() { rig.head_top } else { rig.sign_top }));
            let r = 0.27 / (m.distance(cam.position) * 2.0 * (fov * DEG / 2.0).tan());
            Head { x, y, top: tp.min(y - r), r }
        })
        .collect();
    (out, heads)
}

fn set_rot(b: &mut Builder, n: NodeId, x: f32, y: f32, z: f32) {
    b.s[n].rotation.set(x, y, z);
}

/// `Pue`: pose one avatar for this frame.
fn pose_rig(b: &mut Builder, e: &Rig, t: &Actor, n: f32, hi: &str) {
    let i = act(&t.mv, t.local, t.talk, t.point_up);
    let mut a = i.p;
    let (mut eyes, mut mouth, mut seat, mut desk, mut phone) = (i.eyes, i.mouth, i.seat, i.desk, i.phone);
    if let Some(from) = t.from.as_ref().filter(|f| **f != t.mv && t.blend < 1.0) {
        let w = act(from, t.from_local, 0.0, t.point_up);
        let mut y = w.p;
        let k = snap(t.blend);
        if from == "spin" {
            y.yaw = 0.0;
        }
        let (ya, aa) = (y.arr(), a.arr());
        let mut v = aa;
        for q in 0..20 {
            v[q] = ya[q] + (aa[q] - ya[q]) * k;
        }
        a = Pose::from_arr(v);
        if t.blend < 0.4 {
            (eyes, mouth, seat, desk, phone) = (w.eyes, w.mouth, w.seat, w.desk, w.phone);
        }
    }
    let travelling = matches!(t.mv.as_str(), "walk" | "run" | "spin");
    if !t.sign.is_empty() {
        a.lo = 174.0 + zt(n * 3.0) * 2.0;
        a.ro = 174.0 - zt(n * 3.0) * 2.0;
        a.la = 0.0;
        a.ra = 0.0;
    }
    if t.mirror && !travelling {
        a = a.mirror();
    }
    b.s[e.stand].position.set(t.x + a.x, 0.0, a.z);
    b.s[e.stand].rotation.y = (t.face * if travelling { 0.0 } else { 1.0 } + a.yaw) * DEG;
    b.s[e.root].rotation.order = EulerOrder::YXZ;
    b.s[e.root].position.y = a.y;
    set_rot(b, e.root, a.pitch * DEG, 0.0, a.roll * DEG);
    set_rot(b, e.torso, a.lean * DEG, a.twist * DEG, a.tilt * DEG);
    set_rot(b, e.head, a.hp * DEG, a.hy * DEG, a.hr * DEG);
    set_rot(b, e.l_arm, -a.la * DEG, 0.0, a.lo * DEG);
    set_rot(b, e.r_arm, -a.ra * DEG, 0.0, -a.ro * DEG);
    set_rot(b, e.l_leg, -a.ll * DEG, 0.0, a.lso * DEG);
    set_rot(b, e.r_leg, -a.rl * DEG, 0.0, -a.rso * DEG);
    if let Some(cape) = e.cape {
        b.s[cape].rotation.x = (9.0 + zt(n * 2.3) * 5.0 + match t.mv.as_str() { "run" => 38.0, "walk" => 18.0, _ => 0.0 } + a.lean.max(0.0) * 0.6) * DEG;
    }
    let fb = ((n + t.x * 3.1) / 3.4).floor();
    let p = fb * 3.4 + 0.5 + ei(fb + kit::js_round(t.x * 10.0)) * 2.4;
    if eyes == "open" && (n + t.x * 3.1 - p).abs() < 0.06 {
        eyes = "shut";
    }
    if t.talk > 0.12 {
        mouth = if t.talk > 0.55 { "wide" } else { "open" };
    }
    b.s.mat_mut(e.face).map = Some(Arc::new(face_tex(eyes, mouth)));
    b.s[e.seat].visible = seat;
    b.s[e.desk].visible = desk;
    b.s[e.phone].visible = phone;
    b.s[e.sign].visible = !t.sign.is_empty();
    if !t.sign.is_empty() {
        let text: String = t.sign.to_uppercase().chars().take(16).collect();
        b.s.mat_mut(e.sign_mat).map = Some(Arc::new(sign_tex(&text, hi)));
    }
    b.s[e.coin].visible = t.coin;
    if t.coin {
        b.s[e.coin].position.set(t.x + t.side * 0.6, 2.3 + zt(n * 2.6) * 0.07, 0.32);
        set_rot(b, e.coin, PI / 2.0, n * 3.2, 0.0);
    }
    b.s[e.robot].visible = t.robot;
    if t.robot {
        b.s[e.robot].position.set(t.x + t.side * 0.8, if t.coin { 1.0 } else { 1.5 } + zt(n * 2.1 + 1.0) * 0.06, 0.36);
        set_rot(b, e.robot, zt(n * 1.7) * 0.08, -t.side * 0.5 + zt(n * 0.9) * 0.15, 0.0);
    }
}

// ───────────────────────── 2D overlays ─────────────────────────

const SCREEN: (f32, f32, f32, f32) = (40.0, 500.0, 1000.0, 562.0);

fn highlight_of(f: &kit::Frame) -> String {
    match f.text("highlight").as_str() {
        "green" => "#4ADE80".into(),
        "orange" => "#FB923C".into(),
        "red" => "#F87171".into(),
        "cyan" => "#67E8F9".into(),
        "white" => "#FFFFFF".into(),
        "accent" => f.accent[1].to_string(),
        _ => "#FDE047".into(),
    }
}

struct Layout {
    moves: [String; 2],
    props: Vec<Prop>,
    xs: Vec<f32>,
    floor: Option<(String, f32, f32)>,
    screen: Option<Prop>,
}

/// `wI`.
fn layout(b: &Beat, two: bool) -> Layout {
    let props: Vec<Prop> = props_of(&b.b).into_iter().filter(|o| two || o.who == 0).collect();
    let floor = props.iter().find(|o| o.kind == "crate" || o.kind == "trophy").map(|s| (s.kind.clone(), if two { 0.0 } else { 0.74 }, if two { 0.7 } else { 0.1 }));
    let moves = moves_of(&b.visual);
    let r = |o: usize| if moves[o] == "fall" || moves[o] == "sleep" { 0.3 } else { 0.0 };
    let xs = if two { vec![-0.95 + r(0), 0.95 - r(1)] } else { vec![if floor.is_some() { -0.44 } else { 0.0 }] };
    let screen = props.iter().find(|o| o.kind == "screen").cloned();
    Layout { moves, props, xs, floor, screen }
}

/// `w3`: the camera shot for a beat.
fn shot_for(e: &Beat, t: &Layout, two: bool, who: usize, i: usize) -> Shot {
    let a = if two { 0.0 } else if t.floor.is_some() { 0.12 } else { t.xs[0] };
    if t.screen.is_some() {
        return Shot { x: a, y: 1.15, z: 0.0, orbit: 0.0, vis: if two { 7.6 } else { 6.4 }, fy: 0.8, rise: 0.3 };
    }
    let r = e.tag_value("cam").unwrap_or("");
    let o = if r == "b" && two { 1 } else if r == "a" { 0 } else { who };
    let l = if two { if o == 1 { -0.24 } else { 0.24 } } else { 0.0 };
    let lying = t.moves[o] == "sleep" || t.moves[o] == "fall";
    let xo = t.xs.get(o).copied().unwrap_or(t.xs[0]);
    match r {
        "close" | "a" | "b" if lying => Shot { x: xo, y: 0.5, z: 0.0, orbit: l, vis: 3.4, fy: 0.66, rise: 0.9 },
        "close" | "a" | "b" => Shot { x: xo, y: 1.62, z: 0.0, orbit: l, vis: 3.1, fy: 0.6, rise: 0.1 },
        "low" => Shot { x: xo, y: 1.3, z: 0.0, orbit: if l != 0.0 { l } else { 0.18 }, vis: 3.9, fy: 0.62, rise: -1.05 },
        "far" => Shot { x: a, y: 1.3, z: 0.0, orbit: 0.14, vis: 9.6, fy: 0.7, rise: 1.3 },
        _ => {
            let h = ((i % 3) as f32 - 1.0) * 0.09;
            if two {
                Shot { x: 0.0, y: 1.1, z: 0.0, orbit: h, vis: 6.9, fy: 0.62, rise: 0.4 }
            } else {
                Shot { x: a, y: 1.15, z: 0.0, orbit: h, vis: 4.5, fy: 0.66, rise: 0.35 }
            }
        }
    }
}

/// `Iue`: how far the world has slid under walking / running beats.
fn travel(beats: &[Beat], t: f32, two: bool) -> f32 {
    let speed = |m: &str| match m { "walk" => Some(1.7), "run" => Some(3.9), _ => None };
    let mut s = 0.0;
    for b in beats {
        if t <= b.start {
            break;
        }
        let [a, r] = moves_of(&b.visual);
        let o = speed(&a).unwrap_or(if two { speed(&r).unwrap_or(0.0) } else { 0.0 });
        s += o * (t.min(b.start + b.dur) - b.start);
    }
    s
}

/// `bI`: first beat of the run where avatar `who` keeps the same move.
fn move_start(beats: &[Beat], i: usize, who: usize) -> usize {
    let m = moves_of(&beats[i].visual)[who].clone();
    let mut s = i;
    while s > 0 && moves_of(&beats[s - 1].visual)[who] == m {
        s -= 1;
    }
    s
}

/// `Rue`: the screen-recording panel.
fn screen_panel(c: &mut Canvas, local: f32, hi: &str) {
    let a = kit::ease_out_back(kit::progress(local, 0.05, 0.3));
    if a <= 0.0 {
        return;
    }
    let (r, o, l, h) = SCREEN;
    kit::scaled(c, kit::lerp(0.8, 1.0, a), W / 2.0, o + h / 2.0, |c| {
        kit::with_alpha(c, kit::clamp01(a * 1.5), |c| {
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.5)");
            c.set_shadow_blur(40.0);
            c.set_shadow_offset(0.0, 14.0);
            kit::round_rect_path(c, r - 12.0, o - 12.0, l + 24.0, h + 24.0, 34.0);
            c.set_fill_style("#14151B");
            c.fill();
            c.restore();
            c.save();
            kit::round_rect_path(c, r, o, l, h, 22.0);
            c.clip();
            c.set_fill_style("#0D0E13");
            c.fill_rect(r, o, l, h);
            // NOTE: the screen recording (video field) is not decoded here; the JS placeholder bars stand in.
            c.set_fill_style("rgba(255,255,255,0.07)");
            c.fill_rect(r, o, l, 64.0);
            for k in 0..4 {
                c.set_fill_style(if k == 1 { hi } else { "rgba(255,255,255,0.2)" });
                kit::round_rect_path(c, r + 70.0, o + 140.0 + k as f32 * 96.0, [520.0, 760.0, 430.0, 640.0][k], 40.0, 14.0);
                c.fill();
            }
            c.restore();
            kit::round_rect_path(c, r - 12.0, o - 12.0, l + 24.0, h + 24.0, 34.0);
            c.set_line_width(4.0);
            c.set_stroke_style(kit::rgba(hi, 0.7));
            c.stroke();
        })
    });
}

/// `vI`: chat or thought bubble over a head.
fn bubble(c: &mut Canvas, text: &str, n: Head, think: bool, local: f32, min_top: f32) {
    let r = kit::ease_out_back(kit::progress(local, 0.08, 0.3));
    let t = text.replace('*', "");
    let o = t.trim();
    let o = if o.is_empty() && think { "..." } else { o };
    if r <= 0.0 || o.is_empty() {
        return;
    }
    let fit = kit::fit_text(c, o, &Fit::new(520.0, 210.0, 56.0).min(32.0).max_lines(3).weight(700));
    kit::set_font(c, fit.size, 700, family::SANS);
    let h = fit.lines.iter().map(|g| c.measure_text(g)).fold(0.0, f32::max) + 68.0;
    let u = fit.lines.len() as f32 * fit.lh + 44.0;
    let fx = (n.x * W).max(36.0 + h / 2.0).min(W - 36.0 - h / 2.0);
    let p = (min_top + u).max(n.top * H - 44.0);
    let m = p - u;
    kit::scaled(c, kit::lerp(0.5, 1.0, r), fx, p, |c| {
        kit::with_alpha(c, kit::clamp01(r * 1.4), |c| {
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.4)");
            c.set_shadow_blur(22.0);
            c.set_shadow_offset(0.0, 8.0);
            c.set_fill_style("#FFFFFF");
            kit::round_rect_path(c, fx - h / 2.0, m, h, u, if think { u / 2.0 } else { 30.0 });
            c.fill();
            c.restore();
            let g = (n.x * W).max(fx - h / 2.0 + 52.0).min(fx + h / 2.0 - 52.0);
            c.set_fill_style("#FFFFFF");
            if think {
                for w in 0..2 {
                    let wf = w as f32;
                    c.begin_path();
                    c.arc(g + if w == 1 { 8.0 } else { -6.0 }, p + 16.0 + wf * 20.0, 11.0 - wf * 4.0, 0.0, PI * 2.0, false);
                    c.fill();
                }
            } else {
                c.begin_path();
                c.move_to(g - 20.0, p - 2.0);
                c.line_to(g + 20.0, p - 2.0);
                c.line_to(g - 2.0, p + 28.0);
                c.close_path();
                c.fill();
            }
            kit::set_font(c, fit.size, 700, family::SANS);
            c.set_text_align_str("center");
            c.set_text_baseline_str("alphabetic");
            c.set_fill_style("#0B0B0F");
            for (y, w) in fit.lines.iter().enumerate() {
                c.fill_text(w, fx, m + 22.0 + fit.lh * (y as f32 + 0.8));
            }
        })
    });
}

/// `b3`: a big ? / ! (or rising Zs) over a head.
fn mark(c: &mut Canvas, t: &str, n: Head, local: f32, time: f32, hi: &str) {
    let r = (n.r * H * 1.3).min(220.0).max(130.0);
    let o = n.x * W + n.r * H * 0.9;
    let l = n.top * H - r * 0.25;
    if t == "z" {
        for h in 0..3 {
            let hf = h as f32;
            let u = (time * 0.55 + hf / 3.0) % 1.0;
            kit::with_alpha(c, (PI * u).sin(), |c| {
                kit::set_font(c, r * (0.34 + u * 0.3), 900, family::MEME);
                c.set_text_align_str("center");
                c.set_line_join("round");
                c.set_line_width(10.0);
                c.set_stroke_style("#0B0B0F");
                let x = o + u * r * 0.7 + (u * 6.0 + hf).sin() * 10.0;
                let y = l - u * r * 1.1;
                c.stroke_text("Z", x, y);
                c.set_fill_style("#FFFFFF");
                c.fill_text("Z", x, y);
            });
        }
        return;
    }
    let k = kit::ease_out_back(kit::progress(local, 0.06, 0.26));
    if k <= 0.0 {
        return;
    }
    c.save();
    c.translate(o, l);
    c.rotate(0.14 + (time * 6.0).sin() * 0.05);
    let s = kit::lerp(0.3, 1.0, k);
    c.scale(s, s);
    kit::set_font(c, r, 900, family::MEME);
    c.set_text_align_str("center");
    c.set_line_join("round");
    c.set_line_width(r * 0.16);
    c.set_stroke_style("#0B0B0F");
    c.stroke_text(t, 0.0, 0.0);
    c.set_fill_style(if t == "!" { "#F87171" } else { hi });
    c.fill_text(t, 0.0, 0.0);
    c.restore();
}

/// `jue`: the name tag over a head.
fn name_tag(c: &mut Canvas, t: &str, n: Head, color: &str) {
    let i = (n.r * H * 0.62).min(60.0).max(40.0);
    kit::set_font(c, i, 800, family::SANS);
    c.set_text_align_str("center");
    c.set_text_baseline_str("alphabetic");
    c.set_line_join("round");
    let w = c.measure_text(t);
    let x = (n.x * W).max(30.0 + w / 2.0).min(W - 30.0 - w / 2.0);
    let y = n.top * H - 16.0;
    c.set_line_width(i * 0.22);
    c.set_stroke_style("rgba(8,8,12,0.9)");
    c.stroke_text(t, x, y);
    c.set_fill_style(color);
    c.fill_text(t, x, y);
}

/// `Due`: the win burst and confetti.
fn win_burst(c: &mut Canvas, t: Head, n: f32, s: &str) {
    let i = t.x * W;
    let a = (t.y + t.r * 1.6) * H;
    let r = t.r * H;
    let o = kit::progress(n, 0.15, 0.55);
    if o > 0.0 && o < 1.0 {
        kit::with_alpha(c, 1.0 - o, |c| {
            c.set_stroke_style(s);
            c.set_line_cap("round");
            c.set_line_width((r * 0.12).max(8.0));
            for h in 0..12 {
                let u = h as f32 / 12.0 * PI * 2.0 + 0.2;
                let f0 = r * (3.3 + o * 1.2);
                let p = r * (4.3 + o * 2.6);
                c.begin_path();
                c.move_to(i + u.cos() * f0, a + u.sin() * f0 * 1.15);
                c.line_to(i + u.cos() * p, a + u.sin() * p * 1.15);
                c.stroke();
            }
            c.set_line_cap("butt");
        });
    }
    let l = n - 0.15;
    if l <= 0.0 {
        return;
    }
    let cols = [s, "#FFFFFF", "#F472B6", "#67E8F9", "#4ADE80"];
    for h in 0..26 {
        let hf = h as f32;
        let u = ((hf * 12.9898).sin() * 43758.5453).abs() % 1.0;
        let fq = ((hf * 78.233).sin() * 12543.117).abs() % 1.0;
        let p = l * (0.5 + fq * 0.5) - u * 0.5;
        if p < 0.0 {
            continue;
        }
        let m = i + (u - 0.5) * r * 9.0 + (p * 5.0 + hf).sin() * 24.0;
        let g = a - r * 4.4 + p * (520.0 + fq * 300.0);
        if g <= H {
            c.save();
            c.translate(m, g);
            c.rotate(p * 7.0 + hf);
            c.set_fill_style(cols[h % 5]);
            c.fill_rect(-9.0, -5.0, 18.0, 10.0);
            c.restore();
        }
    }
}

/// `Bue`: the big pop word.
fn pop_word(c: &mut Canvas, t: &str, n: f32, s: f32, color: &str) {
    let a = t.replace('*', "");
    let a = a.trim();
    if a.is_empty() {
        return;
    }
    let r = kit::progress(n, kit::KY_DELAY, 0.3);
    if r <= 0.0 {
        return;
    }
    let o = kit::fit_text(c, a, &Fit::new(900.0, 210.0, 156.0).min(60.0).max_lines(2).weight(900).family(family::MEME).lh(1.02));
    let l = o.lines.len() as f32 * o.lh;
    kit::with_alpha(c, kit::clamp01(r * 2.5), |c| {
        kit::scaled(c, kit::lerp(0.55, 1.0, kit::ease_out_back(r)), W / 2.0, s, |c| {
            c.save();
            c.translate(W / 2.0, s);
            c.rotate(-0.04);
            kit::set_font(c, o.size, 900, family::MEME);
            c.set_text_align_str("center");
            c.set_line_join("round");
            for (h, line) in o.lines.iter().enumerate() {
                let u = -l / 2.0 + o.lh * (h as f32 + 0.82);
                c.set_line_width(o.size * 0.18);
                c.set_stroke_style("#0B0B0F");
                c.stroke_text(line, 0.0, u);
                c.set_fill_style(color);
                c.fill_text(line, 0.0, u);
            }
            c.restore();
        })
    });
}

/// `Lue`: the title-mode caption.
fn title_caption(c: &mut Canvas, t: &str, n: f32, s: &str) {
    let i = t.trim();
    if i.is_empty() {
        return;
    }
    let a = kit::fit_text(c, &i.replace('*', ""), &Fit::new(940.0, 320.0, 84.0).min(42.0).max_lines(3).weight(800).family(family::MEME).lh(1.14));
    let mut marks = Vec::new();
    let mut on = false;
    for w in i.split_whitespace() {
        if w.starts_with('*') {
            on = true;
        }
        marks.push(on || w.contains('*'));
        if w.ends_with('*') && (w.len() > 1 || !w.starts_with('*')) {
            on = false;
        }
    }
    let mut l = 0;
    kit::with_alpha(c, n, |c| {
        kit::set_font(c, a.size, 800, family::MEME);
        c.set_text_align_str("left");
        c.set_text_baseline_str("alphabetic");
        c.set_line_join("round");
        let sp = c.measure_text(" ");
        for (u, line) in a.lines.iter().enumerate() {
            let words: Vec<&str> = line.split(' ').collect();
            let ws: Vec<f32> = words.iter().map(|w| c.measure_text(w)).collect();
            let mut m = W / 2.0 - (ws.iter().sum::<f32>() + sp * (words.len() as f32 - 1.0)) / 2.0;
            let g = 290.0 + a.lh * (u as f32 + 0.8);
            for (y, w) in words.iter().enumerate() {
                c.set_line_width(a.size * 0.2);
                c.set_stroke_style("#0B0B0F");
                c.stroke_text(w, m, g);
                c.set_fill_style(if marks.get(l).copied().unwrap_or(false) { s } else { "#FFFFFF" });
                l += 1;
                c.fill_text(w, m, g);
                m += ws[y] + sp;
            }
        }
    });
}

fn draw_blox(c: &mut Canvas, f: &kit::Frame, _transparent: bool) {
    // NOTE: blox renders an opaque 3D world (the JS ignored background clips too).
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let i = n.iter().position(|j| s >= j.start && s < j.start + j.dur).unwrap_or(0);
    let a = &n[i];
    let r = s - a.start;
    let o = highlight_of(f);
    let names_field = f.text("names");
    let names: Vec<String> = names_field.split(';').map(|j| j.trim().to_string()).collect();
    let two = names_field.contains(';') || n.iter().any(|j| j.visual.contains('/'));
    let h = if two { 2 } else { 1 };
    let u = layout(a, two);
    let prev = if i > 0 { Some(&n[i - 1]) } else { None };
    let p = prev.map(|f| layout(f, two));
    let who = if a.has_tag("who=b") && two { 1 } else { 0 };
    let win = a.tags.iter().find(|j| *j == "win" || j.starts_with("win="));
    let w: i32 = match win {
        Some(g) => if g == "win=b" && two { 1 } else { 0 },
        None => -1,
    };
    let talking = !a.say.is_empty() && a.vo_dur > 0.0 && r >= a.vo_start && r <= a.vo_start + a.vo_dur;
    let bl = kit::ease_in_out(kit::progress(r, 0.0, 0.2));
    let mut v = match (prev, &p) {
        (Some(fb), Some(pl)) => Shot::lerp(shot_for(fb, pl, two, if fb.has_tag("who=b") && two { 1 } else { 0 }, i - 1), shot_for(a, &u, two, who, i), bl),
        _ => shot_for(a, &u, two, who, 0),
    };
    let x = kit::clamp01(r / a.dur);
    v.orbit += (s * 0.4).sin() * 0.025 + if a.has_tag("orbit") { (x - 0.5) * 0.8 } else { 0.0 };
    v.vis *= 1.0 - if a.has_tag("push") { kit::ease_in_out(x) * 0.11 } else { x * 0.02 };
    let k = kit::ease_out(kit::progress(r, 0.0, 0.25));
    let mut actors = Vec::new();
    for j in 0..h {
        let z = move_start(&n, i, j);
        let hp: Vec<&Prop> = u.props.iter().filter(|q| q.who == j).collect();
        let bub = hp.iter().find(|q| q.kind == "bubble");
        let talk = if talking && j == who {
            kit::mouth_open(&a.say, r, a.vo_start, a.vo_dur)
        } else if let Some(g) = bub {
            kit::mouth_open(&g.value, r, 0.1, (a.dur - 0.2).min(1.1))
        } else {
            0.0
        };
        let from = if z > 0 { Some(moves_of(&n[z - 1].visual)[j].clone()) } else { None };
        let sign = hp.iter().find(|q| q.kind == "sign").map(|y| if y.value.is_empty() { "!".to_string() } else { y.value.clone() }).unwrap_or_default();
        actors.push(Actor {
            mv: u.moves[j].clone(),
            local: s - n[z].start,
            from_local: if from.is_some() && z > 0 { s - n[move_start(&n, z - 1, j)].start } else { 0.0 },
            from,
            blend: kit::progress(s - n[z].start, 0.0, 0.24),
            talk,
            x: match &p {
                Some(pl) => kit::lerp(pl.xs.get(j).copied().unwrap_or(u.xs[j]), u.xs[j], k),
                None => u.xs[j],
            },
            face: if two { if j == 1 { -20.0 } else { 20.0 } } else { 0.0 },
            mirror: two && j == 1,
            sign,
            point_up: u.screen.is_some(),
            coin: hp.iter().any(|q| q.kind == "coin"),
            robot: hp.iter().any(|q| q.kind == "robot"),
            side: if two { if j == 1 { 1.0 } else { -1.0 } } else if u.floor.is_some() { -1.0 } else { 1.0 },
        });
    }
    let set = f.text("set");
    let set = if ["baseplate", "park", "obby", "city"].contains(&set.as_str()) { set } else { "baseplate".into() };
    let time = f.text("time");
    let time = if ["day", "sunset", "night"].contains(&time.as_str()) { time } else { "day".into() };
    let cam = kit::camera(a, r, kit::Rect::FRAME);
    c.save();
    if kit::camera_moved(&cam) {
        kit::apply_camera(c, &cam, kit::Rect::FRAME);
    }
    let (pix, heads) = render_world(&World {
        set: &set,
        time: &time,
        t: s,
        travel: travel(&n, s, two),
        shot: v,
        looks: [look_of(&f.text("avatar"), DEFAULT_A), look_of(&f.text("avatar_b"), DEFAULT_B)],
        actors: &actors,
        floor: u.floor.as_ref().map(|(k, x, z)| Floor { kind: k.clone(), x: *x, z: *z }),
        hi: &o,
    });
    c.draw_image(&pix, 0.0, 0.0, W, H);
    c.set_fill_style(linear_gradient(0.0, H * 0.7, 0.0, H, &[(0.0, "rgba(6,6,10,0)"), (1.0, "rgba(6,6,10,0.5)")]));
    c.fill_rect(0.0, H * 0.7, W, H * 0.3);
    if u.screen.is_some() {
        screen_panel(c, r, &o);
    }
    let lit = w >= 0 && r >= 0.15;
    if w >= 0 {
        if let Some(hd) = heads.get(w as usize) {
            win_burst(c, *hd, r, &o);
        }
    }
    let min_top = if u.screen.is_some() { SCREEN.1 + SCREEN.3 + 24.0 } else { 250.0 };
    for (l, j) in heads.iter().enumerate() {
        if j.x < 0.04 || j.x > 0.96 || j.y < 0.0 || j.y > 1.0 {
            continue;
        }
        let z: Vec<&Prop> = u.props.iter().filter(|q| q.who == l).collect();
        let hb = z.iter().find(|q| q.kind == "bubble");
        let gt = z.iter().find(|q| q.kind == "think");
        if let Some(nm) = names.get(l).filter(|s| !s.is_empty()) {
            if hb.is_none() && gt.is_none() {
                name_tag(c, nm, *j, if lit && w == l as i32 { &o } else { "#FFFFFF" });
            }
        }
        if let Some(b) = hb {
            bubble(c, &b.value, *j, false, r, min_top);
        } else if let Some(g) = gt {
            bubble(c, &g.value, *j, true, r, min_top);
        }
        if z.iter().any(|q| q.kind == "question") {
            mark(c, "?", *j, r, s, &o);
        }
        if z.iter().any(|q| q.kind == "exclaim") {
            mark(c, "!", *j, r, s, &o);
        }
        if z.iter().any(|q| q.kind == "zzz") || u.moves[l] == "sleep" {
            mark(c, "z", *j, r, s, &o);
        }
    }
    let mode = {
        let m = f.text("captions");
        if m.is_empty() { "words".to_string() } else { m }
    };
    if mode == "title" {
        let same = prev.is_some_and(|fb| fb.headline.trim() == a.headline.trim());
        title_caption(c, &a.headline, if same || i == 0 { 1.0 } else { kit::ease_out(kit::progress(r, 0.0, 0.2)) }, &o);
    } else if mode != "off" {
        kit::word_captions(c, f, a, r, if u.screen.is_some() { 380.0 } else { 430.0 }, Some(&o));
    }
    let camtag = a.tag_value("cam").unwrap_or("");
    let close = matches!(camtag, "close" | "a" | "b" | "low") || actors.iter().any(|j| !j.sign.is_empty());
    pop_word(c, &a.a, r, if u.screen.is_some() { 1500.0 } else if close { 1410.0 } else if mode == "title" { 720.0 } else { 660.0 }, &o);
    c.restore();
    kit::post_effects(c, a, r);
    f.set_light(false);
}

const DEFAULT_A: &str = "skin=tan;shirt=#F97316;pants=#1F2937;hair=swoop:#2B1B10;print=bolt";
const DEFAULT_B: &str = "skin=brown;shirt=#22B8A6;pants=#111827;hair=short:#15121C;hat=headphones:#EDEDF2";
