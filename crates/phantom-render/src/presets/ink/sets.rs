//! The ink scene's places (`fR`): each a list of parallax layers `(p, draw)`;
//! `p ≤ 1` is drawn behind the cast, `p > 1` in front. Plus the light (`xpe`).

use std::f32::consts::PI;

use super::pen::*;
use super::Pal;
use crate::presets::kit::{mix, shade};
use crate::Canvas;

/// `xpe`: the light of a time of day.
pub struct Env {
    pub time: &'static str,
    pub pal: Pal,
    pub sky: [&'static str; 3],
    pub shade: &'static str,
    pub ground: &'static str,
    pub ground_shade: &'static str,
    pub wall: &'static str,
    pub wall_shade: &'static str,
    pub sun: &'static str,
    pub dim: f32,
}

pub fn env(time: &str, pal: Pal) -> Env {
    match time {
        "night" => Env {
            time: "night",
            pal,
            sky: ["#1E2558", "#2C3A7A", "#46518F"],
            shade: "#2E3D86",
            ground: "#3A3F6E",
            ground_shade: "#262A52",
            wall: "#4A4E86",
            wall_shade: "#30346A",
            sun: "#F3EED8",
            dim: 0.25,
        },
        "dusk" => Env {
            time: "dusk",
            pal,
            sky: ["#5767B5", "#E68B78", "#F4B46A"],
            shade: "#5160A8",
            ground: "#8C6A78",
            ground_shade: "#5E4C70",
            wall: "#E8A486",
            wall_shade: "#7C6AA0",
            sun: "#F8C55A",
            dim: 0.06,
        },
        _ => Env {
            time: "day",
            pal,
            sky: ["#9EC1EA", "#BCD6F0", "#DCEAF6"],
            shade: "#8F8DCB",
            ground: "#C9B48E",
            ground_shade: "#9F8FA8",
            wall: "#EAD9B8",
            wall_shade: "#A7A0C8",
            sun: "#FFF1C4",
            dim: 0.0,
        },
    }
}

const FS: f32 = -2600.0;
const BS: f32 = 2600.0;

pub const SETS: [&str; 10] = ["road", "street", "room", "office", "bar", "farm", "court", "bank", "city", "dump"];

/// The parallax factors of a set's layers (`fR[set].map(l => l.p)`).
pub fn layers(set: &str) -> &'static [f32] {
    match set {
        "street" => &[0.06, 0.3, 0.7, 1.0],
        "room" => &[0.55, 0.8, 1.0],
        "office" => &[0.55, 0.85, 1.0],
        "bar" => &[0.55, 1.0, 1.25],
        "farm" => &[0.06, 0.25, 0.55, 0.85, 1.0],
        "court" => &[0.55, 1.0],
        "bank" => &[0.55, 1.0, 1.25],
        "city" => &[0.06, 0.2, 0.6, 1.0],
        "dump" => &[0.06, 0.3, 0.6, 1.0, 1.3],
        _ => &[0.06, 0.22, 0.5, 0.82, 1.0, 1.3],
    }
}

fn hat(seed: f64) -> Hatch<'static> {
    hatch_opts(seed)
}

/// `z0`: sky, sun/moon, stars or clouds.
fn sky(c: &mut Canvas, t: &Env, n: f32, s: f32) {
    let [i, a, r] = t.sky;
    c.set_fill_style(i);
    c.fill_rect(FS * 2.0, -4200.0, (BS - FS) * 2.0, 4200.0 + s + 2000.0);
    shape(c, &[[FS * 2.0, -1500.0], [BS * 2.0, -1700.0], [BS * 2.0, s + 400.0], [FS * 2.0, s + 400.0]], Some(a), st(0.0, 3.0));
    shape(c, &[[FS * 2.0, s - 520.0], [BS * 2.0, s - 600.0], [BS * 2.0, s + 400.0], [FS * 2.0, s + 400.0]], Some(r), st(0.0, 4.0));
    let o = 260.0;
    let l = if t.time == "dusk" { s - 330.0 } else { -1500.0 };
    let cc = match t.time {
        "dusk" => 420.0,
        "night" => 130.0,
        _ => 160.0,
    };
    c.set_fill_style(if t.time == "night" { "rgba(243,238,216,0.12)" } else { "rgba(255,230,160,0.18)" });
    c.begin_path();
    c.arc(o, l, cc * 1.5, 0.0, PI * 2.0, false);
    c.fill();
    c.set_fill_style(t.sun);
    c.begin_path();
    c.arc(o, l, cc, 0.0, PI * 2.0, false);
    c.fill();
    if t.time == "night" {
        let mut h = Rng::new(41.0);
        c.set_fill_style("rgba(255,250,230,0.8)");
        let a0 = c.global_alpha();
        for u in 0..70 {
            let f = 0.5 + (n * (1.0 + h.next() * 2.0) + u as f32).sin() * 0.5;
            c.set_global_alpha(a0 * (0.4 + f * 0.6));
            let x = FS + h.next() * (BS - FS);
            let y = -3000.0 + h.next() * 2400.0;
            c.fill_rect(x, y, 5.0, 5.0);
        }
        c.set_global_alpha(a0);
    } else {
        let mut i = Rng::new(17.0);
        for a in 0..6 {
            let r = FS + (i.next() * (BS - FS) + n * (10.0 + a as f32 * 4.0)) % (BS - FS);
            let o = s - 700.0 - i.next() * 900.0;
            let l = 260.0 + i.next() * 300.0;
            let cc = if t.time == "dusk" { "#F6B392" } else { "#F4F6FA" };
            let h = shape(c, &[[r - l / 2.0, o], [r - l * 0.3, o - 50.0], [r, o - 80.0], [r + l * 0.3, o - 55.0], [r + l / 2.0, o], [r, o + 20.0]], Some(cc), st(0.0, 20.0 + a as f64));
            shadow(c, &h, &shade(cc, -0.12), r - l, o + 4.0, r + l, o - 10.0);
        }
    }
}

