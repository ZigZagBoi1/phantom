//! `tv` scene — TV story: glowing vector line-art on an old CRT (phosphor
//! colours, bloom, scanlines, static between channels, switch-off at the end).
//! Port of `xme`.

use std::f32::consts::PI;
use std::sync::OnceLock;

use tiny_skia::Pixmap;

use super::ink::toon;
use super::kit::{self, Beat};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset, H, W};

pub struct Tv;

const BN: f32 = 1340.0;
const RV: f32 = 0.5;
const SETS: [&str; 9] = ["city", "room", "road", "desert", "space", "office", "ocean", "mountains", "studio"];
const MOVES: [&str; 17] = ["idle", "talk", "walk", "run", "jump", "shock", "happy", "sad", "think", "point", "sit", "type", "phone", "wave", "shrug", "fall", "dance"];
const PROPS: [&str; 15] = ["coin", "cash", "phone", "letter", "laptop", "chart", "clock", "key", "bag", "heart", "star", "cup", "card", "lock", "bulb"];
const CAST: [&str; 6] = ["neo", "vee", "rex", "ada", "max", "kai"];

struct Ph {
    main: &'static str,
    dim: &'static str,
    hot: &'static str,
    set: &'static str,
    bg: &'static str,
}

fn phosphor(n: &str) -> Ph {
    match n {
        "green" => Ph { main: "#5CFF8A", dim: "#1E8A44", hot: "#D8FFE2", set: "#2FCB63", bg: "#020A05" },
        "amber" => Ph { main: "#FFB13D", dim: "#8A5A12", hot: "#FFF0D0", set: "#E08F22", bg: "#0A0602" },
        "cyan" => Ph { main: "#5CE8FF", dim: "#1C6C80", hot: "#E0FBFF", set: "#3AB8D8", bg: "#02070A" },
        _ => Ph { main: "#7FE8FF", dim: "#2C4C8A", hot: "#FFFFFF", set: "#4A7CFF", bg: "#03040C" },
    }
}

struct Look {
    mark: &'static str,
    hue: &'static str,
    h: f32,
}

fn look(n: &str) -> Look {
    let l = |mark, hue, h| Look { mark, hue, h };
    match n {
        "vee" => l("ponytail", "#FF5FD2", 0.94),
        "rex" => l("glasses", "#7CFF6B", 1.08),
        "ada" => l("bun", "#FFC24D", 0.92),
        "max" => l("hat", "#FF7A4D", 1.04),
        "kai" => l("phones", "#B48CFF", 1.0),
        _ => l("cap", "#4DF2FF", 1.0),
    }
}

fn wo(x: f32) -> f32 {
    toon::hash(x as f64)
}

/// `Hn`: a glowing polyline.
fn hn(e: &mut Canvas, col: &str, w: f32, pts: &[[f32; 2]], closed: bool) {
    e.begin_path();
    for (o, p) in pts.iter().enumerate() {
        if o == 0 { e.move_to(p[0], p[1]) } else { e.line_to(p[0], p[1]) }
    }
    if closed {
        e.close_path();
    }
    e.set_stroke_style(col);
    e.set_line_width(w * 1.6);
    e.set_line_cap("round");
    e.set_line_join("round");
    e.stroke();
}

/// `Pi`: a circle, filled or outlined.
fn pi(e: &mut Canvas, col: &str, w: f32, x: f32, y: f32, r: f32, fill: bool) {
    e.begin_path();
    e.arc(x, y, r.max(0.1), 0.0, PI * 2.0, false);
    if fill {
        e.set_fill_style(col);
        e.fill();
    } else {
        e.set_stroke_style(col);
        e.set_line_width(w * 1.6);
        e.stroke();
    }
}

