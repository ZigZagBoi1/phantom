//! Audio for a reel: sound-effect cues, synthesized music beds and ambience,
//! mixed with the voice track into one WAV. (Port in progress.)

use std::path::Path;

/// One sound effect at a moment in the reel.
#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    /// Seconds from the start.
    pub at: f32,
    /// Category in `assets/sfx` (e.g. `"door"`), or a file `"door/03"`.
    pub sound: String,
    /// Linear gain (1.0 = as recorded).
    pub gain: f32,
    /// Playback rate (1.0 = normal; also shifts pitch).
    pub rate: f32,
}

/// Everything that plays besides the voice.
#[derive(Debug, Clone, Default)]
pub struct AudioPlan {
    pub cues: Vec<Cue>,
    /// Music bed id (`lofi`, `ambient`, `pulse`, `phonk`, `goofy`, `creepy`), synthesized.
    pub bed: Option<String>,
    pub bed_gain: f32,
    /// Background loop from `assets/sfx/amb_*` and its gain.
    pub ambience: Option<(String, f32)>,
    pub voice_gain: f32,
    /// Seconds.
    pub duration: f32,
}

/// Mix `plan` with the optional voice WAV into a 48 kHz stereo WAV at `out`.
pub fn mix(_plan: &AudioPlan, _voice: Option<&Path>, _sfx_dir: &Path, _out: &Path) -> anyhow::Result<()> {
    anyhow::bail!("audio mixing is not ported yet")
}
