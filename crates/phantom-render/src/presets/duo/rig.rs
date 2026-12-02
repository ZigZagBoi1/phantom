//! The 3D mascot rig shared by duo and lecture: `Wg` (rig builder), `xce`/`kce`/`q4`
//! (poses), `K4` (apply a pose), and `Ox` (the single-character render of lecture).
//! Source: deobfuscated.js 83290–84041.

use std::cell::RefCell;
use std::f32::consts::PI;
use std::sync::Arc;

use tiny_skia::Pixmap;

use crate::gfx3d::*;

const DR: f32 = PI / 180.0;
fn bi(x: f32) -> f32 {
    x.sin()
}
/// `_l(n)` / `Br(n)`.
pub(crate) fn hash(n: f32) -> f32 {
    let t = (n * 127.1 + 311.7).sin() * 43758.5453;
    t - t.floor()
}

// ───────────────────────────── poses ─────────────────────────────

/// One pose (`xce` shape).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub lean: f32,
    pub twist: f32,
    pub tilt: f32,
    pub lift: f32,
    pub head_pitch: f32,
    pub head_yaw: f32,
    pub head_roll: f32,
    pub l_arm: [f32; 3],
    pub r_arm: [f32; 3],
    pub eye_open: f32,
    pub eye_scale: f32,
    pub eye_up: f32,
    pub happy: f32,
    pub brow: f32,
    pub brow_lift: f32,
    pub smile: f32,
    pub mouth: f32,
    pub spread: f32,
}

/// `xce`: the rest pose.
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

