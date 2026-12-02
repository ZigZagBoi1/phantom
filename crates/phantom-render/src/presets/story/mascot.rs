//! The story mascot: pose (`xce`, `kce`, `Sce`, `q4`), rig (`Wg`, `K4`), the three
//! art-mode scenes (`_ce`, `Mce`, `Cce`, `Ace`, `A8`), the frame render (`Ox`, with the
//! ps2 dither `Nce`) and the 2D compositing (`Y4`). three.js → `gfx3d`.

use std::f32::consts::PI;
use std::sync::Arc;

use crate::gfx3d::{self as g, vec3, Geometry, Light, Material, MatId, NodeId, PerspectiveCamera, Renderer, Scene, Side, Texture};
use crate::Canvas;

use super::super::kit::{self, Beat, Frame, H, W};

const DR: f32 = PI / 180.0;

// ───────────────────────────── pose ─────────────────────────────

/// `xce`-shaped pose.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    lean: f32,
    twist: f32,
    tilt: f32,
    lift: f32,
    head_pitch: f32,
    head_yaw: f32,
    head_roll: f32,
    l_arm: [f32; 3],
    r_arm: [f32; 3],
    eye_open: f32,
    eye_scale: f32,
    eye_up: f32,
    happy: f32,
    brow: f32,
    brow_lift: f32,
    smile: f32,
    mouth: f32,
    spread: f32,
}

/// `xce`: rest pose.
const REST: Pose = Pose {
    lean: 0.0,
    twist: 0.0,
    tilt: 0.0,
    lift: 0.0,
    head_pitch: 0.0,
    head_yaw: 0.0,
    head_roll: 0.0,
    l_arm: [12.0, 5.0, 18.0],
    r_arm: [12.0, 5.0, 18.0],
    eye_open: 1.0,
    eye_scale: 1.0,
    eye_up: 0.0,
    happy: 0.0,
    brow: 0.0,
    brow_lift: 0.0,
    smile: 0.45,
    mouth: 0.0,
    spread: 0.0,
};

/// The keys an action sets (the JS object returned by `kce`).
#[derive(Default, Clone, Copy)]
struct Partial {
    lean: Option<f32>,
    twist: Option<f32>,
    tilt: Option<f32>,
    lift: Option<f32>,
    head_pitch: Option<f32>,
    head_yaw: Option<f32>,
    head_roll: Option<f32>,
    l_arm: Option<[f32; 3]>,
    r_arm: Option<[f32; 3]>,
    eye_open: Option<f32>,
    eye_scale: Option<f32>,
    eye_up: Option<f32>,
    happy: Option<f32>,
    brow: Option<f32>,
    brow_lift: Option<f32>,
    smile: Option<f32>,
    mouth: Option<f32>,
}

use std::f32::consts::PI as _PI;
fn bi(x: f32) -> f32 {
    x.sin()
}

