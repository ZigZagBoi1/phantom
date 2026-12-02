//! Audio for a reel: sound-effect cues, synthesized music beds and ambience,
//! mixed with the voice track into one WAV. Ported from the v1.5.1 mixer
//! (`deobfuscated.js` ~111312–112796): cue list `mU`, synth effects `Ame`,
//! recorded effects `Fme`, room tone `Ime`, beds `Hme`, ducking `Gme`.

pub mod beds;
pub mod cues;
pub mod synth;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::presets::kit::{self, Beat};
use crate::FrameCtx;
use synth::{Buf, Param, SR};

pub use cues::Style;

/// One sound effect at a moment in the reel.
#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    /// Seconds from the start.
    pub at: f32,
    /// Category in `assets/sfx` (e.g. `"door"`), or a file `"door/03"`; a
    /// synthesized kind (`tick`, `pop`, `whoosh`, `boom`, ... see
    /// [`synth::SYNTH_KINDS`]); `amb_*` loops; or `roomtone`.
    pub sound: String,
    /// Linear gain (1.0 = as recorded). The builder folds in the effects level
    /// and the per-sound gain table.
    pub gain: f32,
    /// Playback rate (1.0 = normal; also shifts pitch).
    pub rate: f32,
    /// Length for sounds that have one (whoosh, riser, whirr, loops); `None` = default.
    pub dur: Option<f32>,
}

/// Everything that plays besides the voice.
#[derive(Debug, Clone, Default)]
pub struct AudioPlan {
    pub cues: Vec<Cue>,
    /// Music bed id (`lofi`, `ambient`, `pulse`, `phonk`, `goofy`, `creepy`), synthesized.
    pub bed: Option<String>,
    pub bed_gain: f32,
    /// A whole-reel background loop from `assets/sfx/amb_*` and its gain. The
    /// builder instead puts place loops in `cues` (one per run of beats in the
    /// same place), as the original did.
    pub ambience: Option<(String, f32)>,
    pub voice_gain: f32,
    /// Seconds.
    pub duration: f32,
    /// Seed for variant picks and the bed (the reel id in the original).
    pub seed: String,
    /// Bed tempo override (50..=200; 0 = the bed's own).
    pub bpm: f32,
    /// (start, end) of each voiced line: the bed dips under these.
    pub talk: Vec<(f32, f32)>,
}

// ---------------------------------------------------------------- plan builder

/// Per-sound gain of a recording as the mixer applied it (`ree[kind] ?? 0.6`).
fn recorded_gain(kind: &str) -> f32 {
    kit::SOUND_GAINS.iter().find(|(k, _)| *k == kind).map_or(0.6, |(_, g)| *g)
}

/// The default plan for beat-based scenes: the timeline from `kit::beats`.
pub fn default_plan(ctx: &FrameCtx) -> AudioPlan {
    plan_from_beats(ctx, &kit::beats(ctx.fields), &Style::detect(ctx.fields))
}

/// Build a plan from a beat timeline (`o0e` in the original):
/// cues from beat flags, visuals, props and actions, cut/whoosh/pop sounds and
/// place ambience (when `sfx` is on), the `bed` with its level, ducked under
/// every voiced line.
pub fn plan_from_beats(ctx: &FrameCtx, beats: &[Beat], style: &Style) -> AudioPlan {
    let mut plan = base_plan(ctx, beats);
    if ctx.flag("sfx") {
        let k = ctx.num("sfx_volume", 0.5) * 0.9;
        plan.cues = to_cues(&cues::cues(beats, style), k);
    }
    if ctx.flag("voiceover") {
        plan.talk = beats
            .iter()
            .filter(|b| !b.say.trim().is_empty())
            .map(|b| {
                // No clip length yet (preview timeline): estimate it from the text.
                let d = if b.vo_dur > 0.0 { b.vo_dur } else { kit::estimate_say_seconds(&b.say, b.speed) };
                (b.start + b.vo_start, b.start + b.vo_start + d)
            })
            .collect();
    }
    plan
}