/// `pme`: the set.
fn set(e: &mut Canvas, t: &Ph, n: &str, s: f32, i: f32) {
    let (a, r) = (t.set, t.dim);
    let o = |c: f32| -i * c;
    let ground = |e: &mut Canvas| hn(e, a, 4.0, &[[-300.0, BN], [W + 300.0, BN]], false);
    match n {
        "city" => {
            let mut c = -200.0 + o(0.4) % 160.0;
            let mut h = 0usize;
            while c < W + 200.0 {
                let f = 120.0 + (h % 3) as f32 * 40.0;
                let p = 360.0 + ((h * 137) % 5) as f32 * 90.0;
                hn(e, r, 3.0, &[[c, BN], [c, BN - p], [c + f, BN - p], [c + f, BN]], false);
                let mut m = BN - p + 40.0;
                while m < BN - 40.0 {
                    let mut g = c + 24.0;
                    while g < c + f - 20.0 {
                        if (g * 3.1 + m * 7.7 + (s * 0.7 + h as f32).floor()).sin() > 0.2 {
                            e.set_fill_style(a);
                            e.fill_rect(g, m, 14.0, 20.0);
                        }
                        g += 40.0;
                    }
                    m += 60.0;
                }
                c += f + 30.0;
                h += 1;
            }
            let u = (s * 90.0) % (W + 400.0) - 200.0;
            if (s * 2.0).floor() % 2.0 != 0.0 {
                pi(e, t.hot, 0.0, u, 300.0, 6.0, true);
            }
            ground(e);
        }
        "room" | "office" => {
            let w0 = 160.0 + o(0.3);
            hn(e, r, 3.0, &[[-200.0, 200.0], [w0, 300.0], [w0, BN - 120.0], [-200.0, BN + 60.0]], false);
            hn(e, r, 3.0, &[[w0, 300.0], [W + 200.0, 300.0]], false);
            hn(e, r, 3.0, &[[w0, BN - 120.0], [W + 200.0, BN - 120.0]], false);
            let c = 300.0 + o(0.5);
            hn(e, a, 4.0, &[[c, 420.0], [c + 260.0, 420.0], [c + 260.0, 720.0], [c, 720.0]], true);
            hn(e, r, 3.0, &[[c + 130.0, 420.0], [c + 130.0, 720.0]], false);
            pi(e, a, 3.0, c + 190.0, 500.0, 30.0, false);
            let h = if n == "office" { 2 } else { 1 };
            for u in 0..h {
                let f = 640.0 + u as f32 * 260.0 + o(0.7) - (h - 1) as f32 * 120.0;
                hn(e, a, 4.0, &[[f - 120.0, BN - 300.0], [f + 120.0, BN - 300.0]], false);
                hn(e, a, 4.0, &[[f - 100.0, BN - 300.0], [f - 100.0, BN - 120.0]], false);
                hn(e, a, 4.0, &[[f + 100.0, BN - 300.0], [f + 100.0, BN - 120.0]], false);
                hn(e, a, 4.0, &[[f - 70.0, BN - 480.0], [f + 70.0, BN - 480.0], [f + 70.0, BN - 360.0], [f - 70.0, BN - 360.0]], true);
                hn(e, r, 4.0, &[[f, BN - 360.0], [f, BN - 300.0]], false);
                for p in 0..3 {
                    let pf = p as f32;
                    let len = 40.0 + ((p * 37 + (s * 3.0).floor() as i64) % 50) as f32;
                    hn(e, r, 3.0, &[[f - 50.0, BN - 455.0 + pf * 25.0], [f - 50.0 + len, BN - 455.0 + pf * 25.0]], false);
                }
                if (s * 2.5).floor() % 2.0 != 0.0 {
                    e.set_fill_style(t.hot);
                    e.fill_rect(f + 20.0, BN - 405.0, 16.0, 22.0);
                }
            }
        }
        "road" | "desert" => {
            for u in 0..6 {
                let f = 560.0 + u as f32 * 40.0;
                let p = (48400.0 - (f - 780.0).powi(2)).max(0.0).sqrt();
                if f < 820.0 {
                    hn(e, if u % 2 == 1 { r } else { a }, 6.0, &[[W / 2.0 - p + o(0.1), f], [W / 2.0 + p + o(0.1), f]], false);
                }
            }
            if n == "desert" {
                hn(e, r, 3.0, &[[-100., 820.], [120., 680.], [260., 760.], [420., 630.], [580., 820.]], false);
            }
            hn(e, a, 4.0, &[[-200.0, 820.0], [W + 200.0, 820.0]], false);
            for u in -10..=10 {
                let uf = u as f32;
                hn(e, r, 3.0, &[[W / 2.0 + uf * 20.0 + o(0.05), 820.0], [W / 2.0 + uf * 260.0 + o(0.6), H + 200.0]], false);
            }
            for u in 0..10 {
                let f = (u as f32 / 10.0 + s * 0.35) % 1.0;
                let p = 820.0 + (H + 200.0 - 820.0) * f * f;
                hn(e, r, 3.0, &[[-200.0, p], [W + 200.0, p]], false);
            }
            if n == "road" {
                for u in 0..6 {
                    let f = (u as f32 / 6.0 + s * 0.6) % 1.0;
                    let p = 820.0 + (H - 820.0) * f * f;
                    let m = 6.0 + f * 30.0;
                    e.set_fill_style(a);
                    e.fill_rect(W / 2.0 - m / 2.0 + o(0.3) * f, p, m, 10.0 + f * 50.0);
                }
            }
        }
        "space" => {
            for c in 0..80 {
                let cf = c as f32;
                let h = wo(cf) * (W + 400.0) - 200.0 + o(0.1 + wo(cf + 3.0) * 0.3);
                let u = wo(cf + 1.0) * H * 0.8;
                if (s * (1.0 + wo(cf + 2.0) * 4.0) + cf).sin() > -0.4 {
                    e.set_fill_style(if wo(cf + 4.0) > 0.8 { t.hot } else { a });
                    e.fill_rect(h, u, 4.0, 4.0);
                }
            }
            pi(e, a, 4.0, 780.0 + o(0.2), 520.0, 140.0, false);
            e.save();
            e.translate(780.0 + o(0.2), 520.0);
            e.rotate(-0.3);
            e.scale(1.0, 0.25);
            pi(e, r, 12.0, 0.0, 0.0, 240.0, false);
            e.restore();
            e.begin_path();
            e.move_to(-200.0, BN);
            let mut c = -200.0;
            while c < W + 200.0 {
                e.line_to(c, BN - (c * 0.01 + 1.0).sin() * 20.0);
                c += 40.0;
            }
            e.set_stroke_style(a);
            e.set_line_width(4.0);
            e.stroke();
        }
        "ocean" => {
            pi(e, a, 4.0, 780.0 + o(0.1), 520.0, 90.0, false);
            for c in 0..7 {
                let cf = c as f32;
                let h = 760.0 + cf * cf * 14.0;
                e.begin_path();
                let mut u = -200.0;
                while u <= W + 200.0 {
                    e.line_to(u, h + (u * 0.012 + s * (1.4 + cf * 0.2) + cf).sin() * (6.0 + cf * 3.0));
                    u += 20.0;
                }
                e.set_stroke_style(if c % 2 == 1 { r } else { a });
                e.set_line_width(3.0 + cf * 0.6);
                e.stroke();
            }
            for c in 0..5 {
                let cf = c as f32;
                let dx = (s * 3.0 + cf).sin() * 20.0 + o(0.1);
                hn(e, t.hot, 3.0, &[[740.0 + dx, 790.0 + cf * 40.0], [820.0 + dx, 790.0 + cf * 40.0]], false);
            }
            ground(e);
        }
        "mountains" => {
            for (c, h, u, f) in [(0.2f32, r, 900.0f32, 300.0f32), (0.5, a, 1100.0, 260.0)] {
                e.begin_path();
                let mut p = -300.0f32;
                while p <= W + 300.0 {
                    e.line_to(p + o(c), u - (p * 0.007 + c * 9.0).sin().abs() * f - ((p / 90.0).floor() % 2.0) * 40.0);
                    p += 90.0;
                }
                e.set_stroke_style(h);
                e.set_line_width(4.0);
                e.stroke();
            }
            pi(e, a, 4.0, 240.0 + o(0.1), 380.0, 60.0, false);
            ground(e);
        }
        "studio" => {
            hn(e, a, 4.0, &[[140., 260.], [940., 260.], [940., 760.], [140., 760.]], true);
            e.begin_path();
            let mut c = 160.0f32;
            while c <= 920.0 {
                e.line_to(c, 510.0 + (c * 0.03 + s * 4.0).sin() * 80.0 * (c * 0.006).sin());
                c += 10.0;
            }
            e.set_stroke_style(r);
            e.set_line_width(4.0);
            e.stroke();
            kit::set_font(e, 54.0, 700, kit::family::MONO);
            e.set_text_align_str("center");
            e.set_fill_style(if (s * 1.5).floor() % 2.0 != 0.0 { t.hot } else { t.dim });
            e.fill_text("ON AIR", 540.0, 330.0);
            hn(e, a, 4.0, &[[60.0, BN - 260.0], [1020.0, BN - 260.0], [960.0, BN], [120.0, BN]], true);
        }
        _ => {}
    }
}