/// `kce(action, local, talk)`.
fn action_pose(action: &str, t: f32, n: f32) -> Partial {
    let mut p = Partial::default();
    match action {
        "point" => {
            p.r_arm = Some([118.0, 28.0, 4.0]);
            p.l_arm = Some([14.0, 0.0, 40.0]);
            p.head_yaw = Some(-14.0);
            p.head_pitch = Some(-12.0);
            p.twist = Some(-10.0);
            p.smile = Some(0.6);
        }
        "present" => {
            p.l_arm = Some([72.0, 42.0, 14.0]);
            p.r_arm = Some([14.0, 4.0, 22.0]);
            p.head_yaw = Some(22.0);
            p.head_pitch = Some(-6.0);
            p.twist = Some(12.0);
            p.smile = Some(0.7);
        }
        "shrug" => {
            p.l_arm = Some([42.0, 32.0, 95.0]);
            p.r_arm = Some([42.0, 32.0, 95.0]);
            p.lift = Some(0.04 + bi(t * 3.0) * 0.015);
            p.head_roll = Some(13.0);
            p.brow = Some(10.0);
            p.brow_lift = Some(0.05);
            p.smile = Some(-0.25);
            p.eye_open = Some(0.85);
        }
        "shock" => {
            let s = if t < 0.45 { bi(_PI * t / 0.45) * 0.32 } else { 0.0 };
            p.l_arm = Some([150.0, 18.0, 32.0]);
            p.r_arm = Some([150.0, 18.0, 32.0]);
            p.lean = Some(-12.0);
            p.lift = Some(s);
            p.eye_scale = Some(1.55);
            p.mouth = Some(0.95);
            p.brow_lift = Some(0.09);
            p.brow = Some(6.0);
            p.smile = Some(0.0);
            p.head_roll = Some(bi(t * 40.0) * 3.0 * (1.0 - t * 2.0).max(0.0));
        }
        "cheer" => {
            let s = bi(t * 9.0);
            p.l_arm = Some([158.0 + s * 12.0, 8.0, 12.0]);
            p.r_arm = Some([158.0 - s * 12.0, 8.0, 12.0]);
            p.lift = Some(bi(t * 5.2).abs() * 0.12);
            p.happy = Some(1.0);
            p.smile = Some(1.0);
            p.mouth = Some(n.max(0.55));
            p.head_roll = Some(bi(t * 5.2) * 6.0);
        }
        "think" => {
            p.r_arm = Some([18.0, 72.0, 138.0]);
            p.l_arm = Some([28.0, 48.0, 108.0]);
            p.head_pitch = Some(-12.0);
            p.head_yaw = Some(14.0);
            p.head_roll = Some(9.0);
            p.eye_up = Some(0.05);
            p.brow = Some(-8.0);
            p.smile = Some(0.0);
            p.mouth = Some(0.0);
        }
        "wave" => {
            p.r_arm = Some([142.0, 14.0, 22.0 + bi(t * 10.0) * 28.0]);
            p.l_arm = Some([12.0, 4.0, 20.0]);
            p.head_roll = Some(8.0);
            p.smile = Some(0.9);
            p.happy = Some(if n > 0.05 { 0.0 } else { 1.0 });
        }
        "facepalm" => {
            p.r_arm = Some([20.0, 88.0, 152.0]);
            p.l_arm = Some([10.0, 0.0, 12.0]);
            p.head_pitch = Some(26.0);
            p.lean = Some(10.0);
            p.smile = Some(-0.5);
            p.eye_open = Some(0.1);
            p.lift = Some(-0.02);
        }
        "sad" => {
            p.lean = Some(14.0);
            p.head_pitch = Some(24.0);
            p.l_arm = Some([4.0, 0.0, 6.0]);
            p.r_arm = Some([4.0, 0.0, 6.0]);
            p.eye_open = Some(0.6);
            p.brow = Some(22.0);
            p.smile = Some(-0.85);
            p.lift = Some(-0.04 + bi(t * 1.4) * 0.01);
        }
        "laugh" => {
            let s = bi(t * 18.0);
            p.lean = Some(-10.0);
            p.tilt = Some(s * 4.0);
            p.l_arm = Some([26.0, 34.0, 72.0]);
            p.r_arm = Some([26.0, 34.0, 72.0]);
            p.happy = Some(1.0);
            p.smile = Some(1.0);
            p.mouth = Some(0.65 + s.abs() * 0.3);
            p.lift = Some(s.abs() * 0.03);
        }
        _ => {
            p.r_arm = Some([20.0, 24.0 + bi(t * 1.7) * 10.0, 48.0 + bi(t * 2.3) * 22.0 * (n * 3.0 + 0.3).min(1.0)]);
            p.l_arm = Some([15.0, 10.0, 26.0 + bi(t * 1.9 + 1.0) * 12.0]);
            p.head_yaw = Some(bi(t * 0.8) * 7.0);
            p.head_roll = Some(bi(t * 1.1) * 3.0);
            p.smile = Some(0.5);
        }
    }
    p
}

/// `Sce(base, partial, k)`: blend only the keys the action set.
fn blend(e: &Pose, t: &Partial, k: f32) -> Pose {
    let mut s = *e;
    macro_rules! f {
        ($($n:ident),*) => {$( if let Some(a) = t.$n { s.$n = e.$n + (a - e.$n) * k; } )*};
    }
    f!(lean, twist, tilt, lift, head_pitch, head_yaw, head_roll, eye_open, eye_scale, eye_up, happy, brow, brow_lift, smile, mouth);
    if let Some(a) = t.l_arm {
        s.l_arm = [0, 1, 2].map(|i| e.l_arm[i] + (a[i] - e.l_arm[i]) * k);
    }
    if let Some(a) = t.r_arm {
        s.r_arm = [0, 1, 2].map(|i| e.r_arm[i] + (a[i] - e.r_arm[i]) * k);
    }
    s
}

