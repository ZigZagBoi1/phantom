//! `diorama` scene — Diorama (`Ufe` / `zfe`, deobfuscated.js 99458–103223).
//!
//! A little 3D block of land (one of ten sets) that each line adds pieces to:
//! buildings rise floor by floor, cars drive in, people wander, seasons, weather
//! and time (age=...) change it, and the front face can be cut open like the
//! cutaway. Shares the cutaway terrain helpers (`super::cutaway`).
//!
//! NOTE approximations: the tornado, meteor, tsunami and volcano-eruption actions
//! leave the pieces in place (no flying debris / wave / lava animation); `mow`
//! cuts the long grass at the line's end instead of stripe by stripe; buildings
//! rise by growing (gfx3d has no clipping planes); grass blades share one colour.

mod pieces;

use std::f32::consts::PI;
use std::sync::Arc;

use super::cutaway::{
    add_block, beat_narration, block_shadow, cached, digit_then, digit_then_word, draw_cut_face, draw_lawn_builds, gl_renderer,
    highlight_color, pn, project, soil_face, tag_pill, tex_mat, under_pos, Built, Layer, Pose, ds, GL_W, GO, MS, PI_W, RAD, RS,
    UH, VN, XN, YARD_LAYERS,
};
use super::kit::{self, *};
use crate::canvas::{linear_gradient, radial_gradient};
use crate::gfx3d::*;
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};
use pieces::{build, lt, piece_height, Piece};

pub struct Diorama;

// ───────────────────────────── sets ─────────────────────────────

struct Set {
    top: &'static str,
    flecks: [&'static str; 2],
    layers: &'static [Layer],
    edge: Option<&'static str>,
    grass: bool,
    wild: &'static str,
    sky: Option<&'static str>,
}

const fn ly(to: f32, color: &'static str, dot: &'static str) -> Layer { Layer { to, color, dot } }
const CITY: [Layer; 5] = [ly(-0.22, "#5A5E66", "#4C5057"), ly(-1.2, "#A39B8E", "#8C8478"), ly(-2.8, "#8B5A35", "#6F4527"), ly(-4.4, "#857A70", "#6C625A"), ly(-6.0, "#5E544D", "#4A423C")];
const DESERT: [Layer; 4] = [ly(-0.6, "#E0B771", "#CFA25C"), ly(-2.0, "#D19A58", "#BB8546"), ly(-3.6, "#B7743F", "#9D6233"), ly(-6.0, "#8A5B3B", "#704730")];
const BEACH: [Layer; 4] = [ly(-0.7, "#EAD29A", "#D8BD82"), ly(-1.8, "#CDAE78", "#B89965"), ly(-3.6, "#857A70", "#6C625A"), ly(-6.0, "#5E544D", "#4A423C")];
const SNOW: [Layer; 4] = [ly(-0.4, "#EEF3F8", "#DCE5EF"), ly(-1.6, "#7B6A5E", "#66574C"), ly(-3.6, "#8C8782", "#77726D"), ly(-6.0, "#5C5856", "#4A4644")];
const MOON: [Layer; 4] = [ly(-0.5, "#B3B3B3", "#9C9C9C"), ly(-2.4, "#9A9A9A", "#848484"), ly(-4.2, "#7E7E7E", "#6A6A6A"), ly(-6.0, "#5E5E5E", "#4E4E4E")];
const STUDIO: [Layer; 2] = [ly(-0.18, "#D9DBE0", "#D9DBE0"), ly(-6.0, "#2C2F37", "#2C2F37")];
const GREEN_FL: [&str; 2] = ["rgba(40,110,30,0.35)", "rgba(170,230,120,0.35)"];

fn set_def(name: &str) -> Set {
    let s = |top, flecks, layers: &'static [Layer], edge, grass, wild, sky| Set { top, flecks, layers, edge, grass, wild, sky };
    match name {
        "park" => s("#5FBF55", GREEN_FL, &YARD_LAYERS, Some("#4FA83F"), true, "#3F7F34", None),
        "farm" => s("#7DBE4F", ["rgba(90,120,30,0.35)", "rgba(200,230,120,0.35)"], &YARD_LAYERS, Some("#5FA43A"), true, "#4A7F2E", None),
        "forest" => s("#4C9A42", ["rgba(30,80,25,0.4)", "rgba(120,190,90,0.3)"], &YARD_LAYERS, Some("#3F8A36"), true, "#2F6A2A", None),
        "city" => s("#B9B6B0", ["rgba(0,0,0,0.06)", "rgba(255,255,255,0.08)"], &CITY, None, false, "#5E8F45", None),
        "desert" => s("#E6C27C", ["rgba(160,110,50,0.25)", "rgba(255,240,200,0.35)"], &DESERT, None, false, "#D7B36C", None),
        "beach" => s("#EFD9A2", ["rgba(170,140,80,0.25)", "rgba(255,255,255,0.35)"], &BEACH, None, false, "#9CBF6A", None),
        "snow" => s("#F2F6FA", ["rgba(150,180,220,0.25)", "rgba(255,255,255,0.6)"], &SNOW, None, false, "#DCE6F0", None),
        "moon" => s("#BDBDBD", ["rgba(0,0,0,0.12)", "rgba(255,255,255,0.2)"], &MOON, None, false, "#AFAFAF", Some("space")),
        "studio" => s("#ECEDEF", ["rgba(0,0,0,0.02)", "rgba(255,255,255,0.05)"], &STUDIO, None, false, "#9BB98A", Some("studio")),
        _ => s("#66C452", GREEN_FL, &YARD_LAYERS, Some("#4FA83F"), true, "#3F7F34", None),
    }
}

const SETS: [&str; 10] = ["yard", "park", "farm", "city", "desert", "beach", "snow", "forest", "moon", "studio"];

/// `Sfe(set)`: the set's ground seen from above.
fn set_lawn(e: &str) -> tiny_skia::Pixmap {
    let n = set_def(e);
    let mut i = Canvas::new(VN as u32, MS as u32);
    i.set_fill_style(n.top);
    i.fill_rect(0.0, 0.0, VN, MS);
    match e {
        "city" => {
            i.set_stroke_style("rgba(0,0,0,0.08)");
            i.set_line_width(2.0);
            let mut a = 0.0;
            while a < VN {
                i.begin_path();
                i.move_to(a, 0.0);
                i.line_to(a, MS);
                i.stroke();
                a += 64.0;
            }
            let mut a = 0.0;
            while a < MS {
                i.begin_path();
                i.move_to(0.0, a);
                i.line_to(VN, a);
                i.stroke();
                a += 64.0;
            }
            i.set_fill_style("#4A4E55");
            i.fill_rect(0.0, pn(2.2), VN, pn(3.7) - pn(2.2));
            i.set_fill_style("#F2D34A");
            let mut a = 20.0;
            while a < VN {
                i.fill_rect(a, (pn(2.2) + pn(3.7)) / 2.0 - 4.0, 50.0, 8.0);
                a += 90.0;
            }
            i.set_fill_style("#9C9892");
            i.fill_rect(0.0, pn(2.2) - 10.0, VN, 10.0);
        }
        "desert" | "beach" => {
            i.set_stroke_style(if e == "desert" { "rgba(170,120,60,0.25)" } else { "rgba(180,150,90,0.2)" });
            i.set_line_width(3.0);
            for a in 0..24 {
                let r = a as f32 / 24.0 * MS;
                i.begin_path();
                let mut o = 0.0;
                while o <= VN {
                    i.line_to(o, r + (o * 0.012 + a as f32 * 1.7).sin() * 8.0);
                    o += 16.0;
                }
                i.stroke();
            }
        }
        "moon" => {
            for a in 0..26 {
                let af = a as f32;
                let r = lt(af + 5.0) * VN;
                let o = lt(af + 9.0) * MS;
                let l = 12.0 + lt(af + 2.0) * 46.0;
                i.set_fill_style("rgba(0,0,0,0.16)");
                i.begin_path();
                i.ellipse(r, o, l, l * 0.8, 0.0, 0.0, PI * 2.0, false);
                i.fill();
                i.set_fill_style("rgba(255,255,255,0.18)");
                i.begin_path();
                i.ellipse(r + l * 0.15, o + l * 0.2, l * 0.8, l * 0.6, 0.0, 0.0, PI * 2.0, false);
                i.fill();
            }
        }
        "studio" => {
            i.set_fill_style(radial_gradient(VN / 2.0, MS / 2.0, 40.0, VN / 2.0, MS / 2.0, VN * 0.7, &[(0.0, "rgba(255,255,255,0.5)"), (1.0, "rgba(0,0,0,0.05)")]));
            i.fill_rect(0.0, 0.0, VN, MS);
        }
        "park" => {
            i.set_fill_style("rgba(225,210,180,0.9)");
            i.begin_path();
            let mut a = 0.0;
            while a <= VN {
                i.line_to(a, MS * 0.62 + (a * 0.006).sin() * 60.0);
                a += 12.0;
            }
            let mut a = VN;
            while a >= 0.0 {
                i.line_to(a, MS * 0.62 + (a * 0.006).sin() * 60.0 + 46.0);
                a -= 12.0;
            }
            i.fill();
        }
        "farm" => {
            i.set_fill_style("rgba(120,80,40,0.18)");
            for a in 0..8 {
                i.fill_rect(0.0, a as f32 * MS / 8.0, VN, 14.0);
            }
        }
        _ => {}
    }
    if e != "studio" && e != "city" {
        for a in 0..900 {
            let af = a as f64;
            i.set_fill_style(if super::cutaway::sr(af) > 0.5 { n.flecks[0] } else { n.flecks[1] });
            i.fill_rect(super::cutaway::sr(af + 3.0) * VN, super::cutaway::sr(af + 7.0) * MS, 2.0, 5.0);
        }
    }
    i.pix
}

/// `pM(set, w, seed)`
fn set_face(set: &str, w: f32, seed: f64) -> Arc<tiny_skia::Pixmap> {
    cached(&format!("diorama:{set}:{w}:{seed}"), || {
        let d = set_def(set);
        soil_face(w, seed, d.layers, d.edge)
    })
}

// ───────────────────────────── pieces table (`Tfe`) ─────────────────────────────

pub(crate) const ALL_PIECES: [&str; 60] = [
    "house", "cabin", "mansion", "shop", "office", "tower", "factory", "warehouse", "barn", "castle", "tent", "shed", "garage", "stand",
    "tree", "pine", "palm", "bush", "rock", "flowers", "cactus", "crops", "hay", "volcano", "car", "truck", "tractor", "boat", "rocket", "van",
    "fence", "mailbox", "lamp", "bench", "sign", "statue", "fountain", "flag", "campfire", "solar", "windmill", "dish", "server", "desk",
    "coins", "gold", "chest", "grill", "swing", "trampoline", "hottub", "crane", "billboard", "atm", "money", "person", "crowd", "dog", "cow", "robot",
];

fn is_piece(s: &str) -> bool { ALL_PIECES.contains(&s) || s == "robot" }

/// `yo(name)`: footprint radius, preferred zone, kind.
fn yo(e: &str) -> (f32, &'static str, &'static str) {
    match e {
        "house" => (1.55, "back", "building"),
        "cabin" => (1.1, "back", "building"),
        "mansion" => (2.1, "back", "building"),
        "shop" => (1.2, "back", "building"),
        "office" => (1.3, "back", "building"),
        "tower" => (1.15, "back", "building"),
        "factory" => (1.8, "back", "building"),
        "warehouse" => (1.75, "back", "building"),
        "barn" => (1.5, "back", "building"),
        "castle" => (2.1, "back", "building"),
        "tent" => (0.75, "mid", "building"),
        "shed" => (0.65, "edge", "building"),
        "garage" => (1.0, "back", "building"),
        "stand" => (0.7, "front", "building"),
        "tree" => (0.75, "edge", "plant"),
        "pine" | "palm" => (0.6, "edge", "plant"),
        "bush" => (0.45, "edge", "plant"),
        "rock" => (0.45, "any", "plant"),
        "flowers" => (0.45, "front", "plant"),
        "cactus" => (0.4, "any", "plant"),
        "crops" => (1.25, "mid", "plant"),
        "hay" => (0.4, "any", "plant"),
        "volcano" => (1.7, "back", "land"),
        "car" => (0.72, "front", "vehicle"),
        "truck" => (1.05, "front", "vehicle"),
        "van" => (0.85, "front", "vehicle"),
        "tractor" => (0.75, "mid", "vehicle"),
        "boat" => (0.9, "front", "vehicle"),
        "rocket" => (0.85, "mid", "vehicle"),
        "fence" => (1.25, "edge", "thing"),
        "mailbox" | "lamp" => (0.25, "front", "thing"),
        "bench" => (0.45, "front", "thing"),
        "sign" => (0.4, "front", "thing"),
        "statue" => (0.5, "mid", "thing"),
        "fountain" => (0.85, "mid", "thing"),
        "flag" => (0.35, "any", "thing"),
        "campfire" => (0.45, "mid", "thing"),
        "solar" => (0.9, "any", "thing"),
        "windmill" => (0.6, "edge", "thing"),
        "dish" => (0.5, "any", "thing"),
        "server" => (0.45, "any", "thing"),
        "desk" => (0.6, "mid", "thing"),
        "coins" => (0.45, "front", "thing"),
        "gold" => (0.5, "front", "thing"),
        "chest" => (0.45, "front", "thing"),
        "grill" => (0.35, "mid", "thing"),
        "swing" => (0.8, "edge", "thing"),
        "trampoline" => (0.8, "mid", "thing"),
        "hottub" => (0.65, "mid", "thing"),
        "crane" => (0.6, "back", "thing"),
        "billboard" => (0.9, "edge", "thing"),
        "atm" => (0.3, "front", "thing"),
        "money" => (0.65, "front", "thing"),
        "person" => (0.25, "front", "living"),
        "crowd" => (0.85, "front", "living"),
        "dog" => (0.3, "front", "living"),
        "cow" => (0.55, "mid", "living"),
        "robot" => (0.3, "front", "living"),
        _ => (0.5, "any", "thing"),
    }
}

/// `z2`: floors a building rises in.
fn floors(e: &str) -> f32 {
    match e {
        "house" | "cabin" | "shop" | "warehouse" | "barn" => 2.0,
        "mansion" | "factory" => 3.0,
        "office" => 5.0,
        "tower" => 9.0,
        "castle" => 4.0,
        "garage" | "shed" => 1.0,
        _ => 0.0,
    }
}
/// `sU`: seconds a building takes to rise.
fn rise_secs(e: &str) -> f32 {
    let f = floors(e);
    if f > 0.0 { (0.5 + f * 0.28).min(3.0) } else { 0.0 }
}

const UNDER: [&str; 11] = ["basement", "pool", "pond", "well", "pipe", "cable", "septic", "tunnel", "bunker", "cave", "water"];
const ACTIONS: [&str; 17] = ["mow", "rain", "snow", "storm", "fire", "flood", "drain", "grow", "clear", "night", "day", "launch", "quake", "tornado", "meteor", "erupt", "tsunami"];

#[derive(Clone, Debug)]
struct Tok {
    kind: &'static str,
    name: String,
    count: usize,
    remove: bool,
}

/// `Pu(visual)`: "shop+person*2", "-car", "mow" → pieces, underground builds and actions.
fn parse_things(e: &str) -> Vec<Tok> {
    let mut t = vec![];
    for n in e.to_lowercase().split('+') {
        let mut s = n.trim().to_string();
        if s.is_empty() {
            continue;
        }
        let remove = s.starts_with('-');
        if remove {
            s = s[1..].trim().to_string();
        }
        let mut count = 1;
        if let Some(p) = s.find(['*', 'x']).filter(|&p| p > 0) {
            let (a, b) = (s[..p].trim(), s[p + 1..].trim());
            if a.chars().all(|c| c.is_ascii_lowercase()) && !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()) {
                count = b.parse::<usize>().unwrap_or(1).clamp(1, 24);
                s = a.to_string();
            }
        }
        if s == "all" && remove {
            t.push(Tok { kind: "piece", name: s, count: 1, remove: true });
        } else if is_piece(&s) {
            t.push(Tok { kind: "piece", name: s, count, remove });
        } else if UNDER.contains(&s.as_str()) {
            t.push(Tok { kind: "under", name: s, count: 1, remove });
        } else if ACTIONS.contains(&s.as_str()) {
            t.push(Tok { kind: "action", name: s, count: 1, remove: false });
        }
    }
    t
}

