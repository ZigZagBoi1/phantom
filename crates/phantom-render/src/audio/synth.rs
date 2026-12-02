//! Offline DSP that stands in for the Web Audio graph of the v1.5.1 mixer:
//! automation params, oscillators, noise, biquads, shapers, panning, plus the
//! synthesized sound effects (`Ame`, `deobfuscated.js` ~111312–111656).

use std::f32::consts::PI;

pub const SR: f32 = 48_000.0;

/// Seconds → sample index (never negative).
pub fn idx(t: f32) -> usize {
    (t.max(0.0) * SR).round() as usize
}

// ---------------------------------------------------------------- params

#[derive(Clone, Copy, PartialEq)]
enum Ev {
    Set,
    Lin,
    Exp,
}

/// An `AudioParam` automation timeline (setValueAtTime / linear / exponential ramps).
#[derive(Clone)]
pub struct Param {
    init: f32,
    ev: Vec<(Ev, f32, f32)>,
}

impl Param {
    pub fn c(v: f32) -> Self {
        Self { init: v, ev: Vec::new() }
    }
    fn push(mut self, k: Ev, v: f32, t: f32) -> Self {
        // Web Audio keeps events sorted by time (stable for equal times).
        let at = self.ev.iter().position(|e| e.1 > t).unwrap_or(self.ev.len());
        self.ev.insert(at, (k, t, v));
        self
    }
    pub fn set(self, v: f32, t: f32) -> Self {
        self.push(Ev::Set, v, t)
    }
    pub fn lin(self, v: f32, t: f32) -> Self {
        self.push(Ev::Lin, v, t)
    }
    pub fn exp(self, v: f32, t: f32) -> Self {
        self.push(Ev::Exp, v, t)
    }
    pub fn is_const(&self) -> bool {
        self.ev.is_empty()
    }
    pub fn at(&self, t: f32) -> f32 {
        let (mut pt, mut pv) = (0.0f32, self.init);
        for &(k, et, ev) in &self.ev {
            if et <= t {
                pt = et;
                pv = ev;
                continue;
            }
            let f = if et > pt { (t - pt) / (et - pt) } else { 1.0 };
            return match k {
                Ev::Set => pv,
                Ev::Lin => pv + (ev - pv) * f,
                Ev::Exp => {
                    if pv > 0.0 && ev > 0.0 {
                        pv * (ev / pv).powf(f)
                    } else {
                        pv
                    }
                }
            };
        }
        pv
    }
}

/// `a(m, g, w, y)` in the JS: 0 → g linearly over `w`, then exponential decay over `y`.
pub fn perc(t: f32, g: f32, attack: f32, decay: f32) -> Param {
    Param::c(0.0).set(0.0, t).lin(g, t + attack).exp(0.0001, t + attack + decay)
}

// ---------------------------------------------------------------- segments

/// A mono stretch of audio starting at sample `start`.
#[derive(Clone, Default)]
pub struct Seg {
    pub start: usize,
    pub d: Vec<f32>,
}

