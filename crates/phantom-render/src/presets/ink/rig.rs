//! The ink scene's cast: builds, poses, faces, head/hair/hats and the body rig
//! (`Hx`, `A3`, `ppe`, `mpe`, `wpe`, `bpe`, `vpe`).

use std::f32::consts::PI;

use super::pen::*;
use super::props::prop;
use super::Pal;
use crate::presets::kit::shade;
use crate::Canvas;

/// `jl`: a cast member's look.
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub build: &'static str,
    pub head: &'static str,
    pub nose: &'static str,
    pub hair: &'static str,
    pub hair_color: &'static str,
    pub beard: &'static str,
    pub hairy: bool,
    pub top: &'static str,
    pub top_color: &'static str,
    pub pattern: &'static str,
    pub pattern_color: &'static str,
    pub pants: &'static str,
    pub gold_tooth: bool,
    pub ring: bool,
    pub glasses: bool,
    pub hat: &'static str,
    pub hat_color: &'static str,
    pub chain: bool,
}

pub const CAST: [&str; 8] = ["bubba", "vince", "dot", "rico", "gramps", "lulu", "tex", "kev"];

pub fn look(name: &str) -> Look {
    let d = Look::default();
    match name {
        "vince" => Look {
            build: "thin", head: "long", nose: "long", hair: "slick", hair_color: "dark", beard: "pencil", gold_tooth: true,
            top: "suit", top_color: "blue", pants: "blue", ring: true, ..d
        },
        "dot" => Look {
            build: "short", head: "round", nose: "button", hair: "bun", hair_color: "accent2", glasses: true, top: "cardigan",
            top_color: "pale", pattern: "dots", pattern_color: "blue", pants: "dark", ..d
        },
        "rico" => Look {
            build: "big", head: "jaw", nose: "hook", hair: "buzz", hair_color: "dark", beard: "stubble", hat: "cap", hat_color: "accent2",
            top: "tank", top_color: "white", pants: "denim", chain: true, hairy: true, ..d
        },
        "gramps" => Look {
            build: "short", head: "egg", nose: "bulb", hair: "tufts", hair_color: "white", top: "vest", top_color: "accent",
            pattern: "argyle", pattern_color: "blue", pants: "grey", ..d
        },
        "lulu" => Look {
            build: "thin", head: "egg", nose: "hook", hair: "bob", hair_color: "blue", top: "jacket", top_color: "accent2",
            pants: "dark", ring: true, ..d
        },
        "tex" => Look {
            build: "big", head: "long", nose: "long", hair: "mullet", hair_color: "brown", beard: "stubble", hat: "cowboy",
            hat_color: "brown", top: "jacket", top_color: "denim", pants: "blue", ..d
        },
        "kev" => Look {
            build: "mid", head: "round", nose: "button", hair: "bowl", hair_color: "brown", glasses: true, top: "hoodie",
            top_color: "accent", pattern: "stripes", pattern_color: "pale", pants: "denim", ..d
        },
        _ => Look {
            build: "huge", head: "jaw", nose: "bulb", hair: "horseshoe", hair_color: "grey", beard: "walrus", hairy: true, top: "shirt",
            top_color: "pale", pattern: "plaid", pattern_color: "accent2", pants: "brown", ..d
        },
    }
}

/// `Hx`: body proportions.
#[derive(Clone, Copy)]
pub struct Build {
    pub legs: f32,
    pub torso_w: f32,
    pub torso_h: f32,
    pub head_w: f32,
    pub head_h: f32,
    pub arm: f32,
    pub lu: f32,
    pub lf: f32,
    pub belly: f32,
}

pub fn build(b: &str) -> Build {
    let m = |legs, torso_w, torso_h, head_w, head_h, arm, lu, lf, belly| Build { legs, torso_w, torso_h, head_w, head_h, arm, lu, lf, belly };
    match b {
        "huge" => m(250., 560., 430., 300., 330., 100., 190., 180., 0.22),
        "big" => m(300., 430., 410., 280., 320., 78., 190., 180., 0.1),
        "mid" => m(330., 330., 370., 260., 300., 58., 180., 170., 0.04),
        "thin" => m(410., 250., 410., 230., 320., 44., 200., 190., -0.04),
        _ => m(210., 320., 300., 270., 290., 58., 150., 140., 0.12),
    }
}

/// `cpe`: height to the top of the head.
pub fn full_height(name: &str) -> f32 {
    let t = build(look(name).build);
    t.legs + t.torso_h + t.head_h * 0.82
}
/// `dR`: height to the face.
pub fn face_height(name: &str) -> f32 {
    let t = build(look(name).build);
    t.legs + t.torso_h + t.head_h * 0.36
}
/// `dpe`.
pub fn torso_width(name: &str) -> f32 {
    build(look(name).build).torso_w
}

#[derive(Clone, Copy, Default)]
pub struct Arm {
    pub sh: f32,
    pub el: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub lean: f32,
    pub bob: f32,
    pub tilt: f32,
    pub push: f32,
    pub front: Arm,
    pub back: Arm,
    pub shrug: f32,
    pub fist: bool,
}

pub const MOVES: [&str; 16] =
    ["idle", "talk", "point", "shock", "anger", "smug", "joy", "grief", "think", "shrug", "hold", "phone", "fear", "laugh", "facepalm", "dig"];

/// `A3`.
fn pose(m: &str) -> Pose {
    let ia = |lean, tilt, f: [f32; 2], b: [f32; 2]| Pose { lean, tilt, front: Arm { sh: f[0], el: f[1] }, back: Arm { sh: b[0], el: b[1] }, ..Pose::default() };
    match m {
        "talk" => ia(0.02, -0.02, [0.12, 0.25], [0.75, 1.25]),
        "point" => ia(0.05, -0.04, [0.1, 0.2], [1.5, 0.05]),
        "shock" => Pose { push: -26.0, shrug: 22.0, ..ia(-0.12, -0.16, [-2.1, -0.6], [2.1, 0.6]) },
        "anger" => Pose { push: 22.0, fist: true, ..ia(0.12, 0.06, [0.25, 0.45], [2.75, 0.55]) },
        "smug" => ia(-0.04, -0.14, [-0.55, 1.95], [0.55, -1.95]),
        "joy" => Pose { bob: -18.0, ..ia(-0.05, -0.1, [-2.6, -0.25], [2.6, 0.25]) },
        "grief" => Pose { shrug: -16.0, ..ia(0.07, 0.3, [0.02, 0.06], [0.02, 0.1]) },
        "think" => ia(0.0, -0.08, [0.55, 1.3], [0.5, 2.55]),
        "shrug" => Pose { shrug: 26.0, ..ia(0.0, 0.08, [-0.55, 1.55], [0.55, -1.55]) },
        "hold" => ia(0.04, 0.02, [0.75, 0.95], [0.65, 1.05]),
        "phone" => ia(0.0, 0.06, [0.1, 0.2], [0.55, 2.75]),
        "fear" => Pose { push: -14.0, shrug: 14.0, ..ia(-0.1, 0.04, [1.15, 1.6], [1.3, 1.5]) },
        "laugh" => Pose { push: -12.0, ..ia(-0.08, -0.22, [0.7, 1.7], [0.3, 0.4]) },
        "facepalm" => ia(0.08, 0.22, [0.15, 0.25], [1.35, 2.45]),
        "dig" => ia(0.24, 0.12, [1.05, 0.5], [0.95, 0.4]),
        _ => ia(0.0, 0.0, [0.1, 0.18], [-0.08, 0.22]),
    }
}

