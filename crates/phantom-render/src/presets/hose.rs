//! `hose` scene — Hose story: a 1930s rubber-hose cartoon (bouncy pie-eyed cast,
//! thick ink lines, film grain, flicker, iris transitions, art-deco title cards).
//! Port of `hme`.

use std::f32::consts::PI;
use std::sync::OnceLock;

use tiny_skia::Pixmap;

use super::ink::toon;
use super::kit::{self, Beat};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset, H, W};

pub struct Hose;

const BT: f32 = 1390.0;
// NOTE: the JS used Georgia; only the bundled faces exist, so the serif falls back.
const PH: &str = "Georgia, \"Times New Roman\", serif";
const SETS: [&str; 9] = ["street", "house", "park", "farm", "city", "bank", "stage", "sea", "office"];
const MOVES: [&str; 17] = ["idle", "talk", "walk", "run", "jump", "shock", "happy", "sad", "anger", "think", "point", "laugh", "whistle", "sneak", "fall", "dance", "shrug"];
const PROPS: [&str; 16] = ["cash", "coin", "bag", "letter", "phone", "key", "pie", "bomb", "anvil", "umbrella", "clock", "paper", "cup", "flower", "safe", "ticker"];
const CAST: [&str; 6] = ["bert", "mabel", "gus", "skip", "otto", "pearl"];

struct Film {
    ink: &'static str,
    paper: &'static str,
    sky: &'static str,
    sky_night: &'static str,
    far: &'static str,
    mid: &'static str,
    near: &'static str,
    ground: &'static str,
    accent: &'static str,
    accent2: &'static str,
    skin: &'static str,
    tone: &'static str,
}

fn film(n: &str) -> Film {
    match n {
        "sepia" => Film { ink: "#1E140C", paper: "#F3E6CC", sky: "#E2CFA8", sky_night: "#3E2E1E", far: "#C9B188", mid: "#A48A64", near: "#6E5A40", ground: "#BFA67C", accent: "#8A5A34", accent2: "#E8D4AA", skin: "#F6EAD2", tone: "rgba(120,70,20,0.10)" },
        "twostrip" => Film { ink: "#1A1410", paper: "#F2E2C4", sky: "#9CC7C0", sky_night: "#1F3A40", far: "#E2A27A", mid: "#C8714A", near: "#5E7A6E", ground: "#D8B07A", accent: "#D2502E", accent2: "#6FB3A8", skin: "#F5D9BC", tone: "rgba(255,140,60,0.06)" },
        _ => Film { ink: "#101010", paper: "#F4F1E8", sky: "#D9D6CC", sky_night: "#3A3A3A", far: "#B8B5AC", mid: "#8E8B84", near: "#5E5C58", ground: "#A8A59C", accent: "#6A6864", accent2: "#CFCBC0", skin: "#F7F4EC", tone: "rgba(0,0,0,0)" },
    }
}

struct Look {
    hat: &'static str,
    w: f32,
    h: f32,
    body: &'static str,
    nose: &'static str,
}

fn look(n: &str) -> Look {
    let l = |hat, w, h, body, nose| Look { hat, w, h, body, nose };
    match n {
        "mabel" => l("flower", 0.92, 0.9, "dots", "button"),
        "gus" => l("sailor", 1.3, 1.0, "stripes", "round"),
        "skip" => l("beanie", 0.82, 0.78, "grey", "button"),
        "otto" => l("tophat", 0.86, 1.25, "black", "long"),
        "pearl" => l("curls", 1.0, 0.95, "stripes", "button"),
        _ => l("bowler", 1.0, 1.08, "black", "button"),
    }
}

fn ki(x: f32) -> f32 {
    toon::hash(x as f64)
}

/// `On`: ink stroke of the current path.
fn on(c: &mut Canvas, t: &Film, w: f32) {
    c.set_stroke_style(t.ink);
    c.set_line_width(w);
    c.set_line_cap("round");
    c.set_line_join("round");
    c.stroke();
}
/// `vt`: fill then ink.
fn vt(c: &mut Canvas, t: &Film, col: &str, w: f32) {
    c.set_fill_style(col);
    c.fill();
    on(c, t, w);
}
/// `ln`: an ellipse path.
fn ln(c: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, rot: f32) {
    c.begin_path();
    c.ellipse(x, y, rx.max(0.1), ry.max(0.1), rot, 0.0, PI * 2.0, false);
}
fn el(c: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32) {
    ln(c, x, y, rx, ry, 0.0);
}
/// `gR`: a bent hose limb.
#[allow(clippy::too_many_arguments)]
fn limb(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, a: f32, r: f32, o: f32) {
    let (l, cc) = ((n + i) / 2.0, (s + a) / 2.0);
    let (h, u) = (a - s, -(i - n));
    let f = {
        let f = h.hypot(u);
        if f == 0.0 { 1.0 } else { f }
    };
    c.begin_path();
    c.move_to(n, s);
    c.quadratic_curve_to(l + h / f * r, cc + u / f * r, i, a);
    on(c, t, o);
}
/// `Lp`: the rubber-hose squash-and-sway of scenery.
fn sway(c: &mut Canvas, t: f32, n: f32, s: f32, i: f32, a: impl FnOnce(&mut Canvas)) {
    c.save();
    c.translate(t, n);
    let r = (s * PI).sin() * 0.06 * i;
    let o = 1.0 + (s * PI).cos().abs() * 0.03 * i;
    c.transform(1.0, 0.0, -r, 1.0, 0.0, 0.0);
    c.scale(1.0 / o, o);
    c.translate(-t, -n);
    a(c);
    c.restore();
}

/// `Ype`: a little house.
#[allow(clippy::too_many_arguments)]
fn house(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, a: &str, r: f32, o: f32) {
    sway(c, n + s / 2.0, BT - 20.0, r + o * 0.5, 1.0, |c| {
        let l = BT - 20.0 - i;
        c.begin_path();
        c.rect(n, l, s, i);
        vt(c, t, a, 7.0);
        c.begin_path();
        c.move_to(n - 20.0, l);
        c.line_to(n + s / 2.0, l - s * 0.45);
        c.line_to(n + s + 20.0, l);
        c.close_path();
        vt(c, t, t.near, 7.0);
        for x in [n + s * 0.18, n + s * 0.58] {
            c.begin_path();
            c.rect(x, l + i * 0.18, s * 0.24, i * 0.26);
            vt(c, t, t.paper, 6.0);
            c.begin_path();
            c.move_to(x + s * 0.12, l + i * 0.18);
            c.line_to(x + s * 0.12, l + i * 0.44);
            on(c, t, 4.0);
        }
        c.begin_path();
        c.round_rect4(n + s * 0.38, l + i * 0.58, s * 0.24, i * 0.42, [s * 0.12, s * 0.12, 0.0, 0.0]);
        vt(c, t, t.near, 6.0);
    });
}

/// `yR`: a tree.
fn tree(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, a: f32) {
    sway(c, n, BT - 10.0, i + a * 0.7, 1.4, |c| {
        c.begin_path();
        c.move_to(n - s * 16.0, BT - 10.0);
        c.quadratic_curve_to(n - s * 4.0, BT - s * 150.0, n - s * 10.0, BT - s * 220.0);
        c.line_to(n + s * 10.0, BT - s * 220.0);
        c.quadratic_curve_to(n + s * 4.0, BT - s * 150.0, n + s * 16.0, BT - 10.0);
        c.close_path();
        vt(c, t, t.near, 6.0);
        for (r, o, l) in [(0.0, -300.0, 90.0), (-70.0, -250.0, 70.0), (70.0, -250.0, 70.0), (-30.0, -360.0, 60.0), (40.0, -350.0, 62.0)] {
            el(c, n + r * s, BT + o * s, l * s, l * s * 0.9);
            vt(c, t, t.mid, 6.0);
        }
    });
}

/// `Xpe`: smiling sun or moon.
fn sun(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, night: bool) {
    if night {
        el(c, n, s, 70.0, 70.0);
        vt(c, t, t.paper, 6.0);
        el(c, n + 34.0, s - 14.0, 60.0, 62.0);
        c.set_fill_style(t.sky_night);
        c.fill();
        return;
    }
    c.save();
    c.translate(n, s);
    c.rotate(i * 0.4);
    for _ in 0..12 {
        c.rotate(PI / 6.0);
        c.begin_path();
        c.move_to(84.0, -10.0);
        c.line_to(124.0, 0.0);
        c.line_to(84.0, 10.0);
        c.close_path();
        vt(c, t, t.accent2, 5.0);
    }
    c.restore();
    el(c, n, s, 76.0, 76.0);
    vt(c, t, t.accent2, 6.0);
    el(c, n - 24.0, s - 12.0, 7.0, 12.0);
    c.set_fill_style(t.ink);
    c.fill();
    el(c, n + 24.0, s - 12.0, 7.0, 12.0);
    c.fill();
    c.begin_path();
    c.arc(n, s + 6.0, 34.0, PI * 0.2, PI * 0.8, false);
    on(c, t, 6.0);
}