/// `q4(opts)`: spring into the action pose, idle bob, talk nod and a blink every ~3.2 s.
fn pose(action: &str, local: f32, t: f32, talk: f32) -> Pose {
    let k = kit::spring(local.max(0.0) / 0.45);
    let mut n = blend(&REST, &action_pose(action, local, talk), k.min(1.08));
    n.lift += bi(t * 2.1) * 0.012;
    n.head_pitch += talk * 4.0 * bi(t * 7.0);
    let s = (t / 3.2).floor();
    let i = s * 3.2 + 0.4 + kit::hash01(s) * 2.2;
    if (t - i).abs() < 0.07 {
        n.eye_open = 0.08;
    }
    n
}

// ───────────────────────────── rig ─────────────────────────────

struct Rig {
    hips: NodeId,
    torso: NodeId,
    head: NodeId,
    l_shoulder: NodeId,
    r_shoulder: NodeId,
    l_elbow: NodeId,
    r_elbow: NodeId,
    l_leg: NodeId,
    r_leg: NodeId,
    eyes: [NodeId; 2],
    happy_eyes: [NodeId; 2],
    brows: [NodeId; 2],
    mouth_open: NodeId,
    smile: NodeId,
    antenna: NodeId,
    body: [MatId; 2],
    limbs: MatId,
    glow: [MatId; 2],
    head_anchor: NodeId,
}

/// Material factory per art mode (`e.mat(color, {glossy})`).
type MatFn<'a> = dyn Fn(&mut Scene, &str, bool) -> MatId + 'a;

struct RigOpts<'a> {
    seg: f32,
    outline: Option<(MatId, f32)>,
    mat: &'a MatFn<'a>,
}

fn segs(x: f32) -> u32 {
    (x.floor() as u32).max(1)
}

/// `Mce(w)`: the inverted-hull outline: the same geometry pushed out along its normals.
fn outline_geometry(geo: &Geometry, w: f32) -> Geometry {
    let mut o = geo.clone();
    for i in 0..o.positions.len() {
        let n = o.normals[i].normalize();
        o.positions[i] = o.positions[i] + n * w;
    }
    o
}