#[derive(Clone, Copy)]
struct Pose {
    ab: [f32; 2],
    af: [f32; 2],
    lb: [f32; 2],
    lf: [f32; 2],
    lean: f32,
    lift: f32,
}

/// `mme`.
fn pose(e: &str, t: f32, n: f32) -> Pose {
    let s = (n * 7.0).sin();
    let i = (n * 2.2).sin() * 0.04;
    let a = Pose { ab: [0.18 + i, 0.1], af: [-0.18 - i, -0.1], lb: [0.08, 0.0], lf: [-0.08, 0.0], lean: 0.0, lift: 0.0 };
    match e {
        "talk" => Pose { af: [-1.1 - (n * 5.0).sin() * 0.4, -1.4], ab: [0.3, 0.2], ..a },
        "walk" => Pose { ab: [s * 0.5, -0.3], af: [-s * 0.5, -0.3], lb: [s * 0.5, s.max(0.0) * 0.6], lf: [-s * 0.5, (-s).max(0.0) * 0.6], ..a },
        "run" => {
            let r = (n * 12.0).sin();
            Pose { ab: [r * 1.1, -1.4], af: [-r * 1.1, -1.4], lb: [r * 0.9, r.max(0.0) * 1.4], lf: [-r * 0.9, (-r).max(0.0) * 1.4], lean: 0.18, ..a }
        }
        "jump" => Pose { ab: [2.6, 0.2], af: [-2.6, -0.2], lb: [0.5, 1.2], lf: [-0.2, 1.0], lift: (kit::clamp01(t / 0.7) * PI).sin() * 200.0, ..a },
        "shock" => Pose {
            ab: [2.4, 0.6],
            af: [-2.4, -0.6],
            lb: [0.3, 0.0],
            lf: [-0.3, 0.0],
            lean: -0.12,
            lift: if t < 0.3 { (t / 0.3 * PI).sin() * 60.0 } else { 0.0 },
        },
        "happy" | "dance" => Pose {
            ab: [2.5 + s * 0.3, 0.3],
            af: [-2.5 + s * 0.3, -0.3],
            lb: [0.2 + s.max(0.0) * 0.5, s.max(0.0) * 0.8],
            lf: [-0.2 - (-s).max(0.0) * 0.5, (-s).max(0.0) * 0.8],
            lift: s.abs() * 30.0,
            ..a
        },
        "sad" => Pose { ab: [0.05, 0.0], af: [-0.05, 0.0], lean: 0.22, ..a },
        "think" => Pose { af: [-0.6, -2.6], ab: [0.5, 1.4], ..a },
        "point" => Pose { af: [-1.57, 0.0], ..a },
        "sit" => Pose { lb: [1.5, -1.5], lf: [1.4, -1.4], lift: -70.0, ..a },
        "type" => Pose { ab: [-0.6, -0.8 + (n * 20.0).sin() * 0.15], af: [-0.8, -0.9 + (n * 22.0).cos() * 0.15], lb: [1.5, -1.5], lf: [1.4, -1.4], lift: -70.0, ..a },
        "phone" => Pose { af: [-0.3, -2.9], ab: [0.3, 0.2], ..a },
        "wave" => Pose { af: [-2.6, -0.4 + (n * 9.0).sin() * 0.5], ..a },
        "shrug" => Pose { ab: [0.7, -1.7], af: [-0.7, 1.7], ..a },
        _ => a,
    }
}

struct Actor<'a> {
    look: Look,
    color: &'a str,
    hot: &'a str,
    mv: &'a str,
    local: f32,
    t: f32,
    talk: f32,
    facing: f32,
    prop: Option<&'a toon::Prop>,
}

