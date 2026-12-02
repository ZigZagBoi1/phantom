//! Figure rig of the stickman scene: poses (`B0`, `wg`, `h3`), joints (`J4`, `eM`),
//! boiling ink lines (`kn`, `ti`, `eE`) and the figure painters (`tM`, `Che`, `rW`).

use std::f32::consts::PI;

use super::super::kit::{self, lerp};
use crate::Canvas;

/// `Es`: the floor line.
pub const FLOOR: f32 = 1440.0;
const THIGH: f32 = 128.0; // j1
const SHIN: f32 = 126.0; // D1
pub const TORSO: f32 = 186.0; // hh
const NECK: f32 = 18.0; // khe
pub const HEAD_R: f32 = 64.0; // ev
const UPPER_ARM: f32 = 108.0; // J8
const FOREARM: f32 = 100.0; // eI
/// `Tl`: cartoon outline ink.
pub const OUTLINE: &str = "#141414";
/// `tv`: seated poses.
pub const SEATED: [&str; 3] = ["sit", "type", "sleep"];
/// `mx`: the pose names.
pub const POSES: [&str; 21] = [
    "idle", "talk", "point", "present", "shrug", "shock", "cheer", "think", "wave", "facepalm", "sad", "laugh", "thumbsup", "angry", "walk", "run", "sit",
    "type", "phone", "sleep", "fall",
];

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct P {
    pub x: f32,
    pub y: f32,
}

pub const fn p(x: f32, y: f32) -> P {
    P { x, y }
}

/// `mo(a, b)`.
pub fn mo(a: f32, b: f32) -> f32 {
    kit::hash_signed(a, b)
}

fn br(d: f32) -> f32 {
    d * PI / 180.0
}

/// `hd(deg)`: unit vector, 0° = straight down.
fn hd(d: f32) -> P {
    p(br(d).sin(), br(d).cos())
}

/// `La(a, dir, len)`.
pub fn la(a: P, d: P, n: f32) -> P {
    p(a.x + d.x * n, a.y + d.y * n)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub spine: f32,
    pub head: f32,
    pub a1: [f32; 2],
    pub a2: [f32; 2],
    pub l1: [f32; 2],
    pub l2: [f32; 2],
    pub lift: f32,
    pub hx: f32,
    pub rot: f32,
    pub shift: f32,
    pub face: &'static str,
}

/// `yi({})` defaults.
const BASE: Pose = Pose {
    spine: 0.0,
    head: 0.0,
    a1: [12.0, 4.0],
    a2: [-12.0, -4.0],
    l1: [8.0, 2.0],
    l2: [-8.0, -2.0],
    lift: 0.0,
    hx: 0.0,
    rot: 0.0,
    shift: 0.0,
    face: "neutral",
};