/// `Qpe`: the set.
fn set(c: &mut Canvas, t: &Film, n: &str, s: bool, i: f32, a: f32) {
    let indoor = matches!(n, "house" | "bank" | "office" | "stage");
    c.set_fill_style(if s { t.sky_night } else { t.sky });
    c.fill_rect(-200.0, -200.0, W + 400.0, H + 400.0);
    if !indoor {
        if s {
            for l in 0..40 {
                let lf = l as f32;
                c.set_fill_style(t.paper);
                c.set_global_alpha(if (i * 3.0 + lf * 1.7).sin() > 0.0 { 1.0 } else { 0.4 });
                let (h, u) = (ki(lf) * W, ki(lf + 50.0) * 800.0);
                c.begin_path();
                for f in 0..4 {
                    let p = f as f32 * PI / 2.0;
                    c.line_to(h + p.cos() * 10.0, u + p.sin() * 10.0);
                    c.line_to(h + (p + PI / 4.0).cos() * 3.0, u + (p + PI / 4.0).sin() * 3.0);
                }
                c.fill();
                c.set_global_alpha(1.0);
            }
        }
        sun(c, t, 840.0, 300.0, i, s);
        if !s {
            for l in 0..3 {
                let lf = l as f32;
                let cx = (lf * 420.0 + i * 30.0) % (W + 400.0) - 200.0;
                let h = 200.0 + lf * 130.0;
                for (u, f) in [(-50.0, 40.0), (0.0, 56.0), (50.0, 42.0)] {
                    el(c, cx + u, h, f, f * 0.8);
                    vt(c, t, t.paper, 5.0);
                }
            }
        }
    }
    match n {
        "street" | "city" => {
            let city = n == "city";
            for k in 0..4 {
                let h = -60.0 + k as f32 * 300.0;
                let col = if k % 2 == 1 { t.far } else { t.mid };
                if city {
                    sway(c, h + 110.0, BT - 20.0, a + k as f32 * 0.5, 0.8, |c| {
                        let u = 620.0 + (k % 2) as f32 * 220.0;
                        c.begin_path();
                        c.rect(h, BT - 20.0 - u, 220.0, u);
                        vt(c, t, col, 7.0);
                        let mut f = BT - u + 20.0;
                        while f < BT - 80.0 {
                            let mut p = h + 30.0;
                            while p < h + 190.0 {
                                c.begin_path();
                                c.rect(p, f, 34.0, 46.0);
                                vt(c, t, if s && ki(p + f) > 0.4 { t.accent2 } else { t.paper }, 4.0);
                                p += 60.0;
                            }
                            f += 90.0;
                        }
                    });
                } else {
                    house(c, t, h, 220.0, 330.0 + (k % 2) as f32 * 60.0, col, a, k as f32);
                }
            }
            sway(c, 120.0, BT, a + 0.3, 1.6, |c| {
                c.begin_path();
                c.move_to(120.0, BT);
                c.quadratic_curve_to(110.0, BT - 260.0, 130.0, BT - 420.0);
                on(c, t, 14.0);
                el(c, 140.0, BT - 440.0, 30.0, 22.0);
                vt(c, t, if s { t.accent2 } else { t.paper }, 6.0);
            });
        }
        "park" | "farm" => {
            c.begin_path();
            c.move_to(-200.0, BT - 160.0);
            c.quadratic_curve_to(250.0, BT - 330.0, 600.0, BT - 180.0);
            c.quadratic_curve_to(900.0, BT - 80.0, W + 200.0, BT - 220.0);
            c.line_to(W + 200.0, BT + 50.0);
            c.line_to(-200.0, BT + 50.0);
            c.close_path();
            vt(c, t, t.far, 7.0);
            if n == "farm" {
                sway(c, 760.0, BT - 30.0, a, 0.7, |c| {
                    c.begin_path();
                    c.rect(640.0, BT - 330.0, 240.0, 300.0);
                    vt(c, t, t.accent, 7.0);
                    c.begin_path();
                    c.move_to(620.0, BT - 330.0);
                    c.line_to(760.0, BT - 450.0);
                    c.line_to(900.0, BT - 330.0);
                    c.close_path();
                    vt(c, t, t.near, 7.0);
                    c.begin_path();
                    c.rect(710.0, BT - 200.0, 100.0, 170.0);
                    vt(c, t, t.paper, 6.0);
                    c.begin_path();
                    c.move_to(710.0, BT - 200.0);
                    c.line_to(810.0, BT - 30.0);
                    c.move_to(810.0, BT - 200.0);
                    c.line_to(710.0, BT - 30.0);
                    on(c, t, 6.0);
                });
                c.begin_path();
                c.move_to(200.0, BT - 40.0);
                c.line_to(230.0, BT - 420.0);
                c.line_to(260.0, BT - 40.0);
                c.close_path();
                vt(c, t, t.paper, 6.0);
                c.save();
                c.translate(230.0, BT - 420.0);
                c.rotate(i * 2.0);
                for _ in 0..4 {
                    c.rotate(PI / 2.0);
                    c.begin_path();
                    c.rect(6.0, -18.0, 150.0, 36.0);
                    vt(c, t, t.mid, 5.0);
                }
                c.restore();
                el(c, 230.0, BT - 420.0, 16.0, 16.0);
                vt(c, t, t.near, 5.0);
                let mut l = -20.0;
                while l < W + 40.0 {
                    c.begin_path();
                    c.rect(l, BT - 90.0, 22.0, 90.0);
                    vt(c, t, t.paper, 5.0);
                    l += 70.0;
                }
                c.begin_path();
                c.rect(-40.0, BT - 70.0, W + 80.0, 14.0);
                vt(c, t, t.paper, 5.0);
            } else {
                tree(c, t, 140.0, 1.1, a, 0.0);
                tree(c, t, 900.0, 0.9, a, 1.0);
                for y in [BT - 120.0, BT - 200.0] {
                    c.begin_path();
                    c.rect(560.0, y, 260.0, if y == BT - 120.0 { 20.0 } else { 18.0 });
                    vt(c, t, t.near, 6.0);
                }
                for l in [580.0, 790.0] {
                    c.begin_path();
                    c.move_to(l, BT - 200.0);
                    c.line_to(l, BT);
                    on(c, t, 10.0);
                }
            }
        }
        "sea" => {
            for k in 0..3 {
                let kf = k as f32;
                let h = BT - 260.0 + kf * 110.0;
                c.begin_path();
                c.move_to(-100.0, h + 200.0);
                let mut u = -100.0;
                while u <= W + 100.0 {
                    c.quadratic_curve_to(u + 30.0, h - 26.0 + (i * 3.0 + u * 0.02 + kf).sin() * 14.0, u + 60.0, h);
                    u += 60.0;
                }
                c.line_to(W + 100.0, H);
                c.line_to(-100.0, H);
                c.close_path();
                vt(c, t, if k == 1 { t.mid } else { t.far }, 6.0);
            }
            let l = BT - 330.0 + (i * 2.0).sin() * 12.0;
            c.save();
            c.translate(200.0, l);
            c.rotate((i * 1.6).sin() * 0.05);
            c.begin_path();
            c.move_to(-120.0, 0.0);
            c.line_to(120.0, 0.0);
            c.line_to(90.0, 60.0);
            c.line_to(-90.0, 60.0);
            c.close_path();
            vt(c, t, t.paper, 6.0);
            c.begin_path();
            c.rect(-30.0, -110.0, 40.0, 110.0);
            vt(c, t, t.accent, 6.0);
            for k in 0..3 {
                let h = (i * 0.8 + k as f32 / 3.0) % 1.0;
                el(c, -10.0 + h * 40.0, -130.0 - h * 140.0, 20.0 + h * 26.0, 16.0 + h * 20.0);
                c.set_global_alpha(1.0 - h);
                vt(c, t, t.paper, 5.0);
                c.set_global_alpha(1.0);
            }
            c.restore();
            return;
        }
        "house" | "office" | "bank" => {
            c.set_fill_style(if n == "bank" { t.far } else { t.accent2 });
            c.fill_rect(-200.0, -200.0, W + 400.0, BT + 200.0);
            if n == "bank" {
                for l in [120.0, 960.0] {
                    c.begin_path();
                    c.rect(l - 60.0, 200.0, 120.0, BT - 200.0);
                    vt(c, t, t.paper, 7.0);
                    let mut k = -40.0;
                    while k <= 40.0 {
                        c.begin_path();
                        c.move_to(l + k, 220.0);
                        c.line_to(l + k, BT - 20.0);
                        on(c, t, 4.0);
                        k += 26.0;
                    }
                }
                el(c, 540.0, 640.0, 230.0, 230.0);
                vt(c, t, t.mid, 9.0);
                el(c, 540.0, 640.0, 180.0, 180.0);
                vt(c, t, t.near, 7.0);
                c.save();
                c.translate(540.0, 640.0);
                c.rotate(i * 1.2);
                for _ in 0..3 {
                    c.rotate(PI / 3.0);
                    c.begin_path();
                    c.move_to(-110.0, 0.0);
                    c.line_to(110.0, 0.0);
                    on(c, t, 16.0);
                }
                c.restore();
                el(c, 540.0, 640.0, 26.0, 26.0);
                vt(c, t, t.paper, 6.0);
            } else {
                c.set_global_alpha(0.35);
                let mut l = -40.0;
                while l < W + 40.0 {
                    c.begin_path();
                    c.move_to(l, -100.0);
                    c.line_to(l, BT - 80.0);
                    on(c, t, 4.0);
                    l += 90.0;
                }
                c.set_global_alpha(1.0);
                c.begin_path();
                c.rect(120.0, 300.0, 300.0, 360.0);
                vt(c, t, if s { t.sky_night } else { t.sky }, 9.0);
                c.begin_path();
                c.move_to(270.0, 300.0);
                c.line_to(270.0, 660.0);
                c.move_to(120.0, 480.0);
                c.line_to(420.0, 480.0);
                on(c, t, 8.0);
                if n == "house" {
                    sway(c, 800.0, 760.0, a, 1.2, |c| {
                        c.begin_path();
                        c.rect(730.0, 360.0, 140.0, 400.0);
                        vt(c, t, t.near, 7.0);
                        el(c, 800.0, 440.0, 56.0, 56.0);
                        vt(c, t, t.paper, 6.0);
                        let l = (i * PI * 2.0).sin() * 0.4;
                        c.begin_path();
                        c.move_to(800.0, 520.0);
                        c.line_to(800.0 + l.sin() * 160.0, 520.0 + l.cos() * 160.0);
                        on(c, t, 6.0);
                        el(c, 800.0 + l.sin() * 160.0, 520.0 + l.cos() * 160.0, 22.0, 22.0);
                        vt(c, t, t.accent2, 5.0);
                        c.begin_path();
                        c.move_to(800.0, 440.0);
                        c.line_to(800.0 + i.cos() * 36.0, 440.0 + i.sin() * 36.0);
                        on(c, t, 5.0);
                    });
                } else {
                    c.begin_path();
                    c.rect(720.0, 560.0, 200.0, BT - 560.0);
                    vt(c, t, t.mid, 7.0);
                    for l in 0..3 {
                        let lf = l as f32;
                        c.begin_path();
                        c.rect(745.0, 590.0 + lf * 250.0, 150.0, 200.0);
                        vt(c, t, t.far, 5.0);
                        c.begin_path();
                        c.rect(795.0, 670.0 + lf * 250.0, 50.0, 16.0);
                        vt(c, t, t.paper, 4.0);
                    }
                    el(c, 820.0, 500.0, 70.0, 50.0);
                    vt(c, t, t.paper, 7.0);
                    c.begin_path();
                    c.move_to(870.0, 500.0);
                    for l in 0..6 {
                        let lf = l as f32;
                        c.line_to(900.0 + lf * 18.0, 500.0 + lf * 34.0 + (i * 5.0 + lf).sin() * 6.0);
                    }
                    on(c, t, 14.0);
                }
            }
            c.begin_path();
            c.rect(-200.0, BT - 40.0, W + 400.0, H);
            vt(c, t, t.ground, 8.0);
            let mut l = -60.0;
            while l < W + 60.0 {
                c.begin_path();
                c.move_to(l, BT - 40.0);
                c.line_to(l - 60.0, H);
                on(c, t, 4.0);
                l += 120.0;
            }
            return;
        }
        "stage" => {
            c.set_fill_style(t.near);
            c.fill_rect(-200.0, -200.0, W + 400.0, H + 400.0);
            c.begin_path();
            c.move_to(500.0, -100.0);
            c.line_to(580.0, -100.0);
            c.line_to(880.0, BT);
            c.line_to(200.0, BT);
            c.close_path();
            c.set_fill_style(t.accent2);
            c.set_global_alpha(0.55);
            c.fill();
            c.set_global_alpha(1.0);
            for l in [-1.0f32, 1.0] {
                let x = if l < 0.0 { -40.0 } else { W + 40.0 };
                c.begin_path();
                c.move_to(x, -40.0);
                c.line_to(x + l * -260.0, -40.0);
                c.quadratic_curve_to(x + l * -200.0 + (a * PI).sin() * 20.0, 700.0, x + l * -150.0, BT);
                c.line_to(x, BT);
                c.close_path();
                vt(c, t, t.accent, 8.0);
                for h in 1..4 {
                    let hf = h as f32;
                    c.begin_path();
                    c.move_to(x + l * -hf * 60.0, -40.0);
                    c.quadratic_curve_to(x + l * -hf * 50.0, 700.0, x + l * -hf * 36.0, BT);
                    on(c, t, 4.0);
                }
            }
            c.begin_path();
            c.rect(-40.0, -40.0, W + 80.0, 180.0);
            vt(c, t, t.accent, 8.0);
            let mut l = 0.0;
            while l < W {
                c.begin_path();
                c.arc(l + 45.0, 140.0, 45.0, 0.0, PI, false);
                vt(c, t, t.accent, 6.0);
                l += 90.0;
            }
            c.begin_path();
            c.rect(-40.0, BT - 40.0, W + 80.0, 400.0);
            vt(c, t, t.mid, 8.0);
            let mut l = 40.0;
            while l < W {
                el(c, l, BT - 10.0, 30.0, 14.0);
                vt(c, t, t.paper, 5.0);
                l += 120.0;
            }
            return;
        }
        _ => {}
    }
    c.begin_path();
    c.rect(-200.0, BT - 20.0, W + 400.0, H);
    vt(c, t, t.ground, 8.0);
    if n == "street" || n == "city" {
        c.begin_path();
        c.move_to(-200.0, BT + 90.0);
        c.line_to(W + 200.0, BT + 90.0);
        on(c, t, 6.0);
    }
}

