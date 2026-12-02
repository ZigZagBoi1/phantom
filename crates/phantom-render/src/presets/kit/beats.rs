//! The beat timeline every "beats" scene runs on (`cs`), its flag parser (`m_`,
//! `Ote`, `d_`, `zte`, `Wte`), and per-beat timing helpers (`yw`, `Ma`, poll/chat
//! lengths, `Mx`, `u_`/`LU`).
//!
//! A beats field is one beat per line: `seconds | headline | visual | a | b | say | flags`.

use std::collections::BTreeMap;

use serde_json::Value;

use super::fields::{field_is_true, field_num, field_rows, field_str, js_number};
use super::math::hash01;
use super::text::split_semi;

/// `gS`: default gap after a voiced line (seconds).
pub const BEAT_GAP: f32 = 0.45;
/// `Lte`: lead-in before the voice starts in a beat (0.04 when the gap is shortened).
pub const VOICE_LEAD_IN: f32 = 0.15;

/// One timed effect from the flags (`d_`): `zoom@1.2=0.45,0.3`, `shake`, `boom@0.5`...
#[derive(Clone, Debug, PartialEq)]
pub struct Fx {
    /// `boom horn scratch ding buzzer boing honk sad bass whoosh pop impact riser`,
    /// `zoom shake fry flash freeze slowzoom`, or a recorded sound ([`super::sfx::SOUND_DESCRIPTIONS`]).
    pub kind: String,
    /// Seconds into the beat.
    pub at: f32,
    /// Focus point (0..1) for `zoom`; default 0.5.
    pub x: f32,
    /// Default 0.42.
    pub y: f32,
}

/// Parsed beat flags (`Ote`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flags {
    /// `"light"`, `"dark"` or `""`.
    pub theme: String,
    pub wipe: bool,
    /// Silence before the line (0..=3).
    pub pause: f32,
    /// Line pace override (0.7..=1.5).
    pub speed: Option<f32>,
    pub fx: Vec<Fx>,
    /// `"top" | "impact" | "over" | ""`.
    pub layout: String,
    /// Every other recognised scene flag (`cam=close`, `who=b`, `set=office`...), lowercased.
    pub tags: Vec<String>,
}

/// One beat of the timeline (`cs` output).
#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    pub start: f32,
    pub dur: f32,
    pub headline: String,
    /// Lowercased visual name (`"none"` when empty).
    pub visual: String,
    pub a: String,
    pub b: String,
    /// What the voice reads (`""` = silent).
    pub say: String,
    pub speed: f32,
    /// Seconds of voice (0 when there is no clip).
    pub vo_dur: f32,
    /// Seconds into the beat when the voice starts.
    pub vo_start: f32,
    /// `"light"` or `"dark"`.
    pub theme: String,
    pub wipe: bool,
    /// `motion` field is not `"calm"`.
    pub kinetic: bool,
    pub fx: Vec<Fx>,
    pub layout: String,
    pub tags: Vec<String>,
    /// Word start offsets from the voice clip (relative to `vo_start`).
    pub vo_words: Option<Vec<f32>>,
    /// Line is spoken by the asker (`who=a` with a separate asker voice).
    pub ask: bool,
}

impl Beat {
    pub fn end(&self) -> f32 {
        self.start + self.dur
    }
    pub fn is_light(&self) -> bool {
        self.theme == "light"
    }
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
    /// Value of the first `key=value` tag (`tag_value("cam")` → `Some("close")`).
    pub fn tag_value(&self, key: &str) -> Option<&str> {
        self.tags.iter().find_map(|t| t.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
    }
}

/// A voice clip for a line (from the TTS cache).
#[derive(Clone, Debug, PartialEq)]
pub struct VoiceClip {
    pub dur: f32,
    /// Word start times relative to the clip start.
    pub words: Option<Vec<f32>>,
}

/// What [`beats_with_voice`] asks the voice lookup for.
#[derive(Clone, Debug)]
pub struct VoiceLine<'a> {
    pub say: &'a str,
    pub speed: f32,
    /// Spoken with the asker voice.
    pub asker: bool,
}

/// `cs(fields)` without voice clips: every beat keeps its written length (plus
/// `pause`), `vo_dur = 0` (ElevenLabs voices get the JS length estimate).
pub fn beats(fields: &BTreeMap<String, Value>) -> Vec<Beat> {
    beats_with_voice(fields, &|line| recorded_clip(fields, line.say))
}

/// Key the engine uses for a spoken line in the hidden `_voice` field.
pub fn voice_key(say: &str) -> String {
    say.replace('*', "").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The clip the engine recorded for `say`, from the hidden `_voice` field
/// (`{ "<voice_key>": { "dur": secs, "words": [start, ...] } }`). With it, beats
/// stretch to fit the real voice and captions follow the spoken words.
pub fn recorded_clip(fields: &BTreeMap<String, Value>, say: &str) -> Option<VoiceClip> {
    let rec = fields.get("_voice")?.get(voice_key(say))?;
    let dur = rec.get("dur")?.as_f64()? as f32;
    let words = rec.get("words").and_then(|w| w.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64().map(|v| v as f32)).collect());
    Some(VoiceClip { dur, words })
}