/// `Wg(opts)` without a `person` (the story mascot is always the robot).
fn build_rig(sc: &mut Scene, parent: NodeId, o: &RigOpts) -> Rig {
    let t = o.seg;
    let mesh = |sc: &mut Scene, parent: NodeId, geo: Geometry, mat: MatId, outline: bool| -> NodeId {
        let geo = Arc::new(geo);
        let id = sc.mesh(parent, geo.clone(), mat);
        if outline {
            if let Some((om, w)) = o.outline {
                sc.mesh(id, Arc::new(outline_geometry(&geo, w)), om);
            }
        }
        id
    };
    let m = o.mat;
    let mo = m(sc, "#8B5CF6", false);
    let ml = m(sc, "#A78BFA", false);
    let mc = m(sc, "#7C3AED", false);
    let mh = m(sc, "#EDE9FE", false);
    let mu = m(sc, "#1A1626", true);
    let mf = m(sc, "#F5F3FF", false);
    let mp = m(sc, "#2A2340", false);
    let mm = m(sc, "#FACC15", true);
    let mg = sc.material(Material::basic("#7DF9E9"));
    let mw = sc.material(Material::basic("#C084FC"));

    let y = sc.group(parent);
    let b = sc.group(y);
    sc[b].position.y = 0.62;
    let legs: Vec<NodeId> = [-1.0f32, 1.0]
        .iter()
        .map(|&re| {
            let ge = sc.group(b);
            sc[ge].position.set(re * 0.2, 0.0, 0.0);
            let de = mesh(sc, ge, Geometry::capsule(0.13, 0.26, segs((t / 2.0).max(2.0)), segs(t)), mc, true);
            sc[de].position.y = -0.25;
            let ce = mesh(sc, ge, Geometry::rounded_box(0.3, 0.16, 0.4, segs((t / 4.0).max(1.0)), 0.07), mp, true);
            sc[ce].position.set(0.0, -0.54, 0.06);
            ge
        })
        .collect();
    let x = sc.group(b);
    let k = mesh(sc, x, Geometry::capsule(0.4, 0.36, segs(t / 2.0), segs(t * 1.5)), mo, true);
    sc[k].position.y = 0.38;
    let s = mesh(sc, x, Geometry::cylinder(0.25, 0.25, 0.05, segs(t * 2.0)), mh, true);
    sc[s].rotation.x = PI / 2.0;
    sc[s].scale.set(1.0, 1.0, 1.18);
    sc[s].position.set(0.0, 0.3, 0.395);
    let tt = mesh(sc, x, Geometry::cylinder(0.075, 0.075, 0.04, segs(t * 1.5)), mm, true);
    sc[tt].rotation.x = PI / 2.0;
    sc[tt].position.set(0.17, 0.66, 0.36);
    let a = sc.group(x);
    sc[a].position.y = 0.95;
    let head = sc.group(a);
    sc[head].position.y = 0.04;
    let c = mesh(sc, head, Geometry::rounded_box(1.16, 0.96, 0.96, segs((t / 2.0).max(2.0)), 0.3), ml, true);
    sc[c].position.y = 0.48;
    let visor = mesh(sc, head, Geometry::rounded_box(0.92, 0.62, 0.12, segs((t / 4.0).max(1.0)), 0.06), mu, false);
    sc[visor].position.set(0.0, 0.46, 0.44);
    for ge in [-1.0f32, 1.0] {
        let de = mesh(sc, head, Geometry::cylinder(0.15, 0.15, 0.12, segs(t * 1.5)), mu, true);
        sc[de].rotation.z = PI / 2.0;
        sc[de].position.set(ge * 0.6, 0.46, 0.0);
    }
    let stalk = mesh(sc, head, Geometry::cylinder(0.025, 0.03, 0.26, segs(t.max(5.0))), mu, true);
    sc[stalk].position.y = 1.07;
    let antenna = mesh(sc, head, Geometry::sphere(0.08, segs(t), segs(t)), mw, false);
    sc[antenna].position.y = 1.23;
    let anchor = sc.group(head);
    sc[anchor].position.set(0.0, 0.5, 0.4);
    let (pz, nn, ex) = (0.505, 1.0, 0.2);
    let eyes = [-1.0f32, 1.0].map(|re| {
        let id = mesh(sc, head, Geometry::sphere(nn * 0.1, segs(t), segs(t)), mg, false);
        sc[id].position.set(ex * re, 0.53, pz);
        id
    });
    let happy_eyes = [-1.0f32, 1.0].map(|re| {
        let id = mesh(sc, head, Geometry::torus(nn * 0.085, nn * 0.026, 6, segs((t * 1.5).max(8.0)), PI), mg, false);
        sc[id].position.set(ex * re, 0.5, pz);
        sc[id].visible = false;
        id
    });
    let brows = [-1.0f32, 1.0].map(|re| {
        let id = mesh(sc, head, Geometry::cube(0.19, 0.04, 0.02), mg, false);
        sc[id].position.set(ex * re, 0.69, pz);
        id
    });
    let mouth_open = mesh(sc, head, Geometry::sphere(nn * 0.1, segs(t), segs(t)), mg, false);
    sc[mouth_open].position.set(0.0, 0.31, pz);
    let smile = mesh(sc, head, Geometry::torus(nn * 0.1, nn * 0.024, 6, segs((t * 1.5).max(8.0)), PI), mg, false);
    sc[smile].position.set(0.0, 0.35, pz);
    let arm = |sc: &mut Scene, re: f32| -> (NodeId, NodeId) {
        let ge = sc.group(x);
        sc[ge].position.set(re * 0.5, 0.74, 0.0);
        let de = mesh(sc, ge, Geometry::capsule(0.11, 0.2, segs((t / 2.0).max(2.0)), segs(t)), mc, true);
        sc[de].position.y = -0.19;
        let ce = sc.group(ge);
        sc[ce].position.y = -0.38;
        let fa = mesh(sc, ce, Geometry::capsule(0.1, 0.18, segs((t / 2.0).max(2.0)), segs(t)), mc, true);
        sc[fa].position.y = -0.17;
        let hand = mesh(sc, ce, Geometry::sphere(0.155, segs(t), segs(t)), mf, true);
        sc[hand].position.y = -0.4;
        (ge, ce)
    };
    let (ls, le) = arm(sc, 1.0);
    let (rs, re) = arm(sc, -1.0);
    Rig {
        hips: b,
        torso: x,
        head,
        l_shoulder: ls,
        r_shoulder: rs,
        l_elbow: le,
        r_elbow: re,
        l_leg: legs[1],
        r_leg: legs[0],
        eyes,
        happy_eyes,
        brows,
        mouth_open,
        smile,
        antenna,
        body: [mo, ml],
        limbs: mc,
        glow: [mg, mw],
        head_anchor: anchor,
    }
}