/// `Zpe`: a white glove.
fn glove(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, open: bool) {
    el(c, n, s, i * 26.0, i * 24.0);
    vt(c, t, t.paper, i * 6.0);
    if open {
        for r in -1..=1 {
            el(c, n + r as f32 * 16.0 * i, s - i * 26.0, i * 9.0, i * 16.0);
            vt(c, t, t.paper, i * 5.0);
        }
    }
    c.begin_path();
    for r in -1..=1 {
        let rf = r as f32;
        c.move_to(n + rf * 8.0 * i, s - i * 6.0);
        c.line_to(n + rf * 8.0 * i, s + i * 8.0);
    }
    on(c, t, i * 3.0);
}

/// `Jpe`: a big shoe.
fn shoe(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, a: f32) {
    el(c, n + a * 18.0 * i, s - i * 16.0, i * 46.0, i * 22.0);
    vt(c, t, t.ink, i * 4.0);
    el(c, n + a * 34.0 * i, s - i * 24.0, i * 12.0, i * 6.0);
    c.set_fill_style(t.paper);
    c.fill();
}

/// `eme`: a pie-cut eye.
#[allow(clippy::too_many_arguments)]
fn eye(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, a: f32, r: f32, big: bool, shut: bool) {
    if shut {
        c.begin_path();
        c.move_to(n - i, s);
        c.quadratic_curve_to(n, s + a * 0.4, n + i, s);
        on(c, t, 6.0);
        return;
    }
    el(c, n, s, i * if big { 1.5 } else { 1.0 }, a * if big { 1.3 } else { 1.0 });
    vt(c, t, t.paper, 5.0);
    let (cx, h) = (n + r * i * 0.35, s + a * 0.12);
    el(c, cx, h, i * 0.62, a * 0.7);
    c.set_fill_style(t.ink);
    c.fill();
    c.begin_path();
    c.move_to(cx, h);
    c.arc(cx, h, a * 0.75, -PI / 2.0 + r * 0.3 - 0.35, -PI / 2.0 + r * 0.3 + 0.25, false);
    c.close_path();
    c.set_fill_style(t.paper);
    c.fill();
}

