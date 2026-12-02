//! Sound-effect cues from a beat timeline, ported from `mU`, `Wee`, `Gee` and
//! `qee` (`deobfuscated.js` ~49609–50616).

use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

use crate::presets::kit::{self, Beat};

/// One raw cue as the JS built it: time, kind, gain (before the effects level), length.
#[derive(Debug, Clone, PartialEq)]
pub struct Raw {
    pub t: f32,
    pub kind: String,
    pub gain: f32,
    pub dur: Option<f32>,
}

/// Which style family the fields belong to; the JS sniffed this from the field keys.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    /// Stick-figure scenes (`pU`: has `line` and `gear`).
    pub stick: bool,
    /// Toon scenes with a palette and a cast (`Oee`).
    pub palette_cast: bool,
    /// Cast scenes with a set and time of day, no toon or palette (`Uee`).
    pub cast_set: bool,
    /// `toon` field: `dio`, `pixel`, `hose`, `tv` or empty.
    pub toon: String,
    /// The `set` field when the style has one.
    pub set: Option<String>,
    /// The `time` field when the style has one.
    pub time: Option<String>,
    /// `ambience` = off.
    pub ambience_off: bool,
}

impl Style {
    /// Detect the style family from the resolved fields, as the JS did.
    pub fn detect(f: &BTreeMap<String, Value>) -> Self {
        let has = |k: &str| f.contains_key(k);
        let s = |k: &str| match f.get(k) {
            Some(Value::String(v)) => Some(v.clone()),
            _ => None,
        };
        Self {
            stick: has("line") && has("gear"),
            palette_cast: has("palette") && has("cast"),
            cast_set: !has("toon") && !has("palette") && has("cast") && has("set") && has("time"),
            toon: s("toon").unwrap_or_default(),
            set: s("set"),
            time: s("time"),
            ambience_off: s("ambience").as_deref() == Some("off"),
        }
    }
    pub fn with_toon(mut self, toon: &str) -> Self {
        self.toon = toon.to_string();
        self
    }
}

/// Collects cues for one beat (`r(...)`: dropped when past the beat's end).
struct At<'a> {
    out: &'a mut Vec<Raw>,
    start: f32,
    dur: f32,
}

impl At<'_> {
    fn r(&mut self, l: f32, kind: &str, gain: f32) {
        self.rd(l, kind, gain, None);
    }
    fn rd(&mut self, l: f32, kind: &str, gain: f32, dur: Option<f32>) {
        if l < self.dur {
            self.out.push(Raw { t: self.start + l, kind: kind.to_string(), gain, dur });
        }
    }
}

/// UI states of the morph scene (`tU`).
const UI_STATES: [&str; 20] = [
    "button", "pill", "toggle", "checkbox", "slider", "loader", "progress", "search", "input", "notify", "panel", "player",
    "graph", "message", "avatar", "tabs", "icon", "window", "logo", "word",
];
/// Cutaway builds (`WA`).
const BUILDS: [&str; 14] =
    ["house", "basement", "pool", "pond", "well", "pipe", "cable", "septic", "tunnel", "bunker", "cave", "tree", "garden", "water"];
/// Extra character poses (`Pee`).
const POSES: [&str; 14] =
    ["idle", "thumbsup", "angry", "walk", "run", "sit", "type", "phone", "sleep", "fall", "jump", "dance", "groove", "spin"];