/// `gme`: a line-art character at x = `t`, scale `n`.
fn actor(e: &mut Canvas, t: f32, n: f32, s: &Actor) {
    let (i, a, r, o, l) = (&s.look, s.mv, s.local, s.t, s.color);
    let c = s.facing;
    if a == "fall" && r > 0.25 {
        hn(e, l, 7.0, &[[t - n * 130.0, BN - 14.0], [t + n * 90.0, BN - 14.0]], false);
        pi(e, l, 6.0, t - n * 170.0, BN - n * 40.0, n * 40.0, false);
        for j in 0..3 {
            let ll = o * 4.0 + j as f32 * PI * 2.0 / 3.0;
            pi(e, s.hot, 0.0, t - n * 170.0 + ll.cos() * 70.0 * n, BN - n * 110.0 + ll.sin() * 18.0 * n, 7.0, true);
        }
        return;
    }
    let h = pose(a, r, o);
    let u = i.h;
    let f = n * 92.0 * u;
    let p = n * 74.0 * u;
    let m = n * 150.0 * u;
    let g = BN - f * 2.0 - h.lift;
    let w = [t, g];
    let y = [t + (h.lean * c).sin() * m, g - h.lean.cos() * m];
    let b = |j: [f32; 2], [ll, z]: [f32; 2], hh: f32| -> [[f32; 2]; 3] {
        let gg = [j[0] + ll.sin() * hh * c, j[1] + ll.cos() * hh];
        let jj = [gg[0] + (ll + z).sin() * hh * c, gg[1] + (ll + z).cos() * hh];
        [j, gg, jj]
    };
    let v = n * 46.0;
    e.save();
    e.translate(w[0], w[1]);
    e.rotate(h.lean * c);
    e.begin_path();
    e.round_rect(-v, -m, v * 2.0, m + n * 10.0, v * 0.9);
    e.set_stroke_style(l);
    e.set_line_width(6.0);
    e.stroke();
    e.restore();
    let x = [y[0], y[1] + n * 26.0];
    let k = b(x, h.ab, p);
    let sa = b(x, h.af, p);
    let tl = b(w, h.lb, f);
    let al = b(w, h.lf, f);
    for j in [tl, al] {
        hn(e, l, 7.0, &j, false);
        hn(e, l, 7.0, &[j[2], [j[2][0] + c * 30.0 * n, j[2][1]]], false);
    }
    hn(e, l, 6.0, &k, false);
    hn(e, l, 6.0, &sa, false);
    pi(e, l, 0.0, k[2][0], k[2][1], n * 9.0, true);
    pi(e, l, 0.0, sa[2][0], sa[2][1], n * 9.0, true);
    let mm = n * 52.0;
    let cc = [y[0] + c * 4.0 * n, y[1] - mm - n * 6.0];
    pi(e, l, 6.0, cc[0], cc[1], mm, false);
    let blink = (o + u * 2.0) % 3.3 < 0.12;
    let ix = cc[0] + c * 16.0 * n;
    let fy = cc[1] - n * 8.0;
    for j in [-1.0f32, 1.0] {
        if blink || a == "happy" {
            hn(e, s.hot, 4.0, &[[ix + j * 16.0 * n - n * 7.0, fy], [ix + j * 16.0 * n + n * 7.0, fy]], false);
        } else {
            pi(e, s.hot, 0.0, ix + j * 16.0 * n, fy, (if a == "shock" { 10.0 } else { 6.0 }) * n, true);
        }
    }
    let py = cc[1] + n * 24.0;
    let nn = s.talk.max(if a == "shock" { 0.8 } else { 0.0 });
    e.begin_path();
    if nn > 0.15 {
        e.ellipse(ix, py, n * 14.0, n * 4.0 + nn * 12.0 * n, 0.0, 0.0, PI * 2.0, false);
    } else if a == "sad" {
        e.arc(ix, py + n * 14.0, n * 14.0, PI * 1.2, PI * 1.8, false);
    } else {
        e.arc(ix, py - n * 10.0, n * 16.0, PI * 0.25, PI * 0.75, false);
    }
    e.set_stroke_style(s.hot);
    e.set_line_width(4.0);
    e.stroke();
    let ey = cc[1] - mm;
    match i.mark {
        "cap" => {
            e.begin_path();
            e.arc(cc[0], cc[1] - n * 8.0, mm + 2.0, PI, 0.0, false);
            e.set_stroke_style(l);
            e.set_line_width(7.0);
            e.stroke();
            hn(e, l, 7.0, &[[cc[0], cc[1] - n * 8.0], [cc[0] + c * (mm + n * 44.0), cc[1] - n * 8.0]], false);
        }
        "ponytail" => {
            e.begin_path();
            e.move_to(cc[0] - c * mm * 0.7, ey + n * 16.0);
            e.quadratic_curve_to(cc[0] - c * (mm + n * 60.0), ey + (o * 4.0).sin() * 10.0, cc[0] - c * (mm + n * 40.0), cc[1] + n * 30.0);
            e.set_stroke_style(l);
            e.set_line_width(7.0);
            e.stroke();
        }
        "glasses" => {
            for j in [-1.0f32, 1.0] {
                pi(e, l, 4.0, ix + j * 16.0 * n, fy, n * 13.0, false);
            }
        }
        "bun" => pi(e, l, 6.0, cc[0] - c * 10.0 * n, ey - n * 18.0, n * 22.0, false),
        "hat" => {
            hn(e, l, 7.0, &[[cc[0] - mm - n * 24.0, ey + n * 22.0], [cc[0] + mm + n * 24.0, ey + n * 22.0]], false);
            hn(e, l, 7.0, &[[cc[0] - mm * 0.7, ey + n * 22.0], [cc[0] - mm * 0.6, ey - n * 40.0], [cc[0] + mm * 0.6, ey - n * 40.0], [cc[0] + mm * 0.7, ey + n * 22.0]], false);
        }
        "phones" => {
            e.begin_path();
            e.arc(cc[0], cc[1], mm + n * 10.0, PI * 1.05, PI * 1.95, false);
            e.set_stroke_style(l);
            e.set_line_width(6.0);
            e.stroke();
            for j in [-1.0f32, 1.0] {
                e.begin_path();
                e.round_rect(cc[0] + j * (mm + n * 2.0) - n * 12.0, cc[1] - n * 20.0, n * 24.0, n * 44.0, n * 8.0);
                e.stroke();
            }
        }
        _ => {}
    }
    if a == "think" {
        let j = ((r * 2.5).floor() + 1.0).min(3.0) as i32;
        for ll in 0..j {
            let lf = ll as f32;
            pi(e, l, 4.0, cc[0] + c * (70.0 + lf * 36.0) * n, ey - (20.0 + lf * 40.0) * n, (8.0 + lf * 7.0) * n, false);
        }
    }
    if a == "shock" && r < 1.2 {
        for j in 0..8 {
            let ll = j as f32 * PI / 4.0;
            let z = mm + n * 30.0;
            let hh = z + n * 50.0 * (1.0 - r / 1.2);
            hn(e, s.hot, 4.0, &[[cc[0] + ll.cos() * z, cc[1] + ll.sin() * z], [cc[0] + ll.cos() * hh, cc[1] + ll.sin() * hh]], false);
        }
    }
    if a == "sad" {
        for j in 0..2 {
            let ll = (o * 0.8 + j as f32 * 0.5) % 1.0;
            pi(e, s.hot, 0.0, ix + c * 10.0 * n, fy + n * 20.0 + ll * 60.0 * n, n * 5.0 * (1.0 - ll), true);
        }
    }
    if a == "phone" {
        prop(e, "phone", false, sa[2][0] + c * 10.0 * n, sa[2][1] - n * 10.0, n * 0.8, o, l, s.hot);
    } else if a == "type" {
        prop(e, "laptop", false, t + c * 110.0 * n, g - n * 20.0, n * 1.1, o, l, s.hot);
    }
    if let Some(pp) = s.prop {
        prop(e, &pp.kind, pp.down, sa[2][0] + c * 40.0 * n, sa[2][1] - n * 30.0, n, o, l, s.hot);
    }
}

