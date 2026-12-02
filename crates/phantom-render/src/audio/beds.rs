//! Music beds synthesized from oscillators, ported from `Hme`
//! (`deobfuscated.js` ~111754–112222). The random draws follow the JS order,
//! so a reel id gives the same key, tempo, chords and fills as the original.

use super::synth::*;

/// `CM`: bed ids.
pub const BEDS: [&str; 6] = ["lofi", "ambient", "pulse", "phonk", "goofy", "creepy"];

/// RMS the bed is normalized to before its level is applied (`Vme`).
const BED_RMS: f32 = 0.05;

type Prog = &'static [&'static [i32]];

const LOFI: &[Prog] = &[
    &[&[41, 53, 57, 60, 64], &[40, 52, 55, 59, 62], &[38, 50, 53, 57, 60, 64], &[36, 48, 52, 55, 59]],
    &[&[38, 50, 53, 57, 60, 64], &[43, 53, 55, 59, 62], &[36, 48, 52, 55, 59, 62], &[45, 52, 55, 57, 60]],
    &[&[45, 52, 55, 57, 60], &[38, 50, 53, 57, 60], &[43, 50, 53, 55, 59], &[36, 52, 55, 59, 62]],
];
const AMBIENT: &[Prog] = &[
    &[&[36, 55, 60, 64, 67], &[41, 57, 60, 64, 69], &[45, 57, 60, 64, 67], &[43, 55, 59, 62, 67]],
    &[&[38, 53, 57, 62, 64], &[34, 53, 58, 62, 65], &[41, 53, 57, 60, 65], &[36, 52, 55, 60, 64]],
];
const PULSE: &[Prog] = &[
    &[&[45, 57, 60, 64], &[41, 57, 60, 65], &[36, 55, 60, 64], &[43, 55, 59, 62]],
    &[&[38, 57, 62, 65], &[46, 58, 62, 65], &[41, 57, 60, 65], &[45, 57, 61, 64]],
];
const PHONK: &[Prog] = &[
    &[&[45, 57, 60, 64], &[45, 57, 60, 64], &[41, 57, 60, 65], &[43, 55, 59, 62]],
    &[&[38, 57, 62, 65], &[38, 57, 62, 65], &[46, 58, 62, 65], &[45, 57, 61, 64]],
];
const GOOFY: &[Prog] = &[
    &[&[36, 60, 64, 67], &[41, 60, 65, 69], &[43, 62, 67, 71], &[36, 60, 64, 67]],
    &[&[36, 60, 64, 67], &[45, 60, 64, 69], &[41, 60, 65, 69], &[43, 59, 62, 67]],
];
const CREEPY: &[Prog] = &[
    &[&[45, 57, 60, 64], &[46, 58, 62, 65], &[45, 57, 60, 64], &[44, 56, 59, 64]],
    &[&[38, 50, 53, 57], &[39, 51, 55, 58], &[38, 50, 53, 57], &[37, 49, 52, 57]],
];
/// Minor pentatonic (`Wme`), major pentatonic (`$me`), harmonic minor (`D3`).
const MINOR_PENTA: [i32; 5] = [0, 3, 5, 7, 10];
const MAJOR_PENTA: [i32; 5] = [0, 2, 4, 7, 9];
const HARM_MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 11];

/// (bpm range, swing) per bed (`CR`).
fn tempo(bed: &str) -> ((f32, f32), f32) {
    match bed {
        "lofi" => ((76.0, 84.0), 0.16),
        "ambient" => ((60.0, 60.0), 0.0),
        "pulse" => ((100.0, 108.0), 0.0),
        "phonk" => ((128.0, 140.0), 0.0),
        "goofy" => ((112.0, 124.0), 0.12),
        _ => ((56.0, 64.0), 0.0),
    }
}

/// `fd`: MIDI note → Hz.
fn midi(n: f32) -> f32 {
    440.0 * 2f32.powf((n - 69.0) / 12.0)
}

/// Everything the instrument closures in `Hme` share.
struct Bed<'a> {
    id: &'a str,
    rng: Rng,
    noise: Noise,
    key: i32,
    /// Main mix before the master fade and lowpass.
    out: Buf,
    /// `ge`: e-piano bus (tremolo → lowpass → pan −0.12).
    keys: Seg,
    /// `E`: tanh-saturated 808 bus.
    sat: Seg,
    /// Last 808 pitch for the slide (`j`).
    last808: f32,
    /// Melody walker position (`W`).
    walk: i32,
}