/// Stick-figure props → (offset, kind, gain) (`Dee`).
const STICK_PROPS: &[(&str, f32, &str, f32)] = &[
    ("sign", 0.12, "pop", 0.45), ("bubble", 0.12, "pop", 0.4), ("think", 0.12, "pop", 0.4), ("arrow", 0.15, "whoosh", 0.25),
    ("bulb", 0.18, "ding", 0.4), ("question", 0.15, "boing", 0.3), ("exclaim", 0.12, "pop", 0.5), ("sweat", 0.2, "pop", 0.3),
    ("money", 0.2, "ding", 0.35), ("key", 0.2, "tick", 0.45), ("torch", 0.1, "click", 0.5), ("phone", 0.25, "tick", 0.35),
    ("chart", 0.1, "riser", 0.3), ("coffee", 0.25, "tick", 0.3), ("bag", 0.2, "whoosh", 0.2), ("food", 0.25, "pop", 0.3),
    ("bottle", 0.25, "pop", 0.3),
];
/// Held props → recorded sound (`Bee`).
const PROP_SOUNDS: &[(&str, &str, f32)] = &[
    ("cash", "cash", 0.8), ("money", "cash", 0.8), ("coin", "coin", 0.8), ("bag", "cloth", 0.6), ("trashbag", "thud", 0.55),
    ("phone", "phone", 0.5), ("letter", "paper", 0.7), ("card", "paper", 0.5), ("sign", "paper", 0.4), ("laptop", "uiclick", 0.6),
    ("keys", "keys", 0.7), ("key", "keys", 0.7), ("briefcase", "thud", 0.4), ("drive", "clang", 0.3), ("shovel", "stone", 0.6),
    ("gavel", "knock", 0.9), ("burger", "squish", 0.4), ("food", "squish", 0.35), ("mug", "drink", 0.5), ("cup", "drink", 0.5),
    ("coffee", "drink", 0.5), ("bottle", "glass", 0.45), ("glass", "glass", 0.45), ("trophy", "bell", 0.4),
    ("goldbar", "clang", 0.5), ("ring", "bell", 0.35), ("torch", "uiclick", 0.4),
];
/// Actions → recorded sound (`Lee`), and per-toon overrides (`VN`).
const ACTION_SOUNDS: &[(&str, f32, &str, f32)] = &[
    ("dig", 0.35, "stone", 0.7), ("drink", 0.4, "drink", 0.6), ("phone", 0.2, "phone", 0.5), ("facepalm", 0.25, "punch", 0.3),
    ("anger", 0.3, "thud", 0.35), ("angry", 0.3, "thud", 0.35), ("shock", 0.05, "swish", 0.35), ("walk", 0.1, "step", 0.35),
    ("run", 0.05, "step", 0.45), ("type", 0.15, "uiclick", 0.35),
];
const TOON_ACTIONS: &[(&str, &str, f32, &str, f32)] = &[
    ("pixel", "jump", 0.05, "jump", 0.5), ("pixel", "fall", 0.25, "uierror", 0.45), ("pixel", "happy", 0.1, "powerup", 0.4),
    ("pixel", "shock", 0.05, "blip", 0.45), ("pixel", "walk", 0.1, "blip", 0.12), ("pixel", "run", 0.05, "blip", 0.14),
    ("pixel", "type", 0.15, "blip", 0.25), ("hose", "jump", 0.05, "boing", 0.5), ("hose", "shock", 0.05, "squeak", 0.45),
    ("hose", "fall", 0.25, "thud", 0.55), ("hose", "sneak", 0.1, "pizzi", 0.45), ("hose", "happy", 0.1, "sax", 0.35),
    ("hose", "dance", 0.1, "sax", 0.35), ("hose", "whistle", 0.2, "pizzi", 0.3), ("tv", "shock", 0.05, "blip", 0.4),
    ("tv", "fall", 0.25, "thud", 0.45), ("tv", "jump", 0.05, "jump", 0.35), ("tv", "type", 0.15, "uiclick", 0.35),
];
/// Diorama pieces → recorded sound (`$ee`).
const PIECE_SOUNDS: &[(&str, &str, f32)] = &[
    ("car", "cardoor", 0.55), ("truck", "cardoor", 0.55), ("van", "cardoor", 0.55), ("tractor", "engine", 0.35),
    ("rocket", "clang", 0.45), ("person", "stepgrass", 0.45), ("crowd", "stepgrass", 0.5), ("dog", "dog", 0.5),
    ("coins", "coin", 0.7), ("gold", "clang", 0.5), ("chest", "creak", 0.5), ("campfire", "fire", 0.5),
    ("server", "uiclick", 0.5), ("desk", "uiclick", 0.45), ("atm", "uiclick", 0.45), ("robot", "zap", 0.35),
    ("fountain", "splash", 0.35), ("bell", "bell", 0.4), ("money", "cash", 0.6), ("volcano", "stone", 0.5),
];
const BUILDINGS: [&str; 14] =
    ["house", "cabin", "mansion", "shop", "office", "tower", "factory", "warehouse", "barn", "castle", "tent", "shed", "garage", "stand"];
const NATURE: [&str; 10] = ["tree", "pine", "palm", "bush", "rock", "flowers", "cactus", "crops", "hay", "volcano"];
const VEHICLES: [&str; 6] = ["car", "truck", "tractor", "boat", "rocket", "van"];
const THINGS: [&str; 25] = [
    "fence", "mailbox", "lamp", "bench", "sign", "statue", "fountain", "flag", "campfire", "solar", "windmill", "dish", "server",
    "desk", "coins", "gold", "chest", "grill", "swing", "trampoline", "hottub", "crane", "billboard", "atm", "money",
];
const LIVING: [&str; 5] = ["person", "crowd", "dog", "cow", "robot"];
const DIO_ACTIONS: [&str; 17] = [
    "mow", "rain", "snow", "storm", "fire", "flood", "drain", "grow", "clear", "night", "day", "launch", "quake", "tornado",
    "meteor", "erupt", "tsunami",
];
/// Storeys of a building (`z2`) for the construction time (`sU`).
const STOREYS: &[(&str, f32)] = &[
    ("house", 2.0), ("cabin", 2.0), ("mansion", 3.0), ("shop", 2.0), ("office", 5.0), ("tower", 9.0), ("factory", 3.0),
    ("warehouse", 2.0), ("barn", 2.0), ("castle", 4.0), ("garage", 1.0), ("shed", 1.0),
];
const STORM_AT: f32 = 0.35; // qA
const KNOCKS: [f32; 3] = [0.25, 0.5, 0.75]; // KA

