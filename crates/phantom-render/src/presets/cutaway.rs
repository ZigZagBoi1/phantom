//! `cutaway` scene — Cutaway build (`vfe`, deobfuscated.js 98543–99457).
//!
//! A block of backyard cut open like a cake: every line builds something (a pool,
//! a basement, a bunker...) on the cut face and on the lawn, while a running total
//! counts up in the corner. The yard terrain (layers, cut-face drawings, lawn
//! drawings) is shared with `diorama`, so those helpers are `pub(crate)` here.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::Value;
use std::collections::BTreeMap;
use tiny_skia::Pixmap;

use super::kit::{self, *};
use crate::canvas::{linear_gradient, radial_gradient};
use crate::gfx3d::*;
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Cutaway;

// ───────────────────────────── shared terrain (pub(crate)) ─────────────────────────────

/// `RI`: degrees → radians.
pub(crate) const RAD: f32 = PI / 180.0;
/// `jI` × `DI`: the WebGL canvas size (drawn scaled to 1080×1920).
pub(crate) const GL_W: u32 = 810;
pub(crate) const GL_H: u32 = 1440;
/// `rs`: half width of the block (x), `Xn`: half depth (z), `uh`: depth below the lawn.
pub(crate) const RS: f32 = 5.0;
pub(crate) const XN: f32 = 4.0;
pub(crate) const UH: f32 = 6.0;
/// `pi` × `go`: cut-face texture size; `Vn` × `Ms`: lawn texture size.
pub(crate) const PI_W: f32 = 1024.0;
pub(crate) const GO: f32 = 614.0; // round(1024 * 6 / 10)
pub(crate) const VN: f32 = 1024.0;
pub(crate) const MS: f32 = 819.0; // round(1024 * 4 * 2 / 10)
/// `xW`: pixels per unit on the cut face.
pub(crate) const XW: f32 = PI_W / (RS * 2.0);
/// `fM`: freshly dug earth.
pub(crate) const DUG: &str = "#2B1B12";

/// `wt`: block x → cut-face px.
pub(crate) fn wt(e: f32) -> f32 { (e + RS) / (RS * 2.0) * PI_W }
/// `mt`: depth (≤ 0) → cut-face px.
pub(crate) fn mt(e: f32) -> f32 { -e / UH * GO }
/// `Ds`: block x → lawn px.
pub(crate) fn ds(e: f32) -> f32 { (e + RS) / (RS * 2.0) * VN }
/// `Pn`: block z → lawn px.
pub(crate) fn pn(e: f32) -> f32 { (e + XN) / (XN * 2.0) * MS }

/// `Sr` / `Lt`: the JS hash in double precision (big arguments drift in f32).
pub(crate) fn sr(e: f64) -> f32 {
    let t = (e * 127.1 + 311.7).sin() * 43758.5453;
    (t - t.floor()) as f32
}

/// One soil layer of the cut face (`{to, color, dot}`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layer {
    pub to: f32,
    pub color: &'static str,
    pub dot: &'static str,
}

const fn layer(to: f32, color: &'static str, dot: &'static str) -> Layer { Layer { to, color, dot } }

/// `kW`: the yard's soil layers.
pub(crate) const YARD_LAYERS: [Layer; 5] = [
    layer(-0.25, "#5DBB4C", "#4AA43C"),
    layer(-1.4, "#8B5A35", "#6F4527"),
    layer(-2.8, "#B4733F", "#99602F"),
    layer(-4.4, "#857A70", "#6C625A"),
    layer(-6.0, "#5E544D", "#4A423C"),
];

/// `$x`: where each underground build sits (anchor for the tag line and `cam=close`).
pub(crate) fn under_pos(item: &str) -> Option<[f32; 3]> {
    Some(match item {
        "house" => [0.4, 2.8, -2.2],
        "basement" => [-2.0, -1.4, XN],
        "pool" => [2.2, -0.6, XN],
        "pond" => [-3.1, -0.3, XN],
        "well" => [0.0, 1.1, 3.4],
        "pipe" => [-3.6, -2.05, XN],
        "cable" => [3.4, -0.7, XN],
        "septic" => [3.85, -2.2, XN],
        "tunnel" => [2.6, -3.9, XN],
        "bunker" => [-2.6, -4.2, XN],
        "cave" => [2.9, -5.2, XN],
        "tree" => [4.3, 3.4, 3.3],
        "garden" => [-3.5, 0.6, -1.8],
        "water" => [0.0, -5.3, XN],
        _ => return None,
    })
}

/// `WA` / `qT`: the cutaway builds.
pub(crate) const BUILDS: [&str; 14] =
    ["house", "basement", "pool", "pond", "well", "pipe", "cable", "septic", "tunnel", "bunker", "cave", "tree", "garden", "water"];
pub(crate) fn is_build(s: &str) -> bool { BUILDS.contains(&s) }

fn tex_cache() -> &'static Mutex<HashMap<String, Arc<Pixmap>>> {
    static C: OnceLock<Mutex<HashMap<String, Arc<Pixmap>>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Cache a generated texture by key (the JS kept these in module globals / Maps).
pub(crate) fn cached(key: &str, make: impl FnOnce() -> Pixmap) -> Arc<Pixmap> {
    if let Some(p) = tex_cache().lock().unwrap().get(key) {
        return p.clone();
    }
    let p = Arc::new(make());
    tex_cache().lock().unwrap().insert(key.to_string(), p.clone());
    p
}

/// `tE(w, seed, layers, edge)`: a soil cross-section `w × go` px with wavy layer
/// boundaries, pebbles and (optionally) a grass fringe along the top.
pub(crate) fn soil_face(w: f32, seed: f64, layers: &[Layer], edge: Option<&str>) -> Pixmap {
    let mut a = Canvas::new(w as u32, GO as u32);
    let mut r = 0.0f32;
    for (l, o) in layers.iter().enumerate() {
        let lf = l as f32;
        a.set_fill_style(o.color);
        a.begin_path();
        a.move_to(0.0, if r == 0.0 { 0.0 } else { mt(r) + lf.sin() * 6.0 });
        let mut f = 0.0;
        while f <= w {
            let y = if r == 0.0 { 0.0 } else { mt(r) + (f * 0.02 + lf * 2.0).sin() * 8.0 + (f * 0.07 + lf).sin() * 4.0 };
            a.line_to(f, y);
            f += 16.0;
        }
        a.line_to(w, GO);
        a.line_to(0.0, GO);
        a.close_path();
        a.fill();
        let c = mt(r);
        let h = mt(o.to);
        let u = js_round((h - c) * w / 900.0) as i32;
        for f in 0..u.max(0) {
            let fd = f as f64;
            let ld = l as f64;
            let p = sr(fd + ld * 1000.0 + seed) * w;
            let m = c + 10.0 + sr(fd * 3.0 + ld * 77.0 + seed) * (h - c - 14.0);
            let g = if l >= 3 { 4.0 + sr(fd + 9.0) * 12.0 } else { 1.5 + sr(fd + 9.0) * 4.0 };
            a.set_fill_style(o.dot);
            a.begin_path();
            a.ellipse(p, m, g, g * 0.7, sr(fd) * 3.0, 0.0, PI * 2.0, false);
            a.fill();
        }
        r = o.to;
    }
    if let Some(e) = edge {
        a.set_fill_style(e);
        let mut o = 0.0;
        while o < w {
            a.fill_rect(o, 0.0, 3.0, 8.0 + sr(o as f64) * 10.0);
            o += 7.0;
        }
    }
    a.pix
}

/// `mfe()`: the striped lawn.
fn yard_lawn() -> Pixmap {
    let mut t = Canvas::new(VN as u32, MS as u32);
    t.set_fill_style("#66C452");
    t.fill_rect(0.0, 0.0, VN, MS);
    for n in 0..10 {
        t.set_fill_style(if n % 2 == 1 { "rgba(255,255,255,0.05)" } else { "rgba(0,0,0,0.04)" });
        t.fill_rect(n as f32 * VN / 10.0, 0.0, VN / 10.0, MS);
    }
    for n in 0..900 {
        let nd = n as f64;
        t.set_fill_style(if sr(nd) > 0.5 { "rgba(40,110,30,0.35)" } else { "rgba(170,230,120,0.35)" });
        t.fill_rect(sr(nd + 3.0) * VN, sr(nd + 7.0) * MS, 2.0, 5.0);
    }
    t.pix
}