struct Actor<'a> {
    look: Look,
    mv: &'a str,
    t: f32,
    local: f32,
    ph: f32,
    talk: f32,
    facing: f32,
    prop: Option<&'a str>,
    look2: f32,
}

fn serif(c: &mut Canvas, w: u16, size: f32) {
    c.set_font(&format!("{w} {}px {PH}", js_round(size)));
}
fn js_round(x: f32) -> f32 {
    kit::js_round(x)
}

/// `IW`: a star burst.
fn star(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32) {
    c.begin_path();
    for a in 0..10 {
        let r = a as f32 * PI / 5.0 - PI / 2.0;
        let o = if a % 2 == 1 { i * 0.45 } else { i };
        c.line_to(n + r.cos() * o, s + r.sin() * o);
    }
    c.close_path();
    vt(c, t, t.accent2, 4.0);
}

/// `sme`: a music note.
fn note(c: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, a: f32) {
    c.set_global_alpha(a);
    ln(c, n, s, i * 16.0, i * 12.0, -0.4);
    c.set_fill_style(t.ink);
    c.fill();
    c.begin_path();
    c.move_to(n + i * 14.0, s);
    c.line_to(n + i * 14.0, s - i * 60.0);
    c.line_to(n + i * 36.0, s - i * 44.0);
    on(c, t, 5.0);
    c.set_global_alpha(1.0);
}