/// `B0[name]`.
pub fn base_pose(name: &str) -> Pose {
    let b = BASE;
    let seat_l1 = [88.0, 4.0];
    let seat_l2 = [80.0, -2.0];
    match name {
        "talk" => Pose { spine: 2.0, head: -3.0, a1: [35.0, 95.0], ..b },
        "point" => Pose { spine: 3.0, head: -6.0, a1: [100.0, 108.0], a2: [-18.0, -10.0], ..b },
        "present" => Pose { a1: [55.0, 115.0], a2: [-55.0, -115.0], face: "happy", ..b },
        "shrug" => Pose { head: 12.0, a1: [45.0, 150.0], a2: [-45.0, -150.0], ..b },
        "shock" => Pose {
            spine: -10.0,
            head: -8.0,
            a1: [140.0, 165.0],
            a2: [-140.0, -165.0],
            l1: [22.0, 12.0],
            l2: [-22.0, -12.0],
            lift: 18.0,
            face: "shock",
            ..b
        },
        "cheer" => Pose { spine: -4.0, head: -10.0, a1: [135.0, 160.0], a2: [-135.0, -160.0], l1: [10.0, 0.0], l2: [-14.0, -4.0], face: "happy", ..b },
        "think" => Pose { spine: 2.0, head: -12.0, a1: [25.0, 172.0], a2: [-40.0, 40.0], ..b },
        "wave" => Pose { a1: [140.0, 175.0], face: "happy", ..b },
        "facepalm" => Pose { spine: 10.0, head: 18.0, a1: [20.0, 178.0], a2: [-10.0, -2.0], face: "sad", ..b },
        "sad" => Pose { spine: 14.0, head: 24.0, a1: [6.0, 2.0], a2: [-6.0, -2.0], l1: [5.0, 0.0], l2: [-5.0, 0.0], face: "sad", ..b },
        "laugh" => Pose { spine: -12.0, head: -14.0, a1: [-10.0, 75.0], a2: [-35.0, 60.0], face: "laugh", ..b },
        "thumbsup" => Pose { a1: [70.0, 165.0], face: "happy", ..b },
        "angry" => Pose { spine: 6.0, head: 6.0, a1: [40.0, -40.0], a2: [-40.0, 40.0], l1: [16.0, 6.0], l2: [-16.0, -6.0], face: "angry", ..b },
        "run" => Pose { spine: 14.0, head: -4.0, ..b },
        "sit" => Pose { l1: seat_l1, l2: seat_l2, a1: [25.0, 70.0], a2: [18.0, 60.0], ..b },
        "type" => Pose { l1: seat_l1, l2: seat_l2, spine: 8.0, head: 8.0, a1: [48.0, 104.0], a2: [42.0, 100.0], face: "focus", ..b },
        "phone" => Pose { spine: 4.0, head: 22.0, a1: [25.0, 150.0], face: "focus", ..b },
        "sleep" => Pose { l1: seat_l1, l2: seat_l2, spine: -14.0, head: -26.0, a1: [8.0, 0.0], a2: [-4.0, 0.0], face: "sleep", ..b },
        "fall" => Pose {
            a1: [150.0, 170.0],
            a2: [-150.0, -170.0],
            l1: [20.0, 10.0],
            l2: [-10.0, 0.0],
            rot: -86.0,
            shift: 300.0,
            face: "shock",
            ..b
        },
        _ => b,
    }
}

/// `Kl(x)`: anticipation dip, then overshoot.
pub fn kl(e: f32) -> f32 {
    if e <= 0.0 {
        0.0
    } else if e < 0.18 {
        (PI * e / 0.18).sin() * -0.07
    } else {
        kit::ease_out_back((e - 0.18) / 0.82)
    }
}

