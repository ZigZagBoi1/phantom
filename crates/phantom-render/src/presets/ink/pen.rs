//! The ink scene's hand-drawn pen: tapered brush strokes (`xt`), wobbly filled
//! shapes with an ink outline (`Ze`), flat shadow wedges (`wn`), hatching (`Hr`),
//! stipple (`EW`) and sparkles (`Tr`), plus the seeded random of the JS.

use std::cell::Cell;
use std::f32::consts::PI;

use crate::Canvas;

/// Line ink (`Mc`).
pub const INK: &str = "#170B08";
/// Hatching ink (`Cr`).
pub const HATCH: &str = "rgba(77,20,10,0.78)";

thread_local! {
    /// `AW`: the current zoom, so line widths stay the same on screen.
    static AW: Cell<f32> = const { Cell::new(1.0) };
}

/// `jy(z)`.
pub fn set_zoom(z: f32) {
    AW.with(|a| a.set(z.max(0.2)));
}

/// `nE(w)`.
fn px(w: f32) -> f32 {
    w / AW.with(Cell::get)
}

pub type Pt = [f32; 2];

/// `Xr(seed)`: the JS seeded random (mulberry-style on 32-bit ints).
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: f64) -> Rng {
        let v = (seed * 9973.0 + 12345.0).floor();
        Rng(v.rem_euclid(4294967296.0) as u32)
    }
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(1831565813);
        let mut n = self.0;
        n = (n ^ (n >> 15)).wrapping_mul(n | 1);
        n ^= n.wrapping_add((n ^ (n >> 7)).wrapping_mul(n | 61));
        ((n ^ (n >> 14)) as f64 / 4294967296.0) as f32
    }
}

/// `ope(name)`: FNV-1a of a name, 0..1.
pub fn name_hash(s: &str) -> f32 {
    let mut t: u32 = 2166136261;
    for u in s.encode_utf16() {
        t = (t ^ u as u32).wrapping_mul(16777619);
    }
    (t as f64 / 4294967296.0) as f32
}

/// `kM(seed, n)`: smooth 1-D noise over 0..1 with `n` segments, −1..1.
pub struct Noise {
    v: Vec<f32>,
    n: usize,
}

impl Noise {
    pub fn new(seed: f64, n: usize) -> Noise {
        let mut r = Rng::new(seed);
        Noise { v: (0..=n).map(|_| r.next() * 2.0 - 1.0).collect(), n }
    }
    pub fn at(&self, x: f32) -> f32 {
        let a = x.clamp(0.0, 0.9999) * self.n as f32;
        let r = a.floor();
        let o = a - r;
        let l = o * o * (3.0 - o * 2.0);
        let i = r as usize;
        self.v[i] * (1.0 - l) + self.v[i + 1] * l
    }
}

/// `_W(pts, closed, n)`: Catmull-Rom resampling, `n` points per segment.
pub fn smooth(e: &[Pt], closed: bool, n: usize) -> Vec<Pt> {
    let s = e.len();
    if s < 3 {
        return e.to_vec();
    }
    let at = |o: isize| -> Pt {
        if closed {
            e[((o + s as isize) % s as isize) as usize]
        } else {
            e[o.clamp(0, s as isize - 1) as usize]
        }
    };
    let segs = if closed { s } else { s - 1 };
    let mut out = Vec::with_capacity(segs * n + 1);
    for o in 0..segs as isize {
        let (l, c, h, u) = (at(o - 1), at(o), at(o + 1), at(o + 2));
        for f in 0..n {
            let p = f as f32 / n as f32;
            let m = p * p;
            let g = m * p;
            let k = |i: usize| {
                (c[i] * 2.0 + (-l[i] + h[i]) * p + (l[i] * 2.0 - c[i] * 5.0 + h[i] * 4.0 - u[i]) * m + (-l[i] + c[i] * 3.0 - h[i] * 3.0 + u[i]) * g)
                    * 0.5
            };
            out.push([k(0), k(1)]);
        }
    }
    if !closed {
        out.push(e[s - 1]);
    }
    out
}