/// `E3`: flapping birds.
fn birds(c: &mut Canvas, t: f32, n: f32, s: usize, i: f64) {
    let mut a = Rng::new(i);
    for r in 0..s {
        let rf = r as f32;
        let x0 = a.next() * 3000.0;
        let sp = 60.0 + a.next() * 50.0;
        let o = FS + (x0 + t * sp) % (BS - FS);
        let l = n - a.next() * 500.0 + (t * 2.0 + rf).sin() * 20.0;
        let cc = (t * 9.0 + rf * 2.0).sin() * 14.0;
        stroke(c, &[[o - 24.0, l - cc], [o, l], [o + 24.0, l - cc]], st(3.6, i + r as f64));
    }
}

/// `W0`: a jagged hill line.
fn hills(c: &mut Canvas, t: &str, n: &str, s: f32, i: f32, a: f64) {
    let mut r = Rng::new(a);
    let mut o = vec![[FS * 1.5, 1200.0]];
    let mut x = FS * 1.5;
    while x <= BS * 1.5 {
        o.push([x, s - r.next() * i]);
        x += 380.0;
    }
    o.push([BS * 1.5, 1200.0]);
    let l = ze(c, &o, t, st(3.0, a));
    shadow(c, &l, n, FS, s - i, BS, s + 200.0);
}

/// `cl`: the floor.
fn floor(c: &mut Canvas, n: f64, s: &str, i: &str) -> Vec<Pt> {
    let a = ze(c, &[[FS * 1.5, -6.0], [BS * 1.5, 6.0], [BS * 1.5, 2400.0], [FS * 1.5, 2400.0]], s, st(4.0, n));
    shadow(c, &a, i, FS, 900.0, BS, 300.0);
    a
}

/// `$1`: a building with windows.
#[allow(clippy::too_many_arguments)]
fn building(c: &mut Canvas, t: &Env, n: f32, s: f32, i: f32, a: &str, r: f64, lit: bool, l: f32) {
    let cc = ze(c, &boxy(n, -i, s, i + 10.0, 0.01), a, st(4.0, r));
    shadow(c, &cc, &shade(a, -0.25), n + s * 0.65, -i - 400.0, n + s * 0.75, 200.0);
    let mut h = Rng::new(r);
    let dark = if t.time == "night" { "#2A2F5E".to_string() } else { shade(t.sky[1], -0.1) };
    let mut u = -i + 80.0;
    while u < -160.0 {
        let mut f = n + 50.0;
        while f < n + s - 80.0 {
            let p = lit && h.next() > 0.45 && (l * 0.3 + f).sin() > -0.8;
            ze(c, &boxy(f, u, 70.0, 90.0, 0.04), if p { "#F6D27A" } else { &dark }, st(3.0, r + f as f64 + u as f64));
            f += 130.0;
        }
        u += 150.0;
    }
}

fn wall(c: &mut Canvas, col: &str, seed: f64) -> Vec<Pt> {
    shape(c, &[[FS * 1.5, -3200.0], [BS * 1.5, -3200.0], [BS * 1.5, 40.0], [FS * 1.5, 40.0]], Some(col), st(0.0, seed))
}