impl Seg {
    pub fn new(t0: f32, t1: f32) -> Self {
        let start = idx(t0);
        let end = idx(t1).max(start);
        Self { start, d: vec![0.0; end - start] }
    }
    pub fn t(&self, i: usize) -> f32 {
        (self.start + i) as f32 / SR
    }
    /// Multiply by an automated gain.
    pub fn gain(mut self, g: &Param) -> Self {
        for i in 0..self.d.len() {
            let t = self.t(i);
            self.d[i] *= g.at(t);
        }
        self
    }
    pub fn scale(mut self, g: f32) -> Self {
        self.d.iter_mut().for_each(|x| *x *= g);
        self
    }
    /// Mix `o` into this one, growing as needed.
    pub fn add(&mut self, o: &Seg) {
        if o.d.is_empty() {
            return;
        }
        if self.d.is_empty() {
            *self = o.clone();
            return;
        }
        let s = self.start.min(o.start);
        let e = (self.start + self.d.len()).max(o.start + o.d.len());
        if s < self.start || e > self.start + self.d.len() {
            let mut d = vec![0.0; e - s];
            d[self.start - s..self.start - s + self.d.len()].copy_from_slice(&self.d);
            self.d = d;
            self.start = s;
        }
        let off = o.start - self.start;
        for (i, x) in o.d.iter().enumerate() {
            self.d[off + i] += x;
        }
    }
    /// Pad the end with `secs` of silence (for echo / filter tails).
    pub fn tail(mut self, secs: f32) -> Self {
        self.d.extend(std::iter::repeat_n(0.0, (secs * SR) as usize));
        self
    }
    /// `WaveShaperNode` with the curve tanh(x·m)/tanh(m) (input clamped to ±1).
    pub fn shape(mut self, m: f32) -> Self {
        let n = m.tanh();
        self.d.iter_mut().for_each(|x| *x = (x.clamp(-1.0, 1.0) * m).tanh() / n);
        self
    }
}

// ---------------------------------------------------------------- oscillators

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave {
    Sine,
    Square,
    Saw,
    Triangle,
}

fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

fn wave(w: Wave, ph: f32, dt: f32) -> f32 {
    let dt = dt.abs().min(0.5);
    match w {
        Wave::Sine => (2.0 * PI * ph).sin(),
        Wave::Saw => 2.0 * ph - 1.0 - blep(ph, dt),
        Wave::Square => {
            let mut v = if ph < 0.5 { 1.0 } else { -1.0 };
            v += blep(ph, dt);
            v -= blep((ph + 0.5).fract(), dt);
            v
        }
        Wave::Triangle => 1.0 - 4.0 * (ph - 0.5).abs(),
    }
}

/// `OscillatorNode` from `t0` to `t1`: frequency automation, detune in cents and
/// an optional audio-rate frequency modulation (`fm` in Hz, aligned by time).
pub fn osc(w: Wave, freq: &Param, detune: f32, fm: Option<&Seg>, t0: f32, t1: f32) -> Seg {
    let mut s = Seg::new(t0, t1);
    let dm = 2f32.powf(detune / 1200.0);
    let cf = freq.is_const().then(|| freq.at(0.0));
    let mut ph = 0.0f32;
    for i in 0..s.d.len() {
        let t = s.t(i);
        let mut f = cf.unwrap_or_else(|| freq.at(t));
        if let Some(m) = fm {
            let j = (s.start + i).wrapping_sub(m.start);
            if j < m.d.len() {
                f += m.d[j];
            }
        }
        let f = f * dm;
        let dt = f / SR;
        s.d[i] = wave(w, ph, dt);
        ph = (ph + dt).rem_euclid(1.0);
    }
    s
}

pub fn tone(w: Wave, hz: f32, t0: f32, t1: f32) -> Seg {
    osc(w, &Param::c(hz), 0.0, None, t0, t1)
}

// ---------------------------------------------------------------- noise

/// Deterministic white noise source (`createBuffer` filled by an LCG).
pub struct Noise(pub Vec<f32>);

impl Noise {
    /// `Cme`: 2 s of LCG noise seeded 12345.
    pub fn sfx() -> Self {
        let mut s: u32 = 12345;
        Self(
            (0..(SR as usize * 2))
                .map(|_| {
                    s = s.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7fff_ffff;
                    s as f32 / 2_147_483_647.0 * 2.0 - 1.0
                })
                .collect(),
        )
    }
    /// `jme`: noise from the `OW` generator.
    pub fn from_rng(secs: f32, rng: &mut Rng) -> Self {
        Self((0..(SR * secs).ceil() as usize).map(|_| rng.next() * 2.0 - 1.0).collect())
    }
    /// Play from `offset` seconds into the buffer, from `t0` to `t1` (looping if needed).
    pub fn play(&self, offset: f32, t0: f32, t1: f32) -> Seg {
        let mut s = Seg::new(t0, t1);
        let n = self.0.len();
        let o = (offset.max(0.0) * SR) as usize;
        for (i, x) in s.d.iter_mut().enumerate() {
            *x = self.0[(o + i) % n];
        }
        s
    }
}