/// `Xb`: props.
#[allow(clippy::too_many_arguments)]
fn prop(e: &mut Canvas, t: &str, n: bool, s: f32, i: f32, a: f32, r: f32, o: &str, l: &str) {
    let c = |e: &mut Canvas, pts: &[[f32; 2]], closed: bool, w: f32| {
        let p: Vec<[f32; 2]> = pts.iter().map(|[x, y]| [s + x * a, i + y * a]).collect();
        hn(e, o, w, &p, closed);
    };
    match t {
        "coin" => {
            e.begin_path();
            e.ellipse(s, i, a * 38.0 * (r * 3.0).cos().abs() + 4.0, a * 38.0, 0.0, 0.0, PI * 2.0, false);
            e.set_stroke_style(l);
            e.set_line_width(5.0);
            e.stroke();
        }
        "cash" => {
            c(e, &[[-60., -30.], [60., -30.], [60., 30.], [-60., 30.]], true, 5.0);
            pi(e, o, 4.0, s, i, a * 16.0, false);
        }
        "phone" => {
            e.begin_path();
            e.round_rect(s - a * 26.0, i - a * 48.0, a * 52.0, a * 96.0, a * 10.0);
            e.set_stroke_style(o);
            e.set_line_width(5.0);
            e.stroke();
            if (r * 4.0).floor() % 2.0 != 0.0 {
                e.set_fill_style(l);
                e.fill_rect(s - a * 16.0, i - a * 34.0, a * 32.0, a * 56.0);
            }
        }
        "letter" | "card" => {
            c(e, &[[-56., -38.], [56., -38.], [56., 38.], [-56., 38.]], true, 5.0);
            if t == "letter" {
                c(e, &[[-56., -38.], [0., 4.], [56., -38.]], false, 5.0);
            } else {
                c(e, &[[-56., -14.], [56., -14.]], false, 8.0);
            }
        }
        "laptop" => {
            c(e, &[[-70., 0.], [-60., -90.], [60., -90.], [70., 0.]], true, 5.0);
            c(e, &[[-90., 0.], [90., 0.]], false, 6.0);
            for h in 0..3 {
                let hf = h as f32;
                let x2 = -14.0 + ((h * 23 + (r * 4.0).floor() as i64) % 60) as f32;
                c(e, &[[-44.0, -70.0 + hf * 20.0], [x2, -70.0 + hf * 20.0]], false, 3.0);
            }
        }
        "chart" => {
            c(e, &[[-90., -80.], [-90., 60.], [100., 60.]], false, 5.0);
            let u = kit::clamp01((r % 3.0) / 1.2);
            let mut h = vec![];
            for f in 0..=8 {
                if f as f32 / 8.0 > u {
                    break;
                }
                let ff = f as f32;
                let p = (if n { ff } else { 8.0 - ff }) * 14.0 + (ff * 2.3).sin() * 10.0 - 60.0;
                h.push([s + (-80.0 + ff * 22.0) * a, i + (p - 10.0) * a]);
            }
            if h.len() > 1 {
                hn(e, l, 6.0, &h, false);
            }
        }
        "clock" => {
            pi(e, o, 5.0, s, i, a * 50.0, false);
            c(e, &[[0., 0.], [0., -32.]], false, 5.0);
            hn(e, l, 5.0, &[[s, i], [s + (r * 4.0).cos() * 40.0 * a, i + (r * 4.0).sin() * 40.0 * a]], false);
        }
        "key" => {
            pi(e, o, 5.0, s - a * 40.0, i, a * 22.0, false);
            c(e, &[[-18., 0.], [60., 0.], [60., 18.]], false, 5.0);
            c(e, &[[44., 0.], [44., 14.]], false, 5.0);
        }
        "bag" => {
            c(e, &[[-50., -30.], [50., -30.], [64., 50.], [-64., 50.]], true, 5.0);
            kit::set_font(e, kit::js_round(a * 56.0), 700, kit::family::MONO);
            e.set_fill_style(l);
            e.set_text_align_str("center");
            e.fill_text("$", s, i + a * 32.0);
        }
        "heart" => {
            e.begin_path();
            e.move_to(s, i + a * 40.0);
            e.bezier_curve_to(s - a * 80.0, i - a * 10.0, s - a * 30.0, i - a * 60.0, s, i - a * 24.0);
            e.bezier_curve_to(s + a * 30.0, i - a * 60.0, s + a * 80.0, i - a * 10.0, s, i + a * 40.0);
            e.set_stroke_style(l);
            e.set_line_width(6.0);
            e.stroke();
        }
        "star" => {
            let h: Vec<[f32; 2]> = (0..10)
                .map(|u| {
                    let f = u as f32 * PI / 5.0 - PI / 2.0 + r;
                    let p = if u % 2 == 1 { 22.0 } else { 52.0 };
                    [s + f.cos() * p * a, i + f.sin() * p * a]
                })
                .collect();
            hn(e, l, 5.0, &h, true);
        }
        "cup" => {
            c(e, &[[-34., -40.], [34., -40.], [26., 40.], [-26., 40.]], true, 5.0);
            for h in 0..2 {
                let hf = h as f32;
                let u = (r * 0.7 + hf * 0.5) % 1.0;
                e.begin_path();
                e.move_to(s + (-10.0 + hf * 20.0) * a, i - a * 50.0 - u * 60.0 * a);
                e.quadratic_curve_to(s + (5.0 + hf * 20.0) * a, i - a * 70.0 - u * 60.0 * a, s + (-10.0 + hf * 20.0) * a, i - a * 90.0 - u * 60.0 * a);
                e.set_stroke_style(o);
                e.set_global_alpha(1.0 - u);
                e.set_line_width(3.0);
                e.stroke();
                e.set_global_alpha(1.0);
            }
        }
        "lock" => {
            c(e, &[[-40., -10.], [40., -10.], [40., 56.], [-40., 56.]], true, 5.0);
            e.begin_path();
            e.arc(s, i - a * 10.0, a * 28.0, PI, 0.0, false);
            e.set_stroke_style(o);
            e.set_line_width(5.0);
            e.stroke();
        }
        "bulb" => {
            pi(e, l, 5.0, s, i - a * 16.0, a * 36.0, false);
            c(e, &[[-16., 22.], [16., 22.], [12., 40.], [-12., 40.]], true, 5.0);
            for h in 0..6 {
                let u = h as f32 * PI / 3.0 + r;
                hn(e, l, 3.0, &[[s + u.cos() * 50.0 * a, i - a * 16.0 + u.sin() * 50.0 * a], [s + u.cos() * 66.0 * a, i - a * 16.0 + u.sin() * 66.0 * a]], false);
            }
        }
        _ => {}
    }
}