/// `K4(rig, pose, talk)`.
fn apply_pose(sc: &mut Scene, r: &Rig, p: &Pose, talk: f32) {
    sc[r.hips].position.y = 0.62 + p.lift;
    sc[r.torso].rotation.set(p.lean * DR, p.twist * DR, p.tilt * DR);
    sc[r.head].rotation.set(p.head_pitch * DR, p.head_yaw * DR, p.head_roll * DR);
    for (sh, el, arm, side) in [(r.l_shoulder, r.l_elbow, p.l_arm, 1.0), (r.r_shoulder, r.r_elbow, p.r_arm, -1.0)] {
        sc[sh].rotation.set(-arm[1] * DR, 0.0, side * arm[0] * DR);
        sc[el].rotation.x = -arm[2] * DR;
    }
    sc[r.l_leg].rotation.z = p.spread * DR;
    sc[r.r_leg].rotation.z = -p.spread * DR;
    let happy = p.happy > 0.5;
    for o in 0..2 {
        let e = r.eyes[o];
        sc[e].visible = !happy;
        sc[e].scale.set(p.eye_scale * 0.82, p.eye_scale * 1.25 * p.eye_open.max(0.06), 0.32);
        sc[e].position.y = 0.53 + p.eye_up;
        sc[r.happy_eyes[o]].visible = happy;
        let l = if o == 0 { -1.0 } else { 1.0 };
        let b = r.brows[o];
        sc[b].rotation.z = -l * p.brow * DR;
        sc[b].position.y = 0.69 + p.brow_lift + (p.eye_scale - 1.0) * 0.08;
    }
    let a = talk.max(p.mouth);
    if a > 0.08 {
        sc[r.mouth_open].visible = true;
        sc[r.smile].visible = false;
        sc[r.mouth_open].scale.set(1.25 - a * 0.35, 0.25 + a * 0.95, 0.3);
    } else if p.smile.abs() > 0.15 {
        sc[r.mouth_open].visible = false;
        sc[r.smile].visible = true;
        sc[r.smile].rotation.z = if p.smile > 0.0 { PI } else { 0.0 };
        sc[r.smile].position.y = if p.smile > 0.0 { 0.35 } else { 0.27 };
        sc[r.smile].scale.set(0.7 + p.smile.abs() * 0.5, 0.5 + p.smile.abs() * 0.6, 1.0);
    } else {
        sc[r.mouth_open].visible = true;
        sc[r.smile].visible = false;
        sc[r.mouth_open].scale.set(1.0, 0.16, 0.3);
    }
}

// ───────────────────────────── art-mode scenes ─────────────────────────────

/// `A8(opacity)`: the soft blob shadow under the mascot.
fn blob_shadow(sc: &mut Scene, parent: NodeId, opacity: f32) -> NodeId {
    let m = sc.material(Material::basic(0x000000u32).opacity(opacity).depth_write(false));
    let id = sc.mesh(parent, Arc::new(Geometry::circle(0.75, 20)), m);
    sc[id].rotation.x = -PI / 2.0;
    sc[id].position.y = 0.005;
    sc[id].scale.set(1.0, 0.8, 1.0);
    id
}

/// `Ace(base, check)`: the 32×32 ps2 floor checker with scuffs.
fn floor_texture(base: &str, check: &str) -> Texture {
    let mut c = Canvas::new(32, 32);
    c.set_fill_style(base);
    c.fill_rect(0.0, 0.0, 32.0, 32.0);
    c.set_fill_style(check);
    c.fill_rect(0.0, 0.0, 16.0, 16.0);
    c.fill_rect(16.0, 16.0, 16.0, 16.0);
    for a in 0..60 {
        let a = a as f32;
        c.set_fill_style(format!("rgba(0,0,0,{})", 0.05 + kit::hash01(a) * 0.08));
        c.fill_rect((kit::hash01(a + 9.0) * 32.0).floor(), (kit::hash01(a + 17.0) * 32.0).floor(), 2.0, 1.0);
    }
    Texture::from_pixmap(&c.pix).repeating(30.0, 30.0).nearest()
}

struct Stage {
    scene: Scene,
    rig: Rig,
    renderer: Renderer,
    crystal: Option<NodeId>,
    opaque: bool,
}

