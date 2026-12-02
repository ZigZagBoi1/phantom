//! `ink` scene — Ink story: a hand-inked cartoon (wobbly brush outlines, flat
//! shadow wedges, hatching) of up to three characters acting out each line on a
//! parallax set, cut like a film (wide / two / mid / close / react / insert),
//! with whip-pans between places and a printed-paper finish. Port of `Npe`.

mod pen;
mod props;
mod rig;
mod sets;
pub(crate) mod toon;

use std::collections::HashMap;
use std::sync::OnceLock;

use tiny_skia::Pixmap;

use self::pen::*;
use self::rig::{draw_actor, Actor};
use self::sets::{draw_layer, env, layers, Env, SETS};
use super::kit::{self, Beat};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset, H, W};

pub struct Ink;

/// `dte`: a colour palette.
#[derive(Clone, Copy)]
pub struct Pal {
    pub blue: &'static str,
    pub skin: &'static str,
    pub skin_dark: &'static str,
    pub skin_lit: &'static str,
    pub pale: &'static str,
    pub accent: &'static str,
    pub accent2: &'static str,
}

fn palette(name: &str) -> Pal {
    match name {
        "neon" => Pal { blue: "#7C86E8", skin: "#F07AA0", skin_dark: "#C9527E", skin_lit: "#FFA3BF", pale: "#E4D6F2", accent: "#7FCB6A", accent2: "#F2C14A" },
        "rust" => Pal { blue: "#2F55A8", skin: "#E9774E", skin_dark: "#C2533A", skin_lit: "#FF9B6E", pale: "#F2E2C4", accent: "#D9A33A", accent2: "#4E8A5A" },
        _ => Pal { blue: "#3E5BB8", skin: "#F2967A", skin_dark: "#D06A5C", skin_lit: "#FFB89A", pale: "#F3E6C8", accent: "#F2B53A", accent2: "#C8423A" },
    }
}

const PROPS: [&str; 20] = [
    "cash", "bag", "coin", "phone", "letter", "laptop", "chart", "keys", "briefcase", "drive", "trashbag", "shovel", "gavel", "burger", "mug", "bottle",
    "trophy", "card", "goldbar", "ring",
];

/// `am`, clamped to the cast.
fn focus(b: &Beat, n: usize) -> usize {
    toon::who(b).min(n - 1)
}

/// `Dy`: the place of beat `i`.
fn place(beats: &[Beat], i: usize, field: &str) -> &'static str {
    let s = toon::sticky(beats, i, "set");
    SETS.iter().find(|x| **x == s).or_else(|| SETS.iter().find(|x| **x == field)).copied().unwrap_or("road")
}

/// `Mpe`: the light of beat `i`.
fn time_of(beats: &[Beat], i: usize, field: &str) -> &'static str {
    const T: [&str; 3] = ["day", "dusk", "night"];
    let mut s = T.iter().find(|x| **x == field).copied().unwrap_or("dusk");
    for b in &beats[..=i] {
        for a in &b.tags {
            if let Some(x) = T.iter().find(|x| *x == a) {
                s = x;
            }
        }
    }
    s
}

/// `yp`: the first prop of a beat.
fn first_prop(b: &Beat) -> Option<String> {
    toon::props(&b.b, &PROPS, false).first().map(|p| p.kind.clone())
}

/// `SM`: a whip-pan into beat `t`.
fn whip(beats: &[Beat], t: usize, f: &str) -> bool {
    t > 0 && (toon::has(&beats[t], "whip") || place(beats, t, f) != place(beats, t - 1, f))
}