/// `lpe(pts, seed, amount)`: wobble an outline.
fn jitter(e: Vec<Pt>, seed: f64, n: f32) -> Vec<Pt> {
    if n <= 0.0 {
        return e;
    }
    let s = Noise::new(seed + 0.31, 9);
    let i = Noise::new(seed + 0.77, 9);
    let len = e.len() as f32;
    e.iter().enumerate().map(|(r, a)| [a[0] + s.at(r as f32 / len) * n, a[1] + i.at(r as f32 / len) * n]).collect()
}

/// Options of a stroke (`xt`) or shape (`Ze`).
#[derive(Clone, Copy)]
pub struct St<'a> {
    pub w: f32,
    pub seed: f64,
    pub color: Option<&'a str>,
    pub pressure: Option<f32>,
    pub taper: Option<bool>,
    pub closed: bool,
    pub edge: f32,
}

/// Stroke of width `w`, seed `seed`.
pub fn st(w: f32, seed: f64) -> St<'static> {
    St { w, seed, color: None, pressure: None, taper: None, closed: false, edge: 1.2 }
}

impl<'a> St<'a> {
    pub fn color<'b>(self, c: &'b str) -> St<'b>
    where
        'a: 'b,
    {
        St { color: Some(c), ..self }
    }
    pub fn flat(self) -> Self {
        St { taper: Some(false), ..self }
    }
    pub fn closed(self) -> Self {
        St { closed: true, ..self }
    }
    pub fn pressure(self, p: f32) -> Self {
        St { pressure: Some(p), ..self }
    }
}

fn poly(c: &mut Canvas, t: &[Pt]) {
    c.move_to(t[0][0], t[0][1]);
    for p in &t[1..] {
        c.line_to(p[0], p[1]);
    }
    c.close_path();
}

/// `xt(e, pts, opts)`: a tapered, pressure-varying brush stroke.
pub fn stroke(c: &mut Canvas, t: &[Pt], o: St) {
    let s = o.closed;
    let i = if t.len() > 2 { smooth(t, s, 6) } else { t.to_vec() };
    if i.len() < 2 {
        return;
    }
    let r = px(o.w);
    let nz = Noise::new(o.seed + 0.13, 5);
    let l = o.pressure.unwrap_or(0.45);
    let taper = o.taper.unwrap_or(!s);
    let h = i.len();
    let mut u = Vec::with_capacity(h);
    let mut f = Vec::with_capacity(h);
    for p in 0..h {
        let m = i[if s { (p + h - 1) % h } else { p.saturating_sub(1) }];
        let g = i[if s { (p + 1) % h } else { (p + 1).min(h - 1) }];
        let (mut w, mut y) = (g[0] - m[0], g[1] - m[1]);
        let b = {
            let b = w.hypot(y);
            if b == 0.0 { 1.0 } else { b }
        };
        w /= b;
        y /= b;
        let v = p as f32 / (h - 1) as f32;
        let mut x = 1.0 + nz.at(v) * l;
        if taper {
            x *= (PI * v.clamp(0.0, 1.0)).sin().max(0.0).powf(0.55) * 0.92 + 0.08;
        }
        let k = r * x.max(0.12) / 2.0;
        u.push([i[p][0] - y * k, i[p][1] + w * k]);
        f.push([i[p][0] + y * k, i[p][1] - w * k]);
    }
    c.set_fill_style(o.color.unwrap_or(INK));
    c.begin_path();
    f.reverse();
    if s {
        poly(c, &u);
        poly(c, &f);
        c.fill_even_odd();
    } else {
        let mut all = u;
        all.extend(f);
        poly(c, &all);
        c.fill();
    }
}

/// `Ze(e, pts, fill, opts)`: a wobbly filled shape with an inked outline. Returns
/// the filled outline (the JS `Path2D`) for clipping.
pub fn shape(c: &mut Canvas, t: &[Pt], fill: Option<&str>, o: St) -> Vec<Pt> {
    let a = jitter(smooth(t, true, 6), o.seed, px(o.edge));
    if let Some(f) = fill {
        c.set_fill_style(f);
        c.begin_path();
        poly(c, &a);
        c.fill();
    }
    if o.w > 0.0 {
        stroke(c, t, St { closed: true, taper: Some(false), pressure: Some(o.pressure.unwrap_or(0.55)), ..o });
    }
    a
}