/// Length, levels, bed and seed from the fields (no cues).
pub fn base_plan(ctx: &FrameCtx, beats: &[Beat]) -> AudioPlan {
    let bed = ctx.text("bed");
    let duration = if ctx.duration > 0.0 { ctx.duration } else { kit::beats_length(beats).max(ctx.reel.duration()) };
    AudioPlan {
        cues: Vec::new(),
        bed: beds::BEDS.contains(&bed.as_str()).then_some(bed),
        bed_gain: ctx.num("bed_volume", 0.6),
        ambience: None,
        voice_gain: ctx.num("voice_volume", 1.0),
        duration,
        seed: ctx.reel.id.to_string(),
        bpm: ctx.num("bpm", 0.0),
        talk: Vec::new(),
    }
}

/// Raw JS cues → [`Cue`]s at effects level `k` (`sfx_volume · 0.9`).
pub fn to_cues(raw: &[cues::Raw], k: f32) -> Vec<Cue> {
    raw.iter()
        .map(|r| {
            let recorded = kit::has_recorded_sound(&r.kind);
            let gain = k * r.gain * if recorded { recorded_gain(&r.kind) } else { 1.0 };
            Cue { at: r.t, sound: r.kind.clone(), gain, rate: 1.0, dur: r.dur }
        })
        .collect()
}

/// A plan for scenes timed by the word track (captions): a bed that dips
/// under each spoken line, no effects.
pub fn words_plan(ctx: &FrameCtx, bed: &str, level: f32) -> AudioPlan {
    let mut plan = base_plan(ctx, &[]);
    if plan.bed.is_none() {
        plan.bed = Some(bed.to_string());
        plan.bed_gain = level;
    }
    let mut talk: Vec<(f32, f32)> = Vec::new();
    for w in ctx.words {
        match talk.last_mut() {
            Some(l) if w.start - l.1 < 0.6 => l.1 = l.1.max(w.end),
            _ => talk.push((w.start, w.end)),
        }
    }
    plan.talk = talk;
    if plan.duration <= 0.0 {
        plan.duration = ctx.words.last().map_or(3.0, |w| w.end + 1.0);
    }
    plan
}

// ---------------------------------------------------------------- variant picking

/// `j3`: FNV-1a over the string.
pub fn hash(s: &str) -> u32 {
    synth::fnv(s)
}

/// JS `String(number)` for the times used in hash keys.
fn js_num(t: f32) -> String {
    let v = t as f64;
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// Which file each recorded cue plays (1-based), as `Fme` picked it: hash of
/// `seed:kind:centiseconds`, never the same file twice in a row for a kind.
pub fn pick_variants(cues: &[Cue], seed: &str) -> Vec<Option<(String, u32)>> {
    let mut order: Vec<usize> = (0..cues.len()).collect();
    order.sort_by(|&a, &b| cues[a].at.total_cmp(&cues[b].at));
    let mut last: HashMap<String, u32> = HashMap::new();
    let mut out = vec![None; cues.len()];
    for i in order {
        let c = &cues[i];
        if let Some((kind, n)) = c.sound.split_once('/') {
            out[i] = n.parse().ok().map(|n| (kind.to_string(), n));
            continue;
        }
        let Some(&(_, count)) = kit::SOUND_VARIANTS.iter().find(|(k, _)| *k == c.sound) else { continue };
        let cs = (c.at as f64 * 100.0).round() as i64;
        let mut h = hash(&format!("{seed}:{}:{cs}", c.sound)) % count + 1;
        if count > 1 && last.get(&c.sound) == Some(&h) {
            h = h % count + 1;
        }
        last.insert(c.sound.clone(), h);
        out[i] = Some((c.sound.clone(), h));
    }
    out
}

// ---------------------------------------------------------------- decoding

/// Decoded audio at 48 kHz (1 or 2 channels).
#[derive(Clone)]
pub struct Pcm {
    pub ch: Vec<Vec<f32>>,
}

impl Pcm {
    pub fn len(&self) -> usize {
        self.ch.first().map_or(0, Vec::len)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn at(&self, c: usize, i: usize) -> f32 {
        self.ch[c.min(self.ch.len() - 1)][i]
    }
}

/// 4-point Hermite resampling of one channel by `ratio` (output/input rate).
fn resample(x: &[f32], ratio: f64) -> Vec<f32> {
    if (ratio - 1.0).abs() < 1e-9 {
        return x.to_vec();
    }
    let n = ((x.len() as f64) * ratio).floor() as usize;
    let get = |i: isize| -> f32 { x.get(i.clamp(0, x.len() as isize - 1) as usize).copied().unwrap_or(0.0) };
    (0..n)
        .map(|j| {
            let p = j as f64 / ratio;
            let i = p.floor() as isize;
            let f = (p - i as f64) as f32;
            let (y0, y1, y2, y3) = (get(i - 1), get(i), get(i + 1), get(i + 2));
            let c1 = 0.5 * (y2 - y0);
            let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
            let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
            ((c3 * f + c2) * f + c1) * f + y1
        })
        .collect()
}

fn to_48k(ch: Vec<Vec<f32>>, rate: u32) -> Pcm {
    let r = SR as f64 / rate.max(1) as f64;
    Pcm { ch: ch.iter().map(|c| resample(c, r)).collect() }
}

/// Decode an Ogg Vorbis file to 48 kHz.
pub fn decode_ogg(path: &Path) -> anyhow::Result<Pcm> {
    let f = std::fs::File::open(path)?;
    let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::BufReader::new(f))
        .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    let n = r.ident_hdr.audio_channels.max(1) as usize;
    let rate = r.ident_hdr.audio_sample_rate;
    let mut ch = vec![Vec::new(); n];
    while let Some(pkt) = r.read_dec_packet().map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))? {
        for (c, data) in pkt.into_iter().enumerate().take(n) {
            ch[c].extend(data.into_iter().map(|s| s as f32 / 32768.0));
        }
    }
    Ok(to_48k(ch, rate))
}

