//! The duo set: three rooms (studio, diner, terminal), the asker and the AI
//! character, lights and the shot camera (`sue`, `iue`, `oI`, `aue`; 93249–93719).

use std::cell::RefCell;
use std::f32::consts::PI;
use std::sync::Arc;

use tiny_skia::Pixmap;

use super::rig::{apply_pose, build_rig, hash as br, pose, project_offset, render_offset, Person, Rig, RigLook};
use crate::canvas::linear_gradient;
use crate::gfx3d::*;
use crate::Canvas;

const IM: u32 = 810;
const HB: u32 = 1440;
pub(crate) const AM: f32 = -0.84;
pub(crate) const RM: f32 = 0.84;

/// A camera shot (`Oh` entries).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub orbit: f32,
    pub vis: f32,
    pub fy: f32,
    pub rise: f32,
}

pub(crate) const WIDE: Shot = Shot { x: 0.0, y: 1.9, z: 0.0, orbit: 0.1, vis: 8.8, fy: 0.62, rise: 0.5 };
pub(crate) const SHOT_A: Shot = Shot { x: AM + 0.05, y: 2.02, z: 0.0, orbit: 0.36, vis: 3.1, fy: 0.56, rise: 0.08 };
pub(crate) const SHOT_B: Shot = Shot { x: RM - 0.05, y: 2.08, z: 0.0, orbit: -0.36, vis: 3.5, fy: 0.53, rise: 0.08 };
pub(crate) const BOARD: Shot = Shot { x: 0.0, y: 1.85, z: 0.0, orbit: 0.0, vis: 6.6, fy: 0.722, rise: 0.3 };

/// `nue(a, b, k)`.
pub(crate) fn lerp_shot(e: &Shot, t: &Shot, n: f32) -> Shot {
    let l = |a: f32, b: f32| a + (b - a) * n;
    Shot { x: l(e.x, t.x), y: l(e.y, t.y), z: l(e.z, t.z), orbit: l(e.orbit, t.orbit), vis: l(e.vis, t.vis), fy: l(e.fy, t.fy), rise: l(e.rise, t.rise) }
}

/// `aI[set]`.
struct SetLook {
    wall: &'static str,
    floor: &'static str,
    desk: &'static str,
    strip: &'static str,
    sign: &'static str,
    rim: &'static str,
    sky: &'static str,
    ground: &'static str,
    key: f32,
    hemi: f32,
}

fn set_look(set: &str) -> SetLook {
    match set {
        "diner" => SetLook { wall: "#14183f", floor: "#b9b4c6", desk: "#8f2029", strip: "#ffd166", sign: "#ff6fb1", rim: "#ff5fa8", sky: "#b9c2ff", ground: "#1a1440", key: 1.6, hemi: 0.45 },
        "terminal" => SetLook { wall: "#0c1210", floor: "#231b14", desk: "#141a17", strip: "#39ff9c", sign: "#7dffc0", rim: "#39ff9c", sky: "#a8ffd6", ground: "#07100c", key: 1.5, hemi: 0.32 },
        _ => SetLook { wall: "#16262b", floor: "#2a1f19", desk: "#2a1c17", strip: "#ff8a3d", sign: "#ffe2bd", rim: "#ff7a3d", sky: "#ffd2a6", ground: "#182428", key: 1.9, hemi: 0.4 },
    }
}

/// `rI[skin]`.
fn skin_color(s: &str) -> &'static str {
    match s {
        "light" => "#F1C9A5",
        "tan" => "#D9A066",
        "dark" => "#5E3A24",
        _ => "#9A6240",
    }
}

/// `bg(w, h, draw)`: a canvas texture.
fn canvas_tex(w: u32, h: u32, draw: impl FnOnce(&mut Canvas)) -> Arc<Texture> {
    Arc::new(canvas_tex_raw(w, h, draw))
}

fn canvas_tex_raw(w: u32, h: u32, draw: impl FnOnce(&mut Canvas)) -> Texture {
    let mut c = Canvas::new(w, h);
    draw(&mut c);
    Texture::from_pixmap(&c.pix)
}