fn lookup3<'a>(t: &'a [(&str, &'a str, f32)], k: &str) -> Option<(&'a str, f32)> {
    t.iter().find(|e| e.0 == k).map(|e| (e.1, e.2))
}

/// Prop names of a `b` cell (`GN`): "a:bag=red;phone" → ["bag", "phone"].
fn prop_names(b: &str) -> Vec<String> {
    b.split(';').map(strip_slot).filter(|s| !s.is_empty()).collect()
}

fn strip_slot(p: &str) -> String {
    // /^\s*[abc]\s*:/i
    let s = p.trim_start();
    let mut rest = s;
    if s.starts_with(['a', 'b', 'c', 'A', 'B', 'C']) {
        if let Some(r) = s[1..].trim_start().strip_prefix(':') {
            rest = r;
        }
    }
    rest.split('=').next().unwrap_or("").trim().to_lowercase()
}

/// `Pu`: parsed diorama things.
struct Thing {
    kind: u8, // 0 piece, 1 under, 2 action
    name: String,
    count: u32,
    remove: bool,
}

fn things(v: &str) -> Vec<Thing> {
    let mut out = Vec::new();
    let is_piece = |s: &str| [&BUILDINGS[..], &NATURE, &VEHICLES, &THINGS, &LIVING].iter().any(|l| l.contains(&s));
    for part in v.to_lowercase().split('+') {
        let mut s = part.trim().to_string();
        if s.is_empty() {
            continue;
        }
        let remove = s.starts_with('-');
        if remove {
            s = s[1..].trim().to_string();
        }
        let mut count = 1;
        if let Some(p) = s.find(['*', 'x']).filter(|&p| p > 0) {
            let (name, n) = (s[..p].trim(), s[p + 1..].trim());
            if name.chars().all(|c| c.is_ascii_lowercase()) && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
                count = n.parse::<u32>().unwrap_or(1).clamp(1, 24);
                s = name.to_string();
            }
        }
        if s == "all" && remove {
            out.push(Thing { kind: 0, name: s, count: 1, remove: true });
        } else if is_piece(&s) {
            out.push(Thing { kind: 0, name: s, count, remove });
        } else if BUILDS.contains(&s.as_str()) && !matches!(s.as_str(), "house" | "tree" | "garden") {
            out.push(Thing { kind: 1, name: s, count: 1, remove });
        } else if DIO_ACTIONS.contains(&s.as_str()) {
            out.push(Thing { kind: 2, name: s, count: 1, remove: false });
        }
    }
    out
}

fn first_word(v: &str) -> String {
    v.split('/').next().unwrap_or("").trim().to_string()
}

fn tag_val<'a>(b: &'a Beat, k: &str) -> &'a str {
    b.tags.iter().find_map(|t| t.strip_prefix(k).and_then(|r| r.strip_prefix('='))).unwrap_or("")
}

fn sound_flag(k: &str) -> bool {
    kit::SOUND_FLAGS.contains(&k) || kit::is_described_sound(k)
}

/// `mU`: every cue of the reel (effects, props, actions and ambience).
pub fn cues(beats: &[Beat], st: &Style) -> Vec<Raw> {
    let mut n = Vec::new();
    for (a, i) in beats.iter().enumerate() {
        let mut c = At { out: &mut n, start: i.start, dur: i.dur };
        let o = first_word(&i.visual);
        if st.stick && a > 0 {
            let l = &beats[a - 1];
            let cam = |b: &Beat| b.tags.iter().find(|t| t.starts_with("cam=")).cloned().unwrap_or_default();
            if cam(l) != cam(i) || i.has_tag("push") {
                c.rd(0.02, "whoosh", 0.22, Some(0.35));
            }
            if l.visual != i.visual {
                c.r(0.08, "tick", 0.25);
            }
            let prev: HashSet<String> = l.b.split(';').map(strip_slot).collect();
            let mut u = 0;
            for f in i.b.split(';') {
                let p = strip_slot(f);
                if let Some(&(_, off, kind, g)) = STICK_PROPS.iter().find(|e| e.0 == p) {
                    if !prev.contains(&p) && u < 2 {
                        let d = matches!(kind, "riser" | "whoosh").then_some(0.4);
                        c.rd(off + u as f32 * 0.12, kind, g, d);
                        u += 1;
                    }
                }
            }
            if i.dur > 3.2 {
                c.rd(i.dur * 0.55, "whoosh", 0.15, Some(0.3));
            }
        }
        if i.wipe {
            c.r(0.0, "whoosh", 1.0);
        } else if i.kinetic && a > 0 {
            c.rd(0.0, "whoosh", 0.4, Some(0.3));
        }
        if i.tags.iter().any(|t| t.starts_with("part=")) {
            c.rd(0.0, "whoosh", 0.5, Some(0.35));
        }
        if i.has_tag("who=a") && i.say.is_empty() && o == "none" {
            c.r(0.08, "pop", 0.6);
        }
        if st.stick && a > 0 && i.tags.iter().any(|t| t.starts_with("set=") && t != "set=none") {
            c.rd(0.0, "whoosh", 0.55, Some(0.3));
        }
        if i.has_tag("weather=storm") {
            c.r(STORM_AT, "boom", 0.8);
        }
        if i.has_tag("knock") {
            for k in KNOCKS {
                c.r(k, "impact", 0.2);
            }
        }
        if i.tags.iter().any(|t| t.starts_with("enter=")) {
            c.rd(0.05, "whoosh", 0.3, Some(0.25));
        }
        if UI_STATES.contains(&o.as_str()) {
            let l = i.dur * 0.3;
            if a > 0 && !i.has_tag("noclick") {
                c.r(0.0, "click", 0.9);
            }
            c.rd(0.02, "whoosh", 0.25, Some(0.22));
            match o.as_str() {
                "toggle" | "tabs" => c.r(l + 0.1, "tick", 0.7),
                "checkbox" => c.r(l + 0.12, "pop", 0.7),
                "notify" => c.r(0.18, "ding", 0.55),
                "message" => c.r(l, "pop", 0.55),
                "search" | "input" => {
                    for k in 0..5 {
                        c.r(i.dur * 0.12 + k as f32 * 0.11 * i.dur, "tick", 0.3);
                    }
                }
                "logo" | "word" => c.r(0.12, "impact", 0.5),
                _ => {}
            }
        }
        if BUILDS.contains(&o.as_str()) && st.toon != "dio" {
            c.rd(0.05, "whirr", 0.45, Some(0.8));
            c.r(0.75, "pop", 0.7);
            if !i.b.trim().is_empty() {
                c.r(1.1, "ding", 0.4);
            }
        }
        visual_cues(&mut c, i, a, &o);
        if (kit::is_character_action(&o) || POSES.contains(&o.as_str())) && !i.a.is_empty() {
            c.r(0.35, "pop", 0.7);
        }
        for f in &i.fx {
            if sound_flag(&f.kind) {
                c.r(f.at, &f.kind, 1.0);
            }
        }
    }
    n.extend(prop_cues(beats, st));
    n.extend(ambience(beats, st));
    n
}