/// `$te(say, speed)`: estimated seconds for an ElevenLabs line not bought yet.
pub fn estimate_say_seconds(say: &str, speed: f32) -> f32 {
    (0.1 + say.chars().count() as f32 / 18.0) / speed
}

/// `el(voice)`: an ElevenLabs voice id (`el:` + 8..40 alphanumerics).
pub fn is_elevenlabs(voice: &str) -> bool {
    voice.strip_prefix("el:").is_some_and(|id| (8..=40).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// `cs(fields)`: the beat timeline. `voice` returns the cached clip for a line, if any.
/// Each beat lasts its seconds (0.6..=12, default 3), stretched to fit
/// `lead-in + pause + voice + gap`, poll countdowns and chat threads.
pub fn beats_with_voice(fields: &BTreeMap<String, Value>, voice: &dyn Fn(&VoiceLine) -> Option<VoiceClip>) -> Vec<Beat> {
    let voiceover = field_is_true(fields, "voiceover");
    let voice_id = {
        let v = field_str(fields, "voice");
        if v.is_empty() { "am_michael".to_string() } else { v }
    };
    let el = is_elevenlabs(&voice_id);
    let el_speed = field_num(fields, "voice_speed", 1.0).clamp(0.7, 1.2);
    let asker_voice = fields.get("asker_voice").map(|_| field_str(fields, "asker_voice"));
    let has_asker = asker_voice.as_deref().is_some_and(|l| !l.is_empty() && l != voice_id && is_elevenlabs(l) == el);
    let asker_silent = matches!(fields.get("asker_speaks"), Some(Value::Bool(false))) && !has_asker;
    let rows = field_rows(fields, "beats");

    let line_say = |row: &[String]| -> (String, String, bool) {
        let (say, flags_raw) = say_and_flags(row);
        let who_a = flag_tokens(&flags_raw).iter().any(|t| t == "who=a");
        let say = if asker_silent && who_a { String::new() } else { say };
        (say, flags_raw, who_a && has_asker)
    };
    let base_speed = field_num(fields, "voice_speed", 1.2);
    // p: an ElevenLabs reel whose lines are all cached.
    let all_cached = el
        && voiceover
        && rows.iter().all(|r| {
            let (say, _, ask) = line_say(r);
            say.is_empty() || voice(&VoiceLine { say: &say, speed: el_speed, asker: ask }).is_some()
        });
    let estimate = el && voiceover && !all_cached && field_str(fields, "voice_free").is_empty();
    let w = if el && all_cached { el_speed } else { base_speed };
    let theme = if field_str(fields, "theme") == "dark" { "dark" } else { "light" };
    let kinetic = field_str(fields, "motion") != "calm";
    let gap = match fields.get("gap") {
        Some(v) if !(matches!(v, Value::String(s) if s.is_empty())) => field_num(fields, "gap", BEAT_GAP).clamp(0.0, 1.5),
        _ => BEAT_GAP,
    };
    let lead = if gap < BEAT_GAP { 0.04 } else { VOICE_LEAD_IN };

    let mut t = 0.0;
    rows.iter()
        .map(|row| {
            let cell = |i: usize| row.get(i).cloned().unwrap_or_default();
            let secs = js_number_str(&cell(0));
            let mut dur = if secs.is_finite() && secs > 0.0 { secs.clamp(0.6, 12.0) } else { 3.0 };
            let headline = cell(1);
            let (say, flags_raw, ask) = line_say(row);
            let flags = parse_flags(&flags_raw);
            let speed = if el && all_cached { w } else { flags.speed.unwrap_or(w) };
            let clip = if voiceover && !say.is_empty() && !estimate {
                voice(&VoiceLine { say: &say, speed, asker: ask })
            } else {
                None
            };
            let est = if estimate && !say.is_empty() { estimate_say_seconds(&say, el_speed) } else { 0.0 };
            let vo_start = lead + flags.pause;
            if let Some(c) = &clip {
                dur = dur.max(vo_start + c.dur + gap);
            } else if est > 0.0 {
                dur = dur.max(vo_start + est + gap);
            } else if flags.pause > 0.0 {
                dur += flags.pause;
            }
            let visual = row.get(2).map_or("none".to_string(), |v| v.to_lowercase());
            let vo_dur = clip.as_ref().map_or(est, |c| c.dur);
            if visual == "poll" {
                dur = dur.max(poll_length(vo_start, clip.as_ref().map_or(0.0, |c| c.dur)));
            }
            if visual == "chat" {
                dur = dur.max(chat_length(&cell(3), vo_start, vo_dur));
            }
            let beat = Beat {
                start: t,
                dur,
                headline,
                visual,
                a: cell(3),
                b: cell(4),
                say,
                speed,
                vo_dur,
                vo_start,
                theme: if flags.theme.is_empty() { theme.to_string() } else { flags.theme.clone() },
                wipe: flags.wipe,
                kinetic,
                fx: flags.fx,
                layout: flags.layout,
                tags: flags.tags,
                vo_words: clip.and_then(|c| c.words).filter(|w| !w.is_empty()),
                ask,
            };
            t += dur;
            beat
        })
        .collect()
}

/// Index of the beat playing at `t` (`findIndex(t >= start && t < end)`, else 0),
/// and seconds into it. `None` when there are no beats.
pub fn beat_at(beats: &[Beat], t: f32) -> Option<(usize, f32)> {
    if beats.is_empty() {
        return None;
    }
    let i = beats.iter().position(|b| t >= b.start && t < b.end()).unwrap_or(0);
    Some((i, t - beats[i].start))
}

/// Total length of the beats (`last.start + last.dur`, 3 when empty).
pub fn beats_length(beats: &[Beat]) -> f32 {
    beats.last().map_or(3.0, |b| b.start + b.dur)
}

fn js_number_str(s: &str) -> f32 {
    js_number(&Value::String(s.to_string()))
}

/// `zte(row)`: the line's `say` (default: [`default_say`] of the headline; `-` =
/// silent) and the raw flags. A 6-cell row whose 6th cell is all flags is read as flags.
pub fn say_and_flags(row: &[String]) -> (String, String) {
    let headline = row.get(1).cloned().unwrap_or_default();
    let mut say = row.get(5).map(|s| s.trim().to_string()).unwrap_or_default();
    let mut flags = row.iter().skip(6).cloned().collect::<Vec<_>>().join(" ");
    if row.len() == 6 && is_only_flags(&say) {
        flags = say;
        say = String::new();
    }
    let say = if say == "-" {
        String::new()
    } else if say.is_empty() {
        default_say(&headline)
    } else {
        say
    };
    (say, flags)
}

/// `Wte(headline)`: what the voice reads by default: stars removed, ` / ` parts joined
/// with `". "`, leading `>` chat markers dropped.
pub fn default_say(headline: &str) -> String {
    let h = headline.replace('*', "");
    split_on_slash(&h)
        .into_iter()
        .map(|p| p.trim_start().trim_start_matches('>').trim().to_string())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(". ")
}

/// Split on `/\s+\/\s+/` (a slash with whitespace on both sides).
fn split_on_slash(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == '/' {
                let mut k = j + 1;
                while k < chars.len() && chars[k].is_whitespace() {
                    k += 1;
                }
                if k > j + 1 {
                    out.push(std::mem::take(&mut cur));
                    i = k;
                    continue;
                }
            }
            cur.extend(&chars[i..j]);
            i = j;
            continue;
        }
        cur.push(chars[i]);
        i += 1;
    }
    out.push(cur);
    out
}