impl Bed<'_> {
    fn o(&mut self) -> f32 {
        self.rng.next()
    }
    fn hz(&self, n: i32) -> f32 {
        midi((n + self.key) as f32)
    }
    fn is(&self, b: &str) -> bool {
        self.id == b
    }

    /// `A`: filtered noise hit.
    fn noise_hit(&mut self, le: f32, dur: f32, g: f32, k: Filt, f: f32, q: f32, pan: f32) {
        let off = self.o() * 1.5;
        let s = self.noise.play(off, le, le + dur + 0.02);
        let s = filter(s, k, &Param::c(f), q).gain(&perc(le, g, 0.002, dur));
        self.out.pan(&s, pan);
    }

    /// `M`: kick.
    fn kick(&mut self, le: f32, g: f32) {
        let hard = self.is("pulse") || self.is("phonk");
        let f0 = if hard { 140.0 } else { 115.0 };
        let fq = Param::c(f0).set(f0, le).exp(46.0, le + 0.11);
        let env = Param::c(0.0).set(0.0, le).lin(g * 0.95, le + 0.003).exp(0.0001, le + if hard { 0.32 } else { 0.42 });
        let s = osc(Wave::Sine, &fq, 0.0, None, le, le + 0.5).gain(&env);
        self.out.pan(&s, 0.0);
        self.noise_hit(le, 0.012, g * 0.18, Filt::High, 2500.0, 0.7, 0.0);
    }

    /// `C`: snare (noise + pitched body).
    fn snare(&mut self, le: f32, g: f32) {
        let lofi = self.is("lofi");
        self.noise_hit(le, if lofi { 0.2 } else { 0.16 }, g * 0.42, Filt::Band, if lofi { 1900.0 } else { 2600.0 }, 0.6, -0.05);
        let fq = Param::c(200.0).set(200.0, le).exp(150.0, le + 0.06);
        let env = Param::c(0.0).set(0.0, le).lin(g * 0.28, le + 0.002).exp(0.0001, le + 0.09);
        let s = osc(Wave::Sine, &fq, 0.0, None, le, le + 0.12).gain(&env);
        self.out.pan(&s, -0.05);
    }

    /// `_`: hi-hat (open = longer).
    fn hat(&mut self, le: f32, g: f32, open: bool) {
        let f = if self.is("lofi") { 6500.0 } else { 8000.0 };
        self.noise_hit(le, if open { 0.22 } else { 0.045 }, g * 0.16, Filt::High, f, 0.5, 0.28);
    }

    /// `I`: FM electric piano note (two detuned voices) into the keys bus.
    fn epiano(&mut self, le: f32, n: i32, len: f32, g: f32) {
        let k = self.hz(n);
        let mut sum = Seg::default();
        for det in [-4.0, 4.0] {
            let md = tone(Wave::Sine, k, le, le + len + 0.5).gain(&Param::c(k * 1.6).set(k * 1.6, le).exp(k * 0.18, le + 0.9));
            let env = Param::c(0.0)
                .set(0.0, le)
                .lin(g * 0.09, le + 0.006)
                .exp(g * 0.045, le + 0.7)
                .set(g * 0.045, le + len)
                .exp(0.0001, le + len + 0.45);
            sum.add(&osc(Wave::Sine, &Param::c(k), det, Some(&md), le, le + len + 0.5).gain(&env));
        }
        self.keys.add(&sum);
    }

    /// `F`: detuned saw pad through an opening lowpass.
    fn pad(&mut self, le: f32, n: i32, len: f32, g: f32, pan: f32, cutoff: f32) {
        let f = self.hz(n);
        let mut sum = Seg::default();
        for det in [-9.0, 0.0, 8.0] {
            sum.add(&osc(Wave::Saw, &Param::c(f), det, None, le, le + len + 1.3));
        }
        let fq = Param::c(cutoff * 0.6).set(cutoff * 0.6, le).lin(cutoff, le + len * 0.6);
        let ye = (len * 0.4).min(1.4);
        let env = Param::c(0.0).set(0.0, le).lin(g * 0.035, le + ye).set(g * 0.035, le + len).lin(0.0, le + len + 1.2);
        let s = filter(sum, Filt::Low, &fq, 0.7).gain(&env);
        self.out.pan(&s, pan);
    }

    /// `P`: bass note.
    fn bass(&mut self, le: f32, n: i32, len: f32, g: f32, w: Wave) {
        let s = osc(w, &Param::c(self.hz(n)), 0.0, None, le, le + len + 0.05);
        let s = lp(s, if w == Wave::Sine { 400.0 } else { 700.0 }, Q_DEFAULT);
        let env = Param::c(0.0).set(0.0, le).lin(g * 0.3, le + 0.015).set(g * 0.26, le + len * 0.8).lin(0.0, le + len);
        self.out.pan(&s.gain(&env), 0.0);
    }

    /// `N`: phonk cowbell.
    fn cowbell(&mut self, le: f32, n: i32, g: f32) {
        let f = self.hz(n);
        let mut sum = Seg::default();
        for m in [1.0, 1.48] {
            sum.add(&tone(Wave::Square, f * m, le, le + 0.3));
        }
        let env = Param::c(0.0).set(0.0, le).lin(g * 0.16, le + 0.002).exp(g * 0.03, le + 0.06).exp(0.0001, le + 0.28);
        let s = filter(sum, Filt::Band, &Param::c(f * 1.5), 2.5).gain(&env);
        self.out.pan(&s, 0.12);
    }

    /// `L`: sliding 808 into the saturator.
    fn slide808(&mut self, le: f32, n: i32, len: f32, g: f32) {
        let r = self.hz(n);
        let from = if self.last808 > 0.0 { self.last808 } else { r };
        let glide = if self.last808 > 0.0 && self.last808 != r { 0.09 } else { 0.01 };
        self.last808 = r;
        let fq = Param::c(from).set(from, le).exp(r, le + glide);
        let env = Param::c(0.0).set(0.0, le).lin(g * 0.42, le + 0.006).set(g * 0.36, le + len * 0.7).lin(0.0, le + len);
        let s = osc(Wave::Sine, &fq, 0.0, None, le, le + len + 0.05).gain(&env);
        self.sat.add(&s);
    }

    /// `z`: bell / xylophone / music box (fundamental + 3.98× partial).
    fn bell(&mut self, le: f32, n: i32, g: f32, decay: f32, pan: f32, spread: f32) {
        let q = self.hz(n);
        for (m, amp, d) in [(1.0, 0.2, decay), (3.98, 0.07, decay * 0.25)] {
            let det = if spread != 0.0 { (self.o() - 0.5) * spread } else { 0.0 };
            let env = Param::c(0.0).set(0.0, le).lin(amp * g, le + 0.003).exp(0.0001, le + d);
            let s = osc(Wave::Sine, &Param::c(q * m), det, None, le, le + d + 0.05).gain(&env);
            self.out.pan(&s, pan);
        }
    }

    /// `H`: tuba (saw through a wah-ish lowpass).
    fn tuba(&mut self, le: f32, n: i32, len: f32, g: f32) {
        let s = osc(Wave::Saw, &Param::c(self.hz(n)), 0.0, None, le, le + len + 0.05);
        let f = Param::c(260.0).set(260.0, le).lin(620.0, le + 0.04).lin(380.0, le + len);
        let env = Param::c(0.0).set(0.0, le).lin(g * 0.32, le + 0.03).lin(0.0, le + len);
        let s = filter(s, Filt::Low, &f, Q_DEFAULT).gain(&env);
        self.out.pan(&s, 0.0);
    }

    /// `G`: short square chord stab.
    fn stab(&mut self, le: f32, notes: &[i32], g: f32) {
        let mut sum = Seg::default();
        for &n in notes {
            let env = Param::c(0.0).set(0.0, le).lin(g * 0.022, le + 0.004).exp(0.0001, le + 0.12);
            sum.add(&tone(Wave::Square, self.hz(n), le, le + 0.15).gain(&env));
        }
        let s = lp(sum, 2400.0, Q_DEFAULT);
        self.out.pan(&s, -0.15);
    }

    /// `J`: woodblock.
    fn block(&mut self, le: f32, g: f32) {
        self.noise_hit(le, 0.05, g * 0.3, Filt::Band, 1800.0, 9.0, 0.2);
    }

    /// `V`: random-walk melody over a scale.
    fn melody(&mut self, scale: &[i32], base: i32) -> i32 {
        let len = scale.len() as i32;
        let step = if self.o() < 0.7 {
            if self.o() < 0.5 { -1 } else { 1 }
        } else {
            (self.o() * 5.0).floor() as i32 - 2
        };
        self.walk = (self.walk + step).clamp(0, len * 2 - 1);
        base + (self.walk / len) * 12 + scale[(self.walk % len) as usize]
    }
}

