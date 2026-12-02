//! Flat ink places of the stickman scene (`Gde`, `uhe` + the twelve set painters,
//! `sW` night sky, `fhe` weather, `phe` whip lines), from 87890–89326.

use std::f32::consts::PI;

use super::super::kit;
use super::figure::{Look, P};
use crate::canvas::{linear_gradient, radial_gradient};
use crate::{Canvas, H, W};

/// `qe`: the floor line of the sets.
const QE: f32 = 1440.0;
/// `qde`: indoor places.
pub const INDOOR: [&str; 6] = ["bedroom", "kitchen", "office", "classroom", "hospital", "store"];
/// `H8`: places with passers-by.
pub const OUTDOOR_CROWD: [&str; 3] = ["street", "city", "park"];
/// `GA`.
pub const PLACES: [&str; 12] = ["bedroom", "kitchen", "office", "classroom", "hospital", "store", "street", "city", "door", "forest", "park", "camp"];
/// `KA`: knock times.
const KNOCKS: [f32; 3] = [0.25, 0.5, 0.75];
/// `l3` (= `qA`): when the storm's lightning strikes.
const STORM_AT: f32 = 0.35;

/// `nh(a, b)`.
fn nh(a: f32, b: f32) -> f32 {
    kit::hash_signed(a, b)
}
/// `Ln(a, b)`.
fn ln(a: f32, b: f32) -> f32 {
    (nh(a, b) + 1.0) / 2.0
}

fn rgb(h: &str) -> [f32; 3] {
    let (r, g, b) = kit::parse_hex(h).unwrap_or((0, 0, 0));
    [r as f32, g as f32, b as f32]
}

/// `Li(a, b, f)`: hex mix.
pub fn li(a: &str, b: &str, f: f32) -> String {
    let (s, i) = (rgb(a), rgb(b));
    let c: Vec<String> = (0..3).map(|k| format!("{:02x}", kit::js_round(s[k] + (i[k] - s[k]) * f).clamp(0.0, 255.0) as u8)).collect();
    format!("#{}", c.join(""))
}

/// `Gde(L, night)`: colours of the places.
#[derive(Clone, Debug)]
pub struct SetPal {
    pub line: String,
    pub wall: String,
    pub floor: String,
    pub fill: String,
    pub fill2: String,
    pub leaf: String,
    #[allow(dead_code)]
    pub glow: String,
    pub win: String,
    pub face: String,
    pub hi: String,
    pub lw: f32,
    pub light: bool,
    pub dusk: bool,
    pub night: bool,
}

pub fn set_palette(e: &Look, t: bool) -> SetPal {
    let n = (e.lw * 0.5).max(4.0);
    if e.dusk {
        return SetPal {
            line: "#1A1020".into(),
            wall: if t { "#22142C" } else { "#3A2340" }.into(),
            floor: "#1C1022".into(),
            fill: if t { "#1C1124" } else { "#2B1733" }.into(),
            fill2: "#4A2A50".into(),
            leaf: "#231229".into(),
            glow: "#FFC27A".into(),
            win: if t { "#141433" } else { "#F08A5D" }.into(),
            face: "#4A2A50".into(),
            hi: e.hi.clone(),
            lw: n,
            light: false,
            dusk: true,
            night: t,
        };
    }
    let s = |i: String| if t { li(&i, "#141A33", if e.light { 0.5 } else { 0.3 }) } else { i };
    SetPal {
        line: li(e.bg, e.ink, if e.light { 0.48 } else { 0.36 }),
        wall: s(if e.light { li(e.bg, "#C9B48E", 0.3) } else { li(e.bg, e.ink, 0.07) }),
        floor: s(if e.light { li(e.bg, "#8C7A5E", 0.26) } else { li(e.bg, e.ink, 0.035) }),
        fill: s(if e.light { li(e.bg, e.ink, 0.09) } else { li(e.bg, e.ink, 0.13) }),
        fill2: s(li(e.bg, &e.hi, if e.light { 0.32 } else { 0.38 })),
        leaf: s(if e.light { li(e.bg, "#6E9A5B", 0.45) } else { li(e.bg, "#4F7A45", 0.45) }),
        glow: "#FFD27A".into(),
        win: if t { "#1B2445" } else if e.light { "#CFE4EE" } else { "#22304A" }.into(),
        face: if e.light { e.bg.to_string() } else { li(e.bg, e.ink, 0.2) },
        hi: e.hi.clone(),
        lw: n,
        light: e.light,
        dusk: false,
        night: t,
    }
}

/// The set painter context (`{ctx, p, t, boil, pan, local, knock}`).
pub struct Set<'a> {
    pub p: &'a SetPal,
    pub t: f32,
    pub boil: f32,
    pub pan: f32,
    pub local: f32,
    pub knock: bool,
}

const fn pt(x: f32, y: f32) -> P {
    P { x, y }
}