/// Read a PCM WAV (8/16/24/32-bit int or 32-bit float) and convert to 48 kHz.
pub fn read_wav(path: &Path) -> anyhow::Result<Pcm> {
    let b = std::fs::read(path)?;
    anyhow::ensure!(b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE", "{} is not a WAV file", path.display());
    let u16le = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32le = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let (mut fmt, mut chans, mut rate, mut bits) = (0u16, 0usize, 0u32, 0u16);
    let mut p = 12;
    while p + 8 <= b.len() {
        let id = &b[p..p + 4];
        let size = u32le(p + 4) as usize;
        let body = p + 8;
        if id == b"fmt " {
            fmt = u16le(body);
            chans = u16le(body + 2) as usize;
            rate = u32le(body + 4);
            bits = u16le(body + 14);
            if fmt == 0xFFFE && size >= 26 {
                fmt = u16le(body + 24);
            }
        } else if id == b"data" {
            anyhow::ensure!(chans > 0 && bits > 0, "{}: data before fmt", path.display());
            let data = &b[body..(body + size).min(b.len())];
            let bps = (bits / 8) as usize;
            let frames = data.len() / (bps * chans);
            let mut ch = vec![Vec::with_capacity(frames); chans];
            for f in 0..frames {
                for (c, out) in ch.iter_mut().enumerate() {
                    let o = (f * chans + c) * bps;
                    let s = &data[o..o + bps];
                    let v = match (fmt, bits) {
                        (3, 32) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
                        (_, 8) => (s[0] as f32 - 128.0) / 128.0,
                        (_, 16) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0,
                        (_, 24) => (i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8) as f32 / 8_388_608.0,
                        (_, 32) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2_147_483_648.0,
                        _ => anyhow::bail!("{}: unsupported WAV format {fmt}/{bits}", path.display()),
                    };
                    out.push(v);
                }
            }
            return Ok(to_48k(ch, rate));
        }
        p = body + size + (size & 1);
    }
    anyhow::bail!("{}: no audio data", path.display())
}

/// Write a 48 kHz stereo 16-bit WAV.
pub fn write_wav(path: &Path, b: &Buf) -> anyhow::Result<()> {
    let n = b.len();
    let data = n * 4;
    let mut v = Vec::with_capacity(44 + data);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&(SR as u32).to_le_bytes());
    v.extend_from_slice(&(SR as u32 * 4).to_le_bytes());
    v.extend_from_slice(&4u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(data as u32).to_le_bytes());
    for i in 0..n {
        for x in [b.l[i], b.r[i]] {
            let c = x.clamp(-1.0, 1.0);
            let s = if c < 0.0 { c * 32768.0 } else { c * 32767.0 };
            v.extend_from_slice(&(s as i16).to_le_bytes());
        }
    }
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, v)?;
    Ok(())
}

