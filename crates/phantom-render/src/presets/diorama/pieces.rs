//! `mM` + `gM`: the diorama's piece builders (deobfuscated.js 100066–100970).
//! Each builder adds meshes to a group; animations (`anim`) are applied at build
//! time for the frame's clock, since the scene is rebuilt every frame.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{Arc, OnceLock};

use crate::gfx3d::*;
use crate::presets::cutaway::sr;
use crate::presets::kit::{family, set_font};
use crate::Canvas;

/// `Lt`
pub(crate) fn lt(x: f32) -> f32 { sr(x as f64) }

const U1: [&str; 7] = ["#E0483E", "#3D7BD9", "#F2C230", "#F5F5F5", "#2FA36B", "#2A2E37", "#F07A2C"];
const QI: [&str; 7] = ["#3D7BD9", "#E0483E", "#2FA36B", "#F2C230", "#8E5BD6", "#F07A2C", "#26A6A6"];
const KI: [&str; 5] = ["#F1C8A4", "#C98E5E", "#8D5A3B", "#E7B48A", "#5E3A26"];

/// A material and how weathering treats it (`{m, base, role}`).
pub(crate) struct MatRole {
    pub m: MatId,
    pub base: Color,
    pub role: &'static str,
}

/// `mM`: one piece under construction.
pub(crate) struct Piece<'a> {
    pub sc: &'a mut Scene,
    pub g: NodeId,
    pub mats: Vec<MatRole>,
    pub roofs: Vec<NodeId>,
    pub leaves: Vec<NodeId>,
    pub extra: Vec<NodeId>,
    pub text: String,
    pub h: f32,
    pub t: f32,
    /// Body rotation set by the piece's own animation (tree sway, robot turn).
    cache: HashMap<String, MatId>,
}

