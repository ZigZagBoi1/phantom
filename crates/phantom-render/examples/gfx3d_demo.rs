//! Renders a small diorama with gfx3d at 1080x1920 and writes `target/gfx3d_demo.png`.
//!
//! cargo run --release -p phantom-render --example gfx3d_demo

use phantom_render::gfx3d::*;
use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Instant;
use tiny_skia::{Paint, Pixmap, Rect, Transform};

fn sign_texture() -> Arc<Texture> {
    // Stand-in for the old canvas textures: draw with tiny-skia, wrap as a Texture.
    let mut p = Pixmap::new(128, 64).unwrap();
    p.fill(tiny_skia::Color::from_rgba8(250, 240, 220, 255));
    let mut paint = Paint::default();
    paint.set_color_rgba8(220, 70, 60, 255);
    p.fill_rect(Rect::from_xywh(0.0, 0.0, 128.0, 14.0).unwrap(), &paint, Transform::identity(), None);
    paint.set_color_rgba8(40, 60, 90, 255);
    for i in 0..4 {
        p.fill_rect(Rect::from_xywh(12.0 + i as f32 * 28.0, 24.0, 18.0, 30.0).unwrap(), &paint, Transform::identity(), None);
    }
    Arc::new(Texture::from_pixmap(&p))
}

fn checker_texture() -> Arc<Texture> {
    let mut p = Pixmap::new(8, 8).unwrap();
    for y in 0..8 {
        for x in 0..8 {
            let v = if (x / 4 + y / 4) % 2 == 0 { 255 } else { 225 };
            let mut paint = Paint::default();
            paint.set_color_rgba8(v, v, v, 255);
            p.fill_rect(Rect::from_xywh(x as f32, y as f32, 1.0, 1.0).unwrap(), &paint, Transform::identity(), None);
        }
    }
    Arc::new(Texture::from_pixmap(&p).repeating(40.0, 40.0).nearest())
}