fn tag<'a>(b: &'a Beat, key: &str) -> Option<&'a str> {
    b.tags.iter().find_map(|t| t.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
}

// ───────────────────────────── plan (`Efe`) ─────────────────────────────

#[derive(Clone, Debug)]
struct Placed {
    id: usize,
    name: String,
    x: f32,
    z: f32,
    ry: f32,
    r: f32,
    add: f32,
    del: f32,
    n: usize,
    text: String,
    wr: f32,
    launch: f32,
    tilt: f32,
    tilt_at: f32,
}

struct Wild {
    name: &'static str,
    x: f32,
    z: f32,
    ry: f32,
    th: f32,
    s: f32,
}

struct UnderItem {
    item: String,
    start: f32,
    beat: usize,
}

struct Plan {
    placed: Vec<Placed>,
    wild: Vec<Wild>,
    under: Vec<UnderItem>,
    first_of: Vec<Option<usize>>,
    tall_at: Vec<f32>,
    quakes: Vec<(f32, f32)>,
}

/// `YI`: lawn spots the underground builds keep clear.
const KEEP_CLEAR: [(&str, [f32; 3]); 4] = [("pool", [2.2, 2.35, 1.7]), ("pond", [-3.1, 3.0, 1.35]), ("well", [0.0, 3.4, 0.6]), ("bunker", [-1.0, 3.2, 0.5])];

fn zone_pos(z: &str) -> [f32; 2] {
    match z {
        "back" => [0.0, -2.4],
        "mid" => [0.0, 0.2],
        "front" => [0.2, 2.5],
        "edge" => [0.0, 0.0],
        _ => [0.0, 0.3],
    }
}
fn at_pos(a: &str) -> Option<[f32; 2]> {
    Some(match a {
        "left" => [-3.0, 0.2],
        "right" => [3.0, 0.2],
        "back" => [0.0, -2.6],
        "front" => [0.0, 2.6],
        "center" => [0.0, 0.0],
        _ => return None,
    })
}

fn plan(e: &[Beat], sign: &str) -> Plan {
    let mut h: Vec<Placed> = vec![];
    let mut under: Vec<UnderItem> = vec![];
    let mut first_of = vec![None; e.len()];
    let mut quakes = vec![];
    let mut keep: Vec<[f32; 3]> = vec![];
    let mut pool = false;
    let mut counts: std::collections::HashMap<String, usize> = Default::default();
    let mut g = 0usize;
    for x in e {
        for k in parse_things(&x.visual) {
            if k.kind != "under" || k.remove {
                continue;
            }
            if k.name == "pool" {
                pool = true;
            }
            if let Some((_, s)) = KEEP_CLEAR.iter().find(|(n, _)| *n == k.name && *n != "pool") {
                if !keep.contains(s) {
                    keep.push(*s);
                }
            }
        }
    }
    for (k, x) in e.iter().enumerate() {
        let at = tag(x, "at").unwrap_or("");
        let text = tag(x, "text").unwrap_or("").replace('_', " ").trim().to_string();
        let mut a_idx = 0;
        let toks = parse_things(&x.visual);
        for j in &toks {
            if j.kind == "under" && !j.remove {
                if !under.iter().any(|u| u.item == j.name) {
                    under.push(UnderItem { item: j.name.clone(), start: x.start, beat: k });
                }
                continue;
            }
            if j.kind != "piece" {
                continue;
            }
            if j.remove {
                for z in 0..j.count {
                    let alive: Vec<usize> = (0..h.len()).filter(|&i| h[i].del == f32::INFINITY && (j.name == "all" || h[i].name == j.name)).collect();
                    if j.name == "all" {
                        for (w, &i) in alive.iter().enumerate() {
                            h[i].del = x.start + 0.1 + w as f32 * 0.05;
                        }
                        break;
                    }
                    if let Some(&i) = alive.last() {
                        h[i].del = x.start + 0.1 + z as f32 * 0.12;
                    }
                }
                continue;
            }
            let (lr, lzone, lkind) = yo(&j.name);
            for _ in 0..j.count {
                let alive: Vec<&Placed> = h.iter().filter(|p| p.del == f32::INFINITY).collect();
                let gp = at_pos(at).unwrap_or(zone_pos(lzone));
                let same: Vec<&Placed> = alive.iter().copied().filter(|p| p.name == j.name).collect();
                let mut best: Option<[f32; 2]> = None;
                let mut bv = f32::INFINITY;
                for pass in 0..2 {
                    if best.is_some() {
                        break;
                    }
                    let gap = if pass == 0 { 0.12 } else { -0.25 };
                    let mut ex = -RS + lr + 0.1;
                    while ex <= RS - lr - 0.1 {
                        let mut bz = -XN + lr + 0.1;
                        while bz <= XN - lr - 0.1 {
                            let mut ok = alive.iter().all(|p| (p.x - ex).hypot(p.z - bz) >= p.r + lr + gap);
                            ok &= keep.iter().all(|[a, b, r]| (a - ex).hypot(b - bz) >= r + lr);
                            if pool && ex > 0.65 - lr && ex < 3.75 + lr && bz > 0.6 - lr {
                                ok = false;
                            }
                            if ok {
                                let mut d = if lzone == "edge" && at.is_empty() {
                                    (RS - ex.abs()).min(XN - bz.abs()) * 1.4 + (bz + 1.0).abs() * 0.15
                                } else {
                                    (ex - gp[0]).hypot((bz - gp[1]) * 1.2)
                                };
                                if !same.is_empty() && at.is_empty() {
                                    d += same.iter().map(|p| (p.x - ex).hypot(p.z - bz)).fold(f32::INFINITY, f32::min) * 0.35;
                                }
                                d += lt(ex * 13.7 + bz * 7.1 + g as f32) * 0.5;
                                if d < bv {
                                    bv = d;
                                    best = Some([ex, bz]);
                                }
                            }
                            bz += 0.25;
                        }
                        ex += 0.25;
                    }
                }
                let [re, ge] = best.unwrap_or([
                    (gp[0] + (lt(g as f32) - 0.5) * 2.0).clamp(-RS + lr, RS - lr),
                    (gp[1] + (lt(g as f32 + 1.0) - 0.5) * 2.0).clamp(-XN + lr, XN - lr),
                ]);
                let cnt = counts.entry(j.name.clone()).or_insert(0);
                let n = *cnt;
                *cnt += 1;
                let ry = match lkind {
                    "plant" | "living" => lt(g as f32 * 3.0) * PI * 2.0,
                    "vehicle" => (lt(g as f32) - 0.5) * 0.6,
                    _ => {
                        if j.name == "fence" {
                            if re.abs() > RS - 1.4 && ge.abs() < XN - 1.4 { PI / 2.0 } else { 0.0 }
                        } else {
                            -(re * 0.08).clamp(-0.5, 0.5)
                        }
                    }
                };
                let ptext = if ["sign", "billboard", "shop", "tower", "office"].contains(&j.name.as_str()) {
                    if !text.is_empty() { text.clone() } else if j.name == "sign" || j.name == "billboard" { sign.to_string() } else { String::new() }
                } else {
                    String::new()
                };
                let p = Placed {
                    id: g,
                    name: j.name.clone(),
                    x: re,
                    z: ge,
                    ry,
                    r: lr,
                    add: x.start + 0.15 + a_idx as f32 * 0.14,
                    del: f32::INFINITY,
                    n,
                    text: ptext,
                    wr: 0.0,
                    launch: f32::INFINITY,
                    tilt: 0.0,
                    tilt_at: 0.0,
                };
                g += 1;
                a_idx += 1;
                if first_of[k].is_none() {
                    first_of[k] = Some(h.len());
                }
                h.push(p);
            }
        }
        let acts: Vec<&str> = toks.iter().filter(|t| t.kind == "action").map(|t| t.name.as_str()).collect();
        if acts.is_empty() {
            continue;
        }
        let on = tag(x, "on");
        let dur = x.dur;
        let alive_at = |h: &Vec<Placed>, t: f32| -> Vec<usize> { (0..h.len()).filter(|&i| h[i].add <= t && h[i].del > t).collect() };
        if acts.contains(&"launch") {
            let t = x.start + 1.2;
            let al: Vec<usize> = alive_at(&h, t).into_iter().rev().collect();
            let pick = on.and_then(|o| al.iter().copied().find(|&i| h[i].name == o && h[i].name == "rocket" && h[i].launch == f32::INFINITY))
                .or_else(|| al.iter().copied().find(|&i| h[i].name == "rocket" && h[i].launch == f32::INFINITY));
            if let Some(i) = pick {
                h[i].launch = (x.start + 0.3).max(h[i].add + 0.9);
            }
        }
        if acts.contains(&"quake") {
            let q = (x.start + 0.1, (dur - 0.1).min(2.6).max(0.8));
            quakes.push(q);
            for i in alive_at(&h, q.0) {
                if yo(&h[i].name).2 == "building" && h[i].tilt == 0.0 {
                    let id = h[i].id as f32;
                    h[i].tilt = (if lt(id + 40.0) > 0.5 { 1.0 } else { -1.0 }) * (0.03 + lt(id + 41.0) * 0.03);
                    h[i].tilt_at = q.0;
                }
            }
        }
    }
    for xi in 0..h.len() {
        let x = &h[xi];
        if yo(&x.name).2 != "living" || x.name == "crowd" {
            continue;
        }
        let mut k: f32 = match x.name.as_str() {
            "dog" => 0.5,
            "cow" => 0.3,
            _ => 0.35,
        };
        for (si, s) in h.iter().enumerate() {
            if si != xi && s.add < x.del && s.del > x.add {
                k = k.min((s.x - x.x).hypot(s.z - x.z) - s.r - x.r);
            }
        }
        let wr = k.min(RS - x.x.abs() - x.r).min(XN - x.z.abs() - x.r).max(0.0);
        h[xi].wr = wr;
    }
    let mut wild = vec![];
    for x in 0..60 {
        if wild.len() >= 18 {
            break;
        }
        let xf = x as f32;
        let k = (lt(xf * 7.0 + 1.0) - 0.5) * (RS * 2.0 - 1.2);
        let s = (lt(xf * 7.0 + 2.0) - 0.5) * (XN * 2.0 - 1.2);
        if h.iter().any(|a| (a.x - k).hypot(a.z - s) < a.r + 0.45)
            || wild.iter().any(|a: &Wild| (a.x - k).hypot(a.z - s) < 1.0)
            || KEEP_CLEAR.iter().any(|(_, a)| (a[0] - k).hypot(a[1] - s) < a[2] + 0.3)
        {
            continue;
        }
        let t = lt(xf + 50.0);
        wild.push(Wild {
            name: if t < 0.5 { "tree" } else if t < 0.75 { "pine" } else { "bush" },
            x: k,
            z: s,
            ry: lt(xf) * 6.0,
            th: 1.5 + lt(xf + 77.0) * 2.0,
            s: 0.8 + lt(xf + 3.0) * 0.5,
        });
    }
    let tall_at = e
        .iter()
        .map(|x| {
            let k = x.start + x.dur;
            h.iter().filter(|t| t.add <= k && t.del > k).map(|t| piece_height(&t.name)).fold(0.0, f32::max)
        })
        .collect();
    Plan { placed: h, wild, under, first_of, tall_at, quakes }
}