/// `_ce(art)`.
fn build_stage(art: &str) -> Stage {
    let mut sc = Scene::new();
    let root = sc.root();
    if art == "cartoon" {
        let mut r = Renderer::new(720, 1280);
        r.set_clear_color(0x000000u32, 0.0);
        let outline = sc.material(Material::basic(0x0B0B10u32).side(Side::Back));
        let mat = |sc: &mut Scene, col: &str, _g: bool| sc.material(Material::toon(col).gradient(vec![90.0 / 255.0, 175.0 / 255.0, 1.0]));
        let rig = build_rig(&mut sc, root, &RigOpts { seg: 16.0, outline: Some((outline, 0.028)), mat: &mat });
        blob_shadow(&mut sc, root, 0.18);
        let d = sc.light(root, Light::Directional { color: g::Color::hex(0xFFFFFF), intensity: 2.6, target: g::Vec3::ZERO, shadow: Default::default() });
        sc[d].position.set(-2.5, 4.0, 5.0);
        sc.light(root, Light::Ambient { color: g::Color::hex(0xFFFFFF), intensity: 1.1 });
        return Stage { scene: sc, rig, renderer: r, crystal: None, opaque: false };
    }
    if art == "ps2" {
        let mut r = Renderer::new(300, 534);
        r.supersample = 1;
        r.set_clear_color(0x000000u32, 1.0);
        // NOTE: the JS snapped vertices to a 150×266 grid in the vertex shader (C8,
        // the PS2 wobble); gfx3d has no vertex hook, so the geometry is drawn unsnapped.
        let mat = |sc: &mut Scene, col: &str, _g: bool| sc.material(Material::lambert(col));
        let rig = build_rig(&mut sc, root, &RigOpts { seg: 6.0, outline: None, mat: &mat });
        blob_shadow(&mut sc, root, 0.45);
        sc.fog = Some(g::Fog::Linear { color: g::Color::hex(2764651), near: 9.0, far: 34.0 });
        let sky = sc.material(Material::sky_gradient("#0d1240", "#3b3f8f", "#e58f6a"));
        sc.mesh(root, Arc::new(Geometry::sphere(80.0, 12, 8)), sky);
        let floor = sc.material(Material::lambert("#ffffff").map(Arc::new(floor_texture("#3b3466", "#2b2550"))));
        let fl = sc.mesh(root, Arc::new(Geometry::plane(120.0, 120.0, 12, 12)), floor);
        sc[fl].rotation.x = -PI / 2.0;
        for s in 0..10 {
            let sf = s as f32;
            let tt = sf / 10.0 * PI * 2.0;
            let a = 11.0 + kit::hash01(sf) * 3.0;
            let m = 2.5 + kit::hash01(sf + 4.0) * 4.0;
            let pm = sc.material(Material::lambert(if s % 2 == 1 { "#5b5fb0" } else { "#7a6fcf" }));
            let c = sc.mesh(root, Arc::new(Geometry::cylinder(0.7, 0.9, m, 6)), pm);
            let (px, pz) = (tt.cos() * a, tt.sin() * a - 4.0);
            sc[c].position.set(px, m / 2.0, pz);
            let cm = sc.material(Material::lambert("#c9b8ff"));
            let cap = sc.mesh(root, Arc::new(Geometry::cube(1.9, 0.35, 1.9)), cm);
            sc[cap].position.set(px, m + 0.17, pz);
        }
        for s in 0..7 {
            let sf = s as f32;
            let hm = sc.material(Material::lambert("#2c2a5e"));
            let t = sc.mesh(root, Arc::new(Geometry::cone(6.0 + kit::hash01(sf + 30.0) * 5.0, 5.0 + kit::hash01(sf + 40.0) * 6.0, 5)), hm);
            let a = PI * (0.15 + sf / 6.0 * 0.7);
            sc[t].position.set(a.cos() * 40.0, 2.0, -a.sin() * 40.0);
        }
        let cm = sc.material(Material::lambert("#ffd166").emissive("#7a4b00", 1.0));
        let crystal = sc.mesh(root, Arc::new(Geometry::octahedron(1.1, 0)), cm);
        sc[crystal].position.set(3.6, 4.6, -6.0);
        let d = sc.light(root, Light::Directional { color: g::Color::hex(16773597), intensity: 2.2, target: g::Vec3::ZERO, shadow: Default::default() });
        sc[d].position.set(-4.0, 7.0, 6.0);
        sc.light(root, Light::Hemisphere { sky: g::Color::hex(10135295), ground: g::Color::hex(3153984), intensity: 1.3 });
        return Stage { scene: sc, rig, renderer: r, crystal: Some(crystal), opaque: true };
    }
    // "3d": glossy toy in a soft studio.
    let mut r = Renderer::new(810, 1440);
    r.set_clear_color(0x000000u32, 0.0);
    r.tone_mapping = g::ToneMapping::AcesFilmic;
    r.tone_mapping_exposure = 1.05;
    sc.environment = Some(g::Environment::room(0.55));
    // NOTE: MeshPhysicalMaterial (clearcoat / sheen) is approximated with standard materials.
    let mat = |sc: &mut Scene, col: &str, glossy: bool| sc.material(Material::standard(col).roughness(if glossy { 0.18 } else { 0.42 }));
    let rig = build_rig(&mut sc, root, &RigOpts { seg: 24.0, outline: None, mat: &mat });
    for gm in rig.glow {
        let c = sc.mat(gm).color.scale(1.6);
        sc.mat_mut(gm).color = c;
    }
    // NOTE: the JS let the key light cast a PCF shadow onto a ShadowMaterial floor;
    // gfx3d has no shadow-only material, so a soft contact blob stands in for it.
    let sh = blob_shadow(&mut sc, root, 0.22);
    sc[sh].position.set(0.22, 0.005, -0.3);
    sc[sh].scale.set(1.25, 1.0, 1.0);
    let d = sc.light(root, Light::Directional { color: g::Color::hex(0xFFFFFF), intensity: 2.4, target: g::Vec3::ZERO, shadow: Default::default() });
    sc[d].position.set(-3.0, 6.0, 5.0);
    let d2 = sc.light(root, Light::Directional { color: g::Color::hex(12891645), intensity: 3.0, target: g::Vec3::ZERO, shadow: Default::default() });
    sc[d2].position.set(3.0, 4.0, -5.0);
    sc.light(root, Light::Hemisphere { sky: g::Color::hex(0xFFFFFF), ground: g::Color::hex(14275312), intensity: 0.8 });
    Stage { scene: sc, rig, renderer: r, crystal: None, opaque: false }
}

