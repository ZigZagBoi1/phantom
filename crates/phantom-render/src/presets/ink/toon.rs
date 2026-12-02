//! Pieces shared by the four cartoon story scenes (ink, pixel, hose, tv): their
//! fields (straight from `docs/field-reference.json`), narration, and the small
//! beat helpers each JS scene repeated (`who=`, sticky `set=`/`day|night`, the
//! per-cast move list and the props column).

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use serde_json::Value;

use crate::presets::kit::{self, Beat};
use crate::{FieldDef, FieldKind, FrameCtx, Narration};

const FIELD_REFERENCE: &str = include_str!("../../../../../docs/field-reference.json");

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

/// Every field of `scene`, with the exact keys, labels, defaults, ranges, options and
/// help of the original app (file fields become text fields holding the path).
pub fn fields(scene: &str) -> Vec<FieldDef> {
    static CACHE: OnceLock<HashMap<String, Vec<FieldDef>>> = OnceLock::new();
    let all = CACHE.get_or_init(|| {
        let v: BTreeMap<String, Vec<Value>> = serde_json::from_str(FIELD_REFERENCE).unwrap_or_default();
        v.into_iter()
            .filter(|(k, _)| matches!(k.as_str(), "ink" | "pixel" | "hose" | "tv"))
            .map(|(k, defs)| (k, defs.iter().map(field_def).collect()))
            .collect()
    });
    all.get(scene).cloned().unwrap_or_default()
}

fn field_def(v: &Value) -> FieldDef {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
    let n = |k: &str, d: f32| v.get(k).and_then(Value::as_f64).map_or(d, |x| x as f32);
    let key = leak(s("key"));
    let label = leak(s("label"));
    let mut help = s("help").to_string();
    if v.get("hidden").and_then(Value::as_bool) == Some(true) && !help.contains("(hidden)") {
        help = if help.is_empty() { "(hidden)".into() } else { format!("{help} (hidden)") };
    }
    let def_str = v.get("default").map(|d| kit::js_string(Some(d))).unwrap_or_default();
    let f = match s("type") {
        "lines" => FieldDef::lines(key, label, &def_str, ""),
        "longtext" => FieldDef::long(key, label, &def_str),
        "number" => FieldDef::number(key, label, n("default", 0.0), n("min", f32::MIN), n("max", f32::MAX), n("step", 1.0)),
        "select" => {
            let opts: Vec<String> =
                v.get("options").and_then(Value::as_array).map_or(vec![], |a| a.iter().map(|o| kit::js_string(Some(o))).collect());
            let o: Vec<&str> = opts.iter().map(String::as_str).collect();
            FieldDef::select(key, label, &def_str, &o)
        }
        "toggle" => FieldDef::toggle(key, label, v.get("default").and_then(Value::as_bool).unwrap_or(false)),
        "color" => FieldDef::color(key, label, &def_str),
        _ => FieldDef::text(key, label, &def_str),
    };
    let mut f = f.with_help(leak(&help));
    if let FieldKind::Number { .. } = f.kind {
        f.default = v.get("default").cloned().unwrap_or(Value::from(0));
    }
    f
}

/// What the voice reads: each line's `say` (default: the narration without `*`)
/// at the moment the JS fed it to TTS (beat start + lead-in + pause).
pub fn narration(ctx: &FrameCtx) -> Vec<Narration> {
    if !kit::field_is_true(ctx.fields, "voiceover") {
        return vec![];
    }
    kit::beats(ctx.fields)
        .into_iter()
        .filter(|b| !b.say.is_empty())
        .map(|b| Narration { at: b.start + b.vo_start, text: b.say })
        .collect()
}

/// The beat playing at `min(t, body - 0.001)` (index, seconds into it, that time).
pub fn current(beats: &[Beat], t: f32, body: f32) -> (usize, f32, f32) {
    let s = t.min(body - 0.001);
    let i = beats.iter().position(|b| s >= b.start && s < b.start + b.dur).unwrap_or(0);
    (i, s - beats[i].start, s)
}

/// `who=b|c` → 1|2, else 0.
pub fn who(b: &Beat) -> usize {
    if has(b, "who=c") {
        2
    } else if has(b, "who=b") {
        1
    } else {
        0
    }
}

pub fn has(b: &Beat, tag: &str) -> bool {
    b.tags.iter().any(|t| t == tag)
}