/// A build and how far it has come (`{item, p}`).
#[derive(Clone, Debug)]
pub(crate) struct Built {
    pub item: String,
    pub p: f32,
}

fn prog(items: &[Built], name: &str) -> f32 {
    items.iter().find(|b| b.item == name).map_or(0.0, |b| b.p)
}

/// `Yl`: dig a hole (dark earth, revealed top-down), then fade the room in, clipped to `path`.
fn dig(e: &mut Canvas, t: f32, n: f32, s: f32, i: f32, a: f32, path: &dyn Fn(&mut Canvas), draw: &dyn Fn(&mut Canvas, f32)) {
    let l = ease_out(clamp01(t / 0.55));
    if l <= 0.0 {
        return;
    }
    e.save();
    e.begin_path();
    e.rect(wt(n) - 4.0, mt(s) - 4.0, wt(i) - wt(n) + 8.0, (mt(a) - mt(s) + 8.0) * l);
    e.clip();
    e.begin_path();
    path(e);
    e.set_fill_style(DUG);
    e.fill();
    let c = clamp01((t - 0.45) / 0.45);
    if c > 0.0 {
        let prev = e.global_alpha();
        e.set_global_alpha(prev * c);
        e.begin_path();
        path(e);
        e.save();
        e.clip();
        draw(e, c);
        e.restore();
        e.set_global_alpha(prev);
    }
    e.restore();
}

/// `Kf`: rounded rect path in block units.
fn room_path(e: &mut Canvas, t: f32, n: f32, s: f32, i: f32, a: f32) {
    let r = wt(t);
    let o = mt(n);
    let l = wt(s) - r;
    let c = mt(i) - o;
    let h = (a * XW).min(l / 2.0).min(c / 2.0).max(0.0);
    e.begin_path();
    e.round_rect(r, o, l, c, h);
}

/// `OI`: a lit room (walls, ceiling light glow, floor, frame).
fn room(e: &mut Canvas, t: f32, n: f32, s: f32, i: f32, wall: &str, floor: &str, glow: &str) {
    let l = wt(t);
    let c = mt(n);
    let h = wt(s) - l;
    let u = mt(i) - c;
    e.set_fill_style(wall);
    e.fill_rect(l, c, h, u);
    e.set_fill_style(radial_gradient(l + h / 2.0, c + 18.0, 4.0, l + h / 2.0, c + 18.0, h * 0.7, &[(0.0, glow), (1.0, "rgba(0,0,0,0)")]));
    e.fill_rect(l, c, h, u);
    e.set_fill_style(floor);
    e.fill_rect(l, c + u - 12.0, h, 12.0);
    e.set_stroke_style("rgba(0,0,0,0.35)");
    e.set_line_width(8.0);
    e.stroke_rect(l + 4.0, c + 4.0, h - 8.0, u - 8.0);
    e.set_fill_style("#FFF2B8");
    e.begin_path();
    e.arc(l + h / 2.0, c + 16.0, 7.0, 0.0, PI * 2.0, false);
    e.fill();
}

#[allow(clippy::too_many_arguments)]
fn root_branch(e: &mut Canvas, x: f32, k: f32, s: f32, len: f32, a: f32, m: u32, c: f64, y: f32) {
    if m > 3 || len < 6.0 {
        return;
    }
    let ex = x + s.cos() * len * y;
    let ey = k + s.sin() * len * y;
    e.set_line_width(a);
    e.begin_path();
    e.move_to(x, k);
    e.quadratic_curve_to((x + ex) / 2.0 + (c as f32).sin() * 8.0, (k + ey) / 2.0, ex, ey);
    e.stroke();
    root_branch(e, ex, ey, s - 0.4 - sr(c) * 0.3, len * 0.66, a * 0.62, m + 1, c * 2.0 + 1.0, y);
    root_branch(e, ex, ey, s + 0.35 + sr(c + 1.0) * 0.3, len * 0.62, a * 0.62, m + 1, c * 2.0 + 2.0, y);
}