struct Room {
    key: String,
    scene: Scene,
    renderer: Renderer,
    a: Rig,
    b: Rig,
    rooms: [(&'static str, NodeId); 3],
    wall: MatId,
    floor: MatId,
    floor_tex: Arc<Texture>,
    desk: MatId,
    strip: MatId,
    sign_mat: MatId,
    sign_node: NodeId,
    sign_key: String,
    rim: NodeId,
    glow: NodeId,
    hemi: NodeId,
    sun: NodeId,
    /// Room geometry hidden when a background clip sits underneath.
    stage: Vec<NodeId>,
}

thread_local! {
    static ROOM: RefCell<Option<Room>> = const { RefCell::new(None) };
}

fn flat(scene: &mut Scene, color: &str, rough: f32) -> MatId {
    scene.material(Material::standard(Color::css(color)).roughness(rough).flat())
}

#[allow(clippy::too_many_arguments)]
fn bx(scene: &mut Scene, parent: NodeId, w: f32, h: f32, d: f32, m: MatId, x: f32, y: f32, z: f32, cast: bool) -> NodeId {
    let id = scene.mesh(parent, Arc::new(Geometry::cube(w, h, d)), m);
    scene[id].position.set(x, y, z);
    scene[id].cast_shadow = cast;
    scene[id].receive_shadow = true;
    id
}

/// `sue(skin)`.
fn build_room(skin: &str) -> Room {
    let mut s = Scene::new();
    let root = s.root();
    s.environment = Some(Environment::room(0.22));
    let mut stage = Vec::new();
    let floor_tex = canvas_tex_raw(64, 64, |y| {
        y.set_fill_style("#e9e4d8");
        y.fill_rect(0.0, 0.0, 64.0, 64.0);
        y.set_fill_style("#22264f");
        y.fill_rect(0.0, 0.0, 32.0, 32.0);
        y.fill_rect(32.0, 32.0, 32.0, 32.0);
    });
    // magFilter = Nearest (min filter stays linear+mipmaps in three; nearest here).
    let floor_tex = Arc::new(floor_tex.repeating(9.0, 7.0).nearest());
    let l = flat(&mut s, "#33261f", 0.9);
    let c = flat(&mut s, "#1f3238", 0.95);
    let h = s.mesh(root, Arc::new(Geometry::plane(18.0, 14.0, 1, 1)), l);
    s[h].rotation.x = -PI / 2.0;
    s[h].receive_shadow = true;
    let u = s.mesh(root, Arc::new(Geometry::plane(18.0, 9.0, 1, 1)), c);
    s[u].position.set(0.0, 4.5, -2.7);
    s[u].receive_shadow = true;
    stage.extend([h, u]);
    for y in [-1.0f32, 1.0] {
        let ie = s.mesh(root, Arc::new(Geometry::plane(10.0, 9.0, 1, 1)), c);
        s[ie].position.set(y * 4.6, 4.5, 1.0);
        s[ie].rotation.y = -y * PI / 2.0;
        stage.push(ie);
    }
    let f = flat(&mut s, "#2a1c17", 0.6);
    let p = s.material(Material::basic(Color::css("#ff8a3d")));
    stage.push(bx(&mut s, root, 6.4, 0.14, 1.5, f, 0.0, 1.0, 1.0, true));
    stage.push(bx(&mut s, root, 6.4, 1.0, 0.12, f, 0.0, 0.47, 1.7, true));
    stage.push(bx(&mut s, root, 6.4, 0.05, 0.03, p, 0.0, 0.9, 1.77, false));
    let mug_m = flat(&mut s, "#e8e2d6", 0.5);
    let m = s.mesh(root, Arc::new(Geometry::cylinder(0.1, 0.085, 0.2, 8)), mug_m);
    s[m].position.set(-2.1, 1.17, 1.15);
    s[m].cast_shadow = true;
    let pot_m = flat(&mut s, "#b5673c", 0.85);
    let g = s.mesh(root, Arc::new(Geometry::cylinder(0.12, 0.09, 0.18, 6)), pot_m);
    s[g].position.set(2.25, 1.16, 1.0);
    let leaf_m = flat(&mut s, "#3f9d6b", 0.85);
    let w = s.mesh(root, Arc::new(Geometry::icosahedron(0.22, 0)), leaf_m);
    s[w].position.set(2.25, 1.42, 1.0);
    s[w].cast_shadow = true;
    let kb = flat(&mut s, "#3a3f47", 0.4);
    let note = flat(&mut s, "#f3d34a", 0.7);
    stage.extend([m, g, w]);
    stage.push(bx(&mut s, root, 0.62, 0.035, 0.42, kb, 0.0, 1.09, 1.2, true));
    stage.push(bx(&mut s, root, 0.3, 0.02, 0.2, note, -1.25, 1.08, 1.35, false));
    let sign_mat = s.material(Material::basic(Color::hex(0xffffff)).transparent(true).depth_write(false));
    let sign_node = s.mesh(root, Arc::new(Geometry::plane(2.9, 0.9, 1, 1)), sign_mat);
    s[sign_node].position.set(0.0, 4.35, -2.48);
    stage.push(sign_node);

    // studio
    let v = s.group(root);
    let x = flat(&mut s, "#8a4b24", 0.8);
    for y in 0..17 {
        bx(&mut s, v, 0.13, 5.2, 0.12, x, -1.76 + y as f32 * 0.22, 2.9, -2.58, false);
    }
    let back = flat(&mut s, "#2b160b", 0.95);
    bx(&mut s, v, 3.9, 5.3, 0.06, back, 0.0, 2.9, -2.66, false);
    let shelf = flat(&mut s, "#17262b", 0.85);
    let jar = flat(&mut s, "#e7e0d2", 0.85);
    let red = flat(&mut s, "#e45d4c", 0.85);
    bx(&mut s, v, 1.7, 0.07, 0.36, shelf, 3.0, 3.25, -2.5, true);
    bx(&mut s, v, 0.26, 0.34, 0.24, jar, 2.5, 3.46, -2.5, true);
    bx(&mut s, v, 0.22, 0.26, 0.2, red, 3.45, 3.42, -2.5, true);
    let ico_m = flat(&mut s, "#f1ebe0", 0.85);
    let k = s.mesh(v, Arc::new(Geometry::icosahedron(0.16, 0)), ico_m);
    s[k].position.set(2.98, 3.45, -2.5);
    let poster = canvas_tex(230, 300, |y| {
        y.set_fill_style("#10181c");
        y.fill_rect(0.0, 0.0, 230.0, 300.0);
        y.set_fill_style(linear_gradient(0.0, 30.0, 0.0, 190.0, &[(0.0, "#f08a4b"), (1.0, "#3b2a4d")]));
        y.fill_rect(18.0, 22.0, 194.0, 180.0);
        y.set_fill_style("#141a22");
        for re in 0..9 {
            let r = re as f32;
            y.fill_rect(18.0 + r * 22.0, 162.0 - br(r) * 90.0, 18.0, 40.0 + br(r) * 90.0);
        }
        y.set_fill_style("#f08a4b");
        y.fill_rect(18.0, 232.0, 120.0, 8.0);
        y.set_fill_style("#6b7a80");
        y.fill_rect(18.0, 252.0, 80.0, 6.0);
    });
    let pm = s.material(Material::basic(Color::hex(0xffffff)).map(poster));
    let sp = s.mesh(v, Arc::new(Geometry::plane(1.15, 1.5, 1, 1)), pm);
    s[sp].position.set(-3.0, 3.55, -2.66);

    // diner
    let tt = s.group(root);
    let city = canvas_tex(512, 300, |y| {
        y.set_fill_style(linear_gradient(0.0, 0.0, 0.0, 300.0, &[(0.0, "#0d1140"), (1.0, "#3a2f8a")]));
        y.fill_rect(0.0, 0.0, 512.0, 300.0);
        for re in 0..14 {
            let r = re as f32;
            let ge = 26.0 + br(r) * 34.0;
            let de = 70.0 + br(r + 20.0) * 150.0;
            let ce = r * 38.0 - 6.0;
            y.set_fill_style("#12143a");
            y.fill_rect(ce, 300.0 - de, ge, de);
            for d in 0..16 {
                let df = d as f32;
                if br(r * 31.0 + df) >= 0.55 {
                    y.set_fill_style(if br(r + df) > 0.5 { "#ffd27a" } else { "#ff8ac0" });
                    y.fill_rect(ce + 4.0 + (d % 3) as f32 * 8.0, 300.0 - de + 8.0 + (d / 3) as f32 * 14.0, 4.0, 6.0);
                }
            }
        }
        y.set_stroke_style("rgba(190,200,255,0.22)");
        y.set_line_width(1.0);
        for re in 0..90 {
            let r = re as f32;
            let ge = br(r + 100.0) * 512.0;
            let de = br(r + 200.0) * 300.0;
            y.begin_path();
            y.move_to(ge, de);
            y.line_to(ge - 4.0, de + 16.0);
            y.stroke();
        }
    });
    let cm = s.material(Material::basic(Color::hex(0xffffff)).map(city));
    let mwin = s.mesh(tt, Arc::new(Geometry::plane(6.4, 3.7, 1, 1)), cm);
    s[mwin].position.set(0.0, 3.25, -2.66);
    let cc = flat(&mut s, "#0e1030", 0.85);
    bx(&mut s, tt, 6.7, 0.14, 0.14, cc, 0.0, 5.15, -2.6, false);
    bx(&mut s, tt, 6.7, 0.14, 0.14, cc, 0.0, 1.36, -2.6, false);
    bx(&mut s, tt, 0.12, 3.8, 0.12, cc, 0.0, 3.25, -2.6, false);
    bx(&mut s, tt, 0.12, 3.8, 0.12, cc, -3.3, 3.25, -2.6, false);
    bx(&mut s, tt, 0.12, 3.8, 0.12, cc, 3.3, 3.25, -2.6, false);
    let booth = flat(&mut s, "#b3262e", 0.55);
    bx(&mut s, tt, 1.7, 1.9, 0.3, booth, AM - 0.1, 0.95, -0.85, true);
    bx(&mut s, tt, 1.7, 1.9, 0.3, booth, RM + 0.1, 0.95, -0.85, true);
    let shade_m = s.material(Material::standard(Color::css("#14162e")).roughness(0.6).flat().double_sided());
    let shade = s.mesh(tt, Arc::new(Geometry::cylinder_full(0.0, 0.42, 0.34, 7, 1, true, 0.0, PI * 2.0)), shade_m);
    s[shade].position.set(0.0, 3.5, 0.5);
    let bulb_m = s.material(Material::basic(Color::css("#fff3d0")));
    let bulb = s.mesh(tt, Arc::new(Geometry::sphere(0.1, 8, 6)), bulb_m);
    s[bulb].position.set(0.0, 3.38, 0.5);
    bx(&mut s, tt, 0.02, 3.6, 0.02, cc, 0.0, 5.45, 0.5, false);

    // terminal
    let pp = s.group(root);
    let code = |seed: f32| {
        canvas_tex(256, 320, move |ie| {
            ie.set_fill_style("#06110c");
            ie.fill_rect(0.0, 0.0, 256.0, 320.0);
            for re in 0..26 {
                let r = re as f32;
                let mut ge = 12.0 + if br(seed + r) < 0.3 { 16.0 } else { 0.0 };
                for de in 0..5 {
                    let d = de as f32;
                    let ce = 14.0 + br(seed + r * 7.0 + d) * 44.0;
                    if ge + ce > 244.0 {
                        break;
                    }
                    ie.set_fill_style(if br(seed + r + d * 3.0) > 0.92 {
                        "#e6fff2"
                    } else if br(seed + r * 5.0 + d) > 0.5 {
                        "#39ff9c"
                    } else {
                        "#1f9c63"
                    });
                    ie.fill_rect(ge, 12.0 + r * 12.0, ce, 5.0);
                    ge += ce + 8.0;
                }
            }
        })
    };
    let frame_m = flat(&mut s, "#141c18", 0.85);
    for (ie, y) in [-3.05f32, 0.0, 3.05].into_iter().enumerate() {
        let big = ie == 1;
        let m = s.material(Material::basic(Color::css("#6f7f77")).map(code(ie as f32 * 97.0 + 5.0)));
        let re = s.mesh(pp, Arc::new(Geometry::plane(if big { 3.2 } else { 2.3 }, if big { 3.6 } else { 2.9 }, 1, 1)), m);
        s[re].position.set(y, if big { 3.3 } else { 3.1 }, -2.64);
        bx(&mut s, pp, if big { 3.36 } else { 2.46 }, if big { 3.76 } else { 3.06 }, 0.05, frame_m, y, if big { 3.3 } else { 3.1 }, -2.69, false);
    }
    let tower = flat(&mut s, "#1a2520", 0.85);
    bx(&mut s, pp, 0.5, 0.5, 0.5, tower, -3.7, 0.25, -1.6, true);
    bx(&mut s, pp, 0.5, 0.5, 0.5, tower, -3.7, 0.75, -1.6, true);
    let led = s.material(Material::basic(Color::css("#39ff9c")));
    bx(&mut s, pp, 0.06, 0.06, 0.03, led, -3.55, 0.8, -1.34, false);
    stage.extend([v, tt, pp]);

    let person = Person { skin: skin_color(skin), hair: if skin == "light" { "#4a3323" } else { "#17131a" } };
    let a = build_rig(&mut s, root, 10.0, true, RigLook::Flat, Some(&person));
    let b = build_rig(&mut s, root, 10.0, true, RigLook::Flat, None);
    s[a.root].position.set(AM, 0.0, 0.0);
    s[a.root].rotation.y = 0.42;
    s[b.root].position.set(RM, 0.0, 0.0);
    s[b.root].rotation.y = -0.42;
    let gc = s.mat_mut(b.glow[0]).color;
    s.mat_mut(b.glow[0]).color = gc.scale(1.5);
    let sun = s.light(
        root,
        Light::Directional {
            color: Color::hex(16773341),
            intensity: 2.3,
            target: Vec3::ZERO,
            shadow: Shadow { map_size: 1024, radius: 5.0, left: -5.0, right: 5.0, top: 6.0, bottom: -1.0, bias: -0.0006, ..Default::default() },
        },
    );
    s[sun].position.set(-3.0, 6.0, 6.0);
    s[sun].cast_shadow = true;
    let hemi = s.light(root, Light::Hemisphere { sky: Color::hex(16765606), ground: Color::hex(1582120), intensity: 0.55 });
    let rim = s.light(root, Light::Point { color: Color::hex(16742973), intensity: 16.0, distance: 14.0, decay: 1.6 });
    s[rim].position.set(0.0, 3.2, -1.5);
    let glow = s.light(root, Light::Point { color: Color::hex(16767400), intensity: 7.0, distance: 9.0, decay: 1.8 });
    s[glow].position.set(0.0, 4.3, -1.7);

    let mut r = Renderer::new(IM, HB);
    r.set_clear_color(Color::hex(328967), 1.0);
    r.shadows = true;
    r.shadow_type = ShadowType::PcfSoft;
    r.tone_mapping = ToneMapping::AcesFilmic;
    r.tone_mapping_exposure = 1.05;
    Room {
        key: skin.to_string(),
        scene: s,
        renderer: r,
        a,
        b,
        rooms: [("studio", v), ("diner", tt), ("terminal", pp)],
        wall: c,
        floor: l,
        floor_tex,
        desk: f,
        strip: p,
        sign_mat,
        sign_node,
        sign_key: String::new(),
        rim,
        glow,
        hemi,
        sun,
        stage,
    }
}

/// `iue(text, colour)`: the neon sign texture.
fn sign_texture(text: &str, color: &str) -> Arc<Texture> {
    canvas_tex(580, 180, |n| {
        n.clear_rect(0.0, 0.0, 580.0, 180.0);
        let mut size = 96.0f32;
        let fam = super::super::kit::family::SANS;
        super::super::kit::set_font(n, size, 700, fam);
        let i = n.measure_text(text);
        if i > 520.0 {
            size = (size * 520.0 / i).floor();
        }
        super::super::kit::set_font(n, size, 700, fam);
        n.set_text_align_str("center");
        n.set_text_baseline_str("middle");
        n.set_line_join("round");
        n.set_shadow_color(color);
        n.set_shadow_blur(26.0);
        n.set_stroke_style(color);
        n.set_line_width(5.0);
        n.stroke_text(text, 290.0, 92.0);
        n.set_shadow_blur(10.0);
        n.set_stroke_style("#ffffff");
        n.set_line_width(2.0);
        n.stroke_text(text, 290.0, 92.0);
    })
}

/// One character's state for a frame.
pub(crate) struct Actor<'a> {
    pub action: &'a str,
    pub local: f32,
    pub talk: f32,
    pub listen: f32,
    pub color: &'a str,
}

pub(crate) struct RoomIn<'a> {
    pub set: &'a str,
    pub t: f32,
    pub shot: Shot,
    pub sign: &'a str,
    pub accent: &'a str,
    pub skin: &'a str,
    pub a: Actor<'a>,
    pub b: Actor<'a>,
    /// A background clip sits underneath: hide the room, clear to transparent.
    pub transparent: bool,
}