/// `m_(flags)`: lowercase, split on whitespace, then on `,` (except tokens like `zoom=0.4,0.3`).
pub fn flag_tokens(flags: &str) -> Vec<String> {
    flags
        .to_lowercase()
        .split_whitespace()
        .flat_map(|t| if has_eq_pair(t) { vec![t.to_string()] } else { t.split(',').map(String::from).collect() })
        .filter(|t| !t.is_empty())
        .collect()
}

/// Regex test `/=\d*\.?\d+,\d/` (unanchored).
fn has_eq_pair(t: &str) -> bool {
    let b = t.as_bytes();
    (0..b.len()).any(|i| {
        if b[i] != b'=' {
            return false;
        }
        let mut j = i + 1;
        while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.') {
            j += 1;
        }
        j + 1 < b.len() && b[j] == b',' && b[j + 1].is_ascii_digit() && is_decimal(&t[i + 1..j])
    })
}

/// `^\d*\.?\d+$`
pub fn is_decimal(s: &str) -> bool {
    let (int, frac) = match s.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    let digits = |x: &str| x.bytes().all(|c| c.is_ascii_digit());
    match frac {
        Some(f) => digits(int) && !f.is_empty() && digits(f),
        None => !int.is_empty() && digits(int),
    }
}

fn is_uint(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit())
}

fn one_of(s: &str, list: &[&str]) -> bool {
    list.contains(&s)
}

/// `^\d+(\.\d+)?$`
fn is_num_dot(s: &str) -> bool {
    match s.split_once('.') {
        Some((a, b)) => is_uint(a, 1, usize::MAX) && is_uint(b, 1, usize::MAX),
        None => is_uint(s, 1, usize::MAX),
    }
}