/// `SW(e, items, t, base)`: the cut face (front of the block) with every build dug into it.
pub(crate) fn draw_cut_face(e: &mut Canvas, t: &[Built], n: f32, base: &Pixmap) {
    e.draw_image(base, 0.0, 0.0, base.width() as f32, base.height() as f32);
    let a = prog(t, "water");
    if a > 0.0 {
        let y = mt(-4.6);
        e.set_fill_style(format!("rgba(60,140,230,{})", a * 0.45));
        e.fill_rect(0.0, y + (GO - y) * (1.0 - a), PI_W, (GO - y) * a);
        e.set_stroke_style(format!("rgba(190,230,255,{})", a * 0.6));
        e.set_line_width(3.0);
        e.begin_path();
        let mut b = 0.0;
        while b <= PI_W {
            e.line_to(b, y + (GO - y) * (1.0 - a) + (b * 0.03 + n * 2.0).sin() * 4.0);
            b += 12.0;
        }
        e.stroke();
    }
    let r = prog(t, "pipe");
    if r > 0.0 {
        let y = PI_W * ease_out(clamp01(r / 0.8));
        e.set_fill_style("#3D7BD9");
        e.fill_rect(0.0, mt(-1.92), y, mt(-2.18) - mt(-1.92));
        e.set_fill_style("rgba(255,255,255,0.35)");
        e.fill_rect(0.0, mt(-1.92) + 3.0, y, 4.0);
        e.set_fill_style("#2C5DAA");
        let mut b = 60.0;
        while b < y {
            e.fill_rect(b, mt(-1.88), 14.0, mt(-2.22) - mt(-1.88));
            b += 170.0;
        }
    }
    let o = prog(t, "cable");
    if o > 0.0 {
        let y = PI_W * ease_out(clamp01(o / 0.8));
        e.set_stroke_style("#F2B233");
        e.set_line_width(6.0);
        e.set_line_dash(&[26.0, 10.0]);
        e.begin_path();
        e.move_to(PI_W, mt(-0.7));
        e.line_to(PI_W - y, mt(-0.7));
        e.stroke();
        e.set_line_dash(&[]);
    }
    let l = prog(t, "tree");
    if l > 0.0 {
        e.set_stroke_style("#5A3A22");
        e.set_line_cap("round");
        let y = ease_out(clamp01(l / 0.9));
        let v = wt(4.3);
        root_branch(e, v, 0.0, PI * 0.62, 70.0, 14.0, 0, 1.0, y);
        root_branch(e, v, 0.0, PI * 0.5, 90.0, 16.0, 0, 2.0, y);
        root_branch(e, v, 0.0, PI * 0.36, 60.0, 12.0, 0, 3.0, y);
        e.set_line_cap("butt");
    }
    let c = prog(t, "pool");
    if c > 0.0 {
        dig(e, c, 0.8, 0.0, 3.6, -1.7, &|e| room_path(e, 0.8, -0.02, 3.6, -1.7, 0.5), &|e, _| {
            e.set_fill_style("#E9F4FA");
            e.fill_rect(wt(0.8), mt(0.0), wt(3.6) - wt(0.8), mt(-1.7));
            e.set_fill_style(linear_gradient(0.0, mt(-0.15), 0.0, mt(-1.7), &[(0.0, "#59C8F2"), (1.0, "#1F7FC9")]));
            e.begin_path();
            e.move_to(wt(0.8), mt(-0.15));
            let mut b = wt(0.8);
            while b <= wt(3.6) {
                e.line_to(b, mt(-0.15) + (b * 0.05 + n * 3.0).sin() * 3.0);
                b += 8.0;
            }
            e.line_to(wt(3.6), GO);
            e.line_to(wt(0.8), GO);
            e.fill();
            e.set_stroke_style("rgba(255,255,255,0.28)");
            e.set_line_width(2.0);
            let mut b = wt(0.8) + 24.0;
            while b < wt(3.6) {
                e.begin_path();
                e.move_to(b, mt(-0.2));
                e.line_to(b, mt(-1.7));
                e.stroke();
                b += 24.0;
            }
        });
    }
    let h = prog(t, "pond");
    if h > 0.0 {
        dig(
            e,
            h,
            -4.4,
            0.0,
            -1.8,
            -0.95,
            &|e| {
                e.begin_path();
                e.ellipse(wt(-3.1), mt(0.0), (wt(-1.8) - wt(-4.4)) / 2.0, mt(-0.95), 0.0, 0.0, PI, false);
            },
            &|e, _| {
                e.set_fill_style("#3E9DC4");
                e.fill_rect(wt(-4.4), mt(-0.1), wt(-1.8) - wt(-4.4), mt(-0.95));
                e.set_fill_style("#E39A3B");
                e.begin_path();
                e.ellipse(wt(-3.3) + n.sin() * 20.0, mt(-0.5), 12.0, 6.0, 0.0, 0.0, PI * 2.0, false);
                e.fill();
            },
        );
    }
    let u = prog(t, "basement");
    if u > 0.0 {
        dig(e, u, -3.6, -0.3, -0.4, -2.5, &|e| room_path(e, -3.6, -0.3, -0.4, -2.5, 0.05), &|e, _| {
            room(e, -3.6, -0.3, -0.4, -2.5, "#EFE3CF", "#9C6B43", "rgba(255,230,160,0.55)");
            e.set_fill_style("#4E6BD6");
            e.fill_rect(wt(-3.3), mt(-1.95), wt(-2.0) - wt(-3.3), mt(-2.4) - mt(-1.95));
            e.fill_rect(wt(-3.3), mt(-1.7), 18.0, mt(-2.4) - mt(-1.7));
            e.set_fill_style("#1B1B22");
            e.fill_rect(wt(-1.5), mt(-1.2), wt(-0.7) - wt(-1.5), mt(-1.7) - mt(-1.2));
            e.set_fill_style(format!("rgba(120,200,255,{})", 0.6 + (n * 5.0).sin() * 0.3));
            e.fill_rect(wt(-1.5) + 5.0, mt(-1.2) + 5.0, wt(-0.7) - wt(-1.5) - 10.0, mt(-1.7) - mt(-1.2) - 10.0);
        });
    }
    let f = prog(t, "septic");
    if f > 0.0 {
        dig(e, f, 3.0, -1.6, 4.7, -2.8, &|e| room_path(e, 3.0, -1.6, 4.7, -2.8, 0.5), &|e, _| {
            e.set_fill_style("#BDB7AE");
            e.fill_rect(wt(3.0), mt(-1.6), wt(4.7) - wt(3.0), mt(-2.8) - mt(-1.6));
            e.set_fill_style("#6E6A3A");
            e.fill_rect(wt(3.0), mt(-2.1), wt(4.7) - wt(3.0), mt(-2.8) - mt(-2.1));
            e.set_fill_style("#9E978C");
            e.fill_rect(wt(3.8), mt(-0.25), 16.0, mt(-1.6) - mt(-0.25));
        });
    }
    let p = prog(t, "well");
    if p > 0.0 {
        dig(e, p, -0.35, 0.0, 0.35, -5.0, &|e| room_path(e, -0.35, 0.0, 0.35, -5.0, 0.15), &|e, _| {
            e.set_fill_style("#5B5550");
            e.fill_rect(wt(-0.35), 0.0, wt(0.35) - wt(-0.35), mt(-5.0));
            e.set_fill_style("#7E766E");
            let mut y = 0.0;
            while y < mt(-5.0) {
                for b in 0..2 {
                    let bo = b as f32 * 11.0;
                    e.fill_rect(wt(-0.35) + 2.0, y + 2.0 + bo, 14.0, 9.0);
                    e.fill_rect(wt(0.35) - 16.0, y + 2.0 + bo, 14.0, 9.0);
                }
                y += 22.0;
            }
            e.set_fill_style("#2F8FD8");
            e.fill_rect(wt(-0.35), mt(-4.5), wt(0.35) - wt(-0.35), mt(-5.0) - mt(-4.5));
            e.set_stroke_style("#C9B48A");
            e.set_line_width(3.0);
            e.begin_path();
            e.move_to(wt(0.0), 0.0);
            e.line_to(wt(0.0), mt(-3.6 + n.sin() * 0.4));
            e.stroke();
            e.set_fill_style("#8A5A2B");
            e.fill_rect(wt(0.0) - 14.0, mt(-3.6 + n.sin() * 0.4), 28.0, 24.0);
        });
    }
    let m = prog(t, "tunnel");
    if m > 0.0 {
        let y = 5.0 - ease_out(clamp01(m / 0.7)) * 4.8;
        dig(
            e,
            (m * 1.2).min(1.0),
            y,
            -3.3,
            5.0,
            -4.4,
            &|e| {
                e.begin_path();
                e.move_to(wt(y), mt(-4.4));
                e.line_to(wt(y), mt(-3.75));
                e.quadratic_curve_to(wt(y), mt(-3.3), wt(y) + 40.0, mt(-3.3));
                e.line_to(PI_W, mt(-3.3));
                e.line_to(PI_W, mt(-4.4));
                e.close_path();
            },
            &|e, _| {
                e.set_fill_style("#6F665E");
                e.fill_rect(wt(0.0), mt(-3.3), PI_W, mt(-4.4) - mt(-3.3));
                e.set_fill_style("#4C4540");
                e.fill_rect(wt(0.0), mt(-4.3), PI_W, mt(-4.4) - mt(-4.3));
                let mut b = wt(0.4);
                while b < PI_W {
                    let v = 0.7 + (n * 4.0 + b).sin() * 0.3;
                    let c0 = format!("rgba(255,220,140,{v})");
                    e.set_fill_style(radial_gradient(b, mt(-3.42), 2.0, b, mt(-3.42), 46.0, &[(0.0, c0.as_str()), (1.0, "rgba(255,220,140,0)")]));
                    e.fill_rect(b - 46.0, mt(-3.42) - 46.0, 92.0, 92.0);
                    b += 90.0;
                }
            },
        );
    }
    let g = prog(t, "bunker");
    if g > 0.0 {
        dig(e, clamp01(g * 1.6), -1.2, 0.0, -0.8, -3.1, &|e| room_path(e, -1.2, 0.0, -0.8, -3.1, 0.0), &|e, _| {
            e.set_fill_style("#8D8C88");
            e.fill_rect(wt(-1.2), 0.0, wt(-0.8) - wt(-1.2), mt(-3.1));
            e.set_stroke_style("#C9C6BE");
            e.set_line_width(4.0);
            let mut y = 12.0;
            while y < mt(-3.1) {
                e.begin_path();
                e.move_to(wt(-1.15), y);
                e.line_to(wt(-0.85), y);
                e.stroke();
                y += 18.0;
            }
        });
        dig(e, clamp01((g - 0.3) / 0.7), -4.6, -3.1, -0.6, -5.3, &|e| room_path(e, -4.6, -3.1, -0.6, -5.3, 0.05), &|e, _| {
            room(e, -4.6, -3.1, -0.6, -5.3, "#A9AAA6", "#6A6B68", "rgba(255,240,200,0.5)");
            e.set_fill_style("#3F5F3A");
            e.fill_rect(wt(-4.4), mt(-4.7), wt(-3.1) - wt(-4.4), 16.0);
            e.fill_rect(wt(-4.4), mt(-5.15), wt(-3.1) - wt(-4.4), 16.0);
            e.set_fill_style("#5C4A36");
            e.fill_rect(wt(-2.8), mt(-3.8), wt(-1.7) - wt(-2.8), 8.0);
            e.fill_rect(wt(-2.8), mt(-4.4), wt(-1.7) - wt(-2.8), 8.0);
            for y in 0..6 {
                e.set_fill_style(["#D9483B", "#E7C24A", "#4A8FD9"][y % 3]);
                let x = wt(-2.75) + y as f32 * 17.0;
                e.fill_rect(x, mt(-3.8) - 22.0, 12.0, 22.0);
                e.fill_rect(x, mt(-4.4) - 22.0, 12.0, 22.0);
            }
            e.set_fill_style("#55585C");
            e.fill_rect(wt(-1.35), mt(-4.2), wt(-0.75) - wt(-1.35), mt(-5.25) - mt(-4.2));
            e.set_fill_style("#E2C14A");
            e.begin_path();
            e.arc(wt(-1.05), mt(-4.7), 9.0, 0.0, PI * 2.0, false);
            e.fill();
        });
    }
    let w = prog(t, "cave");
    if w > 0.0 {
        dig(
            e,
            w,
            1.2,
            -4.6,
            4.6,
            -5.8,
            &|e| {
                e.begin_path();
                let y = 20;
                for b in 0..=y {
                    let v = b as f32 / y as f32 * PI * 2.0;
                    let x = 1.0 + (v * 3.0 + 1.0).sin() * 0.18 + (v * 7.0).sin() * 0.1;
                    let k = wt(2.9) + v.cos() * ((wt(4.6) - wt(1.2)) / 2.0) * x;
                    let s = mt(-5.2) + v.sin() * ((mt(-5.8) - mt(-4.6)) / 2.0) * x;
                    if b == 0 {
                        e.move_to(k, s);
                    } else {
                        e.line_to(k, s);
                    }
                }
                e.close_path();
            },
            &|e, _| {
                e.set_fill_style("#3A322D");
                e.fill_rect(wt(1.0), mt(-4.4), wt(4.8) - wt(1.0), mt(-6.0) - mt(-4.4));
                e.set_fill_style("#6B5F55");
                for y in 0..8 {
                    let b = wt(1.6) + y as f32 * ((wt(4.2) - wt(1.6)) / 7.0);
                    e.begin_path();
                    e.move_to(b - 10.0, mt(-4.55));
                    e.line_to(b + 10.0, mt(-4.55));
                    e.line_to(b, mt(-4.55) + 22.0 + sr(y as f64) * 18.0);
                    e.fill();
                }
                e.set_fill_style("#2E7FBF");
                e.begin_path();
                e.ellipse(wt(3.1), mt(-5.7), 90.0, 14.0, 0.0, 0.0, PI * 2.0, false);
                e.fill();
                e.set_fill_style("rgba(120,255,210,0.5)");
                for y in 0..6 {
                    e.fill_rect(wt(1.8) + y as f32 * 55.0, mt(-5.0) + sr(y as f64 + 3.0) * 30.0, 6.0, 6.0);
                }
            },
        );
    }
    e.set_stroke_style("rgba(0,0,0,0.25)");
    e.set_line_width(6.0);
    e.stroke_rect(0.0, 0.0, PI_W, GO);
}