pub(crate) struct RoomOut {
    pub pix: Pixmap,
    pub a: (f32, f32),
    #[allow(dead_code)]
    pub b: (f32, f32),
}

fn recolor(s: &mut Scene, rig: &Rig, color: &str) {
    let v = Color::css(color);
    s.mat_mut(rig.body[0]).color = v;
    s.mat_mut(rig.limbs).color = v.scale(0.8);
}

/// `aue(e)`.
pub(crate) fn render_room(e: &RoomIn) -> RoomOut {
    ROOM.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_none_or(|r| r.key != e.skin) {
            *slot = Some(build_room(e.skin));
        }
        let s = slot.as_mut().unwrap();
        let i = set_look(e.set);
        for (name, id) in s.rooms {
            s.scene[id].visible = name == e.set;
        }
        s.scene.mat_mut(s.wall).color = Color::css(i.wall);
        s.scene.mat_mut(s.floor).color = Color::css(i.floor);
        s.scene.mat_mut(s.floor).map = if e.set == "diner" { Some(s.floor_tex.clone()) } else { None };
        s.scene.mat_mut(s.desk).color = Color::css(i.desk);
        s.scene.mat_mut(s.strip).color = Color::css(i.strip);
        if let Some(Light::Point { color, .. }) = s.scene[s.rim].light_mut() {
            *color = Color::css(i.rim);
        }
        if let Some(Light::Point { color, .. }) = s.scene[s.glow].light_mut() {
            *color = Color::css(i.sign);
        }
        if let Some(Light::Hemisphere { sky, ground, intensity }) = s.scene[s.hemi].light_mut() {
            *sky = Color::css(i.sky);
            *ground = Color::css(i.ground);
            *intensity = i.hemi;
        }
        if let Some(Light::Directional { intensity, .. }) = s.scene[s.sun].light_mut() {
            *intensity = i.key;
        }
        let key = format!("{}|{}", e.sign, i.sign);
        if s.sign_key != key {
            let txt: String = e.sign.to_uppercase().chars().take(18).collect();
            s.scene.mat_mut(s.sign_mat).map = if e.sign.is_empty() { None } else { Some(sign_texture(&txt, i.sign)) };
            s.scene.mat_mut(s.sign_mat).visible = !e.sign.is_empty();
            s.sign_key = key;
        }
        s.scene.mat_mut(s.sign_mat).opacity = if br((e.t * 14.0).floor()) > 0.97 { 0.55 } else { 1.0 };
        for id in s.stage.clone() {
            if e.transparent {
                s.scene[id].visible = false;
            } else if !s.rooms.iter().any(|(_, r)| *r == id) {
                s.scene[id].visible = id != s.sign_node || !e.sign.is_empty();
            }
        }
        s.renderer.clear_alpha = if e.transparent { 0.0 } else { 1.0 };

        let (a, b) = (s.a.clone(), s.b.clone());
        recolor(&mut s.scene, &a, e.a.color);
        recolor(&mut s.scene, &b, e.b.color);
        s.scene.mat_mut(b.body[1]).color = Color::css(e.b.color).lerp(Color::css("#ffffff"), 0.22);
        s.scene.mat_mut(b.glow[1]).color = Color::css(e.accent);
        s.scene[b.antenna].position.y = 1.23 + (e.t * 3.0).sin() * 0.03;
        let mut o = pose(e.a.action, e.a.local, e.t + 1.7, e.a.talk);
        o.head_yaw += e.a.listen * 24.0;
        apply_pose(&mut s.scene, &a, &o, e.a.talk);
        let mut l = pose(e.b.action, e.b.local, e.t, e.b.talk);
        l.head_yaw -= e.b.listen * 24.0;
        apply_pose(&mut s.scene, &b, &l, e.b.talk);
        s.scene[b.root].position.y = 0.05 + (e.t * 1.7).sin() * 0.03;

        let c = e.shot;
        let mut cam = PerspectiveCamera::new(32.0, 9.0 / 16.0, 0.1, 80.0);
        let h = c.vis / 2.0 / (cam.fov.to_radians() / 2.0).tan();
        let u = c.orbit + (e.t * 0.31).sin() * 0.03;
        cam.position = vec3(c.x + u.sin() * h, c.y + c.rise + (e.t * 0.23).sin() * 0.03, c.z + u.cos() * h);
        cam.look_at(vec3(c.x, c.y, c.z));
        let oy = (0.5 - c.fy) * HB as f32;
        let pix = render_offset(&mut s.renderer, &s.scene, &cam, IM, HB, 0.0, oy);
        let pa = s.scene.world_position(a.head_anchor);
        let pb = s.scene.world_position(b.head_anchor);
        RoomOut {
            pix,
            a: project_offset(&cam, pa, IM as f32, HB as f32, 0.0, oy),
            b: project_offset(&cam, pb, IM as f32, HB as f32, 0.0, oy),
        }
    })
}