/// Shorthand: `Ze` with a fill colour.
pub fn ze(c: &mut Canvas, t: &[Pt], fill: &str, o: St) -> Vec<Pt> {
    shape(c, t, Some(fill), o)
}

fn clip_to(c: &mut Canvas, path: &[Pt]) {
    c.begin_path();
    poly(c, path);
    c.clip();
}

fn bbox(p: &[Pt]) -> (f32, f32, f32, f32) {
    let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for q in p {
        b.0 = b.0.min(q[0]);
        b.1 = b.1.min(q[1]);
        b.2 = b.2.max(q[0]);
        b.3 = b.3.max(q[1]);
    }
    b
}

/// Clip a convex polygon to an axis-aligned box (Sutherland-Hodgman).
fn clip_poly(mut p: Vec<Pt>, b: (f32, f32, f32, f32)) -> Vec<Pt> {
    let edges: [(usize, f32, bool); 4] = [(0, b.0, true), (0, b.2, false), (1, b.1, true), (1, b.3, false)];
    for (ax, v, lo) in edges {
        if p.is_empty() {
            break;
        }
        let inside = |q: &Pt| if lo { q[ax] >= v } else { q[ax] <= v };
        let mut out = Vec::with_capacity(p.len() + 2);
        for k in 0..p.len() {
            let a = p[k];
            let bq = p[(k + 1) % p.len()];
            let (ia, ib) = (inside(&a), inside(&bq));
            if ia {
                out.push(a);
            }
            if ia != ib {
                let f = (v - a[ax]) / (bq[ax] - a[ax]);
                out.push([a[0] + (bq[0] - a[0]) * f, a[1] + (bq[1] - a[1]) * f]);
            }
        }
        p = out;
    }
    p
}

/// `wn(e, path, color, x0, y0, x1, y1)`: fill the half of `path` on the left of
/// the line (x0,y0)→(x1,y1) (a flat shadow side).
#[allow(clippy::too_many_arguments)]
pub fn shadow(c: &mut Canvas, path: &[Pt], color: &str, s: f32, i: f32, a: f32, r: f32) {
    let o = 4000.0;
    let l = a - s;
    let cc = r - i;
    let h = {
        let h = l.hypot(cc);
        if h == 0.0 { 1.0 } else { h }
    };
    let u = -cc / h;
    let f = l / h;
    let quad = vec![
        [s - l / h * o, i - cc / h * o],
        [a + l / h * o, r + cc / h * o],
        [a + l / h * o + u * o, r + cc / h * o + f * o],
        [s - l / h * o + u * o, i - cc / h * o + f * o],
    ];
    // Same pixels as the JS (clip ∩ quad); the quad is first cut to the shape's box.
    let (x0, y0, x1, y1) = bbox(path);
    let q = clip_poly(quad, (x0 - 2.0, y0 - 2.0, x1 + 2.0, y1 + 2.0));
    if q.len() < 3 {
        return;
    }
    c.save();
    clip_to(c, path);
    c.set_fill_style(color);
    c.begin_path();
    poly(c, &q);
    c.fill();
    c.restore();
}

/// Options of `Hr` hatching.
#[derive(Clone, Copy)]
pub struct Hatch<'a> {
    pub len: f32,
    pub angle: f32,
    pub spread: f32,
    pub w: f32,
    pub color: &'a str,
    pub seed: f64,
}

pub fn hatch_opts(seed: f64) -> Hatch<'static> {
    Hatch { len: 14.0, angle: -1.1, spread: 0.6, w: 1.8, color: HATCH, seed }
}

/// `Hr(e, clip, x, y, w, h, count, opts)`: short random hatching strokes.
#[allow(clippy::too_many_arguments)]
pub fn hatch(c: &mut Canvas, clip: Option<&[Pt]>, n: f32, s: f32, i: f32, a: f32, r: usize, o: Hatch) {
    let mut l = Rng::new(o.seed);
    c.save();
    if let Some(p) = clip {
        clip_to(c, p);
    }
    for h in 0..r {
        let u = n + l.next() * i;
        let f = s + l.next() * a;
        let p = o.angle + (l.next() - 0.5) * o.spread;
        let m = o.len * (0.6 + l.next() * 0.7);
        stroke(
            c,
            &[[u, f], [u + p.cos() * m * 0.5, f + p.sin() * m * 0.5 + 0.5], [u + p.cos() * m, f + p.sin() * m]],
            St { w: o.w, color: Some(o.color), seed: h as f64 + o.seed, pressure: Some(0.2), taper: None, closed: false, edge: 1.2 },
        );
    }
    c.restore();
}