/// `TW(e, items, t)`: what the builds look like from above on the lawn.
pub(crate) fn draw_lawn_builds(e: &mut Canvas, t: &[Built], n: f32) {
    let i = prog(t, "pool");
    if i > 0.0 {
        let h = ease_out(clamp01(i / 0.55));
        e.set_fill_style("#EDE6DA");
        e.fill_rect(ds(0.65), pn(0.6), ds(3.75) - ds(0.65), (pn(4.0) - pn(0.6)) * h);
        if clamp01((i - 0.45) / 0.45) > 0.0 {
            e.set_fill_style(linear_gradient(0.0, pn(0.8), 0.0, pn(4.0), &[(0.0, "#6FD6F7"), (1.0, "#2C9BE0")]));
        } else {
            e.set_fill_style(DUG);
        }
        e.fill_rect(ds(0.8), pn(0.75), ds(3.6) - ds(0.8), (pn(4.0) - pn(0.75)) * h);
        e.set_stroke_style("rgba(255,255,255,0.5)");
        e.set_line_width(3.0);
        for f in 0..5 {
            let ff = f as f32;
            e.begin_path();
            let p = pn(1.2) + ff * 46.0 + (n * 2.0 + ff).sin() * 6.0;
            if p > pn(0.75) + (pn(4.0) - pn(0.75)) * h {
                break;
            }
            e.move_to(ds(1.0) + ff.sin() * 30.0, p);
            e.quadratic_curve_to(ds(2.2), p + 10.0, ds(3.3), p);
            e.stroke();
        }
    }
    let a = prog(t, "pond");
    if a > 0.0 {
        let h = ease_out(clamp01(a / 0.55));
        e.set_fill_style(if clamp01((a - 0.45) / 0.45) > 0.0 { "#4CB0D6" } else { DUG });
        e.begin_path();
        e.ellipse(ds(-3.1), pn(3.0), ((ds(-1.8) - ds(-4.4)) / 2.0 * h).max(0.0), ((pn(4.0) - pn(1.8)) / 1.6 * h).max(0.0), 0.0, 0.0, PI * 2.0, false);
        e.fill();
        e.set_fill_style("#7A8C3A");
        for u in 0..9 {
            e.fill_rect(ds(-4.3) + u as f32 * 30.0, pn(1.9) + sr(u as f64) * 20.0, 6.0, 14.0);
        }
    }
    let r = prog(t, "well");
    if r > 0.0 {
        e.set_fill_style("#1D1610");
        e.begin_path();
        e.arc(ds(0.0), pn(3.4), (XW * 0.33 * ease_out(clamp01(r / 0.5))).max(0.0), 0.0, PI * 2.0, false);
        e.fill();
    }
    if prog(t, "bunker") > 0.0 {
        e.set_fill_style("#A3A29D");
        e.fill_rect(ds(-1.35), pn(2.8), ds(-0.65) - ds(-1.35), pn(3.6) - pn(2.8));
    }
    if prog(t, "garden") > 0.0 {
        e.set_fill_style("rgba(110,70,40,0.5)");
        e.fill_rect(ds(-4.8), pn(-3.8), ds(-2.2) - ds(-4.8), pn(0.2) - pn(-3.8));
    }
    let c = prog(t, "tree");
    if c > 0.0 {
        e.set_fill_style("rgba(0,0,0,0.12)");
        e.begin_path();
        e.ellipse(ds(4.0), pn(3.0), c * 90.0, c * 60.0, 0.0, 0.0, PI * 2.0, false);
        e.fill();
    }
}

/// `gfe`: the yard's lawn texture with the builds and the stepping-stone path.
fn draw_lawn(e: &mut Canvas, t: &[Built], n: f32) {
    let lawn = cached("cutaway:lawn", yard_lawn);
    e.draw_image(&lawn, 0.0, 0.0, VN, MS);
    draw_lawn_builds(e, t, n);
    e.set_fill_style("rgba(225,210,180,0.85)");
    for s in 0..6 {
        let sf = s as f32;
        e.begin_path();
        e.ellipse(ds(0.4) + (sf * 2.0).sin() * 10.0, pn(-0.6) + sf * 46.0, 26.0, 16.0, 0.0, 0.0, PI * 2.0, false);
        if pn(-0.6) + sf * 46.0 < pn(2.8) {
            e.fill();
        }
    }
}