/// A partial pose (the `kce` objects): only the listed keys are blended.
#[derive(Default)]
struct Target {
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

/// `kce(action, t, talk)`.
fn action_target(action: &str, t: f32, n: f32) -> Target {
    match action {
        "point" => Target { r_arm: Some([118.0, 28.0, 4.0]), l_arm: Some([14.0, 0.0, 40.0]), head_yaw: Some(-14.0), head_pitch: Some(-12.0), twist: Some(-10.0), smile: Some(0.6), ..Default::default() },
        "present" => Target { l_arm: Some([72.0, 42.0, 14.0]), r_arm: Some([14.0, 4.0, 22.0]), head_yaw: Some(22.0), head_pitch: Some(-6.0), twist: Some(12.0), smile: Some(0.7), ..Default::default() },
        "shrug" => Target {
            l_arm: Some([42.0, 32.0, 95.0]),
            r_arm: Some([42.0, 32.0, 95.0]),
            lift: Some(0.04 + bi(t * 3.0) * 0.015),
            head_roll: Some(13.0),
            brow: Some(10.0),
            brow_lift: Some(0.05),
            smile: Some(-0.25),
            eye_open: Some(0.85),
            ..Default::default()
        },
        "shock" => {
            let s = if t < 0.45 { bi(PI * t / 0.45) * 0.32 } else { 0.0 };
            Target {
                l_arm: Some([150.0, 18.0, 32.0]),
                r_arm: Some([150.0, 18.0, 32.0]),
                lean: Some(-12.0),
                lift: Some(s),
                eye_scale: Some(1.55),
                mouth: Some(0.95),
                brow_lift: Some(0.09),
                brow: Some(6.0),
                smile: Some(0.0),
                head_roll: Some(bi(t * 40.0) * 3.0 * (1.0 - t * 2.0).max(0.0)),
                ..Default::default()
            }
        }
        "cheer" => {
            let s = bi(t * 9.0);
            Target {
                l_arm: Some([158.0 + s * 12.0, 8.0, 12.0]),
                r_arm: Some([158.0 - s * 12.0, 8.0, 12.0]),
                lift: Some(bi(t * 5.2).abs() * 0.12),
                happy: Some(1.0),
                smile: Some(1.0),
                mouth: Some(n.max(0.55)),
                head_roll: Some(bi(t * 5.2) * 6.0),
                ..Default::default()
            }
        }
        "think" => Target {
            r_arm: Some([18.0, 72.0, 138.0]),
            l_arm: Some([28.0, 48.0, 108.0]),
            head_pitch: Some(-12.0),
            head_yaw: Some(14.0),
            head_roll: Some(9.0),
            eye_up: Some(0.05),
            brow: Some(-8.0),
            smile: Some(0.0),
            mouth: Some(0.0),
            ..Default::default()
        },
        "wave" => Target {
            r_arm: Some([142.0, 14.0, 22.0 + bi(t * 10.0) * 28.0]),
            l_arm: Some([12.0, 4.0, 20.0]),
            head_roll: Some(8.0),
            smile: Some(0.9),
            happy: Some(if n > 0.05 { 0.0 } else { 1.0 }),
            ..Default::default()
        },
        "facepalm" => Target {
            r_arm: Some([20.0, 88.0, 152.0]),
            l_arm: Some([10.0, 0.0, 12.0]),
            head_pitch: Some(26.0),
            lean: Some(10.0),
            smile: Some(-0.5),
            eye_open: Some(0.1),
            lift: Some(-0.02),
            ..Default::default()
        },
        "sad" => Target {
            lean: Some(14.0),
            head_pitch: Some(24.0),
            l_arm: Some([4.0, 0.0, 6.0]),
            r_arm: Some([4.0, 0.0, 6.0]),
            eye_open: Some(0.6),
            brow: Some(22.0),
            smile: Some(-0.85),
            lift: Some(-0.04 + bi(t * 1.4) * 0.01),
            ..Default::default()
        },
        "laugh" => {
            let s = bi(t * 18.0);
            Target {
                lean: Some(-10.0),
                tilt: Some(s * 4.0),
                l_arm: Some([26.0, 34.0, 72.0]),
                r_arm: Some([26.0, 34.0, 72.0]),
                happy: Some(1.0),
                smile: Some(1.0),
                mouth: Some(0.65 + s.abs() * 0.3),
                lift: Some(s.abs() * 0.03),
                ..Default::default()
            }
        }
        _ => Target {
            r_arm: Some([20.0, 24.0 + bi(t * 1.7) * 10.0, 48.0 + bi(t * 2.3) * 22.0 * (n * 3.0 + 0.3).min(1.0)]),
            l_arm: Some([15.0, 10.0, 26.0 + bi(t * 1.9 + 1.0) * 12.0]),
            head_yaw: Some(bi(t * 0.8) * 7.0),
            head_roll: Some(bi(t * 1.1) * 3.0),
            smile: Some(0.5),
            ..Default::default()
        },
    }
}

/// `Sce(base, target, k)`.
fn blend(b: &Pose, t: &Target, k: f32) -> Pose {
    let f = |a: f32, o: Option<f32>| o.map_or(a, |v| a + (v - a) * k);
    let g = |a: [f32; 3], o: Option<[f32; 3]>| o.map_or(a, |v| [a[0] + (v[0] - a[0]) * k, a[1] + (v[1] - a[1]) * k, a[2] + (v[2] - a[2]) * k]);
    Pose {
        lean: f(b.lean, t.lean),
        twist: f(b.twist, t.twist),
        tilt: f(b.tilt, t.tilt),
        lift: f(b.lift, t.lift),
        head_pitch: f(b.head_pitch, t.head_pitch),
        head_yaw: f(b.head_yaw, t.head_yaw),
        head_roll: f(b.head_roll, t.head_roll),
        l_arm: g(b.l_arm, t.l_arm),
        r_arm: g(b.r_arm, t.r_arm),
        eye_open: f(b.eye_open, t.eye_open),
        eye_scale: f(b.eye_scale, t.eye_scale),
        eye_up: f(b.eye_up, t.eye_up),
        happy: f(b.happy, t.happy),
        brow: f(b.brow, t.brow),
        brow_lift: f(b.brow_lift, t.brow_lift),
        smile: f(b.smile, t.smile),
        mouth: f(b.mouth, t.mouth),
        spread: b.spread,
    }
}

/// `Tce`.
fn spring(e: f32) -> f32 {
    if e >= 1.0 { 1.0 } else { 1.0 - (e * -6.0).exp() * (e * 9.0).cos() }
}

/// `q4({action, local, t, talk})`: the pose this frame, with breathing, talk nods and blinks.
pub(crate) fn pose(action: &str, local: f32, t: f32, talk: f32) -> Pose {
    let k = spring(local.max(0.0) / 0.45);
    let mut n = blend(&REST, &action_target(action, local, talk), k.min(1.08));
    n.lift += bi(t * 2.1) * 0.012;
    n.head_pitch += talk * 4.0 * bi(t * 7.0);
    let s = (t / 3.2).floor();
    let i = s * 3.2 + 0.4 + hash(s) * 2.2;
    if (t - i).abs() < 0.07 {
        n.eye_open = 0.08;
    }
    n
}

// ───────────────────────────── rig ─────────────────────────────

/// `Wg(...)` result: node handles and the materials the scenes recolour.
#[derive(Clone)]
pub(crate) struct Rig {
    pub root: NodeId,
    pub hips: NodeId,
    pub torso: NodeId,
    pub head: NodeId,
    pub l_shoulder: NodeId,
    pub r_shoulder: NodeId,
    pub l_elbow: NodeId,
    pub r_elbow: NodeId,
    pub l_leg: NodeId,
    pub r_leg: NodeId,
    pub eyes: [NodeId; 2],
    pub happy_eyes: [NodeId; 2],
    pub brows: [NodeId; 2],
    pub mouth_open: NodeId,
    pub smile: NodeId,
    pub antenna: NodeId,
    /// `[body, head/skin]`
    pub body: [MatId; 2],
    /// `[limbs]`
    pub limbs: MatId,
    /// `[eyes, antenna]`
    pub glow: [MatId; 2],
    pub head_anchor: NodeId,
}

/// Material flavour of the rig (`e.mat`).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum RigLook {
    /// cartoon: MeshToon with the 3-texel gradient + inverted-hull outline.
    Toon,
    /// lecture 3d: MeshPhysical (≈ Standard here), roughness 0.18 / 0.42.
    Soft,
    /// duo: flat-shaded Standard, roughness 0.22 / 0.62.
    Flat,
}