/// Draw layer `k` of `set` at time `n`.
pub fn draw_layer(c: &mut Canvas, set: &str, k: usize, t: &Env, n: f32) {
    let p = &t.pal;
    match (set, k) {
        // ── road ──
        ("road", 0) => sky(c, t, n, -260.0),
        ("road", 1) => hills(c, &mix(t.shade, t.sky[2], 0.3), &shade(t.shade, -0.1), -240.0, 160.0, 51.0),
        ("road", 2) => {
            hills(c, &mix(t.ground, "#6E8A5A", 0.4), t.ground_shade, -120.0, 60.0, 52.0);
            for s in [-1500.0f32, -300.0, 900.0, 2100.0] {
                stroke(c, &[[s, 0.0], [s + 6.0, -1150.0]], st(14.0, s as f64).color("#5A3A2A").flat());
                stroke(c, &[[s - 90.0, -1080.0], [s + 90.0, -1084.0]], st(9.0, s as f64 + 1.0).flat());
            }
            for s in [0.0f32, 50.0] {
                for i in [-1500.0f32, -300.0, 900.0] {
                    stroke(c, &[[i - 80.0, -1080.0 + s], [i + 520.0, -1000.0 + s + (n * 1.4).sin() * 6.0], [i + 1120.0, -1080.0 + s]], st(2.4, (i + s) as f64).flat());
                }
            }
            birds(c, n, -1300.0, 4, 13.0);
        }
        ("road", 3) => {
            let s = "#C2473A";
            let i = ze(c, &[[-1500., -40.], [-1500., -300.], [-1180., -300.], [-1120., -470.], [-860., -470.], [-800., -300.], [-620., -290.], [-610., -40.]], s, st(4.4, 61.0));
            shadow(c, &i, &shade(s, -0.28), -1400.0, -500.0, -1100.0, 0.0);
            ze(c, &boxy(-1100.0, -450.0, 220.0, 140.0, 0.06), &mix(t.sky[1], "#FFFFFF", 0.2), st(3.4, 62.0));
            for a in [-1360.0f32, -760.0] {
                ze(c, &ov(a, -40.0, 100.0, 100.0, 14), "#241A1E", st(4.0, a as f64));
                ze(c, &ov(a, -40.0, 44.0, 44.0, 10), "#9A98A4", st(3.0, a as f64 + 1.0));
            }
            sparkle(c, -1000.0, -420.0, 26.0, n);
        }
        ("road", 4) => {
            floor(c, 71.0, &mix(t.ground, "#55506A", 0.45), t.ground_shade);
            let mut x = -2400.0;
            while x < 2400.0 {
                ze(c, &boxy(x, 220.0, 200.0, 22.0, 0.2), "#E8D9A8", st(2.4, 72.0 + x as f64));
                x += 360.0;
            }
            hatch(c, None, -2400.0, 40.0, 4800.0, 700.0, 160, Hatch { len: 10.0, color: "rgba(255,240,220,0.3)", ..hat(73.0) });
        }
        ("road", 5) => {
            let col = mix(t.ground_shade, "#3A5A3A", 0.5);
            hatch(c, None, -2200.0, 380.0, 4400.0, 400.0, 120, Hatch { len: 46.0, angle: -1.5, spread: 0.7, color: &col, w: 5.0, seed: 75.0 });
        }
        // ── street ──
        ("street", 0) => sky(c, t, n, -900.0),
        ("street", 1) => {
            let col = mix(t.wall_shade, t.sky[2], 0.3);
            for (i, s) in [-2200.0f32, -1500.0, -700.0, 300.0, 1200.0, 2000.0].into_iter().enumerate() {
                building(c, t, s, 640.0, 1500.0 + (i % 3) as f32 * 300.0, &col, 81.0 + i as f64, t.time == "night", n);
            }
        }
        ("street", 2) => {
            let s = [p.accent2, p.blue, p.accent, "#7A8A6A"];
            for (a, i) in [-2000.0f32, -1150.0, -300.0, 550.0, 1400.0].into_iter().enumerate() {
                let r = mix(s[a % 4], t.wall, 0.45);
                building(c, t, i, 820.0, 1150.0, &r, 91.0 + a as f64, t.time != "day", n);
                let o = ze(c, &[[i + 60.0, -420.0], [i + 760.0, -420.0], [i + 800.0, -320.0], [i + 20.0, -320.0]], if a % 2 == 1 { p.accent2 } else { p.blue }, st(4.0, 96.0 + a as f64));
                c.save();
                c.begin_path();
                c.move_to(o[0][0], o[0][1]);
                for q in &o[1..] {
                    c.line_to(q[0], q[1]);
                }
                c.close_path();
                c.clip();
                c.set_fill_style("rgba(255,255,255,0.75)");
                let mut l = i;
                while l < i + 800.0 {
                    c.fill_rect(l, -430.0, 36.0, 120.0);
                    l += 80.0;
                }
                c.restore();
                c.save();
                c.translate(i + 700.0, -620.0);
                c.rotate((n * 1.6 + a as f32).sin() * 0.06);
                ze(c, &boxy(-70.0, 0.0, 140.0, 90.0, 0.08), p.pale, st(3.4, 99.0 + a as f64));
                c.restore();
            }
        }
        ("street", 3) => {
            floor(c, 101.0, &mix(t.wall, "#9A92A0", 0.5), t.ground_shade);
            let mut s = -2400.0;
            while s < 2400.0 {
                stroke(c, &[[s, 10.0], [s - 140.0, 800.0]], st(2.4, 102.0 + s as f64).color(HATCH));
                s += 300.0;
            }
            stroke(c, &[[900., 0.], [904., -1400.]], st(20.0, 104.0).color("#2E2A3A").flat());
            ze(c, &boxy(840.0, -1500.0, 130.0, 110.0, 0.2), if t.time == "night" { "#FBE3A0" } else { "#E8E0C8" }, st(4.0, 105.0));
            if t.time == "night" {
                c.set_fill_style("rgba(251,227,160,0.16)");
                c.begin_path();
                c.move_to(860.0, -1400.0);
                c.line_to(950.0, -1400.0);
                c.line_to(1300.0, 300.0);
                c.line_to(500.0, 300.0);
                c.close_path();
                c.fill();
            }
            sparkle(c, 905.0, -1450.0, 30.0, n);
            birds(c, n, -1600.0, 3, 107.0);
        }
        // ── room ──
        ("room", 0) => {
            let s = wall(c, &if t.time == "night" { "#4A4E86".to_string() } else { mix(p.pale, t.wall, 0.4) }, 111.0);
            shadow(c, &s, if t.time == "night" { "#30346A" } else { t.wall_shade }, 300.0, -3200.0, -400.0, 100.0);
            let i = -760.0;
            ze(c, &boxy(i, -1700.0, 640.0, 820.0, 0.02), if t.time == "night" { "#1E2558" } else { t.sky[1] }, st(6.0, 112.0));
            stroke(c, &[[i + 320.0, -1700.0], [i + 320.0, -880.0]], st(8.0, 113.0).flat());
            stroke(c, &[[i, -1290.0], [i + 640.0, -1290.0]], st(8.0, 114.0).flat());
            c.set_fill_style(if t.time == "night" { "rgba(160,180,255,0.12)" } else { "rgba(255,214,150,0.3)" });
            c.begin_path();
            c.move_to(i, -1700.0);
            c.line_to(i + 640.0, -1700.0);
            c.line_to(i + 1900.0, 200.0);
            c.line_to(i + 900.0, 200.0);
            c.close_path();
            c.fill();
            let mut a = Rng::new(115.0);
            c.set_fill_style("rgba(255,245,220,0.7)");
            for r in 0..26 {
                let rf = r as f32;
                let x = i + 300.0 + a.next() * 1300.0 + (n * 0.6 + rf).sin() * 30.0;
                let y = -1500.0 + a.next() * 1500.0 + (n * 0.5 + rf).cos() * 30.0;
                c.fill_rect(x, y, 5.0, 5.0);
            }
            ze(c, &boxy(260.0, -1720.0, 420.0, 320.0, 0.03), "#8A5A34", st(4.0, 116.0));
            ze(c, &boxy(300.0, -1680.0, 340.0, 240.0, 0.03), p.accent, st(3.0, 117.0));
            c.save();
            c.begin_path();
            c.rect(300.0, -1680.0, 340.0, 240.0);
            c.clip();
            hills(c, p.blue, &shade(p.blue, -0.2), -1500.0, 40.0, 118.0);
            c.restore();
        }
        ("room", 1) => {
            let s = p.accent2;
            let i = ze(c, &boxy(-200.0, -620.0, 1300.0, 360.0, 0.12), &shade(s, -0.08), st(4.4, 121.0));
            shadow(c, &i, &shade(s, -0.3), 300.0, -700.0, 500.0, 0.0);
            ze(c, &boxy(-260.0, -330.0, 1420.0, 330.0, 0.1), s, st(4.4, 122.0));
            ze(c, &boxy(-300.0, -520.0, 180.0, 520.0, 0.2), &shade(s, -0.12), st(4.4, 123.0));
            ze(c, &boxy(1080.0, -520.0, 180.0, 520.0, 0.2), &shade(s, -0.12), st(4.4, 124.0));
            stroke(c, &[[1400., 0.], [1400., -1200.]], st(12.0, 125.0).flat());
            ze(c, &[[1260., -1200.], [1540., -1200.], [1480., -1440.], [1320., -1440.]], "#F6D27A", st(4.0, 126.0));
            sparkle(c, 1400.0, -1180.0, 30.0, n);
        }
        ("room", 2) => {
            let fl = floor(c, 131.0, "#9A6A44", "#6E4A34");
            let mut s = -2600.0;
            while s < 2600.0 {
                stroke(c, &[[s, 0.0], [s - 300.0, 1000.0]], st(2.4, 132.0 + s as f64).color(HATCH));
                s += 220.0;
            }
            hatch(c, Some(&fl), -2400.0, 20.0, 4800.0, 800.0, 120, Hatch { len: 18.0, angle: 2.0, color: "rgba(60,30,10,0.35)", ..hat(133.0) });
        }
        // ── office ──
        ("office", 0) => {
            let s = wall(c, &mix("#B8C8C4", t.wall, 0.3), 141.0);
            shadow(c, &s, &mix("#7E8EA8", t.wall_shade, 0.4), 500.0, -3200.0, 100.0, 100.0);
            ze(c, &boxy(-1500.0, -1800.0, 900.0, 900.0, 0.02), if t.time == "night" { "#1E2558" } else { t.sky[1] }, st(6.0, 142.0));
            let mut r = -1780.0;
            while r < -900.0 {
                stroke(c, &[[-1500.0, r], [-600.0, r + 4.0]], st(4.0, 143.0 + r as f64).flat());
                r += 60.0;
            }
            c.set_fill_style(if t.time == "night" { "rgba(150,170,255,0.08)" } else { "rgba(255,230,170,0.22)" });
            for r in 0..7 {
                let o = r as f32 * 120.0;
                c.begin_path();
                c.move_to(-1500.0, -1780.0 + o);
                c.line_to(-600.0, -1780.0 + o);
                c.line_to(600.0, -400.0 + o);
                c.line_to(-300.0, -400.0 + o);
                c.close_path();
                c.fill();
            }
            ze(c, &ov(800.0, -1700.0, 120.0, 120.0, 16), "#F6F1E4", st(4.0, 145.0));
            let i = n.floor() * 0.105;
            stroke(c, &[[800.0, -1700.0], [800.0 + i.sin() * 90.0, -1700.0 - i.cos() * 90.0]], st(4.0, 146.0));
            stroke(c, &[[800., -1700.], [860., -1740.]], st(6.0, 147.0));
            let a = ze(c, &boxy(1300.0, -900.0, 360.0, 900.0, 0.03), "#8E9AA8", st(4.0, 148.0));
            shadow(c, &a, "#6A7484", 1560.0, -1000.0, 1580.0, 0.0);
            let mut r = -860.0;
            while r < 0.0 {
                stroke(c, &[[1420.0, r + 100.0], [1540.0, r + 100.0]], st(6.0, 149.0 + r as f64).flat());
                r += 220.0;
            }
        }
        ("office", 1) => {
            ze(c, &[[-1300., -560.], [1100., -560.], [1100., -480.], [-1300., -480.]], "#8A5A34", st(4.4, 151.0));
            ze(c, &boxy(-1240.0, -480.0, 120.0, 480.0, 0.04), "#6E4628", st(4.0, 152.0));
            ze(c, &boxy(960.0, -480.0, 120.0, 480.0, 0.04), "#6E4628", st(4.0, 153.0));
            ze(c, &boxy(-700.0, -1020.0, 520.0, 380.0, 0.04), "#2A2430", st(4.4, 154.0));
            c.set_fill_style(mix(p.blue, "#9AD0FF", 0.3 + (n * 7.0).sin() * 0.08));
            c.fill_rect(-670.0, -990.0, 460.0, 310.0);
            stroke(c, &[[-440., -640.], [-440., -560.]], st(18.0, 155.0).flat());
            ze(c, &[[600., -560.], [760., -560.], [740., -700.], [620., -700.]], "#C8723A", st(4.0, 156.0));
            for s in 0..5 {
                let sf = s as f32;
                ze(c, &oval(640.0 + sf * 30.0 + (n + sf).sin() * 6.0, -760.0 - sf * 30.0, 30.0, 70.0, 8, (sf - 2.0) * 0.4), "#5E9A5A", st(3.0, 157.0 + s as f64));
            }
        }
        ("office", 2) => {
            floor(c, 161.0, "#7A8090", "#5A5E74");
            hatch(c, None, -2400.0, 20.0, 4800.0, 800.0, 90, Hatch { len: 12.0, color: "rgba(255,255,255,0.15)", ..hat(162.0) });
        }
        // ── bar ──
        ("bar", 0) => {
            let s = wall(c, "#6A3E2C", 171.0);
            shadow(c, &s, "#4A2A20", 700.0, -3200.0, 200.0, 100.0);
            let mut i = -2600.0;
            while i < 2600.0 {
                stroke(c, &[[i, -3000.0], [i + 6.0, 0.0]], st(3.0, 172.0 + i as f64).color("rgba(23,11,8,0.5)").flat());
                i += 260.0;
            }
            for i in [-1700.0f32, -1350.0] {
                ze(c, &boxy(-1600.0, i, 3000.0, 40.0, 0.1), "#8A5A34", st(4.0, 173.0 + i as f64));
                let mut a = Rng::new(174.0 + i as f64);
                let mut r = -1550.0;
                while r < 1350.0 {
                    let cols = [p.accent, "#4E8A5A", p.accent2, "#C9A77A"];
                    let o = cols[(a.next() * 4.0).floor() as usize % 4];
                    let l = 160.0 + a.next() * 80.0;
                    ze(c, &[[r, i], [r + 60.0, i], [r + 60.0, i - l * 0.65], [r + 42.0, i - l], [r + 18.0, i - l], [r, i - l * 0.65]], o, st(3.0, 175.0 + r as f64 + i as f64));
                    if a.next() > 0.6 {
                        sparkle(c, r + 44.0, i - l * 0.5, 16.0, n + r);
                    }
                    r += 120.0;
                }
            }
            for i in [-900.0f32, 300.0, 1400.0] {
                let a = (n * 1.1 + i).sin() * 30.0;
                stroke(c, &[[i, -3000.0], [i + a, -2100.0]], st(4.0, 176.0 + i as f64).flat());
                ze(c, &[[i + a - 140.0, -1980.0], [i + a + 140.0, -1980.0], [i + a + 60.0, -2100.0], [i + a - 60.0, -2100.0]], "#3A5A4A", st(4.0, 177.0 + i as f64));
                c.set_fill_style("rgba(255,214,140,0.14)");
                c.begin_path();
                c.move_to(i + a - 140.0, -1980.0);
                c.line_to(i + a + 140.0, -1980.0);
                c.line_to(i + a + 500.0, -300.0);
                c.line_to(i + a - 500.0, -300.0);
                c.close_path();
                c.fill();
            }
        }
        ("bar", 1) => {
            floor(c, 181.0, "#5A3424", "#3E2218");
        }
        ("bar", 2) => {
            let s = ze(c, &[[-2600., -700.], [2600., -700.], [2600., 1400.], [-2600., 1400.]], "#8A5434", st(5.0, 191.0));
            shadow(c, &s, "#6A3C24", -2600.0, -500.0, 2600.0, -520.0);
            stroke(c, &[[-2600., -640.], [2600., -640.]], st(4.0, 192.0).flat());
            for i in 0..4 {
                let k = (n * 60.0 + i as f32 * 140.0) % 600.0;
                let a = -800.0 - k;
                c.set_fill_style(format!("rgba(240,230,220,{})", (1.0 - k / 600.0) * 0.18));
                c.begin_path();
                c.ellipse(-1700.0 + (n + i as f32).sin() * 40.0, a, 60.0 + i as f32 * 10.0, 40.0, 0.0, 0.0, PI * 2.0, false);
                c.fill();
            }
        }
        // ── farm ──
        ("farm", 0) => sky(c, t, n, -300.0),
        ("farm", 1) => hills(c, &mix("#7A9A5A", t.shade, 0.35), &shade(t.shade, -0.05), -280.0, 180.0, 201.0),
        ("farm", 2) => {
            let s = "#B8453A";
            let i = ze(c, &[[-1500., 0.], [-1500., -700.], [-1150., -1000.], [-800., -700.], [-800., 0.]], s, st(4.4, 211.0));
            shadow(c, &i, &shade(s, -0.3), -1150.0, -1100.0, -1000.0, 100.0);
            stroke(c, &[[-1400., -40.], [-900., -500.]], st(6.0, 212.0).color("#F2E8D8"));
            stroke(c, &[[-1400., -500.], [-900., -40.]], st(6.0, 213.0).color("#F2E8D8"));
            stroke(c, &[[1300., 0.], [1340., -1300.]], st(16.0, 214.0).color("#6A5A54").flat());
            c.save();
            c.translate(1340.0, -1300.0);
            c.rotate(n * 0.8);
            for a in 0..4 {
                c.rotate(PI / 2.0);
                ze(c, &[[-20., 0.], [20., 0.], [36., -320.], [-10., -320.]], "#E8E0D0", st(3.4, 215.0 + a as f64));
            }
            c.restore();
            birds(c, n, -1500.0, 4, 216.0);
        }
        ("farm", 3) => {
            let mut x = -2600.0;
            while x < 2600.0 {
                stroke(c, &[[x, 0.0], [x + 4.0, -300.0]], st(14.0, 221.0 + x as f64).color("#8A6A4A").flat());
                x += 300.0;
            }
            stroke(c, &[[-2600., -230.], [2600., -226.]], st(10.0, 222.0).color("#8A6A4A").flat());
            stroke(c, &[[-2600., -120.], [2600., -118.]], st(10.0, 223.0).color("#8A6A4A").flat());
        }
        ("farm", 4) => {
            let fl = floor(c, 231.0, &mix("#A8A05A", t.ground, 0.4), t.ground_shade);
            hatch(c, Some(&fl), -2400.0, 30.0, 4800.0, 800.0, 200, Hatch { len: 26.0, angle: -1.6, color: "rgba(60,80,30,0.4)", w: 3.0, ..hat(232.0) });
        }
        // ── court ──
        ("court", 0) => {
            let s = wall(c, "#8A5A3A", 241.0);
            shadow(c, &s, "#62402A", 900.0, -3200.0, 300.0, 100.0);
            let mut r = -2400.0;
            while r < 2400.0 {
                ze(c, &boxy(r, -2600.0, 400.0, 1800.0, 0.02), "#7A4E32", st(3.0, 242.0 + r as f64));
                r += 480.0;
            }
            ze(c, &ov(0.0, -1900.0, 220.0, 220.0, 20), p.accent, st(5.0, 243.0));
            stroke(c, &ov(0.0, -1900.0, 170.0, 170.0, 20), st(3.0, 244.0).closed());
            stroke(c, &[[1500., 0.], [1500., -1800.]], st(10.0, 245.0).flat());
            let i = (n * 2.0).sin() * 30.0;
            ze(c, &[[1500., -1780.], [1900.0 + i, -1760.], [1880.0 - i, -1460.], [1500., -1480.]], p.blue, st(4.0, 246.0));
            let a = ze(c, &boxy(-900.0, -1050.0, 1800.0, 1050.0, 0.01), "#6A3C24", st(5.0, 247.0));
            shadow(c, &a, "#4E2A18", 300.0, -1100.0, 500.0, 100.0);
            let mut r = -820.0;
            while r < 900.0 {
                stroke(c, &boxy(r, -960.0, 280.0, 860.0, 0.02), st(3.0, 248.0 + r as f64).closed());
                r += 340.0;
            }
        }
        ("court", 1) => {
            floor(c, 251.0, "#6E4A34", "#4E3424");
        }
        // ── bank ──
        ("bank", 0) => {
            let s = wall(c, "#E6DCC8", 261.0);
            shadow(c, &s, "#B8AEC4", 700.0, -3200.0, 200.0, 100.0);
            for a in [-1900.0f32, -1100.0, 1100.0, 1900.0] {
                let r = ze(c, &boxy(a - 140.0, -2600.0, 280.0, 2600.0, 0.02), "#F2EBDD", st(4.0, 262.0 + a as f64));
                shadow(c, &r, "#C8BED2", a + 40.0, -2600.0, a + 60.0, 0.0);
                let mut o = -100.0;
                while o <= 100.0 {
                    stroke(c, &[[a + o, -2500.0], [a + o + 2.0, -80.0]], st(2.0, 263.0 + a as f64 + o as f64).color(HATCH));
                    o += 66.0;
                }
            }
            let i = ze(c, &ov(0.0, -1300.0, 620.0, 620.0, 28), "#A6A8B6", st(5.0, 264.0));
            shadow(c, &i, "#7E8092", -700.0, -600.0, 700.0, -2000.0);
            stroke(c, &ov(0.0, -1300.0, 480.0, 480.0, 24), st(3.4, 265.0).closed());
            for a in 0..12 {
                let r = a as f32 / 12.0 * PI * 2.0;
                ze(c, &ov(r.cos() * 550.0, -1300.0 + r.sin() * 550.0, 24.0, 24.0, 8), "#D6D8E2", st(2.4, 266.0 + a as f64));
            }
            c.save();
            c.translate(0.0, -1300.0);
            c.rotate(n * 0.4);
            for a in 0..3 {
                c.rotate(PI / 3.0);
                stroke(c, &[[-260., 0.], [260., 0.]], st(18.0, 267.0 + a as f64).color("#C9A24A").flat());
            }
            c.restore();
            sparkle(c, 180.0, -1680.0, 34.0, n);
        }
        ("bank", 1) => {
            floor(c, 271.0, "#C9BBA8", "#9A8EA6");
        }
        ("bank", 2) => {
            let s = ze(c, &[[-2600., -560.], [-1100., -560.], [-1100., 1400.], [-2600., 1400.]], "#7A4E32", st(5.0, 281.0));
            shadow(c, &s, "#5A3622", -1600.0, -600.0, -1500.0, 1400.0);
        }
        // ── city ──
        ("city", 0) => sky(c, t, n, -500.0),
        ("city", 1) => {
            let col = mix(t.shade, t.sky[0], 0.4);
            for (i, s) in [-2400.0f32, -1800.0, -1300.0, -700.0, -100.0, 500.0, 1100.0, 1700.0, 2300.0].into_iter().enumerate() {
                building(c, t, s, 500.0, 1400.0 + ((i * 37) % 5) as f32 * 260.0, &col, 291.0 + i as f64, true, n);
            }
        }
        ("city", 2) => {
            let col = mix(t.wall_shade, t.sky[1], 0.25);
            for (i, s) in [-2200.0f32, -1100.0, 0.0, 1100.0, 2100.0].into_iter().enumerate() {
                building(c, t, s, 900.0, 1000.0 + (i % 2) as f32 * 400.0, &col, 301.0 + i as f64, true, n);
            }
            ze(c, &boxy(-600.0, -2000.0, 340.0, 300.0, 0.2), "#7A5A44", st(4.0, 306.0));
            ze(c, &[[-640., -2000.], [-430., -2160.], [-220., -2000.]], "#5A4234", st(4.0, 307.0));
        }
        ("city", 3) => {
            floor(c, 311.0, &mix(t.wall_shade, "#000555", 0.4), t.ground_shade);
            stroke(c, &[[-2600., -260.], [2600., -260.]], st(10.0, 312.0).flat());
            let mut x = -2600.0;
            while x < 2600.0 {
                stroke(c, &[[x, -260.0], [x, 0.0]], st(6.0, 313.0 + x as f64).flat());
                x += 200.0;
            }
        }
        // ── dump ──
        ("dump", 0) => sky(c, t, n, -340.0),
        ("dump", 1) => {
            hills(c, &mix("#5E5A6E", t.shade, 0.3), &shade(t.shade, -0.15), -360.0, 520.0, 321.0);
            for s in 0..6 {
                let sf = s as f32;
                let i = n * 0.6 + sf * 1.05;
                let a = i.cos() * (500.0 + sf * 60.0);
                let r = -1400.0 + (i * 1.3).sin() * 200.0;
                let o = (n * 8.0 + sf).sin() * 18.0;
                stroke(c, &[[a - 34.0, r - o], [a - 6.0, r + 6.0], [a, r], [a + 6.0, r + 6.0], [a + 34.0, r - o]], st(4.0, 322.0 + s as f64).color("#F2F0EA"));
            }
        }
        ("dump", 2) => {
            let mut s = Rng::new(331.0);
            for r in 0..26 {
                let o = -2600.0 + s.next() * 5200.0;
                let l = -60.0 - s.next() * 600.0;
                let cc = 120.0 + s.next() * 120.0;
                let h = ["#2B2A33", "#3A3844", "#46434F"][(s.next() * 3.0).floor() as usize % 3];
                let u = ze(c, &[[o - cc, l + cc * 0.5], [o - cc * 0.8, l - cc * 0.3], [o - cc * 0.1, l - cc * 0.6], [o + cc * 0.7, l - cc * 0.4], [o + cc, l + cc * 0.5]], h, st(3.6, 332.0 + r as f64));
                shadow(c, &u, &shade(h, 0.15), o, l - cc, o + cc, l + cc);
                if s.next() > 0.6 {
                    let col = [p.accent, p.accent2, p.pale][(s.next() * 3.0).floor() as usize % 3];
                    ze(c, &boxy(o - 40.0, l - cc * 0.6, 70.0, 50.0, 0.1), col, st(2.6, 333.0 + r as f64));
                }
            }
            let i = 1300.0 + (n * 0.5).sin() * 120.0;
            let a = -80.0;
            ze(c, &boxy(i - 260.0, a - 420.0, 360.0, 260.0, 0.06), "#E2A93A", st(4.4, 341.0));
            ze(c, &boxy(i - 330.0, a - 200.0, 520.0, 200.0, 0.08), "#D69630", st(4.4, 342.0));
            ze(c, &boxy(i - 380.0, a - 40.0, 620.0, 80.0, 0.4), "#2A2430", st(4.0, 343.0));
            ze(c, &[[i + 190.0, a - 260.0], [i + 330.0, a - 300.0], [i + 340.0, a + 40.0], [i + 200.0, a + 30.0]], "#9A9AA8", st(4.0, 344.0));
            ze(c, &boxy(i - 220.0, a - 400.0, 160.0, 140.0, 0.04), &mix(t.sky[1], "#FFFFFF", 0.3), st(3.0, 345.0));
            for r in 0..4 {
                let o = (n * 0.7 + r as f32 * 0.25) % 1.0;
                c.set_fill_style(format!("rgba(70,64,80,{})", (1.0 - o) * 0.35));
                c.begin_path();
                c.ellipse(i - 40.0 + o * 120.0, a - 460.0 - o * 400.0, 40.0 + o * 80.0, 30.0 + o * 60.0, 0.0, 0.0, PI * 2.0, false);
                c.fill();
            }
        }
        ("dump", 3) => {
            let fl = floor(c, 351.0, &mix("#7A6A5A", t.ground, 0.3), t.ground_shade);
            hatch(c, Some(&fl), -2400.0, 20.0, 4800.0, 800.0, 140, Hatch { len: 20.0, angle: 0.3, spread: 2.5, color: "rgba(23,11,8,0.4)", w: 3.0, seed: 352.0 });
        }
        ("dump", 4) => {
            for x in [-2400.0f32, -1900.0, 1900.0, 2400.0] {
                stroke(c, &[[x, 500.0], [x + 6.0, -1300.0]], st(18.0, 361.0 + x as f64).color("#8E8C96").flat());
            }
            c.set_stroke_style("rgba(142,140,150,0.5)");
            c.set_line_width(3.0);
            for x in [-2600.0f32, -2530., -2460., -2390., -2320., -2250., -2180., -2110., -2040., -1970., 1900., 1970., 2040., 2110., 2180., 2250., 2320., 2390.] {
                c.begin_path();
                c.move_to(x, -1300.0);
                c.line_to(x + 900.0, 500.0);
                c.move_to(x + 900.0, -1300.0);
                c.line_to(x, 500.0);
                c.stroke();
            }
        }
        _ => {}
    }
}