/// `tme`: a rubber-hose character at x = `n`, scale `s`.
fn actor(e: &mut Canvas, t: &Film, n: f32, s: f32, i: &Actor) {
    let (a, r, o, l, cph) = (&i.look, i.mv, i.t, i.local, i.ph);
    let h = i.facing;
    let u = (cph * PI).sin().abs();
    let f = 1.0 - (cph * PI * 2.0).cos() * 0.06;
    let p = a.w * 66.0 * s;
    let m = a.h * 92.0 * s;
    let g = s * 82.0;
    let mut w = u * 14.0 * s;
    let mut y = 0.0;
    let mut b = 0.0;
    if r == "jump" {
        w = (kit::clamp01(l / 0.8) * PI).sin() * 220.0 * s;
    }
    if r == "shock" {
        w = if l < 0.6 { (kit::clamp01(l / 0.6) * PI).sin() * 260.0 * s } else { 0.0 };
    }
    if r == "happy" || r == "dance" {
        w = u * 40.0 * s;
    }
    if r == "anger" || r == "laugh" {
        y = (o * 60.0).sin() * 6.0 * s;
    }
    if r == "sad" {
        b = h * 0.08;
    }
    if r == "sneak" {
        b = h * 0.18;
    }
    if r == "fall" && l > 0.2 {
        el(e, n, BT - s * 40.0, m * 1.2, p * 0.8);
        vt(e, t, t.ink, 8.0);
        el(e, n - h * m * 1.5, BT - s * 70.0, g, g * 0.92);
        vt(e, t, t.skin, 8.0);
        for wx in [-22.0, 22.0] {
            e.begin_path();
            let vx = n - h * m * 1.5 + wx * s;
            let yy = BT - s * 84.0;
            e.move_to(vx - s * 12.0, yy - s * 12.0);
            e.line_to(vx + s * 12.0, yy + s * 12.0);
            e.move_to(vx + s * 12.0, yy - s * 12.0);
            e.line_to(vx - s * 12.0, yy + s * 12.0);
            on(e, t, 6.0);
        }
        for k in 0..4 {
            let v = o * 5.0 + k as f32 * PI / 2.0;
            star(e, t, n - h * m * 1.5 + v.cos() * 120.0 * s, BT - s * 200.0 + v.sin() * 30.0 * s, s * 20.0);
        }
        return;
    }
    let v = BT;
    let x = v - s * 120.0 - w;
    let k = matches!(r, "walk" | "run" | "sneak" | "dance");
    let ss = o * match r {
        "run" => 9.0,
        "sneak" => 3.0,
        _ => 5.0,
    };
    for side in [-1.0f32, 1.0] {
        let ph = if side > 0.0 { 0.0 } else { PI };
        let vv = if k { (ss + ph).sin() } else { 0.0 };
        let yx = n + side * 26.0 * s + vv * 46.0 * s * h;
        let ie = v - if k { (ss + ph).cos().max(0.0) * 40.0 * s } else { 0.0 } - if r == "shock" { 0.0 } else if r == "jump" { w } else { 0.0 };
        let re = n + side * 22.0 * s;
        limb(e, t, re, x, yx, ie - s * 30.0, side * 14.0 * s, s * 16.0);
        shoe(e, t, yx, ie, s, h);
    }
    let body_path = |e: &mut Canvas| {
        e.begin_path();
        e.move_to(-p, 0.0);
        e.bezier_curve_to(-p * 1.1, -m * 0.7, -p * 0.7, -m * 1.15, 0.0, -m * 1.15);
        e.bezier_curve_to(p * 0.7, -m * 1.15, p * 1.1, -m * 0.7, p, 0.0);
        e.bezier_curve_to(p * 0.8, m * 0.22, -p * 0.8, m * 0.22, -p, 0.0);
    };
    e.save();
    e.translate(n + y, x);
    e.rotate(b);
    e.scale(1.0 / f, f);
    body_path(e);
    e.close_path();
    let tc = match a.body {
        "grey" => t.mid,
        "black" => t.ink,
        _ => t.paper,
    };
    vt(e, t, tc, s * 8.0);
    if a.body == "dots" || a.body == "stripes" {
        e.save();
        e.clip();
        e.set_fill_style(t.accent);
        if a.body == "dots" {
            let mut wy = -m * 1.2;
            while wy < m * 0.3 {
                let mut vx = -p;
                while vx < p {
                    el(e, vx + (wy / (s * 34.0)) % 2.0 * 17.0 * s, wy, s * 8.0, s * 8.0);
                    e.fill();
                    vx += s * 34.0;
                }
                wy += s * 34.0;
            }
        } else {
            let mut wy = -m * 1.2;
            while wy < m * 0.3 {
                e.fill_rect(-p * 1.2, wy, p * 2.4, s * 14.0);
                wy += s * 30.0;
            }
        }
        e.restore();
        body_path(e);
        on(e, t, s * 8.0);
    }
    for wy in [-0.35, -0.65] {
        el(e, 0.0, wy * m, s * 9.0, s * 9.0);
        vt(e, t, if a.body == "black" { t.paper } else { t.ink }, s * 3.0);
    }
    let aa = -m * 0.85;
    let mm = (o * 8.0).sin();
    let arms: [(f32, f32, f32, bool); 2] = match r {
        "point" => [(170., -m * 0.95, 10., false), (-90., -10., 30., false)],
        "shock" => [(120., -m * 1.9, -20., true), (-120., -m * 1.9, 20., true)],
        "happy" | "dance" => [(110., -m * 1.7 + mm * 30.0, -30., true), (-110., -m * 1.7 - mm * 30.0, 30., true)],
        "sad" => [(50., 30., 20., false), (-50., 30., -20., false)],
        "anger" => [(90., -m * 0.5 + (o * 30.0).sin() * 10.0, -40., false), (-90., -m * 0.5 - (o * 30.0).sin() * 10.0, 40., false)],
        "think" => [(20., -m * 1.25, -50., false), (-70., -m * 0.35, 30., false)],
        "laugh" => [(40., -m * 0.4, -40., true), (-40., -m * 0.4, 40., true)],
        "whistle" => [(-60., -m * 0.2, -30., false), (-80., -m * 0.25, 30., false)],
        "shrug" => [(140., -m * 1.05, 40., true), (-140., -m * 1.05, -40., true)],
        "sneak" => [(100., -m * 1.15, -20., true), (40., -m * 1.2, 20., true)],
        "talk" => [(130., -m * 1.0 + mm * 40.0, -30., true), (-80., 0., 30., false)],
        "walk" | "run" => {
            let ww = ss.sin() * if r == "run" { 90.0 } else { 60.0 };
            [(ww, -10., -30., false), (-ww, -10., 30., false)]
        }
        _ => [(80., -m * 0.1 + u * 10.0, -30., false), (-80., -m * 0.1 + u * 10.0, 30., false)],
    };
    for &(wx, vy, yb, open) in &arms {
        let re = (if wx > 0.0 { p * 0.85 } else { -p * 0.85 }) * h;
        let ge = wx * s * h;
        limb(e, t, re, aa, ge, vy, yb * s * h, s * 15.0);
        glove(e, t, ge, vy, s, open);
    }
    if let Some(pk) = i.prop {
        prop(e, t, pk, arms[0].0 * s * h + h * 20.0 * s, arms[0].1 - s * 60.0, s, o);
    }
    let hy = -m * 1.15 - g * 0.85 + if r == "shock" && l < 0.6 { s * -40.0 } else { 0.0 };
    let hx = h * 6.0 * s;
    el(e, hx, hy, g, g * 0.94);
    vt(e, t, t.skin, s * 8.0);
    for side in [-1.0f32, 1.0] {
        el(e, hx + side * g * 0.98, hy + s * 6.0, s * 18.0, s * 26.0);
        vt(e, t, t.skin, s * 6.0);
    }
    let lift = if r == "shock" && l < 0.8 { (kit::clamp01(l / 0.8) * PI).sin() * 120.0 * s } else { 0.0 };
    hat(e, t, a.hat, hx, hy - g * 0.8, s, h, lift, o);
    let fy = hy - s * 14.0;
    let shut = r == "laugh" || (r == "happy" && (o * 2.0).floor() % 3.0 == 0.0) || (o + a.w) % 3.4 < 0.14;
    for side in [-1.0f32, 1.0] {
        eye(e, t, hx + h * 16.0 * s + side * 26.0 * s, fy, s * 16.0, s * 30.0, i.look2, r == "shock", shut);
    }
    if r == "anger" {
        for side in [-1.0f32, 1.0] {
            e.begin_path();
            e.move_to(hx + h * 16.0 * s + side * 46.0 * s, fy - s * 44.0);
            e.line_to(hx + h * 16.0 * s + side * 8.0 * s, fy - s * 30.0);
            on(e, t, s * 8.0);
        }
    }
    let ex = hx + h * 28.0 * s;
    let jy = hy + s * 22.0;
    if a.nose == "long" {
        el(e, ex + h * 20.0 * s, jy, s * 30.0, s * 13.0);
    } else {
        let round = a.nose == "round";
        el(e, ex, jy, if round { s * 22.0 } else { s * 14.0 }, if round { s * 18.0 } else { s * 11.0 });
    }
    e.set_fill_style(t.ink);
    e.fill();
    let ly = hy + s * 50.0;
    let zx = hx + h * 18.0 * s;
    let hh = i.talk.max(if r == "shock" || r == "laugh" { 0.9 } else { 0.0 });
    if r == "whistle" {
        el(e, zx + h * 14.0 * s, ly - s * 4.0, s * 10.0, s * 10.0);
        vt(e, t, t.ink, 4.0);
        for k in 0..3 {
            let vv = (o * 0.7 + k as f32 / 3.0) % 1.0;
            note(e, t, zx + h * (60.0 + vv * 120.0) * s, ly - (40.0 + vv * 180.0) * s, s, 1.0 - vv);
        }
    } else if hh > 0.15 {
        e.begin_path();
        e.move_to(zx - s * 40.0, ly - s * 6.0);
        e.quadratic_curve_to(zx, ly - s * 2.0, zx + s * 40.0, ly - s * 6.0);
        e.quadratic_curve_to(zx, ly + (10.0 + hh * 50.0) * s, zx - s * 40.0, ly - s * 6.0);
        vt(e, t, t.ink, s * 5.0);
        el(e, zx, ly + hh * 30.0 * s, s * 16.0, s * 9.0 * hh);
        e.set_fill_style(t.accent);
        e.fill();
    } else {
        e.begin_path();
        if r == "sad" || r == "anger" {
            e.arc(zx, ly + s * 26.0, s * 30.0, PI * 1.15, PI * 1.85, false);
        } else {
            e.arc(zx, ly - s * 20.0, s * 38.0, PI * 0.18, PI * 0.82, false);
        }
        on(e, t, s * 7.0);
    }
    e.restore();
    let gx = n + hx;
    let jj = x + hy * f;
    match r {
        "anger" => {
            for k in 0..2 {
                let vv = (o * 1.6 + k as f32 * 0.5) % 1.0;
                for side in [-1.0f32, 1.0] {
                    el(e, gx + side * (g + s * 20.0 + vv * 40.0 * s), jj - g * 0.3 - vv * 120.0 * s, (20.0 + vv * 30.0) * s, (16.0 + vv * 22.0) * s);
                    e.set_global_alpha(1.0 - vv);
                    vt(e, t, t.paper, 5.0);
                    e.set_global_alpha(1.0);
                }
            }
        }
        "sad" => {
            let wy = jj - g * 2.2;
            for (vx, yy) in [(-50.0, 40.0), (0.0, 54.0), (50.0, 40.0)] {
                el(e, gx + vx * s, wy, yy * s, yy * 0.8 * s);
                vt(e, t, t.mid, 5.0);
            }
            for k in 0..5 {
                let kf = k as f32;
                let yy = (o * 1.4 + kf / 5.0) % 1.0;
                e.begin_path();
                e.move_to(gx + (-60.0 + kf * 30.0) * s, wy + s * 40.0 + yy * 140.0 * s);
                e.line_to(gx + (-60.0 + kf * 30.0) * s, wy + s * 66.0 + yy * 140.0 * s);
                on(e, t, 5.0);
            }
        }
        "think" => {
            let wn = ((l * 3.0).floor() + 1.0).min(3.0) as i32;
            for k in 0..wn {
                let kf = k as f32;
                el(e, gx + h * (70.0 + kf * 40.0) * s, jj - g - (40.0 + kf * 46.0) * s, (10.0 + kf * 8.0) * s, (10.0 + kf * 8.0) * s);
                vt(e, t, t.paper, 5.0);
            }
            if l > 1.0 {
                serif(e, 700, s * 110.0);
                e.set_fill_style(t.ink);
                e.set_text_align_str("center");
                e.fill_text("?", gx + h * 210.0 * s, jj - g - s * 170.0);
            }
        }
        "laugh" => {
            serif(e, 900, s * 70.0);
            e.set_text_align_str("center");
            e.set_fill_style(t.ink);
            let wv = (o * 4.0).floor() % 2.0;
            e.fill_text("HA", gx + h * (150.0 + wv * 30.0) * s, jj - g - s * 30.0 - wv * 50.0 * s);
            e.fill_text("HA", gx - h * (130.0 + wv * 20.0) * s, jj - g - s * 80.0 + wv * 30.0 * s);
        }
        "shock" if l < 1.2 => {
            e.save();
            e.translate(gx, jj);
            for _ in 0..10 {
                e.rotate(PI * 2.0 / 10.0);
                e.begin_path();
                e.move_to(g * 1.4, 0.0);
                e.line_to(g * 1.4 + s * 60.0 * (1.0 - l / 1.2), 0.0);
                on(e, t, 7.0);
            }
            e.restore();
        }
        _ => {}
    }
}