/// Synthesize bed `id` for `dur` seconds. `seed` = FNV of the reel id (`Rme`),
/// `bpm` overrides the tempo when within 50..=200. Returned normalized to the
/// JS reference RMS (0.05) before any level is applied.
pub fn render(id: &str, dur: f32, seed: u32, bpm: f32) -> Buf {
    let n = ((dur + 0.5) * SR).ceil().max(1.0) as usize;
    let mut rng = Rng::new(seed);
    let key = (rng.next() * 6.0).floor() as i32 - 3;
    let ((lo, hi), swing) = tempo(id);
    let picked = lo + (rng.next() * (hi - lo)).round();
    let p = 60.0 / if (50.0..=200.0).contains(&bpm) { bpm } else { picked };
    let m = p * 4.0;
    let table = match id {
        "lofi" => LOFI,
        "ambient" => AMBIENT,
        "pulse" => PULSE,
        "phonk" => PHONK,
        "goofy" => GOOFY,
        _ => CREEPY,
    };
    let prog = table[((rng.next() * table.len() as f32).floor() as usize).min(table.len() - 1)];
    let noise = Noise::from_rng(2.0, &mut Rng::new(seed ^ 0x9E37_79B9));
    let mut b = Bed {
        id,
        rng,
        noise,
        key,
        out: Buf::new(n),
        keys: Seg::default(),
        sat: Seg::default(),
        last808: 0.0,
        walk: 2,
    };
    // Sixteenth step with swing on the off-beats (`T`).
    let st = |le: f32, o: i32| le + o as f32 * (p / 4.0) + if o % 2 == 1 { swing * (p / 4.0) } else { 0.0 };

    // Pattern tables drawn before the bars (`Y`, `ie`, `re`).
    let riff: Vec<i32> = (0..16)
        .map(|o| if o % 4 == 0 || b.o() < 0.45 { (b.o() * 5.0).floor() as i32 } else { -1 })
        .collect();
    let xylo: Vec<bool> = (0..8).map(|o| o == 0 || b.o() < 0.6).collect();
    let boxn: Vec<usize> = (0..8).map(|_| (b.o() * HARM_MINOR.len() as f32).floor() as usize).collect();

    let bars = (dur / m).ceil() as usize + 1;
    for le in 0..bars {
        let o = le as f32 * m;
        if o > dur {
            break;
        }
        let chord = prog[le % prog.len()];
        let (root, up) = (chord[0], &chord[1..]);
        let low = |r: i32, floor: i32| if r - 12 < floor { r } else { r - 12 };
        match id {
            "lofi" => {
                for (k, q, len) in [(o, 1.0, m * 0.55), (st(o, 10), 0.6, m * 0.3)] {
                    for (ue, &note) in up.iter().enumerate() {
                        let at = k + ue as f32 * (0.012 + b.o() * 0.012);
                        let g = q * (0.85 + b.o() * 0.3);
                        b.epiano(at, note, len, g);
                    }
                }
                b.bass(o, root, p * 1.6, 1.0, Wave::Sine);
                b.bass(st(o, 7), root, p * 0.5, 0.7, Wave::Sine);
                b.bass(st(o, 10), root + 7, p * 1.2, 0.8, Wave::Sine);
                if le > 0 || b.o() > 0.5 {
                    b.kick(o, 1.0);
                    b.kick(st(o, 7), 0.55);
                    b.kick(st(o, 10), 0.85);
                    b.snare(st(o, 4), 0.9);
                    b.snare(st(o, 12), 1.0);
                    if b.o() > 0.6 {
                        b.snare(st(o, 15), 0.25);
                    }
                    for k in (0..16).step_by(2) {
                        b.hat(st(o, k), if k % 4 == 0 { 0.9 } else { 0.55 }, false);
                    }
                    if b.o() > 0.5 {
                        b.hat(st(o, 13), 0.3, false);
                    }
                }
            }
            "ambient" => {
                for (k, &note) in up.iter().enumerate() {
                    b.pad(o + k as f32 * 0.05, note, m, 0.9, if k % 2 == 1 { 0.25 } else { -0.25 }, 1800.0);
                }
                b.bass(o, low(root, 28), m, 0.55, Wave::Sine);
                if le % 2 == 1 {
                    let top = *up.last().unwrap_or(&root) + 12;
                    b.epiano(o + p * 2.0, top, p * 2.0, 0.35);
                }
            }
            "phonk" => {
                for (k, &r) in riff.iter().enumerate() {
                    if r >= 0 {
                        b.cowbell(st(o, k as i32), root + 24 + MINOR_PENTA[r as usize], if k % 4 == 0 { 1.0 } else { 0.7 });
                    }
                }
                let deep = root - 12 < 26;
                b.slide808(o, if deep { root } else { root - 12 }, p * 1.6, 1.0);
                b.slide808(st(o, 10), if deep { root + 7 } else { root - 5 }, p * 1.3, 0.9);
                if le > 0 || b.o() > 0.4 {
                    b.kick(o, 1.0);
                    b.kick(st(o, 10), 0.9);
                    b.snare(st(o, 8), 1.1);
                    b.noise_hit(st(o, 8), 0.12, 0.32, Filt::High, 1200.0, 0.7, 0.05);
                    for r in 0..16 {
                        b.hat(st(o, r), if r % 2 == 0 { 0.7 } else { 0.4 }, false);
                    }
                    if le % 2 == 1 {
                        for r in 0..6 {
                            b.hat(st(o, 12) + r as f32 * (p / 6.0), 0.5, false);
                        }
                    }
                }
            }
            "goofy" => {
                let r = low(root, 28);
                b.tuba(o, r, p * 0.55, 1.0);
                b.tuba(o + p * 2.0, r + 7, p * 0.55, 0.9);
                b.stab(o + p, up, 1.0);
                b.stab(o + p * 3.0, up, 1.0);
                for (k, &on) in xylo.iter().enumerate() {
                    if on {
                        let at = st(o, k as i32 * 2);
                        let note = b.melody(&MAJOR_PENTA, 72);
                        b.bell(at, note, 0.9, 0.5, 0.22, 0.0);
                    }
                }
                b.block(o + p * 1.5, 0.8);
                b.block(o + p * 3.5, 0.6);
                if le % 4 == 3 {
                    b.block(o + p * 3.75, 0.5);
                }
            }
            "creepy" => {
                b.pad(o, root - 12, m, 1.1, -0.2, 420.0);
                b.pad(o, root - 5, m, 0.6, 0.2, 380.0);
                for (k, &r) in boxn.iter().enumerate() {
                    if k % 2 != 1 || b.o() >= 0.4 {
                        let note = 69 + HARM_MINOR[(r + le) % HARM_MINOR.len()];
                        b.bell(o + k as f32 * (m / 8.0), note, 0.7, 1.6, 0.3, 22.0);
                    }
                }
                if le % 2 == 1 {
                    b.noise_hit(o + p * 2.0, 1.4, 0.05, Filt::Low, 700.0, 0.5, -0.4);
                }
            }
            _ => {
                // pulse
                for (k, &note) in up.iter().enumerate() {
                    b.pad(o, note, m, 0.7, if k % 2 == 1 { 0.3 } else { -0.3 }, 3200.0);
                }
                for r in (0..16).step_by(2) {
                    b.bass(st(o, r), root, p * 0.42, if r % 4 == 0 { 1.0 } else { 0.75 }, Wave::Saw);
                }
                for r in (0..16).step_by(4) {
                    b.kick(st(o, r), 1.0);
                }
                b.snare(st(o, 4), 0.8);
                b.snare(st(o, 12), 0.8);
                for r in (2..16).step_by(4) {
                    b.hat(st(o, r), 0.8, true);
                }
                for r in (1..16).step_by(2) {
                    b.hat(st(o, r), 0.3, false);
                }
            }
        }
    }

    if id == "lofi" {
        // Vinyl: looped noise hiss plus random crackles.
        let hiss = filter(b.noise.play(0.0, 0.0, dur + 0.5), Filt::Band, &Param::c(3500.0), 0.4).scale(0.012);
        b.out.pan(&hiss, 0.0);
        let mut ae = 0.2;
        while ae < dur {
            let len = 0.004 + b.o() * 0.006;
            let g = 0.05 + b.o() * 0.12;
            let f = 2000.0 + b.o() * 3000.0;
            let pan = b.o() * 0.8 - 0.4;
            b.noise_hit(ae, len, g, Filt::High, f, 0.5, pan);
            ae += 0.05 + b.o() * 0.35;
        }
    }

    // Keys bus: 4.2 Hz tremolo → lowpass → pan −0.12.
    if !b.keys.d.is_empty() {
        let depth = if id == "lofi" { 0.12 } else { 0.04 };
        let mut k = std::mem::take(&mut b.keys);
        for i in 0..k.d.len() {
            let t = k.t(i);
            k.d[i] *= 1.0 + depth * (2.0 * std::f32::consts::PI * 4.2 * t).sin();
        }
        let k = lp(k.tail(0.1), if id == "lofi" { 2300.0 } else { 5000.0 }, Q_DEFAULT);
        b.out.pan(&k, -0.12);
    }
    // 808 bus: tanh(3x) saturation.
    if !b.sat.d.is_empty() {
        let s = std::mem::take(&mut b.sat).shape(3.0);
        b.out.pan(&s, 0.0);
    }

    // Master: fade in 0.6 s, fade out over the last 1.4 s, then the tone lowpass.
    let env = Param::c(0.0).set(0.0, 0.0).lin(1.0, 0.6).set(1.0, (dur - 1.4).max(0.7)).lin(0.0, dur);
    let cutoff = match id {
        "lofi" => 5200.0,
        "ambient" | "creepy" => 7000.0,
        _ => 11000.0,
    };
    let mut out = b.out;
    for ch in [&mut out.l, &mut out.r] {
        for (i, x) in ch.iter_mut().enumerate() {
            *x *= env.at(i as f32 / SR);
        }
        filter_buf(ch, Filt::Low, cutoff, 0.4);
    }

    // Normalize to the reference RMS measured from 1 s to 1.5 s before the end.
    let (s0, s1) = (SR as usize, ((dur - 1.5) * SR).max(0.0) as usize);
    let (mut e, mut c) = (0.0f64, 0usize);
    for i in s0..s1.min(out.len()) {
        e += ((out.l[i] * out.l[i] + out.r[i] * out.r[i]) / 2.0) as f64;
        c += 1;
    }
    let rms = (e / c.max(1) as f64).sqrt() as f32;
    let g = if rms > 0.0 { BED_RMS / rms } else { 1.0 };
    for ch in [&mut out.l, &mut out.r] {
        ch.iter_mut().for_each(|x| *x *= g);
    }
    out
}