impl Set<'_> {
    /// `bn`: boiling line in the set ink.
    fn bn(&self, c: &mut Canvas, pts: &[P], seed: f32, amp: f32) {
        c.begin_path();
        c.move_to(pts[0].x, pts[0].y);
        for a in 1..pts.len() {
            let (r, o) = (pts[a - 1], pts[a]);
            let l = (o.x - r.x).hypot(o.y - r.y);
            let l = if l == 0.0 { 1.0 } else { l };
            let k = nh(seed + a as f32 * 7.1, self.boil) * amp;
            c.quadratic_curve_to((r.x + o.x) / 2.0 - (o.y - r.y) / l * k, (r.y + o.y) / 2.0 + (o.x - r.x) / l * k, o.x, o.y);
        }
        c.stroke();
    }
    /// `Rn`: set pen.
    fn rn(&self, c: &mut Canvas, k: f32) {
        c.set_stroke_style(self.p.line.as_str());
        c.set_line_width(self.p.lw * k);
        c.set_line_cap("round");
        c.set_line_join("round");
    }
    /// `Gn`: filled, inked box.
    #[allow(clippy::too_many_arguments)]
    fn gn(&self, c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, fill: &str, seed: f32, r: f32) {
        c.set_fill_style(fill);
        if r > 0.0 {
            kit::round_rect_path(c, x, y, w, h, r);
            c.fill();
        } else {
            c.fill_rect(x, y, w, h);
        }
        self.rn(c, 1.0);
        if r > 0.0 {
            kit::round_rect_path(c, x, y, w, h, r);
            c.stroke();
        } else {
            self.bn(c, &[pt(x, y), pt(x + w, y), pt(x + w, y + h), pt(x, y + h), pt(x, y - 0.5)], seed, 1.4);
        }
    }
    /// `Ch`: circle.
    fn ch(&self, c: &mut Canvas, x: f32, y: f32, r: f32, fill: Option<&str>, stroke: bool) {
        c.begin_path();
        c.arc(x, y, r, 0.0, PI * 2.0, false);
        if let Some(f) = fill {
            c.set_fill_style(f);
            c.fill();
        }
        if stroke {
            self.rn(c, 1.0);
            c.stroke();
        }
    }
    /// `dr`: parallax layer.
    fn dr(&self, c: &mut Canvas, k: f32, f: impl FnOnce(&mut Canvas)) {
        c.save();
        c.translate(self.pan * k, 0.0);
        f(c);
        c.restore();
    }
    /// `rf`: warm light glow.
    fn rf(&self, c: &mut Canvas, x: f32, y: f32, r: f32, a: f32) {
        let s0 = format!("rgba(255,210,122,{})", kit::js_num(a));
        let g = radial_gradient(x, y, 0.0, x, y, r, &[(0.0, &s0), (1.0, "rgba(255,210,122,0)")]);
        c.save();
        if !self.p.light {
            c.set_composite("lighter");
        }
        c.set_fill_style(g);
        c.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
        c.restore();
    }
    /// `e0`: room wall and floorboards.
    fn room(&self, c: &mut Canvas) {
        c.save();
        c.set_global_alpha(c.global_alpha() * 0.92);
        c.set_fill_style(self.p.wall.as_str());
        c.fill_rect(-W, -H, W * 3.0, QE + H);
        c.set_fill_style(self.p.floor.as_str());
        c.fill_rect(-W, QE, W * 3.0, H * 2.0);
        c.restore();
        self.rn(c, 0.8);
        self.bn(c, &[pt(-W, QE - 34.0), pt(W * 2.0, QE - 34.0)], 900.0, 1.0);
        for s in 0..6 {
            let i = QE + 70.0 + (s * s) as f32 * 22.0;
            self.bn(c, &[pt(-W, i), pt(W * 2.0, i)], 901.0 + s as f32, 0.6);
        }
    }
    /// `bw`: a window with curtains and a view.
    #[allow(clippy::too_many_arguments)]
    fn window(&self, c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, seed: f32, view: &str) {
        let (l, t) = (self.p, self.t);
        c.save();
        c.begin_path();
        c.rect(x, y, w, h);
        c.clip();
        if l.dusk && !l.night {
            c.set_fill_style(linear_gradient(0.0, y, 0.0, y + h, &[(0.0, "#7A3A68"), (1.0, "#F59A62")]));
        } else {
            c.set_fill_style(l.win.as_str());
        }
        c.fill_rect(x, y, w, h);
        if l.night {
            for k in 0..12 {
                let kf = k as f32;
                c.set_fill_style(format!("rgba(255,250,230,{})", 0.4 + (t * 1.5 + kf).sin().abs() * 0.5));
                c.fill_rect(x + ln(seed + kf, 1.0) * w, y + ln(seed + kf, 2.0) * h * 0.6, 3.0, 3.0);
            }
            c.set_fill_style("#F4F0D8");
            c.begin_path();
            c.arc(x + w * 0.72, y + h * 0.28, w.min(h) * 0.11, 0.0, PI * 2.0, false);
            c.fill();
        } else if !l.dusk {
            let cx = x - 120.0 + (t * 18.0 + seed * 37.0) % (w + 240.0);
            c.set_fill_style("rgba(255,255,255,0.85)");
            for (u, f, r) in [(0.0, 0.0, 34.0), (36.0, -14.0, 30.0), (70.0, 0.0, 28.0)] {
                c.begin_path();
                c.arc(cx + u, y + h * 0.32 + f, r, 0.0, PI * 2.0, false);
                c.fill();
            }
        }
        if view == "city" {
            for k in 0..9 {
                let kf = k as f32;
                let u = w / 7.0;
                let f = h * (0.25 + ln(seed + kf, 3.0) * 0.45);
                let px = x + (kf - 1.0) * u * 0.95;
                c.set_fill_style(if l.dusk { "#2B1733" } else if l.night { "#0F1426" } else { "rgba(120,130,150,0.45)" });
                c.fill_rect(px, y + h - f, u * 0.85, f);
                if l.night || l.dusk {
                    for m in 0..6 {
                        let mf = m as f32;
                        if (t * 0.7 + kf * 3.0 + mf * 1.7).sin() >= 0.2 {
                            c.set_fill_style("rgba(255,210,122,0.8)");
                            c.fill_rect(px + 8.0 + (m % 2) as f32 * u * 0.4, y + h - f + 14.0 + (m / 2) as f32 * 26.0, 8.0, 10.0);
                        }
                    }
                }
            }
        } else if view == "trees" {
            c.set_fill_style(l.leaf.as_str());
            for k in 0..5 {
                let kf = k as f32;
                c.begin_path();
                c.arc(x + (kf + 0.3) * (w / 4.0), y + h + 10.0 + (t * 0.8 + kf).sin() * 3.0, w * 0.17, 0.0, PI * 2.0, false);
                c.fill();
            }
        }
        c.restore();
        self.rn(c, 1.0);
        self.bn(c, &[pt(x, y), pt(x + w, y), pt(x + w, y + h), pt(x, y + h), pt(x, y - 0.5)], seed, 1.4);
        self.bn(c, &[pt(x + w / 2.0, y), pt(x + w / 2.0, y + h)], seed + 1.0, 0.8);
        self.bn(c, &[pt(x, y + h * 0.45), pt(x + w, y + h * 0.45)], seed + 2.0, 0.8);
        self.bn(c, &[pt(x - 20.0, y + h + 10.0), pt(x + w + 20.0, y + h + 10.0)], seed + 3.0, 1.0);
        for k in [0.0f32, 1.0] {
            let u = if k > 0.0 { x + w + 16.0 } else { x - 16.0 };
            let f = if k > 0.0 { -1.0 } else { 1.0 };
            let sway = (t * 1.1 + k * 2.0).sin() * 9.0;
            c.set_fill_style(l.fill2.as_str());
            c.begin_path();
            c.move_to(u, y - 24.0);
            c.line_to(u + f * w * 0.26, y - 24.0);
            c.quadratic_curve_to(u + f * (w * 0.1 + sway), y + h * 0.5, u + f * (w * 0.16 + sway * 1.6), y + h + 26.0);
            c.line_to(u, y + h + 26.0);
            c.close_path();
            c.fill();
            self.rn(c, 0.8);
            c.stroke();
        }
        self.rn(c, 1.2);
        self.bn(c, &[pt(x - 50.0, y - 24.0), pt(x + w + 50.0, y - 24.0)], seed + 4.0, 0.6);
    }
    /// `Z_`: wall clock.
    fn clock(&self, c: &mut Canvas, x: f32, y: f32, r: f32) {
        self.ch(c, x, y, r, Some(&self.p.face.clone()), true);
        self.rn(c, 0.9);
        let i = self.t * 1.4;
        self.bn(c, &[pt(x, y), pt(x + i.sin() * r * 0.78, y - i.cos() * r * 0.78)], 910.0, 0.0);
        self.bn(c, &[pt(x, y), pt(x + (i / 12.0 + 2.0).sin() * r * 0.5, y - (i / 12.0 + 2.0).cos() * r * 0.5)], 911.0, 0.0);
        for a in 0..4 {
            let q = a as f32 * PI / 2.0;
            self.bn(c, &[pt(x + q.sin() * r * 0.82, y - q.cos() * r * 0.82), pt(x + q.sin() * r * 0.92, y - q.cos() * r * 0.92)], 912.0 + a as f32, 0.0);
        }
    }
    /// `Kde`: framed mountain picture.
    fn picture(&self, c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, seed: f32) {
        self.gn(c, x, y, w, h, &self.p.face.clone(), seed, 0.0);
        self.rn(c, 0.8);
        self.bn(
            c,
            &[pt(x + w * 0.12, y + h * 0.8), pt(x + w * 0.4, y + h * 0.35), pt(x + w * 0.6, y + h * 0.62), pt(x + w * 0.72, y + h * 0.48), pt(x + w * 0.88, y + h * 0.8)],
            seed + 1.0,
            1.0,
        );
        self.ch(c, x + w * 0.74, y + h * 0.26, w * 0.07, Some(&self.p.fill2.clone()), false);
    }
    /// `Yde`: potted plant.
    fn plant(&self, c: &mut Canvas, x: f32, y: f32, s: f32) {
        self.gn(c, x - s * 46.0, y - s * 90.0, s * 92.0, s * 90.0, &self.p.fill2.clone(), 920.0, s * 10.0);
        for o in 0..7 {
            let of = o as f32;
            let l = -PI / 2.0 + (of - 3.0) * 0.32 + (self.t * 1.3 + of).sin() * 0.05;
            let len = (110.0 + ln(of, 9.0) * 40.0) * s;
            let h = pt(x + l.cos() * len, y - s * 90.0 + l.sin() * len);
            c.set_fill_style(self.p.leaf.as_str());
            c.begin_path();
            c.ellipse((x + h.x) / 2.0, (y - s * 90.0 + h.y) / 2.0, len * 0.5, s * 15.0, l, 0.0, PI * 2.0, false);
            c.fill();
            self.rn(c, 0.7);
            c.stroke();
        }
    }
    /// `eW`: street lamp.
    fn lamp(&self, c: &mut Canvas, x: f32, y: f32) {
        let (p, i) = (self.p, self.t);
        self.rn(c, 1.3);
        self.bn(c, &[pt(x, QE), pt(x, y), pt(x - 70.0, y)], 930.0, 1.0);
        self.gn(c, x - 110.0, y, 80.0, 34.0, &p.fill.clone(), 931.0, 8.0);
        if p.night || p.dusk {
            let a = 0.55 + (i * 23.0).sin() * 0.1 * if (i * 0.7).sin() > 0.85 { 1.0 } else { 0.0 };
            self.rf(c, x - 70.0, y + 40.0, 260.0, a);
            c.set_fill_style(format!("rgba(255,210,122,{})", if p.light { 0.16 } else { 0.1 }));
            c.begin_path();
            c.move_to(x - 105.0, y + 34.0);
            c.line_to(x - 260.0, QE);
            c.line_to(x + 120.0, QE);
            c.line_to(x - 35.0, y + 34.0);
            c.fill();
        }
    }
    /// `Xde`: a car.
    #[allow(clippy::too_many_arguments)]
    fn car(&self, c: &mut Canvas, x: f32, y: f32, s: f32, dir: f32, color: &str, seed: f32) {
        let p = self.p;
        c.save();
        c.translate(x, y);
        c.scale(dir * s, s);
        let h = -74.0;
        self.gn(c, -140.0, h, 280.0, 52.0, color, seed, 18.0);
        c.set_fill_style(color);
        c.begin_path();
        c.move_to(-80.0, h);
        c.line_to(-50.0, h - 48.0);
        c.line_to(52.0, h - 48.0);
        c.line_to(92.0, h);
        c.close_path();
        c.fill();
        self.rn(c, 1.0);
        c.stroke();
        c.set_fill_style(p.win.as_str());
        c.fill_rect(-42.0, h - 38.0, 40.0, 32.0);
        c.fill_rect(8.0, h - 38.0, 46.0, 32.0);
        for u in [-82.0f32, 82.0] {
            self.ch(c, u, -20.0, 26.0, Some(&p.line.clone()), false);
            self.rn(c, 0.6);
            c.set_stroke_style(p.face.as_str());
            let f = (self.t * 14.0 * dir) % (PI * 2.0);
            self.bn(c, &[pt(u + f.cos() * 16.0, -20.0 + f.sin() * 16.0), pt(u - f.cos() * 16.0, -20.0 - f.sin() * 16.0)], seed + 3.0, 0.0);
        }
        if p.night || p.dusk {
            self.rf(c, 140.0, h + 22.0, 120.0, 0.6);
        }
        c.restore();
    }
    /// `tW`: passing traffic.
    fn traffic(&self, c: &mut Canvas, y: f32, s: f32, off: f32) {
        for r in 0..2 {
            let rf = r as f32;
            let o = 7.0 + rf * 2.3;
            let l = ((self.t + off + rf * 3.7) % o) / o;
            let cw = W + 700.0;
            let dir = if r == 1 { -1.0 } else { 1.0 };
            let x = if dir > 0.0 { -350.0 + l * cw * 1.6 } else { W + 350.0 - l * cw * 1.6 };
            if x >= -400.0 && x <= W + 400.0 {
                let col = if r == 1 { self.p.fill2.clone() } else { self.p.fill.clone() };
                self.car(c, x, y, s, dir, &col, 940.0 + rf * 10.0);
            }
        }
    }
    /// `J_`: birds.
    fn birds(&self, c: &mut Canvas, off: f32, y: f32) {
        let a = ((self.t + off) % 11.0) / 11.0;
        self.rn(c, 0.6);
        for r in 0..3 {
            let rf = r as f32;
            let o = -100.0 + a * (W + 300.0) - rf * 70.0;
            let l = y - rf * 26.0 + (self.t * 2.0 + rf).sin() * 10.0;
            let flap = (self.t * 12.0 + rf * 1.3).sin() * 12.0;
            self.bn(c, &[pt(o - 22.0, l - flap), pt(o, l + 6.0), pt(o + 22.0, l - flap)], 950.0 + rf, 0.0);
        }
    }
    /// `Z4`: pine tree.
    #[allow(clippy::too_many_arguments)]
    fn pine(&self, c: &mut Canvas, x: f32, y: f32, s: f32, color: &str, seed: f32, ink: bool) {
        let sway = (self.t * 0.9 + seed).sin() * s * 0.02;
        c.set_fill_style(color);
        for h in 0..3 {
            let hf = h as f32;
            let u = y - s + hf * s * 0.24;
            let f = s * (0.22 + hf * 0.1);
            c.begin_path();
            c.move_to(x + sway * (1.0 - hf * 0.3), u);
            c.line_to(x + f, u + s * 0.42);
            c.line_to(x - f, u + s * 0.42);
            c.close_path();
            c.fill();
            if ink {
                self.rn(c, 0.8);
                c.stroke();
            }
        }
        c.set_fill_style(color);
        c.fill_rect(x - s * 0.035, y - s * 0.12, s * 0.07, s * 0.12);
    }
    /// `Qde`: round tree.
    fn tree(&self, c: &mut Canvas, x: f32, y: f32, s: f32, seed: f32) {
        let p = self.p;
        self.rn(c, 1.4);
        c.set_fill_style(p.fill.as_str());
        c.begin_path();
        c.move_to(x - s * 0.05, y);
        c.line_to(x - s * 0.03, y - s * 0.55);
        c.line_to(x + s * 0.03, y - s * 0.55);
        c.line_to(x + s * 0.06, y);
        c.fill();
        c.stroke();
        let l = (self.t * 0.8 + seed).sin() * s * 0.015;
        for (dx, dy, r) in [(-0.18, -0.62, 0.2), (0.17, -0.64, 0.21), (0.0, -0.82, 0.24), (-0.05, -0.6, 0.18)] {
            self.ch(c, x + dx * s + l, y + dy * s, r * s, Some(&p.leaf.clone()), true);
        }
    }
    /// `nW`: falling leaves.
    fn leaves(&self, c: &mut Canvas, n: usize, x0: f32, x1: f32, seed: f32) {
        for l in 0..n {
            let lf = l as f32;
            let cyc = 5.0 + ln(seed + lf, 1.0) * 3.0;
            let h = ((self.t + ln(seed + lf, 2.0) * cyc) % cyc) / cyc;
            let u = x0 + ln(seed + lf, 3.0) * (x1 - x0) + (self.t * 2.0 + lf).sin() * 40.0 + h * 60.0;
            let f = 700.0 + h * (QE - 700.0);
            c.save();
            c.translate(u, f);
            c.rotate(self.t * 3.0 + lf);
            c.set_fill_style(if l % 2 == 1 { self.p.leaf.as_str() } else { self.p.fill2.as_str() });
            c.begin_path();
            c.ellipse(0.0, 0.0, 14.0, 7.0, 0.0, 0.0, PI * 2.0, false);
            c.fill();
            c.restore();
        }
    }
    /// `Zde`: campfire.
    fn campfire(&self, c: &mut Canvas, x: f32, y: f32) {
        let (p, i) = (self.p, self.t);
        self.rf(c, x, y - 40.0, 380.0, if p.light && !p.night { 0.35 } else { 0.65 });
        self.rn(c, 1.4);
        self.bn(c, &[pt(x - 90.0, y - 6.0), pt(x + 80.0, y - 30.0)], 960.0, 0.5);
        self.bn(c, &[pt(x - 80.0, y - 30.0), pt(x + 90.0, y - 6.0)], 961.0, 0.5);
        for r in 0..3 {
            let rf = r as f32;
            let o = x + (rf - 1.0) * 34.0;
            let l = 120.0 + (i * 9.0 + rf * 2.0).sin() * 40.0 + nh(rf, self.boil) * 20.0;
            c.set_fill_style(if r == 1 { "#FFD24A" } else { p.hi.as_str() });
            c.begin_path();
            c.move_to(o - 30.0, y - 20.0);
            c.quadratic_curve_to(o - 34.0, y - 20.0 - l * 0.6, o + nh(rf + 5.0, self.boil) * 10.0, y - 20.0 - l);
            c.quadratic_curve_to(o + 34.0, y - 20.0 - l * 0.6, o + 30.0, y - 20.0);
            c.fill();
        }
        for r in 0..8 {
            let rf = r as f32;
            let o = (i * 0.7 + rf / 8.0) % 1.0;
            c.set_fill_style(format!("rgba(255,200,90,{})", 1.0 - o));
            c.fill_rect(x + (i * 3.0 + rf * 2.0).sin() * 30.0 * o + nh(rf, 3.0) * 20.0, y - 140.0 - o * 380.0, 5.0, 5.0);
        }
    }
    /// Road strip of the street and city sets.
    fn road(&self, c: &mut Canvas, seed: f32) {
        let n = self.p;
        c.set_fill_style(if n.dusk { "#1E1024".to_string() } else if n.light { li(&n.floor, "#000000", 0.1) } else { n.fill.clone() });
        c.fill_rect(-W, QE - 150.0, W * 3.0, 150.0);
        self.rn(c, 0.8);
        let mut s = -W;
        while s < W * 2.0 {
            self.bn(c, &[pt(s, QE - 78.0), pt(s + 80.0, QE - 78.0)], seed + s, 0.0);
            s += 160.0;
        }
    }

    // ───────────── the twelve places ─────────────

    fn bedroom(&self, c: &mut Canvas) {
        let (n, s) = (self.p, self.t);
        self.room(c);
        self.dr(c, 0.35, |c| {
            self.window(c, 640.0, 560.0, 280.0, 320.0, 1000.0, "trees");
            self.picture(c, 150.0, 620.0, 170.0, 130.0, 1010.0);
            self.clock(c, 470.0, 640.0, 50.0);
        });
        c.set_fill_style(n.fill2.as_str());
        c.begin_path();
        c.ellipse(560.0, QE + 60.0, 360.0, 46.0, 0.0, 0.0, PI * 2.0, false);
        c.fill();
        self.gn(c, 30.0, QE - 400.0, 60.0, 400.0, &n.fill, 1020.0, 14.0);
        self.gn(c, 60.0, QE - 210.0, 400.0, 150.0, &n.fill, 1021.0, 12.0);
        let i = (s * 1.2).sin() * 5.0;
        c.set_fill_style(n.fill2.as_str());
        c.begin_path();
        c.move_to(200.0, QE - 205.0);
        c.quadratic_curve_to(330.0, QE - 250.0 - i, 470.0, QE - 215.0);
        c.line_to(475.0, QE - 70.0);
        c.line_to(200.0, QE - 70.0);
        c.close_path();
        c.fill();
        self.rn(c, 1.0);
        c.stroke();
        self.gn(c, 95.0, QE - 262.0, 120.0, 62.0, &n.face, 1022.0, 26.0);
        self.rn(c, 1.0);
        self.bn(c, &[pt(80.0, QE - 60.0), pt(80.0, QE)], 1023.0, 0.0);
        self.bn(c, &[pt(440.0, QE - 60.0), pt(440.0, QE)], 1024.0, 0.0);
        self.gn(c, 900.0, QE - 200.0, 170.0, 200.0, &n.fill, 1025.0, 8.0);
        self.rn(c, 1.0);
        self.bn(c, &[pt(985.0, QE - 200.0), pt(985.0, QE - 300.0)], 1026.0, 0.0);
        c.set_fill_style(n.fill2.as_str());
        c.begin_path();
        c.move_to(935.0, QE - 300.0);
        c.line_to(1035.0, QE - 300.0);
        c.line_to(1010.0, QE - 380.0);
        c.line_to(960.0, QE - 380.0);
        c.close_path();
        c.fill();
        c.stroke();
        if n.night || n.dusk {
            self.rf(c, 985.0, QE - 320.0, 300.0, 0.55);
        }
    }

    fn kitchen(&self, c: &mut Canvas) {
        let (n, s) = (self.p, self.t);
        self.room(c);
        self.dr(c, 0.35, |c| {
            self.window(c, 330.0, 560.0, 250.0, 260.0, 1100.0, "trees");
            for i in 0..3 {
                self.gn(c, 700.0 + i as f32 * 130.0, 520.0, 126.0, 220.0, &n.fill, 1101.0 + i as f32, 6.0);
            }
            self.clock(c, 160.0, 620.0, 46.0);
        });
        self.gn(c, -20.0, QE - 680.0, 230.0, 680.0, &n.face, 1110.0, 18.0);
        self.rn(c, 1.0);
        self.bn(c, &[pt(-20.0, QE - 430.0), pt(210.0, QE - 430.0)], 1111.0, 0.6);
        self.bn(c, &[pt(180.0, QE - 620.0), pt(180.0, QE - 480.0)], 1112.0, 0.0);
        self.bn(c, &[pt(180.0, QE - 380.0), pt(180.0, QE - 240.0)], 1113.0, 0.0);
        self.gn(c, 40.0, QE - 600.0, 60.0, 70.0, &n.fill2, 1114.0, 4.0);
        self.gn(c, 730.0, QE - 300.0, 420.0, 300.0, &n.fill, 1120.0, 6.0);
        self.rn(c, 1.0);
        for i in 0..3 {
            let f = i as f32;
            self.bn(c, &[pt(760.0 + f * 130.0, QE - 260.0), pt(860.0 + f * 130.0, QE - 260.0)], 1121.0 + f, 0.0);
        }
        self.gn(c, 800.0, QE - 380.0, 160.0, 80.0, &n.fill2, 1125.0, 10.0);
        self.rn(c, 1.0);
        self.bn(c, &[pt(780.0, QE - 370.0), pt(980.0, QE - 370.0)], 1126.0, 0.0);
        for i in 0..4 {
            let f = i as f32;
            let a = (s * 0.5 + f / 4.0) % 1.0;
            c.save();
            c.set_global_alpha(c.global_alpha() * (1.0 - a) * 0.6);
            self.rn(c, 0.9);
            let r = 880.0 + (f - 1.5) * 26.0 + (s * 2.0 + f).sin() * 14.0;
            let o = QE - 400.0 - a * 230.0;
            self.bn(c, &[pt(r, o), pt(r + 14.0, o - 30.0), pt(r - 4.0, o - 60.0)], 1130.0 + f, 2.0);
            c.restore();
        }
    }

    fn office(&self, c: &mut Canvas) {
        let (n, s) = (self.p, self.t);
        self.room(c);
        self.dr(c, 0.45, |c| self.window(c, -60.0, 520.0, W + 120.0, 420.0, 1200.0, "city"));
        for i in 0..3 {
            let a = 120.0 + i as f32 * 380.0;
            self.gn(c, a, 430.0, 240.0, 22.0, &n.face, 1210.0 + i as f32, 8.0);
            if i != 2 || !((s * 0.9).sin() > 0.92) || !((s * 40.0).sin() > 0.0) {
                self.rf(c, a + 120.0, 470.0, 220.0, if n.light { 0.25 } else { 0.35 });
            }
        }
        self.plant(c, 110.0, QE, 1.1);
        self.gn(c, 900.0, QE - 260.0, 150.0, 260.0, &n.fill, 1220.0, 10.0);
        self.gn(c, 920.0, QE - 470.0, 110.0, 210.0, &n.win, 1221.0, 30.0);
        for i in 0..3 {
            let f = i as f32;
            let a = (s * 0.4 + f / 3.0) % 1.0;
            if (s * 0.8 + f).sin() >= 0.0 {
                self.ch(c, 975.0 + (s * 3.0 + f).sin() * 12.0, QE - 280.0 - a * 170.0, 9.0 + a * 4.0, None, true);
            }
        }
    }

    fn classroom(&self, c: &mut Canvas) {
        let n = self.p;
        self.room(c);
        self.dr(c, 0.3, |c| {
            c.set_fill_style(if n.dusk { "#1C2A22" } else if n.light { "#3E5E4C" } else { "#1E3328" });
            c.fill_rect(110.0, 520.0, 860.0, 420.0);
            self.rn(c, 1.6);
            self.bn(c, &[pt(110.0, 520.0), pt(970.0, 520.0), pt(970.0, 940.0), pt(110.0, 940.0), pt(110.0, 519.0)], 1300.0, 1.0);
            c.save();
            c.set_global_alpha(c.global_alpha() * 0.55);
            c.set_stroke_style("#F0F0E8");
            c.set_line_width(5.0);
            c.set_line_cap("round");
            self.bn(c, &[pt(170.0, 600.0), pt(330.0, 600.0)], 1301.0, 2.0);
            self.bn(c, &[pt(170.0, 660.0), pt(420.0, 660.0)], 1302.0, 2.0);
            self.bn(c, &[pt(640.0, 820.0), pt(700.0, 700.0), pt(760.0, 780.0), pt(840.0, 620.0), pt(910.0, 640.0)], 1303.0, 2.0);
            c.restore();
            self.gn(c, 140.0, 940.0, 820.0, 16.0, &n.fill, 1304.0, 0.0);
            self.clock(c, 1010.0, 470.0, 44.0);
        });
        self.gn(c, 790.0, QE - 230.0, 300.0, 230.0, &n.fill, 1310.0, 6.0);
        self.gn(c, 830.0, QE - 290.0, 130.0, 30.0, &n.fill2, 1311.0, 4.0);
        self.gn(c, 845.0, QE - 320.0, 110.0, 30.0, &n.face, 1312.0, 4.0);
        self.ch(c, 1020.0, QE - 260.0, 28.0, Some("#D94A3A"), true);
    }

    fn hospital(&self, c: &mut Canvas) {
        let (n, s) = (self.p, self.t);
        self.room(c);
        self.dr(c, 0.35, |c| self.window(c, 150.0, 560.0, 260.0, 300.0, 1400.0, "sky"));
        self.rn(c, 1.2);
        self.bn(c, &[pt(-60.0, 460.0), pt(140.0, 460.0)], 1401.0, 0.5);
        c.set_fill_style(n.fill2.as_str());
        c.begin_path();
        c.move_to(-60.0, 460.0);
        for a in 0..=6 {
            let af = a as f32;
            c.line_to(-60.0 + af * 30.0 + (s * 1.2 + af).sin() * 4.0, 460.0 + (a % 2) as f32 * 10.0);
        }
        c.line_to(120.0 + (s * 1.1).sin() * 10.0, QE - 20.0);
        c.line_to(-60.0, QE - 20.0);
        c.close_path();
        c.fill();
        self.rn(c, 1.0);
        c.stroke();
        self.gn(c, 700.0, QE - 200.0, 420.0, 90.0, &n.face, 1410.0, 10.0);
        self.gn(c, 1060.0, QE - 330.0, 40.0, 330.0, &n.fill, 1411.0, 8.0);
        self.rn(c, 1.0);
        self.bn(c, &[pt(720.0, QE - 110.0), pt(720.0, QE)], 1412.0, 0.0);
        self.bn(c, &[pt(1040.0, QE - 110.0), pt(1040.0, QE)], 1413.0, 0.0);
        self.bn(c, &[pt(740.0, QE - 250.0), pt(1000.0, QE - 250.0)], 1414.0, 0.5);
        self.rn(c, 1.1);
        self.bn(c, &[pt(640.0, QE), pt(640.0, QE - 640.0), pt(600.0, QE - 640.0)], 1420.0, 0.0);
        self.gn(c, 560.0, QE - 640.0, 80.0, 110.0, &n.win, 1421.0, 18.0);
        let i = (s * 0.8) % 1.0;
        c.set_fill_style(n.line.as_str());
        c.begin_path();
        c.arc(600.0, QE - 520.0 + i * 60.0, 6.0, 0.0, PI * 2.0, false);
        c.fill();
        self.gn(c, 860.0, QE - 620.0, 230.0, 170.0, "#0D1A14", 1430.0, 14.0);
        c.save();
        c.begin_path();
        c.rect(870.0, QE - 610.0, 210.0, 150.0);
        c.clip();
        c.set_stroke_style("#3DFF8A");
        c.set_line_width(5.0);
        c.begin_path();
        let mut a = 0.0;
        while a <= 210.0 {
            let r = (a / 210.0 + s * 0.9) % 1.0;
            let o = if r > 0.45 && r < 0.5 {
                ((r - 0.45) / 0.05 * PI).sin() * -50.0
            } else if r > 0.5 && r < 0.53 {
                20.0
            } else {
                0.0
            };
            if a == 0.0 {
                c.move_to(870.0 + a, QE - 535.0 + o);
            } else {
                c.line_to(870.0 + a, QE - 535.0 + o);
            }
            a += 4.0;
        }
        c.stroke();
        c.restore();
        self.rn(c, 1.0);
        self.bn(c, &[pt(975.0, QE - 450.0), pt(975.0, QE - 330.0)], 1431.0, 0.0);
    }

    fn store(&self, c: &mut Canvas) {
        let (n, s) = (self.p, self.t);
        self.room(c);
        self.dr(c, 0.3, |c| {
            self.gn(c, 380.0, 470.0, 320.0, 110.0, &n.fill2, 1500.0, 14.0);
            c.save();
            kit::set_font(c, 64.0, 900, kit::family::SANS);
            c.set_text_align_str("center");
            c.set_fill_style(n.line.as_str());
            c.fill_text("OPEN", 540.0, 548.0);
            c.restore();
            for i in 0..4 {
                let f = i as f32;
                self.rf(c, 140.0 + f * 270.0, 440.0, 200.0, if n.light { 0.18 + (s * 30.0 + f).sin() * 0.04 } else { 0.3 });
            }
        });
        for (i, a) in [(-40.0f32, 1510.0f32), (790.0, 1530.0)] {
            self.gn(c, i, QE - 760.0, 330.0, 760.0, &n.fill, a, 6.0);
            for r in 0..4 {
                let rf = r as f32;
                let o = QE - 760.0 + 40.0 + rf * 180.0;
                self.rn(c, 1.0);
                self.bn(c, &[pt(i, o + 140.0), pt(i + 330.0, o + 140.0)], a + rf, 0.4);
                for l in 0..4 {
                    let lf = l as f32;
                    let hgt = 70.0 + ln(a + rf * 4.0 + lf, 1.0) * 50.0;
                    let col = match (r + l) % 3 {
                        0 => n.fill2.clone(),
                        1 => n.face.clone(),
                        _ => n.leaf.clone(),
                    };
                    self.gn(c, i + 20.0 + lf * 76.0, o + 140.0 - hgt, 62.0, hgt, &col, a + 10.0 + rf * 4.0 + lf, 6.0);
                }
            }
        }
    }

    fn street(&self, c: &mut Canvas) {
        let n = self.p;
        self.dr(c, 0.55, |c| {
            for s in -1..6 {
                let sf = s as f32;
                let i = sf * 250.0 + 20.0;
                let a = 210.0 + ln(sf, 4.0) * 70.0;
                let r = QE - 150.0;
                let odd = s % 2 != 0;
                self.gn(c, i, r - a, 210.0, a, if odd { &n.fill } else { &n.wall }, 1600.0 + sf * 7.0, 0.0);
                c.set_fill_style(if odd { n.fill2.as_str() } else { n.fill.as_str() });
                c.begin_path();
                c.move_to(i - 20.0, r - a);
                c.line_to(i + 105.0, r - a - 100.0);
                c.line_to(i + 230.0, r - a);
                c.close_path();
                c.fill();
                self.rn(c, 1.0);
                c.stroke();
                let lit = n.night || n.dusk;
                for l in [40.0f32, 130.0] {
                    c.set_fill_style(if lit && ln(sf, l) > 0.3 { "#FFD27A" } else { n.win.as_str() });
                    c.fill_rect(i + l, r - a + 50.0, 44.0, 56.0);
                    self.rn(c, 0.7);
                    c.stroke_rect(i + l, r - a + 50.0, 44.0, 56.0);
                }
            }
        });
        self.road(c, 1650.0);
        self.bn(c, &[pt(-W, QE - 150.0), pt(W * 2.0, QE - 150.0)], 1660.0, 0.6);
        self.traffic(c, QE - 40.0, 0.62, 0.0);
        self.dr(c, 0.15, |c| self.birds(c, 3.0, 880.0));
        self.lamp(c, 960.0, 640.0);
    }

    fn city(&self, c: &mut Canvas) {
        let (n, s) = (self.p, self.t);
        self.dr(c, 0.7, |c| {
            for r in -2..10 {
                let rf = r as f32;
                let l = 380.0 + ln(rf, 7.0) * 380.0;
                let x = rf * 135.0;
                c.set_fill_style(if n.dusk { "#2B1733".to_string() } else if n.light { li(&n.wall, "#000000", 0.08) } else { n.fill.clone() });
                c.fill_rect(x, QE - 150.0 - l, 150.0, l);
                for h in 0..(l / 70.0).floor() as i32 {
                    for u in 0..3 {
                        let lit = (n.night || n.dusk) && (s * 0.4 + rf * 5.0 + h as f32 * 3.0 + u as f32 * 7.0).sin() > -0.2;
                        c.set_fill_style(if lit {
                            "rgba(255,210,122,0.85)"
                        } else if n.light {
                            "rgba(255,255,255,0.45)"
                        } else {
                            "rgba(255,255,255,0.08)"
                        });
                        c.fill_rect(x + 18.0 + u as f32 * 44.0, QE - 120.0 - l + h as f32 * 70.0, 26.0, 34.0);
                    }
                }
            }
            let a = -200.0 + (s * 0.04 % 1.0) * (W + 400.0);
            self.rn(c, 0.6);
            self.bn(c, &[pt(a - 40.0, 700.0), pt(a + 40.0, 694.0)], 1700.0, 0.0);
            if (s * 6.0).sin() > 0.5 {
                self.ch(c, a + 40.0, 694.0, 6.0, Some("#FF5A4A"), false);
            }
        });
        self.road(c, 1750.0);
        self.traffic(c, QE - 40.0, 0.62, 2.0);
        self.lamp(c, 950.0, 640.0);
    }

    fn door(&self, c: &mut Canvas) {
        let (n, s) = (self.p, self.local);
        c.save();
        c.set_global_alpha(c.global_alpha() * 0.92);
        c.set_fill_style(n.wall.as_str());
        c.fill_rect(-W, 380.0, W * 3.0, QE - 380.0);
        c.restore();
        self.rn(c, 0.6);
        let mut r = 420.0;
        while r < QE {
            self.bn(c, &[pt(-W, r), pt(W * 2.0, r)], 1800.0 + r, 0.8);
            r += 64.0;
        }
        self.rn(c, 1.2);
        self.bn(c, &[pt(-W, 380.0), pt(W * 2.0, 380.0)], 1801.0, 0.6);
        let mut shake = 0.0;
        if self.knock {
            for k in KNOCKS {
                if s > k && s < k + 0.12 {
                    shake = ((s - k) / 0.12 * PI * 3.0).sin() * 7.0;
                }
            }
        }
        c.save();
        c.translate(shake, 0.0);
        self.gn(c, 700.0, QE - 620.0, 290.0, 620.0, &n.fill2, 1810.0, 6.0);
        self.rn(c, 1.0);
        self.bn(c, &[pt(680.0, QE - 640.0), pt(1010.0, QE - 640.0)], 1811.0, 0.5);
        self.gn(c, 740.0, QE - 570.0, 210.0, 220.0, &n.fill, 1812.0, 4.0);
        self.gn(c, 740.0, QE - 300.0, 210.0, 240.0, &n.fill, 1813.0, 4.0);
        self.ch(c, 950.0, QE - 320.0, 14.0, Some(&n.face.clone()), true);
        c.restore();
        if self.knock {
            for k in KNOCKS {
                if s > k && s < k + 0.25 {
                    let o = (s - k) / 0.25;
                    c.save();
                    c.set_global_alpha(c.global_alpha() * (1.0 - o));
                    c.set_stroke_style(n.hi.as_str());
                    c.set_line_width(8.0);
                    c.set_line_cap("round");
                    for l in 0..3 {
                        let a = -0.5 + l as f32 * 0.5;
                        c.begin_path();
                        c.move_to(1010.0 + a.cos() * (30.0 + o * 40.0), QE - 380.0 + a.sin() * (30.0 + o * 40.0));
                        c.line_to(1010.0 + a.cos() * (70.0 + o * 50.0), QE - 380.0 + a.sin() * (70.0 + o * 50.0));
                        c.stroke();
                    }
                    c.restore();
                }
            }
        }
        self.window(c, 40.0, QE - 600.0, 230.0, 260.0, 1820.0, "sky");
        self.gn(c, 1020.0, QE - 720.0, 50.0, 70.0, &n.face, 1830.0, 10.0);
        if n.night || n.dusk {
            self.rf(c, 1045.0, QE - 680.0, 280.0, 0.6);
        }
        self.gn(c, 690.0, QE - 26.0, 310.0, 26.0, &n.fill, 1831.0, 4.0);
    }

    fn forest(&self, c: &mut Canvas) {
        let t = self.p;
        self.dr(c, 0.7, |c| {
            for n in -2..12 {
                let nf = n as f32;
                let col = if t.dusk { "#2B1733".to_string() } else { li(&t.leaf, if t.light { "#FFFFFF" } else { "#000000" }, 0.35) };
                self.pine(c, nf * 110.0 + nh(nf, 1.0) * 30.0, QE - 20.0, 300.0 + ln(nf, 2.0) * 120.0, &col, 2000.0 + nf, false);
            }
        });
        self.dr(c, 0.35, |c| {
            for n in -1..6 {
                let nf = n as f32;
                let col = if t.dusk { "#231229".to_string() } else { t.leaf.clone() };
                self.pine(c, nf * 230.0 + 80.0, QE, 480.0 + ln(nf, 5.0) * 140.0, &col, 2050.0 + nf, true);
            }
        });
        self.gn(c, -30.0, 300.0, 90.0, QE - 300.0, &t.fill, 2090.0, 0.0);
        self.gn(c, 1010.0, 260.0, 100.0, QE - 260.0, &t.fill, 2091.0, 0.0);
        self.leaves(c, 7, 0.0, W, 2100.0);
        self.dr(c, 0.2, |c| self.birds(c, 7.0, 760.0));
    }

    fn park(&self, c: &mut Canvas) {
        let n = self.p;
        self.dr(c, 0.6, |c| {
            for s in -1..8 {
                let sf = s as f32;
                c.set_fill_style(if n.dusk { "#2B1733".to_string() } else { li(&n.leaf, if n.light { "#FFFFFF" } else { "#000000" }, 0.3) });
                c.begin_path();
                c.arc(sf * 170.0, QE - 120.0, 110.0 + ln(sf, 8.0) * 30.0, PI, 0.0, false);
                c.fill();
            }
        });
        self.tree(c, 150.0, QE, 760.0, 1.0);
        self.rn(c, 1.2);
        self.gn(c, 760.0, QE - 190.0, 300.0, 26.0, &n.fill2, 2200.0, 6.0);
        self.gn(c, 760.0, QE - 290.0, 300.0, 26.0, &n.fill2, 2201.0, 6.0);
        self.bn(c, &[pt(790.0, QE - 164.0), pt(790.0, QE)], 2202.0, 0.0);
        self.bn(c, &[pt(1030.0, QE - 164.0), pt(1030.0, QE)], 2203.0, 0.0);
        self.bn(c, &[pt(790.0, QE - 264.0), pt(790.0, QE - 190.0)], 2204.0, 0.0);
        self.bn(c, &[pt(1030.0, QE - 264.0), pt(1030.0, QE - 190.0)], 2205.0, 0.0);
        self.leaves(c, 4, 0.0, 400.0, 2210.0);
        self.dr(c, 0.2, |c| self.birds(c, 1.0, 820.0));
    }

    fn camp(&self, c: &mut Canvas) {
        let n = self.p;
        self.dr(c, 0.7, |c| {
            for s in -2..12 {
                let sf = s as f32;
                let col = if n.dusk { "#231229".to_string() } else { li(&n.leaf, if n.light { "#FFFFFF" } else { "#000000" }, 0.25) };
                self.pine(c, sf * 120.0 + nh(sf, 3.0) * 40.0, QE - 10.0, 260.0 + ln(sf, 4.0) * 140.0, &col, 2300.0 + sf, false);
            }
        });
        c.set_fill_style(n.fill2.as_str());
        c.begin_path();
        c.move_to(700.0, QE);
        c.line_to(900.0, QE - 380.0);
        c.line_to(1120.0, QE);
        c.close_path();
        c.fill();
        self.rn(c, 1.2);
        c.stroke();
        c.set_fill_style(n.line.as_str());
        c.begin_path();
        c.move_to(850.0, QE);
        c.line_to(900.0, QE - 220.0);
        c.line_to(950.0, QE);
        c.close_path();
        c.fill();
        self.campfire(c, 220.0, QE);
    }
}