/// `nme`: hats.
#[allow(clippy::too_many_arguments)]
fn hat(e: &mut Canvas, t: &Film, n: &str, s: f32, i: f32, a: f32, r: f32, o: f32, l: f32) {
    let c = i - o;
    match n {
        "bowler" => {
            el(e, s, c + a * 6.0, a * 90.0, a * 18.0);
            vt(e, t, t.ink, 5.0);
            e.begin_path();
            e.arc(s, c + a * 4.0, a * 58.0, PI, 0.0, false);
            vt(e, t, t.ink, 5.0);
        }
        "tophat" => {
            el(e, s, c + a * 6.0, a * 88.0, a * 16.0);
            vt(e, t, t.ink, 5.0);
            e.begin_path();
            e.rect(s - a * 50.0, c - a * 120.0, a * 100.0, a * 126.0);
            vt(e, t, t.ink, 5.0);
            e.set_fill_style(t.accent);
            e.fill_rect(s - a * 50.0, c - a * 20.0, a * 100.0, a * 18.0);
        }
        "sailor" => {
            e.begin_path();
            e.move_to(s - a * 70.0, c + a * 10.0);
            e.line_to(s - a * 50.0, c - a * 40.0);
            e.line_to(s + a * 50.0, c - a * 40.0);
            e.line_to(s + a * 70.0, c + a * 10.0);
            e.close_path();
            vt(e, t, t.paper, 6.0);
            e.begin_path();
            e.rect(s - a * 70.0, c - a * 4.0, a * 140.0, a * 16.0);
            vt(e, t, t.accent, 5.0);
        }
        "beanie" => {
            e.begin_path();
            e.arc(s, c + a * 10.0, a * 70.0, PI, 0.0, false);
            vt(e, t, t.accent, 6.0);
            e.begin_path();
            e.move_to(s, c - a * 60.0);
            e.line_to(s, c - a * 90.0);
            on(e, t, 6.0);
            let h = (l * 14.0).cos() * 60.0 * a;
            el(e, s, c - a * 92.0, h.abs() + a * 8.0, a * 12.0);
            vt(e, t, t.accent2, 5.0);
        }
        "flower" => {
            let h = s + r * 40.0 * a;
            let u = c - a * 20.0;
            e.begin_path();
            e.move_to(s + r * 10.0 * a, c + a * 20.0);
            e.quadratic_curve_to(h - r * 10.0 * a, u + a * 20.0, h, u);
            on(e, t, 6.0);
            for f in 0..5 {
                let p = f as f32 * PI * 2.0 / 5.0;
                el(e, h + p.cos() * 26.0 * a, u + p.sin() * 26.0 * a, a * 18.0, a * 18.0);
                vt(e, t, t.paper, 5.0);
            }
            el(e, h, u, a * 16.0, a * 16.0);
            vt(e, t, t.accent, 5.0);
        }
        "curls" => {
            for h in -2..=2i32 {
                el(e, s + h as f32 * 30.0 * a, c + a * 20.0 - (h.abs() as f32) * -6.0 * a, a * 26.0, a * 26.0);
                vt(e, t, t.ink, 4.0);
            }
        }
        _ => {}
    }
}

/// `RW`: props.
#[allow(clippy::too_many_arguments)]
fn prop(e: &mut Canvas, t: &Film, n: &str, s: f32, i: f32, a: f32, r: f32) {
    let o = a * 1.2;
    match n {
        "cash" => {
            for l in 0..3 {
                let lf = l as f32;
                e.begin_path();
                e.rect(s - o * 60.0 + lf * 6.0 * o, i - o * 30.0 - lf * 10.0 * o, o * 120.0, o * 56.0);
                vt(e, t, t.accent2, 5.0);
            }
            serif(e, 900, o * 40.0);
            e.set_fill_style(t.ink);
            e.set_text_align_str("center");
            e.fill_text("$", s + o * 12.0, i - o * 34.0);
        }
        "bag" => {
            el(e, s, i, o * 66.0, o * 70.0);
            vt(e, t, t.paper, 6.0);
            e.begin_path();
            e.move_to(s - o * 24.0, i - o * 66.0);
            e.line_to(s, i - o * 90.0);
            e.line_to(s + o * 24.0, i - o * 66.0);
            on(e, t, 6.0);
            serif(e, 900, o * 64.0);
            e.set_fill_style(t.ink);
            e.set_text_align_str("center");
            e.fill_text("$", s, i + o * 22.0);
        }
        "coin" => {
            el(e, s, i, o * 40.0 * (r * 3.0).cos().abs() + 6.0, o * 40.0);
            vt(e, t, t.accent2, 6.0);
        }
        "letter" | "paper" => {
            e.begin_path();
            e.rect(s - o * 50.0, i - o * 36.0, o * 100.0, o * 72.0);
            vt(e, t, t.paper, 5.0);
            e.begin_path();
            if n == "letter" {
                e.move_to(s - o * 50.0, i - o * 36.0);
                e.line_to(s, i);
                e.line_to(s + o * 50.0, i - o * 36.0);
            } else {
                for l in 0..4 {
                    let lf = l as f32;
                    e.move_to(s - o * 36.0, i - o * 20.0 + lf * 14.0 * o);
                    e.line_to(s + o * 36.0, i - o * 20.0 + lf * 14.0 * o);
                }
            }
            on(e, t, 4.0);
        }
        "phone" => {
            e.begin_path();
            e.rect(s - o * 10.0, i - o * 60.0, o * 20.0, o * 90.0);
            vt(e, t, t.ink, 4.0);
            el(e, s, i + o * 34.0, o * 36.0, o * 14.0);
            vt(e, t, t.ink, 4.0);
            el(e, s, i - o * 66.0, o * 22.0, o * 14.0);
            vt(e, t, t.ink, 4.0);
        }
        "key" => {
            el(e, s - o * 40.0, i, o * 24.0, o * 24.0);
            vt(e, t, t.accent2, 6.0);
            e.begin_path();
            e.move_to(s - o * 16.0, i);
            e.line_to(s + o * 50.0, i);
            e.move_to(s + o * 36.0, i);
            e.line_to(s + o * 36.0, i + o * 18.0);
            e.move_to(s + o * 50.0, i);
            e.line_to(s + o * 50.0, i + o * 18.0);
            on(e, t, 9.0);
        }
        "pie" => {
            e.begin_path();
            e.ellipse(s, i, o * 70.0, o * 24.0, 0.0, 0.0, PI, false);
            vt(e, t, t.accent, 6.0);
            el(e, s, i - o * 4.0, o * 66.0, o * 20.0);
            vt(e, t, t.paper, 6.0);
        }
        "bomb" => {
            el(e, s, i, o * 50.0, o * 50.0);
            vt(e, t, t.ink, 5.0);
            e.begin_path();
            e.move_to(s + o * 30.0, i - o * 40.0);
            e.quadratic_curve_to(s + o * 50.0, i - o * 80.0, s + o * 70.0, i - o * 70.0);
            on(e, t, 6.0);
            star(e, t, s + o * 72.0, i - o * 72.0, (14.0 + (r * 30.0).sin() * 6.0) * o);
        }
        "anvil" => {
            e.begin_path();
            e.move_to(s - o * 80.0, i - o * 40.0);
            e.line_to(s + o * 80.0, i - o * 40.0);
            e.line_to(s + o * 40.0, i);
            e.line_to(s + o * 50.0, i + o * 40.0);
            e.line_to(s - o * 50.0, i + o * 40.0);
            e.line_to(s - o * 40.0, i);
            e.close_path();
            vt(e, t, t.near, 6.0);
        }
        "umbrella" => {
            e.begin_path();
            e.arc(s, i - o * 60.0, o * 90.0, PI, 0.0, false);
            vt(e, t, t.accent, 6.0);
            e.begin_path();
            e.move_to(s, i - o * 60.0);
            e.line_to(s, i + o * 40.0);
            e.arc(s - o * 14.0, i + o * 40.0, o * 14.0, 0.0, PI, false);
            on(e, t, 6.0);
        }
        "clock" => {
            el(e, s, i, o * 50.0, o * 50.0);
            vt(e, t, t.paper, 6.0);
            for l in [-1.0f32, 1.0] {
                el(e, s + l * 36.0 * o, i - o * 52.0, o * 18.0, o * 18.0);
                vt(e, t, t.accent2, 5.0);
            }
            e.begin_path();
            e.move_to(s, i);
            e.line_to(s + (r * 6.0).cos() * 34.0 * o, i + (r * 6.0).sin() * 34.0 * o);
            e.move_to(s, i);
            e.line_to(s, i - o * 24.0);
            on(e, t, 5.0);
        }
        "cup" => {
            e.begin_path();
            e.move_to(s - o * 36.0, i - o * 40.0);
            e.line_to(s + o * 36.0, i - o * 40.0);
            e.line_to(s + o * 26.0, i + o * 30.0);
            e.line_to(s - o * 26.0, i + o * 30.0);
            e.close_path();
            vt(e, t, t.paper, 5.0);
            e.begin_path();
            e.arc(s + o * 40.0, i - o * 6.0, o * 16.0, -PI / 2.0, PI / 2.0, false);
            on(e, t, 5.0);
        }
        "flower" => {
            e.begin_path();
            e.move_to(s, i + o * 50.0);
            e.line_to(s, i - o * 20.0);
            on(e, t, 6.0);
            for l in 0..5 {
                let cc = l as f32 * PI * 2.0 / 5.0 + r;
                el(e, s + cc.cos() * 26.0 * o, i - o * 30.0 + cc.sin() * 26.0 * o, o * 18.0, o * 18.0);
                vt(e, t, t.paper, 5.0);
            }
            el(e, s, i - o * 30.0, o * 16.0, o * 16.0);
            vt(e, t, t.accent, 5.0);
        }
        "safe" => {
            e.begin_path();
            e.rect(s - o * 70.0, i - o * 70.0, o * 140.0, o * 140.0);
            vt(e, t, t.near, 7.0);
            el(e, s, i, o * 30.0, o * 30.0);
            vt(e, t, t.paper, 5.0);
            e.begin_path();
            e.move_to(s, i);
            e.line_to(s + (r * 3.0).cos() * 26.0 * o, i + (r * 3.0).sin() * 26.0 * o);
            on(e, t, 5.0);
        }
        "ticker" => {
            e.begin_path();
            e.move_to(s - o * 80.0, i);
            for l in 0..8 {
                let lf = l as f32;
                e.line_to(s - o * 80.0 + lf * 24.0 * o, i + (r * 4.0 + lf).sin() * 20.0 * o);
            }
            on(e, t, 16.0);
        }
        _ => {}
    }
}