pub(crate) struct Person {
    pub skin: &'static str,
    pub hair: &'static str,
}

fn mat(scene: &mut Scene, look: RigLook, color: &str, glossy: bool) -> MatId {
    let m = match look {
        RigLook::Toon => Material::toon(Color::css(color)).gradient(vec![90.0 / 255.0, 175.0 / 255.0, 1.0]),
        RigLook::Soft => Material::standard(Color::css(color)).roughness(if glossy { 0.18 } else { 0.42 }),
        RigLook::Flat => Material::standard(Color::css(color)).roughness(if glossy { 0.22 } else { 0.62 }).flat(),
    };
    scene.material(m)
}

/// `Mce(k)`: the outline hull: geometry pushed out along its normals by `k`.
fn inflate(g: &Geometry, k: f32) -> Geometry {
    let mut o = g.clone();
    for (p, n) in o.positions.iter_mut().zip(g.normals.iter()) {
        *p = *p + n.normalize() * k;
    }
    o
}

fn segs(x: f32) -> u32 {
    x.floor().max(1.0) as u32
}

/// `Wg({seg, shadows, outline, mat, person})`.
pub(crate) fn build_rig(scene: &mut Scene, parent: NodeId, seg: f32, shadows: bool, look: RigLook, person: Option<&Person>) -> Rig {
    let t = seg;
    let outline = if look == RigLook::Toon {
        Some(scene.material(Material::basic(Color::hex(0x0B0B10)).side(Side::Back)))
    } else {
        None
    };
    // r(geo, mat, outlined = true)
    let r = |scene: &mut Scene, parent: NodeId, g: Geometry, m: MatId, outlined: bool| -> NodeId {
        let hull = outline.filter(|_| outlined).map(|_| Arc::new(inflate(&g, 0.028)));
        let id = scene.mesh(parent, Arc::new(g), m);
        scene[id].cast_shadow = shadows;
        if let (Some(h), Some(om)) = (hull, outline) {
            scene.mesh(id, h, om);
        }
        id
    };
    let o = mat(scene, look, "#8B5CF6", false);
    let l = mat(scene, look, person.map_or("#A78BFA", |p| p.skin), false);
    let c = mat(scene, look, "#7C3AED", false);
    let h = mat(scene, look, "#EDE9FE", false);
    let u = mat(scene, look, "#1A1626", true);
    let f = mat(scene, look, person.map_or("#F5F3FF", |p| p.skin), false);
    let p = mat(scene, look, "#2A2340", false);
    let m = mat(scene, look, "#FACC15", true);
    let g = scene.material(Material::basic(Color::css(if person.is_some() { "#15121C" } else { "#7DF9E9" })));
    let w = scene.material(Material::basic(Color::css("#C084FC")));

    let y = scene.group(parent);
    let b = scene.group(y);
    scene[b].position.y = 0.62;
    let mut legs = [b; 2];
    for (k, re) in [-1.0f32, 1.0].into_iter().enumerate() {
        let ge = scene.group(b);
        scene[ge].position.set(re * 0.2, 0.0, 0.0);
        let de = r(scene, ge, Geometry::capsule(0.13, 0.26, segs((t / 2.0).max(2.0)), segs(t)), c, true);
        scene[de].position.y = -0.25;
        let ce = r(scene, ge, Geometry::rounded_box(0.3, 0.16, 0.4, segs((t / 4.0).max(1.0)), 0.07), p, true);
        scene[ce].position.set(0.0, -0.54, 0.06);
        legs[k] = ge;
    }
    let x = scene.group(b);
    let k = r(scene, x, Geometry::capsule(0.4, 0.36, segs(t / 2.0), segs(t * 1.5)), o, true);
    scene[k].position.y = 0.38;
    if person.is_none() {
        let s = r(scene, x, Geometry::cylinder(0.25, 0.25, 0.05, segs(t * 2.0)), h, true);
        scene[s].rotation.x = PI / 2.0;
        scene[s].scale.set(1.0, 1.0, 1.18);
        scene[s].position.set(0.0, 0.3, 0.395);
        let tt = r(scene, x, Geometry::cylinder(0.075, 0.075, 0.04, segs(t * 1.5)), m, true);
        scene[tt].rotation.x = PI / 2.0;
        scene[tt].position.set(0.17, 0.66, 0.36);
    }
    let a = scene.group(x);
    scene[a].position.y = 0.95;
    let mm = scene.group(a);
    scene[mm].position.y = 0.04;
    let head_geo = if person.is_some() {
        Geometry::rounded_box(0.86, 0.9, 0.84, segs((t / 2.0).max(2.0)), 0.27)
    } else {
        Geometry::rounded_box(1.16, 0.96, 0.96, segs((t / 2.0).max(2.0)), 0.3)
    };
    let cc = r(scene, mm, head_geo, l, true);
    scene[cc].position.y = 0.48;
    if let Some(per) = person {
        let re = mat(scene, look, per.hair, false);
        let ge = r(scene, mm, Geometry::rounded_box(0.92, 0.36, 0.9, segs((t / 4.0).max(1.0)), 0.14), re, true);
        scene[ge].position.set(0.0, 0.84, -0.03);
        let de = r(scene, mm, Geometry::rounded_box(0.92, 0.6, 0.34, segs((t / 4.0).max(1.0)), 0.12), re, true);
        scene[de].position.set(0.0, 0.62, -0.3);
        let ce = r(scene, mm, Geometry::sphere(0.055, segs((t / 2.0).max(5.0)), segs((t / 2.0).max(4.0))), l, false);
        scene[ce].position.set(0.0, 0.43, 0.44);
        for s in [-1.0f32, 1.0] {
            let ne = r(scene, mm, Geometry::sphere(0.09, segs((t / 2.0).max(5.0)), segs((t / 2.0).max(4.0))), l, true);
            scene[ne].position.set(s * 0.44, 0.46, -0.02);
        }
    } else {
        let re = r(scene, mm, Geometry::rounded_box(0.92, 0.62, 0.12, segs((t / 4.0).max(1.0)), 0.06), u, false);
        scene[re].position.set(0.0, 0.46, 0.44);
        for s in [-1.0f32, 1.0] {
            let de = r(scene, mm, Geometry::cylinder(0.15, 0.15, 0.12, segs(t * 1.5)), u, true);
            scene[de].rotation.z = PI / 2.0;
            scene[de].position.set(s * 0.6, 0.46, 0.0);
        }
    }
    let stalk = r(scene, mm, Geometry::cylinder(0.025, 0.03, 0.26, segs(t.max(5.0))), u, true);
    scene[stalk].position.y = 1.07;
    let ant = scene.mesh(mm, Arc::new(Geometry::sphere(0.08, segs(t), segs(t))), w);
    scene[ant].position.y = 1.23;
    scene[stalk].visible = person.is_none();
    scene[ant].visible = person.is_none();
    let anchor = scene.group(mm);
    scene[anchor].position.set(0.0, 0.5, 0.4);
    let pz = if person.is_some() { 0.43 } else { 0.505 };
    let nn = if person.is_some() { 0.7 } else { 1.0 };
    let ex = if person.is_some() { 0.17 } else { 0.2 };
    let mut eyes = [mm; 2];
    let mut happy = [mm; 2];
    let mut brows = [mm; 2];
    for (i, re) in [-1.0f32, 1.0].into_iter().enumerate() {
        let e = scene.mesh(mm, Arc::new(Geometry::sphere(nn * 0.1, segs(t), segs(t))), g);
        scene[e].position.set(ex * re, 0.53, pz);
        eyes[i] = e;
    }
    for (i, re) in [-1.0f32, 1.0].into_iter().enumerate() {
        let e = scene.mesh(mm, Arc::new(Geometry::torus(nn * 0.085, nn * 0.026, 6, segs((t * 1.5).max(8.0)), PI)), g);
        scene[e].position.set(ex * re, 0.5, pz);
        scene[e].visible = false;
        happy[i] = e;
    }
    for (i, re) in [-1.0f32, 1.0].into_iter().enumerate() {
        let e = scene.mesh(mm, Arc::new(Geometry::cube(if person.is_some() { 0.85 } else { 1.0 } * 0.19, 0.04, 0.02)), g);
        scene[e].position.set(ex * re, 0.69, pz);
        brows[i] = e;
    }
    let hm = scene.mesh(mm, Arc::new(Geometry::sphere(nn * 0.1, segs(t), segs(t))), g);
    scene[hm].position.set(0.0, 0.31, pz);
    let gm = scene.mesh(mm, Arc::new(Geometry::torus(nn * 0.1, nn * 0.024, 6, segs((t * 1.5).max(8.0)), PI)), g);
    scene[gm].position.set(0.0, 0.35, pz);
    let arm = |scene: &mut Scene, re: f32| -> (NodeId, NodeId) {
        let ge = scene.group(x);
        scene[ge].position.set(re * 0.5, 0.74, 0.0);
        let de = r(scene, ge, Geometry::capsule(0.11, 0.2, segs((t / 2.0).max(2.0)), segs(t)), c, true);
        scene[de].position.y = -0.19;
        let ce = scene.group(ge);
        scene[ce].position.y = -0.38;
        let s = r(scene, ce, Geometry::capsule(0.1, 0.18, segs((t / 2.0).max(2.0)), segs(t)), c, true);
        scene[s].position.y = -0.17;
        let ne = r(scene, ce, Geometry::sphere(0.155, segs(t), segs(t)), f, true);
        scene[ne].position.y = -0.4;
        (ge, ce)
    };
    let (lw, lv) = arm(scene, 1.0);
    let (rw, rv) = arm(scene, -1.0);
    Rig {
        root: y,
        hips: b,
        torso: x,
        head: mm,
        l_shoulder: lw,
        r_shoulder: rw,
        l_elbow: lv,
        r_elbow: rv,
        l_leg: legs[1],
        r_leg: legs[0],
        eyes,
        happy_eyes: happy,
        brows,
        mouth_open: hm,
        smile: gm,
        antenna: ant,
        body: [o, l],
        limbs: c,
        glow: [g, w],
        head_anchor: anchor,
    }
}