/// `hpe`: blend two poses.
fn blend(e: &Pose, t: &Pose, n: f32) -> Pose {
    let s = |i: f32, a: f32| i + (a - i) * n;
    let arm = |a: &Arm, b: &Arm| Arm { sh: s(a.sh, b.sh), el: s(a.el, b.el) };
    Pose {
        lean: s(e.lean, t.lean),
        bob: s(e.bob, t.bob),
        tilt: s(e.tilt, t.tilt),
        push: s(e.push, t.push),
        shrug: s(e.shrug, t.shrug),
        front: arm(&e.front, &t.front),
        back: arm(&e.back, &t.back),
        fist: if n > 0.5 { t.fist } else { e.fist },
    }
}

/// `upe`: springy settle 0 → 1.
fn spring(e: f32) -> f32 {
    if e <= 0.0 { 0.0 } else { 1.0 - (-e * 11.0).exp() * (e * 17.0).cos() }
}

/// `fpe`: idle motion layered on a pose.
fn animate(e: &Pose, t: &str, n: f32, s: f32) -> Pose {
    let mut i = *e;
    let a = f32::sin;
    i.bob += a(n * 2.1 + s) * 3.0;
    match t {
        "talk" => {
            i.back.sh += a(n * 3.1 + s) * 0.28;
            i.back.el += a(n * 4.3 + s) * 0.25;
            i.tilt += a(n * 2.7) * 0.03;
        }
        "anger" => {
            i.back.sh += a(n * 19.0) * 0.08;
            i.lean += a(n * 3.2) * 0.02;
            i.bob += a(n * 6.4) * 4.0;
        }
        "laugh" => {
            i.bob += a(n * 11.0).abs() * -10.0;
            i.tilt += a(n * 11.0) * 0.03;
        }
        "fear" => i.lean += a(n * 23.0) * 0.012,
        "joy" => i.bob += -a(n * 6.0).abs() * 22.0,
        "dig" => {
            let r = (a(n * 3.4) + 1.0) / 2.0;
            i.lean = 0.08 + r * 0.3;
            i.front.sh = 0.6 + r * 0.7;
            i.back.sh = 0.5 + r * 0.7;
        }
        "think" => i.tilt += a(n * 1.3) * 0.04,
        "grief" => i.bob += a(n * 1.2) * 3.0,
        _ => {}
    }
    i
}

/// `ppe`: a facial expression.
#[derive(Clone, Copy)]
pub struct Face {
    brow: f32,
    inner: f32,
    eye: f32,
    pupil: f32,
    mouth: f32,
    curve: f32,
    look: f32,
    smirk: bool,
}

fn face(n: &str) -> Face {
    let f = |brow, inner, eye, pupil, mouth, curve, look| Face { brow, inner, eye, pupil, mouth, curve, look, smirk: false };
    match n {
        "blink" => f(0., 0., 0., 1., 0., 0., 0.),
        "glance" => f(0.2, 0., 1., 1., 0., -0.1, -1.),
        "anger" => f(-0.6, -1., 0.75, 0.55, 0.35, -0.7, 0.),
        "smug" => Face { smirk: true, ..f(0.35, 0.1, 0.5, 1., 0., 0.65, 0.) },
        "joy" => f(0.6, 0.2, 0.38, 1., 0.75, 1., 0.),
        "shock" => f(1.2, 0.4, 1.85, 0.35, 0.95, -0.1, 0.),
        "fear" => f(0.9, 1., 1.4, 0.5, 0.4, -0.6, -0.5),
        "grief" => f(0.3, 1., 0.45, 1., 0.1, -0.9, 0.6),
        _ => f(0., 0., 1., 1., 0., 0., 0.),
    }
}

/// `mpe`.
fn face_cycle(m: &str) -> &'static [&'static str] {
    match m {
        "talk" => &["neutral", "smug", "neutral", "glance"],
        "point" => &["anger", "neutral", "smug"],
        "shock" => &["shock", "shock", "fear"],
        "anger" => &["anger", "anger", "shock"],
        "smug" => &["smug", "joy", "smug"],
        "joy" => &["joy", "joy", "smug"],
        "grief" => &["grief", "grief", "fear"],
        "think" => &["neutral", "glance", "smug"],
        "shrug" => &["smug", "neutral", "grief"],
        "hold" => &["neutral", "smug", "joy"],
        "phone" => &["neutral", "glance", "shock"],
        "fear" => &["fear", "shock", "fear"],
        "laugh" => &["joy", "joy", "smug"],
        "facepalm" => &["grief", "anger", "grief"],
        "dig" => &["anger", "neutral", "grief"],
        _ => &["neutral", "glance", "neutral"],
    }
}

/// `gpe(move, local, seed)`: the face at `t`, with blinks.
fn face_at(m: &str, t: f32, n: f32) -> Face {
    let s = face_cycle(m);
    let mut i = Rng::new((n * 31.0 + 5.0) as f64);
    let mut a = 0.0;
    let mut r = 0;
    loop {
        // JS evaluates `a + 0.3 + i() * 0.5 < t` and then draws again for `a +=`.
        let x = i.next();
        if a + 0.3 + x * 0.5 >= t {
            break;
        }
        a += 0.3 + i.next() * 0.5;
        r += 1;
    }
    let o = face(s[if r == 0 { 0 } else { r % s.len() }]);
    let period = 2.6 + n % 1.0;
    if (t + n * 1.7) % period < 0.11 && o.eye > 0.2 && o.eye < 1.5 { Face { eye: 0.0, ..o } } else { o }
}