// ───────────────────────────── environment (`Nfe`) ─────────────────────────────

#[derive(Clone, Copy)]
struct Key {
    t: f32,
    dur: f32,
    v: f32,
}

/// `Xl(keys, t, base)`: step through eased keyframes.
fn keyed(e: &[Key], t: f32, base: f32) -> f32 {
    let mut s = base;
    for (i, a) in e.iter().enumerate() {
        if a.t > t {
            break;
        }
        let r = if i + 1 < e.len() { t.min(e[i + 1].t) } else { t };
        s = lerp(s, a.v, ease_in_out(progress(r, a.t, a.dur)));
    }
    s
}

#[derive(Clone, Copy, Default)]
struct Env {
    age: f32,
    age_moving: f32,
    night: f32,
    dusk: f32,
    snow: f32,
    autumn: f32,
    winter: f32,
    spring: f32,
    wet: f32,
    rain: f32,
    storm: bool,
    flood: f32,
    grow: f32,
    grass: f32,
}

struct Fire {
    start: f32,
    dur: f32,
    target: usize,
}

fn environment(e: &[Beat], plan: &Plan, f: &Frame, s: f32, set: &str) -> (Env, Vec<Fire>, Vec<f32>) {
    let (mut age, mut night, mut dusk, mut autumn, mut winter, mut spring, mut snow, mut flood, mut grow, mut grass) =
        (vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
    let mut fires = vec![];
    let mut clear_at = vec![];
    let (mut rain, mut storm, mut wet, mut moving) = (0.0f32, false, 0.0f32, 0.0f32);
    let sky = f.text("sky");
    let season = f.text("season");
    for m in e {
        let st = m.start;
        let acts: Vec<String> = parse_things(&m.visual).into_iter().filter(|t| t.kind == "action").map(|t| t.name).collect();
        let has = |n: &str| acts.iter().any(|a| a == n);
        for n in &m.tags {
            if let Some(v) = n.strip_prefix("age=") {
                let ev: f32 = v.parse().unwrap_or(0.0);
                let j = (m.dur * 0.75).min(2.4);
                age.push(Key { t: st, dur: j, v: (1.0 + ev).log10() });
                if s >= st && s < st + j {
                    moving = (PI * progress(s, st, j)).sin();
                }
                if ev >= 5.0 {
                    grass.push(Key { t: st, dur: j, v: 0.45 });
                }
            }
            if let Some(v) = n.strip_prefix("sky=") {
                night.push(Key { t: st, dur: 1.2, v: if v == "night" { 1.0 } else { 0.0 } });
                dusk.push(Key { t: st, dur: 1.2, v: if v == "dusk" { 1.0 } else { 0.0 } });
            }
            if let Some(v) = n.strip_prefix("season=") {
                winter.push(Key { t: st, dur: 1.2, v: if v == "winter" { 1.0 } else { 0.0 } });
                autumn.push(Key { t: st, dur: 1.2, v: if v == "autumn" || v == "fall" { 1.0 } else { 0.0 } });
                spring.push(Key { t: st, dur: 1.2, v: if v == "spring" { 1.0 } else { 0.0 } });
                snow.push(Key { t: st, dur: 1.5, v: if v == "winter" { 1.0 } else { 0.0 } });
            }
            if n == "grass=long" {
                grass.push(Key { t: st, dur: 1.4, v: 0.42 });
            }
            if n == "grass=short" {
                grass.push(Key { t: st, dur: 0.8, v: 0.0 });
            }
        }
        if has("night") {
            night.push(Key { t: st, dur: 1.4, v: 1.0 });
            dusk.push(Key { t: st, dur: 1.4, v: 0.0 });
        }
        if has("day") {
            night.push(Key { t: st, dur: 1.4, v: 0.0 });
            dusk.push(Key { t: st, dur: 1.4, v: 0.0 });
        }
        if has("snow") {
            snow.push(Key { t: st, dur: m.dur * 0.85, v: 1.0 });
        }
        if has("clear") {
            snow.push(Key { t: st, dur: 1.2, v: 0.0 });
            flood.push(Key { t: st, dur: 1.2, v: -0.3 });
            clear_at.push(st);
        }
        if has("flood") || has("tsunami") {
            flood.push(Key { t: st + 0.2, dur: m.dur * 0.8, v: 0.9 });
        }
        if has("drain") {
            flood.push(Key { t: st, dur: m.dur * 0.8, v: -0.3 });
        }
        if has("grow") {
            grow.push(Key { t: st, dur: m.dur * 0.8, v: 1.0 });
            grass.push(Key { t: st, dur: m.dur * 0.8, v: 0.5 });
        }
        if has("mow") {
            // NOTE: the mower's stripe-by-stripe pass is simplified to the grass going short over the line.
            grass.push(Key { t: st + 0.3, dur: m.dur * 0.8, v: 0.0 });
        }
        if has("rain") || has("storm") {
            if s >= st && s < st + m.dur {
                rain = progress(s, st, 0.6).min(1.0) * (1.0 - progress(s, st + m.dur - 0.4, 0.4));
                storm = has("storm");
            }
            if s >= st {
                wet = wet.max(if s < st + m.dur { progress(s, st, 1.5) } else { 1.0 - progress(s, st + m.dur, 3.0) });
            }
        }
        if has("fire") {
            let al: Vec<&Placed> = plan.placed.iter().filter(|l| l.add <= st + 1.2 && l.del > st).collect();
            let on = tag(m, "on");
            let j = on
                .and_then(|o| al.iter().rev().find(|l| l.name == o))
                .or_else(|| al.iter().rev().find(|l| yo(&l.name).2 == "building"))
                .or(al.last());
            if let Some(j) = j {
                fires.push(Fire { start: st, dur: m.dur, target: j.id });
            }
        }
    }
    flood.sort_by(|a, b| a.t.total_cmp(&b.t));
    let b = |k: bool| if k { 1.0 } else { 0.0 };
    let grass_base = if f.text("grass") == "long" { 0.42 } else { 0.0 };
    (
        Env {
            age: 10f32.powf(keyed(&age, s, 0.0)) - 1.0,
            age_moving: moving,
            night: keyed(&night, s, b(sky == "night")),
            dusk: keyed(&dusk, s, b(sky == "dusk")),
            snow: b(set == "snow").max(keyed(&snow, s, b(season == "winter"))),
            autumn: keyed(&autumn, s, b(season == "autumn" || season == "fall")),
            winter: keyed(&winter, s, b(season == "winter")),
            spring: keyed(&spring, s, b(season == "spring")),
            wet,
            rain,
            storm,
            flood: keyed(&flood, s, -0.3),
            grow: keyed(&grow, s, 0.0),
            grass: keyed(&grass, s, grass_base),
        },
        fires,
        clear_at,
    )
}

// ───────────────────────────── weathering (`ZI`) ─────────────────────────────

/// `ZI(obj, env, burn, t)`: age, seasons, weather and fire on a piece's materials and parts.
fn weather(sc: &mut Scene, p: &Piece2, name: &str, env: &Env, burn: f32) {
    let i = (1.0 + env.age).log10();
    let (_, _, a) = yo(name);
    let r = a == "building";
    let o = if r { clamp01(i / 2.2) * 0.55 } else { clamp01(i / 1.8) * 0.6 };
    let l = if r || a == "thing" { clamp01((i - 1.4) / 1.2) * 0.5 } else { 0.0 };
    let c = clamp01((i - 0.8) / 1.0);
    let h = clamp01((i - 1.3) / 0.5);
    let col = |s: &str| Color::css(s);
    for mr in &p.mats {
        let g = mr.role;
        let mut w = mr.base;
        if g == "fire" || g == "water" {
            continue;
        }
        if ["wall", "wood", "roof", "stone", "cloth"].contains(&g) {
            w = w.lerp(col("#8B8072"), o);
        }
        if ["wall", "stone", "roof", "wood"].contains(&g) {
            w = w.lerp(col("#4F7F3A"), l);
        }
        if g == "metal" || g == "paint" {
            w = w.lerp(col("#8A4B2A"), c * if g == "paint" { 0.85 } else { 0.7 });
        }
        if g == "glass" || g == "light" {
            w = w.lerp(col("#2E3236"), h * 0.8);
        }
        if g == "leaf" {
            w = w.lerp(col("#D9822B"), env.autumn * 0.85);
            w = w.lerp(col("#8ED16A"), env.spring * 0.35);
        }
        if burn > 0.0 {
            w = w.lerp(col("#2A2522"), burn * 0.9);
        }
        if env.snow > 0.0 && (g == "roof" || g == "leaf") {
            w = w.lerp(col("#F4F8FC"), env.snow * if name == "pine" { 0.4 } else { 0.8 });
        }
        if env.wet > 0.0 {
            w = w.lerp(col("#3A3A44"), env.wet * 0.12);
        }
        let m = sc.mat_mut(mr.m);
        m.color = w;
        if g == "light" {
            m.emissive_intensity = (env.night * 1.3 + env.dusk * 0.5) * (1.0 - h) * (1.0 - burn);
        }
    }
    for &lf in &p.leaves {
        sc[lf].scale = Vec3::splat((1.0 - env.winter * if name == "pine" { 0.0 } else { 0.9 }).max(0.001));
    }
    let u = (if r { clamp01((i - 1.85) / 0.7) } else if a == "thing" || a == "vehicle" { clamp01((i - 2.0) / 0.8) } else { 0.0 })
        .max(if burn > 0.7 { (burn - 0.7) * 2.0 } else { 0.0 });
    for &rf in &p.roofs {
        sc[rf].visible = u < 0.97;
        sc[rf].scale.y *= (1.0 - u * 0.9).max(0.001);
    }
    let f = if r { clamp01((i - 2.5) / 1.2) } else if a == "thing" || a == "vehicle" { clamp01((i - 1.9) / 1.2) } else { 0.0 };
    sc[p.body].scale.y = lerp(1.0, 0.1, ease_in_out(f)) * (1.0 - burn * 0.12);
    let rz = if a == "plant" { sc[p.body].rotation.z } else { 0.0 };
    sc[p.body].rotation.z = rz + f * 0.08;
    if let Some(md) = p.mound {
        let pm = if r { clamp01((i - 2.8) / 0.9) } else { clamp01((i - 2.2) / 1.0) * 0.6 };
        sc[md].visible = pm > 0.01;
        sc[md].scale.y = (pm * if r { 1.25 } else { 0.4 }).max(0.001);
        if let Some(mm) = sc[md].material() {
            sc.mat_mut(mm).color = col("#8D8778").lerp(col("#5C8B44"), clamp01((i - 3.2) / 0.7));
        }
    }
}

/// A built piece: root (placement), body (the builder's group), parts.
struct Piece2 {
    root: NodeId,
    body: NodeId,
    mats: Vec<pieces::MatRole>,
    roofs: Vec<NodeId>,
    leaves: Vec<NodeId>,
    extra: Vec<NodeId>,
    mound: Option<NodeId>,
    top: f32,
}

/// `yM(name, n, text)`
fn make_piece(sc: &mut Scene, name: &str, n: usize, text: &str, t: f32) -> Piece2 {
    let root = sc.root();
    let r = sc.group(root);
    let mut p = Piece::new(sc, r, t, text);
    build(&mut p, name, n);
    let (body, mats, roofs, leaves, extra, h) = (p.g, p.mats, p.roofs, p.leaves, p.extra, p.h);
    let (rr, _, kind) = yo(name);
    let mound = if kind == "building" || kind == "vehicle" || ["crane", "windmill", "rocket"].contains(&name) {
        let m = sc.material(Material::standard(Color::css("#8D8778")).roughness(1.0).flat());
        let o = sc.mesh(r, Arc::new(Geometry::icosahedron(1.0, 1)), m);
        sc[o].scale = vec3(rr * 0.85, 0.001, rr * 0.7);
        sc[o].cast_shadow = true;
        sc[o].receive_shadow = true;
        sc[o].visible = false;
        Some(o)
    } else {
        None
    };
    Piece2 { root: r, body, mats, roofs, leaves, extra, mound, top: h }
}

// ───────────────────────────── counter (`Lfe`) ─────────────────────────────

/// `tR`: a signed number from a counter cell ("$45,000", "-3k", "1.2 million").
fn cell_number(e: &str) -> Option<f64> {
    let stripped: String = e.chars().filter(|c| !c.is_whitespace()).collect();
    let mut n = super::cutaway::first_number(&stripped, false)?;
    let ch: Vec<char> = e.chars().collect();
    let neg = (0..ch.len()).any(|i| {
        if ch[i] != '-' {
            return false;
        }
        let mut j = i + 1;
        while j < ch.len() && ch[j].is_whitespace() {
            j += 1;
        }
        if j < ch.len() && "$€£".contains(ch[j]) {
            j += 1;
        }
        while j < ch.len() && ch[j].is_whitespace() {
            j += 1;
        }
        j < ch.len() && ch[j].is_ascii_digit()
    });
    if neg {
        n = -n;
    }
    if digit_then(e, 'k') {
        n *= 1e3;
    }
    let mil = ["m", "mil", "million"].iter().any(|w| digit_then_word(e, w));
    let dim = ["deep", "tall", "high", "long", "wide", "down", "up"].iter().any(|d| digit_then_word(e, &format!("m {d}")) || digit_then_word(e, &format!("m{d}")));
    if mil && !dim {
        n *= 1e6;
    }
    if ["b", "bn", "billion"].iter().any(|w| digit_then_word(e, w)) {
        n *= 1e9;
    }
    n.is_finite().then_some(n)
}

/// `nR`: 1.2B, 45M, 12,000.
fn short_number(e: f64) -> String {
    let t = e.abs();
    if t >= 1e9 {
        let s = kit::to_fixed(e / 1e9, if t >= 1e10 { 0 } else { 1 });
        s.strip_suffix(".0").map(String::from).unwrap_or(s) + "B"
    } else if t >= 1e7 {
        format!("{}M", kit::to_fixed(e / 1e6, 0))
    } else {
        locale_int(e)
    }
}

struct Counter {
    txt: String,
    v: f64,
    max: f64,
}

fn counter(e: &[Beat], t: usize, n: f32, mode: &str) -> Option<Counter> {
    let mut i = 0.0f64;
    let mut a = 0.0f64;
    for y in e {
        if let Some(b) = cell_number(&y.b) {
            i = i.max(b.abs());
            a += b;
        }
    }
    let (mut r, mut o, mut l, mut c, mut h, mut u) = (0.0f64, false, None::<f64>, None::<f64>, String::new(), 0.0f32);
    for b in e.iter().take(t + 1) {
        if let Some(v) = cell_number(&b.b) {
            o = true;
            c = l;
            l = Some(v);
            h = b.b.clone();
            u = b.start;
            r += v * ease_out(clamp01((n - b.start - 0.3) / 0.9)) as f64;
        }
    }
    if !o {
        return None;
    }
    if mode == "total" {
        let d = if e.iter().any(|b| b.b.contains('$')) { "$" } else { "" };
        return Some(Counter { txt: format!("{}{d}{}", if r < 0.0 { "-" } else { "" }, short_number(r.abs())), v: r, max: a.abs().max(i) });
    }
    let f = h.trim();
    let digits = f.chars().all(|c| c.is_ascii_digit()) && (3..=5).contains(&f.len());
    let year = {
        let ch: Vec<char> = f.chars().collect();
        (0..ch.len()).any(|k| {
            (k == 0 || !ch[k - 1].is_ascii_digit())
                && k + 4 <= ch.len()
                && (ch[k] == '1' || ch[k] == '2')
                && ch[k + 1..k + 4].iter().all(|c| c.is_ascii_digit())
                && (k + 4 == ch.len() || !(ch[k + 4].is_ascii_digit() || ch[k + 4] == ','))
        })
    };
    let lower = f.to_lowercase();
    let yr = lower.strip_prefix("year").or_else(|| lower.strip_prefix("yr")).is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit()));
    let p = digits || year || yr;
    let from = c.unwrap_or(if p { l.unwrap_or(0.0) } else { 0.0 });
    let m = from + (l.unwrap_or(0.0) - from) * ease_out(clamp01((n - u - 0.15) / 1.1)) as f64;
    let w = if p { format!("{}", (m + 0.5).floor()) } else { short_number(m.abs()) };
    // Keep the cell's words around the number ("Year 2" → "Year 10", "+12 staff").
    let ch: Vec<char> = f.chars().collect();
    let txt = match ch.iter().position(|c| c.is_ascii_digit()) {
        Some(d) => {
            let mut pre_end = d;
            let mut cur = String::new();
            if pre_end > 0 && "$€£".contains(ch[pre_end - 1]) {
                cur = ch[pre_end - 1].to_string();
                pre_end -= 1;
            }
            if pre_end > 0 && ch[pre_end - 1] == '-' {
                pre_end -= 1;
            }
            let pre: String = ch[..pre_end].iter().collect();
            let mut k = d;
            while k < ch.len() && (ch[k].is_ascii_digit() || ch[k] == ',' || ch[k] == '.') {
                k += 1;
            }
            let rest: String = ch[k..].iter().collect();
            let rl = rest.trim_start().to_lowercase();
            let unit = ["billion", "million", "mil", "bn", "k", "m", "b"].iter().find(|u| {
                rl.starts_with(**u) && !rl[u.len()..].starts_with(|c: char| c.is_ascii_alphanumeric())
                    && !(**u == "m" && ["deep", "tall", "high", "long", "wide", "down", "up"].iter().any(|x| rl[1..].trim_start().starts_with(x)))
            });
            let suffix = match unit {
                Some(u) => rest.trim_start()[u.len()..].to_string(),
                None => rest,
            };
            format!("{}{pre}{cur}{w}{suffix}", if m < 0.0 { "-" } else { "" })
        }
        None => w,
    };
    Some(Counter { txt, v: m, max: i })
}