/// `yme`: 4×6 scanline tile.
fn scanline_tile() -> &'static Pixmap {
    static P: OnceLock<Pixmap> = OnceLock::new();
    P.get_or_init(|| {
        let mut c = Canvas::new(4, 6);
        c.set_fill_style("rgba(0,0,0,0.42)");
        c.fill_rect(0.0, 3.0, 4.0, 3.0);
        c.pix
    })
}

/// `vR`: the CRT glass (scanlines, roll bar, flicker, vignette, rounded mask, glare).
fn crt(e: &mut Canvas, t: f32) {
    e.set_fill_style(crate::canvas::pattern(scanline_tile()));
    e.fill_rect(0.0, 0.0, W, H);
    let s = H - (t * 260.0) % (H + 400.0);
    e.set_fill_style(crate::canvas::linear_gradient(0.0, s - 200.0, 0.0, s + 200.0, &[(0.0, "rgba(255,255,255,0)"), (0.5, "rgba(255,255,255,0.05)"), (1.0, "rgba(255,255,255,0)")]));
    e.fill_rect(0.0, s - 200.0, W, 400.0);
    let a = wo((t * 30.0).floor()) * 0.05;
    e.set_fill_style(format!("rgba(0,0,0,{a})"));
    e.fill_rect(0.0, 0.0, W, H);
    e.set_fill_style(crate::canvas::radial_gradient(W / 2.0, H / 2.0, H * 0.28, W / 2.0, H / 2.0, H * 0.66, &[(0.0, "rgba(0,0,0,0)"), (1.0, "rgba(0,0,0,0.75)")]));
    e.fill_rect(0.0, 0.0, W, H);
    e.save();
    e.begin_path();
    e.rect(0.0, 0.0, W, H);
    e.round_rect(18.0, 18.0, W - 36.0, H - 36.0, 90.0);
    e.set_fill_style("#000000");
    e.fill_even_odd();
    e.restore();
    e.set_fill_style(crate::canvas::linear_gradient(0.0, 0.0, W, H * 0.4, &[(0.0, "rgba(255,255,255,0.05)"), (0.4, "rgba(255,255,255,0)")]));
    e.fill_rect(0.0, 0.0, W, H);
}

/// `I3`: TV static.
fn noise(e: &mut Canvas, t: f32, n: f32) {
    let s = (t * 30.0).floor();
    e.save();
    e.set_global_alpha(n.clamp(0.0, 1.0));
    let mut i = 0.0;
    while i < H {
        let a = (wo(s * 1000.0 + i) * 255.0).floor() as u8;
        e.set_fill_style(format!("rgb({a},{a},{a})"));
        e.fill_rect(0.0, i, W, 8.0);
        for r in 0..6 {
            let rf = r as f32;
            let o = wo(s * 77.0 + i * 3.0 + rf);
            e.set_fill_style(if o > 0.5 { "#FFFFFF" } else { "#000000" });
            e.fill_rect(wo(s + i + rf * 9.0) * W, i, 30.0 + o * 160.0, 8.0);
        }
        i += 8.0;
    }
    e.restore();
}

/// `xg`: glowing mono text.
fn glow(e: &mut Canvas, t: &str, n: f32, s: f32, i: f32, a: &str, align: &str) {
    kit::set_font(e, i, 600, kit::family::MONO);
    e.set_text_align_str(align);
    e.set_text_baseline_str("middle");
    e.save();
    e.set_shadow_color(a);
    e.set_shadow_blur(i * 0.5);
    e.set_fill_style(a);
    e.fill_text(t, n, s);
    e.restore();
    e.set_fill_style("#FFFFFF");
    let g = e.global_alpha();
    e.set_global_alpha(g * 0.55);
    e.fill_text(t, n, s);
    e.set_global_alpha(g);
}