/// Layout words (`zU`).
pub const LAYOUTS: [&str; 3] = ["top", "impact", "over"];
/// Character actions (`UA`, checked by `nf`).
pub const CHARACTER_ACTIONS: [&str; 11] = ["talk", "point", "present", "shrug", "shock", "cheer", "think", "wave", "facepalm", "sad", "laugh"];
/// `nf(visual)`: the visual is a character action.
pub fn is_character_action(v: &str) -> bool {
    CHARACTER_ACTIONS.contains(&v)
}

// Scene vocabularies the flag validator needs (from each scene's field help).
const STICKMAN_SETS: [&str; 12] = ["bedroom", "kitchen", "office", "classroom", "hospital", "store", "street", "city", "door", "forest", "park", "camp"];
const STICKMAN_WEATHER: [&str; 6] = ["rain", "snow", "storm", "wind", "fog", "night"];
const DUO_SETS: [&str; 7] = ["cafe", "office", "street", "living", "party", "bar", "garage"];
const DUO_SHOTS: [&str; 6] = ["two", "close", "ots", "wide", "low", "group"];
const PS2_SETS: [&str; 10] = ["road", "street", "room", "office", "bar", "farm", "court", "bank", "city", "dump"];
const PS2_SHOTS: [&str; 6] = ["wide", "two", "mid", "close", "react", "insert"];
const PS2_TIMES: [&str; 3] = ["day", "dusk", "night"];
const TV_SETS: [&str; 9] = ["city", "room", "road", "desert", "space", "office", "ocean", "mountains", "studio"];
const HOSE_SETS: [&str; 9] = ["street", "house", "park", "farm", "city", "bank", "stage", "sea", "office"];
const PIXEL_SETS: [&str; 10] = ["city", "room", "office", "street", "forest", "desert", "space", "shop", "bank", "void"];

/// The union of every scene's flag regexes (`XA g_ ZA JA zA e_ t_ $A px n_ s_ a_ o_ c_`):
/// is `tok` a recognised scene tag?
pub fn is_scene_tag(tok: &str) -> bool {
    let kv = tok.split_once('=');
    let (k, v) = kv.unwrap_or((tok, ""));
    let has = kv.is_some();
    // bare words
    if !has
        && one_of(
            tok,
            &["push", "win", "knock", "crowd", "flip", "bw", "warm", "cool", "grain", "full", "orbit", "noclick", "clear", "astro", "whip", "solo", "title", "end", "static", "rain", "shake"],
        )
    {
        return true;
    }
    if !has {
        // `night` is in two scenes' lists, `day`/`dusk` are ps2 times of day.
        return PS2_TIMES.contains(&tok);
    }
    match k {
        // XA, JA, t_, $A, px
        "cam" => one_of(v, &["close", "wide", "a", "b", "c", "low", "far", "drift", "top", "front", "orbit"]),
        "win" => one_of(v, &["a", "b", "c"]),
        "who" => one_of(v, &["a", "b", "c"]),
        "day" => is_uint(v, 1, 3),
        "clock" => v.split_once(':').is_some_and(|(h, m)| is_uint(h, 1, 2) && is_uint(m, 2, 2)),
        "battery" => is_uint(v, 1, 3),
        "set" => {
            v == "none"
                || [&STICKMAN_SETS[..], &DUO_SETS, &PS2_SETS, &TV_SETS, &HOSE_SETS, &PIXEL_SETS].iter().any(|l| l.contains(&v))
        }
        "weather" => v == "clear" || STICKMAN_WEATHER.contains(&v),
        "enter" | "exit" => one_of(v, &["left", "right"]),
        // g_
        "pos" => is_uint(v, 1, 3),
        "style" => one_of(v, &["outline", "shadow", "plain", "box"]),
        "dim" | "blur" => is_decimal(v),
        // ZA
        "part" => one_of(v, &["1", "2", "3", "4"]),
        "act" => CHARACTER_ACTIONS.contains(&v),
        // zA
        "fill" => one_of(v, &["accent", "surface", "ink"]) || (v.len() == 6 && v.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))),
        // e_ and px
        "at" => {
            (1..=30).contains(&v.len()) && v.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"$%'+.-".contains(&c))
        }
        // px
        "age" => is_uint(v, 1, 7),
        "season" => one_of(v, &["spring", "summer", "autumn", "fall", "winter"]),
        "sky" => one_of(v, &["day", "dusk", "night"]),
        "grass" => one_of(v, &["long", "short"]),
        "on" => !v.is_empty() && v.bytes().all(|c| c.is_ascii_lowercase()),
        "block" => one_of(v, &["1", "2"]),
        "text" => (1..=24).contains(&v.len()) && v.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_$%&!.+'-".contains(&c)),
        // n_ s_ a_ o_ c_
        "shot" => DUO_SHOTS.contains(&v) || PS2_SHOTS.contains(&v),
        "ch" => is_uint(v, 1, 2),
        "choice" => (1..=40).contains(&v.chars().count()),
        "coins" => is_uint(v, 1, 9),
        "hp" => one_of(v, &["0", "1", "2", "3", "4", "5"]),
        _ => false,
    }
}