// ───────────────────────────── camera (`CW` / `JI`) ─────────────────────────────

fn wide_pose(p: &Plan, t: usize) -> Pose {
    if !p.under.is_empty() {
        return Pose { yaw: 30.0, pitch: 24.0, dist: 42.0, at: [0.0, -3.2, 0.0] };
    }
    let n = p.tall_at.get(t).copied().unwrap_or(1.0);
    Pose { yaw: 30.0, pitch: 25.0, dist: 41.0 + (n - 2.6).max(0.0) * 2.2, at: [0.0, -2.4 + n.min(7.0) * 0.45, 0.0] }
}

fn beat_pose(p: &Plan, beats: &[Beat], n: usize) -> Pose {
    let s = &beats[n];
    let a = wide_pose(p, n);
    match s.tag_value("cam").unwrap_or("") {
        "top" => Pose { yaw: 20.0, pitch: 60.0, dist: 36.0, at: [0.0, -1.5, 0.4] },
        "front" => Pose { yaw: 0.0, pitch: 10.0, dist: 36.0, at: [0.0, if p.under.is_empty() { -1.4 } else { -3.4 }, 0.0] },
        "low" => Pose { yaw: 24.0, pitch: 5.0, dist: 26.0, at: [0.0, 1.2, 0.5] },
        "orbit" => {
            let mut i = n;
            while i > 0 && beats[i - 1].has_tag("cam=orbit") {
                i -= 1;
            }
            Pose { yaw: a.yaw - (n - i + 1) as f32 * 50.0, ..a }
        }
        "close" => {
            let on = tag(s, "on");
            let c = on
                .and_then(|l| p.placed.iter().rev().find(|u| u.name == l && u.add <= s.start + 0.5 && u.del > s.start))
                .or_else(|| p.first_of[n].map(|i| &p.placed[i]));
            if let Some(c) = c {
                let u = piece_height(&c.name);
                return Pose {
                    yaw: 22.0 + if c.x > 2.0 { -12.0 } else if c.x < -2.0 { 12.0 } else { 0.0 },
                    pitch: 22.0,
                    dist: 19.0f32.max(13.0 + c.r * 3.2 + u * 2.4),
                    at: [c.x * 0.8, u * 0.4 - 0.6, c.z * 0.8],
                };
            }
            if let Some(h) = p.under.iter().find(|u| u.beat == n) {
                let u = under_pos(&h.item).unwrap();
                return Pose {
                    yaw: 18.0,
                    pitch: if u[1] > 0.0 { 28.0 } else { 12.0 },
                    dist: 30.0,
                    at: [u[0] * 0.7, (if u[1] > 0.0 { u[1] * 0.5 } else { u[1] }) - 1.2, if u[2] > 3.0 { 2.0 } else { u[2] }],
                };
            }
            a
        }
        _ => a,
    }
}

