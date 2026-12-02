//! Recorded sound tables (`V9`, `q9`, `ree`). Drawing code only needs
//! [`is_described_sound`] (effect flags); the audio mixer uses the rest.

/// `V9`: recorded sound kinds and how many variations of each exist.
pub const SOUND_VARIANTS: &[(&str, u32)] = &[
    ("coin", 14), ("cash", 12), ("paper", 37), ("book", 5), ("door", 11), ("creak", 3), ("keys", 18), ("knock", 13),
    ("step", 17), ("stepgrass", 10), ("punch", 10), ("thud", 20), ("clang", 23), ("bell", 5), ("glass", 16), ("drink", 6),
    ("cloth", 13), ("splash", 15), ("bubble", 3), ("squish", 16), ("phone", 2), ("ring", 1), ("camera", 3), ("chop", 6),
    ("swish", 13), ("stone", 3), ("engine", 2), ("cardoor", 2), ("dog", 9), ("cat", 4), ("squeak", 4), ("thunder", 1),
    ("applause", 1), ("fire", 1), ("uiclick", 15), ("uiok", 4), ("uierror", 8), ("uiopen", 13), ("uiclose", 13),
    ("laser", 9), ("zap", 6), ("powerup", 12), ("jump", 5), ("blip", 10), ("nes", 17), ("pizzi", 17), ("sax", 17),
    ("stinger", 17), ("steel", 17), ("amb_outdoor", 1), ("amb_birds", 1), ("amb_rain", 2), ("amb_traffic", 1),
    ("amb_construction", 1), ("amb_machine", 1), ("amb_water", 2),
];

/// `q9`: sounds a beat can name as a flag, with what they are.
pub const SOUND_DESCRIPTIONS: &[(&str, &str)] = &[
    ("coin", "coins"), ("cash", "banknotes"), ("paper", "paper / a page"), ("book", "a book"), ("door", "a door"),
    ("creak", "a creak"), ("keys", "keys / a lock"), ("step", "footsteps"), ("punch", "a punch"),
    ("thud", "a body or bag hitting the floor"), ("clang", "metal"), ("bell", "a bell"), ("glass", "glass"),
    ("drink", "a sip"), ("cloth", "clothes moving"), ("splash", "a splash"), ("squish", "a squish"),
    ("phone", "a phone buzz"), ("ring", "a phone ringing"), ("camera", "a camera shutter"), ("chop", "a knife / a chop"),
    ("swish", "a fast swish"), ("engine", "a car starting"), ("cardoor", "a car door"), ("dog", "a dog"), ("cat", "a cat"),
    ("squeak", "a squeaky toy"), ("thunder", "thunder"), ("applause", "applause"), ("uiclick", "an app click"),
    ("uiok", "an app confirm chime"), ("uierror", "an app error"), ("laser", "an 8-bit laser"), ("zap", "an 8-bit zap"),
    ("powerup", "an 8-bit power-up"), ("jump", "an 8-bit jump"), ("blip", "an 8-bit blip"), ("nes", "an 8-bit jingle"),
    ("pizzi", "a plucky comedy sting"), ("sax", "a sax sting"), ("stinger", "a short music hit"),
];

/// `ree`: per-sound gain (1 when not listed).
pub const SOUND_GAINS: &[(&str, f32)] = &[
    ("coin", 0.55), ("cash", 0.6), ("paper", 0.55), ("step", 0.4), ("stepgrass", 0.4), ("cloth", 0.4), ("swish", 0.45),
    ("punch", 0.75), ("thud", 0.75), ("clang", 0.6), ("glass", 0.6), ("applause", 0.55), ("thunder", 0.8),
    ("uiclick", 0.45), ("dog", 0.6), ("nes", 0.5), ("pizzi", 0.55), ("sax", 0.5), ("stinger", 0.55), ("steel", 0.5),
];

/// `G9(kind)`: a recorded sound exists.
pub fn has_recorded_sound(kind: &str) -> bool {
    SOUND_VARIANTS.iter().any(|(k, _)| *k == kind)
}

/// `K9(kind)`: the sound can be named in flags.
pub fn is_described_sound(kind: &str) -> bool {
    SOUND_DESCRIPTIONS.iter().any(|(k, _)| *k == kind)
}

/// Gain of a recorded sound (`ree[kind] ?? 1`).
pub fn sound_gain(kind: &str) -> f32 {
    SOUND_GAINS.iter().find(|(k, _)| *k == kind).map_or(1.0, |(_, g)| *g)
}