/// Sound effects that can be flags (`Fte`).
pub const SOUND_FLAGS: [&str; 13] = ["boom", "horn", "scratch", "ding", "buzzer", "boing", "honk", "sad", "bass", "whoosh", "pop", "impact", "riser"];
/// Picture effects that can be flags (`Ite`).
pub const PICTURE_FX: [&str; 6] = ["zoom", "shake", "fry", "flash", "freeze", "slowzoom"];

/// `d_(token)`: parse an effect flag `kind[@at][=x,y][@at]`; `None` when it is not one.
pub fn parse_fx(token: &str) -> Option<Fx> {
    let t = token.to_lowercase();
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_lowercase() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let kind = &t[..i];
    let num_at = |i: &mut usize| -> Option<String> {
        // @(\d+(?:\.\d+)?)
        if *i < b.len() && b[*i] == b'@' {
            let s = *i + 1;
            let mut j = s;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j == s {
                return None;
            }
            if j + 1 < b.len() && b[j] == b'.' && b[j + 1].is_ascii_digit() {
                j += 1;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
            }
            let v = t[s..j].to_string();
            *i = j;
            return Some(v);
        }
        None
    };
    let at1 = num_at(&mut i);
    let mut xy: Option<(String, String)> = None;
    if i < b.len() && b[i] == b'=' {
        let rest = &t[i + 1..];
        let end_pair = rest.find('@').unwrap_or(rest.len());
        let (x, y) = rest[..end_pair].split_once(',')?;
        if !is_decimal(x) || !is_decimal(y) {
            return None;
        }
        xy = Some((x.to_string(), y.to_string()));
        i += 1 + end_pair;
    }
    let at2 = num_at(&mut i);
    if i != b.len() {
        return None;
    }
    let known = SOUND_FLAGS.contains(&kind) || PICTURE_FX.contains(&kind) || super::sfx::is_described_sound(kind);
    if !known {
        return None;
    }
    let n: f32 = at1.or(at2).map_or(0.0, |s| s.parse().unwrap_or(0.0));
    let (x, y) = match xy {
        Some((x, y)) => (x.parse::<f32>().unwrap_or(0.0).clamp(0.0, 1.0), y.parse::<f32>().unwrap_or(0.0).clamp(0.0, 1.0)),
        None => (0.5, 0.42),
    };
    Some(Fx { kind: kind.to_string(), at: if n.is_finite() { n.max(0.0) } else { 0.0 }, x, y })
}

/// `Ute(s)`: the whole cell is flags (used to tell a 6th "say" cell from flags).
pub fn is_only_flags(s: &str) -> bool {
    let toks = flag_tokens(s);
    !toks.is_empty()
        && toks.iter().all(|n| {
            matches!(n.as_str(), "light" | "dark" | "wipe")
                || n.strip_prefix("pause=").is_some_and(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit() || c == b'.'))
                || n.strip_prefix("speed=").is_some_and(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit() || c == b'.'))
                || LAYOUTS.contains(&n.as_str())
                || is_scene_tag(n)
                || parse_fx(n).is_some()
        })
}

/// `Ote(flags)`: parse a flags cell.
pub fn parse_flags(flags: &str) -> Flags {
    let mut f = Flags::default();
    for n in flag_tokens(flags) {
        if let Some(fx) = parse_fx(&n) {
            f.fx.push(fx);
            continue;
        }
        if LAYOUTS.contains(&n.as_str()) {
            f.layout = n;
            continue;
        }
        if n == "light" || n == "dark" {
            f.theme = n;
        } else if n == "wipe" {
            f.wipe = true;
        } else if let Some(v) = n.strip_prefix("pause=") {
            let x = js_number_str(v);
            f.pause = if x.is_finite() { x } else { 0.0 }.clamp(0.0, 3.0);
        } else if let Some(v) = n.strip_prefix("speed=") {
            let x = js_number_str(v);
            if x.is_finite() && x > 0.0 {
                f.speed = Some(x.clamp(0.7, 1.5));
            }
        } else if is_scene_tag(&n) {
            f.tags.push(n);
        }
    }
    f
}

/// Poll timing constants (`$N`, `Ed`).
pub const POLL_MIN_START: f32 = 0.7;
pub const POLL_STEP: f32 = 0.75;

/// `$2(beat)`: when a poll's countdown starts.
pub fn poll_countdown_start(vo_start: f32, vo_dur: f32) -> f32 {
    POLL_MIN_START.max(if vo_dur > 0.0 { vo_start + vo_dur + 0.15 } else { POLL_MIN_START })
}