fn sky_stops(k: &str) -> [&'static str; 3] {
    match k {
        "dusk" => ["#2E2A6B", "#B65B7A", "#FFB27A"],
        "night" => ["#060A22", "#16204E", "#2B3570"],
        "space" => ["#020309", "#070B1C", "#10152E"],
        "studio" => ["#F2F3F6", "#E1E4EA", "#CDD2DB"],
        _ => ["#7EC8F7", "#CDEBFF", "#F4FAFF"],
    }
}

/// `Ql(a, b, t)`: mix two hex colours in linear space (three's Color.lerp).
fn ql(a: &str, b: &str, t: f32) -> String { format!("#{:06x}", Color::css(a).lerp(Color::css(b), clamp01(t)).to_hex()) }

/// `Bfe(beats, slot)`: with two blocks, lines aimed at the other block change nothing here.
fn beats_for_slot(n: &[Beat], slot: u8) -> Vec<Beat> {
    if slot == 0 {
        return n.to_vec();
    }
    n.iter()
        .map(|b| {
            let s = if b.has_tag("block=2") { 2 } else if b.has_tag("block=1") { 1 } else { 0 };
            if s == 0 || s == slot {
                b.clone()
            } else {
                let mut c = b.clone();
                c.visual = String::new();
                c.a = String::new();
                c.b = String::new();
                c.tags.retain(|t| !is_diorama_tag(t));
                c
            }
        })
        .collect()
}

fn is_diorama_tag(t: &str) -> bool {
    ["cam=", "age=", "season=", "sky=", "grass=", "at=", "on=", "block=", "text="].iter().any(|p| t.starts_with(p))
}

// ───────────────────────────── one block (`zfe`) ─────────────────────────────

#[derive(Clone, Copy)]
struct Area {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    slot: u8,
}