/// Value of the last `key=` tag on beats `0..=i` (`""` when none).
pub fn sticky(beats: &[Beat], i: usize, key: &str) -> String {
    let p = format!("{key}=");
    let mut out = String::new();
    for b in &beats[..=i] {
        for t in &b.tags {
            if let Some(v) = t.strip_prefix(&p) {
                out = v.to_string();
            }
        }
    }
    out
}

/// `night` from the `time` field, overridden by the last `day`/`night` tag up to `i`.
pub fn night(beats: &[Beat], i: usize, time: &str) -> bool {
    let mut n = time == "night";
    for b in &beats[..=i] {
        for t in &b.tags {
            if t == "night" || t == "day" {
                n = t == "night";
            }
        }
    }
    n
}

/// The `shot=` tag, if any.
pub fn shot(b: &Beat) -> Option<String> {
    b.tags.iter().find_map(|t| t.strip_prefix("shot=").map(String::from))
}

/// The cast field: known names (max 3), else `[fallback]`.
pub fn cast(field: &str, known: &[&str], fallback: &str) -> Vec<String> {
    let v: Vec<String> =
        field.split([';', ',']).map(|n| n.trim().to_lowercase()).filter(|n| known.contains(&n.as_str())).take(3).collect();
    if v.is_empty() { vec![fallback.to_string()] } else { v }
}

/// One move per cast member from the move column: a single move goes to `focus`
/// (unknown → talk) and the rest idle; `a/b/c` gives one each (unknown → idle).
pub fn moves(visual: &str, n: usize, focus: usize, known: &[&str]) -> Vec<String> {
    let s: Vec<String> = visual.split('/').map(|x| x.trim().to_lowercase()).collect();
    (0..n)
        .map(|a| {
            if s.len() == 1 {
                if a == focus {
                    if known.contains(&s[0].as_str()) { s[0].clone() } else { "talk".into() }
                } else {
                    "idle".into()
                }
            } else {
                let m = s.get(a).cloned().unwrap_or_default();
                if known.contains(&m.as_str()) { m } else { "idle".into() }
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub kind: String,
    /// 0 = A, 1 = B, 2 = C.
    pub who: usize,
    /// `chart-` (tv only).
    pub down: bool,
}

/// The props column: `kind`, `B:kind`, `C:kind` (tv: `kind-` = going down).
pub fn props(col: &str, known: &[&str], allow_down: bool) -> Vec<Prop> {
    let mut out = vec![];
    for part in col.split(';') {
        let p = part.trim();
        let (who, rest) = match p.split_once(':') {
            Some((w, r)) => {
                let w = w.trim().to_lowercase();
                match w.as_str() {
                    "a" => (0, r.trim()),
                    "b" => (1, r.trim()),
                    "c" => (2, r.trim()),
                    _ => continue,
                }
            }
            None => (0, p),
        };
        let (name, down) = match rest.strip_suffix('-') {
            Some(r) if allow_down => (r.trim_end(), true),
            _ => (rest, false),
        };
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        let kind = name.to_lowercase();
        if known.contains(&kind.as_str()) {
            out.push(Prop { kind, who, down });
        }
    }
    out
}

/// The prop a cast member holds: in a `solo` shot the focus gets the props of
/// cast members who are not in the picture.
pub fn prop_for(props: &[Prop], member: usize, n: usize, solo: bool, focus: usize) -> Option<&Prop> {
    props.iter().find(|p| (if solo && p.who < n && p.who != focus { focus } else { p.who }) == member)
}

/// `Ma` for a talking member: the voice clip timing when there is one, else an
/// estimate starting 0.1 s in and lasting `est`.
pub fn talk_amount(text: &str, local: f32, b: &Beat, est: f32) -> f32 {
    if b.vo_dur > 0.0 {
        kit::mouth_open(text, local, b.vo_start, b.vo_dur)
    } else {
        kit::mouth_open(text, local, 0.1, est)
    }
}

/// JS `fract(sin(x*127.1+311.7)*43758.5453)` (`ki`, `Wo`), in f64 like JS.
pub fn hash(x: f64) -> f32 {
    let t = (x * 127.1 + 311.7).sin() * 43758.5453;
    (t - t.floor()) as f32
}

/// `x.replace(/\*/g, "")`.
pub fn no_stars(s: &str) -> String {
    s.replace('*', "")
}

/// JS `s.split(/\s+/)` word count (at least 1, as JS gives `[""]` for `""`).
pub fn word_count(s: &str) -> usize {
    s.split_whitespace().count().max(1)
}