/// The block: a 10 × 6 × 8 box under the lawn (top at y = 0), one material per face
/// in three's BoxGeometry order (+x, −x, +y, −y, +z, −z). Built from six planes since
/// gfx3d has no multi-material groups; the planes map their textures like the box faces.
pub(crate) fn add_block(scene: &mut Scene, mats: [MatId; 6]) {
    let root = scene.root();
    let g = scene.group(root);
    scene[g].position.y = -UH / 2.0;
    let (w, h, d) = (RS * 2.0, UH, XN * 2.0);
    let faces: [(Geometry, [f32; 3]); 6] = [
        (Geometry::plane(d, h, 1, 1).rotate_y(PI / 2.0), [w / 2.0, 0.0, 0.0]),
        (Geometry::plane(d, h, 1, 1).rotate_y(-PI / 2.0), [-w / 2.0, 0.0, 0.0]),
        (Geometry::plane(w, d, 1, 1).rotate_x(-PI / 2.0), [0.0, h / 2.0, 0.0]),
        (Geometry::plane(w, d, 1, 1).rotate_x(PI / 2.0), [0.0, -h / 2.0, 0.0]),
        (Geometry::plane(w, h, 1, 1), [0.0, 0.0, d / 2.0]),
        (Geometry::plane(w, h, 1, 1).rotate_y(PI), [0.0, 0.0, -d / 2.0]),
    ];
    for (i, (geo, p)) in faces.into_iter().enumerate() {
        let m = scene.mesh(g, Arc::new(geo), mats[i]);
        scene[m].position.set(p[0], p[1], p[2]);
        scene[m].receive_shadow = true;
    }
}

/// A textured face material (`new Jn({map, roughness})`).
pub(crate) fn tex_mat(scene: &mut Scene, pix: &Pixmap, rough: f32) -> MatId {
    scene.material(Material::standard(Color::hex(0xFFFFFF)).map(Arc::new(Texture::from_pixmap(pix))).roughness(rough))
}

/// The WebGL renderer the scene used (`Rc(810, 1440)`, PCF soft shadows, no tone mapping, clear alpha 0).
pub(crate) fn gl_renderer(w: u32, h: u32) -> Renderer {
    let mut r = Renderer::new(w, h);
    r.set_clear_color(Color::hex(0x000000), 0.0);
    r.shadows = true;
    r.shadow_type = ShadowType::PcfSoft;
    r.tone_mapping = ToneMapping::None;
    r
}

/// Camera pose (`{yaw, pitch, dist, at}`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub at: [f32; 3],
}

impl Pose {
    pub(crate) fn lerp(a: &Pose, b: &Pose, n: f32) -> Pose {
        Pose {
            yaw: lerp(a.yaw, b.yaw, n),
            pitch: lerp(a.pitch, b.pitch, n),
            dist: lerp(a.dist, b.dist, n),
            at: [lerp(a.at[0], b.at[0], n), lerp(a.at[1], b.at[1], n), lerp(a.at[2], b.at[2], n)],
        }
    }
}

/// Project a world point to frame px inside `area` (`new me(...).project(cam)`).
pub(crate) fn project(cam: &PerspectiveCamera, p: [f32; 3], area: Rect) -> (f32, f32) {
    let g = cam.project(vec3(p[0], p[1], p[2]));
    (area.x + (g.x + 1.0) / 2.0 * area.w, area.y + (1.0 - g.y) / 2.0 * area.h)
}

/// The soft ground shadow under the block (a squashed radial gradient).
pub(crate) fn block_shadow(e: &mut Canvas, x: f32, y: f32, r: f32, pad: f32) {
    e.set_fill_style(radial_gradient(x, y, 10.0, x, y, r, &[(0.0, "rgba(20,30,60,0.28)"), (1.0, "rgba(20,30,60,0)")]));
    e.save();
    e.translate(x, y);
    e.scale(1.0, 0.25);
    e.translate(-x, -y);
    e.fill_rect(x - r - pad, y - r - pad, r * 2.0 + pad * 2.0, r * 2.0 + pad * 2.0);
    e.restore();
}

/// What the voice reads: each beat's `say` at its voice start (`start + lead-in + pause`).
pub(crate) fn beat_narration(fields: &BTreeMap<String, Value>) -> Vec<Narration> {
    if matches!(fields.get("voiceover"), Some(Value::Bool(false))) {
        return Vec::new();
    }
    kit::beats(fields)
        .into_iter()
        .filter(|b| !b.say.trim().is_empty())
        .map(|b| Narration { at: b.start + b.vo_start, text: b.say.clone() })
        .collect()
}

/// The `[label, cost]` speech tag that points at a spot (`Xt`/`Ve` pill on a line).
pub(crate) fn tag_pill(c: &mut Canvas, text: &str, x: f32, y: f32, scale: f32, color: &str, max_w: f32, max_h: f32, max: f32, h: f32) {
    let fitted = fit_text(c, text, &Fit::new(max_w, max_h, max).min(30.0).max_lines(1).weight(800).family(family::MEME));
    set_font(c, fitted.size, 800, family::MEME);
    let line = fitted.lines.first().cloned().unwrap_or_else(|| text.to_string());
    let w = c.measure_text(&line) + 48.0;
    let h = if h > 0.0 { h } else { fitted.size + 30.0 };
    c.save();
    c.translate(x, y);
    c.scale(scale, scale);
    round_rect_path(c, -w / 2.0, -h / 2.0, w, h, 22.0);
    c.set_fill_style("#111318");
    c.fill();
    c.set_fill_style(color);
    c.set_text_align_str("center");
    c.set_text_baseline_str("middle");
    c.fill_text(&line, 0.0, 2.0);
    c.restore();
    c.set_text_baseline_str("alphabetic");
}

// ───────────────────────────── cutaway scene ─────────────────────────────

/// `bfe`: the money in a cost cell ("$45,000", "12k", "1.2m").
fn cost_value(e: &str) -> f32 {
    let stripped: String = e.chars().filter(|c| !c.is_whitespace()).collect();
    let Some(v) = first_number(&stripped, true) else { return 0.0 };
    let mut n = v;
    if digit_then(e, 'k') {
        n *= 1000.0;
    }
    if digit_then(e, 'm') && !word_m_deep(e) {
        n *= 1_000_000.0;
    }
    if n.is_finite() { n as f32 } else { 0.0 }
}

/// First `-?\d[\d,]*(?:\.\d+)?` in `s` (commas dropped).
pub(crate) fn first_number(s: &str, allow_minus: bool) -> Option<f64> {
    let ch: Vec<char> = s.chars().collect();
    let start = ch.iter().position(|c| c.is_ascii_digit())?;
    let neg = allow_minus && start > 0 && ch[start - 1] == '-';
    let mut i = start;
    let mut num = String::new();
    while i < ch.len() && (ch[i].is_ascii_digit() || ch[i] == ',') {
        if ch[i] != ',' {
            num.push(ch[i]);
        }
        i += 1;
    }
    if i + 1 < ch.len() && ch[i] == '.' && ch[i + 1].is_ascii_digit() {
        num.push('.');
        i += 1;
        while i < ch.len() && ch[i].is_ascii_digit() {
            num.push(ch[i]);
            i += 1;
        }
    }
    let v: f64 = num.parse().ok()?;
    Some(if neg { -v } else { v })
}