/// `Iee(beat)`: minimum length of a poll beat (countdown 3-2-1 plus 0.6 s).
pub fn poll_length(vo_start: f32, vo_dur: f32) -> f32 {
    poll_countdown_start(vo_start, vo_dur) + POLL_STEP * 3.0 + 0.6
}

/// One chat message (`V2`): `>text` = sent by me.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatMessage {
    pub text: String,
    pub me: bool,
}

/// `V2(a)`: chat messages from `"hi;>hello;..."`.
pub fn chat_messages(a: &str) -> Vec<ChatMessage> {
    split_semi(a)
        .into_iter()
        .map(|t| match t.strip_prefix('>') {
            Some(r) => ChatMessage { text: r.trim().to_string(), me: true },
            None => ChatMessage { text: t, me: false },
        })
        .filter(|m| !m.text.is_empty())
        .collect()
}

/// `QA(beat)`: when each chat message pops in (seconds into the beat), spread over
/// 88% of the voice by text length (0.8 s per message without voice).
pub fn chat_message_times(a: &str, vo_start: f32, vo_dur: f32) -> Vec<f32> {
    let msgs = chat_messages(a);
    if msgs.is_empty() {
        return Vec::new();
    }
    let total: f32 = msgs.iter().map(|m| m.text.chars().count() as f32 + 8.0).sum();
    let span = if vo_dur > 0.0 { vo_dur * 0.88 } else { msgs.len() as f32 * 0.8 };
    let mut acc = 0.0;
    msgs.iter()
        .map(|m| {
            let r = vo_start + 0.1 + span * acc / total;
            acc += m.text.chars().count() as f32 + 8.0;
            r
        })
        .collect()
}

/// `jee(beat)`: minimum length of a chat beat (last message + 1 s).
pub fn chat_length(a: &str, vo_start: f32, vo_dur: f32) -> f32 {
    chat_message_times(a, vo_start, vo_dur).last().map_or(0.0, |t| t + 1.0)
}

/// `yw(beat, words, wps)`: when each word is spoken (absolute seconds into the beat):
/// the voice's own word times, else spread over 95% of the voice by length, else
/// `wps` words per second (at least 0.5).
pub fn word_times(beat: &Beat, words: &[&str], wps: f32) -> Vec<f32> {
    if let Some(w) = &beat.vo_words {
        if w.len() == words.len() {
            return w.iter().map(|s| beat.vo_start + s).collect();
        }
    }
    if beat.vo_dur > 0.0 {
        let total: f32 = words.iter().map(|w| w.chars().count() as f32 + 1.0).sum();
        let mut acc = 0.0;
        return words
            .iter()
            .map(|w| {
                let r = beat.vo_start + beat.vo_dur * 0.95 * (acc / total);
                acc += w.chars().count() as f32 + 1.0;
                r
            })
            .collect();
    }
    (0..words.len()).map(|i| beat.vo_start + i as f32 / wps.max(0.5)).collect()
}

/// `Yz(frame, beat, words)`: the story headline's word times: 90% of the voice by
/// length, else `wps` field (default 3.4) words per second.
pub fn headline_word_times(fields: &BTreeMap<String, Value>, beat: &Beat, words: &[&str]) -> Vec<f32> {
    if beat.vo_dur > 0.0 {
        let total: f32 = words.iter().map(|w| w.chars().count() as f32 + 1.0).sum();
        let mut acc = 0.0;
        return words
            .iter()
            .map(|w| {
                let r = beat.vo_start + beat.vo_dur * 0.9 * (acc / total);
                acc += w.chars().count() as f32 + 1.0;
                r
            })
            .collect();
    }
    let wps = field_num(fields, "wps", 3.4);
    (0..words.len()).map(|i| beat.vo_start + i as f32 / wps).collect()
}

/// `Ma(say, t, start, dur)`: how open a talking mouth is (0..~0.9) at `t`: 0 outside
/// the line, 0.05 on spaces/punctuation, else a jittery `|sin|`.
pub fn mouth_open(say: &str, t: f32, start: f32, dur: f32) -> f32 {
    if say.is_empty() || dur <= 0.0 || t < start || t > start + dur {
        return 0.0;
    }
    let chars: Vec<char> = say.chars().collect();
    let i = (t - start) / dur;
    let idx = ((i * chars.len() as f32).floor() as usize).min(chars.len() - 1);
    let ch = chars[idx];
    if ch.is_whitespace() || ",.;:!?—-".contains(ch) {
        return 0.05;
    }
    let r = t * 11.0 + hash01((t * 4.0).floor()) * 2.0;
    0.25 + r.sin().abs() * 0.65 * (0.7 + hash01((t * 9.0).floor()) * 0.3)
}