/// The per-visual switch of `mU`.
fn visual_cues(c: &mut At, i: &Beat, a: usize, o: &str) {
    let w2 = kit::loose_number;
    match o {
        "sun" | "orbit" => {
            if i.a.trim().eq_ignore_ascii_case("gone") {
                c.rd(i.dur * 0.42 - 0.6, "riser", 0.6, Some(0.6));
                c.r(i.dur * 0.42, "boom", 0.8);
            } else {
                c.rd(0.05, "whoosh", 0.3, Some(0.5));
            }
        }
        "impact" => {
            let hit = (i.dur * 0.55).min(1.6);
            c.rd(0.1, "riser", 0.7, Some(hit - 0.1));
            c.r(hit, "boom", 1.0);
        }
        "blackhole" => c.r(0.05, "bass", 0.7),
        "compare" => {
            let n = i.a.split([';', ',']).filter(|s| !s.is_empty()).count();
            for l in 0..(if n == 0 { 2 } else { n }).min(4) {
                c.r(0.15 + l as f32 * 0.35, "pop", 0.6);
            }
        }
        "clock" => {
            for l in 0..((i.dur / 0.25).floor() as i32).clamp(0, 12) {
                c.r(0.25 + l as f32 * 0.25, "tick", 0.35);
            }
        }
        "earth" | "moon" | "planet" | "surface" => c.rd(0.03, "whoosh", 0.3, Some(0.45)),
        "astronaut" => c.r(0.1, "boing", 0.35),
        "chip" => c.r(0.15, "pop", 0.7),
        "title" => c.r(0.06, "impact", if a == 0 { 0.9 } else { 0.6 }),
        "number" => {
            c.rd(0.2, "whirr", 0.7, Some(0.9));
            if w2(&i.a) < 0.0 {
                c.r(1.1, "impact", 0.55);
            } else {
                c.r(1.1, "tick", 1.0);
            }
            if i.kinetic {
                c.r(1.1, "pop", 0.6);
            }
        }
        "chart" => {
            let l: Vec<f32> = i
                .a
                .split([',', ';'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|t| w2(t.rfind(':').map_or(t, |n| &t[n + 1..])))
                .collect();
            let span = (i.dur - 1.1).clamp(1.2, 2.8);
            let mut h = l.first().copied().unwrap_or(0.0);
            for u in 1..l.len() {
                let f = 0.2 + span * (u - 1) as f32 / (l.len() - 1) as f32;
                let p = 0.2 + span * u as f32 / (l.len() - 1) as f32;
                if l[u] > l[u - 1] * 1.3 {
                    c.rd(f, "riser", 0.8, Some(p - f));
                }
                if h > 0.0 && l[u] < h * 0.5 && l[u - 1] >= h * 0.5 {
                    c.r(p, "impact", 1.0);
                } else {
                    c.r(p, "tick", 0.5);
                }
                h = h.max(l[u]);
            }
        }
        "flow" => {
            c.r(0.3, "whoosh", 0.6);
            c.r(1.2, "pop", 0.8);
            if !i.b.is_empty() {
                c.r(1.35, "whoosh", 0.8);
            }
        }
        "dots" => {
            c.rd(0.2, "whirr", 0.6, Some(1.6));
            c.r(1.85, "tick", 1.0);
        }
        "wallet" => {
            c.r(0.12, "pop", 0.7);
            let l = kit::split_semi(&i.b);
            for (h, v) in l.iter().enumerate() {
                let last = h == l.len() - 1;
                let neg = w2(v.rsplit(':').next().unwrap_or("")) < 0.0;
                c.r(0.9 + h as f32 * 0.35, if neg && last { "impact" } else { "tick" }, if last { 0.6 } else { 0.8 });
            }
        }
        "bars" => {
            for k in 0..kit::split_semi(&i.a).len() {
                c.r(0.25 + k as f32 * 0.22, "tick", 0.8);
            }
        }
        "wallets" => c.rd(0.2, "whirr", 0.5, Some(0.9)),
        "lag" => {
            c.rd(0.15, "riser", 0.7, Some(1.3));
            c.r(0.55, "pop", 0.8);
            c.r(1.0, "pop", 0.9);
        }
        "steps" => {
            for k in 0..kit::split_semi(&i.a).len() {
                c.r(0.2 + k as f32 * 0.3, "pop", 0.7);
            }
        }
        "card" => {
            c.r(0.12, "pop", 0.7);
            for k in 0..kit::split_semi(&i.b).len() {
                c.r(0.35 + k as f32 * 0.35, "tick", 0.7);
            }
        }
        "follow" => c.r(1.05, "click", 1.0),
        "poll" => {
            c.r(0.1, "pop", 0.7);
            c.r(0.22, "pop", 0.7);
            let s = kit::poll_countdown_start(i.vo_start, i.vo_dur);
            for l in 0..3 {
                c.r(s + l as f32 * 0.75, "tick", 1.1);
            }
            c.r(s + 0.75 * 3.0, "pop", 0.9);
        }
        "coin" => {
            c.rd(0.05, "whirr", 0.6, Some(0.9));
            c.r(1.0, "impact", 0.7);
            c.r(1.05, "tick", 1.0);
        }
        "crosshair" => {
            let src = if i.a.is_empty() { "cross;dot;circle;t;chevron;x" } else { &i.a };
            let l = kit::split_semi(src).len().max(1);
            let shift = if i.start == 0.0 { -0.75 } else { 0.0 };
            for h in 0..l {
                let u = 0.45 + h as f32 * 0.5 + shift;
                if u < 0.05 {
                    continue;
                }
                if u > i.dur - 0.1 {
                    break;
                }
                c.r(u, if h == 0 { "pop" } else { "click" }, if h == 0 { 0.8 } else { 0.75 });
                c.r(u + 0.01, "tick", 0.6);
            }
        }
        "radar" => {
            let shift = if i.start == 0.0 { 0.5 } else { 0.0 };
            let src = if i.a.is_empty() { "Footsteps:left;Gunshot:right;Footsteps:front-right" } else { &i.a };
            for (h, s) in kit::split_semi(src).iter().enumerate() {
                let name = s.split(':').next().unwrap_or("").trim().to_lowercase();
                let name = if name.is_empty() { "sound".to_string() } else { name };
                let any = |ws: &[&str]| ws.iter().any(|w| name.contains(w));
                let kind = if any(&["step", "foot", "walk", "run"]) {
                    "steps"
                } else if any(&["shot", "gun", "fire", "snip", "explo", "bang"]) {
                    "shot"
                } else {
                    "other"
                };
                let offs: &[f32] = if kind == "steps" { &[0.0, 0.3, 0.6] } else { &[0.0] };
                for u in offs {
                    let f = 0.4 + h as f32 + u - shift;
                    if f < 0.0 || f > i.dur - 0.1 {
                        continue;
                    }
                    match kind {
                        "shot" => c.r(f, "impact", 0.75),
                        "steps" => c.r(f, "tick", 0.7),
                        _ => c.r(f, "pop", 0.6),
                    }
                }
            }
        }
        "tier" => {
            c.r(0.08, "pop", 0.6);
            c.rd(0.6 - 0.22, "whoosh", 0.5, Some(0.2));
            let t = i.a.trim_start().chars().next().map(|c| c.to_ascii_uppercase());
            let rest = i.a.trim_start().get(1..).unwrap_or("").trim_start();
            let tiered = matches!(t, Some('S' | 'A' | 'B' | 'C' | 'D' | 'F')) && rest.starts_with([':', '=', '-']);
            let edge = tiered && matches!(t, Some('S' | 'F'));
            c.r(0.6, if edge { "impact" } else { "tick" }, 0.9);
        }
        "chat" => {
            let times = kit::chat_message_times(&i.a, i.vo_start, i.vo_dur);
            for (m, t) in kit::chat_messages(&i.a).iter().zip(times) {
                if m.me {
                    c.rd(t, "whoosh", 0.35, Some(0.15));
                } else {
                    c.r(t, "pop", 0.8);
                }
            }
        }
        "screen" => c.rd(0.02, "whoosh", 0.45, Some(0.25)),
        "post" => c.r(0.08, "pop", 0.8),
        "green" => c.r(0.04, "tick", 0.7),
        "image" | "photo" | "char" | "text" | "end" => {
            if a > 0 {
                c.r(0.0, "pop", 0.55);
            }
        }
        "stamp" => {
            c.rd(0.35 - 0.12, "whoosh", 0.5, Some(0.15));
            c.r(0.35 + 0.14, "impact", 1.0);
        }
        "cta" => {
            c.r(0.05, "whoosh", 0.6);
            c.r(0.3, "pop", 0.8);
        }
        "shock" => {
            c.r(0.02, "impact", 0.9);
            c.rd(0.08, "whoosh", 0.5, Some(0.2));
        }
        "cheer" => {
            c.rd(0.1, "riser", 0.4, Some(0.3));
            c.r(0.4, "pop", 0.8);
            c.r(0.62, "pop", 0.6);
        }
        "point" | "present" | "wave" => c.rd(0.12, "whoosh", 0.35, Some(0.18)),
        "think" => {
            c.r(0.3, "tick", 0.7);
            c.r(0.55, "tick", 0.5);
        }
        "facepalm" => c.r(0.32, "impact", 0.45),
        "sad" | "shrug" | "laugh" | "thumbsup" => c.r(0.15, "pop", 0.45),
        "fall" => {
            c.rd(0.05, "whoosh", 0.5, Some(0.25));
            c.r(0.3, "impact", 0.8);
        }
        "run" | "spin" => c.rd(0.05, "whoosh", 0.45, Some(0.3)),
        "jump" => {
            c.rd(0.04, "whoosh", 0.4, Some(0.22));
            c.r(0.68, "tick", 0.5);
        }
        "angry" => c.r(0.1, "impact", 0.4),
        "type" => {
            for l in 0..4 {
                c.r(0.2 + l as f32 * 0.17, "tick", 0.35);
            }
        }
        _ => {}
    }
}

/// `Wee`: recorded sounds for props, actions, set changes and toon stings.
fn prop_cues(beats: &[Beat], st: &Style) -> Vec<Raw> {
    let mut n = Vec::new();
    let r = st.toon.as_str();
    if r == "dio" {
        return diorama(beats);
    }
    if !st.stick && !st.palette_cast && !st.cast_set && r.is_empty() {
        return n;
    }
    let (mut coins, mut hp) = (String::new(), String::new());
    let mut set = st.set.clone().unwrap_or_default();
    for (f, u) in beats.iter().enumerate() {
        let mut c = At { out: &mut n, start: u.start, dur: u.dur };
        let m = (f > 0).then(|| &beats[f - 1]);
        let before = set.clone();
        for t in &u.tags {
            if let Some(s) = t.strip_prefix("set=") {
                set = s.to_string();
            }
        }
        let moved = m.is_some() && set != before;
        if (st.palette_cast || st.cast_set) && m.is_some() && (moved || u.has_tag("whip")) {
            c.r(0.0, "swish", 0.6);
        }
        match r {
            "pixel" => {
                if moved {
                    c.r(0.02, "blip", 0.5);
                }
                if u.has_tag("title") {
                    c.r(0.05, "nes", 0.6);
                }
                let choice = tag_val(u, "choice");
                if !choice.is_empty() {
                    c.r(0.3, "blip", 0.3);
                    if choice.contains('/') {
                        let mut t = 0.75;
                        while t < u.dur * 0.6 {
                            c.r(t, "blip", 0.3);
                            t += 0.45;
                        }
                    }
                    c.r(u.dur * 0.6, "uiok", 0.5);
                }
                let a = tag_val(u, "coins");
                if !a.is_empty() && !coins.is_empty() && a != coins {
                    let up = a.parse::<f32>().unwrap_or(f32::NAN) > coins.parse::<f32>().unwrap_or(f32::NAN);
                    c.r(0.1, "coin", if up { 0.6 } else { 0.45 });
                }
                if !a.is_empty() {
                    coins = a.to_string();
                }
                let h = tag_val(u, "hp");
                if !h.is_empty() && !hp.is_empty() && h != hp {
                    let up = h.parse::<f32>().unwrap_or(f32::NAN) > hp.parse::<f32>().unwrap_or(f32::NAN);
                    c.r(0.1, if up { "powerup" } else { "uierror" }, 0.55);
                }
                if !h.is_empty() {
                    hp = h.to_string();
                }
            }
            "hose" => {
                if moved {
                    c.r(0.0, "swish", 0.45);
                }
                if u.has_tag("title") {
                    c.r(0.05, "stinger", 0.55);
                }
                if u.has_tag("end") {
                    c.r(u.dur * 0.55, "stinger", 0.5);
                }
            }
            "tv" => {
                if moved || u.has_tag("static") {
                    c.r(0.02, "zap", 0.45);
                }
                if u.has_tag("title") {
                    c.r(0.05, "uiopen", 0.5);
                }
                if u.has_tag("end") {
                    c.r((u.dur - 0.6).max(0.0), "zap", 0.5);
                }
            }
            _ => {}
        }
        let prev: HashSet<String> = m.map(|m| prop_names(&m.b)).unwrap_or_default().into_iter().collect();
        let mut b = 0;
        for t in prop_names(&u.b) {
            if let Some((kind, g)) = lookup3(PROP_SOUNDS, &t) {
                if !prev.contains(&t) && b < 2 {
                    c.r(0.18 + b as f32 * 0.22, kind, g);
                    b += 1;
                }
            }
        }
        let v = first_word(&u.visual).to_lowercase();
        let x = m.map(|m| first_word(&m.visual).to_lowercase()).unwrap_or_default();
        let k = TOON_ACTIONS
            .iter()
            .find(|e| e.0 == r && e.1 == v)
            .map(|e| (e.2, e.3, e.4))
            .or_else(|| ACTION_SOUNDS.iter().find(|e| e.0 == v).map(|e| (e.1, e.2, e.3)));
        if let Some((off, kind, g)) = k.filter(|_| v != x) {
            c.r(off, kind, g);
            if v == "dig" {
                let mut t = off + 0.9;
                while t < u.dur - 0.2 {
                    c.r(t, "stone", g * 0.8);
                    t += 0.9;
                }
            }
            if v == "walk" || v == "run" {
                let mut t = off + 0.45;
                while t < u.dur - 0.1 {
                    c.r(t, kind, g);
                    t += if v == "run" { 0.3 } else { 0.45 };
                }
            }
            if v == "sneak" {
                let mut t = off + 0.5;
                while t < u.dur - 0.1 {
                    c.r(t, "pizzi", g);
                    t += 0.5;
                }
            }
        }
        if st.stick && u.has_tag("knock") {
            for t in KNOCKS {
                c.r(t, "knock", 0.9);
            }
        }
        if st.stick && u.has_tag("weather=storm") {
            c.r(STORM_AT + 0.05, "thunder", 0.7);
        }
        if st.stick && u.tags.iter().any(|t| t.starts_with("enter=")) {
            for t in [0.1, 0.45, 0.8] {
                c.r(t, "step", 0.35);
            }
        }
    }
    n
}

/// `Gee`: diorama pieces and weather.
fn diorama(beats: &[Beat]) -> Vec<Raw> {
    let mut t = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for s in beats {
        let mut c = At { out: &mut t, start: s.start, dur: s.dur };
        let (mut a, mut r) = (0, 0);
        for o in things(&s.visual) {
            let veh = matches!(o.name.as_str(), "car" | "truck" | "van" | "tractor");
            match o.kind {
                0 => {
                    if o.remove {
                        if veh {
                            c.r(0.1, "engine", 0.35);
                        } else {
                            c.rd(0.1, "whoosh", 0.3, Some(0.3));
                        }
                        continue;
                    }
                    for _ in 0..o.count {
                        if r < 4 {
                            let at = 0.15 + a as f32 * 0.14;
                            let build = STOREYS.iter().find(|e| e.0 == o.name).map_or(0.0, |e| (0.5 + e.1 * 0.28).min(3.0));
                            if veh {
                                c.r(at, "engine", 0.35);
                                c.r(at + 1.0, "cardoor", 0.45);
                            } else if let Some((kind, g)) = lookup3(PIECE_SOUNDS, &o.name) {
                                c.r(at + 0.3, kind, g);
                            } else if build > 0.0 {
                                c.rd(at + 0.05, "amb_construction", 0.3, Some(build));
                                c.r(at + build, "thud", 0.45);
                            } else if BUILDINGS.contains(&o.name.as_str()) {
                                c.r(at + 0.35, "thud", 0.5);
                            } else if NATURE.contains(&o.name.as_str()) {
                                c.r(at + 0.2, "swish", 0.3);
                            } else {
                                c.r(at + 0.3, "pop", 0.55);
                            }
                            r += 1;
                        }
                        a += 1;
                    }
                }
                1 => {
                    if o.remove || !seen.insert(o.name.clone()) {
                        continue;
                    }
                    c.rd(0.05, "whirr", 0.45, Some(0.8));
                    c.r(0.75, "pop", 0.7);
                }
                _ => {
                    let d = s.dur;
                    match o.name.as_str() {
                        "mow" => {
                            let mut l = 0.2;
                            while l < d - 0.3 {
                                c.r(l, "engine", 0.4);
                                l += 1.1;
                            }
                        }
                        "storm" => {
                            c.r(d * 0.35, "thunder", 0.8);
                            c.r(d * 0.72, "thunder", 0.7);
                        }
                        "fire" => {
                            let mut l = 0.2;
                            while l < d - 0.2 {
                                c.r(l, "fire", 0.5);
                                l += 1.4;
                            }
                        }
                        "flood" => {
                            c.r(0.2, "splash", 0.6);
                            c.rd(0.3, "amb_water", 0.45, Some(d - 0.3));
                        }
                        "drain" => c.rd(0.1, "amb_water", 0.3, Some(d * 0.8)),
                        "grow" => c.r(0.1, "swish", 0.35),
                        "snow" => c.rd(0.05, "whoosh", 0.2, Some(0.8)),
                        "launch" => {
                            c.rd(0.3, "riser", 0.45, Some(0.9));
                            c.r(1.1, "boom", 0.7);
                            c.rd(1.15, "whirr", 0.5, Some((d - 1.2).min(2.4)));
                            c.rd(1.8, "whoosh", 0.5, Some(0.8));
                        }
                        "quake" => {
                            c.r(0.1, "boom", 0.8);
                            c.rd(0.15, "whirr", 0.5, Some((d - 0.3).min(2.4)));
                            c.r(0.5, "stone", 0.6);
                            c.r(1.2, "thud", 0.5);
                        }
                        "tornado" => {
                            c.rd(0.1, "riser", 0.35, Some((d * 0.6).min(2.5)));
                            let mut l = 0.4;
                            while l < d - 0.4 {
                                c.rd(l, "whoosh", 0.45, Some(0.7));
                                l += 0.8;
                            }
                            c.r(d * 0.5, "thunder", 0.45);
                        }
                        "meteor" => {
                            let l = (d * 0.4).min(1.1);
                            c.rd(0.05, "riser", 0.5, Some(l));
                            c.r(l, "boom", 0.95);
                            c.r(l + 0.02, "impact", 0.7);
                            c.r(l + 0.3, "stone", 0.5);
                        }
                        "erupt" => {
                            c.r(0.6, "boom", 0.85);
                            c.rd(0.7, "whirr", 0.45, Some((d - 0.8).min(2.5)));
                            c.r(0.9, "fire", 0.55);
                            let mut l = 1.2;
                            while l < d - 0.3 {
                                c.r(l, "thud", 0.35);
                                l += 0.7;
                            }
                        }
                        "tsunami" => {
                            c.rd(0.1, "riser", 0.35, Some(0.6));
                            c.rd(0.25, "whoosh", 0.55, Some(1.0));
                            c.r(0.5, "splash", 0.85);
                            c.rd(0.6, "amb_water", 0.5, Some(d - 0.6));
                            c.r(1.4, "splash", 0.6);
                        }
                        _ => {}
                    }
                }
            }
        }
        if s.tags.iter().any(|o| o.starts_with("age=")) {
            c.rd(0.02, "riser", 0.4, Some((s.dur * 0.6).min(1.4)));
            c.rd(0.05, "whoosh", 0.3, Some(0.5));
        }
        if !s.b.trim().is_empty() {
            c.r(1.1, "tick", 0.45);
        }
    }
    t
}

/// `oee`: place → ambience loop name (`""` = none, `room` = synthesized room tone).
pub fn place_sound(set: &str, time: &str) -> &'static str {
    let n = set.to_lowercase();
    let any = |ws: &[&str]| ws.iter().any(|w| n.contains(w));
    if any(&["rain", "storm"]) {
        "rain"
    } else if any(&["dump", "landfill", "site", "build", "mine"]) {
        "construction"
    } else if any(&["street", "city", "road", "highway", "parking", "town", "downtown"]) {
        "traffic"
    } else if any(&["farm", "park", "forest", "garden", "yard", "field", "camp", "beach", "village"]) {
        if time == "night" { "outdoor" } else { "birds" }
    } else if any(&["lake", "river", "sea", "ocean", "pool", "dock", "harbor", "pier"]) {
        "water"
    } else if any(&["factory", "server", "lab", "engine", "ship", "train"]) {
        "machine"
    } else if any(&["desert", "snow", "dune", "tundra", "mountain"]) {
        "outdoor"
    } else if any(&["space", "moon", "void", "none", "studio"]) {
        ""
    } else {
        "room"
    }
}