/// `wg(name, t, talking)`: the pose with its idle / action motion at `t`.
pub fn wg(e: &str, t: f32, talking: bool) -> Pose {
    let mut s = base_pose(e);
    let i = (t * 2.4).sin();
    s.spine += i * 1.2;
    s.a1[0] += (t * 2.4 + 1.0).sin() * 1.5;
    s.a2[0] -= (t * 2.4 + 1.0).sin() * 1.5;
    if !SEATED.contains(&e) && e != "fall" {
        s.hx += (t * 0.9).sin() * 3.0;
    }
    match e {
        "walk" | "run" => {
            let a = e == "run";
            let r = t * if a { 11.0 } else { 6.5 };
            let o = if a { 42.0 } else { 24.0 };
            let l = if a { 75.0 } else { 36.0 };
            for (leg, u) in [(&mut s.l1, 0.0), (&mut s.l2, PI)] {
                let f = o * (r + u).sin();
                leg[0] = f;
                leg[1] = f - l * (r + u).cos().max(0.0);
            }
            let c = if a { 38.0 } else { 20.0 };
            let up = if a { 80.0 } else { 20.0 };
            s.a1 = [-c * r.sin(), -c * r.sin() + up];
            s.a2 = [c * r.sin(), c * r.sin() + up];
            if a {
                s.lift += r.sin().abs() * 10.0;
            }
        }
        "type" => {
            s.a1[1] += (t * 19.0).sin() * 7.0;
            s.a2[1] += (t * 19.0 + 2.0).sin() * 7.0;
            s.head += (t * 1.7).sin() * 1.5;
        }
        "wave" => s.a1[1] += (t * 9.0).sin() * 24.0,
        "cheer" => {
            s.lift += (t * 5.0).sin().abs() * 34.0;
            s.a1[1] += (t * 10.0).sin() * 8.0;
            s.a2[1] -= (t * 10.0).sin() * 8.0;
        }
        "laugh" => {
            s.spine += (t * 16.0).sin() * 4.0;
            s.lift += (t * 16.0).sin().abs() * 4.0;
        }
        "angry" => s.hx += (t * 40.0).sin() * 3.0,
        "shock" => s.hx += (t * 50.0).sin() * 1.5,
        "sleep" => s.spine += (t * 1.2).sin() * 2.0,
        "sad" | "phone" => s.head += (t * 1.3).sin() * 2.0,
        "think" => s.head += (t * 0.8).sin() * 2.0,
        _ => {}
    }
    if talking && ["idle", "talk", "present", "point", "shrug", "think", "sad", "angry"].contains(&e) {
        if e == "talk" || e == "present" {
            s.a1[1] += (t * 5.3).sin() * 14.0;
        }
        if e == "present" {
            s.a2[1] -= (t * 4.1).sin() * 10.0;
        }
        s.head += (t * 3.1).sin() * 3.0;
    }
    s
}

/// `h3(from, to, body, arms, head)`.
pub fn h3(e: &Pose, t: &Pose, n: f32, s: f32, i: f32) -> Pose {
    let a = |r: [f32; 2], o: [f32; 2], l: f32| [lerp(r[0], o[0], l), lerp(r[1], o[1], l)];
    Pose {
        spine: lerp(e.spine, t.spine, n),
        head: lerp(e.head, t.head, i),
        a1: a(e.a1, t.a1, s),
        a2: a(e.a2, t.a2, s),
        l1: a(e.l1, t.l1, n),
        l2: a(e.l2, t.l2, n),
        lift: lerp(e.lift, t.lift, n),
        hx: lerp(e.hx, t.hx, n),
        rot: lerp(e.rot, t.rot, n),
        shift: lerp(e.shift, t.shift, n),
        face: if i > 0.4 { t.face } else { e.face },
    }
}

/// A figure's place on stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub x: f32,
    pub s: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Joints {
    pub hip: P,
    pub neck: P,
    pub head: P,
    pub shoulder: P,
    pub e1: P,
    pub h1: P,
    pub e2: P,
    pub h2: P,
    pub k1: P,
    pub f1: P,
    pub k2: P,
    pub f2: P,
    pub ang: f32,
    pub r: f32,
    pub s: f32,
}