fn is_word(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// `/\d\s*<suffix>\b/i`.
pub(crate) fn digit_then(s: &str, suffix: char) -> bool { digit_then_word(s, &suffix.to_string()) }

/// `/\d\s*(?:word)\b/i` for one word.
pub(crate) fn digit_then_word(s: &str, word: &str) -> bool {
    let ch: Vec<char> = s.chars().collect();
    let w: Vec<char> = word.chars().collect();
    for i in 0..ch.len() {
        if !ch[i].is_ascii_digit() {
            continue;
        }
        let mut j = i + 1;
        while j < ch.len() && ch[j].is_whitespace() {
            j += 1;
        }
        if j + w.len() <= ch.len() && ch[j..j + w.len()].iter().zip(&w).all(|(a, b)| a.eq_ignore_ascii_case(b)) {
            let k = j + w.len();
            if k >= ch.len() || !is_word(ch[k]) {
                return true;
            }
        }
    }
    false
}

/// `/\bm\s*deep/i`.
fn word_m_deep(s: &str) -> bool {
    let ch: Vec<char> = s.chars().collect();
    for i in 0..ch.len() {
        if !ch[i].eq_ignore_ascii_case(&'m') || (i > 0 && is_word(ch[i - 1])) {
            continue;
        }
        let mut j = i + 1;
        while j < ch.len() && ch[j].is_whitespace() {
            j += 1;
        }
        let rest: String = ch[j..].iter().take(4).collect();
        if rest.eq_ignore_ascii_case("deep") {
            return true;
        }
    }
    false
}

const MW: Pose = Pose { yaw: 30.0, pitch: 24.0, dist: 42.0, at: [0.0, -3.4, 0.0] };

/// `UI(beat, item)`: the camera a beat asks for.
fn beat_pose(b: &Beat, item: Option<&str>) -> Pose {
    match b.tag_value("cam").unwrap_or("") {
        "top" => Pose { yaw: 20.0, pitch: 58.0, dist: 38.0, at: [0.0, -2.2, 0.6] },
        "front" => Pose { yaw: 0.0, pitch: 10.0, dist: 34.0, at: [0.0, -3.6, 0.0] },
        "close" => match item.and_then(under_pos) {
            Some(i) => Pose {
                yaw: 18.0,
                pitch: if i[1] > 0.0 { 28.0 } else { 12.0 },
                dist: 34.0,
                at: [i[0] * 0.7, (if i[1] > 0.0 { i[1] * 0.5 } else { i[1] }) - 1.6, if i[2] > 3.0 { 2.0 } else { i[2] }],
            },
            None => MW,
        },
        _ => MW,
    }
}

fn sky_colors(sky: &str) -> ([&'static str; 3], f32) {
    match sky {
        "dusk" => (["#2E2A6B", "#B65B7A", "#FFB27A"], 0.6),
        "night" => (["#060A22", "#16204E", "#2B3570"], 1.0),
        _ => (["#7EC8F7", "#CDEBFF", "#F4FAFF"], 0.0),
    }
}

/// `WI` / `eR`: the highlight colour.
pub(crate) fn highlight_color(f: &Frame) -> String {
    match f.text("highlight").as_str() {
        "accent" => f.accent[1].to_string(),
        "orange" => "#FF9F1C".into(),
        "green" => "#4ADE80".into(),
        "white" => "#FFFFFF".into(),
        _ => "#FFD43B".into(),
    }
}

fn mesh_at(scene: &mut Scene, parent: NodeId, geo: Geometry, mat: MatId, x: f32, y: f32, z: f32) -> NodeId {
    let m = scene.mesh(parent, Arc::new(geo), mat);
    scene[m].position.set(x, y, z);
    scene[m].cast_shadow = true;
    scene[m].receive_shadow = true;
    m
}

fn std_mat(scene: &mut Scene, color: &str, rough: f32) -> MatId {
    scene.material(Material::standard(Color::css(color)).roughness(rough))
}

/// `yfe` + the per-frame updates of `vfe`: the 3D yard with its props.
fn build_scene(items: &[Built], s: f32, night: f32, sky: &str, front: &Pixmap, top: &Pixmap) -> Scene {
    let mut sc = Scene::new();
    let root = sc.root();
    sc.light(root, Light::Hemisphere { sky: Color::css("#ffffff"), ground: Color::css("#7a5a3a"), intensity: lerp(1.2, 0.45, night) });
    let sun_color = match sky {
        "dusk" => "#FFB27A",
        "night" => "#9FB4FF",
        _ => "#FFF3E0",
    };
    let sun = sc.light(
        root,
        Light::Directional {
            color: Color::css(sun_color),
            intensity: lerp(2.4, 0.9, night),
            target: Vec3::ZERO,
            shadow: Shadow { map_size: 2048, bias: -0.0008, left: -9.0, right: 9.0, top: 9.0, bottom: -9.0, ..Default::default() },
        },
    );
    sc[sun].position.set(9.0, 16.0, 11.0);
    sc[sun].cast_shadow = true;

    // Block faces: [side, dark, lawn, dark, cut face, dark].
    let side = cached("cutaway:side", || soil_face(js_round(PI_W * XN / RS), 2.0, &YARD_LAYERS, Some("#4FA83F")));
    let g = tex_mat(&mut sc, &side, 0.95);
    let w = std_mat(&mut sc, "#4A3A2E", 1.0);
    let tm = tex_mat(&mut sc, top, 0.9);
    let fm = tex_mat(&mut sc, front, 0.9);
    add_block(&mut sc, [g, w, tm, w, fm, w]);

    let p_of = |n: &str| prog(items, n);
    let place = |sc: &mut Scene, grp: NodeId, name: &str| {
        let j = p_of(name);
        sc[grp].visible = j > 0.05 && (name != "pool" || j > 0.7);
        let wv = if name == "pool" { ease_out(progress(j, 0.7, 0.3)) } else { ease_out_back(clamp01(j / 0.7)).max(0.001) };
        sc[grp].scale = Vec3::splat(wv.max(0.001));
    };

    // house
    let windows = sc.material(Material::standard(Color::css("#9FD3F5")).emissive(Color::css("#FFD27A"), night * 1.2).roughness(0.3));
    let house = sc.group(root);
    let m = std_mat(&mut sc, "#F2EBDD", 0.8);
    mesh_at(&mut sc, house, Geometry::cube(3.6, 2.0, 2.6), m, 0.0, 1.0, 0.0);
    let m = std_mat(&mut sc, "#C4513B", 0.7);
    let roof = mesh_at(&mut sc, house, Geometry::cone(1.0, 1.3, 4), m, 0.0, 2.65, 0.0);
    sc[roof].rotation.y = PI / 4.0;
    sc[roof].scale = vec3(2.8, 1.0, 2.05);
    let m = std_mat(&mut sc, "#7A4A2A", 0.8);
    mesh_at(&mut sc, house, Geometry::cube(0.6, 1.1, 0.06), m, 0.0, 0.55, 1.31);
    for x in [-1.1, 1.1] {
        mesh_at(&mut sc, house, Geometry::cube(0.7, 0.6, 0.06), windows, x, 1.15, 1.31);
    }
    let m = std_mat(&mut sc, "#8E8A84", 0.8);
    mesh_at(&mut sc, house, Geometry::cube(0.4, 0.9, 0.4), m, 0.9, 3.0, -0.4);
    sc[house].position.set(0.4, 0.0, -2.2);
    place(&mut sc, house, "house");

    // well
    let well = sc.group(root);
    let m = sc.material(Material::standard(Color::css("#9C948A")).roughness(0.9).double_sided());
    mesh_at(&mut sc, well, Geometry::cylinder_full(0.48, 0.5, 0.5, 16, 1, true, 0.0, PI * 2.0), m, 0.0, 0.25, 0.0);
    let m = std_mat(&mut sc, "#6E4A2A", 0.8);
    for x in [-0.45, 0.45] {
        mesh_at(&mut sc, well, Geometry::cube(0.08, 1.1, 0.08), m, x, 0.55, 0.0);
    }
    let m = std_mat(&mut sc, "#9A3F2E", 0.8);
    let r = mesh_at(&mut sc, well, Geometry::cone(0.8, 0.45, 4), m, 0.0, 1.3, 0.0);
    sc[r].rotation.y = PI / 4.0;
    sc[r].scale = vec3(1.0, 1.0, 0.7);
    sc[well].position.set(0.0, 0.0, 3.4);
    place(&mut sc, well, "well");

    // tree
    let tree = sc.group(root);
    let m = std_mat(&mut sc, "#7A4E2C", 0.8);
    mesh_at(&mut sc, tree, Geometry::cylinder(0.16, 0.24, 1.8, 8), m, 0.0, 0.9, 0.0);
    let leaf = sc.material(Material::standard(Color::css("#3E9F45")).roughness(0.9).flat());
    for [x, y, z, r] in [[0.0, 2.1, 0.0, 0.95], [0.5, 1.8, 0.2, 0.7], [-0.45, 1.85, -0.1, 0.7], [0.1, 2.7, -0.1, 0.65]] {
        mesh_at(&mut sc, tree, Geometry::icosahedron(r, 0), leaf, x, y, z);
    }
    sc[tree].position.set(4.3, 0.0, 3.3);
    place(&mut sc, tree, "tree");
    sc[tree].rotation.z = (s * 1.3).sin() * 0.02;

    // garden
    let garden = sc.group(root);
    let bed = std_mat(&mut sc, "#8A5B34", 0.8);
    let soil = std_mat(&mut sc, "#4A3020", 0.8);
    for z in [-2.8, -1.0] {
        mesh_at(&mut sc, garden, Geometry::cube(2.2, 0.35, 1.2), bed, 0.0, 0.17, z);
        mesh_at(&mut sc, garden, Geometry::cube(2.0, 0.06, 1.0), soil, 0.0, 0.36, z);
        for e in 0..6 {
            let x = -0.8 + (e % 3) as f32 * 0.8;
            let zz = z - 0.25 + (e / 3) as f32 * 0.5;
            mesh_at(&mut sc, garden, Geometry::icosahedron(0.18, 0), leaf, x, 0.5, zz);
        }
    }
    sc[garden].position.set(-3.5, 0.0, 0.0);
    place(&mut sc, garden, "garden");

    // bunker hatch
    let bunker = sc.group(root);
    let m = std_mat(&mut sc, "#6F726F", 0.5);
    mesh_at(&mut sc, bunker, Geometry::cube(0.7, 0.12, 0.7), m, 0.0, 0.06, 0.0);
    let m = std_mat(&mut sc, "#C9C2A0", 0.4);
    let ring = mesh_at(&mut sc, bunker, Geometry::torus(0.16, 0.04, 6, 16, PI * 2.0), m, 0.0, 0.15, 0.0);
    sc[ring].rotation.x = PI / 2.0;
    sc[bunker].position.set(-1.0, 0.0, 3.2);
    place(&mut sc, bunker, "bunker");

    // pool ladder
    let pool = sc.group(root);
    let m = std_mat(&mut sc, "#D9DDE2", 0.3);
    for x in [-0.18, 0.18] {
        let rail = mesh_at(&mut sc, pool, Geometry::torus(0.25, 0.03, 6, 12, PI), m, x, 0.05, 0.25);
        sc[rail].rotation.y = PI / 2.0;
    }
    sc[pool].position.set(3.2, 0.0, 1.0);
    place(&mut sc, pool, "pool");
    sc
}

fn draw_cutaway(c: &mut Canvas, f: &Frame, transparent: bool) {
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let (i, _) = beat_at(&n, s).unwrap();
    let a = &n[i];
    let r = s - a.start;
    let l = highlight_color(f);
    let sky_field = f.text("sky");
    let sky = if matches!(sky_field.as_str(), "day" | "dusk" | "night") { sky_field.as_str() } else { "day" };
    let ([h, u, fc], p) = sky_colors(sky);

    let mut m: Vec<Built> = Vec::new();
    let mut g: Option<String> = None;
    let mut w: Option<&Beat> = None;
    let mut y = 0.0f32;
    let mut has_cost = false;
    if f.text("house") != "off" {
        m.push(Built { item: "house".into(), p: 1.0 });
    }
    for gb in n.iter().take(i + 1) {
        let j = gb.visual.trim().to_lowercase();
        if !gb.b.trim().is_empty() {
            has_cost = true;
        }
        if !is_build(&j) {
            continue;
        }
        let wv = clamp01((s - gb.start) / 1.4);
        m.retain(|b| b.item != j);
        m.push(Built { item: j.clone(), p: wv });
        g = Some(j);
        w = Some(gb);
        y += cost_value(&gb.b) * ease_out(clamp01((s - gb.start - 0.3) / 0.9));
    }

    // Textures for the cut face and the lawn.
    let mut front = Canvas::new(PI_W as u32, GO as u32);
    let base = cached("cutaway:front", || soil_face(PI_W, 1.0, &YARD_LAYERS, Some("#4FA83F")));
    draw_cut_face(&mut front, &m, s, &base);
    let mut top = Canvas::new(VN as u32, MS as u32);
    draw_lawn(&mut top, &m, s);
    let scene = build_scene(&m, s, p, sky, &front.pix, &top.pix);

    // Camera: ease from the previous beat's pose to this one's over 0.9 s.
    let prev_item = n.iter().take(i).filter(|b| is_build(&b.visual.trim().to_lowercase())).last().map(|b| b.visual.trim().to_lowercase());
    let from = if i > 0 { beat_pose(&n[i - 1], prev_item.as_deref()) } else { MW };
    let to = beat_pose(a, g.as_deref());
    let cp = Pose::lerp(&from, &to, ease_in_out(progress(r, 0.0, 0.9)));
    let yaw = (cp.yaw + (s * 0.12).sin() * 7.0) * RAD;
    let pitch = cp.pitch * RAD;
    let mut cam = PerspectiveCamera::new(30.0, GL_W as f32 / GL_H as f32, 0.5, 300.0);
    cam.position = vec3(cp.at[0] + yaw.sin() * pitch.cos() * cp.dist, cp.at[1] + pitch.sin() * cp.dist, cp.at[2] + yaw.cos() * pitch.cos() * cp.dist);
    cam.look_at(vec3(cp.at[0], cp.at[1], cp.at[2]));
    let frame = Rect::FRAME;

    let ncam = kit::camera(a, r, frame);
    c.save();
    if camera_moved(&ncam) {
        apply_camera(c, &ncam, frame);
    }
    if !transparent {
        c.set_fill_style(linear_gradient(0.0, 0.0, 0.0, H, &[(0.0, h), (0.55, u), (1.0, fc)]));
        c.fill_rect(-W, -H, W * 3.0, H * 3.0);
    }
    let (jx, jy) = project(&cam, [0.0, -UH - 0.6, 0.0], frame);
    block_shadow(c, jx, jy, 460.0, 20.0);
    let pix = gl_renderer(GL_W, GL_H).render(&scene, &cam);
    c.draw_image(&pix, 0.0, 0.0, W, H);

    if let (Some(item), Some(wb)) = (&g, w) {
        if !wb.a.trim().is_empty() {
            let (hx, hy) = project(&cam, under_pos(item).unwrap(), frame);
            let gs = ease_out_back(progress(s - wb.start, 0.5, 0.35));
            if gs > 0.0 {
                let j = wb.a.replace('*', "").trim().to_string();
                let wx = (W - 200.0).min((hx + if hx > W / 2.0 { -150.0 } else { 150.0 }).max(200.0));
                let v = (hy - 230.0).max(330.0);
                with_alpha(c, clamp01(gs), |c| {
                    c.set_stroke_style("#FFFFFF");
                    c.set_line_width(5.0);
                    c.begin_path();
                    c.move_to(hx, hy);
                    c.line_to(wx, v + 36.0);
                    c.stroke();
                    c.set_fill_style("#FFFFFF");
                    c.begin_path();
                    c.arc(hx, hy, 10.0, 0.0, PI * 2.0, false);
                    c.fill();
                    tag_pill(c, &j, wx, v, gs, &l, 380.0, 70.0, 50.0, 72.0);
                });
            }
        }
    }
    if has_cost {
        let dollar = if n.iter().any(|b| b.b.contains('$')) { "$" } else { "" };
        let txt = format!("{dollar}{}", locale_int(js_round(y) as f64));
        round_rect_path(c, 60.0, 250.0, 420.0, 132.0, 28.0);
        c.set_fill_style("rgba(17,19,24,0.82)");
        c.fill();
        set_font(c, 30.0, 800, family::MONO);
        c.set_text_align_str("left");
        c.set_fill_style("rgba(255,255,255,0.7)");
        let label = f.text("total_label");
        c.fill_text(if label.is_empty() { "TOTAL SPENT" } else { &label }, 92.0, 298.0);
        set_font(c, 62.0, 900, family::MEME);
        c.set_fill_style(l.as_str());
        c.fill_text(&txt, 92.0, 358.0);
    }
    line_captions(c, f, a, r, 1500.0, &l);
    c.restore();
    post_effects(c, a, r);
    f.set_light(sky == "day");
}

impl Preset for Cutaway {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "cutaway" }
    fn name(&self) -> &'static str { "Cutaway build" }
    fn about(&self) -> &'static str { "A backyard cut open like a cake: each line digs in a pool, a basement, a bunker... with a running total." }

    fn fields(&self) -> Vec<FieldDef> {
        vec![
            FieldDef::lines("beats", "Lines", r##"1 | You just bought a house with a *big backyard*. | none
1 | First, a pool. About *$45,000* for an in-ground one. | pool | Pool | $45,000
1 | Then you dig a *basement* under the house. | basement | Basement | $30,000
1 | A well goes down until it hits *water*. | well | Well | $9,000
1 | Now the big one. A *bunker*, ten metres down. | bunker | Bunker | $80,000 | | cam=close
1 | And a tunnel, so you never have to go outside. | tunnel | Tunnel | $60,000
1 | Would you build *this*? | none | | | | cam=wide"##, r##"One build per row: seconds | line | build | label | cost | say | flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). Every build stays in the yard for the rest of the reel. Builds: house (the house on top; the house field puts it there from the start) · basement (a room under the house) · pool (a swimming pool, cut in half on the face) · pond · well (a stone well, its shaft down to the water) · pipe (a water main across the face) · cable (a power line under the lawn) · septic (a septic tank) · tunnel (a tunnel along the bottom, lit) · bunker (a room deep down, with a hatch and a ladder) · cave (a natural cave in the rock) · tree (a tree, its roots on the face) · garden (raised beds) · water (the water table: the rock goes wet at the bottom) · none (no new build: talk over what is there). label = a tag that points at the build ("3 m deep", "Bunker"); cost = what it costs, added to the running total in the corner ("$45,000"; empty = no total). Flags: cam=close (the camera moves in on this build), cam=top (from above), cam=front (straight at the cut face), cam=wide (back to the whole block), pause=0.6, speed=0.95, and the effects. Real prices and depths only, from a real source. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now."##),
            FieldDef::select("house", "House at the start", "on", &["on", "off"]).with_help(r##"on = the house stands on the lawn from the first frame; off = an empty lawn (a house line builds it)."##),
            FieldDef::select("sky", "Sky", "day", &["day", "dusk", "night"]).with_help(r##"The sky behind the block; at night the windows light up."##),
            FieldDef::text("total_label", "Total label", r##"TOTAL SPENT"##).with_help(r##"The small line over the running total (shown once a line has a cost)."##),
            FieldDef::select("highlight", "Highlight colour", "yellow", &["yellow", "orange", "green", "white", "accent"]).with_help(r##"The word being said, the tags and the total."##),
            FieldDef::select("captions", "Captions", "words", &["words", "line", "off"]).with_help(r##"words = one to three words popping in; line = a few words at a time with the word being said lit up."##),
            FieldDef::number("gap", "Pause between lines (s)", 0.1, 0.0, 1.5, 0.02),
            FieldDef::toggle("voiceover", "Voice-over", true).with_help(r##"On-device AI voice (Kokoro). Generated on preview and render."##),
            FieldDef::select("voice", "Voice", "am_michael", &["am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella", "af_nicole", "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy", "bm_george", "bm_daniel", "bm_lewis", "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily"]).with_help(r##"One voice for the whole reel. A voice the user saved on the Voices page also works here by its name (it sets all the voice_* fields). An ElevenLabs voice is "el:<voice id>" or its name: it is bought only at render_reel; previews have no narration until then."##),
            FieldDef::text("voice_standin", "Fallback voice", r##""##).with_help(r##"The free voice a render falls back to when the ElevenLabs lines cannot be bought (default Michael). (hidden)"##),
            FieldDef::text("voice_free", "Rendered with the free voice", r##""##).with_help(r##"Set by the hub when a render could not buy the ElevenLabs lines and used the free voice. (hidden)"##),
            FieldDef::number("voice_speed", "Voice speed", 1.2, 0.7, 1.5, 0.05),
            FieldDef::number("voice_pitch", "Voice pitch", 0.0, -3.0, 3.0, 0.25).with_help(r##"Semitones: below 0 is deeper, above 0 is higher."##),
            FieldDef::number("voice_warmth", "Voice warmth", 0.0, -6.0, 6.0, 0.5).with_help(r##"More or less low end, in dB."##),
            FieldDef::number("voice_clarity", "Voice clarity", 0.0, -6.0, 6.0, 0.5).with_help(r##"More or less high end, in dB."##),
            FieldDef::select("voice_blend", "Blend with", "none", &["none", "am_michael", "am_onyx", "am_fenrir", "am_puck", "am_echo", "am_eric", "am_liam", "am_adam", "af_heart", "af_bella", "af_nicole", "af_sarah", "af_nova", "af_sky", "af_jessica", "af_river", "af_aoede", "af_kore", "af_alloy", "bm_george", "bm_daniel", "bm_lewis", "bm_fable", "bf_emma", "bf_isabella", "bf_alice", "bf_lily"]).with_help(r##"A second voice mixed into the first (still one voice for the whole reel)."##),
            FieldDef::number("voice_blend_amount", "Blend amount", 0.0, 0.0, 0.9, 0.05).with_help(r##"Share of the second voice: 0.3 = 30%."##),
            FieldDef::number("voice_volume", "Voice volume", 1.0, 0.0, 1.5, 0.05),
            FieldDef::toggle("sfx", "Sound effects", true).with_help(r##"Ticks, pops, whooshes and hits on every on-screen change, plus real recorded sounds for what happens on screen (coins, paper, doors, steps, digging...), mixed under the voice."##),
            FieldDef::number("sfx_volume", "Effects volume", 0.5, 0.0, 1.0, 0.05),
            FieldDef::select("ambience", "Place sound", "auto", &["auto", "off"]).with_help(r##"auto = a quiet background sound for each place the reel goes (birds outside, traffic on a street, rain, a room tone indoors), when the style has places. Plays with the sound effects."##),
            FieldDef::select("bed", "Background music", "ambient", &["none", "lofi", "ambient", "pulse", "phonk", "goofy", "creepy"]).with_help(r##"Music made by Phantom itself (nothing licensed, nothing a platform can mute): lofi = dusty keys, swung drums and vinyl crackle; ambient = slow pads; pulse = a driving synth groove; phonk = cowbell riff, sliding 808 and hard drums (meme edits); goofy = bouncy tuba and xylophone (dumb / funny reels); creepy = a low drone and a music box (scary stories). It dips under the voice. The key and chords change per reel."##),
            FieldDef::number("bed_volume", "Music level", 0.28, 0.0, 1.0, 0.05).with_help(r##"Level in the gaps between lines; it drops to about 40% of this while someone talks."##),
            FieldDef::long("vo_cache", "Voice cache", r##""##).with_help(r##"(hidden)"##),
            FieldDef::number("wps", "Reading speed (words/s)", 2.8, 1.5, 8.0, 0.1).with_help(r##"How fast the captions go when there is no voice."##),
            FieldDef::select("motion", "Motion", "calm", &["calm", "kinetic"]).with_help(r##"(hidden)"##),
            FieldDef::select("accent", "Accent", "acme", &["brand", "green", "gold", "cyan", "red"]).with_help(r##"Highlight colour. brand = the brand gradient; green reads as "trading"."##),
            FieldDef::text("logo", "Logo", r##""##).with_help(r##"Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo."##),
            FieldDef::text("cta", "End card title", r##""##),
            FieldDef::text("cta_sub", "End card line", r##"link in bio"##),
            FieldDef::number("cta_seconds", "End card seconds", 2.4, 0.0, 6.0, 0.1).with_help(r##"0 = no end card"##),
            FieldDef::text("disclaimer", "Footer disclaimer", r##""##).with_help(r##"Small print on every frame, e.g. "Not financial advice.""##),
            FieldDef::text("music", "Music", r##""##).with_help(r##"Optional audio file, trimmed to the reel and faded out."##),
            FieldDef::number("music_volume", "Music volume", 0.8, 0.0, 1.0, 0.05),
        ]
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("cutaway") }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("cutaway", ctx.fields).total }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> { beat_narration(ctx.fields) }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        render_frame(ctx, c, "cutaway", &assets, |c, f| draw_cutaway(c, f, transparent));
    }
}