/// Draws one block; returns whether the frame is light (day sky).
fn draw_block(e: &mut Canvas, f: &Frame, n: &[Beat], s: usize, i: f32, a: Area, r: &str, transparent: bool) -> bool {
    let o = &n[s];
    let l = i - o.start;
    let set_name = {
        let v = f.text("set");
        if SETS.contains(&v.as_str()) { v } else { "yard".into() }
    };
    let c = set_name.as_str();
    let h = set_def(c);
    let half = a.h < H;
    let fmul = if half { 0.6 } else { 1.0 };
    let p = if half { a.h / H / fmul } else { 1.0 };
    let gl_h = if half { js_round(GL_W as f32 * a.h / a.w) as u32 } else { super::cutaway::GL_H };
    let sign = f.text("sign_text").trim().to_string();
    let x = plan(n, &sign);
    let (k, fires, clear_at) = environment(n, &x, f, i, c);
    let sage = (1.0 + k.age).log10();
    let mode = {
        let m = f.text("counter");
        if m.is_empty() { "total".to_string() } else { m }
    };
    let ctr = counter(n, s, i, &mode);
    let money_fill = match &ctr {
        Some(a) if a.max > 0.0 => {
            ((1.0f64 / 14.0).max((a.v.abs() * 0.5 / a.max + (1.0 + a.v.abs()).log10() * 0.5 / (1.0 + a.max).log10()).clamp(0.0, 1.0))) as f32
        }
        _ => 1.0,
    };
    let win = |te: f32, d: f32, fi: f32, fo: f32| if i < te || i > te + d { 0.0 } else { ((i - te) / fi).min(1.0) * (1.0 - progress(i, te + d - fo, fo)) };
    let mut quake = 0.0f32;
    for &(st, d) in &x.quakes {
        quake = quake.max(win(st, d, 0.15, 0.5));
    }
    let storm_dark = k.rain;
    let fire = fires.iter().filter(|t| i >= t.start).last();
    let burn_of = |id: usize| {
        fires.iter().filter(|t| t.target == id && i >= t.start).map(|t| clamp01((i - t.start - 0.3) / (t.dur * 0.85).max(0.8))).fold(0.0, f32::max)
    };

    // Lawn and cut-face textures.
    let mut under_items: Vec<Built> = vec![];
    for u in &x.under {
        if i >= u.start {
            under_items.push(Built { item: u.item.clone(), p: clamp01((i - u.start) / 1.4) });
        }
    }
    let mut top = Canvas::new(VN as u32, MS as u32);
    let lawn = cached(&format!("diorama:lawn:{c}"), || set_lawn(c));
    top.draw_image(&lawn, 0.0, 0.0, VN, MS);
    if c == "beach" {
        top.set_fill_style("#4FB3E0");
        top.begin_path();
        top.move_to(0.0, MS);
        let mut t = 0.0;
        while t <= VN {
            top.line_to(t, pn(2.6) + (t * 0.02 + i * 1.5).sin() * 10.0);
            t += 16.0;
        }
        top.line_to(VN, MS);
        top.fill();
        top.set_stroke_style("rgba(255,255,255,0.8)");
        top.set_line_width(5.0);
        top.begin_path();
        let mut t = 0.0;
        while t <= VN {
            top.line_to(t, pn(2.6) + (t * 0.02 + i * 1.5).sin() * 10.0);
            t += 16.0;
        }
        top.stroke();
    }
    draw_lawn_builds(&mut top, &under_items, i);
    let pe = clamp01((sage - 1.2) / 2.0);
    if pe > 0.0 {
        top.set_fill_style(h.wild);
        for te in 0..70 {
            let tf = te as f32;
            let oe = 20.0 + lt(tf + 3.0) * 70.0;
            top.set_global_alpha(pe * 0.45 * lt(tf + 11.0));
            top.begin_path();
            top.ellipse(lt(tf + 1.0) * VN, lt(tf + 2.0) * MS, oe * 1.3, oe, 0.0, 0.0, PI * 2.0, false);
            top.fill();
        }
        top.set_global_alpha(1.0);
    }
    if k.snow > 0.0 && c != "snow" {
        top.set_fill_style(format!("rgba(244,248,252,{})", k.snow * 0.9));
        top.fill_rect(0.0, 0.0, VN, MS);
    }
    if k.wet > 0.0 {
        top.set_fill_style(format!("rgba(30,40,60,{})", k.wet * 0.18));
        top.fill_rect(0.0, 0.0, VN, MS);
    }
    for te in &fires {
        if i < te.start {
            continue;
        }
        let Some(oe) = x.placed.iter().find(|t| t.id == te.target) else { continue };
        let cl = clear_at.iter().find(|&&t| t > te.start && t <= i);
        let st = clamp01((i - te.start) / te.dur.max(0.8)) * cl.map_or(1.0, |&c| 1.0 - clamp01((i - c) / 1.2));
        if st <= 0.0 {
            continue;
        }
        let c0 = format!("rgba(30,22,18,{})", st * 0.75);
        top.set_fill_style(radial_gradient(ds(oe.x), pn(oe.z), 4.0, ds(oe.x), pn(oe.z), oe.r * 120.0, &[(0.0, c0.as_str()), (1.0, "rgba(30,22,18,0)")]));
        top.fill_rect(0.0, 0.0, VN, MS);
    }
    for &(st, d) in &x.quakes {
        if i >= st {
            cracks(&mut top, st, clamp01((i - st) / (d * 0.7).max(0.6)));
        }
    }
    let mut front = Canvas::new(PI_W as u32, GO as u32);
    draw_cut_face(&mut front, &under_items, i, &set_face(c, PI_W, 1.0));

    // 3D scene.
    let mut sc = Scene::new();
    let root = sc.root();
    let dt = k.night;
    let space = h.sky == Some("space");
    let weather_dark = storm_dark.max(0.0);
    sc.light(root, Light::Hemisphere {
        sky: Color::css("#ffffff"),
        ground: Color::css("#7a5a3a"),
        intensity: lerp(lerp(1.2, 0.95, k.dusk), 0.45, dt) * (1.0 - weather_dark * 0.3) * if space { 0.75 } else { 1.0 },
    });
    let om = k.age_moving * (i * 5.0).sin() * 1.2;
    let sun = sc.light(
        root,
        Light::Directional {
            color: Color::css(&ql(&ql("#FFF3E0", "#FFB27A", k.dusk), "#9FB4FF", dt)),
            intensity: lerp(lerp(2.4, 1.6, k.dusk), 0.9, dt) * (1.0 - weather_dark * 0.5),
            target: Vec3::ZERO,
            shadow: Shadow { map_size: 2048, bias: -0.0008, left: -10.0, right: 10.0, top: 10.0, bottom: -10.0, ..Default::default() },
        },
    );
    sc[sun].position.set(om.cos() * 9.0 - om.sin() * 11.0 * 0.6, 16.0, om.cos() * 11.0 + om.sin() * 9.0 * 0.6);
    sc[sun].cast_shadow = true;
    let side = set_face(c, js_round(PI_W * XN / RS), 2.0);
    let back = set_face(c, PI_W, 3.0);
    let bm = tex_mat(&mut sc, &side, 0.95);
    let tm = tex_mat(&mut sc, &top.pix, 0.9);
    let vm = sc.material(Material::standard(Color::css(if c == "studio" { "#1E2027" } else { "#4A3A2E" })).roughness(1.0));
    let fm = tex_mat(&mut sc, &front.pix, 0.9);
    let km = tex_mat(&mut sc, &back, 0.95);
    add_block(&mut sc, [bm, bm, tm, vm, fm, km]);

    // Pieces.
    struct Shown {
        id: usize,
        x: f32,
        z: f32,
        r: f32,
        s: f32,
        living: bool,
        body_sy: f32,
    }
    let mut shown: Vec<Shown> = vec![];
    for te in &x.placed {
        let (_, _, kind) = yo(&te.name);
        let st = clamp01((i - te.add) / 0.6);
        if st <= 0.0 {
            continue;
        }
        let tt = clamp01((i - te.del) / 0.45);
        let ht = if kind == "living" { clamp01((sage - 1.2) / 0.6) } else { 0.0 };
        let mut xn = ease_out_back(st).max(0.001) * (1.0 - ease_in_out(tt)) * (1.0 - ht);
        let (mut oi, mut li, mut zz, mut xe) = (0.0f32, 1.0 - ease_out(st), 0.0f32, te.ry);
        let mut grow = 1.0f32;
        let rs = rise_secs(&te.name);
        if rs > 0.0 {
            xn = 1.0 - ease_in_out(tt);
            li = 0.0;
            let pt = clamp01((i - te.add) / rs);
            if pt < 1.0 {
                let ge = floors(&te.name);
                let he = pt * ge;
                grow = (he.floor() + ease_in_out(clamp01(he.rem_euclid(1.0) * 1.5))) / ge;
            }
        }
        if kind == "vehicle" && te.name != "rocket" && te.name != "boat" {
            let pt = te.ry.cos();
            let ge = -te.ry.sin();
            let he = edge_dist(te.x, te.z, -pt, -ge, te.r);
            let at = clamp01((i - te.add) / (0.35 + he * 0.22).min(1.2));
            xn = ((i - te.add) / 0.2).min(1.0);
            li = 0.0;
            oi -= pt * he * (1.0 - ease_out(at));
            zz -= ge * he * (1.0 - ease_out(at));
            if i >= te.del {
                let lt2 = clamp01((i - te.del) / 0.9);
                let gt = edge_dist(te.x, te.z, pt, ge, te.r) * lt2 * lt2;
                oi += pt * gt;
                zz += ge * gt;
                xn = if lt2 >= 1.0 { 0.0 } else { ((1.0 - lt2) / 0.25).min(1.0) };
            }
        }
        if kind == "living" && te.name != "crowd" && te.wr > 0.05 {
            let sp = match te.name.as_str() {
                "dog" => 0.9,
                "cow" => 0.25,
                _ => 0.45,
            };
            let pt = i * sp + lt(te.id as f32 * 3.7) * 6.28;
            oi += te.wr * pt.sin();
            zz += te.wr * 0.6 * (pt * 2.0).sin();
            let ge = pt.cos();
            let he = (pt * 2.0).cos() * 1.2;
            xe = if te.name == "dog" || te.name == "cow" { (-he).atan2(ge) } else { ge.atan2(he) };
        }
        if te.name == "boat" {
            li = li.max(k.flood.max(0.0) * 0.9) + (i * 2.0 + te.id as f32).sin() * 0.04;
        }
        if kind == "plant" {
            xn *= 1.0 + clamp01(sage / 2.0) * 0.5 + k.grow * 0.4;
        }
        if xn <= 0.01 {
            continue;
        }
        let pc = make_piece(&mut sc, &te.name, te.n, &te.text, i);
        sc[pc.root].scale = Vec3::splat(xn);
        sc[pc.root].position.set(te.x + oi, li, te.z + zz);
        sc[pc.root].rotation.set(0.0, xe, 0.0);
        let burn = burn_of(te.id);
        weather(&mut sc, &pc, &te.name, &k, burn);
        if grow < 1.0 {
            // NOTE: the JS clipped the building at the rising floor line (clipping planes);
            // here it grows up from the ground floor by floor, with the concrete cap on top.
            sc[pc.body].scale.y *= grow.max(0.001);
            let cm = sc.material(Material::standard(Color::css("#BDB6AA")).roughness(0.9));
            let cap = sc.mesh(pc.root, Arc::new(Geometry::cube(te.r * 1.5, 0.08, te.r * 1.3)), cm);
            sc[cap].position.y = pc.top * grow;
            sc[cap].cast_shadow = true;
        }
        let tilt = if te.tilt != 0.0 && i >= te.tilt_at { te.tilt * ease_in_out(clamp01((i - te.tilt_at) / 1.5)) } else { 0.0 };
        sc[pc.body].rotation.x = tilt
            + quake * if kind == "building" { 0.05 } else { 0.08 } * (i * 38.0 + te.id as f32 * 1.7).sin()
            + if te.name == "boat" { (i * 1.6 + te.id as f32).sin() * 0.06 } else { 0.0 };
        if te.name == "rocket" {
            let (g, flame) = (pc.extra[0], pc.extra[1]);
            let he = i - te.launch;
            if he >= 0.0 {
                let at = clamp01(he / 0.4);
                let lt2 = (he - 0.8).max(0.0);
                sc[flame].scale = vec3(at.max(0.001), (at * (1.0 + (i * 23.0).sin().abs() * 0.5 + lt2 * 0.4)).max(0.001), at.max(0.001));
                sc[g].position.y = lt2 * 2.6 * lt2 + if lt2 > 0.0 { 0.0 } else { (i * 70.0).sin() * 0.03 * at };
                sc[g].visible = sc[g].position.y < 45.0;
            }
        }
        if te.name == "money" {
            let len = pc.extra.len() as f32;
            for (ge, &pt) in pc.extra.iter().enumerate() {
                let he = clamp01(money_fill * len - ge as f32);
                sc[pt].visible = he > 0.02;
                sc[pt].scale.y = he.max(0.001);
            }
        }
        if te.name == "volcano" {
            // Idle glow of the crater (`erupt` animation not ported, see NOTE at the top).
            if let Some(m) = sc[pc.extra[0]].material() {
                sc.mat_mut(m).emissive_intensity = 0.5 + 0.35 * (0.8 + (i * 7.0).sin() * 0.3);
            }
        }
        shown.push(Shown { id: te.id, x: te.x, z: te.z, r: te.r, s: xn, living: kind == "living", body_sy: sc[pc.body].scale.y });
    }
    for te in &x.wild {
        let st = clamp01((sage - te.th) / 0.7) * te.s * (1.0 + clamp01((sage - 3.0) / 1.0) * 0.3);
        if st <= 0.01 {
            continue;
        }
        let pc = make_piece(&mut sc, te.name, 0, "", i);
        sc[pc.root].position.set(te.x, 0.0, te.z);
        sc[pc.root].rotation.y = te.ry;
        sc[pc.root].scale = Vec3::splat(st);
        weather(&mut sc, &pc, te.name, &Env { age: 0.0, ..k }, 0.0);
    }

    // Underground props (well, hatch, pool ladder).
    under_props(&mut sc, &under_items);

    // Grass.
    if h.grass {
        let grass_h = k.grass;
        if grass_h > 0.02 && k.flood <= 0.05 {
            let col = Color::css(h.top).lerp(Color::css("#D9822B"), k.autumn * 0.35).lerp(Color::css("#F4F8FC"), k.snow * 0.85);
            let gm = sc.material(Material::standard(col).roughness(0.9).flat());
            let geo = Arc::new(Geometry::cone(0.06, 1.0, 3).translate(0.0, 0.5, 0.0));
            let gid = sc.instanced_mesh(root, geo, gm, 1500);
            sc[gid].receive_shadow = true;
            for xn in 0..1500 {
                let xf = xn as f32;
                let gx = (lt(xf * 1.7 + 0.3) - 0.5) * (RS * 2.0 - 0.12);
                let gz = (lt(xf * 2.3 + 0.9) - 0.5) * (XN * 2.0 - 0.12);
                let rot = lt(xf * 5.1) * 6.0;
                let mut re = grass_h * (0.75 + lt(xf * 3.3) * 0.5);
                if shown.iter().any(|p| !p.living && (p.x - gx).hypot(p.z - gz) < p.r * 0.75 * p.s.min(1.0)) {
                    re = 0.0;
                }
                if under_items.iter().any(|u| (u.item == "pool" && gx > 0.6 && gx < 3.8 && gz > 0.6) || (u.item == "pond" && ((gx + 3.1) / 1.4).hypot((gz - 3.0) / 1.1) < 1.0)) {
                    re = 0.0;
                }
                let q = Quat::from_euler(Euler::new((i * 1.6 + rot * 3.0).sin() * 0.12 * (1.0 + k.rain * 2.0), rot, 0.0));
                let sv = if re > 0.02 { vec3(1.0, re, 1.0) } else { Vec3::splat(0.001) };
                sc[gid].set_matrix_at(xn, Mat4::compose(vec3(gx, 0.0, gz), q, sv));
            }
        }
    }
    // Flood water.
    if k.flood > -0.02 {
        let te = k.flood + 0.03;
        let wm = sc.material(Material::standard(Color::css("#3A8FD0")).roughness(0.15).opacity(0.62));
        let fl = sc.mesh(root, Arc::new(Geometry::cube(RS * 2.0 + 0.08, 1.0, XN * 2.0 + 0.08)), wm);
        sc[fl].scale.y = te.max(0.01);
        sc[fl].position.y = te / 2.0 - 0.03 + (i * 2.0).sin() * 0.02;
    }
    // Flames on the burning piece.
    let live_fire = fire.filter(|f| i < f.start + f.dur);
    if let Some(ce) = live_fire {
        if let (Some(oe), Some(sh)) = (x.placed.iter().find(|p| p.id == ce.target), shown.iter().find(|p| p.id == ce.target)) {
            let fa = clamp01((i - ce.start) / 0.6) * (1.0 - progress(i, ce.start + ce.dur - 0.5, 0.5));
            if fa > 0.01 {
                let mats = [
                    sc.material(Material::basic(Color::css("#FF7A1A")).opacity(0.92)),
                    sc.material(Material::basic(Color::css("#FFD43B")).opacity(0.9)),
                ];
                let st = piece_height(&oe.name) * sh.body_sy;
                for tt in 0..14 {
                    let tf = tt as f32;
                    let ht = tf / 14.0 * PI * 2.0 + tf;
                    let xr = oe.r * (0.3 + lt(tf + 2.0) * 0.5);
                    let m = sc.mesh(root, Arc::new(Geometry::cone(0.22, 0.8, 6).translate(0.0, 0.4, 0.0)), mats[tt % 2]);
                    sc[m].position.set(oe.x + ht.cos() * xr, st * (0.35 + lt(tf + 9.0) * 0.6), oe.z + ht.sin() * xr * 0.8);
                    sc[m].scale = vec3(
                        fa * (1.0 + lt(tf) * 0.6),
                        fa * (0.8 + (i * (7.0 + tf) + tf).sin().abs() * 0.7) * (1.0 + oe.r * 0.6),
                        fa * (1.0 + lt(tf) * 0.6),
                    );
                }
            }
        }
    }

    // Camera.
    let from = if s > 0 { beat_pose(&x, n, s - 1) } else { wide_pose(&x, 0) };
    let cam_tag = o.tag_value("cam").unwrap_or("");
    let rp = beat_pose(&x, n, s);
    let to = if cam_tag == "orbit" { Pose { yaw: rp.yaw + 50.0, ..rp } } else { rp };
    let mut q = Pose::lerp(&from, &to, ease_in_out(progress(l, 0.0, 0.9)));
    q.dist *= fmul;
    if half {
        q.at[1] += 1.4;
    }
    let fe = if cam_tag == "orbit" { ease_in_out(progress(l, 0.0, o.dur)) * -50.0 } else { 0.0 };
    let ye = (q.yaw + fe + (i * 0.12).sin() * 7.0) * RAD;
    let ue = q.pitch * RAD;
    let je = quake * 0.28;
    let ke = q.at[0] + je * (i * 53.1).sin();
    let ux = q.at[1] + je * 0.6 * (i * 61.7 + 1.0).sin();
    let rt = q.at[2] + je * (i * 47.3 + 2.0).sin();
    let mut cam = PerspectiveCamera::new(30.0, GL_W as f32 / gl_h as f32, 0.5, 300.0);
    cam.position = vec3(ke + ye.sin() * ue.cos() * q.dist, ux + ue.sin() * q.dist, rt + ye.cos() * ue.cos() * q.dist);
    cam.look_at(vec3(ke, ux, rt));
    let area = Rect { x: a.x, y: a.y, w: a.w, h: a.h };
    let ne = |pt: [f32; 3]| project(&cam, pt, area);
    let fill_all = |e: &mut Canvas| e.fill_rect(a.x - a.w, a.y - a.h, a.w * 3.0, a.h * 3.0);

    e.save();
    if half {
        e.begin_path();
        e.rect(a.x, a.y, a.w, a.h);
        e.clip();
    }
    if !transparent {
        let it = h.sky.unwrap_or("day");
        let et = sky_stops(it);
        let we = |te: usize| if h.sky.is_some() { et[te].to_string() } else { ql(&ql(et[te], sky_stops("dusk")[te], k.dusk), sky_stops("night")[te], dt) };
        let ht = k.age_moving * 0.35 * (0.5 + (i * 10.0).sin() * 0.5);
        let (s0, s1, s2) = (ql(&we(0), "#0A0E22", ht), ql(&we(1), "#1A2350", ht), ql(&we(2), "#2B3570", ht));
        e.set_fill_style(linear_gradient(0.0, a.y, 0.0, a.y + a.h, &[(0.0, s0.as_str()), (0.55, s1.as_str()), (1.0, s2.as_str())]));
        fill_all(e);
        if space || dt > 0.3 {
            e.set_fill_style("#FFFFFF");
            let prev = e.global_alpha();
            for te in 0..90 {
                let tf = te as f32;
                e.set_global_alpha(prev * (if space { 0.85 } else { dt }) * (0.4 + lt(tf + 4.0) * 0.6) * (0.75 + (i * 2.0 + tf).sin() * 0.25));
                e.fill_rect(a.x + lt(tf) * a.w, a.y + lt(tf + 1.0) * a.h * 0.75, 3.0, 3.0);
            }
            e.set_global_alpha(prev);
        }
        if space {
            let (te, oe) = (a.x + a.w * 0.78, a.y + a.h * 0.16);
            let r0 = p.min(1.0) * 80.0;
            e.set_fill_style(radial_gradient(te - r0 / 4.0, oe - r0 / 4.0, 10.0, te, oe, r0 * 1.1, &[(0.0, "#7FC4FF"), (1.0, "#1F4FA3")]));
            e.begin_path();
            e.arc(te, oe, r0, 0.0, PI * 2.0, false);
            e.fill();
        }
        if storm_dark > 0.0 {
            e.set_fill_style(format!("rgba(40,50,70,{})", storm_dark * 0.4));
            fill_all(e);
        }
    }
    let (wx, wy) = ne([0.0, -UH - 0.6, 0.0]);
    block_shadow(e, wx, wy, p * 460.0, 20.0);
    let pix = gl_renderer(GL_W, gl_h).render(&sc, &cam);
    e.draw_image(&pix, a.x, a.y, a.w, a.h);

    // Smoke over the fire.
    if let Some(ce) = live_fire {
        if let Some(te) = x.placed.iter().find(|p| p.id == ce.target).filter(|te| shown.iter().any(|s| s.id == te.id)) {
            let (ox, oy) = ne([te.x, piece_height(&te.name), te.z]);
            let fa = clamp01((i - ce.start) / 0.6);
            let c0 = format!("rgba(255,140,40,{})", fa * 0.35);
            e.set_fill_style(radial_gradient(ox, oy + p * 60.0, 10.0, ox, oy + p * 60.0, p * 300.0, &[(0.0, c0.as_str()), (1.0, "rgba(255,140,40,0)")]));
            e.fill_rect(ox - p * 300.0, oy - p * 240.0, p * 600.0, p * 600.0);
            for je in 0..12 {
                let jf = je as f32;
                let tt = (i * 0.45 + jf / 12.0).rem_euclid(1.0);
                dot(e, ox + ((lt(jf) - 0.5) * 80.0 + tt * 120.0) * p, oy - tt * 520.0 * p, (30.0 + tt * 90.0) * p, &format!("rgba(60,60,64,{})", fa * 0.5 * (1.0 - tt)));
            }
        }
    }
    // Rocket smoke and exhaust.
    for te in &x.placed {
        if te.name != "rocket" || i < te.launch || i > te.launch + 3.4 || !shown.iter().any(|s| s.id == te.id) {
            continue;
        }
        let d = i - te.launch;
        let st = 1.0 - clamp01((d - 2.2) / 1.2);
        let (jx, jy) = ne([te.x, 0.15, te.z]);
        for tt in 0..18 {
            let tf = tt as f32;
            let ht = clamp01((d - 0.3 - tf * 0.05) / 2.0);
            if ht <= 0.0 {
                continue;
            }
            let xn = if tt % 2 == 1 { 1.0 } else { -1.0 };
            dot(e, jx + xn * (30.0 + ht * 240.0 * (0.5 + lt(tf + 3.0))) * p, jy - (ht * 70.0 * lt(tf + 5.0) + 10.0) * p, (26.0 + ht * 60.0) * p, &format!("rgba(238,238,242,{})", (1.0 - ht * 0.6) * 0.75 * st));
        }
        let tt = (d - 0.8).max(0.0);
        if tt * 2.6 * tt < 45.0 {
            let (hx, hy) = ne([te.x, tt * 2.6 * tt - 0.4, te.z]);
            if tt > 0.0 {
                e.set_stroke_style(format!("rgba(240,240,244,{})", st * 0.6));
                e.set_line_width(p * 30.0);
                e.set_line_cap("round");
                e.begin_path();
                e.move_to(jx, jy);
                e.line_to(hx, hy);
                e.stroke();
                e.set_line_cap("butt");
            }
            let c0 = format!("rgba(255,200,90,{})", clamp01(d / 0.4) * 0.7);
            e.set_fill_style(radial_gradient(hx, hy, 4.0, hx, hy, p * 170.0, &[(0.0, c0.as_str()), (1.0, "rgba(255,140,40,0)")]));
            e.fill_rect(hx - p * 170.0, hy - p * 170.0, p * 340.0, p * 340.0);
        }
    }
    // Rain, snow, lightning.
    if k.rain > 0.0 {
        e.set_stroke_style(format!("rgba(200,220,255,{})", k.rain * 0.55));
        e.set_line_width(3.0);
        e.begin_path();
        for te in 0..160 {
            let tf = te as f32;
            let ox = a.x + (lt(tf) * a.w * 1.2 + i * 260.0).rem_euclid(a.w * 1.2) - a.w * 0.1;
            let oy = a.y + (lt(tf + 7.0) * a.h + i * 2100.0 * (0.8 + lt(tf + 3.0) * 0.4)).rem_euclid(a.h);
            e.move_to(ox, oy);
            e.line_to(ox - 14.0, oy + 60.0);
        }
        e.stroke();
    }
    if parse_things(&o.visual).iter().any(|t| t.name == "snow") || (o.has_tag("season=winter") && l < 3.0) {
        e.set_fill_style("rgba(255,255,255,0.9)");
        for te in 0..140 {
            let tf = te as f32;
            let ox = a.x + (lt(tf) * a.w + (i * 1.3 + tf).sin() * 30.0).rem_euclid(a.w);
            let oy = a.y + (lt(tf + 5.0) * a.h + i * 160.0 * (0.7 + lt(tf + 2.0) * 0.6)).rem_euclid(a.h);
            e.begin_path();
            e.arc(ox, oy, 3.0 + lt(tf + 9.0) * 4.0, 0.0, PI * 2.0, false);
            e.fill();
        }
    }
    if k.storm && k.rain > 0.0 {
        let te = (1.0 - (l - o.dur * 0.35).abs() * 8.0).max(0.0) + (1.0 - (l - o.dur * 0.72).abs() * 8.0).max(0.0);
        if te > 0.0 {
            e.set_fill_style(format!("rgba(255,255,255,{})", te.min(1.0) * 0.6));
            fill_all(e);
        }
    }

    // Label on what this line added (or a title when nothing was added).
    let en = if half { if a.slot == 2 { a.y + 230.0 } else { 440.0 } } else { 470.0 };
    let vn = o.a.replace('*', "").trim().to_string();
    let fn_ = x.first_of[s].map(|ix| &x.placed[ix]);
    let rs_ = x.under.iter().find(|u| u.beat == s);
    if !vn.is_empty() && (fn_.is_some() || rs_.is_some()) {
        let (tx, ty) = if let Some(fp) = fn_ {
            let sy = shown.iter().find(|p| p.id == fp.id).map_or(1.0, |p| p.body_sy);
            ne([fp.x, piece_height(&fp.name) * sy + 0.1, fp.z])
        } else {
            ne(under_pos(&rs_.unwrap().item).unwrap())
        };
        let oe = ease_out_back(progress(l, 0.5, 0.35));
        if oe > 0.0 {
            let px = (a.x + a.w - 200.0).min((tx + if tx > a.x + a.w / 2.0 { -150.0 } else { 150.0 }).max(a.x + 200.0));
            let py = en.max(ty - p * 230.0);
            with_alpha(e, clamp01(oe), |e| {
                e.set_stroke_style("#FFFFFF");
                e.set_line_width(5.0);
                e.begin_path();
                e.move_to(tx, ty);
                e.line_to(px, py + 36.0);
                e.stroke();
                e.set_fill_style("#FFFFFF");
                e.begin_path();
                e.arc(tx, ty, 10.0, 0.0, PI * 2.0, false);
                e.fill();
                tag_pill(e, &vn, px, py, oe, r, W - 160.0, 70.0, 50.0, 0.0);
            });
        }
    } else if !vn.is_empty() {
        let te = ease_out_back(progress(l, 0.15, 0.4));
        let sz = if half { 54.0 } else { 64.0 };
        with_alpha(e, clamp01(te), |e| tag_pill(e, &vn, a.x + a.w / 2.0, en, te, r, W - 160.0, sz + 20.0, sz, 0.0));
    }
    // Counter and block name.
    let ws = if half && a.slot == 2 { a.y + 40.0 } else { 250.0 };
    if mode != "off" {
        if let Some(ct) = &ctr {
            let lbl = {
                let v = f.text("counter_label");
                if !v.is_empty() { v } else if mode == "show" { String::new() } else { "TOTAL".into() }
            };
            set_font(e, 62.0, 900, family::MEME);
            let ow = 320.0f32.max(e.measure_text(&ct.txt) + 64.0);
            round_rect_path(e, 60.0, ws, ow, if lbl.is_empty() { 100.0 } else { 132.0 }, 28.0);
            e.set_fill_style("rgba(17,19,24,0.82)");
            e.fill();
            e.set_text_align_str("left");
            if !lbl.is_empty() {
                set_font(e, 30.0, 800, family::MONO);
                e.set_fill_style("rgba(255,255,255,0.7)");
                e.fill_text(&lbl.to_uppercase(), 92.0, ws + 48.0);
            }
            set_font(e, 62.0, 900, family::MEME);
            e.set_fill_style(r);
            e.fill_text(&ct.txt, 92.0, ws + if lbl.is_empty() { 72.0 } else { 108.0 });
        }
    }
    let name = if half { f.text(if a.slot == 2 { "block2" } else { "block1" }).trim().to_uppercase() } else { String::new() };
    if !name.is_empty() {
        set_font(e, 54.0, 900, family::MEME);
        let tw = e.measure_text(&name);
        let te = 560.0f32.min(tw + 64.0);
        round_rect_path(e, W - 60.0 - te, ws, te, 100.0, 28.0);
        e.set_fill_style("rgba(17,19,24,0.82)");
        e.fill();
        e.set_fill_style("#FFFFFF");
        e.set_text_align_str("center");
        let fit = ((te - 40.0) / tw).min(1.0);
        e.save();
        e.translate(W - 60.0 - te / 2.0, ws + 70.0);
        e.scale(fit, 1.0);
        e.fill_text(&name, 0.0, 0.0);
        e.restore();
        e.set_text_align_str("left");
    }
    e.restore();
    !space && dt < 0.5 && k.dusk < 0.5
}