/// `J4(pose, slot)`: forward kinematics to frame px.
pub fn j4(e: &Pose, t: Slot) -> Joints {
    let n = THIGH * br(e.l1[0]).cos() + SHIN * br(e.l1[1]).cos();
    let s = THIGH * br(e.l2[0]).cos() + SHIN * br(e.l2[1]).cos();
    let hip = p(e.hx, -n.max(s) - e.lift);
    let a = p(br(e.spine).sin(), -br(e.spine).cos());
    let neck = la(hip, a, TORSO);
    let shoulder = la(hip, a, TORSO - 12.0);
    let l = p(br(e.spine + e.head).sin(), -br(e.spine + e.head).cos());
    let head = la(neck, l, NECK + HEAD_R);
    let e1 = la(shoulder, hd(e.a1[0]), UPPER_ARM);
    let h1 = la(e1, hd(e.a1[1]), FOREARM);
    let e2 = la(shoulder, hd(e.a2[0]), UPPER_ARM);
    let h2 = la(e2, hd(e.a2[1]), FOREARM);
    let k1 = la(hip, hd(e.l1[0]), THIGH);
    let f1 = la(k1, hd(e.l1[1]), SHIN);
    let k2 = la(hip, hd(e.l2[0]), THIGH);
    let f2 = la(k2, hd(e.l2[1]), SHIN);
    let pivot = p((f1.x + f2.x) / 2.0, f1.y.max(f2.y));
    let (x, k) = (br(e.rot).cos(), br(e.rot).sin());
    let tr = |a: P| {
        let (mut m, mut c) = (a.x, a.y);
        if e.rot != 0.0 {
            let (dx, dy) = (m - pivot.x, c - pivot.y);
            m = pivot.x + dx * x - dy * k;
            c = pivot.y + dx * k + dy * x;
        }
        p(t.x + (m + e.shift) * t.s, FLOOR + c * t.s)
    };
    Joints {
        hip: tr(hip),
        neck: tr(neck),
        head: tr(head),
        shoulder: tr(shoulder),
        e1: tr(e1),
        h1: tr(h1),
        e2: tr(e2),
        h2: tr(h2),
        k1: tr(k1),
        f1: tr(f1),
        k2: tr(k2),
        f2: tr(f2),
        ang: e.spine + e.head + e.rot,
        r: HEAD_R * t.s,
        s: t.s,
    }
}

/// `eM`: the cartoon's big head.
pub fn big_head(e: Joints) -> Joints {
    let (t, n) = (e.head.x - e.neck.x, e.head.y - e.neck.y);
    let s = t.hypot(n);
    let s = if s == 0.0 { 1.0 } else { s };
    let i = HEAD_R * 1.32 * e.s;
    Joints { r: i, head: p(e.neck.x + t / s * i * 0.95, e.neck.y + n / s * i * 0.95), ..e }
}

/// `kn(e, pts, seed, wobble)`: a hand-drawn polyline (boils 8×/s).
pub fn kn(c: &mut Canvas, pts: &[P], seed: f32, amp: f32, boil: f32) {
    c.begin_path();
    c.move_to(pts[0].x, pts[0].y);
    for i in 1..pts.len() {
        let (a, r) = (pts[i - 1], pts[i]);
        let o = (r.x - a.x).hypot(r.y - a.y);
        let o = if o == 0.0 { 1.0 } else { o };
        let l = mo(seed + i as f32 * 7.1, boil) * amp;
        c.quadratic_curve_to((a.x + r.x) / 2.0 - (r.y - a.y) / o * l, (a.y + r.y) / 2.0 + (r.x - a.x) / o * l, r.x, r.y);
    }
    c.stroke();
}

/// `ti(e, color, width)`: ink pen.
pub fn ti(c: &mut Canvas, color: &str, w: f32) {
    c.set_stroke_style(color);
    c.set_fill_style(color);
    c.set_line_width(w);
    c.set_line_cap("round");
    c.set_line_join("round");
}

/// `eE`: a wobbly rectangle outline.
pub fn ink_rect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, seed: f32, amp: f32, boil: f32) {
    kn(c, &[p(x, y), p(x + w, y), p(x + w, y + h), p(x, y + h), p(x, y - 0.5)], seed, amp, boil);
}

/// `The` result: the scene's ink palette.
#[derive(Clone, Debug)]
pub struct Look {
    pub bg: &'static str,
    pub ink: &'static str,
    pub hi: String,
    pub light: bool,
    pub lw: f32,
    pub text: &'static str,
    pub dusk: bool,
}

/// One figure to draw.
#[derive(Clone, Debug)]
pub struct Figure {
    pub j: Joints,
    pub pose: String,
    pub face: &'static str,
    pub mouth: f32,
    pub blink: bool,
    pub color: String,
    pub gear: Vec<String>,
    pub seed: f32,
    pub shirt: Option<String>,
    pub tear: bool,
    pub dart: Option<P>,
    pub brow_up: f32,
}

impl Figure {
    fn has(&self, g: &str) -> bool {
        self.gear.iter().any(|x| x == g)
    }
}