/// `K4(rig, pose, talk)`.
pub(crate) fn apply_pose(s: &mut Scene, e: &Rig, t: &Pose, n: f32) {
    s[e.hips].position.y = 0.62 + t.lift;
    s[e.torso].rotation.set(t.lean * DR, t.twist * DR, t.tilt * DR);
    s[e.head].rotation.set(t.head_pitch * DR, t.head_yaw * DR, t.head_roll * DR);
    let arm = |s: &mut Scene, r: NodeId, o: NodeId, l: [f32; 3], c: f32| {
        s[r].rotation.set(-l[1] * DR, 0.0, c * l[0] * DR);
        s[o].rotation.x = -l[2] * DR;
    };
    arm(s, e.l_shoulder, e.l_elbow, t.l_arm, 1.0);
    arm(s, e.r_shoulder, e.r_elbow, t.r_arm, -1.0);
    s[e.l_leg].rotation.z = t.spread * DR;
    s[e.r_leg].rotation.z = -t.spread * DR;
    let happy = t.happy > 0.5;
    for i in 0..2 {
        let r = e.eyes[i];
        s[r].visible = !happy;
        s[r].scale.set(t.eye_scale * 0.82, t.eye_scale * 1.25 * t.eye_open.max(0.06), 0.32);
        s[r].position.y = 0.53 + t.eye_up;
        s[e.happy_eyes[i]].visible = happy;
    }
    for i in 0..2 {
        let l = if i == 0 { -1.0 } else { 1.0 };
        let r = e.brows[i];
        s[r].rotation.z = -l * t.brow * DR;
        s[r].position.y = 0.69 + t.brow_lift + (t.eye_scale - 1.0) * 0.08;
    }
    let a = n.max(t.mouth);
    if a > 0.08 {
        s[e.mouth_open].visible = true;
        s[e.smile].visible = false;
        s[e.mouth_open].scale.set(1.25 - a * 0.35, 0.25 + a * 0.95, 0.3);
    } else if t.smile.abs() > 0.15 {
        s[e.mouth_open].visible = false;
        s[e.smile].visible = true;
        s[e.smile].rotation.z = if t.smile > 0.0 { PI } else { 0.0 };
        s[e.smile].position.y = if t.smile > 0.0 { 0.35 } else { 0.27 };
        s[e.smile].scale.set(0.7 + t.smile.abs() * 0.5, 0.5 + t.smile.abs() * 0.6, 1.0);
    } else {
        s[e.mouth_open].visible = true;
        s[e.smile].visible = false;
        s[e.mouth_open].scale.set(1.0, 0.16, 0.3);
    }
}