/// `O0`: a filled circle.
fn dot(e: &mut Canvas, x: f32, y: f32, r: f32, c: &str) {
    e.set_fill_style(c);
    e.begin_path();
    e.arc(x, y, r.max(0.5), 0.0, PI * 2.0, false);
    e.fill();
}

/// `sR`: distance to the block edge along a direction.
fn edge_dist(x: f32, z: f32, dx: f32, dz: f32, r: f32) -> f32 {
    let a = RS - r - 0.1;
    let b = XN - r - 0.1;
    let o = if dx.abs() < 0.001 { f32::INFINITY } else { ((if dx > 0.0 { a } else { -a }) - x) / dx };
    let l = if dz.abs() < 0.001 { f32::INFINITY } else { ((if dz > 0.0 { b } else { -b }) - z) / dz };
    o.min(l).max(0.0)
}

/// `Ofe`: quake cracks across the ground.
fn cracks(e: &mut Canvas, t: f32, n: f32) {
    e.set_line_cap("round");
    e.set_line_join("round");
    for s in 0..4 {
        let sf = s as f32;
        let mut i = VN * (0.2 + lt(t * 3.0 + sf) * 0.6);
        let mut a = MS * (0.2 + lt(t * 5.0 + sf + 1.0) * 0.6);
        let mut r = lt(t + sf * 7.0) * PI * 2.0;
        let mut pts = vec![(i, a)];
        let l = js_round(n * 11.0).max(1.0) as usize;
        for c in 0..l {
            r += (lt(t + sf * 13.0 + c as f32) - 0.5) * 1.3;
            i += r.cos() * 34.0;
            a += r.sin() * 34.0;
            pts.push((i, a));
        }
        for (w, col) in [(10.0, "rgba(255,255,255,0.16)"), (6.0, "rgba(40,26,16,0.88)")] {
            e.set_line_width(w);
            e.set_stroke_style(col);
            e.begin_path();
            for (k, (u, v)) in pts.iter().enumerate() {
                if k == 0 { e.move_to(*u, *v) } else { e.line_to(*u, *v) }
            }
            e.stroke();
        }
    }
    e.set_line_cap("butt");
}