/// `Pce`: 4×4 ordered-dither offsets.
const DITHER: [f32; 16] = {
    let m = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let mut o = [0.0; 16];
    let mut i = 0;
    while i < 16 {
        o[i] = (m[i] as f32 / 16.0 - 0.5) * 8.0;
        i += 1;
    }
    o
};

/// `Nce`: ordered dither and 5-bit quantisation (opaque pixmap).
fn dither(p: &mut tiny_skia::Pixmap) {
    let w = p.width() as usize;
    for (i, px) in p.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = (i % w, i / w);
        let l = DITHER[(y & 3) * 4 + (x & 3)];
        for v in px.iter_mut().take(3) {
            let h = (*v as f32 + l).clamp(0.0, 255.0) as u8;
            *v = h >> 3 << 3;
        }
    }
}

pub struct MascotOpts<'a> {
    pub art: &'a str,
    pub action: &'a str,
    pub local: f32,
    pub t: f32,
    pub talk: f32,
    pub place: &'a str,
    pub side: f32,
    pub zoom: f32,
    pub low: bool,
    pub accent: &'a str,
    pub color: &'a str,
}

struct Rendered {
    pix: tiny_skia::Pixmap,
    /// Destination rect in 1080×1920 (the view-offset shift for transparent stages).
    dx: f32,
    dy: f32,
    head: (f32, f32),
    head_size: f32,
}