/// `tM`: draw a figure (stick, or cartoon when it has a shirt).
pub fn draw_figure(c: &mut Canvas, t: &Look, n: &Figure, boil: f32) {
    if n.shirt.is_some() {
        cartoon(c, t, n, boil);
        return;
    }
    let s = &n.j;
    let i = t.lw * s.s.max(0.55);
    let a = s.s * 2.2;
    ti(c, &n.color, i);
    kn(c, &[s.shoulder, s.e2, s.h2], n.seed + 1.0, a, boil);
    kn(c, &[s.hip, s.k2, s.f2], n.seed + 2.0, a, boil);
    kn(c, &[s.hip, s.neck], n.seed + 3.0, a, boil);
    if n.has("tie") {
        let r = p((s.hip.x - s.neck.x) / TORSO / s.s, (s.hip.y - s.neck.y) / TORSO / s.s);
        let o = la(s.neck, r, s.s * 14.0);
        let l = la(s.neck, r, s.s * 92.0);
        c.save();
        c.set_fill_style(t.hi.as_str());
        c.begin_path();
        c.move_to(o.x - s.s * 9.0, o.y);
        c.line_to(o.x + s.s * 9.0, o.y);
        c.line_to(l.x + s.s * 13.0, l.y);
        c.line_to(l.x, l.y + s.s * 16.0);
        c.line_to(l.x - s.s * 13.0, l.y);
        c.close_path();
        c.fill();
        c.restore();
    }
    kn(c, &[s.hip, s.k1, s.f1], n.seed + 4.0, a, boil);
    kn(c, &[s.shoulder, s.e1, s.h1], n.seed + 5.0, a, boil);
    if n.pose == "thumbsup" {
        kn(c, &[s.h1, p(s.h1.x - s.s * 4.0, s.h1.y - s.s * 30.0)], n.seed + 6.0, 0.0, boil);
    }
    head(c, t, n, i, boil);
}