/// `qee`: one ambience loop per run of beats in the same place.
fn ambience(beats: &[Beat], st: &Style) -> Vec<Raw> {
    if st.ambience_off || beats.is_empty() {
        return Vec::new();
    }
    if st.set.is_none() && !beats.iter().any(|b| b.tags.iter().any(|t| t.starts_with("set="))) {
        return Vec::new();
    }
    let mut s: Vec<Raw> = Vec::new();
    let mut set = st.set.clone().unwrap_or_default();
    let mut time = st.time.clone().unwrap_or_default();
    let mut weather = String::new();
    let mut open = false;
    for l in beats {
        for p in &l.tags {
            if let Some(v) = p.strip_prefix("set=") {
                set = v.to_string();
            }
            if matches!(p.as_str(), "day" | "dusk" | "night") {
                time = p.clone();
            }
            if let Some(v) = p.strip_prefix("sky=").filter(|v| matches!(*v, "day" | "dusk" | "night")) {
                time = v.to_string();
            }
            if let Some(v) = p.strip_prefix("weather=") {
                weather = v.to_string();
            }
        }
        let dio_rain = st.toon == "dio" && things(&l.visual).iter().any(|p| p.name == "rain" || p.name == "storm");
        let rain = weather.contains("rain") || weather.contains("storm") || l.has_tag("rain") || dio_rain;
        let u = place_sound(if rain { "rain" } else { &set }, if weather == "night" { "night" } else { &time });
        let f = match u {
            "room" => "roomtone".to_string(),
            "" => String::new(),
            u => format!("amb_{u}"),
        };
        if open {
            if let Some(o) = s.last_mut().filter(|o| o.kind == f) {
                o.dur = Some(l.start + l.dur - o.t);
                continue;
            }
        }
        if f.is_empty() {
            open = false;
        } else {
            let gain = if f == "roomtone" { 0.5 } else { 0.32 };
            s.push(Raw { t: l.start, kind: f, gain, dur: Some(l.dur) });
            open = true;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beat(start: f32, dur: f32, visual: &str, a: &str, b: &str) -> Beat {
        let fields: BTreeMap<String, Value> =
            [("beats".to_string(), Value::String(format!("{dur} | Hello | {visual} | {a} | {b}")))].into_iter().collect();
        let mut x = kit::beats(&fields).remove(0);
        x.start = start;
        x.dur = dur;
        x
    }

    #[test]
    fn stamp_and_title_cues() {
        let b = vec![beat(0.0, 3.0, "title", "Hi", ""), beat(3.0, 3.0, "stamp", "BUSTED", "")];
        let c = cues(&b, &Style::default());
        assert!(c.iter().any(|r| r.kind == "impact" && (r.t - 0.06).abs() < 1e-5 && r.gain == 0.9));
        assert!(c.iter().any(|r| r.kind == "whoosh" && (r.t - 3.23).abs() < 1e-4 && r.dur == Some(0.15)));
        assert!(c.iter().any(|r| r.kind == "impact" && (r.t - 3.49).abs() < 1e-4));
    }

    #[test]
    fn cues_past_the_beat_are_dropped() {
        let c = cues(&[beat(0.0, 0.5, "dots", "", "")], &Style::default());
        assert!(c.iter().all(|r| r.t < 0.5));
        assert_eq!(c.len(), 1, "only the whirr at 0.2 fits");
    }

    #[test]
    fn props_and_ambience_for_cast_styles() {
        let mut a = beat(0.0, 2.0, "walk", "", "cash");
        a.tags.push("set=park".into());
        let mut b = beat(2.0, 2.0, "talk", "", "cash");
        b.tags.push("set=city street".into());
        let st = Style { cast_set: true, set: Some("park".into()), time: Some("day".into()), ..Default::default() };
        let c = cues(&[a, b], &st);
        assert!(c.iter().any(|r| r.kind == "cash" && (r.t - 0.18).abs() < 1e-5), "new prop");
        assert_eq!(c.iter().filter(|r| r.kind == "cash").count(), 1, "kept prop is silent");
        assert!(c.iter().filter(|r| r.kind == "step").count() >= 3);
        assert!(c.iter().any(|r| r.kind == "swish" && r.t == 2.0));
        assert!(c.iter().any(|r| r.kind == "amb_birds" && r.dur == Some(2.0)));
        assert!(c.iter().any(|r| r.kind == "amb_traffic" && r.t == 2.0));
    }

    #[test]
    fn place_sounds() {
        assert_eq!(place_sound("Office", ""), "room");
        assert_eq!(place_sound("forest", "night"), "outdoor");
        assert_eq!(place_sound("studio", ""), "");
    }
}