impl<'a> Piece<'a> {
    pub fn new(sc: &'a mut Scene, parent: NodeId, t: f32, text: &str) -> Self {
        let g = sc.group(parent);
        Piece { sc, g, mats: vec![], roofs: vec![], leaves: vec![], extra: vec![], text: text.into(), h: 1.0, t, cache: HashMap::new() }
    }
    pub fn mat(&mut self, color: &str, role: &'static str, rough: f32) -> MatId {
        let key = format!("{color}:{role}:{rough}");
        if let Some(m) = self.cache.get(&key) {
            return *m;
        }
        let mut m = Material::standard(Color::css(color)).roughness(rough);
        if role == "leaf" || role == "stone" {
            m = m.flat();
        }
        if role == "light" {
            m = m.emissive(Color::css("#FFD27A"), 0.0);
        }
        if role == "fire" {
            m = m.emissive(Color::css(color), 1.0);
        }
        if role == "water" {
            m = m.opacity(0.85).roughness(0.2);
        }
        let id = self.sc.material(m);
        self.cache.insert(key, id);
        self.mats.push(MatRole { m: id, base: Color::css(color), role });
        id
    }
    pub fn m(&mut self, color: &str, role: &'static str) -> MatId { self.mat(color, role, 0.8) }
    pub fn add_in(&mut self, geo: Geometry, mat: MatId, x: f32, y: f32, z: f32, parent: NodeId) -> NodeId {
        let o = self.sc.mesh(parent, Arc::new(geo), mat);
        self.sc[o].position.set(x, y, z);
        self.sc[o].cast_shadow = true;
        self.sc[o].receive_shadow = true;
        o
    }
    pub fn add(&mut self, geo: Geometry, mat: MatId, x: f32, y: f32, z: f32) -> NodeId { let g = self.g; self.add_in(geo, mat, x, y, z, g) }
    pub fn bx(&mut self, w: f32, h: f32, d: f32, m: MatId, x: f32, y: f32, z: f32) -> NodeId { self.add(Geometry::cube(w, h, d), m, x, y, z) }
    pub fn bx_in(&mut self, w: f32, h: f32, d: f32, m: MatId, x: f32, y: f32, z: f32, p: NodeId) -> NodeId { self.add_in(Geometry::cube(w, h, d), m, x, y, z, p) }
    pub fn cyl(&mut self, rt: f32, rb: f32, h: f32, m: MatId, x: f32, y: f32, z: f32, seg: u32) -> NodeId { self.add(Geometry::cylinder(rt, rb, h, seg), m, x, y, z) }
    pub fn cone(&mut self, r: f32, h: f32, m: MatId, x: f32, y: f32, z: f32, seg: u32) -> NodeId { self.add(Geometry::cone(r, h, seg), m, x, y, z) }
    pub fn ball(&mut self, r: f32, m: MatId, x: f32, y: f32, z: f32, detail: u32) -> NodeId { self.add(Geometry::icosahedron(r, detail), m, x, y, z) }
    pub fn gable(&mut self, depth: f32, h: f32, w: f32, m: MatId, x: f32, y: f32, z: f32) -> NodeId {
        let mut s = Shape::new();
        s.move_to(-w / 2.0, 0.0).line_to(w / 2.0, 0.0).line_to(0.0, h).close_path();
        let geo = Geometry::extrude(&s, depth, 12).translate(0.0, 0.0, -depth / 2.0).rotate_y(PI / 2.0);
        let o = self.add(geo, m, x, y, z);
        self.roofs.push(o);
        o
    }
    pub fn hip(&mut self, w: f32, h: f32, d: f32, m: MatId, x: f32, y: f32, z: f32) -> NodeId {
        let o = self.cone(0.7071, h, m, x, y + h / 2.0, z, 4);
        self.sc[o].rotation.y = PI / 4.0;
        self.sc[o].scale = vec3(w, 1.0, d);
        self.roofs.push(o);
        o
    }
    #[allow(clippy::too_many_arguments)]
    pub fn windows(&mut self, n: usize, span: f32, y: f32, z: f32, w: f32, h: f32, rows: usize, dy: f32) -> NodeId {
        let c = self.mat("#9FD3F5", "light", 0.3);
        let mut last = self.g;
        for r in 0..rows {
            for u in 0..n {
                let x = if n == 1 { 0.0 } else { -span / 2.0 + u as f32 * span / (n as f32 - 1.0) };
                last = self.bx(w, h, 0.05, c, x, y + r as f32 * dy, z);
            }
        }
        last
    }
    #[allow(clippy::too_many_arguments)]
    pub fn panel(&mut self, text: &str, w: f32, h: f32, bg: &str, fg: &str, x: f32, y: f32, z: f32, lit: bool) -> NodeId {
        let u = 48.0f32.max((h * 512.0 / w).round());
        let mut p = Canvas::new(512, u as u32);
        p.set_fill_style(bg);
        p.fill_rect(0.0, 0.0, 512.0, u);
        let s = text.to_uppercase();
        let mut g = (u * 0.66).round();
        set_font(&mut p, g, 900, family::MEME);
        while g > 10.0 && p.measure_text(&s) > 460.8 {
            g -= 2.0;
            set_font(&mut p, g, 900, family::MEME);
        }
        p.set_fill_style(fg);
        p.set_text_align_str("center");
        p.set_text_baseline_str("middle");
        p.fill_text(&s, 256.0, u / 2.0 + g * 0.04);
        let tex = Arc::new(Texture::from_pixmap(&p.pix));
        let mut m = Material::standard(Color::hex(0xFFFFFF)).map(tex).roughness(0.6);
        if lit {
            m = m.emissive(Color::hex(0xFFFFFF), 0.0);
        }
        let id = self.sc.material(m);
        self.mats.push(MatRole { m: id, base: Color::hex(0xFFFFFF), role: if lit { "light" } else { "paint" } });
        let g = self.g;
        let o = self.sc.mesh(g, Arc::new(Geometry::plane(w, h, 1, 1)), id);
        self.sc[o].position.set(x, y, z);
        o
    }
    pub fn person(&mut self, x: f32, z: f32, s: usize, ry: f32, scale: f32) -> NodeId {
        let r = self.sc.group(self.g);
        let o = self.m(QI[s % QI.len()], "cloth");
        let l = self.m(if s % 2 == 1 { "#2B3242" } else { "#4A3B2E" }, "cloth");
        let c = self.mat(KI[s % KI.len()], "skin", 0.6);
        for f in [-0.07, 0.07] {
            self.bx_in(0.1, 0.34, 0.12, l, f, 0.17, 0.0, r);
        }
        self.bx_in(0.28, 0.34, 0.18, o, 0.0, 0.51, 0.0, r);
        for f in [-0.18, 0.18] {
            self.bx_in(0.08, 0.3, 0.1, o, f, 0.52, 0.0, r);
        }
        self.add_in(Geometry::icosahedron(0.13, 1), c, 0.0, 0.82, 0.0, r);
        let h = self.m(["#2A1E16", "#6B4A2B", "#D9B35A", "#121212"][s % 4], "cloth");
        self.bx_in(0.25, 0.08, 0.24, h, 0.0, 0.93, -0.01, r);
        let u = lt(s as f32 * 13.0 + x * 7.0);
        let t = self.t;
        self.sc[r].position.set(x, ((t * 2.2 + u * 6.0).sin()).abs() * 0.03, z);
        self.sc[r].rotation.y = ry + (t * 0.7 + u * 9.0).sin() * 0.25;
        self.sc[r].scale = Vec3::splat(scale);
        r
    }
}

fn set_emissive(sc: &mut Scene, m: MatId, v: f32) { sc.mat_mut(m).emissive_intensity = v; }

/// `gM[name](piece, n)`: build one piece. Unknown names build a rock.
pub(crate) fn build(e: &mut Piece, name: &str, t: usize) {
    let time = e.t;
    match name {
        "house" => {
            let m = e.m("#F2EBDD", "wall");
            e.bx(2.6, 1.6, 2.0, m, 0.0, 0.8, 0.0);
            let m = e.mat("#C4513B", "roof", 0.7);
            e.gable(2.9, 1.0, 2.35, m, 0.0, 1.6, 0.0);
            let m = e.m("#7A4A2A", "wood");
            e.bx(0.5, 0.95, 0.06, m, 0.0, 0.48, 1.01);
            e.windows(2, 1.6, 1.0, 1.01, 0.42, 0.42, 1, 0.7);
            let m = e.m("#8E8A84", "stone");
            let c = e.bx(0.32, 0.8, 0.32, m, 0.8, 2.2, -0.4);
            e.roofs.push(c);
            e.h = 2.7;
        }
        "cabin" => {
            let w = e.m("#9B6A3E", "wood");
            e.bx(1.8, 1.15, 1.5, w, 0.0, 0.58, 0.0);
            let mut n = 0.15;
            while n < 1.15 {
                let m = e.m("#7E5330", "wood");
                e.bx(1.86, 0.05, 1.56, m, 0.0, n, 0.0);
                n += 0.22;
            }
            let m = e.m("#3F5E3A", "roof");
            e.gable(2.1, 0.8, 1.8, m, 0.0, 1.15, 0.0);
            let m = e.m("#5A3A22", "wood");
            e.bx(0.4, 0.75, 0.05, m, -0.35, 0.38, 0.76);
            let w = e.windows(1, 0.0, 0.7, 0.76, 0.36, 0.32, 1, 0.7);
            e.sc[w].position.x = 0.45;
            e.h = 2.0;
        }
        "mansion" => {
            let t0 = e.m("#EDE7DA", "wall");
            let n = e.mat("#4E5D73", "roof", 0.6);
            e.bx(2.2, 2.0, 2.0, t0, 0.0, 1.0, 0.0);
            e.hip(2.4, 0.9, 2.2, n, 0.0, 2.0, 0.0);
            for s in [-1.0f32, 1.0] {
                e.bx(1.1, 1.4, 1.7, t0, s * 1.6, 0.7, 0.1);
                e.hip(1.25, 0.6, 1.85, n, s * 1.6, 1.4, 0.1);
                let w = e.windows(1, 0.0, 0.75, 0.96, 0.4, 0.5, 1, 0.7);
                e.sc[w].position.x = s * 1.6;
            }
            e.windows(3, 1.4, 0.75, 1.01, 0.34, 0.45, 2, 0.75);
            let st = e.m("#FFFFFF", "stone");
            for s in [-0.5, 0.5] {
                e.cyl(0.08, 0.08, 1.8, st, s, 0.9, 1.15, 10);
            }
            e.bx(1.3, 0.1, 0.4, st, 0.0, 1.82, 1.15);
            let m = e.m("#4A2E1C", "wood");
            e.bx(0.45, 0.8, 0.05, m, 0.0, 0.4, 1.02);
            e.h = 2.9;
        }
        "shop" => {
            let m = e.m(["#F6D9A8", "#CFE3F2", "#F2C9C9"][t % 3], "wall");
            e.bx(2.0, 1.5, 1.5, m, 0.0, 0.75, 0.0);
            let m = e.m("#5A5E66", "roof");
            let n = e.bx(2.15, 0.14, 1.65, m, 0.0, 1.55, 0.0);
            e.roofs.push(n);
            let m = e.mat("#9FD3F5", "light", 0.2);
            e.bx(1.3, 0.75, 0.05, m, -0.25, 0.55, 0.76);
            let m = e.m("#5A3A22", "wood");
            e.bx(0.4, 0.9, 0.05, m, 0.7, 0.45, 0.76);
            for s in 0..6 {
                let m = e.m(if s % 2 == 1 { "#FFFFFF" } else { "#E0483E" }, "cloth");
                let i = e.bx(0.34, 0.06, 0.6, m, -0.85 + s as f32 * 0.34, 1.12, 0.98);
                e.sc[i].rotation.x = 0.45;
            }
            let m = e.m("#2A2E37", "paint");
            e.bx(1.2, 0.4, 0.08, m, 0.0, 1.85, 0.4);
            if !e.text.is_empty() {
                let tx = e.text.clone();
                e.panel(&tx, 1.12, 0.32, "#2A2E37", "#FFD43B", 0.0, 1.85, 0.445, true);
            } else {
                let m = e.mat("#FFD43B", "light", 0.4);
                e.bx(1.0, 0.24, 0.02, m, 0.0, 1.85, 0.45);
            }
            e.h = 2.1;
        }
        "office" => {
            let m = e.mat("#7FA7C9", "glass", 0.25);
            e.bx(2.2, 2.9, 1.8, m, 0.0, 1.45, 0.0);
            let w = e.m("#EEF2F6", "wall");
            let mut s = 0.02;
            while s <= 2.9 {
                e.bx(2.24, 0.1, 1.84, w, 0.0, s, 0.0);
                s += 0.58;
            }
            for s in [-1.1, 1.1] {
                e.bx(0.1, 2.9, 1.84, w, s, 1.45, 0.0);
            }
            e.windows(3, 1.4, 0.32, 0.91, 0.5, 0.36, 5, 0.58);
            let m = e.m("#8E949C", "roof");
            let n = e.bx(1.0, 0.3, 0.8, m, 0.4, 3.05, -0.2);
            e.roofs.push(n);
            if !e.text.is_empty() {
                let tx = e.text.clone();
                e.panel(&tx, 1.9, 0.4, "#EEF2F6", "#2A2E37", 0.0, 2.65, 0.93, true);
            }
            e.h = 3.3;
        }
        "tower" => {
            let m = e.mat("#4C6E91", "glass", 0.2);
            e.bx(1.7, 5.4, 1.7, m, 0.0, 2.7, 0.0);
            let w = e.m("#DCE3EA", "wall");
            let mut a = 0.02;
            while a <= 5.4 {
                e.bx(1.74, 0.07, 1.74, w, 0.0, a, 0.0);
                a += 0.6;
            }
            e.windows(3, 1.0, 0.32, 0.86, 0.34, 0.3, 9, 0.6);
            if !e.text.is_empty() {
                let tx = e.text.clone();
                e.panel(&tx, 1.5, 0.5, "#111318", "#FFFFFF", 0.0, 5.05, 0.885, true);
            }
            let m = e.m("#8E949C", "roof");
            let n = e.bx(1.2, 0.4, 1.2, m, 0.0, 5.6, 0.0);
            e.roofs.push(n);
            let m = e.mat("#C9CED6", "metal", 0.4);
            let s = e.cyl(0.03, 0.04, 1.0, m, 0.3, 6.3, 0.2, 6);
            e.roofs.push(s);
            let m = e.m("#FF4A3A", "fire");
            let i = e.ball(0.07, m, 0.3, 6.8, 0.2, 0);
            e.roofs.push(i);
            set_emissive(e.sc, m, 0.4 + if (time * 4.0).sin() > 0.0 { 0.6 } else { 0.0 });
            e.h = 6.8;
        }
        "factory" => {
            let m = e.m("#B8B2A8", "wall");
            e.bx(3.0, 1.5, 2.0, m, 0.0, 0.75, 0.0);
            let r = e.m("#6E747C", "roof");
            for i in 0..3 {
                let g = e.gable(2.0, 0.5, 1.0, r, -1.0 + i as f32, 1.5, 0.0);
                e.sc[g].rotation.y = PI / 2.0;
            }
            e.windows(4, 2.2, 0.85, 1.01, 0.36, 0.5, 1, 0.7);
            let n = e.m("#A2513F", "stone");
            let smoke = e.sc.material(Material::standard(Color::css("#D9D9D9")).roughness(0.8).flat());
            for (i, a) in [(1.05f32, 2.6f32), (0.55, 2.1)] {
                let c = e.cyl(0.18, 0.22, a, n, i, a / 2.0, -0.6, 10);
                e.roofs.push(c);
                for o in 0..3 {
                    let h = (time * 0.35 + o as f32 / 3.0 + i).rem_euclid(1.0);
                    let l = e.ball(0.22, smoke, i + h * 0.5, a + 0.1 + h * 1.4, -0.6, 1);
                    e.sc[l].cast_shadow = false;
                    e.sc[l].scale = Vec3::splat(0.5 + h * 1.4);
                    e.extra.push(l);
                }
            }
            e.h = 3.2;
        }
        "warehouse" => {
            let m = e.m("#9AA7B4", "wall");
            e.bx(3.0, 1.3, 2.2, m, 0.0, 0.65, 0.0);
            let m = e.mat("#7D8996", "roof", 0.5);
            let r = e.add(Geometry::cylinder_full(1.1, 1.1, 3.04, 16, 1, false, 0.0, PI), m, 0.0, 1.3, 0.0);
            e.sc[r].rotation.set(0.0, 0.0, PI / 2.0);
            e.sc[r].scale = vec3(0.42, 1.0, 1.0);
            e.roofs.push(r);
            let m = e.m("#5F6B77", "metal");
            e.bx(1.2, 1.0, 0.05, m, -0.5, 0.5, 1.11);
            let m = e.m("#4A5561", "metal");
            let mut n = 0.1;
            while n < 1.0 {
                e.bx(1.2, 0.02, 0.06, m, -0.5, n, 1.12);
                n += 0.12;
            }
            let m = e.m("#2C3440", "wood");
            e.bx(0.4, 0.8, 0.05, m, 0.9, 0.4, 1.11);
            e.h = 1.8;
        }
        "barn" => {
            let m = e.m("#B33A2E", "wall");
            e.bx(2.2, 1.5, 1.8, m, 0.0, 0.75, 0.0);
            let m = e.m("#5A4A44", "roof");
            let g = e.gable(1.8, 1.0, 2.4, m, 0.0, 1.5, 0.0);
            e.sc[g].rotation.y = PI / 2.0;
            let wh = e.m("#FFFFFF", "wood");
            let m = e.m("#8E2A21", "wood");
            e.bx(0.9, 1.0, 0.05, m, 0.0, 0.5, 0.91);
            for s in [0.8, -0.8] {
                let i = e.bx(1.25, 0.06, 0.06, wh, 0.0, 0.5, 0.94);
                e.sc[i].rotation.z = s;
            }
            e.bx(0.96, 0.06, 0.06, wh, 0.0, 1.0, 0.94);
            e.bx(0.36, 0.36, 0.05, wh, 0.0, 1.8, 1.21);
            e.h = 2.5;
        }
        "castle" => {
            let s0 = e.m("#A9A49B", "stone");
            let n = e.mat("#3E5C9A", "roof", 0.6);
            e.bx(2.6, 1.4, 2.4, s0, 0.0, 0.7, 0.0);
            for (i, a) in [(-1.3, -1.2), (1.3, -1.2), (-1.3, 1.2), (1.3, 1.2)] {
                e.cyl(0.45, 0.48, 2.2, s0, i, 1.1, a, 10);
                let r = e.cone(0.58, 0.9, n, i, 2.65, a, 10);
                e.roofs.push(r);
            }
            for i in 0..6 {
                e.bx(0.22, 0.25, 0.22, s0, -1.0 + i as f32 * 0.4, 1.52, 1.2);
            }
            e.bx(1.2, 2.2, 1.2, s0, 0.0, 1.1, -0.3);
            let r = e.cone(0.9, 1.0, n, 0.0, 2.7, -0.3, 4);
            e.roofs.push(r);
            let m = e.m("#5A3A22", "wood");
            e.bx(0.55, 0.8, 0.06, m, 0.0, 0.4, 1.22);
            let m = e.m("#E0483E", "cloth");
            let s = e.bx(0.4, 0.24, 0.02, m, 0.2, 3.6, -0.3);
            let m = e.m("#333", "metal");
            e.cyl(0.02, 0.02, 0.8, m, 0.0, 3.4, -0.3, 6);
            e.roofs.push(s);
            e.sc[s].rotation.y = (time * 3.0).sin() * 0.3;
            e.h = 3.8;
        }
        "tent" => {
            let m = e.m(["#E8833A", "#3D7BD9", "#2FA36B"][t % 3], "cloth");
            let n = e.cone(0.75, 1.1, m, 0.0, 0.55, 0.0, 4);
            e.sc[n].rotation.y = PI / 4.0;
            let m = e.m("#2A2E37", "cloth");
            e.bx(0.3, 0.5, 0.02, m, 0.0, 0.25, 0.53);
            e.h = 1.1;
        }
        "shed" => {
            let m = e.m("#A7774A", "wood");
            e.bx(1.0, 0.9, 0.8, m, 0.0, 0.45, 0.0);
            let m = e.m("#5B6D4A", "roof");
            let r = e.bx(1.15, 0.08, 1.0, m, 0.0, 0.98, 0.0);
            e.sc[r].rotation.x = -0.15;
            e.roofs.push(r);
            let m = e.m("#6E4A2A", "wood");
            e.bx(0.35, 0.65, 0.04, m, 0.0, 0.33, 0.41);
            e.h = 1.1;
        }
        "garage" => {
            let m = e.m("#D8D2C6", "wall");
            e.bx(1.8, 1.1, 1.6, m, 0.0, 0.55, 0.0);
            let m = e.m("#6B6F77", "roof");
            let r = e.bx(1.95, 0.12, 1.75, m, 0.0, 1.16, 0.0);
            e.roofs.push(r);
            let m = e.m("#F0F0F0", "metal");
            e.bx(1.3, 0.85, 0.05, m, 0.0, 0.43, 0.81);
            let m = e.m("#C8C8C8", "metal");
            let mut n = 0.12;
            while n < 0.85 {
                e.bx(1.3, 0.02, 0.06, m, 0.0, n, 0.82);
                n += 0.17;
            }
            e.h = 1.3;
        }
        "stand" => {
            let m = e.m("#F2C230", "wood");
            e.bx(1.1, 0.6, 0.5, m, 0.0, 0.3, 0.0);
            let m = e.m("#8A5B34", "wood");
            for (x, z) in [(-0.5, -0.2), (0.5, -0.2), (-0.5, 0.2), (0.5, 0.2)] {
                e.bx(0.05, 1.2, 0.05, m, x, 0.6, z);
            }
            for i in 0..4 {
                let m = e.m(if i % 2 == 1 { "#FFFFFF" } else { "#E0483E" }, "cloth");
                let n = e.bx(0.31, 0.05, 0.7, m, -0.47 + i as f32 * 0.31, 1.24, 0.05);
                e.sc[n].rotation.x = 0.2;
                e.roofs.push(n);
            }
            let m = e.m("#FFFFFF", "paint");
            e.bx(0.9, 0.2, 0.04, m, 0.0, 0.42, 0.26);
            e.h = 1.3;
        }
        "tree" => {
            let m = e.m("#7A4E2C", "trunk");
            e.cyl(0.14, 0.2, 1.4, m, 0.0, 0.7, 0.0, 8);
            let l = e.mat("#3E9F45", "leaf", 0.9);
            for [x, y, z, r] in [[0.0, 1.7, 0.0, 0.75], [0.4, 1.45, 0.15, 0.55], [-0.38, 1.5, -0.1, 0.55], [0.08, 2.15, -0.05, 0.5]] {
                let b = e.ball(r, l, x, y, z, 0);
                e.leaves.push(b);
            }
            let g = e.g;
            e.sc[g].rotation.z = (time * 1.3).sin() * 0.015;
            e.h = 2.6;
        }
        "pine" => {
            let m = e.m("#6B4527", "trunk");
            e.cyl(0.1, 0.14, 0.6, m, 0.0, 0.3, 0.0, 8);
            let l = e.mat("#2E7A48", "roof", 0.9);
            e.sc.mat_mut(l).flat_shading = true;
            for [y, r, h] in [[0.9, 0.62, 0.9], [1.45, 0.48, 0.8], [1.95, 0.32, 0.7]] {
                e.cone(r, h, l, 0.0, y, 0.0, 7);
            }
            e.h = 2.3;
        }
        "palm" => {
            let m = e.m("#A7814F", "trunk");
            for s in 0..6 {
                let sf = s as f32;
                let c = e.cyl(0.1 - sf * 0.008, 0.12 - sf * 0.008, 0.36, m, sf * 0.05, 0.18 + sf * 0.34, 0.0, 7);
                e.sc[c].rotation.z = -0.1;
            }
            let l = e.mat("#3FA34D", "leaf", 0.9);
            for s in 0..6 {
                let i = s as f32 / 6.0 * PI * 2.0;
                let a = e.bx(1.0, 0.04, 0.24, l, 0.3 + i.cos() * 0.45, 2.1, i.sin() * 0.45);
                e.sc[a].rotation.y = -i;
                e.sc[a].rotation.z = -0.35;
                e.leaves.push(a);
            }
            let m = e.m("#6B4A2B", "wood");
            e.ball(0.1, m, 0.3, 2.0, 0.08, 0);
            e.h = 2.3;
        }
        "bush" => {
            let l = e.mat("#459E48", "leaf", 0.9);
            for [x, y, z, r] in [[0.0, 0.3, 0.0, 0.38], [0.25, 0.25, 0.1, 0.28], [-0.24, 0.24, -0.05, 0.28]] {
                let b = e.ball(r, l, x, y, z, 0);
                e.leaves.push(b);
            }
            e.h = 0.7;
        }
        "flowers" => {
            let st = e.m("#3F8F3A", "leaf");
            let cols = ["#F05A7E", "#FFD43B", "#FFFFFF", "#B784F0", "#FF8A3D"];
            for s in 0..9 {
                let x = (lt(s as f32 + 1.0) - 0.5) * 0.7;
                let z = (lt(s as f32 + 7.0) - 0.5) * 0.7;
                e.bx(0.03, 0.28, 0.03, st, x, 0.14, z);
                let m = e.mat(cols[s % 5], "leaf", 0.7);
                let b = e.ball(0.07, m, x, 0.3, z, 0);
                e.leaves.push(b);
            }
            e.h = 0.4;
        }
        "cactus" => {
            let m = e.mat("#4E9A52", "leaf", 0.8);
            e.cyl(0.14, 0.16, 1.2, m, 0.0, 0.6, 0.0, 8);
            e.cyl(0.08, 0.08, 0.4, m, 0.24, 0.7, 0.0, 8);
            e.cyl(0.08, 0.08, 0.3, m, 0.3, 0.95, 0.0, 8);
            e.cyl(0.08, 0.08, 0.4, m, -0.22, 0.55, 0.0, 8);
            e.cyl(0.08, 0.08, 0.3, m, -0.28, 0.78, 0.0, 8);
            e.h = 1.2;
        }
        "crops" => {
            let m = e.m("#6B4528", "ground");
            e.bx(2.4, 0.08, 1.6, m, 0.0, 0.04, 0.0);
            let n = e.mat(if t % 2 == 1 { "#E2B93B" } else { "#5DAA3E" }, "leaf", 0.9);
            for s in 0..4 {
                for i in 0..7 {
                    let c = e.cone(0.12, 0.42, n, -1.05 + i as f32 * 0.35, 0.29, -0.6 + s as f32 * 0.4, 5);
                    e.leaves.push(c);
                }
            }
            e.h = 0.5;
        }
        "hay" => {
            let m = e.m("#E2C268", "wood");
            let c = e.cyl(0.32, 0.32, 0.5, m, 0.0, 0.32, 0.0, 14);
            e.sc[c].rotation.x = PI / 2.0;
            e.h = 0.64;
        }
        "car" | "truck" | "van" => {
            let wheel = e.mat("#1B1D22", "metal", 0.7);
            let glass = e.mat("#9FD3F5", "glass", 0.15);
            let wheels: Vec<(f32, f32, f32)>;
            if name == "car" {
                let n = e.mat(U1[t % 7], "paint", 0.35);
                e.bx(1.3, 0.34, 0.62, n, 0.0, 0.32, 0.0);
                e.bx(0.72, 0.3, 0.58, n, -0.08, 0.62, 0.0);
                e.bx(0.74, 0.22, 0.6, glass, -0.08, 0.64, 0.0);
                wheels = vec![(-0.42, 0.3, 0.15), (0.42, 0.3, 0.15), (-0.42, -0.3, 0.15), (0.42, -0.3, 0.15)];
                let m = e.mat("#FFF3C0", "light", 0.3);
                e.bx(0.04, 0.08, 0.5, m, 0.66, 0.36, 0.0);
                e.h = 0.8;
            } else if name == "truck" {
                let n = e.mat(U1[(t + 1) % 7], "paint", 0.4);
                e.bx(0.6, 0.75, 0.8, n, 0.85, 0.55, 0.0);
                e.bx(0.1, 0.32, 0.72, glass, 1.15, 0.72, 0.0);
                let m = e.mat("#E9ECEF", "metal", 0.5);
                e.bx(1.5, 0.95, 0.85, m, -0.25, 0.65, 0.0);
                wheels = [(-0.7, 0.4), (0.85, 0.4), (-0.7, -0.4), (0.85, -0.4), (-0.3, 0.4), (-0.3, -0.4)].iter().map(|&(a, b)| (a, b, 0.18)).collect();
                e.h = 1.15;
            } else {
                let n = e.mat(["#F5F5F5", "#F2C230", "#3D7BD9"][t % 3], "paint", 0.4);
                e.bx(1.5, 0.8, 0.75, n, 0.0, 0.55, 0.0);
                e.bx(0.1, 0.32, 0.66, glass, 0.75, 0.72, 0.0);
                wheels = vec![(-0.5, 0.36, 0.16), (0.5, 0.36, 0.16), (-0.5, -0.36, 0.16), (0.5, -0.36, 0.16)];
                e.h = 1.0;
            }
            for (x, z, r) in wheels {
                let w = e.cyl(r, r, 0.1, wheel, x, r, z, 12);
                e.sc[w].rotation.x = PI / 2.0;
            }
        }
        "tractor" => {
            let m = e.mat("#3E9A3E", "paint", 0.5);
            e.bx(0.9, 0.4, 0.5, m, 0.2, 0.45, 0.0);
            e.bx(0.45, 0.5, 0.55, m, -0.25, 0.85, 0.0);
            let g = e.mat("#9FD3F5", "glass", 0.2);
            e.bx(0.4, 0.35, 0.5, g, -0.25, 0.9, 0.0);
            let n = e.mat("#1B1D22", "metal", 0.8);
            for s in [0.36, -0.36] {
                let a = e.cyl(0.38, 0.38, 0.18, n, -0.3, 0.38, s, 14);
                e.sc[a].rotation.x = PI / 2.0;
                let b = e.cyl(0.2, 0.2, 0.14, n, 0.5, 0.2, s, 12);
                e.sc[b].rotation.x = PI / 2.0;
            }
            let m = e.m("#333", "metal");
            e.cyl(0.04, 0.05, 0.4, m, 0.45, 0.85, 0.1, 6);
            e.h = 1.15;
        }
        "boat" => {
            let m = e.mat("#F5F5F5", "paint", 0.4);
            let h = e.add(Geometry::cylinder_full(0.5, 0.3, 1.8, 12, 1, false, 0.0, PI), m, 0.0, 0.5, 0.0);
            e.sc[h].rotation.set(0.0, 0.0, -PI / 2.0);
            let m = e.m("#A7774A", "wood");
            e.bx(1.7, 0.06, 0.95, m, 0.0, 0.5, 0.0);
            let m = e.m("#8A5B34", "wood");
            e.cyl(0.03, 0.03, 1.8, m, 0.1, 1.3, 0.0, 6);
            let mut s = Shape::new();
            s.move_to(0.0, 0.0).line_to(0.8, 0.0).line_to(0.0, 1.4).close_path();
            let sail = e.sc.material(Material::standard(Color::css("#FFFFFF")).roughness(0.8).double_sided());
            e.mats.push(MatRole { m: sail, base: Color::css("#FFFFFF"), role: "cloth" });
            let o = e.add(Geometry::shape(&s, 12), sail, 0.14, 0.55, 0.0);
            e.roofs.push(o);
            e.h = 2.2;
        }
        "rocket" => {
            let m = e.m("#8E949C", "metal");
            e.cyl(1.0, 1.0, 0.12, m, 0.0, 0.06, 0.0, 16);
            let g = e.sc.group(e.g);
            let n = e.mat("#F2F2F2", "paint", 0.35);
            e.add_in(Geometry::cylinder(0.32, 0.36, 2.6, 16), n, 0.0, 1.45, 0.0, g);
            let m = e.mat("#E0483E", "paint", 0.4);
            let r = e.add_in(Geometry::cone(0.32, 0.8, 16), m, 0.0, 3.15, 0.0, g);
            e.roofs.push(r);
            let m2 = e.mat("#2A2E37", "glass", 0.2);
            e.add_in(Geometry::icosahedron(0.12, 1), m2, 0.0, 2.3, 0.32, g);
            for a in 0..3 {
                let r = a as f32 / 3.0 * PI * 2.0;
                let o = e.bx_in(0.05, 0.6, 0.4, m, r.cos() * 0.38, 0.5, r.sin() * 0.38, g);
                e.sc[o].rotation.y = -r;
            }
            let fm = e.m("#FF8A2A", "fire");
            let f = e.add_in(Geometry::cone(0.26, 1.0, 10), fm, 0.0, -0.3, 0.0, g);
            e.sc[f].rotation.x = PI;
            e.sc[f].cast_shadow = false;
            e.sc[f].scale = Vec3::splat(0.001);
            e.extra.push(g);
            e.extra.push(f);
            e.h = 3.6;
        }
        "fence" => {
            let m = e.m("#E9E2D2", "wood");
            for n in 0..7 {
                e.bx(0.08, 0.6, 0.06, m, -1.2 + n as f32 * 0.4, 0.3, 0.0);
            }
            for y in [0.2, 0.45] {
                e.bx(2.5, 0.06, 0.04, m, 0.0, y, 0.0);
            }
            e.h = 0.6;
        }
        "mailbox" => {
            let m = e.m("#8A5B34", "wood");
            e.bx(0.06, 0.7, 0.06, m, 0.0, 0.35, 0.0);
            let m = e.mat("#3D6FD9", "metal", 0.4);
            e.bx(0.22, 0.2, 0.36, m, 0.0, 0.78, 0.0);
            let m = e.m("#E0483E", "metal");
            e.bx(0.02, 0.12, 0.06, m, 0.12, 0.88, 0.1);
            e.h = 0.9;
        }
        "lamp" => {
            let m = e.mat("#2E3138", "metal", 0.4);
            e.cyl(0.04, 0.06, 1.8, m, 0.0, 0.9, 0.0, 8);
            e.bx(0.4, 0.05, 0.08, m, 0.15, 1.8, 0.0);
            let l = e.mat("#FFF3C0", "light", 0.3);
            e.bx(0.16, 0.08, 0.12, l, 0.3, 1.74, 0.0);
            e.h = 1.85;
        }
        "bench" => {
            let w = e.m("#A7774A", "wood");
            let n = e.m("#2E3138", "metal");
            e.bx(0.9, 0.06, 0.3, w, 0.0, 0.32, 0.0);
            let s = e.bx(0.9, 0.24, 0.05, w, 0.0, 0.5, -0.15);
            e.sc[s].rotation.x = -0.15;
            for x in [-0.38, 0.38] {
                e.bx(0.05, 0.32, 0.3, n, x, 0.16, 0.0);
            }
            e.h = 0.62;
        }
        "sign" => {
            let m = e.m("#8A5B34", "wood");
            e.bx(0.06, 1.0, 0.06, m, 0.0, 0.5, 0.0);
            let m = e.mat("#FFD43B", "paint", 0.5);
            e.bx(0.75, 0.42, 0.05, m, 0.0, 0.95, 0.04);
            if !e.text.is_empty() {
                let tx = e.text.clone();
                e.panel(&tx, 0.7, 0.36, "#FFD43B", "#2A2E37", 0.0, 0.95, 0.07, false);
            } else {
                let m = e.m("#2A2E37", "paint");
                e.bx(0.5, 0.06, 0.02, m, 0.0, 1.0, 0.07);
                e.bx(0.4, 0.06, 0.02, m, 0.0, 0.88, 0.07);
            }
            e.h = 1.16;
        }
        "statue" => {
            let m = e.m("#C8C2B6", "stone");
            e.bx(0.6, 0.5, 0.6, m, 0.0, 0.25, 0.0);
            let m = e.mat("#4E8C7A", "metal", 0.5);
            e.bx(0.24, 0.55, 0.18, m, 0.0, 0.78, 0.0);
            e.ball(0.13, m, 0.0, 1.15, 0.0, 1);
            let n = e.bx(0.07, 0.45, 0.07, m, 0.18, 1.2, 0.0);
            e.sc[n].rotation.z = -0.4;
            e.h = 1.4;
        }
        "fountain" => {
            let s = e.m("#C8C2B6", "stone");
            e.cyl(0.85, 0.9, 0.3, s, 0.0, 0.15, 0.0, 18);
            let w = e.m("#59C8F2", "water");
            e.cyl(0.75, 0.75, 0.06, w, 0.0, 0.29, 0.0, 18);
            e.cyl(0.1, 0.14, 0.7, s, 0.0, 0.6, 0.0, 10);
            e.cyl(0.35, 0.25, 0.1, s, 0.0, 0.95, 0.0, 14);
            let w2 = e.m("#BFE9FF", "water");
            let n = e.cyl(0.04, 0.08, 0.5, w2, 0.0, 1.2, 0.0, 8);
            e.sc[n].cast_shadow = false;
            e.sc[n].scale.y = 0.85 + (time * 6.0).sin() * 0.15;
            e.h = 1.45;
        }
        "flag" => {
            let m = e.mat("#C9CED6", "metal", 0.4);
            e.cyl(0.03, 0.04, 2.2, m, 0.0, 1.1, 0.0, 8);
            let n = e.sc.group(e.g);
            e.sc[n].position.set(0.0, 1.95, 0.0);
            let s = e.m(["#E0483E", "#3D7BD9", "#2FA36B", "#F2C230"][t % 4], "cloth");
            for a in 0..5 {
                let o = e.bx_in(0.14, 0.42, 0.02, s, 0.08 + a as f32 * 0.14, 0.0, 0.0, n);
                e.sc[o].position.z = (time * 5.0 - a as f32 * 0.9).sin() * 0.05 * a as f32 * 0.4;
            }
            e.h = 2.2;
        }
        "campfire" => {
            let w = e.m("#6B4527", "wood");
            for a in 0..4 {
                let r = e.cyl(0.05, 0.05, 0.6, w, 0.0, 0.08, 0.0, 6);
                e.sc[r].rotation.z = PI / 2.0;
                e.sc[r].rotation.y = a as f32 / 4.0 * PI;
            }
            let n = e.m("#8E8C88", "stone");
            for a in 0..8 {
                let ang = a as f32 / 8.0 * PI * 2.0;
                e.ball(0.09, n, ang.cos() * 0.4, 0.06, ang.sin() * 0.4, 0);
            }
            let f1 = e.m("#FF8A2A", "fire");
            let s = e.cone(0.2, 0.55, f1, 0.0, 0.35, 0.0, 6);
            let f2 = e.m("#FFD43B", "fire");
            let i = e.cone(0.12, 0.4, f2, 0.03, 0.3, 0.02, 6);
            e.sc[s].cast_shadow = false;
            e.sc[i].cast_shadow = false;
            e.sc[s].scale = vec3(1.0, 0.8 + (time * 9.0).sin().abs() * 0.3, 1.0);
            e.sc[i].scale = vec3(1.0, 0.8 + (time * 13.0 + 1.0).sin().abs() * 0.35, 1.0);
            e.h = 0.7;
        }
        "solar" => {
            let m = e.mat("#C9CED6", "metal", 0.4);
            let n = e.mat("#1F3A6B", "glass", 0.2);
            for s in 0..3 {
                let x = -0.6 + s as f32 * 0.6;
                e.bx(0.05, 0.4, 0.05, m, x, 0.2, 0.2);
                let i = e.bx(0.55, 0.04, 0.9, n, x, 0.42, 0.0);
                e.sc[i].rotation.x = -0.5;
            }
            e.h = 0.7;
        }
        "windmill" => {
            let m = e.mat("#F2F2F2", "metal", 0.5);
            e.cyl(0.07, 0.12, 3.2, m, 0.0, 1.6, 0.0, 10);
            let m = e.mat("#E9ECEF", "metal", 0.5);
            e.bx(0.22, 0.2, 0.36, m, 0.0, 3.2, 0.0);
            let hub = e.sc.group(e.g);
            e.sc[hub].position.set(0.0, 3.2, 0.2);
            e.sc[hub].rotation.z = time * 1.6;
            let n = e.mat("#FFFFFF", "metal", 0.4);
            for s in 0..3 {
                let a = e.sc.group(hub);
                e.sc[a].rotation.z = s as f32 / 3.0 * PI * 2.0;
                e.bx_in(0.1, 1.3, 0.03, n, 0.0, 0.65, 0.0, a);
            }
            e.h = 4.4;
        }
        "dish" => {
            let m = e.m("#8E949C", "metal");
            e.cyl(0.05, 0.08, 0.6, m, 0.0, 0.3, 0.0, 8);
            let d = e.sc.material(Material::standard(Color::css("#F2F2F2")).roughness(0.4).double_sided());
            e.mats.push(MatRole { m: d, base: Color::css("#F2F2F2"), role: "metal" });
            let o = e.add(Geometry::sphere_full(0.5, 16, 8, 0.0, PI * 2.0, 0.0, PI / 2.6), d, 0.0, 0.8, 0.0);
            e.sc[o].rotation.x = -2.2;
            e.h = 1.2;
        }
        "server" => {
            let m = e.mat("#22252C", "metal", 0.4);
            e.bx(0.6, 1.6, 0.6, m, 0.0, 0.8, 0.0);
            let rail = e.m("#3A3F48", "metal");
            for n in 0..8 {
                let nf = n as f32;
                e.bx(0.5, 0.02, 0.02, rail, 0.0, 0.2 + nf * 0.17, 0.31);
                let l = e.m(if n % 3 != 0 { "#3BE07A" } else { "#3BA4FF" }, "fire");
                e.bx(0.05, 0.04, 0.02, l, 0.18, 0.27 + nf * 0.17, 0.31);
                let on = lt(nf + (time * 6.0).floor() * 7.0) > 0.4;
                set_emissive(e.sc, l, if on { 1.4 } else { 0.15 });
            }
            e.h = 1.6;
        }
        "desk" => {
            let w = e.m("#C9A27A", "wood");
            e.bx(1.1, 0.06, 0.55, w, 0.0, 0.72, 0.0);
            let k = e.m("#2E3138", "metal");
            for (x, z) in [(-0.5, -0.22), (0.5, -0.22), (-0.5, 0.22), (0.5, 0.22)] {
                e.bx(0.05, 0.72, 0.05, k, x, 0.36, z);
            }
            let b = e.m("#1B1D22", "metal");
            e.bx(0.6, 0.38, 0.04, b, 0.0, 1.0, -0.15);
            let sm = e.m("#3BA4FF", "fire");
            e.bx(0.54, 0.32, 0.02, sm, 0.0, 1.0, -0.12);
            set_emissive(e.sc, sm, 0.8);
            e.bx(0.05, 0.16, 0.05, b, 0.0, 0.82, -0.17);
            e.bx(0.36, 0.02, 0.14, k, 0.0, 0.76, 0.08);
            let c = e.m("#2A2E37", "cloth");
            e.bx(0.45, 0.06, 0.45, c, 0.0, 0.45, 0.55);
            e.bx(0.45, 0.5, 0.06, c, 0.0, 0.72, 0.78);
            e.h = 1.2;
        }
        "coins" => {
            let m = e.mat("#F2C230", "metal", 0.25);
            for n in 0..4 {
                let x = (n % 2) as f32 * 0.3 - 0.15;
                let z = (n / 2) as f32 * 0.3 - 0.15;
                let a = 3 + (lt(n as f32 + 3.0) * 6.0).floor() as usize;
                for r in 0..a {
                    e.cyl(0.13, 0.13, 0.05, m, x + (lt(r as f32 + n as f32 * 9.0) - 0.5) * 0.03, 0.03 + r as f32 * 0.055, z, 14);
                }
            }
            e.h = 0.5;
        }
        "gold" => {
            let m = e.mat("#E8B923", "metal", 0.25);
            for s in 0..3 {
                e.bx(0.36, 0.12, 0.18, m, -0.38 + s as f32 * 0.38, 0.06, 0.0);
            }
            for s in 0..2 {
                e.bx(0.36, 0.12, 0.18, m, -0.19 + s as f32 * 0.38, 0.18, 0.0);
            }
            e.bx(0.36, 0.12, 0.18, m, 0.0, 0.3, 0.0);
            e.h = 0.36;
        }
        "chest" => {
            let m = e.m("#8A5B34", "wood");
            e.bx(0.7, 0.4, 0.45, m, 0.0, 0.2, 0.0);
            let m = e.m("#7A4E2C", "wood");
            let l = e.add(Geometry::cylinder_full(0.225, 0.225, 0.7, 12, 1, false, 0.0, PI), m, 0.0, 0.4, 0.0);
            e.sc[l].rotation.set(0.0, 0.0, PI / 2.0);
            let g = e.mat("#E8B923", "metal", 0.3);
            e.bx(0.72, 0.06, 0.47, g, 0.0, 0.3, 0.0);
            e.bx(0.1, 0.12, 0.02, g, 0.0, 0.36, 0.24);
            e.h = 0.62;
        }
        "grill" => {
            let m = e.mat("#1B1D22", "metal", 0.4);
            e.add(Geometry::sphere_full(0.28, 14, 8, 0.0, PI * 2.0, PI / 2.0, PI / 2.0), m, 0.0, 0.8, 0.0);
            e.add(Geometry::sphere_full(0.28, 14, 8, 0.0, PI * 2.0, 0.0, PI / 2.4), m, 0.0, 0.82, 0.0);
            for n in 0..3 {
                let a = n as f32 * 2.1;
                let s = e.bx(0.03, 0.7, 0.03, m, a.cos() * 0.18, 0.35, a.sin() * 0.18);
                e.sc[s].rotation.z = a.cos() * 0.15;
            }
            e.h = 1.1;
        }
        "swing" => {
            let m = e.mat("#D9483B", "metal", 0.5);
            for x in [-0.75, 0.75] {
                for s in [-0.3f32, 0.3] {
                    let i = e.cyl(0.04, 0.04, 1.6, m, x, 0.75, s * 0.5, 6);
                    e.sc[i].rotation.x = s;
                }
            }
            let top = e.cyl(0.04, 0.04, 1.6, m, 0.0, 1.52, 0.0, 6);
            e.sc[top].rotation.z = PI / 2.0;
            let chain = e.m("#8E949C", "metal");
            let seat = e.m("#2E3138", "wood");
            for n in [-0.35f32, 0.35] {
                let s = e.sc.group(e.g);
                e.sc[s].position.set(n, 1.5, 0.0);
                e.bx_in(0.01, 1.1, 0.01, chain, -0.12, -0.55, 0.0, s);
                e.bx_in(0.01, 1.1, 0.01, chain, 0.12, -0.55, 0.0, s);
                e.bx_in(0.3, 0.04, 0.16, seat, 0.0, -1.1, 0.0, s);
                e.sc[s].rotation.x = (time * 2.0 + n * 4.0).sin() * 0.35;
            }
            e.h = 1.6;
        }
        "trampoline" => {
            let m = e.m("#1B1D22", "cloth");
            e.cyl(0.8, 0.8, 0.06, m, 0.0, 0.5, 0.0, 20);
            let m = e.m("#3D7BD9", "paint");
            let r = e.add(Geometry::torus(0.8, 0.05, 6, 24, PI * 2.0), m, 0.0, 0.52, 0.0);
            e.sc[r].rotation.x = PI / 2.0;
            let m = e.m("#8E949C", "metal");
            for i in 0..4 {
                let a = i as f32 * 1.57;
                e.bx(0.04, 0.5, 0.04, m, a.cos() * 0.75, 0.25, a.sin() * 0.75);
            }
            e.h = 0.6;
        }
        "hottub" => {
            let m = e.m("#8A5B34", "wood");
            e.cyl(0.65, 0.65, 0.55, m, 0.0, 0.27, 0.0, 16);
            let w = e.m("#59C8F2", "water");
            let o = e.cyl(0.56, 0.56, 0.04, w, 0.0, 0.53, 0.0, 16);
            e.sc[o].cast_shadow = false;
            e.h = 0.6;
        }
        "crane" => {
            let m = e.mat("#F2C230", "metal", 0.5);
            e.bx(0.32, 4.6, 0.32, m, 0.0, 2.3, 0.0);
            let br = e.m("#C99A1A", "metal");
            let mut s = 0.3;
            while s < 4.6 {
                let i = e.bx(0.02, 0.45, 0.02, br, 0.0, s, 0.17);
                e.sc[i].rotation.z = 0.6;
                s += 0.4;
            }
            let n = e.sc.group(e.g);
            e.sc[n].position.set(0.0, 4.6, 0.0);
            e.bx_in(3.2, 0.2, 0.2, m, 0.9, 0.1, 0.0, n);
            let k = e.m("#2E3138", "metal");
            e.bx_in(0.5, 0.4, 0.4, k, -0.6, 0.3, 0.0, n);
            let st = e.m("#8E949C", "stone");
            e.bx_in(0.4, 0.3, 0.3, st, -0.6, -0.1, 0.0, n);
            let c = e.m("#333", "metal");
            e.bx_in(0.01, 1.4, 0.01, c, 2.2, -0.7, 0.0, n);
            let r = e.m("#E0483E", "metal");
            e.bx_in(0.3, 0.2, 0.3, r, 2.2, -1.4, 0.0, n);
            e.roofs.push(n);
            e.sc[n].rotation.y = (time * 0.4).sin() * 0.6;
            e.h = 4.9;
        }
        "billboard" => {
            let m = e.m("#5A5E66", "metal");
            for x in [-0.6, 0.6] {
                e.bx(0.08, 1.4, 0.08, m, x, 0.7, 0.0);
            }
            let m = e.m("#2A2E37", "metal");
            e.bx(1.8, 0.9, 0.08, m, 0.0, 1.75, 0.0);
            let n = ["#FFD43B", "#3BA4FF", "#4ADE80"][t % 3];
            if !e.text.is_empty() {
                let tx = e.text.clone();
                e.panel(&tx, 1.7, 0.8, n, "#111318", 0.0, 1.75, 0.045, true);
            } else {
                let m = e.mat(n, "light", 0.4);
                e.bx(1.7, 0.8, 0.02, m, 0.0, 1.75, 0.05);
            }
            e.h = 2.2;
        }
        "atm" => {
            let m = e.mat("#2F6FD9", "metal", 0.4);
            e.bx(0.5, 1.2, 0.4, m, 0.0, 0.6, 0.0);
            let s = e.m("#9FE7FF", "fire");
            e.bx(0.32, 0.24, 0.02, s, 0.0, 0.85, 0.21);
            set_emissive(e.sc, s, 0.7);
            let m = e.m("#1B1D22", "metal");
            e.bx(0.3, 0.06, 0.08, m, 0.0, 0.6, 0.22);
            e.h = 1.2;
        }
        "money" => {
            let g = e.mat("#6FAF5B", "paint", 0.7);
            let w = e.mat("#EDE6C8", "paint", 0.7);
            let mut s = vec![];
            for i in 0..3 {
                for a in 0..3 {
                    s.push([-0.36 + a as f32 * 0.36, 0.0, -0.22 + i as f32 * 0.22]);
                }
            }
            for i in 0..2 {
                for a in 0..2 {
                    s.push([-0.18 + a as f32 * 0.36, 0.2, -0.11 + i as f32 * 0.22]);
                }
            }
            s.push([0.0, 0.4, 0.0]);
            for [x, y, z] in s {
                let o = e.sc.group(e.g);
                e.sc[o].position.set(x, y, z);
                e.bx_in(0.34, 0.2, 0.2, g, 0.0, 0.1, 0.0, o);
                e.bx_in(0.08, 0.205, 0.205, w, 0.0, 0.1, 0.0, o);
                e.extra.push(o);
            }
            e.h = 0.6;
        }
        "volcano" => {
            let m = e.mat("#6E5E52", "stone", 0.95);
            e.cyl(0.5, 1.65, 2.2, m, 0.0, 1.1, 0.0, 11);
            let m = e.mat("#4A3E36", "stone", 0.95);
            e.cyl(0.42, 0.5, 0.1, m, 0.0, 2.22, 0.0, 11);
            let l = e.m("#FF6A1A", "fire");
            let n = e.cyl(0.36, 0.36, 0.06, l, 0.0, 2.25, 0.0, 12);
            e.sc[n].cast_shadow = false;
            e.extra.push(n);
            let s = e.m("#FF7A1A", "fire");
            for i in 0..4 {
                let a = i as f32 * 1.7 + 0.4;
                let r = e.sc.group(e.g);
                e.sc[r].position.set(a.cos() * 0.48, 2.2, a.sin() * 0.48);
                e.sc[r].rotation.y = -a;
                let o = e.sc.group(r);
                e.sc[o].rotation.z = (1.15f32).atan2(2.2);
                let lv = e.bx_in(0.05, 2.45, 0.22, s, 0.03, -1.22, 0.0, o);
                e.sc[lv].cast_shadow = false;
                e.sc[o].scale.y = 0.001;
                e.extra.push(o);
            }
            e.h = 2.3;
        }
        "person" => {
            e.person(0.0, 0.0, t, 0.0, 1.15);
            e.h = 1.1;
        }
        "crowd" => {
            for n in 0..6 {
                let nf = n as f32;
                let tf = t as f32;
                e.person((lt(nf + tf) - 0.5) * 1.3, (lt(nf * 3.0 + tf) - 0.5) * 1.1, t + n, (lt(nf + 5.0) - 0.5) * 1.2, 1.1);
            }
            e.h = 1.05;
        }
        "dog" => {
            let n = e.m(["#C9873E", "#2A2522", "#EDE3D0"][t % 3], "cloth");
            e.bx(0.5, 0.2, 0.2, n, 0.0, 0.3, 0.0);
            e.bx(0.2, 0.2, 0.18, n, 0.3, 0.45, 0.0);
            let m = e.m("#2A2522", "skin");
            e.bx(0.1, 0.08, 0.1, m, 0.43, 0.42, 0.0);
            for (x, z) in [(-0.18, 0.07), (0.18, 0.07), (-0.18, -0.07), (0.18, -0.07)] {
                e.bx(0.06, 0.22, 0.06, n, x, 0.11, z);
            }
            let s = e.bx(0.04, 0.2, 0.04, n, -0.27, 0.45, 0.0);
            e.sc[s].rotation.x = (time * 12.0).sin() * 0.6;
            e.h = 0.55;
        }
        "cow" => {
            let w = e.m("#F4F1EA", "cloth");
            let b = e.m("#1F1C1A", "cloth");
            e.bx(1.0, 0.5, 0.45, w, 0.0, 0.7, 0.0);
            e.bx(0.36, 0.3, 0.3, w, 0.62, 0.85, 0.0);
            let m = e.m("#E9A3A3", "skin");
            e.bx(0.14, 0.14, 0.26, m, 0.8, 0.78, 0.0);
            e.bx(0.3, 0.3, 0.02, b, -0.15, 0.75, 0.235);
            e.bx(0.25, 0.2, 0.02, b, 0.2, 0.8, -0.235);
            for (x, z) in [(-0.38, 0.15), (0.38, 0.15), (-0.38, -0.15), (0.38, -0.15)] {
                e.bx(0.1, 0.45, 0.1, w, x, 0.23, z);
            }
            e.h = 1.1;
        }
        "robot" => {
            let m = e.mat("#AEB6C2", "metal", 0.35);
            e.bx(0.4, 0.45, 0.3, m, 0.0, 0.6, 0.0);
            e.bx(0.3, 0.26, 0.26, m, 0.0, 0.98, 0.0);
            let eye = e.m("#3BE0FF", "fire");
            for x in [-0.07, 0.07] {
                let s = e.bx(0.06, 0.05, 0.02, eye, x, 1.0, 0.14);
                e.sc[s].cast_shadow = false;
            }
            let l = e.m("#6E7682", "metal");
            for x in [-0.1, 0.1] {
                e.bx(0.1, 0.38, 0.12, l, x, 0.19, 0.0);
            }
            for x in [-0.26, 0.26] {
                e.bx(0.08, 0.36, 0.1, m, x, 0.6, 0.0);
            }
            e.cyl(0.01, 0.01, 0.2, m, 0.0, 1.2, 0.0, 4);
            let g = e.g;
            e.sc[g].rotation.y = (time * 1.4).sin() * 0.3;
            e.h = 1.25;
        }
        _ => {
            // rock (and anything unknown)
            let m = e.m("#8E8C88", "stone");
            let r = e.add(Geometry::dodecahedron(0.42, 0), m, 0.0, 0.22, 0.0);
            e.sc[r].scale = vec3(1.1, 0.7, 0.9);
            e.h = 0.5;
        }
    }
}

/// `Fu`: each piece's height (built once into a throwaway scene).
pub(crate) fn piece_height(name: &str) -> f32 {
    static H: OnceLock<HashMap<&'static str, f32>> = OnceLock::new();
    H.get_or_init(|| {
        let mut m = HashMap::new();
        for n in super::ALL_PIECES {
            let mut sc = Scene::new();
            let root = sc.root();
            let mut p = Piece::new(&mut sc, root, 0.0, "");
            build(&mut p, n, 0);
            m.insert(n, p.h);
        }
        m
    })
    .get(name)
    .copied()
    .unwrap_or(1.5)
}
