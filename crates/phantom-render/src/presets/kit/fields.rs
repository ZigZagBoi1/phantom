//! Field access with the old JS semantics (`_e`, `cn`, `Nc`, `=== true`) and the
//! field sets most scenes append (`di`, `aF`, `da`).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::{FieldDef, FieldKind};

/// JS `Number(v)` for a JSON value (`NaN` as `f32::NAN`): `""`/whitespace → 0,
/// `null` → 0, `true` → 1, `"0x1f"` → 31, `"1e3"` → 1000, bad strings → NaN.
pub fn js_number(v: &Value) -> f32 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => *b as u8 as f32,
        Value::Number(n) => n.as_f64().map_or(f32::NAN, |x| x as f32),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                return 0.0;
            }
            for (p, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
                if let Some(h) = t.strip_prefix(p) {
                    return u64::from_str_radix(h, radix).map_or(f32::NAN, |x| x as f32);
                }
            }
            match t {
                "Infinity" | "+Infinity" => return f32::INFINITY,
                "-Infinity" => return f32::NEG_INFINITY,
                _ => {}
            }
            // Rust accepts "inf"/"nan", JS does not.
            if t.chars().any(|c| c.is_ascii_alphabetic() && c != 'e' && c != 'E') {
                return f32::NAN;
            }
            t.parse::<f64>().map_or(f32::NAN, |x| x as f32)
        }
        Value::Array(a) => match a.len() {
            0 => 0.0,
            1 => js_number(&a[0]),
            _ => f32::NAN,
        },
        Value::Object(_) => f32::NAN,
    }
}

/// JS `String(v ?? "")`.
pub fn js_string(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => {
            let f = n.as_f64().unwrap_or(0.0);
            if f == f.trunc() && f.abs() < 1e21 { format!("{}", f as i64) } else { format!("{f}") }
        }
        Some(Value::Array(a)) => a.iter().map(|x| js_string(Some(x))).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// `_e(fields, key)`: the field as a string (`""` when missing).
pub fn field_str(fields: &BTreeMap<String, Value>, key: &str) -> String {
    js_string(fields.get(key))
}

/// `cn(fields, key, def)`: `Number(field)` when finite, else `def`. Unlike
/// [`crate::FrameCtx::num`], an empty string or `null` gives **0**, as in JS.
pub fn field_num(fields: &BTreeMap<String, Value>, key: &str, def: f32) -> f32 {
    match fields.get(key) {
        None => def,
        Some(v) => {
            let n = js_number(v);
            if n.is_finite() { n } else { def }
        }
    }
}

/// `Nc(fields, key)`: non-blank lines, each split on `|` and trimmed.
pub fn field_rows(fields: &BTreeMap<String, Value>, key: &str) -> Vec<Vec<String>> {
    field_str(fields, key)
        .split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.split('|').map(|c| c.trim().to_string()).collect())
        .collect()
}

/// `fields[key] === true` (only a real JSON `true`).
pub fn field_is_true(fields: &BTreeMap<String, Value>, key: &str) -> bool {
    matches!(fields.get(key), Some(Value::Bool(true)))
}

/// Replace a field's default (the JS `fields.map(e => e.key === k ? {...e, default: v} : e)`).
pub fn with_default(mut defs: Vec<FieldDef>, key: &str, default: Value) -> Vec<FieldDef> {
    for d in &mut defs {
        if d.key == key {
            d.default = default.clone();
        }
    }
    defs
}

/// Accent palette names, in field order (`Object.keys(q2)`).
pub const ACCENT_NAMES: [&str; 5] = ["krypt", "green", "gold", "cyan", "red"];

/// Built-in voices (`zN`).
pub const VOICES: [&str; 28] = [
    "am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella",
    "af_nicole", "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy",
    "bm_george", "bm_daniel", "bm_lewis", "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily", "am_michael",
];

/// Music beds (`Pte`).
pub const BEDS: [&str; 7] = ["none", "lofi", "ambient", "pulse", "phonk", "goofy", "creepy"];

/// `di`: brand / end-card / footer / music fields most scenes end with.
pub fn brand_fields() -> Vec<FieldDef> {
    vec![
        FieldDef::select("accent", "Accent", "krypt", &ACCENT_NAMES)
            .with_help("Highlight colour. krypt = the brand gradient; green reads as \"trading\"."),
        FieldDef::text("logo", "Logo", "").with_help(
            "Square logo image for the end card and product cards. Empty = the Krypt logo (for reels about Krypt tools). none = no logo.",
        ),
        FieldDef::text("cta", "End card title", "krypt.cc"),
        FieldDef::text("cta_sub", "End card line", "link in bio"),
        FieldDef::number("cta_seconds", "End card seconds", 2.4, 0.0, 6.0, 0.1).with_help("0 = no end card"),
        FieldDef::text("disclaimer", "Footer disclaimer", "").with_help("Small print on every frame, e.g. \"Not financial advice.\""),
        FieldDef::text("music", "Music", "").with_help("Optional audio file, trimmed to the reel and faded out."),
        FieldDef::number("music_volume", "Music volume", 0.8, 0.0, 1.0, 0.05),
    ]
}