/// `ime`: the film grain tile (alpha 34).
fn grain() -> &'static Pixmap {
    static G: OnceLock<Pixmap> = OnceLock::new();
    G.get_or_init(|| {
        let mut p = Pixmap::new(256, 256).expect("grain");
        for (k, px) in p.data_mut().chunks_exact_mut(4).enumerate() {
            let s = (toon::hash(k as f64 * 4.0 * 0.37) * 255.0).floor();
            // premultiplied: value * 34/255
            let v = (s * 34.0 / 255.0).round() as u8;
            px.copy_from_slice(&[v, v, v, 34]);
        }
        p
    })
}

/// `wR`: film look (tone, flicker, grain, dust, hair, scratch, vignette).
fn film_look(e: &mut Canvas, t: &Film, n: f32, mode: &str) {
    let i = (n * 24.0).floor();
    if mode != "mono" {
        e.set_fill_style(t.tone);
        e.fill_rect(0.0, 0.0, W, H);
    }
    let a = (ki(i) - 0.5) * 0.09;
    e.set_fill_style(if a > 0.0 { format!("rgba(255,250,235,{a})") } else { format!("rgba(0,0,0,{})", -a) });
    e.fill_rect(0.0, 0.0, W, H);
    e.save();
    e.set_composite("overlay");
    e.set_image_smoothing(false);
    let o = (ki(i + 3.0) * 256.0).floor();
    let l = (ki(i + 7.0) * 256.0).floor();
    let g = grain();
    let mut u = -l;
    while u < H {
        let mut f = -o;
        while f < W {
            e.draw_image(g, f, u, 512.0, 512.0);
            f += 512.0;
        }
        u += 512.0;
    }
    e.restore();
    e.set_fill_style(t.ink);
    e.set_stroke_style(t.ink);
    for u in 0..5 {
        let uf = u as f32;
        if ki(i * 13.0 + uf) > 0.55 {
            continue;
        }
        let (f, p) = (ki(i * 7.0 + uf) * W, ki(i * 11.0 + uf) * H);
        el(e, f, p, 2.0 + ki(i + uf) * 5.0, 2.0 + ki(i + uf * 3.0) * 4.0);
        e.set_global_alpha(0.5);
        e.fill();
        e.set_global_alpha(1.0);
    }
    if ki(i * 3.3) < 0.08 {
        let (u, f) = (ki(i * 5.1) * W, ki(i * 6.1) * H);
        e.begin_path();
        e.move_to(u, f);
        e.bezier_curve_to(u + 30.0, f + 40.0, u - 20.0, f + 70.0, u + 10.0, f + 120.0);
        e.set_line_width(2.0);
        e.set_global_alpha(0.6);
        e.stroke();
        e.set_global_alpha(1.0);
    }
    let c = (n / 1.7).floor();
    if ki(c) < 0.5 {
        let u = ki(c + 0.5) * W + (n * 9.0).sin() * 6.0;
        e.set_fill_style("rgba(255,255,245,0.35)");
        e.fill_rect(u, 0.0, 2.0, H);
    }
    e.set_fill_style(crate::canvas::radial_gradient(W / 2.0, H / 2.0, H * 0.3, W / 2.0, H / 2.0, H * 0.72, &[(0.0, "rgba(0,0,0,0)"), (1.0, "rgba(0,0,0,0.55)")]));
    e.fill_rect(0.0, 0.0, W, H);
}

/// `jW`: art-deco frame.
fn deco(e: &mut Canvas, t: &Film, n: f32, s: f32, i: f32, a: f32) {
    e.set_fill_style(t.ink);
    e.fill_rect(n, s, i, a);
    e.set_stroke_style(t.paper);
    e.set_line_width(8.0);
    e.stroke_rect(n + 24.0, s + 24.0, i - 48.0, a - 48.0);
    e.set_line_width(3.0);
    e.stroke_rect(n + 42.0, s + 42.0, i - 84.0, a - 84.0);
    for (r, o, l) in [(n + 42.0, s + 42.0, 0.0), (n + i - 42.0, s + 42.0, PI / 2.0), (n + i - 42.0, s + a - 42.0, PI), (n + 42.0, s + a - 42.0, -PI / 2.0)] {
        e.save();
        e.translate(r, o);
        e.rotate(l);
        for k in 0..4 {
            e.begin_path();
            e.arc(0.0, 0.0, 30.0 + k as f32 * 18.0, 0.0, PI / 2.0, false);
            e.stroke();
        }
        e.restore();
    }
}

fn wrap(c: &Canvas, t: &str, n: f32) -> Vec<String> {
    let mut out = vec![];
    let mut a = String::new();
    for r in t.split_whitespace() {
        let o = if a.is_empty() { r.to_string() } else { format!("{a} {r}") };
        if c.measure_text(&o) > n && !a.is_empty() {
            out.push(std::mem::replace(&mut a, r.to_string()));
        } else {
            a = o;
        }
    }
    if !a.is_empty() {
        out.push(a);
    }
    out
}

/// `ame`: the title card on sunburst.
fn title(e: &mut Canvas, t: &Film, n: &str, s: f32, i: f32) {
    e.set_fill_style(t.paper);
    e.fill_rect(0.0, 0.0, W, H);
    e.save();
    e.translate(W / 2.0, H / 2.0);
    e.rotate(i * 0.15);
    e.set_fill_style(t.accent2);
    let mut h = 0;
    while h < 24 {
        e.begin_path();
        e.move_to(0.0, 0.0);
        e.arc(0.0, 0.0, H, h as f32 * PI / 12.0, (h + 1) as f32 * PI / 12.0, false);
        e.close_path();
        e.fill();
        h += 2;
    }
    e.restore();
    let a = 0.85 + kit::ease_in_out(kit::clamp01(s / 0.3)) * 0.15;
    e.save();
    e.translate(W / 2.0, H / 2.0);
    e.scale(a, a);
    deco(e, t, -440.0, -300.0, 880.0, 600.0);
    e.set_fill_style(t.paper);
    e.set_text_align_str("center");
    e.set_text_baseline_str("middle");
    let r = toon::no_stars(n).to_uppercase();
    let mut o = 118.0;
    serif(e, 700, o);
    if wrap(e, &r, 700.0).len() > 2 {
        o = 84.0;
        serif(e, 700, o);
    }
    let lines = wrap(e, &r, 700.0);
    for (u, hl) in lines.iter().enumerate() {
        e.fill_text(hl, 0.0, (u as f32 - (lines.len() as f32 - 1.0) / 2.0) * o * 1.1);
    }
    e.restore();
}

/// `rme`: three-word captions.
fn captions(e: &mut Canvas, t: &Film, n: &Beat, s: f32, wps: f32) {
    let a = toon::no_stars(&n.headline).trim().to_string();
    if a.is_empty() {
        return;
    }
    let r: Vec<&str> = a.split_whitespace().collect();
    let o = kit::word_times(n, &r, wps);
    let Some(l) = (0..r.len()).filter(|&m| s >= o[m]).last() else { return };
    let c = l / 3;
    let u = r[c * 3..(c * 3 + 3).min(r.len())].join(" ");
    serif(e, 700, 92.0);
    e.set_text_align_str("center");
    e.set_text_baseline_str("middle");
    let f = 1.0 + (1.0 - (s - o[l]) / 0.12).max(0.0) * 0.08;
    let p = ((W - 80.0) / e.measure_text(&u).max(1.0)).min(1.0);
    e.save();
    e.translate(W / 2.0, 1640.0);
    e.scale(f * p, f * p);
    e.set_line_width(16.0);
    e.set_stroke_style(t.ink);
    e.set_line_join("round");
    e.stroke_text(&u, 0.0, 0.0);
    e.set_fill_style("#FFF8E6");
    e.fill_text(&u, 0.0, 0.0);
    e.restore();
}