/// `sE`: the shot of beat `t` (memoised; depends on the previous shot).
fn shot(e: &[Beat], t: usize, n: usize, s: &str, memo: &mut HashMap<usize, &'static str>) -> &'static str {
    if let Some(a) = memo.get(&t) {
        return a;
    }
    const SHOTS: [&str; 6] = ["wide", "two", "mid", "close", "react", "insert"];
    let r = &e[t];
    let o = toon::shot(r);
    let has_prop = first_prop(r).is_some();
    let mut l: &'static str = if let Some(o) = o {
        // JS keeps any `shot=` value; unknown ones fall through the camera switch.
        SHOTS.iter().find(|x| **x == o).copied().unwrap_or("unknown")
    } else if t == 0 {
        if has_prop { "mid" } else { "close" }
    } else if place(e, t, s) != place(e, t - 1, s) {
        "wide"
    } else {
        let h = shot(e, t - 1, n, s, memo);
        let u = ["wide", "close", if has_prop { "insert" } else { "mid" }, if n > 1 { "react" } else { "two" }, "mid", "two"];
        let mut l = u[t % u.len()];
        if l == h {
            l = u[(t + 1) % u.len()];
        }
        if l == "insert" && !has_prop {
            l = "mid";
        }
        if l == "react" && n < 2 {
            l = "close";
        }
        if l == h {
            l = if h == "wide" { "close" } else { "wide" };
        }
        if has_prop && (l == "close" || l == "react") {
            l = if h == "insert" { "mid" } else { "insert" };
        }
        l
    };
    if l == "insert" && !has_prop {
        l = "close";
    }
    memo.insert(t, l);
    l
}

#[derive(Clone, Copy, Debug)]
struct Cam {
    cx: f32,
    cy: f32,
    k: f32,
}

/// `Cpe`: where a shot looks.
fn shot_cam(e: &str, cast: &[String], xs: &[f32], s: usize, i: isize, solo: bool) -> Cam {
    let r = s.min(cast.len() - 1);
    let o = xs.iter().sum::<f32>() / xs.len() as f32;
    match e {
        "wide" => Cam { cx: o * 0.6, cy: -720.0, k: if cast.len() > 1 && !solo { 0.7 } else { 0.84 } },
        "two" => Cam { cx: o, cy: -820.0, k: if cast.len() > 2 { 0.78 } else { 0.95 } },
        "mid" => Cam { cx: xs[r], cy: -rig::full_height(&cast[r]) * 0.72, k: 1.25 },
        "close" | "insert" => Cam { cx: xs[r], cy: -rig::face_height(&cast[r]) + 90.0, k: 2.15 },
        "react" => {
            let l = if i >= 0 { i as usize } else if r == 0 { 1 } else { 0 };
            let c = l.min(cast.len() - 1);
            Cam { cx: xs[c], cy: -rig::face_height(&cast[c]) + 90.0, k: 2.05 }
        }
        // An unknown `shot=` value: JS returns undefined and the scene throws; keep the wide shot.
        _ => Cam { cx: o * 0.6, cy: -720.0, k: 0.84 },
    }
}

/// `Ape`: who a reaction shot looks at.
fn reactor(e: &[Beat], t: usize, n: usize, s: usize) -> isize {
    for i in (0..t).rev() {
        let w = toon::who(&e[i]);
        if w != n && w < s {
            return w as isize;
        }
    }
    if s > 1 {
        if n == 0 { 1 } else { 0 }
    } else {
        -1
    }
}

/// `Tpe`: x and facing of each cast member.
fn spots(cast: &[String]) -> Vec<(f32, f32)> {
    if cast.len() == 1 {
        return vec![(0.0, 1.0)];
    }
    let t: Vec<f32> = cast.iter().map(|a| rig::torso_width(a)).collect();
    let n: Vec<f32> = (1..t.len()).map(|r| (t[r] + t[r - 1]) * 0.72 + 190.0).collect();
    let mut i = -n.iter().sum::<f32>() / 2.0;
    (0..cast.len())
        .map(|r| {
            if r > 0 {
                i += n[r - 1];
            }
            let o = i;
            (o, if o < -1.0 { 1.0 } else if o > 1.0 { -1.0 } else { 1.0 })
        })
        .collect()
}