/// `OW`: the JS mulberry-ish LCG (`imul(t, 1664525) + 1013904223`).
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(if seed == 0 { 1 } else { seed })
    }
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 as f64 / 4_294_967_296.0) as f32
    }
}

/// FNV-1a 32-bit over UTF-16 code units (`j3` / `Rme`).
pub fn fnv(s: &str) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for c in s.encode_utf16() {
        h = (h ^ c as u32).wrapping_mul(16_777_619);
    }
    h
}

// ---------------------------------------------------------------- filters

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filt {
    Low,
    High,
    Band,
}

#[derive(Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    /// RBJ cookbook coefficients with Web Audio's Q conventions (dB for low/high-pass).
    fn set(&mut self, k: Filt, f: f32, q: f32) {
        let f = f.clamp(10.0, SR * 0.49);
        let w = 2.0 * PI * f / SR;
        let (sn, cs) = w.sin_cos();
        let (b0, b1, b2, a0, a1, a2);
        match k {
            Filt::Low | Filt::High => {
                let ql = 10f32.powf(q / 20.0).max(0.05);
                let al = sn / (2.0 * ql);
                let (c0, c1) = if k == Filt::Low { ((1.0 - cs) / 2.0, 1.0 - cs) } else { ((1.0 + cs) / 2.0, -(1.0 + cs)) };
                b0 = c0;
                b1 = c1;
                b2 = c0;
                a0 = 1.0 + al;
                a1 = -2.0 * cs;
                a2 = 1.0 - al;
            }
            Filt::Band => {
                let al = sn / (2.0 * q.max(0.05));
                b0 = al;
                b1 = 0.0;
                b2 = -al;
                a0 = 1.0 + al;
                a1 = -2.0 * cs;
                a2 = 1.0 - al;
            }
        }
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// `BiquadFilterNode` over a segment (frequency may be automated).
pub fn filter(mut s: Seg, k: Filt, freq: &Param, q: f32) -> Seg {
    let mut b = Biquad::default();
    let fixed = freq.is_const();
    b.set(k, freq.at(s.t(0)), q);
    for i in 0..s.d.len() {
        if !fixed && i % 16 == 0 {
            b.set(k, freq.at(s.t(i)), q);
        }
        s.d[i] = b.run(s.d[i]);
    }
    s
}

pub fn lp(s: Seg, f: f32, q: f32) -> Seg {
    filter(s, Filt::Low, &Param::c(f), q)
}

/// Default `Q` of a fresh `BiquadFilterNode`.
pub const Q_DEFAULT: f32 = 1.0;

/// Filter a whole channel in place.
pub fn filter_buf(d: &mut [f32], k: Filt, f: f32, q: f32) {
    let mut b = Biquad::default();
    b.set(k, f, q);
    d.iter_mut().for_each(|x| *x = b.run(*x));
}

// ---------------------------------------------------------------- stereo bus

/// Stereo float buffer at 48 kHz.
#[derive(Clone)]
pub struct Buf {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}

/// Equal-power gains of a `StereoPannerNode` fed a mono signal.
pub fn pan_gains(p: f32) -> (f32, f32) {
    let x = (p.clamp(-1.0, 1.0) + 1.0) / 2.0;
    ((x * PI / 2.0).cos(), (x * PI / 2.0).sin())
}

impl Buf {
    pub fn new(n: usize) -> Self {
        Self { l: vec![0.0; n], r: vec![0.0; n] }
    }
    pub fn len(&self) -> usize {
        self.l.len()
    }
    pub fn is_empty(&self) -> bool {
        self.l.is_empty()
    }
    /// Add a mono segment through a panner.
    pub fn pan(&mut self, s: &Seg, p: f32) {
        let (gl, gr) = pan_gains(p);
        for (i, x) in s.d.iter().enumerate() {
            let j = s.start + i;
            if j >= self.l.len() {
                break;
            }
            self.l[j] += x * gl;
            self.r[j] += x * gr;
        }
    }
    /// Add a mono segment with a pan that moves over time.
    pub fn pan_with(&mut self, s: &Seg, p: &Param) {
        for (i, x) in s.d.iter().enumerate() {
            let j = s.start + i;
            if j >= self.l.len() {
                break;
            }
            let (gl, gr) = pan_gains(p.at(s.t(i)));
            self.l[j] += x * gl;
            self.r[j] += x * gr;
        }
    }
}

// ---------------------------------------------------------------- synthesized sfx (Ame)

/// Kinds the mixer synthesizes instead of playing a recording.
pub const SYNTH_KINDS: &[&str] = &[
    "tick", "pop", "click", "whoosh", "riser", "impact", "whirr", "boom", "bass", "horn", "scratch", "ding", "buzzer",
    "boing", "honk", "sad",
];

pub fn is_synth(kind: &str) -> bool {
    SYNTH_KINDS.contains(&kind)
}

/// `MR(t, a)`: the deterministic per-cue pan.
fn mr(t: f32, a: f32) -> f32 {
    (t * 12.9898).sin() * a
}

pub struct Sfx {
    noise: Noise,
}

/// Options of the `f(...)` chord voice.
#[derive(Default, Clone, Copy)]
struct Held {
    attack: Option<f32>,
    release: Option<f32>,
    bend: Option<f32>,
    vibrato: Option<(f32, f32)>,
}

impl Default for Sfx {
    fn default() -> Self {
        Self::new()
    }
}

impl Sfx {
    pub fn new() -> Self {
        Self { noise: Noise::sfx() }
    }

    /// `o(...)`: an oscillator blip with optional exponential glide.
    fn blip(&self, m: f32, f0: f32, f1: f32, ramp: f32, g: f32, v: f32, w: Wave) -> Seg {
        let mut fq = Param::c(f0).set(f0, m);
        if f1 != f0 {
            fq = fq.exp(f1, m + ramp);
        }
        osc(w, &fq, 0.0, None, m, m + v + 0.05).gain(&perc(m, g, 0.002, v))
    }

    /// `l(...)`: a filtered noise burst.
    fn burst(&self, m: f32, dur: f32, g: f32, k: Filt, f: f32, q: f32) -> Seg {
        let s = self.noise.play((m * 7.3).rem_euclid(1.5), m, m + dur + 0.05);
        filter(s, k, &Param::c(f), q).gain(&perc(m, g, 0.001, dur))
    }

    /// `c(...)`: the tick.
    fn tick(&self, out: &mut Buf, m: f32, g: f32, f: f32) {
        let mut s = self.blip(m, f, f, 0.0, g * 0.32, 0.045, Wave::Sine);
        s.add(&self.burst(m, 0.012, g * 0.12, Filt::High, 4500.0, 0.8));
        out.pan(&s, mr(m, 0.35));
    }

    /// `f(...)`: held oscillators through one gain envelope.
    fn held(&self, m: f32, freqs: &[f32], w: f32, y: f32, wave_: Wave, o: Held) -> Seg {
        let k = o.attack.unwrap_or(0.01);
        let rl = o.release.unwrap_or(0.06);
        let end = m + k + w + rl + 0.05;
        let env = Param::c(0.0).set(0.0, m).lin(y, m + k).set(y, m + k + w).lin(0.0, m + k + w + rl);
        let mut sum = Seg::new(m, end);
        for &a in freqs {
            let mut fq = Param::c(a).set(a * o.bend.unwrap_or(1.0), m);
            if o.bend.is_some() {
                fq = fq.exp(a, m + 0.05);
            }
            let fm = o.vibrato.map(|(hz, depth)| tone(Wave::Sine, hz, m, end).scale(a * depth));
            sum.add(&osc(wave_, &fq, 0.0, fm.as_ref(), m, end));
        }
        sum.gain(&env)
    }

    /// Render one synthesized cue (`kind` at `t`, linear gain `g`, optional length).
    pub fn render(&self, out: &mut Buf, kind: &str, t: f32, g: f32, dur: Option<f32>) {
        let w = t.max(0.0);
        match kind {
            "tick" => self.tick(out, w, g, 2400.0),
            "pop" => {
                let mut s = self.blip(w, 950.0, 240.0, 0.07, g * 0.5, 0.12, Wave::Sine);
                s.add(&self.burst(w, 0.01, g * 0.1, Filt::High, 3000.0, 0.8));
                out.pan(&s, mr(w, 0.3));
            }
            "click" => {
                let mut s = self.burst(w, 0.014, g * 1.4, Filt::Band, 3200.0, 1.2);
                s.add(&self.blip(w, 1700.0, 1700.0, 0.0, g * 0.35, 0.014, Wave::Sine));
                s.add(&self.burst(w + 0.06, 0.012, g, Filt::Band, 2800.0, 1.2));
                out.pan(&s, 0.25);
            }
            "whoosh" => {
                let y = dur.unwrap_or(0.45);
                let s = self.noise.play(0.3, w, w + y + 0.05);
                let s = filter(s, Filt::Band, &Param::c(300.0).set(300.0, w).exp(3600.0, w + y), 1.1);
                let s = s.gain(&Param::c(0.0).set(0.0, w).lin(g * 0.55, w + y * 0.6).lin(0.0, w + y));
                out.pan_with(&s, &Param::c(-0.7).set(-0.7, w).lin(0.7, w + y));
            }
            "riser" => {
                let y = dur.unwrap_or(1.0).max(0.3);
                let mut v = w;
                while v < w + y {
                    let b = (v - w) / y;
                    self.tick(out, v, g * (0.25 + b * 0.35), 900.0 + b * 1800.0);
                    v += 0.11 - b * 0.075;
                }
                let s = self.noise.play(0.7, w, w + y + 0.1);
                let s = filter(s, Filt::Band, &Param::c(500.0).set(500.0, w).exp(2800.0, w + y), 2.0);
                out.pan(&s.gain(&Param::c(0.0).set(0.0, w).lin(g * 0.14, w + y).lin(0.0, w + y + 0.06)), 0.0);
            }
            "impact" => {
                out.pan(&self.blip(w, 120.0, 38.0, 0.4, g * 0.55, 0.6, Wave::Sine), 0.0);
                out.pan(&self.burst(w, 0.28, g * 0.22, Filt::Low, 900.0, 0.8), -0.5);
                out.pan(&self.burst(w + 0.004, 0.28, g * 0.22, Filt::Low, 900.0, 0.8), 0.5);
            }
            "whirr" => {
                let y = dur.unwrap_or(1.0);
                let (mut b, mut v) = (w, 0u32);
                while b < w + y {
                    let f = 1500.0 + (v % 3) as f32 * 120.0;
                    out.pan(&self.blip(b, f, f, 0.0, g * 0.3, 0.022, Wave::Sine), if v % 2 == 1 { 0.2 } else { -0.2 });
                    b += 0.034;
                    v += 1;
                }
            }
            "boom" => {
                let mut s = self.blip(w, 78.0, 42.0, 0.9, g * 0.85, 1.6, Wave::Sine);
                s.add(&self.blip(w, 156.0, 70.0, 0.5, g * 0.25, 0.7, Wave::Sine));
                s.add(&self.burst(w, 0.09, g * 0.5, Filt::Low, 520.0, 0.8));
                out.pan(&echo(s.tail(1.2), 0.09, 0.42).shape(2.2), 0.0);
            }
            "bass" => {
                let mut s = self.blip(w, 62.0, 41.0, 0.35, g * 0.55, 1.5, Wave::Sine);
                s.add(&self.blip(w, 124.0, 82.0, 0.35, g * 0.18, 1.2, Wave::Sine));
                s.add(&self.burst(w, 0.03, g * 0.35, Filt::Low, 300.0, 0.8));
                out.pan(&s.shape(5.0), 0.0);
            }
            "horn" => {
                let v = [466.0, 470.0, 932.0, 699.0];
                let mut s = Seg::default();
                for (x, k) in [(0.0, 0.13), (0.19, 0.13), (0.38, 0.55)] {
                    let o = Held { attack: Some(0.012), release: Some(0.05), bend: Some(0.93), vibrato: None };
                    s.add(&self.held(w + x, &v, k, g * 0.09, Wave::Saw, o));
                }
                out.pan(&filter(s, Filt::Band, &Param::c(1400.0), 0.6).shape(1.6), 0.0);
            }
            "scratch" => {
                for (b, up) in [(0.0, true), (0.1, false), (0.2, true)] {
                    let s = self.noise.play((b * 13.0f32).rem_euclid(1.5), w + b, w + b + 0.12);
                    let (f0, f1) = if up { (500.0, 2600.0) } else { (2600.0, 450.0) };
                    let s = filter(s, Filt::Band, &Param::c(f0).set(f0, w + b).exp(f1, w + b + 0.09), 3.0);
                    out.pan(&s.gain(&perc(w + b, g * 0.9, 0.004, 0.09)), 0.0);
                    let (t0, t1) = if up { (180.0, 700.0) } else { (700.0, 160.0) };
                    out.pan(&self.blip(w + b, t0, t1, 0.09, g * 0.12, 0.1, Wave::Sine), 0.0);
                }
            }
            "ding" => {
                for (b, v, x) in [(1318.0f32, 0.32, 1.3), (2637.0, 0.1, 0.7)] {
                    let md = tone(Wave::Sine, b * 3.5, w, w + x + 0.05)
                        .gain(&Param::c(b * 2.0).set(b * 2.0, w).exp(b * 0.05, w + x));
                    let s = osc(Wave::Sine, &Param::c(b), 0.0, Some(&md), w, w + x + 0.05).gain(&perc(w, v * g, 0.002, x));
                    out.pan(&s, 0.1);
                }
            }
            "buzzer" => {
                let o = Held { attack: Some(0.005), release: Some(0.02), ..Default::default() };
                let s = self.held(w, &[150.0, 157.0, 225.0], 0.62, g * 0.11, Wave::Square, o);
                out.pan(&lp(s, 1300.0, Q_DEFAULT), 0.0);
            }
            "boing" => {
                let md = osc(Wave::Sine, &Param::c(22.0).set(22.0, w).exp(5.0, w + 0.6), 0.0, None, w, w + 0.75)
                    .gain(&Param::c(70.0).set(70.0, w).exp(10.0, w + 0.6));
                let fq = Param::c(170.0).set(170.0, w).exp(420.0, w + 0.45);
                out.pan(&osc(Wave::Sine, &fq, 0.0, Some(&md), w, w + 0.75).gain(&perc(w, g * 0.45, 0.004, 0.65)), -0.1);
            }
            "honk" => {
                let mut s = Seg::default();
                for (x, hold, rel) in [(0.0, 0.12, 0.04), (0.22, 0.16, 0.05)] {
                    let o = Held { attack: Some(0.015), release: Some(rel), bend: Some(0.9), vibrato: None };
                    s.add(&self.held(w + x, &[372.0, 376.0], hold, g * 0.4, Wave::Square, o));
                }
                out.pan(&filter(s, Filt::Band, &Param::c(950.0), 2.2), 0.0);
            }
            "sad" => {
                for (v, x, k) in [(0.0, 196.0, 0.36), (0.42, 185.0, 0.36), (0.84, 175.0, 0.36), (1.26, 165.0, 1.0)] {
                    let o = Held {
                        attack: Some(0.03),
                        release: Some(0.08),
                        bend: None,
                        vibrato: (k > 0.5).then_some((5.5, 0.025)),
                    };
                    let s = self.held(w + v, &[x, x * 1.004], k, g * 0.16, Wave::Saw, o);
                    let f = Param::c(350.0).set(350.0, w + v).lin(1600.0, w + v + 0.12).lin(500.0, w + v + k);
                    out.pan(&filter(s, Filt::Low, &f, 4.0), 0.0);
                }
            }
            _ => {}
        }
    }
}

/// `u(...)`: dry signal plus a lowpassed feedback delay.
fn echo(mut s: Seg, delay: f32, fb: f32) -> Seg {
    let d = (delay * SR) as usize;
    let mut line = vec![0.0f32; s.d.len() + d];
    let mut f = Biquad::default();
    f.set(Filt::Low, 1800.0, Q_DEFAULT);
    let mut wet = vec![0.0f32; s.d.len()];
    for i in 0..s.d.len() {
        let x = if i >= d { f.run(line[i - d]) } else { f.run(0.0) };
        wet[i] = x;
        line[i] = s.d[i] + x * fb;
    }
    for (o, w) in s.d.iter_mut().zip(wet) {
        *o += w;
    }
    s
}

/// `Ime`: a quiet low-passed brown-ish room tone from `t` for `dur` seconds.
pub fn room_tone(out: &mut Buf, t: f32, dur: f32, g: f32) {
    let n = (dur.min(60.0) + 0.2) * SR;
    let mut s: u32 = 4242;
    let mut c = 0.0f32;
    let src: Vec<f32> = (0..n.ceil() as usize)
        .map(|_| {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7fff_ffff;
            c = c * 0.985 + (s as f32 / 2_147_483_647.0 * 2.0 - 1.0) * 0.015;
            c * 0.28
        })
        .collect();
    let mut seg = Seg::new(t, t + dur + 0.05);
    for (i, x) in seg.d.iter_mut().enumerate() {
        *x = src[i % src.len()];
    }
    let p = g * 0.5;
    let m = (dur / 3.0).min(0.6);
    let env = Param::c(0.0).set(0.0, t).lin(p, t + m).set(p, t + dur - m).lin(0.0, t + dur);
    out.pan(&lp(seg, 900.0, Q_DEFAULT).gain(&env), 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn param_ramps() {
        let p = Param::c(0.0).set(0.0, 1.0).lin(1.0, 2.0).exp(0.01, 3.0);
        assert_eq!(p.at(0.5), 0.0);
        assert!((p.at(1.5) - 0.5).abs() < 1e-5);
        assert!((p.at(2.5) - 0.1).abs() < 1e-4);
        assert!((p.at(9.0) - 0.01).abs() < 1e-6);
    }

    #[test]
    fn fnv_matches_js() {
        // Math.imul FNV-1a of "" and "a" (known FNV-1a 32 values).
        assert_eq!(fnv(""), 2_166_136_261);
        assert_eq!(fnv("a"), 0xe40c292c);
    }

    #[test]
    fn every_synth_kind_makes_sound() {
        let sfx = Sfx::new();
        for k in SYNTH_KINDS {
            let mut b = Buf::new(idx(3.0));
            sfx.render(&mut b, k, 0.2, 0.8, Some(0.5));
            let peak = b.l.iter().chain(&b.r).fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(peak > 0.005, "{k} is silent");
            assert!(peak < 2.0, "{k} too loud: {peak}");
        }
    }
}