/// `QT` named colours.
fn named(k: &str) -> Option<&'static str> {
    Some(match k {
        "dark" => "#2A2430",
        "white" => "#F7F2E8",
        "denim" => "#4F6FA8",
        "brown" => "#7A4A2C",
        "grey" => "#8E8C96",
        _ => return None,
    })
}

/// `wc(palette, key, def)`.
pub fn color(p: &Pal, k: &str, def: &'static str) -> &'static str {
    if k.is_empty() {
        return def;
    }
    if let Some(c) = named(k) {
        return c;
    }
    match k {
        "blue" => p.blue,
        "skin" => p.skin,
        "skinDark" => p.skin_dark,
        "skinLit" => p.skin_lit,
        "pale" => p.pale,
        "accent" => p.accent,
        "accent2" => p.accent2,
        _ => def,
    }
}

/// `_3`: elbow and hand of an arm from the shoulder.
fn arm(e: [f32; 2], t: &Arm, n: f32, s: f32) -> ([f32; 2], [f32; 2]) {
    let i = [e[0] + t.sh.sin() * n, e[1] + t.sh.cos() * n];
    let a = t.sh + t.el;
    (i, [i[0] + a.sin() * s, i[1] + a.cos() * s])
}

/// `ype`: a hand (open or a fist).
#[allow(clippy::too_many_arguments)]
fn hand(c: &mut Canvas, t: [f32; 2], n: f32, s: f32, i: &str, a: &str, fist: bool, ring: bool, l: f64) {
    c.save();
    c.translate(t[0], t[1]);
    c.rotate(n);
    let cc = s;
    if fist {
        let h = ze(c, &ov(0.0, cc * 0.35, cc * 0.55, cc * 0.5, 12), i, st(3.6, l));
        shadow(c, &h, a, -cc, cc * 0.6, cc, cc * 0.2);
        for u in 0..3 {
            let uf = u as f32;
            stroke(c, &[[-cc * 0.35 + uf * cc * 0.28, cc * 0.62], [-cc * 0.3 + uf * cc * 0.28, cc * 0.4]], st(2.4, l + u as f64));
        }
    } else {
        let h = [
            [-cc * 0.45, 0.0],
            [cc * 0.45, 0.0],
            [cc * 0.55, cc * 0.55],
            [cc * 0.42, cc * 1.12],
            [cc * 0.18, cc * 1.2],
            [-cc * 0.06, cc * 1.22],
            [-cc * 0.3, cc * 1.15],
            [-cc * 0.5, cc * 0.6],
        ];
        let u = ze(c, &h, i, st(3.6, l));
        shadow(c, &u, a, -cc, cc * 0.2, cc * 0.2, cc * 1.4);
        for f in 0..3 {
            let p = -cc * 0.22 + f as f32 * cc * 0.24;
            stroke(c, &[[p, cc * 0.72], [p + cc * 0.02, cc * 1.12]], st(2.2, l + f as f64));
            stroke(c, &[[p - cc * 0.06, cc * 0.6], [p + cc * 0.06, cc * 0.6]], st(1.6, l + 9.0 + f as f64).color(HATCH));
            c.set_fill_style(shade(i, 0.25));
            c.begin_path();
            c.ellipse(p + cc * 0.08, cc * 1.1, cc * 0.05, cc * 0.035, 0.0, 0.0, PI * 2.0, false);
            c.fill();
        }
        ze(c, &[[cc * 0.4, cc * 0.15], [cc * 0.82, cc * 0.45], [cc * 0.78, cc * 0.72], [cc * 0.42, cc * 0.6]], i, st(3.2, l + 4.0));
        if ring {
            c.set_fill_style("#F2C14A");
            c.fill_rect(-cc * 0.06, cc * 0.82, cc * 0.2, cc * 0.1);
        }
    }
    c.restore();
}

/// `uR`: a cloth pattern inside `clip`.
#[allow(clippy::too_many_arguments)]
fn pattern(c: &mut Canvas, clip: &[Pt], n: &str, s: &str, i: f32, a: f32, r: f32, o: f32, l: f64) {
    if n.is_empty() {
        return;
    }
    c.save();
    c.begin_path();
    c.move_to(clip[0][0], clip[0][1]);
    for p in &clip[1..] {
        c.line_to(p[0], p[1]);
    }
    c.close_path();
    c.clip();
    c.set_global_alpha(0.85);
    match n {
        "plaid" => {
            c.set_fill_style(s);
            c.set_global_alpha(0.32);
            let mut h = i - 64.0;
            while h < i + r + 64.0 {
                c.fill_rect(h, a, 24.32, o);
                h += 64.0;
            }
            let mut h = a;
            while h < a + o {
                c.fill_rect(i, h, r, 24.32);
                h += 64.0;
            }
            c.set_global_alpha(0.7);
            let mut h = i - 64.0;
            while h < i + r + 64.0 {
                stroke(c, &[[h + 44.8, a], [h + 44.8 + 4.0, a + o]], st(2.0, l + h as f64).color(s).pressure(0.2).flat());
                h += 64.0;
            }
            let mut h = a;
            while h < a + o {
                stroke(c, &[[i, h + 44.8], [i + r, h + 44.8 + 3.0]], st(2.0, l + h as f64).color(s).pressure(0.2).flat());
                h += 64.0;
            }
        }
        "stripes" => {
            c.set_fill_style(s);
            let mut y = a;
            while y < a + o {
                c.fill_rect(i, y, r, 20.0);
                y += 56.0;
            }
        }
        "dots" => {
            c.set_fill_style(s);
            let mut y = a;
            while y < a + o {
                let mut x = i + (y / 46.0) % 2.0 * 23.0;
                while x < i + r {
                    c.begin_path();
                    c.arc(x, y, 7.0, 0.0, PI * 2.0, false);
                    c.fill();
                    x += 46.0;
                }
                y += 46.0;
            }
        }
        "argyle" => {
            c.set_fill_style(s);
            c.set_global_alpha(0.45);
            let k = 70.0;
            let mut h = a;
            while h < a + o + k {
                let mut u = i + (h / k) % 2.0 * (k / 2.0);
                while u < i + r + k {
                    c.begin_path();
                    c.move_to(u, h - k / 2.0);
                    c.line_to(u + k / 2.0, h);
                    c.line_to(u, h + k / 2.0);
                    c.line_to(u - k / 2.0, h);
                    c.close_path();
                    c.fill();
                    u += k;
                }
                h += k;
            }
        }
        _ => {}
    }
    c.restore();
}

/// `wpe`: the head (face, eyes, brows, nose, mouth, beard) then `bpe` (hair, hat).
#[allow(clippy::too_many_arguments)]
fn head(c: &mut Canvas, t: &Look, n: &Build, s: &Pal, i: &Face, a: f32, r: f64, hair_col: &str) {
    let l = n.head_w;
    let cc = n.head_h;
    let mut h = Rng::new(r + 11.0);
    let mut u = || 1.0 + (h.next() - 0.5) * 0.08;
    let base: &[[f32; 2]] = match t.head {
        "jaw" => &[[-0.38, -0.46], [0.02, -0.52], [0.36, -0.42], [0.5, -0.12], [0.56, 0.2], [0.48, 0.46], [0.18, 0.56], [-0.22, 0.54], [-0.5, 0.36], [-0.54, 0.02], [-0.5, -0.26]],
        "egg" => &[[-0.44, -0.4], [0.0, -0.54], [0.42, -0.42], [0.52, -0.06], [0.42, 0.28], [0.22, 0.5], [-0.02, 0.56], [-0.28, 0.46], [-0.44, 0.22], [-0.5, -0.08]],
        "long" => &[[-0.36, -0.46], [0.0, -0.52], [0.34, -0.44], [0.44, -0.1], [0.46, 0.24], [0.4, 0.5], [0.16, 0.6], [-0.18, 0.56], [-0.4, 0.34], [-0.44, -0.08]],
        _ => &[[-0.46, -0.36], [-0.04, -0.52], [0.42, -0.38], [0.54, 0.0], [0.46, 0.36], [0.14, 0.54], [-0.24, 0.5], [-0.5, 0.3], [-0.54, -0.04]],
    };
    let p: Vec<Pt> = base.iter().map(|&[x, y]| [x * l * u(), y * cc * u()]).collect();
    let m = s.skin;
    ze(c, &ov(-l * 0.47, cc * 0.02, l * 0.08, cc * 0.11, 10), m, st(3.4, r + 2.0));
    let g = ze(c, &p, m, st(4.4, r + 3.0));
    shadow(c, &g, s.skin_dark, -l * 0.2, -cc, -l * 0.5, cc);
    c.save();
    c.begin_path();
    c.move_to(g[0][0], g[0][1]);
    for q in &g[1..] {
        c.line_to(q[0], q[1]);
    }
    c.close_path();
    c.clip();
    c.set_fill_style(s.skin_lit);
    c.begin_path();
    c.ellipse(l * 0.16, -cc * 0.28, l * 0.18, cc * 0.08, -0.3, 0.0, PI * 2.0, false);
    c.fill();
    c.restore();
    hatch(c, Some(&g), -l * 0.5, -cc * 0.1, l, cc * 0.6, 18, Hatch { len: 9.0, color: HATCH, seed: r + 4.0, w: 1.5, ..hatch_opts(0.0) });
    let w = l * 0.12;
    let y = -cc * 0.02;
    let b = l * 0.17;
    let v = l * 0.072;
    let heavy = t.build == "huge" || t.build == "big";
    for side in [-1.0f32, 1.0] {
        let si = side as f64;
        let ff = w + side * b * if side < 0.0 { 0.85 } else { 1.0 };
        let pp = i.eye;
        if pp <= 0.05 {
            stroke(c, &[[ff - v, y], [ff, y + v * 0.35], [ff + v, y]], st(3.8, r + 20.0 + si));
        } else {
            let wv = v * pp.min(1.9) * if pp > 1.2 { 1.0 } else { 0.85 };
            let vv = v * if pp > 1.2 { 1.35 } else { 1.0 };
            c.set_fill_style("#E6DCF4");
            c.begin_path();
            c.ellipse(ff, y, vv, wv, 0.0, 0.0, PI * 2.0, false);
            c.fill();
            c.set_fill_style(INK);
            c.begin_path();
            c.arc(ff + v * 0.25 + i.look * v * 0.3, y + i.look.abs() * v * 0.15, v * 0.38 * i.pupil, 0.0, PI * 2.0, false);
            c.fill();
            stroke(c, &ov(ff, y, vv, wv, 12), st(2.2, r + 22.0 + si).closed());
            if pp < 1.2 {
                let yy = y - wv + wv * 2.0 * (1.0 - pp.min(1.0)) * 0.5;
                c.save();
                c.begin_path();
                c.ellipse(ff, y, vv + 2.0, wv + 2.0, 0.0, 0.0, PI * 2.0, false);
                c.clip();
                c.set_fill_style(s.skin_dark);
                c.fill_rect(ff - vv - 3.0, y - wv - 3.0, vv * 2.0 + 6.0, yy - (y - wv) + wv * 0.35);
                c.restore();
                stroke(c, &[[ff - vv * 1.15, yy + wv * 0.3], [ff, yy + wv * 0.12], [ff + vv * 1.15, yy + wv * 0.32]], st(5.0, r + 24.0 + si));
            }
            stroke(c, &[[ff - vv * 0.8, y + wv + 6.0], [ff, y + wv + 11.0], [ff + vv * 0.8, y + wv + 6.0]], st(1.8, r + 26.0 + si).color(HATCH));
            if t.build == "huge" || t.head == "egg" {
                stroke(c, &[[ff - vv * 0.6, y + wv + 18.0], [ff, y + wv + 22.0], [ff + vv * 0.6, y + wv + 18.0]], st(1.4, r + 28.0 + si).color(HATCH));
            }
        }
        let nn = y - v * 1.7 - i.brow * v * 0.9;
        let e = if side < 0.0 { 1.0 } else { -1.0 };
        let j = ff - v * 1.2;
        let ll = ff + v * 1.2;
        let z = nn + -i.inner * v * 0.7;
        let hh = nn + i.inner * v * 0.25;
        let gg = if i.smirk && side > 0.0 { -v * 0.6 } else { 0.0 };
        let jj: [Pt; 3] = if e > 0.0 { [[j, hh + gg], [ff, nn - 3.0 + gg], [ll, z + gg]] } else { [[j, z + gg], [ff, nn - 3.0 + gg], [ll, hh + gg]] };
        let brow_col = if color(s, t.hair_color, INK) == "#F7F2E8" { "#B8B0A8" } else { INK };
        stroke(c, &jj, st(if heavy { 9.0 } else { 6.5 }, r + 30.0 + si).color(brow_col));
    }
    if t.glasses {
        for side in [-1.0f32, 1.0] {
            stroke(c, &ov(w + side * b * if side < 0.0 { 0.85 } else { 1.0 }, y, v * 1.9, v * 1.6, 12), st(3.6, r + 40.0 + side as f64).closed());
        }
        stroke(c, &[[w - b * 0.85 + v * 1.9, y - 4.0], [w + b - v * 1.9, y - 4.0]], st(3.0, r + 43.0));
    }
    let x = y + cc * 0.14;
    let nose: Vec<Pt> = match t.nose {
        "bulb" => vec![[w - l * 0.04, y + cc * 0.02], [w + l * 0.12, x - cc * 0.02], [w + l * 0.16, x + cc * 0.06], [w + l * 0.04, x + cc * 0.09], [w - l * 0.08, x + cc * 0.05]],
        "long" => vec![[w - l * 0.02, y], [w + l * 0.22, x + cc * 0.06], [w + l * 0.14, x + cc * 0.1], [w - l * 0.04, x + cc * 0.05]],
        "hook" => vec![[w - l * 0.02, y - cc * 0.02], [w + l * 0.14, x - cc * 0.04], [w + l * 0.16, x + cc * 0.06], [w + l * 0.04, x + cc * 0.08], [w - l * 0.06, x + cc * 0.04]],
        _ => vec![[w, x - cc * 0.04], [w + l * 0.08, x], [w + l * 0.05, x + cc * 0.05], [w - l * 0.05, x + cc * 0.04]],
    };
    let sn = ze(c, &nose, s.skin, st(3.6, r + 50.0));
    shadow(c, &sn, s.skin_dark, w - l * 0.2, x + cc * 0.2, w + l * 0.3, x + cc * 0.02);
    c.set_fill_style(INK);
    c.begin_path();
    c.ellipse(w + l * 0.04, x + cc * 0.065, l * if i.inner < -0.5 { 0.03 } else { 0.018 }, cc * 0.012, 0.2, 0.0, PI * 2.0, false);
    c.fill();
    stroke(c, &[[w - l * 0.1, x + cc * 0.05], [w - l * 0.16, x + cc * 0.16], [w - l * 0.13, x + cc * 0.28]], st(2.6, r + 52.0));
    stroke(c, &[[w + l * 0.2, x + cc * 0.06], [w + l * 0.26, x + cc * 0.17], [w + l * 0.24, x + cc * 0.27]], st(2.2, r + 53.0));
    if heavy || t.head == "jaw" {
        stroke(c, &[[-l * 0.2, cc * 0.5], [l * 0.05, cc * 0.56], [l * 0.3, cc * 0.48]], st(2.4, r + 54.0).color(HATCH));
    }
    let tt = x + cc * 0.2;
    let aa = i.mouth.max(a * 0.7);
    let mm = l * (0.16 + i.curve.max(0.0) * 0.06);
    let cx = w + l * 0.04 + if i.smirk { l * 0.04 } else { 0.0 };
    if aa < 0.12 {
        let ii = i.curve * cc * 0.05;
        let fz = if i.smirk { -cc * 0.03 } else { 0.0 };
        stroke(c, &[[cx - mm, tt - ii * 0.6], [cx, tt + ii * 0.3], [cx + mm, tt - ii + fz]], st(4.2, r + 60.0));
    } else {
        let ii = cc * 0.18 * aa;
        let fz = i.curve * cc * 0.04;
        let pts = [[cx - mm, tt - fz], [cx - mm * 0.4, tt - cc * 0.015], [cx + mm * 0.4, tt - cc * 0.015], [cx + mm, tt - fz], [cx + mm * 0.55, tt + ii * 0.9], [cx - mm * 0.55, tt + ii * 0.9]];
        let nn = ze(c, &pts, "#3A0F14", st(4.2, r + 61.0));
        c.save();
        c.begin_path();
        c.move_to(nn[0][0], nn[0][1]);
        for q in &nn[1..] {
            c.line_to(q[0], q[1]);
        }
        c.close_path();
        c.clip();
        c.set_fill_style("#FFF6E6");
        c.fill_rect(cx - mm, tt - cc * 0.03, mm * 2.0, (ii * 0.32).min(cc * 0.05));
        if i.curve > 0.6 || i.inner < -0.5 {
            c.fill_rect(cx - mm, tt + ii * 0.9 - (ii * 0.28).min(cc * 0.04), mm * 2.0, cc * 0.05);
        }
        if t.gold_tooth {
            c.set_fill_style("#F2C14A");
            c.fill_rect(cx + mm * 0.2, tt - cc * 0.03, mm * 0.28, (ii * 0.32).min(cc * 0.05));
        }
        c.set_fill_style("#C9505A");
        c.begin_path();
        c.ellipse(cx, tt + ii * 0.85, mm * 0.55, ii * 0.35, 0.0, 0.0, PI * 2.0, false);
        c.fill();
        c.restore();
        for e in -2..=2 {
            let ef = e as f32;
            stroke(
                c,
                &[[cx + ef * mm * 0.3, tt - cc * 0.03], [cx + ef * mm * 0.3, tt - cc * 0.03 + (ii * 0.3).min(cc * 0.045)]],
                st(1.4, r + 62.0 + e as f64).color(HATCH),
            );
        }
    }
    let hc = hair_col;
    match t.beard {
        "stubble" => stipple(c, &g, -l * 0.3, x, l * 0.85, cc * 0.45, 140, 1.6, "rgba(23,11,8,0.55)", r + 70.0),
        "walrus" => {
            let ii = [
                [cx - mm * 1.5, tt + cc * 0.02],
                [cx - mm * 0.9, x + cc * 0.07],
                [cx, x + cc * 0.1],
                [cx + mm * 1.1, x + cc * 0.07],
                [cx + mm * 1.6, tt + cc * 0.04],
                [cx + mm * 1.2, tt + cc * 0.1],
                [cx + mm * 0.6, tt + cc * 0.06],
                [cx, tt + cc * 0.09],
                [cx - mm * 0.7, tt + cc * 0.06],
                [cx - mm * 1.2, tt + cc * 0.1],
            ];
            let fz = ze(c, &ii, hc, st(3.4, r + 71.0));
            hatch(c, Some(&fz), cx - mm * 1.6, x, mm * 3.2, cc * 0.2, 26, Hatch { len: 12.0, angle: 1.4, color: "rgba(23,11,8,0.5)", seed: r + 72.0, ..hatch_opts(0.0) });
        }
        "pencil" => stroke(c, &[[cx - mm * 0.9, tt - cc * 0.04], [cx, tt - cc * 0.055], [cx + mm * 0.95, tt - cc * 0.045]], st(4.5, r + 73.0)),
        "full" => {
            let ii = [[-l * 0.46, -cc * 0.02], [-l * 0.3, cc * 0.46], [l * 0.1, cc * 0.66], [l * 0.44, cc * 0.44], [l * 0.52, cc * 0.12], [cx + mm, tt + cc * 0.06], [cx - mm, tt + cc * 0.06], [-l * 0.2, cc * 0.08]];
            ze(c, &ii, hc, st(3.6, r + 74.0));
        }
        _ => {}
    }
    hair(c, t, l, cc, hc, r, s);
}

/// `bpe`: hair and hat.
fn hair(c: &mut Canvas, t: &Look, n: f32, s: f32, i: &str, a: f64, pal: &Pal) {
    let r = -s * 0.5;
    let o = st(3.8, a + 80.0);
    match t.hair {
        "slick" => {
            ze(c, &[[-n * 0.52, s * 0.05], [-n * 0.5, -s * 0.4], [-n * 0.1, -s * 0.58], [n * 0.34, -s * 0.5], [n * 0.4, -s * 0.3], [n * 0.05, -s * 0.36], [-n * 0.3, -s * 0.25], [-n * 0.4, s * 0.05]], i, o);
            for l in 0..5 {
                let lf = l as f32;
                stroke(
                    c,
                    &[[-n * 0.42 + lf * n * 0.14, -s * 0.5], [-n * 0.3 + lf * n * 0.15, -s * 0.4], [-n * 0.35 + lf * n * 0.14, -s * 0.28]],
                    st(1.6, a + 81.0 + l as f64).color("rgba(255,255,255,0.25)"),
                );
            }
        }
        "mullet" => {
            ze(c, &[[-n * 0.56, s * 0.4], [-n * 0.52, -s * 0.35], [-n * 0.05, -s * 0.58], [n * 0.38, -s * 0.46], [n * 0.36, -s * 0.3], [-n * 0.2, -s * 0.3], [-n * 0.36, s * 0.0], [-n * 0.42, s * 0.42]], i, o);
        }
        "horseshoe" => {
            ze(c, &[[-n * 0.56, s * 0.08], [-n * 0.52, -s * 0.24], [-n * 0.36, -s * 0.3], [-n * 0.4, -s * 0.05], [-n * 0.44, s * 0.1]], i, o);
            ze(c, &[[n * 0.42, -s * 0.26], [n * 0.5, -s * 0.12], [n * 0.46, -s * 0.02], [n * 0.38, -s * 0.14]], i, St { seed: a + 82.0, ..o });
            stroke(c, &[[-n * 0.1, -s * 0.42], [n * 0.1, -s * 0.44]], st(1.8, a + 83.0).color(HATCH));
        }
        "buzz" => {
            // Half ellipse (top half) as the clip and stipple area.
            let l: Vec<Pt> = (0..=24).map(|k| {
                let ang = PI + k as f32 / 24.0 * PI;
                [ang.cos() * n * 0.54, -s * 0.25 + ang.sin() * s * 0.32]
            }).collect();
            c.save();
            c.begin_path();
            c.move_to(l[0][0], l[0][1]);
            for q in &l[1..] {
                c.line_to(q[0], q[1]);
            }
            c.close_path();
            c.clip();
            c.set_fill_style(i);
            c.set_global_alpha(0.55);
            c.fill_rect(-n, r - 20.0, n * 2.0, s * 0.35);
            c.restore();
            stipple(c, &l, -n * 0.5, r, n, s * 0.3, 120, 1.5, "rgba(23,11,8,0.5)", a + 84.0);
        }
        "curly" => {
            for l in 0..9 {
                let lf = l as f32;
                ze(c, &ov(-n * 0.44 + lf * n * 0.11, -s * 0.42 + lf.sin() * 10.0, n * 0.1, s * 0.09, 9), i, st(3.0, a + 85.0 + l as f64));
            }
        }
        "bob" => {
            ze(c, &[[-n * 0.6, s * 0.3], [-n * 0.58, -s * 0.36], [-n * 0.1, -s * 0.6], [n * 0.44, -s * 0.44], [n * 0.5, -s * 0.1], [n * 0.2, -s * 0.3], [-n * 0.3, -s * 0.28], [-n * 0.4, s * 0.1], [-n * 0.32, s * 0.34]], i, o);
        }
        "bowl" => {
            ze(c, &[[-n * 0.56, -s * 0.02], [-n * 0.5, -s * 0.4], [0.0, -s * 0.58], [n * 0.48, -s * 0.4], [n * 0.52, -s * 0.12], [n * 0.1, -s * 0.16], [-n * 0.4, -s * 0.12]], i, o);
        }
        "tufts" => {
            for l in [-1.0f32, 1.0] {
                for k in 0..4 {
                    let kf = k as f32;
                    stroke(
                        c,
                        &[[l * n * 0.42, -s * 0.12 + kf * 8.0], [l * n * (0.55 + kf * 0.03), -s * (0.24 + kf * 0.04)]],
                        st(5.0, a + 90.0 + k as f64).color(if i == "#F7F2E8" { "#E8E2DA" } else { i }),
                    );
                }
            }
        }
        "bun" => {
            ze(c, &ov(-n * 0.1, -s * 0.62, n * 0.2, s * 0.14, 10), i, St { seed: a + 95.0, ..o });
            ze(c, &[[-n * 0.54, s * 0.06], [-n * 0.52, -s * 0.34], [-n * 0.05, -s * 0.54], [n * 0.42, -s * 0.4], [n * 0.46, -s * 0.16], [n * 0.06, -s * 0.3], [-n * 0.36, -s * 0.18], [-n * 0.42, s * 0.08]], i, o);
        }
        _ => {}
    }
    match t.hat {
        "cap" => {
            let l = color(pal, t.hat_color, "#C8423A");
            let cc = ze(c, &[[-n * 0.54, -s * 0.24], [-n * 0.46, -s * 0.5], [0.0, -s * 0.64], [n * 0.42, -s * 0.5], [n * 0.5, -s * 0.28]], l, o);
            shadow(c, &cc, &shade(l, -0.25), -n * 0.2, -s, -n * 0.4, 0.0);
            ze(c, &[[n * 0.3, -s * 0.3], [n * 0.78, -s * 0.26], [n * 0.74, -s * 0.2], [n * 0.3, -s * 0.22]], &shade(l, -0.15), St { seed: a + 97.0, ..o });
        }
        "cowboy" => {
            let l = color(pal, t.hat_color, "#7A4A2C");
            ze(c, &[[-n * 0.95, -s * 0.28], [-n * 0.5, -s * 0.4], [n * 0.5, -s * 0.4], [n * 0.95, -s * 0.3], [n * 0.7, -s * 0.22], [0.0, -s * 0.28], [-n * 0.7, -s * 0.2]], &shade(l, -0.1), o);
            let cc = ze(c, &[[-n * 0.42, -s * 0.36], [-n * 0.36, -s * 0.74], [0.0, -s * 0.66], [n * 0.36, -s * 0.76], [n * 0.42, -s * 0.36]], l, St { seed: a + 98.0, ..o });
            shadow(c, &cc, &shade(l, -0.25), -n * 0.1, -s, -n * 0.3, 0.0);
            c.set_fill_style(INK);
            c.fill_rect(-n * 0.42, -s * 0.44, n * 0.84, 12.0);
        }
        "beanie" => {
            let l = color(pal, t.hat_color, "#3E5BB8");
            ze(c, &[[-n * 0.54, -s * 0.2], [-n * 0.44, -s * 0.52], [0.0, -s * 0.66], [n * 0.44, -s * 0.52], [n * 0.54, -s * 0.2]], l, o);
        }
        _ => {}
    }
}

/// What a cast member does in a frame (`vpe` input).
pub struct Actor<'a> {
    pub name: &'a str,
    pub mv: &'a str,
    pub from: Option<&'a str>,
    pub local: f32,
    pub t: f32,
    pub talk: f32,
    pub prop: Option<&'a str>,
}