/// `uhe(e, place, p, opts)`.
pub fn draw_set(c: &mut Canvas, place: &str, e: &Set) {
    c.save();
    match place {
        "bedroom" => e.bedroom(c),
        "kitchen" => e.kitchen(c),
        "office" => e.office(c),
        "classroom" => e.classroom(c),
        "hospital" => e.hospital(c),
        "store" => e.store(c),
        "street" => e.street(c),
        "city" => e.city(c),
        "door" => e.door(c),
        "forest" => e.forest(c),
        "park" => e.park(c),
        "camp" => e.camp(c),
        _ => {}
    }
    c.restore();
}

/// `sW`: night sky wash, stars and moon.
pub fn night_sky(c: &mut Canvas, t: &SetPal, n: f32) {
    c.set_fill_style(if t.dusk { "rgba(12,6,32,0.62)" } else if t.light { "rgba(24,30,64,0.62)" } else { "rgba(8,10,30,0.5)" });
    c.fill_rect(0.0, 0.0, W, H);
    for i in 0..50 {
        let f = i as f32;
        c.set_fill_style(format!("rgba(255,250,230,{})", 0.3 + (n * 1.1 + f * 1.7).sin().abs() * 0.5));
        c.fill_rect(ln(f, 31.0) * W, ln(f, 32.0) * QE * 0.62, 3.0, 3.0);
    }
    c.set_fill_style(radial_gradient(850.0, 680.0, 0.0, 850.0, 680.0, 220.0, &[(0.0, "rgba(244,240,216,0.35)"), (1.0, "rgba(244,240,216,0)")]));
    c.fill_rect(630.0, 460.0, 440.0, 440.0);
    c.set_fill_style("#F4F0D8");
    c.begin_path();
    c.arc(850.0, 680.0, 62.0, 0.0, PI * 2.0, false);
    c.fill();
    c.set_fill_style("rgba(0,0,0,0.08)");
    c.begin_path();
    c.arc(830.0, 665.0, 14.0, 0.0, PI * 2.0, false);
    c.arc(870.0, 700.0, 10.0, 0.0, PI * 2.0, false);
    c.fill();
}