/// `wme`: the typed caption.
fn captions(e: &mut Canvas, t: &Ph, n: &Beat, s: f32, wps: f32) {
    let a = toon::no_stars(&n.headline).trim().to_string();
    if a.is_empty() {
        return;
    }
    let r: Vec<&str> = a.split_whitespace().collect();
    let o = kit::word_times(n, &r, wps);
    let Some(l) = (0..r.len()).filter(|&m| s >= o[m]).last() else { return };
    let c = l / 3;
    let h = r[c * 3..=l].join(" ").to_uppercase();
    let u = if (s * 3.0).floor() % 2.0 != 0.0 { "_" } else { " " };
    kit::set_font(e, 70.0, 600, kit::family::MONO);
    let hw = e.measure_text(&format!("{h}_"));
    let f = ((W - 120.0) / hw.max(1.0)).min(1.0);
    let p = hw * f + 60.0;
    e.set_fill_style("rgba(0,0,0,0.62)");
    e.begin_path();
    e.round_rect((W - p) / 2.0, 1590.0 - f * 56.0, p, f * 112.0, 18.0);
    e.fill();
    glow(e, &format!("{h}{u}"), W / 2.0, 1590.0, f * 70.0, t.hot, "center");
}

fn place(beats: &[Beat], i: usize, field: &str) -> &'static str {
    let s = toon::sticky(beats, i, "set");
    let s = if s.is_empty() { field.to_string() } else { s };
    SETS.iter().find(|x| **x == s).copied().unwrap_or("city")
}

/// `vme`: the channel number of beat `t`.
fn channel(e: &[Beat], t: usize) -> f32 {
    let mut n = 3.0f32;
    for s in 1..=t {
        if let Some(i) = e[s].tags.iter().find_map(|a| a.strip_prefix("ch=")) {
            n = kit::js_number(&serde_json::Value::String(i.to_string()));
        } else if e[s].tags.iter().any(|a| a.starts_with("set=")) {
            n = n % 12.0 + 1.0 + (s % 3) as f32;
        }
    }
    n
}