/// `vpe(e, actor, palette, zoom)`: a full cast member standing at the origin.
pub fn draw_actor(c: &mut Canvas, t: &Actor, n: &Pal, zoom: f32) {
    set_zoom(zoom);
    let i = look(t.name);
    let a = build(i.build);
    let r = name_hash(t.name) as f64;
    let o = pose(t.from.unwrap_or(t.mv));
    let l = animate(&blend(&o, &pose(t.mv), spring(t.local)), t.mv, t.t, (r * 10.0) as f32);
    let face = face_at(t.mv, t.local, (r * 100.0) as f32 + t.mv.len() as f32);
    let h = color(n, i.top_color, "#888");
    let u = color(n, i.pants, "#888");
    let f = color(n, i.hair_color, INK);
    let p = n.skin_dark;
    c.set_fill_style("rgba(30,14,40,0.28)");
    c.begin_path();
    c.ellipse(0.0, 6.0, a.torso_w * 0.62, 26.0, 0.0, 0.0, PI * 2.0, false);
    c.fill();
    let m = -a.legs + l.bob * 0.3;
    let g = (a.torso_w * 0.32).max(70.0);
    for side in [-1.0f32, 1.0] {
        let ff = side * a.torso_w * 0.2;
        let pp = ze(c, &limb(&[[ff, m], [ff + side * 8.0, m * 0.5], [ff + side * 4.0, -30.0]], g, 0.8), u, st(4.0, r + side as f64));
        shadow(c, &pp, &shade(u, -0.22), ff - 40.0, m, ff - 30.0, 0.0);
        if u == "#4F6FA8" {
            hatch(c, Some(&pp), ff - g, m, g * 2.0, -m, 10, Hatch { len: 10.0, color: "rgba(255,255,255,0.35)", seed: r + 5.0 + side as f64, ..hatch_opts(0.0) });
        }
        ze(c, &[[ff - g * 0.5, -36.0], [ff + g * 0.7, -40.0], [ff + g * 1.05, -12.0], [ff + g * 0.9, 6.0], [ff - g * 0.55, 6.0]], "#2B1A16", st(3.6, r + 8.0 + side as f64));
    }
    c.save();
    c.translate(0.0, m);
    c.rotate(l.lean);
    let w = 1.0 + (t.t * 2.2 + r as f32).sin() * 0.012 + if t.mv == "anger" { (t.t * 4.0).sin().abs() * 0.03 } else { 0.0 };
    let y = a.torso_w;
    let b = a.torso_h * w;
    let v = -b - l.shrug * 0.4;
    let x = [-y * 0.4, v + 30.0 - l.shrug];
    let k = [y * 0.4, v + 30.0 - l.shrug];
    let sleeves = i.top != "tank";
    let tcol = if i.top == "vest" { n.pale } else { h };
    let long_sleeve = matches!(i.top, "suit" | "jacket" | "hoodie");
    let draw_arm = |c: &mut Canvas, sh: [f32; 2], pose: &Arm, front: bool| {
        let (ne, eh) = arm(sh, pose, a.lu, a.lf);
        let j = a.arm;
        if sleeves {
            let z = ze(c, &limb(&[sh, ne], j * 1.12, 0.92), tcol, st(4.0, r + if front { 20.0 } else { 30.0 }));
            shadow(c, &z, &shade(tcol, -0.22), sh[0] - 60.0, sh[1], ne[0] - 60.0, ne[1]);
            if !i.pattern.is_empty() && i.top != "vest" {
                pattern(c, &z, i.pattern, color(n, i.pattern_color, "#888"), sh[0] - 200.0, sh[1] - 100.0, 400.0, 400.0, r);
            }
            let hh = ze(
                c,
                &limb(&[ne, eh], j * if long_sleeve { 1.0 } else { 0.88 }, 0.85),
                if long_sleeve { tcol } else { n.skin },
                st(4.0, r + if front { 21.0 } else { 31.0 }),
            );
            shadow(c, &hh, if front { n.skin_lit } else { p }, ne[0] - 50.0, ne[1], eh[0] - 50.0, eh[1]);
            if i.hairy {
                hatch(
                    c,
                    Some(&hh),
                    ne[0].min(eh[0]) - j,
                    ne[1].min(eh[1]) - j,
                    (eh[0] - ne[0]).abs() + j * 2.0,
                    (eh[1] - ne[1]).abs() + j * 2.0,
                    26,
                    Hatch { len: 12.0, seed: r + 22.0, w: 1.6, ..hatch_opts(0.0) },
                );
            }
        } else {
            let z = ze(c, &limb(&[sh, ne, eh], j * 1.05, 0.85), n.skin, st(4.0, r + if front { 23.0 } else { 33.0 }));
            shadow(c, &z, p, sh[0] - 60.0, sh[1], eh[0] - 60.0, eh[1]);
            if i.hairy {
                hatch(
                    c,
                    Some(&z),
                    sh[0].min(eh[0]) - j,
                    sh[1].min(eh[1]) - j,
                    (eh[0] - sh[0]).abs() + j * 2.0,
                    (eh[1] - sh[1]).abs() + j * 2.0,
                    40,
                    Hatch { len: 12.0, seed: r + 24.0, w: 1.6, ..hatch_opts(0.0) },
                );
            }
        }
        let ang = (eh[1] - ne[1]).atan2(eh[0] - ne[0]) - PI / 2.0;
        let skin = if front { n.skin.to_string() } else { shade(n.skin, -0.06) };
        hand(c, eh, ang, j * 0.62 + 18.0, &skin, if front { n.skin_lit } else { p }, l.fist && !front, i.ring && front, r + if front { 40.0 } else { 50.0 });
    };
    draw_arm(c, k, &l.back, false);
    let mm = a.belly;
    let cpts = [
        [-y * 0.42, v + 10.0],
        [0.0, v - 6.0],
        [y * 0.42, v + 10.0],
        [y * (0.5 + mm), -b * 0.45],
        [y * (0.46 + mm * 0.8), -b * 0.12],
        [y * 0.36, 0.0],
        [-y * 0.36, 0.0],
        [-y * (0.46 + mm * 0.6), -b * 0.12],
        [-y * (0.5 + mm * 0.6), -b * 0.45],
    ];
    let torso = ze(c, &cpts, if i.top == "tank" { n.skin } else { h }, st(4.6, r + 60.0));
    if i.top == "tank" {
        let ii = ze(
            c,
            &[[-y * 0.3, v + 6.0], [-y * 0.14, v + 70.0], [y * 0.14, v + 70.0], [y * 0.3, v + 6.0], [y * (0.5 + mm), -b * 0.45], [y * 0.36, 0.0], [-y * 0.36, 0.0], [-y * (0.5 + mm * 0.6), -b * 0.45]],
            h,
            st(4.0, r + 61.0),
        );
        shadow(c, &ii, &shade(h, -0.18), -y * 0.1, v, -y * 0.5, 0.0);
        if i.hairy {
            hatch(c, Some(&torso), -y * 0.2, v + 10.0, y * 0.4, 70.0, 22, Hatch { len: 12.0, seed: r + 62.0, w: 1.6, ..hatch_opts(0.0) });
        }
    } else {
        pattern(c, &torso, i.pattern, color(n, i.pattern_color, "#888"), -y, v - 20.0, y * 2.0, b + 40.0, r);
        shadow(c, &torso, "rgba(40,18,50,0.22)", -y * 0.05, v, -y * 0.45, 0.0);
    }
    c.save();
    c.begin_path();
    c.move_to(torso[0][0], torso[0][1]);
    for q in &torso[1..] {
        c.line_to(q[0], q[1]);
    }
    c.close_path();
    c.clip();
    match i.top {
        "suit" => {
            ze(c, &[[-y * 0.16, v], [y * 0.16, v], [y * 0.04, -b * 0.45], [-y * 0.04, -b * 0.45]], n.pale, st(3.0, r + 63.0));
            ze(c, &[[-y * 0.03, v + 18.0], [y * 0.03, v + 18.0], [y * 0.05, -b * 0.5], [0.0, -b * 0.42], [-y * 0.05, -b * 0.5]], n.accent2, st(3.0, r + 64.0));
            stroke(c, &[[-y * 0.18, v], [-y * 0.02, -b * 0.42]], st(3.4, r + 65.0));
            stroke(c, &[[y * 0.18, v], [y * 0.02, -b * 0.42]], st(3.4, r + 66.0));
        }
        "shirt" | "cardigan" | "jacket" => {
            stroke(c, &[[y * 0.02, v + 12.0], [y * 0.03, -10.0]], st(3.0, r + 67.0));
            for k2 in 0..4 {
                let yy = v + 60.0 + k2 as f32 * (b * 0.2);
                c.set_fill_style("#F5EEDD");
                c.begin_path();
                c.arc(y * 0.07, yy, 7.0, 0.0, PI * 2.0, false);
                c.fill();
                stroke(c, &ov(y * 0.07, yy, 7.0, 7.0, 8), st(1.6, r + 68.0 + k2 as f64).closed());
            }
            stroke(c, &[[-y * 0.2, v + 4.0], [0.0, v + 50.0], [y * 0.2, v + 4.0]], st(3.4, r + 72.0));
        }
        "hoodie" => {
            stroke(c, &[[-y * 0.06, v + 20.0], [-y * 0.08, v + 110.0]], st(3.0, r + 73.0));
            stroke(c, &[[y * 0.08, v + 20.0], [y * 0.1, v + 110.0]], st(3.0, r + 74.0));
            stroke(c, &[[-y * 0.25, -b * 0.32], [y * 0.25, -b * 0.32], [y * 0.2, -b * 0.12], [-y * 0.2, -b * 0.12]], st(3.0, r + 75.0).closed());
        }
        "vest" => stroke(c, &[[-y * 0.26, v + 4.0], [0.0, v + 90.0], [y * 0.26, v + 4.0]], st(3.4, r + 76.0)),
        _ => {}
    }
    c.set_fill_style("#4A2C1C");
    c.fill_rect(-y, -46.0, y * 2.0, 34.0);
    stroke(c, &[[-y * 0.6, -46.0], [y * 0.6, -44.0]], st(2.4, r + 77.0).flat());
    c.restore();
    if i.build == "huge" || i.build == "big" {
        let ii = ze(c, &ov(y * 0.04, -30.0, 46.0, 28.0, 10), "#D7D2C8", st(3.0, r + 78.0));
        shadow(c, &ii, "#A8A296", -10.0, -60.0, 40.0, 0.0);
        sparkle(c, y * 0.04 + 18.0, -42.0, 12.0, t.t);
    }
    if i.chain {
        stroke(c, &[[-y * 0.18, v + 10.0], [0.0, v + 120.0], [y * 0.18, v + 10.0]], st(6.0, r + 79.0).color("#E0A82E"));
        sparkle(c, 10.0, v + 112.0, 14.0, t.t);
    }
    c.save();
    c.translate(l.push * 0.6, v - a.head_h * 0.36 + l.push * 0.1);
    c.rotate(l.tilt);
    head(c, &i, &a, n, &face, t.talk, r, f);
    c.restore();
    draw_arm(c, x, &l.front, true);
    if let Some(pk) = t.prop {
        let (_, ib) = arm(k, &l.back, a.lu, a.lf);
        let (_, fb) = arm(x, &l.front, a.lu, a.lf);
        let at = if t.mv == "hold" || t.mv == "dig" {
            [(ib[0] + fb[0]) / 2.0, (ib[1] + fb[1]) / 2.0]
        } else if t.mv == "phone" {
            ib
        } else {
            fb
        };
        prop(c, pk, at[0], at[1] + 30.0, 0.85, t.t, n);
    }
    c.restore();
}