/// `Gme`: the bed level, dipping to 42% while the voice talks.
/// `talk` = (start, end) of each voice line; lines < 0.6 s apart merge.
pub fn duck(level: f32, talk: &[(f32, f32)]) -> Param {
    let mut spans: Vec<(f32, f32)> = talk.to_vec();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f32, f32)> = Vec::new();
    for (a, b) in spans {
        match merged.last_mut() {
            Some(last) if a - last.1 < 0.6 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    let mut p = Param::c(level).set(level, 0.0);
    for (a, b) in merged {
        p = p.set(level, (a - 0.12).max(0.0)).lin(level * 0.42, a.max(0.01)).set(level * 0.42, b).lin(level, b + 0.35);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(b: &Buf) -> (f32, f32) {
        let peak = b.l.iter().chain(&b.r).fold(0.0f32, |a, x| a.max(x.abs()));
        let rms = (b.l.iter().chain(&b.r).map(|x| x * x).sum::<f32>() / (2 * b.len()) as f32).sqrt();
        (peak, rms)
    }

    #[test]
    fn every_bed_is_audible_and_unclipped() {
        for id in BEDS {
            let b = render(id, 8.0, 12345, 0.0);
            assert_eq!(b.len(), (8.5 * SR) as usize);
            let (peak, rms) = stats(&b);
            assert!(rms > 0.01, "{id} too quiet: {rms}");
            assert!(peak < 1.0, "{id} clips: {peak}");
            assert!(b.l.iter().all(|x| x.is_finite()), "{id} has NaN");
        }
    }

    #[test]
    fn beds_are_deterministic_and_seeded() {
        let a = render("lofi", 4.0, 7, 0.0);
        let b = render("lofi", 4.0, 7, 0.0);
        let c = render("lofi", 4.0, 8, 0.0);
        assert_eq!(a.l, b.l);
        assert_ne!(a.l, c.l);
    }

    #[test]
    fn duck_dips_under_voice() {
        let p = duck(0.6, &[(2.0, 3.0), (3.3, 4.0)]);
        assert!((p.at(1.0) - 0.6).abs() < 1e-6);
        assert!((p.at(3.15) - 0.252).abs() < 1e-4, "merged gap stays ducked");
        assert!((p.at(5.0) - 0.6).abs() < 1e-6);
    }
}