/// `fhe`: rain / storm / snow / wind / fog over the frame.
pub fn weather(c: &mut Canvas, kind: &str, n: &SetPal, s: f32, i: f32, storm_starts: bool) {
    if kind == "rain" || kind == "storm" {
        let storm = kind == "storm";
        if storm {
            c.set_fill_style("rgba(16,20,40,0.28)");
            c.fill_rect(0.0, 0.0, W, H);
        }
        c.set_stroke_style(if n.light { "rgba(60,90,140,0.42)" } else { "rgba(205,220,255,0.38)" });
        c.set_line_width(3.0);
        c.set_line_cap("round");
        let count = if storm { 170 } else { 110 };
        c.begin_path();
        for l in 0..count {
            let lf = l as f32;
            let sp = 1700.0 + ln(lf, 41.0) * 600.0;
            let h = (ln(lf, 42.0) * H + s * sp) % (H + 100.0) - 50.0;
            let m = W + 300.0;
            let u = ((ln(lf, 43.0) * m - h * 0.18) % m + m) % m - 150.0;
            c.move_to(u, h);
            c.line_to(u - 10.0, h + 52.0);
        }
        c.stroke();
        let base = c.global_alpha();
        for l in 0..14 {
            let lf = l as f32;
            let cyc = (s * 2.3 + ln(lf, 44.0)) % 1.0;
            let h = ln(lf, 45.0 + (s * 2.3 + ln(lf, 44.0)).floor()) * W;
            c.set_global_alpha(base * (1.0 - cyc));
            c.begin_path();
            c.ellipse(h, QE + 4.0, 6.0 + cyc * 22.0, 3.0 + cyc * 6.0, 0.0, PI, 0.0, false);
            c.stroke();
            c.set_global_alpha(base);
        }
        if storm && storm_starts && i > STORM_AT && i < STORM_AT + 0.45 {
            let l = (i - STORM_AT) / 0.45;
            let a = if l < 0.1 { 0.85 } else if l < 0.2 { 0.2 } else if l < 0.3 { 0.6 } else { (1.0 - l) * 0.6 };
            c.set_fill_style(format!("rgba(255,255,255,{a})"));
            c.fill_rect(0.0, 0.0, W, H);
            c.set_stroke_style(format!("rgba(255,250,200,{})", (a * 1.4).min(1.0)));
            c.set_line_width(10.0);
            c.begin_path();
            let (mut h, mut u) = (760.0, 0.0);
            c.move_to(h, u);
            for f in 0..7 {
                h += nh(f as f32, 77.0) * 80.0;
                u += 120.0;
                c.line_to(h, u);
            }
            c.stroke();
        }
    } else if kind == "snow" {
        for r in 0..110 {
            let rf = r as f32;
            let sp = 90.0 + ln(rf, 51.0) * 110.0;
            let l = (ln(rf, 52.0) * H + s * sp) % (H + 40.0) - 20.0;
            let x = (ln(rf, 53.0) * W + (s * 1.2 + rf).sin() * 34.0 + W) % W;
            let h = 4.0 + ln(rf, 54.0) * 6.0;
            c.set_fill_style("#FFFFFF");
            c.begin_path();
            c.arc(x, l, h, 0.0, PI * 2.0, false);
            c.fill();
            if n.light {
                c.set_stroke_style("rgba(0,0,0,0.12)");
                c.set_line_width(2.0);
                c.stroke();
            }
        }
        c.set_fill_style("rgba(255,255,255,0.9)");
        c.begin_path();
        c.move_to(0.0, QE + 10.0);
        let mut r = 0.0;
        while r <= W {
            c.line_to(r, QE - 6.0 - (r * 0.03).sin() * 8.0);
            r += 60.0;
        }
        c.line_to(W, QE + 10.0);
        c.fill();
    } else if kind == "wind" {
        c.set_stroke_style(if n.light { "rgba(40,40,40,0.25)" } else { "rgba(255,255,255,0.22)" });
        c.set_line_width(4.0);
        c.set_line_cap("round");
        for r in 0..12 {
            let rf = r as f32;
            let sp = 900.0 + ln(rf, 61.0) * 500.0;
            let l = (ln(rf, 62.0) * (W + 600.0) + s * sp) % (W + 600.0) - 300.0;
            let y = 650.0 + ln(rf, 63.0) * 800.0;
            c.begin_path();
            c.move_to(l, y);
            c.bezier_curve_to(l + 80.0, y - 10.0, l + 140.0, y + 20.0, l + 220.0, y - 6.0);
            c.stroke();
        }
        for r in 0..8 {
            let rf = r as f32;
            let sp = 700.0 + ln(rf, 64.0) * 300.0;
            let l = (ln(rf, 65.0) * (W + 400.0) + s * sp) % (W + 400.0) - 200.0;
            let y = 800.0 + ln(rf, 66.0) * 600.0 + (s * 4.0 + rf).sin() * 60.0;
            c.save();
            c.translate(l, y);
            c.rotate(s * 6.0 + rf);
            c.set_fill_style(if r % 2 == 1 { n.leaf.as_str() } else { n.fill2.as_str() });
            c.begin_path();
            c.ellipse(0.0, 0.0, 16.0, 8.0, 0.0, 0.0, PI * 2.0, false);
            c.fill();
            c.restore();
        }
    } else if kind == "fog" {
        for r in 0..6 {
            let rf = r as f32;
            let o = (ln(rf, 71.0) * (W + 800.0) + s * (30.0 + rf * 20.0)) % (W + 800.0) - 400.0;
            let l = 900.0 + ln(rf, 72.0) * 600.0;
            let h = if n.dusk { "255,200,220" } else if n.light { "255,255,255" } else { "200,210,230" };
            let a = format!("rgba({h},0.45)");
            let b = format!("rgba({h},0)");
            c.set_fill_style(radial_gradient(o, l, 0.0, o, l, 420.0, &[(0.0, &a), (1.0, &b)]));
            c.fill_rect(o - 420.0, l - 420.0, 840.0, 840.0);
        }
    }
}

/// `phe`: speed lines while the camera whips to a new place.
pub fn whip_lines(c: &mut Canvas, t: &SetPal, n: f32) {
    if n <= 0.02 {
        return;
    }
    c.save();
    c.set_global_alpha(c.global_alpha() * (n * 1.4).min(1.0));
    c.set_stroke_style(if t.light { "rgba(0,0,0,0.25)" } else { "rgba(255,255,255,0.25)" });
    c.set_line_cap("round");
    for s in 0..18 {
        let sf = s as f32;
        let i = 300.0 + ln(sf, 81.0) * 1400.0;
        let a = 300.0 + ln(sf, 82.0) * 500.0;
        let r = ln(sf, 83.0) * W;
        c.set_line_width(4.0 + ln(sf, 84.0) * 8.0);
        c.begin_path();
        c.move_to(r - a / 2.0, i);
        c.line_to(r + a / 2.0, i);
        c.stroke();
    }
    c.restore();
}