/// `Che`: the cartoon figure (shirt, trousers, shoes, round hands).
fn cartoon(c: &mut Canvas, t: &Look, n: &Figure, boil: f32) {
    let s = &n.j;
    let i = s.s;
    let a = t.lw * i.max(0.55);
    let r = i * 2.0;
    let o = (a * 0.38).max(3.0);
    let shirt = n.shirt.clone().unwrap_or_else(|| "#2F6FD6".into());
    let trousers = "#3A3F47";
    let limb = |c: &mut Canvas, b: &[P], v: f32, x: &str, k: f32| {
        ti(c, OUTLINE, v + o * 2.0);
        kn(c, b, k, r, boil);
        ti(c, x, v);
        kn(c, b, k, r, boil);
    };
    let hand = |c: &mut Canvas, b: P, v: P| {
        let x = (b.x - v.x).hypot(b.y - v.y);
        let x = if x == 0.0 { 1.0 } else { x };
        let k = p(b.x + (b.x - v.x) / x * 6.0 * i, b.y + (b.y - v.y) / x * 6.0 * i);
        c.begin_path();
        c.arc(k.x, k.y, i * 17.0, 0.0, PI * 2.0, false);
        c.set_fill_style("#FFFFFF");
        c.fill();
        c.set_line_width(o);
        c.set_stroke_style(OUTLINE);
        c.stroke();
    };
    let arm = |c: &mut Canvas, b: P, v: P, x: P, k: f32| {
        ti(c, if t.light || t.dusk { OUTLINE } else { &n.color }, a * 0.8);
        kn(c, &[b, v, x], k, r, boil);
        hand(c, x, v);
        let sl = p(lerp(b.x, v.x, 0.55), lerp(b.y, v.y, 0.55));
        limb(c, &[b, sl], i * 48.0, &shirt, k + 30.0);
    };
    let leg = |c: &mut Canvas, b: P, v: P, x: f32| {
        limb(c, &[s.hip, b, v], i * 32.0, trousers, x);
        c.begin_path();
        c.ellipse(v.x + i * 16.0, v.y + i * 2.0, i * 30.0, i * 14.0, 0.0, 0.0, PI * 2.0, false);
        c.set_fill_style("#1E1E24");
        c.fill();
        c.set_line_width((o * 0.6).max(2.0));
        c.set_stroke_style(if t.light || t.dusk { OUTLINE } else { "#55555F" });
        c.stroke();
    };
    arm(c, s.shoulder, s.e2, s.h2, n.seed + 1.0);
    leg(c, s.k2, s.f2, n.seed + 2.0);
    leg(c, s.k1, s.f1, n.seed + 4.0);
    let m = (s.neck.x - s.hip.x) / (TORSO * i);
    let g = (s.neck.y - s.hip.y) / (TORSO * i);
    let w = p(s.shoulder.x - m * 22.0 * i, s.shoulder.y - g * 22.0 * i);
    let y = p(s.hip.x + m * 26.0 * i, s.hip.y + g * 26.0 * i);
    limb(c, &[y, w], i * 106.0, &shirt, n.seed + 3.0);
    if n.has("tie") {
        let b = p(lerp(w.x, y.x, 0.75), lerp(w.y, y.y, 0.75));
        c.set_fill_style(if t.hi == shirt { "#C0392B" } else { t.hi.as_str() });
        c.begin_path();
        c.move_to(w.x - i * 9.0, w.y - i * 20.0);
        c.line_to(w.x + i * 9.0, w.y - i * 20.0);
        c.line_to(b.x + i * 13.0, b.y);
        c.line_to(b.x, b.y + i * 16.0);
        c.line_to(b.x - i * 13.0, b.y);
        c.close_path();
        c.fill();
    }
    arm(c, s.shoulder, s.e1, s.h1, n.seed + 5.0);
    if n.pose == "thumbsup" {
        ti(c, OUTLINE, o);
        kn(c, &[p(s.h1.x, s.h1.y - i * 10.0), p(s.h1.x - i * 2.0, s.h1.y - i * 38.0)], n.seed + 6.0, 0.0, boil);
    }
    head(c, t, n, a, boil);
}