/// `A8(opacity)`: the soft blob shadow under a character.
pub(crate) fn blob_shadow(scene: &mut Scene, parent: NodeId, opacity: f32) -> NodeId {
    let m = scene.material(Material::basic(Color::hex(0)).opacity(opacity).depth_write(false));
    let id = scene.mesh(parent, Arc::new(Geometry::circle(0.75, 20)), m);
    scene[id].rotation.x = -PI / 2.0;
    scene[id].position.y = 0.005;
    scene[id].scale.set(1.0, 0.8, 1.0);
    id
}

/// Render `scene` as three's `setViewOffset(w, h, ox, oy, w, h)` would: the
/// frustum shifted by (ox, oy) px. A wider/taller symmetric frustum is rendered and
/// cropped, so nothing that scrolls into view is lost.
pub(crate) fn render_offset(r: &mut Renderer, scene: &Scene, cam: &PerspectiveCamera, w: u32, h: u32, ox: f32, oy: f32) -> Pixmap {
    let ew = w + 2 * ox.abs().ceil() as u32;
    let eh = h + 2 * oy.abs().ceil() as u32;
    let mut c2 = cam.clone();
    let half = (cam.fov.to_radians() * 0.5).tan();
    c2.fov = (2.0 * (half * eh as f32 / h as f32).atan()).to_degrees();
    c2.aspect = ew as f32 / eh as f32;
    if r.width != ew || r.height != eh {
        let mut nr = Renderer::new(ew, eh);
        nr.supersample = r.supersample;
        nr.clear_color = r.clear_color;
        nr.clear_alpha = r.clear_alpha;
        nr.tone_mapping = r.tone_mapping;
        nr.tone_mapping_exposure = r.tone_mapping_exposure;
        nr.shadows = r.shadows;
        nr.shadow_type = r.shadow_type;
        nr.output_srgb = r.output_srgb;
        *r = nr;
    }
    let big = r.render(scene, &c2);
    if ew == w && eh == h {
        return big;
    }
    // Window: centre shifted by (ox, oy) from the big image centre.
    let sx = ((ew - w) as f32 / 2.0 + ox).round().max(0.0) as i32;
    let sy = ((eh - h) as f32 / 2.0 + oy).round().max(0.0) as i32;
    let mut out = Pixmap::new(w, h).unwrap();
    out.draw_pixmap(-sx, -sy, big.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    out
}

/// `v.project(camera)` with the view offset applied → (x, y) as 0..1 of the frame.
pub(crate) fn project_offset(cam: &PerspectiveCamera, p: Vec3, w: f32, h: f32, ox: f32, oy: f32) -> (f32, f32) {
    let n = cam.project(p);
    ((n.x + 1.0) / 2.0 - ox / w, (1.0 - n.y) / 2.0 - oy / h)
}

// ───────────────────────────── Ox: one character ─────────────────────────────

/// `Ox(opts)` input.
pub(crate) struct Mascot<'a> {
    /// `"cartoon"` or `"3d"`.
    pub art: &'a str,
    pub action: &'a str,
    pub local: f32,
    pub t: f32,
    pub talk: f32,
    /// `"right"`, `"corner"` or centre.
    pub place: &'a str,
    pub side: f32,
    pub zoom: f32,
    pub low: bool,
    pub accent: &'a str,
    pub color: &'a str,
}