/// `_pe`: the camera at `local` into beat `t` (with a 0.32 s ease from the last shot).
#[allow(clippy::too_many_arguments)]
fn camera(e: &[Beat], t: usize, n: f32, s: f32, cast: &[String], xs: &[f32], f: &str, memo: &mut HashMap<usize, &'static str>) -> Cam {
    let l = cast.len();
    let mut cam_of = |m: usize| -> Cam {
        let g = &e[m];
        let w = focus(g, l);
        let solo = toon::has(g, "solo");
        let sh = shot(e, m, l, f, memo);
        let mut y = if solo {
            shot_cam(sh, std::slice::from_ref(&cast[w]), &[0.0], 0, reactor(e, m, w, l), true)
        } else {
            shot_cam(sh, cast, xs, w, reactor(e, m, w, l), false)
        };
        let b = kit::clamp01(if g.dur > 0.0 { (if m == t { n } else { g.dur }) / g.dur } else { 1.0 });
        let v = if toon::has(g, "push") { 0.16 } else { 0.07 };
        if m % 2 == 0 || toon::has(g, "push") {
            y.k *= 1.0 + v * kit::ease_in_out(b);
        } else {
            y.cx += (if m % 4 == 1 { 1.0 } else { -1.0 }) * (60.0 / y.k) * (b - 0.5);
        }
        y
    };
    let mut h = cam_of(t);
    h.cx += ((s * 0.31).sin() * 14.0 + (s * 0.83).sin() * 6.0) / h.k;
    h.cy += (s * 0.27 + 1.0).sin() * 10.0 / h.k;
    if t == 0 || whip(e, t, f) {
        return h;
    }
    let u = cam_of(t - 1);
    let fe = kit::ease_in_out(kit::clamp01(n / 0.32));
    if fe >= 1.0 {
        return h;
    }
    let p = u.k.ln() + (h.k.ln() - u.k.ln()) * fe;
    Cam { cx: u.cx + (h.cx - u.cx) * fe, cy: u.cy + (h.cy - u.cy) * fe, k: p.exp() }
}

/// `N3`: draw in a parallax layer `n` of the camera.
fn in_layer(c: &mut Canvas, t: &Cam, n: f32, draw: impl FnOnce(&mut Canvas, f32)) {
    let i = t.k.powf(n);
    let a = -700.0;
    c.save();
    c.translate(W / 2.0, H / 2.0);
    c.scale(i, i);
    c.translate(-t.cx * n, -(a + (t.cy - a) * n));
    set_zoom(i);
    draw(c, i);
    c.restore();
}

/// `P3`: four 256² grey noise tiles (JS LCG in doubles, like the browser).
fn paper_noise() -> &'static [Pixmap; 4] {
    static N: OnceLock<[Pixmap; 4]> = OnceLock::new();
    N.get_or_init(|| {
        std::array::from_fn(|r| {
            let mut p = Pixmap::new(256, 256).expect("noise");
            let mut h: f64 = 1234.0 + r as f64 * 777.0;
            for px in p.data_mut().chunks_exact_mut(4) {
                let x = h * 1103515245.0 + 12345.0;
                let i32v = (x.trunc().rem_euclid(4294967296.0)) as u64 as u32;
                h = (i32v & 2147483647) as f64;
                let f = (128.0 + (h % 256.0 - 128.0) * 0.9).round_ties_even().clamp(0.0, 255.0) as u8;
                px.copy_from_slice(&[f, f, f, 255]);
            }
            p
        })
    })
}

/// `Epe`: the printed-paper finish (bloom, warm overlay, lifted blacks, grain, vignette).
fn print_finish(c: &mut Canvas, t: &Canvas, frame: u64) {
    let (sw, sh) = ((W / 8.0) as u32, (H / 8.0) as u32);
    let mut small = Canvas::new(sw, sh);
    small.draw_image(&t.pix, 0.0, 0.0, sw as f32, sh as f32);
    crate::canvas::blur_pixmap(&mut small.pix, 3.0);
    c.save();
    c.set_composite("screen");
    c.set_global_alpha(0.16);
    c.draw_image(&small.pix, 0.0, 0.0, W, H);
    c.set_global_alpha(0.05);
    c.draw_image(&t.pix, 2.0, 0.0, W, H);
    c.set_composite("overlay");
    c.set_global_alpha(0.14);
    c.set_fill_style("#FFB27A");
    c.fill_rect(0.0, 0.0, W, H);
    c.set_composite("lighten");
    c.set_global_alpha(1.0);
    c.set_fill_style("#2A1712");
    c.fill_rect(0.0, 0.0, W, H);
    let tile = &paper_noise()[(frame % 4) as usize];
    c.set_composite("overlay");
    c.set_global_alpha(0.09);
    c.translate(((frame * 37) % 256) as f32 - 128.0, ((frame * 53) % 256) as f32 - 128.0);
    c.set_fill_style(crate::canvas::pattern(tile));
    c.fill_rect(0.0, 0.0, W + 256.0, H + 256.0);
    c.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    c.set_composite("source-over");
    c.set_global_alpha(1.0);
    c.set_fill_style(crate::canvas::radial_gradient(
        W / 2.0,
        H / 2.0,
        H * 0.3,
        W / 2.0,
        H / 2.0,
        H * 0.75,
        &[(0.0, "rgba(40,16,10,0)"), (1.0, "rgba(40,16,10,0.42)")],
    ));
    c.fill_rect(0.0, 0.0, W, H);
    c.restore();
}