/// The lawn props of the underground builds (well top, bunker hatch, pool ladder).
fn under_props(sc: &mut Scene, items: &[Built]) {
    let root = sc.root();
    for name in ["well", "bunker", "pool"] {
        let pp = items.iter().find(|b| b.item == name).map_or(0.0, |b| b.p);
        if !(pp > 0.05 && (name != "pool" || pp > 0.7)) {
            continue;
        }
        let g = sc.group(root);
        let mut pc = Piece::new(sc, g, 0.0, "");
        match name {
            "well" => {
                let m = pc.sc.material(Material::standard(Color::css("#9C948A")).roughness(0.9).double_sided());
                pc.add(Geometry::cylinder_full(0.48, 0.5, 0.5, 16, 1, true, 0.0, PI * 2.0), m, 0.0, 0.25, 0.0);
                let w = pc.m("#6E4A2A", "wood");
                for x in [-0.45, 0.45] {
                    pc.bx(0.08, 1.1, 0.08, w, x, 0.55, 0.0);
                }
                let r = pc.m("#9A3F2E", "roof");
                let c = pc.cone(0.8, 0.45, r, 0.0, 1.3, 0.0, 4);
                pc.sc[c].rotation.y = PI / 4.0;
                pc.sc[c].scale = vec3(1.0, 1.0, 0.7);
            }
            "bunker" => {
                let m = pc.mat("#6F726F", "metal", 0.5);
                pc.bx(0.7, 0.12, 0.7, m, 0.0, 0.06, 0.0);
                let m = pc.mat("#C9C2A0", "metal", 0.4);
                let r = pc.add(Geometry::torus(0.16, 0.04, 6, 16, PI * 2.0), m, 0.0, 0.15, 0.0);
                pc.sc[r].rotation.x = PI / 2.0;
            }
            _ => {
                let m = pc.mat("#D9DDE2", "metal", 0.3);
                for x in [-0.18, 0.18] {
                    let r = pc.add(Geometry::torus(0.25, 0.03, 6, 12, PI), m, x, 0.05, 0.25);
                    pc.sc[r].rotation.y = PI / 2.0;
                }
            }
        }
        let pos = match name {
            "well" => [0.0, 0.0, 3.4],
            "bunker" => [-1.0, 0.0, 3.2],
            _ => [3.2, 0.0, 1.0],
        };
        sc[g].position.set(pos[0], pos[1], pos[2]);
        let sv = if name == "pool" { ease_out(progress(pp, 0.7, 0.3)) } else { ease_out_back(clamp01(pp / 0.7)) };
        sc[g].scale = Vec3::splat(sv.max(0.001));
    }
}

fn draw_diorama(c: &mut Canvas, f: &Frame, transparent: bool) {
    let n = f.beats();
    if n.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let (i, _) = beat_at(&n, s).unwrap();
    let a = &n[i];
    let r = s - a.start;
    let l = highlight_color(f);
    let two = f.text("blocks") == "two";
    let areas: Vec<Area> = if two {
        vec![Area { x: 0.0, y: 0.0, w: W, h: H / 2.0, slot: 1 }, Area { x: 0.0, y: H / 2.0, w: W, h: H / 2.0, slot: 2 }]
    } else {
        vec![Area { x: 0.0, y: 0.0, w: W, h: H, slot: 0 }]
    };
    let ncam = kit::camera(a, r, Rect::FRAME);
    c.save();
    if camera_moved(&ncam) {
        apply_camera(c, &ncam, Rect::FRAME);
    }
    let mut light = true;
    for ar in &areas {
        let bs = beats_for_slot(&n, ar.slot);
        if !draw_block(c, f, &bs, i, s, *ar, &l, transparent) {
            light = false;
        }
    }
    if two {
        c.set_fill_style("rgba(255,255,255,0.9)");
        c.fill_rect(0.0, H / 2.0 - 3.0, W, 6.0);
    }
    line_captions(c, f, a, r, if two { H / 2.0 + 6.0 } else { 1500.0 }, &l);
    c.restore();
    post_effects(c, a, r);
    f.set_light(light);
}

impl Preset for Diorama {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "diorama" }
    fn name(&self) -> &'static str { "Diorama" }
    fn about(&self) -> &'static str { "A tiny 3D block of land that each line builds on: buildings rise, cars drive in, seasons and years go by." }

    fn fields(&self) -> Vec<FieldDef> {
        vec![
            FieldDef::lines("beats", "Lines", r##"2.6 | Day one. A garage, a desk and you. | garage+desk+person | Day 1 | 1 | | cam=close
2.4 | Your first sale comes from a table out front. | stand | First sale | | |
2.4 | Two friends join. Nobody gets paid yet. | person*2 | | 3 | |
2.6 | Year two. You rent a real shop. | shop+van | Year 2 | 8 | | cam=close
2.8 | Year four. An office, and a lot more people. | office+crowd+lamp*2 | Year 4 | 40 | |
3.0 | Year ten. The garage is gone. A tower goes up. | -garage+-stand+-desk+tower+crane | Year 10 | 300 | | cam=low
2.8 | Every big company started out this small. | none | | | | cam=orbit"##, r##"One line per row: seconds | line | things | label | number | say | flags. line = the caption and what the voice reads (*word* = highlight; say = something else to read, - = silent). things = what this line adds, takes away or makes happen, joined with + ("shop+person*2", "-car", "tower+crane", "mow"); pieces stay for the rest of the reel. Pieces: buildings house, cabin, mansion, shop, office, tower, factory, warehouse, barn, castle, tent, shed, garage, stand · nature tree, pine, palm, bush, rock, flowers, cactus, crops, hay, volcano · vehicles car, truck, tractor, boat, rocket, van · things fence, mailbox, lamp, bench, sign, statue, fountain, flag, campfire, solar, windmill, dish, server, desk, coins, gold, chest, grill, swing, trampoline, hottub, crane, billboard, atm, money · living person, crowd, dog, cow, robot. tree*3 adds three, -tree takes the newest one away, -all clears every piece. Buildings go up floor by floor; cars, vans, trucks and tractors drive in from the edge (and drive off when taken away); people and animals wander; money = a pile of cash that grows and shrinks with the counter; volcano = a volcano (erupt makes it go off). Underground (cuts the front face open, like the backyard cutaway): basement, pool, pond, well, pipe, cable, septic, tunnel, bunker, cave, water. Actions: mow (a mower cuts the long grass in stripes), rain, snow (the ground and roofs go white), storm (rain + lightning), fire (the newest building, or on=<piece>, burns and is left charred), flood (water rises over the ground), drain (it goes down), grow (plants grow big), clear (snow, water and scorch marks go; a burnt building stays charred), night / day, launch (the rocket lifts off and flies away; "rocket+launch" on one line works), quake (the block shakes, the ground cracks, buildings are left leaning), tornado (crosses the block: people, cars and loose things go up with it, roofs come off), meteor (falls on on=<piece> or the newest building: a flash, a blast, a crater), erupt (the newest volcano, or on=volcano: lava down the sides, rocks, a smoke column), tsunami (a wave sweeps the block from the back, washes away people, cars and loose things, and leaves it flooded until drain). none = nothing new: talk over what is there. label = a tag that points at what this line added ("HQ", "Year 1"); with nothing new it is a title across the top ("100 YEARS LATER"). number = the counter in the corner: with Counter total it adds up ("$45,000", "+12 staff"), with Counter show it shows this line's value and counts to it ("2126", "1,000,000"). Flags: age=100 (years passed: paint fades, metal rusts, roofs fall in, buildings crumble to grassy mounds and a forest takes over by age=10000; people leave), season=winter/autumn/spring/summer, sky=day/dusk/night, grass=long/short, at=left/right/back/front/center (where this line's pieces go), on=<piece> (what fire, meteor, launch or erupt hits), text=ACME_HQ (the words on the signs, billboards, shop fronts, offices and towers this line adds; _ is a space), block=1 / block=2 (with Blocks two: which block the line is about; a line without one changes both), cam=close (moves in on what this line added), cam=top, cam=low, cam=front (straight at the cut face), cam=orbit (swings round), cam=wide, pause=0.6, speed=0.95, and the effects. Fields: Blocks two puts two blocks one over the other (before / after, us / them), each with its own name, weather, counter and camera; Sign text puts words on every sign and billboard. Real numbers only, from a real source. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: "zoom@1.2=0.45,0.3 boom@1.2 shake@1.2". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now."##),
            FieldDef::select("set", "Scene", "city", &["yard", "park", "farm", "city", "desert", "beach", "snow", "forest", "moon", "studio"]).with_help(r##"The ground the block is made of: yard, park, farm, city (paving and a road), desert, beach (sand and sea), snow, forest, moon (in space), studio (a clean stand for single objects)."##),
            FieldDef::select("sky", "Sky", "day", &["day", "dusk", "night"]).with_help(r##"The sky it starts with; a line with sky=... or night / day changes it. At night the windows and lamps light up."##),
            FieldDef::select("season", "Season", "summer", &["summer", "spring", "autumn", "winter"]).with_help(r##"The season it starts in (winter = snow on the ground and roofs, bare trees); a line with season=... changes it."##),
            FieldDef::select("grass", "Grass", "short", &["short", "long"]).with_help(r##"long = tall grass from the start (for a mow line); grass scenes only."##),
            FieldDef::select("counter", "Counter", "show", &["show", "total", "off"]).with_help(r##"show = the corner shows each line's number and counts up to it (a year, a team size, users); total = the numbers add up (costs); off = no counter."##),
            FieldDef::text("counter_label", "Counter label", r##"TEAM"##).with_help(r##"The small line over the counter (YEAR, TOTAL SPENT, USERS...)."##),
            FieldDef::select("blocks", "Blocks", "one", &["one", "two"]).with_help(r##"two = two blocks, one over the other (before / after, us / them): a line with block=1 or block=2 changes only that one, a line without changes both. Each has its own weather, camera and counter."##),
            FieldDef::text("block1", "Top block name", r##""##).with_help(r##"With two blocks: the name on the top one (BEFORE, US, 2010)."##),
            FieldDef::text("block2", "Bottom block name", r##""##).with_help(r##"With two blocks: the name on the bottom one (AFTER, THEM, 2025)."##),
            FieldDef::text("sign_text", "Sign text", r##""##).with_help(r##"Words on every sign and billboard (a line with text=... sets its own, and puts words on shop fronts, offices and towers too)."##),
            FieldDef::select("highlight", "Highlight colour", "yellow", &["yellow", "orange", "green", "white", "accent"]).with_help(r##"The word being said, the tags and the counter."##),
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
            FieldDef::text("toon", "Look", r##"dio"##).with_help(r##"(hidden)"##),
            FieldDef::select("motion", "Motion", "calm", &["calm", "kinetic"]).with_help(r##"(hidden)"##),
            FieldDef::select("accent", "Accent", "acme", &["brand", "green", "gold", "cyan", "red"]).with_help(r##"Highlight colour. brand = the brand gradient; green reads as "trading"."##),
            FieldDef::text("logo", "Logo", r##""##).with_help(r##"Square logo image for the end card and product cards. Empty = the user's brand logo (if they set one). none = no logo."##),
            FieldDef::text("cta", "End card title", r##""##),
            FieldDef::text("cta_sub", "End card line", r##"link in bio"##),
            FieldDef::number("cta_seconds", "End card seconds", 0.0, 0.0, 6.0, 0.1).with_help(r##"0 = no end card"##),
            FieldDef::text("disclaimer", "Footer disclaimer", r##""##).with_help(r##"Small print on every frame, e.g. "Not financial advice.""##),
            FieldDef::text("music", "Music", r##""##).with_help(r##"Optional audio file, trimmed to the reel and faded out."##),
            FieldDef::number("music_volume", "Music volume", 0.8, 0.0, 1.0, 0.05),
        ]
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("diorama") }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("diorama", ctx.fields).total }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> { beat_narration(ctx.fields) }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        render_frame(ctx, c, "diorama", &assets, |c, f| draw_diorama(c, f, transparent));
    }
}