// ---------------------------------------------------------------- mixing

/// Decoded samples, loaded once per file.
struct Samples {
    dir: PathBuf,
    cache: HashMap<String, Option<Pcm>>,
}

impl Samples {
    fn get(&mut self, kind: &str, n: u32) -> Option<&Pcm> {
        let key = format!("{kind}/{n:02}");
        let dir = &self.dir;
        self.cache
            .entry(key.clone())
            .or_insert_with(|| {
                let p = dir.join(format!("{key}.ogg"));
                match decode_ogg(&p) {
                    Ok(pcm) if !pcm.is_empty() => Some(pcm),
                    Ok(_) => None,
                    Err(e) => {
                        tracing::warn!("sfx {key}: {e}");
                        None
                    }
                }
            })
            .as_ref()
    }
}

/// Add a stereo/mono recording through a `StereoPannerNode` at `pan`, with a
/// per-sample gain, starting at output sample `start`, reading the source at
/// `rate` from `offset` samples (looping when `looped`) for `len` samples.
#[allow(clippy::too_many_arguments)]
fn place(out: &mut Buf, pcm: &Pcm, start: usize, len: usize, rate: f64, offset: f64, looped: bool, pan: f32, gain: &dyn Fn(usize) -> f32) {
    let n = pcm.len();
    if n < 2 {
        return;
    }
    let stereo = pcm.ch.len() > 1;
    let x = (pan.clamp(-1.0, 1.0) + if pan <= 0.0 { 1.0 } else { 0.0 }) * std::f32::consts::FRAC_PI_2;
    let (pc, ps) = (x.cos(), x.sin());
    let (ml, mr) = synth::pan_gains(pan);
    for j in 0..len {
        let o = start + j;
        if o >= out.len() {
            break;
        }
        let mut p = offset + j as f64 * rate;
        if looped {
            p %= n as f64;
        } else if p >= (n - 1) as f64 {
            break;
        }
        let i = p.floor() as usize;
        let f = (p - i as f64) as f32;
        let i1 = if i + 1 < n { i + 1 } else { 0 };
        let lerp = |c: usize| pcm.at(c, i) + (pcm.at(c, i1) - pcm.at(c, i)) * f;
        let g = gain(j);
        if stereo {
            let (l, r) = (lerp(0), lerp(1));
            let (ol, or) = if pan <= 0.0 { (l + r * pc, r * ps) } else { (l * pc, r + l * ps) };
            out.l[o] += ol * g;
            out.r[o] += or * g;
        } else {
            let m = lerp(0);
            out.l[o] += m * ml * g;
            out.r[o] += m * mr * g;
        }
    }
}

/// Recorded cues (`Fme`): variant pick, ±15% gain and ±4% rate jitter, a
/// little pan; `amb_*` loops fade in and out over their length.
fn mix_recorded(out: &mut Buf, plan: &AudioPlan, sfx_dir: &Path) {
    let mut samples = Samples { dir: sfx_dir.to_path_buf(), cache: HashMap::new() };
    let picks = pick_variants(&plan.cues, &plan.seed);
    let seed = &plan.seed;
    for (c, pick) in plan.cues.iter().zip(picks) {
        let Some((kind, n)) = pick else { continue };
        let Some(pcm) = samples.get(&kind, n) else { continue };
        let t = c.at;
        if kind.starts_with("amb_") {
            let w = c.dur.unwrap_or(4.0).max(0.5);
            let y = (w / 3.0).min(0.6);
            let env = Param::c(0.0).set(0.0, t).lin(c.gain, t + y).set(c.gain, t + w - y).lin(0.0, t + w);
            let offset = (hash(&format!("{seed}:{}", js_num(t))) % 1000) as f64 / 1000.0 * pcm.len() as f64;
            let start = synth::idx(t);
            let len = synth::idx(t + w + 0.05).saturating_sub(start);
            place(out, pcm, start, len, c.rate as f64, offset, true, 0.0, &|j| env.at((start + j) as f32 / SR));
        } else {
            let w = (hash(&format!("{seed}:{}:v", js_num(t))) % 1000) as f32 / 1000.0;
            let g = c.gain * (0.85 + w * 0.3);
            let rate = (c.rate * (0.96 + w * 0.08)) as f64;
            let pan = (t * 12.9898).sin() * 0.25;
            let len = (pcm.len() as f64 / rate).ceil() as usize;
            place(out, pcm, synth::idx(t), len, rate, 0.0, false, pan, &|_| g);
        }
    }
}