/// `Ox` result: the render (frame-sized, transparent background), the head point
/// (0..1 of the frame) and the head size (1 / visible height).
pub(crate) struct MascotOut {
    pub pix: Pixmap,
    pub head: (f32, f32),
    pub head_size: f32,
}

struct OxScene {
    art: String,
    scene: Scene,
    rig: Rig,
    renderer: Renderer,
    w: u32,
    h: u32,
}

thread_local! {
    static OX: RefCell<Option<OxScene>> = const { RefCell::new(None) };
}

/// `_ce(art)`: the cartoon or 3d stage with one robot.
fn build_ox(art: &str) -> OxScene {
    let mut scene = Scene::new();
    let root = scene.root();
    if art == "cartoon" {
        let rig = build_rig(&mut scene, root, 16.0, false, RigLook::Toon, None);
        blob_shadow(&mut scene, root, 0.18);
        let l = scene.light(root, Light::Directional { color: Color::hex(0xFFFFFF), intensity: 2.6, target: Vec3::ZERO, shadow: Shadow::default() });
        scene[l].position.set(-2.5, 4.0, 5.0);
        scene.light(root, Light::Ambient { color: Color::hex(0xFFFFFF), intensity: 1.1 });
        let mut r = Renderer::new(720, 1280);
        r.set_clear_color(Color::hex(0), 0.0);
        r.tone_mapping = ToneMapping::None;
        return OxScene { art: art.into(), scene, rig, renderer: r, w: 720, h: 1280 };
    }
    scene.environment = Some(Environment::room(0.55));
    let rig = build_rig(&mut scene, root, 24.0, true, RigLook::Soft, None);
    for g in rig.glow {
        let c = scene.mat_mut(g).color;
        scene.mat_mut(g).color = c.scale(1.6);
    }
    // NOTE: three's ShadowMaterial ground (opacity 0.22) has no gfx3d equivalent;
    // a soft blob under the feet stands in for the cast shadow.
    blob_shadow(&mut scene, root, 0.22);
    let l = scene.light(
        root,
        Light::Directional {
            color: Color::hex(0xFFFFFF),
            intensity: 2.4,
            target: Vec3::ZERO,
            shadow: Shadow { map_size: 1024, radius: 6.0, left: -3.0, right: 3.0, top: 4.0, bottom: -2.0, bias: -0.0005, ..Default::default() },
        },
    );
    scene[l].position.set(-3.0, 6.0, 5.0);
    scene[l].cast_shadow = true;
    let c = scene.light(root, Light::Directional { color: Color::hex(12891645), intensity: 3.0, target: Vec3::ZERO, shadow: Shadow::default() });
    scene[c].position.set(3.0, 4.0, -5.0);
    scene.light(root, Light::Hemisphere { sky: Color::hex(0xFFFFFF), ground: Color::hex(14275312), intensity: 0.8 });
    let mut r = Renderer::new(810, 1440);
    r.set_clear_color(Color::hex(0), 0.0);
    r.shadows = true;
    r.shadow_type = ShadowType::PcfSoft;
    r.tone_mapping = ToneMapping::AcesFilmic;
    r.tone_mapping_exposure = 1.05;
    OxScene { art: art.into(), scene, rig, renderer: r, w: 810, h: 1440 }
}