/// `EW(e, clip, x, y, w, h, count, {r, color, seed})`: stipple dots.
#[allow(clippy::too_many_arguments)]
pub fn stipple(c: &mut Canvas, clip: &[Pt], n: f32, s: f32, i: f32, a: f32, r: usize, rad: f32, color: &str, seed: f64) {
    let mut l = Rng::new(seed);
    c.save();
    clip_to(c, clip);
    c.set_fill_style(color);
    for _ in 0..r {
        let x = n + l.next() * i;
        let y = s + l.next() * a;
        let rr = px(rad) * (0.6 + l.next() * 0.6);
        c.begin_path();
        c.arc(x, y, rr, 0.0, PI * 2.0, false);
        c.fill();
    }
    c.restore();
}

/// `Tr(e, x, y, size, t)`: a twinkling four-point sparkle.
pub fn sparkle(c: &mut Canvas, t: f32, n: f32, s: f32, i: f32) {
    let a = s * (0.75 + (i * 5.0).sin() * 0.25);
    c.set_fill_style("#FFF8E0");
    c.begin_path();
    c.move_to(t, n - a);
    c.quadratic_curve_to(t, n, t + a * 0.3, n);
    c.quadratic_curve_to(t, n, t, n + a);
    c.quadratic_curve_to(t, n, t - a * 0.3, n);
    c.quadratic_curve_to(t, n, t, n - a);
    c.move_to(t - a * 0.7, n);
    c.quadratic_curve_to(t, n, t, n - a * 0.22);
    c.quadratic_curve_to(t, n, t + a * 0.7, n);
    c.quadratic_curve_to(t, n, t, n + a * 0.22);
    c.close_path();
    c.fill();
}

/// `us(x, y, rx, ry, n, rot)`: an ellipse as `n` points.
pub fn oval(e: f32, t: f32, n: f32, s: f32, i: usize, a: f32) -> Vec<Pt> {
    let (o, l) = (a.cos(), a.sin());
    (0..i)
        .map(|c| {
            let h = c as f32 / i as f32 * PI * 2.0;
            let (u, f) = (h.cos() * n, h.sin() * s);
            [e + u * o - f * l, t + u * l + f * o]
        })
        .collect()
}

/// `us` without rotation.
pub fn ov(e: f32, t: f32, n: f32, s: f32, i: usize) -> Vec<Pt> {
    oval(e, t, n, s, i, 0.0)
}

/// `zn(x, y, w, h, cut)`: a rectangle with cut corners.
pub fn boxy(e: f32, t: f32, n: f32, s: f32, i: f32) -> Vec<Pt> {
    let a = n * i;
    let r = s * i;
    vec![[e + a, t], [e + n - a, t], [e + n, t + r], [e + n, t + s - r], [e + n - a, t + s], [e + a, t + s], [e, t + s - r], [e, t + r]]
}

/// `W1(pts, width, end)`: a limb outline around a polyline, narrowing to `end`.
pub fn limb(e: &[Pt], t: f32, n: f32) -> Vec<Pt> {
    let mut s = vec![];
    let mut i = vec![];
    let len = e.len();
    for a in 0..len {
        let r = e[a.saturating_sub(1)];
        let o = e[(a + 1).min(len - 1)];
        let (mut l, mut cc) = (o[0] - r[0], o[1] - r[1]);
        let h = {
            let h = l.hypot(cc);
            if h == 0.0 { 1.0 } else { h }
        };
        l /= h;
        cc /= h;
        let u = t * (1.0 - (1.0 - n) * a as f32 / (len.max(2) - 1) as f32) / 2.0;
        s.push([e[a][0] - cc * u, e[a][1] + l * u]);
        i.push([e[a][0] + cc * u, e[a][1] - l * u]);
    }
    i.reverse();
    s.extend(i);
    s
}