/// The voice, levelled like the original: each line to RMS 0.085 (peak ≤ 0.95),
/// then `voice_gain`. With `talk` spans each span is levelled on its own.
fn level_voice(v: &Pcm, talk: &[(f32, f32)], gain: f32) -> Buf {
    let n = v.len();
    let mut b = Buf::new(n);
    for i in 0..n {
        b.l[i] = v.at(0, i);
        b.r[i] = v.at(1, i);
    }
    let level = |b: &mut Buf, s: usize, e: usize| {
        let (mut sum, mut peak) = (0.0f64, 0.0f32);
        for i in s..e {
            let m = (b.l[i] + b.r[i]) * 0.5;
            sum += (m * m) as f64;
            peak = peak.max(b.l[i].abs()).max(b.r[i].abs());
        }
        let rms = (sum / (e - s).max(1) as f64).sqrt() as f32;
        let g = if rms > 1e-5 { (0.085 / rms).min(0.95 / peak.max(1e-6)) } else { 1.0 } * gain;
        for i in s..e {
            b.l[i] *= g;
            b.r[i] *= g;
        }
    };
    // Spans that land inside the file; anything outside them is left at `gain`.
    let mut spans: Vec<(usize, usize)> = talk
        .iter()
        .map(|&(a, e)| (synth::idx(a - 0.05).min(n), synth::idx(e + 0.1).min(n)))
        .filter(|(a, e)| e > a)
        .collect();
    spans.sort();
    let covered: usize = spans.iter().map(|(a, e)| e - a).sum();
    if spans.is_empty() || covered < n / 10 {
        level(&mut b, 0, n);
        return b;
    }
    let mut cur = 0;
    for (a, e) in spans {
        let a = a.max(cur);
        if e <= a {
            continue;
        }
        for i in cur..a {
            b.l[i] *= gain;
            b.r[i] *= gain;
        }
        level(&mut b, a, e);
        cur = e;
    }
    for i in cur..n {
        b.l[i] *= gain;
        b.r[i] *= gain;
    }
    b
}

/// Soft limiter: transparent below 0.8, smoothly approaching 0.99 above.
fn soft_limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.8 {
        x
    } else {
        x.signum() * (0.8 + 0.19 * ((a - 0.8) / 0.19).tanh())
    }
}

/// Render the plan without the voice (effects, ambience, bed).
pub fn render_plan(plan: &AudioPlan, sfx_dir: &Path) -> Buf {
    let dur = plan.duration.max(0.1);
    let mut out = Buf::new((dur * SR).ceil() as usize);
    let fx = synth::Sfx::new();
    for c in &plan.cues {
        if c.sound == "roomtone" {
            synth::room_tone(&mut out, c.at, c.dur.unwrap_or(2.0), c.gain);
        } else if synth::is_synth(&c.sound) {
            fx.render(&mut out, &c.sound, c.at, c.gain, c.dur);
        }
    }
    mix_recorded(&mut out, plan, sfx_dir);
    if let Some((name, g)) = &plan.ambience {
        let c = Cue { at: 0.0, sound: name.clone(), gain: *g, rate: 1.0, dur: Some(dur) };
        let p = AudioPlan { cues: vec![c], duration: dur, seed: plan.seed.clone(), ..Default::default() };
        mix_recorded(&mut out, &p, sfx_dir);
    }
    if let Some(bed) = plan.bed.as_deref().filter(|b| beds::BEDS.contains(b)) {
        let music = beds::render(bed, dur, hash(&plan.seed), plan.bpm);
        let level = beds::duck(plan.bed_gain, &plan.talk);
        for i in 0..out.len().min(music.len()) {
            let g = level.at(i as f32 / SR);
            out.l[i] += music.l[i] * g;
            out.r[i] += music.r[i] * g;
        }
    }
    out
}