/// `Ppe`: the top label on a strip of paper.
fn top_label(c: &mut Canvas, t: &str) {
    let n = toon::no_stars(t).trim().to_uppercase();
    if n.is_empty() {
        return;
    }
    kit::set_font(c, 64.0, 400, kit::family::IMPACT);
    let s = (W - 160.0).min(c.measure_text(&n) + 70.0);
    c.save();
    c.translate(W / 2.0, 300.0);
    c.rotate(-0.025);
    c.set_fill_style("#F3E6C8");
    c.fill_rect(-s / 2.0, -50.0, s, 100.0);
    set_zoom(1.0);
    stroke(c, &[[-s / 2.0, -50.0], [s / 2.0, -50.0], [s / 2.0, 50.0], [-s / 2.0, 50.0]], st(5.0, 5.0).closed());
    c.set_fill_style("#170B08");
    c.set_text_align_str("center");
    c.set_text_baseline_str("middle");
    c.fill_text(&n, 0.0, 4.0);
    c.restore();
    c.set_text_baseline_str("alphabetic");
}

fn draw_ink(c: &mut Canvas, f: &kit::Frame, transparent: bool) {
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let (i, r, s) = toon::current(&n, f.t, f.timing.body);
    let a = &n[i];
    let cast_field = f.text("cast");
    let o = toon::cast(if cast_field.is_empty() { "bubba;vince" } else { &cast_field }, &rig::CAST, "bubba");
    let l = o.len();
    let solo = toon::has(a, "solo");
    let h = focus(a, l);
    let u: Vec<(f32, f32)> = if solo { o.iter().map(|_| (0.0, 1.0)).collect() } else { spots(&o) };
    let xs: Vec<f32> = u.iter().map(|p| p.0).collect();
    let fset = f.text("set");
    let p = place(&n, i, &fset);
    let pname = f.text("palette");
    let g = palette(if ["sunset", "neon", "rust"].contains(&pname.as_str()) { &pname } else { "sunset" });
    let w: Env = env(time_of(&n, i, &f.text("time")), g);
    let mut memo = HashMap::new();
    let b = shot(&n, i, l, &fset, &mut memo);
    let mut v = camera(&n, i, r, s, &o, &xs, &fset, &mut memo);
    let x = if whip(&n, i, &fset) { kit::clamp01(1.0 - r / 0.15) } else { 0.0 };
    let k = if i + 1 < n.len() { i + 1 } else { 0 };
    let sw = if k > 0 && whip(&n, k, &fset) { kit::clamp01(1.0 - (a.dur - r) / 0.1) } else { 0.0 };
    let tw = x.max(sw);
    if tw > 0.0 {
        v.cx += (if x > 0.0 { -1.0 } else { 1.0 }) * tw * 900.0 / v.k;
    }
    let lay = layers(p);
    let close = matches!(b, "close" | "react" | "insert");

    // Backdrop (layers behind the cast), blurred on close shots.
    let mut zf = Canvas::new(W as u32, H as u32);
    if !transparent {
        let mut m = Canvas::new(W as u32, H as u32);
        for (li, &lp) in lay.iter().enumerate() {
            if lp <= 1.0 {
                in_layer(&mut m, &v, lp, |m, _| draw_layer(m, p, li, &w, s));
            }
        }
        if close {
            crate::canvas::blur_pixmap(&mut m.pix, if b == "insert" { 12.0 } else { 7.0 });
        }
        zf.set_fill_style(w.sky[0]);
        zf.fill_rect(0.0, 0.0, W, H);
        zf.draw_canvas(&m, 0.0, 0.0);
    }

    // Cast (or the insert prop) and the foreground layers.
    let mut cv = Canvas::new(W as u32, H as u32);
    if b != "insert" {
        let nm = toon::moves(&a.visual, l, h, &rig::MOVES);
        let prev = if i > 0 { Some(toon::moves(&n[i - 1].visual, l, focus(&n[i - 1], l), &rig::MOVES)) } else { None };
        let line = if a.say.is_empty() { toon::no_stars(&a.headline) } else { a.say.clone() };
        let pr = toon::props(&a.b, &PROPS, false);
        let mut order: Vec<usize> = (0..l).filter(|&j| !solo || j == h).collect();
        order.sort_by_key(|&j| j == h);
        for j in order {
            let mv = nm[j].as_str();
            let talk = if mv == "talk" {
                toon::talk_amount(&line, r, a, (a.dur - 0.3).min(line.chars().count() as f32 * 0.06).max(0.4))
            } else {
                0.0
            };
            let actor = Actor {
                name: &o[j],
                mv,
                from: prev.as_ref().map(|p| p[j].as_str()),
                local: r,
                t: s,
                talk,
                prop: pr.iter().find(|p| p.who == j).map(|p| p.kind.as_str()),
            };
            let (x0, facing) = u[j];
            in_layer(&mut cv, &v, 1.0, |c, z| {
                c.save();
                c.translate(x0, 0.0);
                if facing < 0.0 {
                    c.scale(-1.0, 1.0);
                }
                draw_actor(c, &actor, &g, z);
                c.restore();
            });
        }
        if w.dim > 0.0 {
            cv.save();
            cv.set_composite("source-atop");
            cv.set_fill_style(format!("rgba(40,52,130,{})", w.dim));
            cv.fill_rect(0.0, 0.0, W, H);
            cv.restore();
        }
        if !close {
            for (li, &lp) in lay.iter().enumerate() {
                if lp > 1.0 {
                    in_layer(&mut cv, &v, lp, |m, _| draw_layer(m, p, li, &w, s));
                }
            }
        }
    } else {
        let kind = first_prop(a).unwrap_or_default();
        let e = kit::clamp01(r / a.dur.max(0.5));
        let j = (1.0 + kit::ease_in_out(e) * 0.08) * 4.2;
        cv.save();
        cv.translate(W / 2.0, H / 2.0 - 60.0);
        cv.rotate((s * 0.8).sin() * 0.06 - 0.04);
        set_zoom(j);
        props::prop(&mut cv, &kind, 0.0, 0.0, j, s, &g);
        cv.restore();
        set_zoom(1.0);
        sparkle(&mut cv, W / 2.0 + 220.0, H / 2.0 - 320.0, 40.0, s);
    }
    zf.draw_canvas(&cv, 0.0, 0.0);

    let cam = kit::camera(a, r, kit::Rect::FRAME);
    c.save();
    if kit::camera_moved(&cam) {
        kit::apply_camera(c, &cam, kit::Rect::FRAME);
    }
    if tw > 0.02 {
        // Whip-pan motion blur: 7 offset copies.
        let a0 = c.global_alpha();
        for e in 0..7 {
            c.set_global_alpha(a0 * if e == 0 { 1.0 } else { 1.0 / (e as f32 + 1.0) });
            c.draw_canvas(&zf, (e as f32 - 3.5) * tw * 38.0, 0.0);
        }
        c.set_global_alpha(a0);
    } else {
        c.draw_canvas(&zf, 0.0, 0.0);
    }
    c.restore();
    if f.text("look") != "clean" {
        print_finish(c, &zf, f.frame);
    }
    top_label(c, &a.a);
    kit::word_captions(c, f, a, r, 1430.0, Some("#FFE21A"));
    kit::post_effects(c, a, r);
    f.set_light(false);
}

impl Preset for Ink {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str {
        "ink"
    }
    fn name(&self) -> &'static str {
        "Ink story"
    }
    fn about(&self) -> &'static str {
        "A hand-inked cartoon story: a cast acts out each line on a set, cut like a film."
    }
    fn fields(&self) -> Vec<FieldDef> {
        toon::fields("ink")
    }
    fn ai_help(&self) -> &'static str {
        crate::styles::scene_ai_help("ink")
    }
    fn duration(&self, ctx: &FrameCtx) -> f32 {
        kit::timing("ink", ctx.fields).total
    }
    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> {
        toon::narration(ctx)
    }
    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "ink", &assets, |c, f| draw_ink(c, f, transparent));
    }
}