/// `Ox(e)`.
pub(crate) fn mascot(e: &Mascot) -> MascotOut {
    let art = if e.art == "3d" { "3d" } else { "cartoon" };
    OX.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_none_or(|s| s.art != art) {
            *slot = Some(build_ox(art));
        }
        let st = slot.as_mut().unwrap();
        let pose = pose(e.action, e.local, e.t, e.talk);
        apply_pose(&mut st.scene, &st.rig, &pose, e.talk);
        let o = Color::css(e.color);
        let rig = st.rig.clone();
        st.scene.mat_mut(rig.body[0]).color = o;
        st.scene.mat_mut(rig.body[1]).color = o.lerp(Color::css("#ffffff"), 0.22);
        st.scene.mat_mut(rig.limbs).color = o.scale(0.82);
        st.scene.mat_mut(rig.glow[1]).color = Color::css(e.accent);
        st.scene[rig.antenna].position.y = 1.23 + bi(e.t * 3.0) * 0.03;
        let corner = e.place == "corner";
        let right = e.place == "right";
        let h = if corner || right { 0.0 } else { e.zoom };
        let u = if corner { 12.0 } else if right { 10.5 } else { 5.6 - h * 2.2 };
        let f = if corner || right { 1.3 } else { 1.2 + h * 0.8 };
        let p = 1.0 - (e.local / 4.0).min(1.0) * 0.06;
        let mut cam = PerspectiveCamera::new(32.0, 9.0 / 16.0, 0.1, 200.0);
        let m = u / 2.0 / (cam.fov * DR / 2.0).tan() * p;
        let g = e.side * 0.42 + bi(e.t * 0.35) * 0.06;
        cam.position = vec3(g.sin() * m, f + 0.25 + if corner { 0.6 } else { 0.0 }, g.cos() * m);
        cam.look_at(vec3(0.0, f, 0.0));
        let w = if corner { 0.19 } else if right { 0.8 } else { 0.5 };
        let y = if corner { 0.84 } else if right { 0.86 } else if e.low { 0.74 } else { 0.66 };
        let (tw, th) = (st.w as f32, st.h as f32);
        let (ox, oy) = ((0.5 - w) * tw, (0.5 - y) * th);
        // Transparent stage: a pure image translation is exact here (nothing but the
        // character, which stays inside the frame), and much cheaper than a big render.
        let pix0 = st.renderer.render(&st.scene, &cam);
        let mut pix = Pixmap::new(st.w, st.h).unwrap();
        pix.draw_pixmap(-ox.round() as i32, -oy.round() as i32, pix0.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        let hp = st.scene.world_position(rig.head_anchor);
        let head = project_offset(&cam, hp, tw, th, ox, oy);
        MascotOut { pix, head, head_size: 1.0 / u }
    })
}