/// Zoom spec `@x,y xZ` (`Mx`): focus point (0..1, default centre) and zoom (1..4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomSpec {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// `Mx(s)`: parse `"12.5 @0.7,0.3 x2"`.
pub fn parse_zoom(s: &str) -> ZoomSpec {
    let mut out = ZoomSpec { x: 0.5, y: 0.5, z: 1.0 };
    if let Some(at) = s.find('@') {
        let rest = s[at + 1..].trim_start();
        let num = |r: &str| -> (String, usize) {
            let n: String = r.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            let l = n.len();
            (n, l)
        };
        let (a, la) = num(rest);
        if la > 0 {
            let r2 = rest[la..].trim_start();
            if let Some(r3) = r2.strip_prefix(',') {
                let (b, lb) = num(r3.trim_start());
                if lb > 0 {
                    out.x = js_number_str(&a).clamp(0.0, 1.0);
                    out.y = js_number_str(&b).clamp(0.0, 1.0);
                }
            }
        }
    }
    let lower = s.to_lowercase();
    if let Some(p) = lower.find('x') {
        // first "x" followed (after spaces) by digits/dots — regex /x\s*([\d.]+)/i scans forward
        let mut from = p;
        while let Some(q) = lower[from..].find('x') {
            let i = from + q;
            let r = lower[i + 1..].trim_start();
            let n: String = r.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if !n.is_empty() {
                let v = js_number_str(&n);
                out.z = if v.is_nan() { f32::NAN } else { v.clamp(1.0, 4.0) };
                break;
            }
            from = i + 1;
        }
    }
    out
}

/// Normalised rect inside an image (`{x, y, w, h}` in 0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub const FULL: Area = Area { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
}

/// `u_(s)` + `LU`: an image path with an optional area: `"shot.png @0.5,0.4"` (2× zoom
/// there), `"@0.5,0.4 x3"` (3×), or `"@x,y,w,h"`.
pub fn parse_image_ref(s: &str) -> (String, Area) {
    let s = s.trim();
    // /^(.*?)\s+(@[\d.,\sx]+)$/i
    if let Some(at) = s.find(|c: char| c == '@') {
        let (path, spec) = s.split_at(at);
        if path.ends_with(char::is_whitespace)
            && spec[1..].chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',' || c.is_whitespace() || c == 'x' || c == 'X')
            && spec.len() > 1
        {
            return (path.trim().to_string(), parse_area(spec));
        }
    }
    (s.to_string(), Area::FULL)
}

/// `LU(spec)`: the `@...` part of [`parse_image_ref`].
pub fn parse_area(spec: &str) -> Area {
    let body = spec.trim().trim_start_matches('@');
    let (nums, zoom) = match body.to_lowercase().split_once('x') {
        Some((a, b)) => (a.to_string(), Some(b.trim().to_string())),
        None => (body.to_string(), None),
    };
    let parts: Vec<String> = nums.split(',').map(|p| p.trim().to_string()).collect();
    let ok = |p: &String| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit() || c == '.');
    if !(parts.len() == 2 || parts.len() == 4) || !parts.iter().all(ok) || zoom.as_ref().is_some_and(|z| !ok(z)) {
        return Area::FULL;
    }
    let n = |p: &str| {
        let v = js_number_str(p);
        if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
    };
    if parts.len() == 4 {
        let w = n(&parts[2]).max(0.05);
        let h = n(&parts[3]).max(0.05);
        return Area { x: n(&parts[0]).min(1.0 - w), y: n(&parts[1]).min(1.0 - h), w, h };
    }
    let z = zoom.map_or(2.0, |z| {
        let v = js_number_str(&z);
        if v.is_finite() && v != 0.0 { v.clamp(1.0, 4.0) } else { 1.0 }
    });
    let i = 1.0 / z;
    Area { x: (1.0 - i).min((n(&parts[0]) - i / 2.0).max(0.0)), y: (1.0 - i).min((n(&parts[1]) - i / 2.0).max(0.0)), w: i, h: i }
}