/// Mix `plan` with the optional voice WAV into a 48 kHz stereo WAV at `out`.
pub fn mix(plan: &AudioPlan, voice: Option<&Path>, sfx_dir: &Path, out: &Path) -> anyhow::Result<()> {
    let mut buf = render_plan(plan, sfx_dir);
    if let Some(v) = voice {
        let pcm = read_wav(v)?;
        let vb = level_voice(&pcm, &plan.talk, plan.voice_gain);
        if vb.len() > buf.len() {
            buf.l.resize(vb.len(), 0.0);
            buf.r.resize(vb.len(), 0.0);
        }
        for i in 0..vb.len() {
            buf.l[i] += vb.l[i];
            buf.r[i] += vb.r[i];
        }
    }
    for ch in [&mut buf.l, &mut buf.r] {
        ch.iter_mut().for_each(|x| *x = soft_limit(*x));
    }
    write_wav(out, &buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(at: f32, s: &str) -> Cue {
        Cue { at, sound: s.into(), gain: 0.5, rate: 1.0, dur: None }
    }

    #[test]
    fn variants_are_deterministic_and_in_range() {
        let cues: Vec<Cue> = (0..40).map(|i| cue(i as f32 * 0.37, "door")).collect();
        let a = pick_variants(&cues, "reel-1");
        assert_eq!(a, pick_variants(&cues, "reel-1"));
        assert_ne!(a, pick_variants(&cues, "reel-2"));
        for w in a.windows(2) {
            let (x, y) = (w[0].as_ref().unwrap().1, w[1].as_ref().unwrap().1);
            assert!((1..=11).contains(&x));
            assert_ne!(x, y, "no repeats in a row");
        }
        // The JS key: `${id}:${kind}:${round(t*100)}`.
        let h = hash("reel-1:door:0") % 11 + 1;
        assert_eq!(a[0], Some(("door".into(), h)));
    }

    #[test]
    fn explicit_files_and_synth_kinds() {
        let p = pick_variants(&[cue(0.0, "door/03"), cue(0.0, "boom")], "x");
        assert_eq!(p[0], Some(("door".into(), 3)));
        assert_eq!(p[1], None);
    }

    #[test]
    fn recorded_gain_table() {
        let c = to_cues(&[cues::Raw { t: 1.0, kind: "coin".into(), gain: 0.7, dur: None }], 0.45);
        assert!((c[0].gain - 0.45 * 0.7 * 0.55).abs() < 1e-6);
        let c = to_cues(&[cues::Raw { t: 1.0, kind: "door".into(), gain: 1.0, dur: None }], 0.45);
        assert!((c[0].gain - 0.45 * 0.6).abs() < 1e-6, "unlisted recordings use 0.6");
    }

    #[test]
    fn decodes_the_sample_pack() {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/sfx/door/01.ogg");
        if !p.exists() {
            return;
        }
        let pcm = decode_ogg(&p).unwrap();
        assert!(pcm.len() > 1000);
        assert!(pcm.ch[0].iter().any(|x| x.abs() > 0.01));
    }

    #[test]
    fn limiter_never_clips() {
        for x in [0.5f32, 0.9, 1.5, 10.0, -3.0] {
            assert!(soft_limit(x).abs() < 0.99 + 1e-6);
        }
        assert_eq!(soft_limit(0.3), 0.3);
    }

    #[test]
    fn mix_writes_a_wav() {
        let dir = std::env::temp_dir().join("phantom-audio-test");
        let out = dir.join("t.wav");
        let plan = AudioPlan {
            cues: vec![cue(0.2, "pop"), cue(0.5, "boom")],
            bed: Some("pulse".into()),
            bed_gain: 0.6,
            voice_gain: 1.0,
            duration: 3.0,
            seed: "s".into(),
            ..Default::default()
        };
        mix(&plan, None, &dir, &out).unwrap();
        let pcm = read_wav(&out).unwrap();
        assert_eq!(pcm.ch.len(), 2);
        assert_eq!(pcm.len(), (3.0 * SR) as usize);
        assert!(pcm.ch[0].iter().any(|x| x.abs() > 0.01));
    }
}
