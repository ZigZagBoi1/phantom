//! Props of the ink scene (`PW`): drawn in the hand of a cast member or big on an
//! insert shot.

use super::pen::*;
use super::Pal;
use crate::presets::kit::shade;
use crate::Canvas;

pub const GOLD: &str = "#F2C14A";
const GREEN: &str = "#7FB86A";
const STEEL: &str = "#B9BCC8";

fn chakra(c: &mut Canvas, size: f32) {
    c.set_font(&format!("700 {size}px \"Chakra Petch\", sans-serif"));
}

/// `PW(e, kind, x, y, scale, t, palette)`.
#[allow(clippy::too_many_arguments)]
pub fn prop(c: &mut Canvas, kind: &str, n: f32, s: f32, i: f32, a: f32, r: &Pal) {
    c.save();
    c.translate(n, s);
    c.scale(i, i);
    let o = 91.0;
    match kind {
        "cash" => {
            for l in (0..3).rev() {
                let lf = l as f32;
                let p = ze(c, &boxy(-80.0 + lf * 6.0, -40.0 - lf * 12.0, 160.0, 80.0, 0.06), GREEN, st(3.4, o + lf as f64));
                shadow(c, &p, &shade(GREEN, -0.18), -100.0, 20.0, 100.0, -20.0);
                stroke(c, &ov(lf * 6.0, -lf * 12.0, 22.0, 22.0, 10), st(2.4, o + 5.0 + l as f64).closed());
            }
            c.set_fill_style("#E8DFC8");
            c.fill_rect(-14.0, -66.0, 28.0, 84.0);
            stroke(c, &[[-14.0, -66.0], [-14.0, 18.0]], st(2.0, o + 9.0));
            stroke(c, &[[14.0, -66.0], [14.0, 18.0]], st(2.0, o + 10.0));
        }
        "bag" => {
            let l = ze(c, &[[-30., -70.], [30., -70.], [70., -10.], [80., 50.], [40., 80.], [-40., 80.], [-80., 50.], [-70., -10.]], "#C9A77A", st(4.0, o));
            shadow(c, &l, "#A3825A", -20.0, -80.0, -60.0, 80.0);
            stroke(c, &[[-34., -64.], [0., -54.], [34., -64.]], st(5.0, o + 1.0));
            c.set_fill_style(INK);
            chakra(c, 70.0);
            c.set_text_align_str("center");
            c.fill_text("$", 0.0, 46.0);
        }
        "ring" => {
            stroke(c, &ov(0.0, 10.0, 50.0, 40.0, 16), st(16.0, o).closed().color(GOLD));
            stroke(c, &ov(0.0, 10.0, 58.0, 48.0, 16), st(3.0, o + 1.0).closed());
            let p = ze(c, &[[0., -60.], [26., -34.], [0., -14.], [-26., -34.]], "#BFE6F2", st(3.0, o + 2.0));
            shadow(c, &p, "#8CC4D8", 0.0, -60.0, 0.0, -14.0);
            sparkle(c, 8.0, -44.0, 22.0, a);
        }
        "coin" => {
            let l = ze(c, &ov(0.0, 0.0, 70.0, 70.0, 18), GOLD, st(4.0, o));
            shadow(c, &l, &shade(GOLD, -0.2), -80.0, 60.0, 80.0, -60.0);
            stroke(c, &ov(0.0, 0.0, 52.0, 52.0, 16), st(2.4, o + 1.0).closed().color(HATCH));
            c.set_fill_style(INK);
            chakra(c, 64.0);
            c.set_text_align_str("center");
            c.fill_text("\u{20BF}", 0.0, 22.0);
            sparkle(c, 30.0, -36.0, 20.0, a);
        }
        "phone" => {
            shape(c, &boxy(-40.0, -78.0, 80.0, 156.0, 0.16), Some("#2A2430"), st(4.0, o));
            c.set_fill_style(r.blue);
            c.fill_rect(-30.0, -64.0, 60.0, 120.0);
            c.set_fill_style("rgba(255,255,255,0.35)");
            c.fill_rect(-30.0, -64.0, 18.0, 120.0);
        }
        "letter" => {
            let l = ze(c, &boxy(-90.0, -60.0, 180.0, 120.0, 0.04), r.pale, st(3.6, o));
            shadow(c, &l, &shade(r.pale, -0.12), -90.0, 60.0, 90.0, -10.0);
            stroke(c, &[[-90., -60.], [0., 6.], [90., -60.]], st(3.0, o + 1.0));
            ze(c, &ov(0.0, 12.0, 16.0, 16.0, 10), r.accent2, st(2.4, o + 2.0));
        }
        "laptop" => {
            ze(c, &[[-90., -110.], [90., -110.], [86., 0.], [-86., 0.]], "#3A3440", st(4.0, o));
            c.set_fill_style(r.blue);
            c.fill_rect(-76.0, -98.0, 152.0, 88.0);
            ze(c, &[[-110., 0.], [110., 0.], [124., 22.], [-124., 22.]], STEEL, st(4.0, o + 1.0));
        }
        "chart" => {
            let l = ze(c, &boxy(-90.0, -90.0, 180.0, 180.0, 0.04), r.pale, st(3.6, o));
            shadow(c, &l, &shade(r.pale, -0.1), -90.0, 90.0, 90.0, 20.0);
            // JS: `Math.sin(t * 0.7) > -2` is always true (the line always rises).
            stroke(c, &[[-66., 40.], [-30., 10.], [0., 30.], [30., -20.], [66., -60.]], st(6.0, o + 1.0).color("#3FA34D").flat());
            stroke(c, &[[-70., -70.], [-70., 66.], [70., 66.]], st(2.6, o + 2.0).flat());
        }
        "keys" => {
            stroke(c, &ov(-30.0, -30.0, 26.0, 26.0, 12), st(6.0, o).closed().color(STEEL));
            for (l, rot) in [(0.0f32, 0.5f32), (10.0, 1.1)] {
                c.save();
                c.translate(-14.0 + l, -14.0);
                c.rotate(rot);
                ze(
                    c,
                    &[[-10., 0.], [10., 0.], [8., 90.], [20., 96.], [20., 110.], [-8., 112.], [-10., 0.]],
                    if l != 0.0 { GOLD } else { STEEL },
                    st(3.0, o + 2.0 + l as f64),
                );
                c.restore();
            }
        }
        "briefcase" => {
            stroke(c, &[[-30., -70.], [-30., -90.], [30., -90.], [30., -70.]], st(7.0, o).flat());
            let l = ze(c, &boxy(-110.0, -70.0, 220.0, 140.0, 0.1), "#6A3C24", st(4.0, o + 1.0));
            shadow(c, &l, "#4E2A18", -110.0, 70.0, 110.0, -20.0);
            c.set_fill_style(GOLD);
            c.fill_rect(-14.0, -16.0, 28.0, 22.0);
        }
        "drive" => {
            let l = ze(c, &boxy(-80.0, -110.0, 160.0, 220.0, 0.08), STEEL, st(4.0, o));
            shadow(c, &l, &shade(STEEL, -0.18), -80.0, 110.0, 80.0, 0.0);
            stroke(c, &ov(0.0, -20.0, 52.0, 52.0, 16), st(3.0, o + 1.0).closed());
            stroke(c, &ov(0.0, -20.0, 10.0, 10.0, 8), st(3.0, o + 2.0).closed());
            stroke(c, &[[0., -20.], [46., 50.]], st(4.0, o + 3.0));
            c.set_fill_style("#2E7D3A");
            c.fill_rect(-70.0, 78.0, 140.0, 22.0);
            sparkle(c, 40.0, -86.0, 18.0, a);
        }
        "trashbag" => {
            let l = ze(
                c,
                &[[-20., -110.], [20., -110.], [30., -80.], [90., -20.], [100., 60.], [60., 100.], [-60., 100.], [-100., 60.], [-90., -20.], [-30., -80.]],
                "#2B2A33",
                st(4.0, o),
            );
            shadow(c, &l, "#45434F", 10.0, -120.0, 80.0, 100.0);
            stroke(c, &[[-30., -86.], [0., -96.], [30., -86.]], st(3.0, o + 1.0));
            hatch(c, Some(&l), -90.0, -60.0, 180.0, 150.0, 10, Hatch { len: 30.0, angle: 1.2, color: "rgba(255,255,255,0.25)", seed: o + 2.0, w: 2.4, ..hatch_opts(0.0) });
        }
        "shovel" => {
            stroke(c, &[[0., -180.], [0., 60.]], st(14.0, o).color("#8A5A34").flat());
            stroke(c, &[[-24., -186.], [24., -186.]], st(10.0, o + 1.0).flat());
            let l = ze(c, &[[-46., 56.], [46., 56.], [40., 140.], [0., 170.], [-40., 140.]], STEEL, st(4.0, o + 2.0));
            shadow(c, &l, &shade(STEEL, -0.2), 0.0, 50.0, 0.0, 170.0);
        }
        "gavel" => {
            stroke(c, &[[-90., 60.], [30., -20.]], st(16.0, o).color("#7A4A2C").flat());
            c.save();
            c.translate(40.0, -30.0);
            c.rotate(-0.6);
            let l = ze(c, &boxy(-30.0, -60.0, 60.0, 120.0, 0.14), "#8A5434", st(4.0, o + 1.0));
            shadow(c, &l, "#5E3620", -30.0, 60.0, 30.0, -10.0);
            c.restore();
        }
        "burger" => {
            ze(c, &[[-90., -10.], [-80., -60.], [0., -90.], [80., -60.], [90., -10.]], "#D99A4A", st(4.0, o));
            ze(c, &[[-96., -10.], [96., -10.], [90., 10.], [-90., 10.]], "#7FB86A", st(3.0, o + 1.0));
            ze(c, &[[-92., 8.], [92., 8.], [88., 34.], [-88., 34.]], "#6A3A24", st(3.0, o + 2.0));
            ze(c, &[[-90., 34.], [90., 34.], [80., 64.], [-80., 64.]], "#D99A4A", st(4.0, o + 3.0));
        }
        "mug" => {
            stroke(c, &ov(76.0, 0.0, 30.0, 36.0, 12), st(12.0, o).closed().color(r.pale));
            let l = ze(c, &[[-70., -70.], [70., -70.], [64., 80.], [-64., 80.]], r.pale, st(4.0, o + 1.0));
            shadow(c, &l, &shade(r.pale, -0.15), 20.0, -80.0, 50.0, 90.0);
            for k in 0..3 {
                let kf = k as f32;
                stroke(
                    c,
                    &[[-30.0 + kf * 30.0, -90.0], [-22.0 + kf * 30.0 + (a * 2.0 + kf).sin() * 8.0, -130.0], [-30.0 + kf * 30.0, -170.0]],
                    st(3.0, o + 2.0 + k as f64).color("rgba(255,255,255,0.6)"),
                );
            }
        }
        "bottle" => {
            let l = ze(c, &[[-16., -150.], [16., -150.], [16., -90.], [46., -50.], [46., 110.], [-46., 110.], [-46., -50.], [-16., -90.]], "#3F7A4A", st(4.0, o));
            shadow(c, &l, "#2C5A36", -10.0, -150.0, -30.0, 110.0);
            ze(c, &boxy(-40.0, -10.0, 80.0, 70.0, 0.06), r.pale, st(3.0, o + 1.0));
            sparkle(c, 26.0, -30.0, 18.0, a);
        }
        "trophy" => {
            let l = ze(
                c,
                &[[-80., -110.], [80., -110.], [66., -20.], [20., 20.], [20., 60.], [50., 80.], [-50., 80.], [-20., 60.], [-20., 20.], [-66., -20.]],
                GOLD,
                st(4.0, o),
            );
            shadow(c, &l, &shade(GOLD, -0.2), -20.0, -120.0, -60.0, 80.0);
            stroke(c, &ov(-92.0, -70.0, 24.0, 30.0, 10), st(8.0, o + 1.0).closed().color(GOLD));
            stroke(c, &ov(92.0, -70.0, 24.0, 30.0, 10), st(8.0, o + 2.0).closed().color(GOLD));
            sparkle(c, 40.0, -84.0, 22.0, a);
        }
        "card" => {
            let l = ze(c, &boxy(-100.0, -64.0, 200.0, 128.0, 0.1), r.blue, st(4.0, o));
            shadow(c, &l, &shade(r.blue, -0.2), -100.0, 64.0, 100.0, -10.0);
            c.set_fill_style(GOLD);
            c.fill_rect(-74.0, -30.0, 40.0, 30.0);
            c.set_fill_style("rgba(255,255,255,0.7)");
            for k in 0..4 {
                c.fill_rect(-74.0 + k as f32 * 40.0, 22.0, 30.0, 8.0);
            }
        }
        "goldbar" => {
            let l = ze(c, &[[-70., -40.], [70., -40.], [100., 40.], [-100., 40.]], GOLD, st(4.0, o));
            shadow(c, &l, &shade(GOLD, -0.22), -100.0, 40.0, 100.0, 0.0);
            stroke(c, &[[-50., -20.], [50., -20.]], st(2.0, o + 1.0).color(HATCH));
            sparkle(c, 50.0, -30.0, 22.0, a);
        }
        _ => {}
    }
    c.restore();
}