/// `aF`: [`brand_fields`] with no end card and no logo by default
/// (`cta_seconds` 0, `logo` "none", `cta`/`cta_sub` "").
pub fn brand_fields_no_end_card() -> Vec<FieldDef> {
    let d = brand_fields();
    let d = with_default(d, "cta_seconds", serde_json::json!(0.0));
    let d = with_default(d, "logo", Value::String("none".into()));
    let d = with_default(d, "cta", Value::String(String::new()));
    with_default(d, "cta_sub", Value::String(String::new()))
}

/// `da`: voice-over, sound-effect, ambience and music-bed fields of the beat scenes.
pub fn voice_fields() -> Vec<FieldDef> {
    let mut blend: Vec<&str> = vec!["none"];
    blend.extend(VOICES.iter());
    vec![
        FieldDef::toggle("voiceover", "Voice-over", true).with_help("On-device AI voice (Kokoro). Generated on preview and render."),
        FieldDef::select("voice", "Voice", "am_michael", &VOICES).with_help(
            "One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is \"el:<voice id>\" or its name: it is bought only at render_reel; previews have no narration until then.",
        ),
        FieldDef::text("voice_standin", "Fallback voice", "")
            .with_help("The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). (hidden)"),
        FieldDef::text("voice_free", "Rendered with the free voice", "")
            .with_help("Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. (hidden)"),
        FieldDef::number("voice_speed", "Voice speed", 1.2, 0.7, 1.5, 0.05),
        FieldDef::number("voice_pitch", "Voice pitch", 0.0, -3.0, 3.0, 0.25).with_help("Semitones: below 0 is deeper, above 0 is higher."),
        FieldDef::number("voice_warmth", "Voice warmth", 0.0, -6.0, 6.0, 0.5).with_help("More or less low end, in dB."),
        FieldDef::number("voice_clarity", "Voice clarity", 0.0, -6.0, 6.0, 0.5).with_help("More or less high end, in dB."),
        FieldDef::select("voice_blend", "Blend with", "none", &blend)
            .with_help("A second voice mixed into the first (still one voice for the whole reel)."),
        FieldDef::number("voice_blend_amount", "Blend amount", 0.0, 0.0, 0.9, 0.05).with_help("Share of the second voice: 0.3 = 30%."),
        FieldDef::number("voice_volume", "Voice volume", 1.0, 0.0, 1.5, 0.05),
        FieldDef::toggle("sfx", "Sound effects", true).with_help(
            "Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice.",
        ),
        FieldDef::number("sfx_volume", "Effects volume", 0.5, 0.0, 1.0, 0.05),
        FieldDef::select("ambience", "Place sound", "auto", &["auto", "off"]).with_help(
            "auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects.",
        ),
        FieldDef::select("bed", "Background music", "none", &BEDS).with_help(MUSIC_BED_HELP),
        FieldDef::number("bed_volume", "Music level", 0.6, 0.0, 1.0, 0.05)
            .with_help("Level in the gaps between lines; it drops to about 40% of this while someone talks."),
        FieldDef { key: "vo_cache", label: "Voice cache", kind: FieldKind::LongText, default: Value::String(String::new()), help: "(hidden)" },
    ]
}

/// `Nte`: help text of the `bed` field.
pub const MUSIC_BED_HELP: &str = "Music made by Marketo itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel.";

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn js_semantics() {
        let f: BTreeMap<String, Value> =
            [("a", json!("")), ("b", json!(" 2.5 ")), ("c", json!(null)), ("d", json!("x")), ("e", json!(true)), ("g", json!(3))]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect();
        assert_eq!(field_num(&f, "a", 9.0), 0.0);
        assert_eq!(field_num(&f, "b", 9.0), 2.5);
        assert_eq!(field_num(&f, "c", 9.0), 0.0);
        assert_eq!(field_num(&f, "d", 9.0), 9.0);
        assert_eq!(field_num(&f, "e", 9.0), 1.0);
        assert_eq!(field_num(&f, "missing", 9.0), 9.0);
        assert_eq!(field_str(&f, "g"), "3");
        assert_eq!(field_str(&f, "e"), "true");
        assert_eq!(field_str(&f, "c"), "");
        assert!(field_is_true(&f, "e") && !field_is_true(&f, "b"));
        assert_eq!(js_number(&json!("0x10")), 16.0);
        assert!(js_number(&json!("inf")).is_nan());
    }

    #[test]
    fn field_sets() {
        assert_eq!(brand_fields().len(), 8);
        let no = brand_fields_no_end_card();
        assert_eq!(no.iter().find(|d| d.key == "logo").unwrap().default, json!("none"));
        assert_eq!(voice_fields().len(), 17);
    }
}