/// `is_num_dot` re-export for scene parsers (`^\d+(\.\d+)?$`).
pub fn is_plain_number(s: &str) -> bool {
    is_num_dot(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fields(v: Value) -> BTreeMap<String, Value> {
        v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    #[test]
    fn flags() {
        let f = parse_flags("dark wipe pause=1.2 speed=2 zoom@1.2=0.45,0.3 boom@1.2 shake cam=close who=b bogus=1 top");
        assert_eq!(f.theme, "dark");
        assert!(f.wipe);
        assert_eq!(f.pause, 1.2);
        assert_eq!(f.speed, Some(1.5));
        assert_eq!(f.layout, "top");
        assert_eq!(f.tags, vec!["cam=close", "who=b"]);
        assert_eq!(f.fx.len(), 3);
        assert_eq!(f.fx[0], Fx { kind: "zoom".into(), at: 1.2, x: 0.45, y: 0.3 });
        assert_eq!(f.fx[1], Fx { kind: "boom".into(), at: 1.2, x: 0.5, y: 0.42 });
        assert_eq!(flag_tokens("A,B zoom=0.5,0.3"), vec!["a", "b", "zoom=0.5,0.3"]);
        assert!(parse_fx("nothing").is_none());
        assert_eq!(parse_fx("zoom=0.5,0.3@2").unwrap().at, 2.0);
        assert!(is_only_flags("dark wipe"));
        assert!(!is_only_flags("hello there"));
    }

    #[test]
    fn says() {
        assert_eq!(default_say("Copy the *smart money* / > We tested it"), "Copy the smart money. We tested it");
        let row: Vec<String> = ["3", "Head *line*", "title", "a", "b", "dark wipe"].iter().map(|s| s.to_string()).collect();
        assert_eq!(say_and_flags(&row), ("Head line".to_string(), "dark wipe".to_string()));
        let row2: Vec<String> = ["3", "Head", "title", "a", "b", "-", "dark"].iter().map(|s| s.to_string()).collect();
        assert_eq!(say_and_flags(&row2), (String::new(), "dark".to_string()));
    }

    #[test]
    fn timeline() {
        let f = fields(json!({
            "beats": "3.6 | One | title | 9.3M | x\n0.2 | Two | poll | a;b | | | pause=1\nabc | Three | chat | hi;>yo;sure | Bob",
            "theme": "dark"
        }));
        let b = beats(&f);
        assert_eq!(b.len(), 3);
        assert_eq!(b[0].start, 0.0);
        assert!((b[0].dur - 3.6).abs() < 1e-5);
        assert_eq!(b[0].theme, "dark");
        assert_eq!(b[0].say, "One");
        // 0.2 clamps to 0.6, plus the pause → 1.6, then the poll minimum
        assert!((b[1].vo_start - (VOICE_LEAD_IN + 1.0)).abs() < 1e-5);
        assert!((b[1].dur - poll_length(b[1].vo_start, 0.0).max(1.6)).abs() < 1e-5);
        assert!((b[2].start - (b[0].dur + b[1].dur)).abs() < 1e-5);
        assert_eq!(b[2].dur, 3.0f32.max(chat_length("hi;>yo;sure", VOICE_LEAD_IN, 0.0)));
        assert_eq!(beat_at(&b, 0.1).unwrap().0, 0);
        assert_eq!(beat_at(&b, 100.0).unwrap().0, 0);

        // voice clips stretch beats
        let v = beats_with_voice(&fields(json!({"beats": "1 | Hello there", "voiceover": true})), &|_| Some(VoiceClip { dur: 2.0, words: None }));
        assert!((v[0].dur - (VOICE_LEAD_IN + 2.0 + BEAT_GAP)).abs() < 1e-5);
        assert_eq!(v[0].vo_dur, 2.0);
    }

    #[test]
    fn word_timing_and_mouth() {
        let mut b = beats(&fields(json!({"beats": "3 | a b"})))[0].clone();
        assert_eq!(word_times(&b, &["a", "bb"], 2.0), vec![b.vo_start, b.vo_start + 0.5]);
        b.vo_dur = 1.0;
        let w = word_times(&b, &["a", "bb"], 2.0);
        assert!((w[1] - (b.vo_start + 0.95 * 2.0 / 5.0)).abs() < 1e-5);
        assert_eq!(mouth_open("", 1.0, 0.0, 2.0), 0.0);
        assert_eq!(mouth_open("a b", 0.0, 1.0, 2.0), 0.0);
        assert_eq!(mouth_open("a b", 1.5, 1.0, 1.5), 0.05);
        let m = mouth_open("aaaa", 1.2, 1.0, 1.0);
        assert!((0.25..=0.9).contains(&m));
    }

    #[test]
    fn specs() {
        assert_eq!(parse_zoom("12 @0.7,0.3 x2"), ZoomSpec { x: 0.7, y: 0.3, z: 2.0 });
        assert_eq!(parse_zoom("nothing"), ZoomSpec { x: 0.5, y: 0.5, z: 1.0 });
        let (p, a) = parse_image_ref("shots/a.png @0.5,0.5");
        assert_eq!(p, "shots/a.png");
        assert_eq!(a, Area { x: 0.25, y: 0.25, w: 0.5, h: 0.5 });
        assert_eq!(parse_image_ref("a.png").1, Area::FULL);
        assert_eq!(parse_area("@0.1,0.2,0.5,0.5"), Area { x: 0.1, y: 0.2, w: 0.5, h: 0.5 });
        assert!(is_decimal(".5") && is_decimal("5") && !is_decimal("5.") && !is_decimal(""));
        assert_eq!(chat_messages("hi; >yo ;>"), vec![ChatMessage { text: "hi".into(), me: false }, ChatMessage { text: "yo".into(), me: true }]);
    }
}