/// `ome`: the top sign.
fn sign(e: &mut Canvas, t: &Film, n: &str) {
    let s = toon::no_stars(n).trim().to_uppercase();
    if s.is_empty() {
        return;
    }
    serif(e, 700, 56.0);
    let i = e.measure_text(&s) + 90.0;
    e.save();
    e.translate(W / 2.0, 200.0);
    deco(e, t, -i / 2.0, -60.0, i, 120.0);
    e.set_fill_style(t.paper);
    e.set_text_align_str("center");
    e.set_text_baseline_str("middle");
    e.fill_text(&s, 0.0, 4.0);
    e.restore();
}

/// `lme`: black outside an iris of radius `s`.
fn iris(e: &mut Canvas, t: f32, n: f32, s: f32) {
    e.save();
    e.begin_path();
    e.rect(0.0, 0.0, W, H);
    e.arc(t, n, s.max(0.0), 0.0, PI * 2.0, true);
    e.set_fill_style("#000000");
    e.fill_even_odd();
    e.restore();
}

fn place(beats: &[Beat], i: usize, field: &str) -> &'static str {
    let s = toon::sticky(beats, i, "set");
    let s = if s.is_empty() { field.to_string() } else { s };
    SETS.iter().find(|x| **x == s).copied().unwrap_or("street")
}

fn draw_hose(e: &mut Canvas, fr: &kit::Frame, transparent: bool) {
    let n = fr.beats();
    if n.is_empty() {
        return;
    }
    let (i, r, s) = toon::current(&n, fr.t, fr.timing.body);
    let a = &n[i];
    let fm = fr.text("film");
    let o = if ["mono", "sepia", "twostrip"].contains(&fm.as_str()) { fm } else { "mono".into() };
    let l = film(&o);
    let c = (s * 12.0).floor() / 12.0;
    let h = (r * 12.0).floor() / 12.0;
    let u = c * 120.0 / 60.0;
    let f = (s * 24.0).floor();
    if toon::has(a, "title") {
        title(e, &l, &a.headline, r, c);
        film_look(e, &l, s, &o);
        fr.set_light(true);
        return;
    }
    let cf = fr.text("cast");
    let p = toon::cast(if cf.is_empty() { "bert;mabel" } else { &cf }, &CAST, "bert");
    let m = p.len();
    let g = toon::who(a).min(m - 1);
    let w = toon::has(a, "solo");
    let y = fr.text("set");
    let b = place(&n, i, &y);
    let v = toon::night(&n, i, &fr.text("time"));
    let x: Vec<f32> = if m == 1 || w { vec![540.0] } else if m == 2 { vec![330.0, 750.0] } else { vec![220.0, 540.0, 860.0] };
    let k: Vec<f32> = (0..m).map(|ce| if w { if ce == g { 540.0 } else { -9999.0 } } else { x[ce] }).collect();
    let tt = match toon::shot(a) {
        Some(sv) => sv == "close",
        None => i % 3 == 2,
    };
    let aa = 1.0 + kit::clamp01(r / a.dur.max(1.0)) * 0.04;
    let mm = (if tt { 1.55 } else { 1.0 }) * aa;
    let cx = k[g];
    let ii = if toon::has(a, "shake") && r < 0.6 { (r * 70.0).sin() * 16.0 * (1.0 - r / 0.6) } else { 0.0 };
    let ff = (ki(f * 1.3) - 0.5) * 4.0;
    let pp = (ki(f * 2.1) - 0.5) * 6.0;
    let cam = kit::camera(a, r, kit::Rect::FRAME);
    e.save();
    if kit::camera_moved(&cam) {
        kit::apply_camera(e, &cam, kit::Rect::FRAME);
    }
    e.translate(W / 2.0 + ff + ii, H * 0.47 + pp);
    e.scale(mm, mm);
    e.translate(-(if tt { cx } else { 540.0 + (cx - 540.0) * 0.25 }), -(if tt { BT - 420.0 } else { H * 0.47 }));
    if !transparent {
        set(e, &l, b, v, c, u);
    }
    let ev = toon::moves(&a.visual, m, g, &MOVES);
    let jp = toon::props(&a.b, &PROPS, false);
    let z = toon::no_stars(&a.headline);
    for ce in 0..m {
        if k[ce] < -1000.0 {
            continue;
        }
        let mv = ev[ce].as_str();
        let mut ne = k[ce];
        let walking = matches!(mv, "walk" | "run" | "sneak");
        if walking {
            ne += (kit::clamp01(h / a.dur.max(0.6)) - 0.5) * if mv == "run" { 360.0 } else { 200.0 };
        }
        let oe = if m > 1 && !w { if k[ce] < 540.0 { 1.0 } else { -1.0 } } else if walking { 1.0 } else { -1.0 };
        let talk = if mv == "talk" { toon::talk_amount(&z, h, a, (toon::word_count(&z) as f32 / 3.0).max(0.5)) } else { 0.0 };
        let act = Actor {
            look: look(&p[ce]),
            mv,
            t: c + ce as f32 * 0.31,
            local: h,
            ph: u + ce as f32 * 0.25,
            talk,
            facing: oe,
            prop: toon::prop_for(&jp, ce, m, w, g).map(|q| q.kind.as_str()),
            look2: if m > 1 && !w { oe * 0.8 } else { (c * 0.8).sin() * 0.6 },
        };
        actor(e, &l, ne, 1.45, &act);
    }
    if let Some(hp) = jp.iter().find(|q| q.who >= m) {
        let de = kit::clamp01(h / 0.5);
        let ce = 700.0 - (1.0 - de) * 900.0 + if de >= 1.0 { (h * 6.0).sin().abs() * -30.0 * (1.0 - (h - 0.5)).max(0.0) } else { 0.0 };
        prop(e, &l, &hp.kind, 540.0, ce, 2.2, c);
    }
    if toon::has(a, "rain") {
        for de in 0..90 {
            let df = de as f32;
            let ce = ki(df) * (W + 200.0) - 100.0;
            let yy = (ki(df + 9.0) * H + c * 1400.0) % (H + 200.0) - 100.0;
            e.begin_path();
            e.move_to(ce, yy);
            e.line_to(ce - 8.0, yy + 40.0);
            on(e, &l, 4.0);
        }
    }
    e.restore();
    sign(e, &l, &a.a);
    if fr.text("captions") != "off" {
        captions(e, &l, a, r, fr.num("wps", 3.0));
    }
    kit::post_effects(e, a, r);
    let gg = W.hypot(H) * 0.6;
    let jprev = if i > 0 { place(&n, i - 1, &y) } else { b };
    let next = n.get(i + 1);
    let vnext = match next {
        Some(nb) if !toon::has(nb, "title") => place(&n, i + 1, &y),
        _ => b,
    };
    let yx = if k[g] > -1000.0 { if tt { W / 2.0 } else { 540.0 + (k[g] - 540.0) * 0.75 } } else { W / 2.0 };
    let ie = H * 0.42;
    let mut re = f32::INFINITY;
    if i > 0 && (jprev != b || toon::has(&n[i - 1], "title")) && r < 0.45 {
        re = gg * kit::ease_in_out(r / 0.45);
    } else if toon::has(a, "end") && r > a.dur * 0.55 {
        re = gg * (1.0 - kit::ease_in_out(kit::clamp01((r - a.dur * 0.55) / (a.dur * 0.4))));
    } else if let Some(nb) = next {
        if (vnext != b || toon::has(nb, "title")) && r > a.dur - 0.3 {
            re = gg * (1.0 - kit::ease_in_out((r - (a.dur - 0.3)) / 0.3));
        }
    }
    if re < f32::INFINITY {
        iris(e, yx, ie, re);
    }
    film_look(e, &l, s, &o);
    fr.set_light(re > 1000.0);
}

impl Preset for Hose {
    /// The shared builder plus the `hose` toon stings and action sounds.
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::plan_from_beats(ctx, &kit::beats(ctx.fields), &crate::audio::Style::detect(ctx.fields).with_toon("hose"))
    }
    fn id(&self) -> &'static str {
        "hose"
    }
    fn name(&self) -> &'static str {
        "Hose story"
    }
    fn about(&self) -> &'static str {
        "A 1930s rubber-hose cartoon on old film, with iris wipes and art-deco title cards."
    }
    fn fields(&self) -> Vec<FieldDef> {
        toon::fields("hose")
    }
    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("hose")
    }
    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("hose", ctx.fields).total
    }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        toon::narration(ctx)
    }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "hose", &assets, |c, f| draw_hose(c, f, transparent));
    }
}