fn draw_tv(e: &mut Canvas, fr: &kit::Frame, transparent: bool) {
    let n = fr.beats();
    if n.is_empty() {
        return;
    }
    let (i, r, s) = toon::current(&n, fr.t, fr.timing.body);
    let a = &n[i];
    let pf = fr.text("phosphor");
    let o = if ["green", "amber", "cyan", "color"].contains(&pf.as_str()) { pf } else { "color".into() };
    let l = phosphor(&o);
    if !transparent {
        e.set_fill_style(l.bg);
        e.fill_rect(0.0, 0.0, W, H);
    }
    let cset = fr.text("set");
    let h = place(&n, i, &cset);
    let u = if i > 0 { place(&n, i - 1, &cset) } else { h };
    let fswitch = i > 0 && (u != h || toon::has(&n[i - 1], "title"));
    if toon::has(a, "title") {
        let j = toon::no_stars(&a.headline).to_uppercase();
        if r > 0.25 {
            kit::set_font(e, 96.0, 600, kit::family::MONO);
            let mut y: Vec<String> = vec![];
            let mut ie = String::new();
            for de in j.split_whitespace() {
                let ce = if ie.is_empty() { de.to_string() } else { format!("{ie} {de}") };
                if e.measure_text(&ce) > W - 200.0 && !ie.is_empty() {
                    y.push(std::mem::replace(&mut ie, de.to_string()));
                } else {
                    ie = ce;
                }
            }
            if !ie.is_empty() {
                y.push(ie);
            }
            let mut ge = ((r - 0.25) * 26.0).floor() as i64;
            let len = y.len() as f32;
            for (ce, de) in y.iter().enumerate() {
                if ge > 0 {
                    let part: String = de.chars().take(ge as usize).collect();
                    glow(e, &part, W / 2.0, H / 2.0 - ((len - 1.0) / 2.0 - ce as f32) * 120.0, 96.0, l.main, "center");
                    ge -= de.chars().count() as i64 + 1;
                }
            }
        }
        if r < 0.3 {
            noise(e, s, (1.0 - r / 0.3) * 0.9);
        }
        crt(e, s);
        fr.set_light(false);
        return;
    }
    let cf = fr.text("cast");
    let p = toon::cast(if cf.is_empty() { "neo;vee" } else { &cf }, &CAST, "neo");
    let m = p.len();
    let g = toon::who(a).min(m - 1);
    let w = toon::has(a, "solo");
    let y: Vec<f32> = if m == 1 || w { vec![540.0] } else if m == 2 { vec![340.0, 740.0] } else { vec![230.0, 540.0, 850.0] };
    let b: Vec<f32> = (0..m).map(|k| if w { if k == g { 540.0 } else { -9999.0 } } else { y[k] }).collect();
    let x = match toon::shot(a) {
        Some(v) => v == "close",
        None => i % 3 == 1,
    };
    let k = toon::moves(&a.visual, m, g, &MOVES);
    let sp = toon::props(&a.b, &PROPS, true);
    let mut tc = Canvas::new((W * RV) as u32, (H * RV) as u32);
    tc.scale(RV, RV);
    let mm = 1.0 + kit::clamp01(r / a.dur.max(1.0)) * 0.05;
    let cz = (if x { 1.7 } else { 1.0 }) * mm;
    let fx = if b[g] > -1000.0 { b[g] } else { 540.0 };
    let iy = if x { BN - 420.0 } else { H * 0.5 };
    let shake = if toon::has(a, "shake") && r < 0.6 { (r * 70.0).sin() * 14.0 * (1.0 - r / 0.6) } else { 0.0 };
    let cam = kit::camera(a, r, kit::Rect::FRAME);
    if kit::camera_moved(&cam) {
        kit::apply_camera(&mut tc, &cam, kit::Rect::FRAME);
    }
    tc.translate(W / 2.0 + shake, H * 0.5);
    tc.scale(cz, cz);
    tc.translate(-(if x { fx } else { 540.0 + (fx - 540.0) * 0.2 }), -iy);
    let pan = (s * 0.25).sin() * 40.0 + i as f32 * 30.0;
    if !transparent {
        set(&mut tc, &l, h, s, pan);
    }
    let j = toon::no_stars(&a.headline);
    for wi in 0..m {
        if b[wi] < -1000.0 {
            continue;
        }
        let v = k[wi].as_str();
        let mut yy = b[wi];
        if v == "walk" || v == "run" {
            yy += (kit::clamp01(r / a.dur.max(0.6)) - 0.5) * if v == "run" { 340.0 } else { 180.0 };
        }
        let facing = if m > 1 && !w { if b[wi] < 540.0 { 1.0 } else { -1.0 } } else { 1.0 };
        let lk = look(&p[wi]);
        let col = if o == "color" { lk.hue } else { l.main };
        let talk = if v == "talk" { toon::talk_amount(&j, r, a, (toon::word_count(&j) as f32 / 3.0).max(0.5)) } else { 0.0 };
        let act = Actor { look: lk, color: col, hot: l.hot, mv: v, local: r, t: s + wi as f32 * 0.41, talk, facing, prop: toon::prop_for(&sp, wi, m, w, g) };
        actor(&mut tc, yy, 1.25, &act);
    }
    if let Some(lp) = sp.iter().find(|q| q.who >= m) {
        let jj = kit::ease_in_out(kit::clamp01(r / 0.4));
        prop(&mut tc, &lp.kind, lp.down, 540.0, 620.0, (0.6 + jj * 0.4) * 2.4, s, l.main, l.hot);
    }
    if toon::has(a, "rain") {
        for jn in 0..70 {
            let jf = jn as f32;
            let wx = wo(jf) * (W + 200.0) - 100.0;
            let vy = (wo(jf + 9.0) * H + s * 1300.0) % (H + 200.0) - 100.0;
            hn(&mut tc, l.dim, 3.0, &[[wx, vy], [wx - 6.0, vy + 40.0]], false);
        }
    }
    // Bloom: the JS drew the buffer with blur(34px) twice and blur(9px), additively.
    // The wide bloom is blurred at 1/8 scale (same look, a fraction of the cost).
    let mut wc = Canvas::new((W / 8.0) as u32, (H / 8.0) as u32);
    wc.draw_image(&tc.pix, 0.0, 0.0, W / 8.0, H / 8.0);
    let mut wide = wc.pix;
    crate::canvas::blur_pixmap(&mut wide, 34.0 / 8.0);
    let mut near = tc.pix.clone();
    crate::canvas::blur_pixmap(&mut near, 9.0 * RV);
    // All layers are additive, so they are summed at half resolution and scaled up once.
    let (hw, hh) = (W * RV, H * RV);
    let mut acc = Canvas::new(hw as u32, hh as u32);
    acc.set_composite("lighter");
    acc.draw_image(&wide, 0.0, 0.0, hw, hh);
    acc.draw_image(&wide, 0.0, 0.0, hw, hh);
    acc.draw_image(&near, 0.0, 0.0, hw, hh);
    acc.set_global_alpha(0.35);
    acc.draw_image(&tc.pix, -3.0 * RV, 0.0, hw, hh);
    acc.draw_image(&tc.pix, 3.0 * RV, 0.0, hw, hh);
    acc.set_global_alpha(1.0);
    acc.draw_image(&tc.pix, 0.0, 0.0, hw, hh);
    e.save();
    e.set_composite("lighter");
    e.draw_image(&acc.pix, 0.0, 0.0, W, H);
    e.restore();
    let z = toon::no_stars(&a.a).trim().to_uppercase();
    if !z.is_empty() {
        glow(e, &z, 90.0, 170.0, 50.0, l.main, "left");
    }
    let ch = channel(&n, i);
    if fswitch && r < 1.6 {
        let num = kit::js_string(Some(&serde_json::json!(ch)));
        glow(e, &format!("CH {num:0>2}"), W - 90.0, 170.0, 64.0, l.main, "right");
    } else if (s * 1.2).floor() % 2.0 == 0.0 && i == 0 {
        glow(e, "PLAY \u{25B6}", W - 90.0, 170.0, 50.0, l.main, "right");
    }
    if fr.text("captions") != "off" {
        captions(e, &l, a, r, fr.num("wps", 3.0));
    }
    kit::post_effects(e, a, r);
    if fswitch && r < 0.35 {
        noise(e, s, (1.0 - r / 0.35) * 0.95);
    }
    if toon::has(a, "static") && r < 0.5 {
        noise(e, s, (1.0 - r / 0.5) * 0.6);
    }
    crt(e, s);
    if toon::has(a, "end") && r > a.dur - 0.6 {
        let jj = kit::clamp01((r - (a.dur - 0.6)) / 0.6);
        let snap = e.pix.clone();
        e.save();
        e.reset_transform();
        e.set_fill_style("#000000");
        e.fill_rect(0.0, 0.0, W, H);
        let yy = (H * (1.0 - (jj * 2.0).min(1.0))).max(4.0);
        let ie = if jj < 0.5 { W } else { (W * (1.0 - (jj - 0.5) * 2.0)).max(10.0) };
        e.draw_image(&snap, (W - ie) / 2.0, (H - yy) / 2.0, ie, yy);
        if jj > 0.4 {
            e.set_fill_style("#FFFFFF");
            e.set_global_alpha(0.8);
            e.fill_rect((W - ie) / 2.0, H / 2.0 - 3.0, ie, 6.0);
        }
        e.restore();
    }
    fr.set_light(false);
}

impl Preset for Tv {
    /// The shared builder plus the `tv` toon stings and action sounds.
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::plan_from_beats(ctx, &kit::beats(ctx.fields), &crate::audio::Style::detect(ctx.fields).with_toon("tv"))
    }
    fn id(&self) -> &'static str {
        "tv"
    }
    fn name(&self) -> &'static str {
        "TV story"
    }
    fn about(&self) -> &'static str {
        "Glowing line-art cartoon on an old CRT, with channel static and a switch-off ending."
    }
    fn fields(&self) -> Vec<FieldDef> {
        toon::fields("tv")
    }
    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("tv")
    }
    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("tv", ctx.fields).total
    }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        toon::narration(ctx)
    }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "tv", &assets, |c, f| draw_tv(c, f, transparent));
    }
}
