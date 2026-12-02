//! Software 3D renderer standing in for three.js r170 in the ported 3D video themes
//! (blox, space, cutaway, diorama, ps2, story art "3d"/"ps2").
//!
//! Offline, CPU-only, parallel (rayon). Output is a premultiplied `tiny_skia::Pixmap`
//! ready for `Canvas::draw_image`. See `docs/gfx3d.md` for the three.js -> gfx3d mapping.
//!
//! ```no_run
//! use phantom_render::gfx3d::*;
//! use std::sync::Arc;
//! let mut scene = Scene::new();
//! let root = scene.root();
//! let mat = scene.material(Material::standard(0x44aa88).roughness(0.6));
//! let cube = scene.mesh(root, Arc::new(Geometry::cube(1.0, 1.0, 1.0)), mat);
//! scene[cube].rotation.y = 0.5;
//! scene.light(root, Light::Ambient { color: Color::WHITE, intensity: 1.0 });
//! let mut cam = PerspectiveCamera::new(32.0, 9.0 / 16.0, 0.1, 100.0);
//! cam.position = vec3(3.0, 2.0, 5.0);
//! cam.look_at(Vec3::ZERO);
//! let frame = Renderer::new(1080, 1920).render(&scene, &cam);
//! ```

mod geometry;
mod material;
mod math;
mod raster;
mod scene;

pub use geometry::{Geometry, Shape};
pub use material::{linear_to_srgb, srgb_to_linear, Color, Filter, Material, MaterialKind, Side, Texture, Wrap};
pub use math::{deg, vec3, Euler, EulerOrder, Mat4, Quat, Vec3};
pub use raster::{tone_map, Renderer, ShadowType, ToneMapping};
pub use scene::{Environment, Fog, Light, MatId, Node, NodeId, NodeKind, PerspectiveCamera, Scene, Shadow};