/// `Ox(opts)`: pose, light and frame the mascot and render it.
fn render_mascot(e: &MascotOpts) -> Rendered {
    let mut st = build_stage(e.art);
    let p = pose(e.action, e.local, e.t, e.talk);
    apply_pose(&mut st.scene, &st.rig, &p, e.talk);
    let o = g::Color::css(e.color);
    st.scene.mat_mut(st.rig.body[0]).color = o;
    st.scene.mat_mut(st.rig.body[1]).color = o.lerp(g::Color::css("#ffffff"), 0.22);
    st.scene.mat_mut(st.rig.limbs).color = o.scale(0.82);
    st.scene.mat_mut(st.rig.glow[1]).color = g::Color::css(e.accent);
    st.scene[st.rig.antenna].position.y = 1.23 + bi(e.t * 3.0) * 0.03;

    let (w, h) = (st.renderer.width as f32, st.renderer.height as f32);
    let corner = e.place == "corner";
    let right = e.place == "right";
    let hz = if corner || right { 0.0 } else { e.zoom };
    let u = if corner { 12.0 } else if right { 10.5 } else { 5.6 - hz * 2.2 };
    let f = if corner || right { 1.3 } else { 1.2 + hz * 0.8 };
    let pp = 1.0 - (e.local / 4.0).min(1.0) * 0.06;
    let mut cam = PerspectiveCamera::new(32.0, 9.0 / 16.0, 0.1, 200.0);
    let m = u / 2.0 / (cam.fov * DR / 2.0).tan() * pp;
    let gang = e.side * 0.42 + bi(e.t * 0.35) * 0.06;
    cam.position = vec3(gang.sin() * m, f + 0.25 + if corner { 0.6 } else { 0.0 }, gang.cos() * m);
    cam.look_at(vec3(0.0, f, 0.0));
    let vw = if corner { 0.19 } else if right { 0.8 } else { 0.5 };
    let vh = if corner { 0.84 } else if right { 0.86 } else if e.low { 0.74 } else { 0.66 };
    // camera.setViewOffset(w, h, offX, offY, w, h): the view window moves by (offX, offY) px.
    let (off_x, off_y) = ((0.5 - vw) * w, (0.5 - vh) * h);
    if let Some(cr) = st.crystal {
        st.scene[cr].rotation.y = e.t * 1.2;
        st.scene[cr].position.y = 4.6 + bi(e.t * 1.6) * 0.3;
    }
    let anchor = st.scene.world_position(st.rig.head_anchor);
    let ndc = cam.project(anchor);
    let head = ((ndc.x + 1.0) / 2.0 - off_x / w, (1.0 - ndc.y) / 2.0 - off_y / h);
    let head_size = 1.0 / u;

    if st.opaque {
        // Opaque world: render a taller/wider symmetric frustum and crop the offset window.
        let (px, py) = (off_x.abs().ceil(), off_y.abs().ceil());
        let (bw, bh) = (w + 2.0 * px, h + 2.0 * py);
        let mut big_cam = cam.clone();
        big_cam.fov = 2.0 * ((cam.fov * DR / 2.0).tan() * bh / h).atan() / DR;
        big_cam.aspect = bw / bh;
        let mut big = tiny_skia::Pixmap::new(bw as u32, bh as u32).expect("pixmap");
        st.renderer.render_into(&st.scene, &big_cam, &mut big);
        let mut crop = Canvas::new(w as u32, h as u32);
        crop.set_image_smoothing(false);
        crop.draw_image(&big, -(px + off_x).round(), -(py + off_y).round(), bw, bh);
        let mut pix = crop.pix;
        dither(&mut pix);
        return Rendered { pix, dx: 0.0, dy: 0.0, head, head_size };
    }
    let pix = st.renderer.render(&st.scene, &cam);
    Rendered { pix, dx: -off_x * W / w, dy: -off_y * H / h, head, head_size }
}

/// Where the mascot's head ended up (px) and how big it is.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

/// `Y4(e, t, art, beat, beatIndex, local, place)`: draw the mascot over the frame.
pub fn draw_mascot(c: &mut Canvas, f: &Frame, art: &str, b: &Beat, i: usize, local: f32, place: &str) -> Head {
    let action = if kit::is_character_action(&b.visual) { b.visual.as_str() } else if place == "corner" { "present" } else { "talk" };
    let dur = if b.vo_dur > 0.0 { b.vo_dur } else { b.say.chars().count() as f32 / 14.0 };
    let talk = kit::mouth_open(&b.say, local, b.vo_start, dur);
    let zoom = if !b.a.is_empty() { kit::action_zoom(action).min(0.2) } else { kit::action_zoom(action) };
    let color = kit::character_color(f);
    let r = render_mascot(&MascotOpts {
        art,
        action,
        local,
        t: f.t,
        talk,
        place,
        side: kit::MASCOT_SIDES[i % kit::MASCOT_SIDES.len()],
        zoom,
        low: !b.a.is_empty(),
        accent: f.accent[1],
        color: &color,
    });
    c.save();
    if art == "ps2" {
        c.set_image_smoothing(false);
    }
    c.draw_image(&r.pix, r.dx, r.dy, W, H);
    c.restore();
    if art == "ps2" {
        c.set_fill_style("rgba(0,0,0,0.13)");
        let mut y = 0.0;
        while y < H {
            c.fill_rect(0.0, y, W, 2.0);
            y += 6.0;
        }
    }
    Head { x: r.head.0 * W, y: r.head.1 * H, size: r.head_size * H }
}