/// `rW`: head, face and headgear.
fn head(c: &mut Canvas, t: &Look, n: &Figure, s: f32, boil: f32) {
    let i = &n.j;
    let a = i.r * (1.0 + mo(n.seed + 9.0, boil) * 0.015);
    c.save();
    c.translate(i.head.x, i.head.y);
    c.rotate(br(i.ang));
    let r = n.shirt.is_some();
    let o: &str = if r { OUTLINE } else { &n.color };
    c.begin_path();
    c.arc(0.0, 0.0, a, 0.0, PI * 2.0, false);
    c.set_fill_style(if r { "#FFFFFF" } else { t.bg });
    c.fill();
    let ring = if r {
        if n.color == t.hi { t.hi.as_str() } else { OUTLINE }
    } else {
        n.color.as_str()
    };
    ti(c, ring, if r { (s * 0.62).max(4.0) } else { s });
    c.stroke();
    let l = a / HEAD_R;
    if n.has("bun") {
        c.set_fill_style(if r { "#5A3A26" } else { &n.color });
        c.begin_path();
        c.arc(-a * 0.62, -a * 0.78, a * 0.36, 0.0, PI * 2.0, false);
        c.fill();
        c.begin_path();
        c.arc(0.0, 0.0, a * 1.02, PI * 0.95, PI * 1.85, false);
        c.quadratic_curve_to(a * 0.1, -a * 0.45, -a * 0.6, -a * 0.1);
        c.close_path();
        c.fill();
    }
    if n.has("hair") {
        for v in 0..4 {
            let x = br(-150.0 + v as f32 * 30.0);
            kn(c, &[p(x.cos() * a * 0.9, x.sin() * a * 0.9), p((x - 0.15).cos() * a * 1.38, (x - 0.15).sin() * a * 1.38)], n.seed + 20.0 + v as f32, 1.0, boil);
        }
    }
    let (ex1, ex2, ey) = (l * 8.0, l * 32.0, l * -8.0);
    c.set_fill_style(o);
    c.set_stroke_style(o);
    c.set_line_width((s * if r { 0.34 } else { 0.42 }).max(3.0));
    let closed = n.blink || n.face == "sleep" || n.face == "laugh";
    if closed {
        for v in [ex1, ex2] {
            c.begin_path();
            if n.face == "laugh" {
                c.arc(v, ey + l * 4.0, l * 7.0, PI * 1.1, PI * 1.9, false);
            } else {
                c.move_to(v - l * 7.0, ey);
                c.line_to(v + l * 7.0, ey);
            }
            c.stroke();
        }
    } else if r {
        let v = n.face == "shock";
        let x = (if v { 3.6 } else { 5.6 }) * l;
        let dart = if v { P::default() } else { n.dart.unwrap_or_default() };
        for k in [ex1 - l * 2.0, ex2 + l] {
            c.begin_path();
            c.ellipse(k, ey, (if v { 12.5 } else { 11.0 }) * l, (if v { 14.5 } else { 12.5 }) * l, 0.0, 0.0, PI * 2.0, false);
            c.set_fill_style("#FFFFFF");
            c.fill();
            c.stroke();
            c.begin_path();
            let (sx, sy) = (dart.x * l, dart.y * l);
            c.arc(k + (if v { 0.0 } else { l * 3.5 }) + sx, ey + (if n.face == "sad" { l * 3.0 } else { l }) + sy, x, 0.0, PI * 2.0, false);
            c.set_fill_style(o);
            c.fill();
            c.begin_path();
            c.arc(k + (if v { 1.0 } else { 5.0 }) * l + sx, ey - l * 1.5 + sy, x * 0.35, 0.0, PI * 2.0, false);
            c.set_fill_style("#FFFFFF");
            c.fill();
        }
        c.set_fill_style(o);
    } else {
        let v = (if n.face == "shock" { 9.5 } else { 6.8 }) * l;
        for x in [ex1, ex2] {
            c.begin_path();
            c.arc(x, ey, v, 0.0, PI * 2.0, false);
            c.fill();
        }
    }
    let brows = |c: &mut Canvas, v: f32, x: f32, k: f32| {
        for (sx, left) in [(ex1, true), (ex2, false)] {
            let a1 = if left { x } else { v };
            let m1 = if left { v } else { x };
            c.begin_path();
            c.move_to(sx - l * 9.0, ey - (k + a1) * l);
            c.line_to(sx + l * 9.0, ey - (k + m1) * l);
            c.stroke();
        }
    };
    if r {
        c.set_line_width((s * 0.42).max(3.5));
    }
    let m = (if r { 8.0 } else { 0.0 }) + n.brow_up * 6.0;
    match n.face {
        "angry" => brows(c, -4.0, 6.0, 16.0 + m),
        "sad" => brows(c, 6.0, -3.0, 16.0 + m),
        "shock" => brows(c, 0.0, 0.0, 26.0 + m),
        "focus" => brows(c, 0.0, 0.0, 14.0 + m),
        _ if r && !closed => brows(c, 1.0, 0.0, 18.0 + m),
        _ => {}
    }
    if r {
        c.set_line_width((s * 0.34).max(3.0));
    }
    let (g, w) = (l * 22.0, l * 26.0);
    c.begin_path();
    if n.mouth > 0.08 {
        c.ellipse(g, w, l * 10.0, (3.0 + n.mouth * 15.0) * l, 0.0, 0.0, PI * 2.0, false);
        c.fill();
    } else if n.face == "happy" {
        c.arc(g, w - l * 8.0, l * 13.0, PI * 0.2, PI * 0.8, false);
        c.stroke();
    } else if n.face == "laugh" {
        c.move_to(g - l * 15.0, w - l * 4.0);
        c.line_to(g + l * 15.0, w - l * 4.0);
        c.arc(g, w - l * 4.0, l * 15.0, 0.0, PI, false);
        c.fill();
    } else if n.face == "sad" {
        c.arc(g, w + l * 10.0, l * 12.0, PI * 1.2, PI * 1.8, false);
        c.stroke();
    } else if n.face == "shock" {
        c.ellipse(g, w + l * 2.0, l * 8.0, l * 11.0, 0.0, 0.0, PI * 2.0, false);
        if r {
            c.fill();
        } else {
            c.stroke();
        }
    } else if r && n.face == "angry" {
        kit::round_rect_path(c, g - l * 16.0, w - l * 7.0, l * 32.0, l * 15.0, l * 4.0);
        c.set_fill_style("#FFFFFF");
        c.fill();
        c.stroke();
        c.begin_path();
        c.move_to(g - l * 16.0, w + l * 0.5);
        c.line_to(g + l * 16.0, w + l * 0.5);
        for v in [-8.0, 0.0, 8.0] {
            c.move_to(g + v * l, w - l * 7.0);
            c.line_to(g + v * l, w + l * 8.0);
        }
        c.stroke();
    } else {
        c.move_to(g - l * 9.0, w);
        c.line_to(g + l * 9.0, w);
        c.stroke();
    }
    if n.tear {
        let base = c.global_alpha();
        for v in 0..2 {
            let x = (boil / 8.0 * 0.9 + v as f32 * 0.5) % 1.0;
            // (JS multiplies the already-scaled eye x by `l` again; kept as is.)
            let k = (if v == 1 { ex2 + 6.0 } else { ex1 - 10.0 }) * l;
            let sy = ey + (14.0 + x * 46.0) * l;
            c.set_global_alpha(base * (1.0 - x * 0.6));
            c.set_fill_style("#4FB3FF");
            c.begin_path();
            c.move_to(k, sy - l * 9.0);
            c.quadratic_curve_to(k + l * 7.0, sy + l * 3.0, k, sy + l * 6.0);
            c.quadratic_curve_to(k - l * 7.0, sy + l * 3.0, k, sy - l * 9.0);
            c.fill();
            c.set_global_alpha(base);
        }
    }
    if n.has("glasses") {
        c.set_line_width((s * 0.3).max(2.5));
        for v in [ex1, ex2] {
            c.begin_path();
            c.arc(v, ey, l * 13.0, 0.0, PI * 2.0, false);
            c.stroke();
        }
        c.begin_path();
        c.move_to(ex1 + l * 13.0, ey);
        c.line_to(ex2 - l * 13.0, ey);
        c.move_to(ex1 - l * 13.0, ey);
        c.line_to(-a * 0.75, ey - l * 4.0);
        c.stroke();
    }
    if n.has("cap") {
        c.set_fill_style(t.hi.as_str());
        c.begin_path();
        c.arc(0.0, l * -4.0, a * 1.02, PI * 1.05, PI * 1.95, false);
        c.close_path();
        c.fill();
        c.fill_rect(a * 0.2, -a * 0.42, a * 0.95, l * 10.0);
        c.set_stroke_style(n.color.as_str());
        c.set_line_width((s * 0.4).max(3.0));
        c.stroke();
    }
    if n.has("headphones") {
        c.set_line_width((s * 0.6).max(3.0));
        c.set_stroke_style(n.color.as_str());
        c.begin_path();
        c.arc(l * -10.0, 0.0, a * 1.1, PI * 1.02, PI * 1.75, false);
        c.stroke();
        c.set_fill_style(t.hi.as_str());
        kit::round_rect_path(c, l * -76.0, l * -22.0, l * 26.0, l * 46.0, l * 9.0);
        c.fill();
        c.set_line_width((s * 0.35).max(2.5));
        c.stroke();
    }
    c.restore();
}