fn main() {
    let (w, h) = (1080u32, 1920u32);
    let mut scene = Scene::new();
    let root = scene.root();
    let fog_col = Color::hex(0xbfd4e6);
    scene.fog = Some(Fog::Linear { color: fog_col, near: 14.0, far: 60.0 });
    scene.environment = Some(Environment::room(0.3));

    // sky dome (the app's gradient ShaderMaterial)
    let sky = scene.material(Material::sky_gradient("#6fa8dc", "#bfd4e6", "#e8dcc8"));
    scene.mesh(root, Arc::new(Geometry::sphere(100.0, 24, 12)), sky);

    // ground
    let ground_m = scene.material(Material::standard("#7fae5a").roughness(0.95).map(checker_texture()));
    let ground = scene.mesh(root, Arc::new(Geometry::plane(200.0, 200.0, 1, 1)), ground_m);
    scene[ground].rotation.x = -PI / 2.0;
    scene[ground].receive_shadow = true;

    // a raised diorama block
    let dirt = scene.material(Material::standard("#8a6a4a").roughness(0.9));
    let grass = scene.material(Material::standard("#5d9a48").roughness(0.9));
    let base = scene.group(root);
    let b1 = scene.mesh(base, Arc::new(Geometry::rounded_box(7.0, 0.8, 7.0, 2, 0.12)), dirt);
    scene[b1].position.y = 0.4;
    let b2 = scene.mesh(base, Arc::new(Geometry::cube(6.9, 0.12, 6.9)), grass);
    scene[b2].position.y = 0.86;
    for id in [b1, b2] {
        scene[id].cast_shadow = true;
        scene[id].receive_shadow = true;
    }

    // house: box + extruded gable roof + sign
    let wall = scene.material(Material::standard("#f1ebe0").roughness(0.7));
    let roof = scene.material(Material::standard("#c0504d").roughness(0.6).flat());
    let house = scene.group(base);
    scene[house].position = vec3(-1.2, 0.92, -0.8);
    scene[house].rotation.y = 0.35;
    let body = scene.mesh(house, Arc::new(Geometry::cube(2.2, 1.6, 1.8)), wall);
    scene[body].position.y = 0.8;
    let mut gable = Shape::new();
    gable.move_to(-1.3, 0.0).line_to(1.3, 0.0).line_to(0.0, 1.1).close_path();
    let roof_geo = Geometry::extrude(&gable, 2.0, 12).translate(0.0, 0.0, -1.0);
    let rf = scene.mesh(house, Arc::new(roof_geo), roof);
    scene[rf].position.y = 1.6;
    let sign_m = scene.material(Material::standard(0xffffff).roughness(0.8).map(sign_texture()));
    let sign = scene.mesh(house, Arc::new(Geometry::plane(1.4, 0.7, 1, 1)), sign_m);
    scene[sign].position = vec3(0.0, 0.95, 0.91);
    for id in [body, rf] {
        scene[id].cast_shadow = true;
        scene[id].receive_shadow = true;
    }

    // trees: cylinder trunks + cone / icosahedron canopies
    let trunk = scene.material(Material::standard("#7a5034").roughness(0.9));
    let leaf = scene.material(Material::standard("#3f9d6b").roughness(0.8).flat());
    let leaf2 = scene.material(Material::toon("#7cc35a"));
    let tree_spots = [(2.2, -2.0, 1.0), (2.6, 1.4, 0.8), (-2.6, 2.2, 0.9), (0.9, -2.7, 0.7), (-2.8, -2.6, 1.1)];
    for (i, (x, z, s)) in tree_spots.iter().enumerate() {
        let t = scene.group(base);
        scene[t].position = vec3(*x, 0.92, *z);
        scene[t].scale = Vec3::splat(*s);
        let tr = scene.mesh(t, Arc::new(Geometry::cylinder(0.1, 0.14, 0.8, 8)), trunk);
        scene[tr].position.y = 0.4;
        let canopy = if i % 2 == 0 {
            let c = scene.mesh(t, Arc::new(Geometry::cone(0.7, 1.6, 8)), leaf);
            scene[c].position.y = 1.5;
            c
        } else {
            let c = scene.mesh(t, Arc::new(Geometry::icosahedron(0.7, 1)), leaf2);
            scene[c].position.y = 1.3;
            c
        };
        for id in [tr, canopy] {
            scene[id].cast_shadow = true;
            scene[id].receive_shadow = true;
        }
    }

    // spheres, a torus, a capsule character and a glass box
    let red = scene.material(Material::standard("#e2533b").roughness(0.25));
    let blue = scene.material(Material::standard("#3b7be2").roughness(0.4).metalness(0.3));
    let gold = scene.material(Material::phong("#e8b33b").shininess(60.0));
    let glass = scene.material(Material::standard("#bfe6f6").roughness(0.1).opacity(0.45).depth_write(false));
    let lamp = scene.material(Material::standard("#ffd27a").emissive("#ffb040", 1.5));
    let s1 = scene.mesh(base, Arc::new(Geometry::sphere(0.45, 32, 16)), red);
    scene[s1].position = vec3(1.0, 1.37, 0.9);
    let s2 = scene.mesh(base, Arc::new(Geometry::sphere(0.3, 32, 16)), blue);
    scene[s2].position = vec3(0.1, 1.22, 2.1);
    let tor = scene.mesh(base, Arc::new(Geometry::torus(0.35, 0.12, 12, 32, 2.0 * PI)), gold);
    scene[tor].position = vec3(-0.4, 1.4, 1.4);
    scene[tor].rotation = Euler::new(0.4, 0.6, 0.0);
    let cap = scene.mesh(base, Arc::new(Geometry::capsule(0.22, 0.5, 4, 12)), blue);
    scene[cap].position = vec3(1.9, 1.39, -0.3);
    let gb = scene.mesh(base, Arc::new(Geometry::cube(0.9, 0.9, 0.9)), glass);
    scene[gb].position = vec3(-1.9, 1.37, 1.6);
    scene[gb].rotation.y = 0.5;
    let lp = scene.mesh(base, Arc::new(Geometry::sphere(0.15, 16, 8)), lamp);
    scene[lp].position = vec3(0.3, 1.9, 0.2);
    for id in [s1, s2, tor, cap] {
        scene[id].cast_shadow = true;
        scene[id].receive_shadow = true;
    }
    // a little row of instanced fence posts
    let post = scene.material(Material::lambert("#d8c7a8"));
    let fence = scene.instanced_mesh(base, Arc::new(Geometry::cube(0.08, 0.4, 0.08)), post, 12);
    for i in 0..12 {
        let m = Mat4::translation(vec3(-3.2 + i as f32 * 0.55, 1.12, 3.2));
        scene[fence].set_matrix_at(i, m);
    }
    scene[fence].cast_shadow = true;

    // lights
    scene.light(root, Light::Hemisphere { sky: Color::css("#DDE6F0"), ground: Color::css("#6B5B4A"), intensity: 1.4 });
    let sun = scene.light(
        root,
        Light::Directional {
            color: Color::css("#FFF1DC"),
            intensity: 3.2,
            target: Vec3::ZERO,
            shadow: Shadow { map_size: 2048, bias: -0.0008, normal_bias: 0.02, radius: 3.0, left: -6.0, right: 6.0, top: 6.0, bottom: -6.0, near: 0.5, far: 40.0 },
        },
    );
    scene[sun].position = vec3(6.0, 10.0, 5.0);
    scene[sun].cast_shadow = true;
    let pl = scene.light(base, Light::Point { color: Color::css("#FFB060"), intensity: 3.0, distance: 4.0, decay: 1.6 });
    scene[pl].position = vec3(0.3, 2.2, 0.2);

    // camera
    let mut cam = PerspectiveCamera::new(30.0, w as f32 / h as f32, 0.1, 250.0);
    cam.position = vec3(13.0, 14.0, 22.0);
    cam.look_at(vec3(0.0, 1.0, 0.0));

    let mut r = Renderer::new(w, h);
    r.set_clear_color(fog_col, 1.0);
    r.tone_mapping = ToneMapping::AcesFilmic;
    r.tone_mapping_exposure = 1.05;
    r.shadows = true;
    r.shadow_type = ShadowType::PcfSoft;

    // warm-up + timed frames
    let mut img = r.render(&scene, &cam);
    let n = 5;
    let t0 = Instant::now();
    for i in 0..n {
        scene[tor].rotation.y = 0.6 + i as f32 * 0.1;
        img = r.render(&scene, &cam);
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
    println!("gfx3d_demo: {w}x{h}, supersample {}x, {:.1} ms/frame (avg of {n})", r.supersample, ms);

    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gfx3d_demo.png");
    img.save_png(&out).expect("write png");
    println!("wrote {}", out.canonicalize().unwrap_or(out).display());
}
