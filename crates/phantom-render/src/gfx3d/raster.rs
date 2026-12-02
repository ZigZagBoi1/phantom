//! The software rasterizer (`WebGLRenderer` stand-in).
//!
//! Pipeline per frame:
//! 1. walk the scene, collect lights, build directional shadow maps;
//! 2. transform + clip (near plane and a guard band) every mesh triangle, back-face cull;
//! 3. bin triangles into horizontal bands and process bands in parallel (rayon):
//!    opaque visibility buffer at `supersample²` samples per pixel (MSAA-style: one
//!    shade per pixel per covering triangle), points, then transparent triangles
//!    sorted back-to-front by object, finally a box-filter resolve.
//!
//! Colour handling follows three.js r170: linear lighting, `toneMapping`, then sRGB
//! output encoding, then fog mixed in output space, blending in output space.

use super::material::{linear_to_srgb, Color, Material, MaterialKind, Side};
use super::math::{vec3, Mat4, Vec3};
use super::scene::{Fog, Light, NodeKind, PerspectiveCamera, Scene};
use rayon::prelude::*;
use std::f32::consts::PI;
use tiny_skia::Pixmap;

/// `renderer.toneMapping`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToneMapping {
    /// `NoToneMapping` (three default)
    #[default]
    None,
    /// `LinearToneMapping`
    Linear,
    /// `ReinhardToneMapping`
    Reinhard,
    /// `ACESFilmicToneMapping`
    AcesFilmic,
}

/// `renderer.shadowMap.type`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ShadowType {
    /// `BasicShadowMap`
    Basic,
    /// `PCFShadowMap` (three default; uses `shadow.radius`)
    #[default]
    Pcf,
    /// `PCFSoftShadowMap`
    PcfSoft,
}

/// `WebGLRenderer` settings. Call [`Renderer::render`] per frame.
#[derive(Clone, Debug)]
pub struct Renderer {
    pub width: u32,
    pub height: u32,
    /// Samples per pixel along each axis (2 = 4 samples, the default). 1 disables AA.
    pub supersample: u32,
    /// `renderer.setClearColor(color, alpha)`
    pub clear_color: Color,
    pub clear_alpha: f32,
    pub tone_mapping: ToneMapping,
    /// `renderer.toneMappingExposure`
    pub tone_mapping_exposure: f32,
    /// `renderer.outputColorSpace = SRGBColorSpace` (default true). false = linear output.
    pub output_srgb: bool,
    /// `renderer.shadowMap.enabled`
    pub shadows: bool,
    pub shadow_type: ShadowType,
    /// PS1/PS2-style wobble: snap projected vertices to the output pixel grid.
    pub vertex_snap: bool,
    /// Low-res surface noise ("dirty texture" look), 0 = off, ~0.18 = PS2 grit.
    pub grit: f32,
}

impl Renderer {
    /// `new WebGLRenderer({ alpha: true })` + `setSize(w, h)`: transparent black clear.
    pub fn new(width: u32, height: u32) -> Renderer {
        Renderer {
            width,
            height,
            supersample: 2,
            clear_color: Color::BLACK,
            clear_alpha: 0.0,
            tone_mapping: ToneMapping::None,
            tone_mapping_exposure: 1.0,
            output_srgb: true,
            shadows: false,
            shadow_type: ShadowType::Pcf,
            vertex_snap: false,
            grit: 0.0,
        }
    }
    /// `renderer.setClearColor(color, alpha)`
    pub fn set_clear_color(&mut self, c: impl Into<Color>, alpha: f32) {
        self.clear_color = c.into();
        self.clear_alpha = alpha;
    }

    /// `renderer.render(scene, camera)` into a new premultiplied RGBA pixmap.
    pub fn render(&self, scene: &Scene, camera: &PerspectiveCamera) -> Pixmap {
        let mut p = Pixmap::new(self.width.max(1), self.height.max(1)).expect("pixmap size");
        self.render_into(scene, camera, &mut p);
        p
    }

    /// Render into an existing pixmap (its size overrides `width`/`height`).
    pub fn render_into(&self, scene: &Scene, camera: &PerspectiveCamera, out: &mut Pixmap) {
        let (w, h) = (out.width() as usize, out.height() as usize);
        let ss = self.supersample.clamp(1, 4) as usize;
        let frame = Frame::build(self, scene, camera, w, h, ss);
        let band_px = 16usize;
        let row_bytes = w * 4;
        out.data_mut().par_chunks_mut(row_bytes * band_px).enumerate().for_each(|(bi, chunk)| {
            let y0 = bi * band_px;
            let rows = chunk.len() / row_bytes;
            frame.render_band(bi, y0, rows, chunk);
        });
    }
}

const NA: usize = 11; // wpos(3) normal(3) uv(2) lpos(3)
/// Coverage tolerance so samples lying exactly on a shared edge are never dropped.
const EDGE_EPS: f32 = 1e-5;

#[derive(Clone)]
struct RTri {
    x: [f32; 3],
    y: [f32; 3],
    z: [f32; 3],
    iw: [f32; 3],
    attr: [[f32; NA]; 3],
    // barycentric plane equations: b_i = ea[i]*x + eb[i]*y + ec[i]
    ea: [f32; 3],
    eb: [f32; 3],
    ec: [f32; 3],
    mat: u32,
    receive_shadow: bool,
    back: bool,
    face_n: Vec3,
}

impl RTri {
    fn setup(&mut self) -> bool {
        let (x, y) = (self.x, self.y);
        let area = (x[1] - x[0]) * (y[2] - y[0]) - (x[2] - x[0]) * (y[1] - y[0]);
        if area.abs() < 1e-12 || !area.is_finite() {
            return false;
        }
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            // b_i is the (normalised) edge function of edge j->k
            let a = (y[j] - y[k]) / area;
            let b = (x[k] - x[j]) / area;
            let c = -(a * (x[j] - x[0]) + b * (y[j] - y[0])); // relative to vertex 0 for precision
            self.ea[i] = a;
            self.eb[i] = b;
            self.ec[i] = c;
        }
        true
    }
    #[inline]
    fn bary(&self, px: f32, py: f32) -> [f32; 3] {
        let (dx, dy) = (px - self.x[0], py - self.y[0]);
        [
            self.ea[0] * dx + self.eb[0] * dy + self.ec[0],
            self.ea[1] * dx + self.eb[1] * dy + self.ec[1],
            self.ea[2] * dx + self.eb[2] * dy + self.ec[2],
        ]
    }
    /// Depth key at barycentrics (relative form keeps precision for nearby surfaces).
    #[inline]
    fn depth(&self, b: [f32; 3]) -> f32 {
        self.z[0] + b[1] * (self.z[1] - self.z[0]) + b[2] * (self.z[2] - self.z[0])
    }
    fn bbox(&self) -> (f32, f32, f32, f32) {
        let (x, y) = (self.x, self.y);
        (x[0].min(x[1]).min(x[2]), y[0].min(y[1]).min(y[2]), x[0].max(x[1]).max(x[2]), y[0].max(y[1]).max(y[2]))
    }
}

enum LightW {
    Ambient(Color),
    Hemi { sky: Color, ground: Color, up: Vec3 },
    Dir { radiance: Color, dir: Vec3, shadow: Option<usize> },
    Point { pos: Vec3, radiance: Color, distance: f32, decay: f32 },
}

struct ShadowMap {
    vp: Mat4,
    size: usize,
    depth: Vec<f32>,
    bias: f32,
    normal_bias: f32,
    radius: f32,
}

struct ScreenPoint {
    x: f32,
    y: f32,
    z: f32,
    half: f32,
    rgba: [f32; 4],
}

struct Frame<'a> {
    r: &'a Renderer,
    scene: &'a Scene,
    w: usize,
    ss: usize,
    sw: usize,
    cam_pos: Vec3,
    cam_fwd: Vec3,
    lights: Vec<LightW>,
    shadows: Vec<ShadowMap>,
    opaque: Vec<RTri>,
    transparent: Vec<RTri>,
    bins_opaque: Vec<Vec<u32>>,
    bins_transparent: Vec<Vec<u32>>,
    points: Vec<ScreenPoint>,
    clear: [f32; 4],
    fog: Option<(Fog, [f32; 3])>,
}

struct MeshItem<'a> {
    world: Mat4,
    mesh: &'a super::geometry::Geometry,
    mat: u32,
    cast: bool,
    receive: bool,
    order: i32,
}

impl<'a> Frame<'a> {
    fn build(r: &'a Renderer, scene: &'a Scene, cam: &PerspectiveCamera, w: usize, h: usize, ss: usize) -> Frame<'a> {
        let view = cam.view_matrix();
        let proj = cam.projection_matrix();
        let vp = proj * view;
        let cam_pos = cam.position;
        let cam_fwd = cam.forward();

        // ---- collect
        let mut meshes: Vec<MeshItem> = Vec::new();
        let mut lights = Vec::new();
        let mut shadow_lights: Vec<(Mat4, super::scene::Shadow)> = Vec::new();
        let mut raw_points = Vec::new();
        scene.walk(|_, node, m| match &node.kind {
            NodeKind::Mesh { geometry, material, instances } => {
                let mat = scene.mat(*material);
                if !mat.visible {
                    return;
                }
                let item = |world: Mat4| MeshItem {
                    world,
                    mesh: geometry,
                    mat: material.0 as u32,
                    cast: node.cast_shadow,
                    receive: node.receive_shadow,
                    order: node.render_order,
                };
                match instances {
                    None => meshes.push(item(*m)),
                    Some(list) => meshes.extend(list.iter().map(|im| item(*m * *im))),
                }
            }
            NodeKind::Light(l) => {
                let pos = m.get_position();
                match l {
                    Light::Ambient { color, intensity } => lights.push(LightW::Ambient(color.scale(*intensity))),
                    Light::Hemisphere { sky, ground, intensity } => lights.push(LightW::Hemi {
                        sky: sky.scale(*intensity),
                        ground: ground.scale(*intensity),
                        up: pos.normalize(),
                    }),
                    Light::Directional { color, intensity, target, shadow } => {
                        let dir = (pos - *target).normalize();
                        let mut sidx = None;
                        if r.shadows && node.cast_shadow {
                            let rot = Mat4::look_at(pos, *target, Vec3::Y);
                            let lview = (Mat4::translation(pos) * rot).inverse();
                            let lproj = Mat4::orthographic(shadow.left, shadow.right, shadow.top, shadow.bottom, shadow.near, shadow.far);
                            sidx = Some(shadow_lights.len());
                            shadow_lights.push((lproj * lview, shadow.clone()));
                        }
                        lights.push(LightW::Dir { radiance: color.scale(*intensity), dir, shadow: sidx });
                    }
                    Light::Point { color, intensity, distance, decay } => {
                        lights.push(LightW::Point { pos, radiance: color.scale(*intensity), distance: *distance, decay: *decay })
                    }
                }
            }
            NodeKind::Points { positions, color, size, size_attenuation, opacity, fog } => {
                raw_points.push((*m, positions, *color, *size, *size_attenuation, *opacity, *fog));
            }
            NodeKind::Group => {}
        });

        // ---- shadow maps
        let shadow_type = r.shadow_type;
        let shadows: Vec<ShadowMap> = shadow_lights
            .into_iter()
            .map(|(lvp, sh)| build_shadow_map(scene, &meshes, lvp, &sh, shadow_type))
            .collect();

        let fog = scene.fog.map(|f| {
            let c = match f {
                Fog::Linear { color, .. } | Fog::Exp2 { color, .. } => color,
            };
            (f, if r.output_srgb { [linear_to_srgb(c.r), linear_to_srgb(c.g), linear_to_srgb(c.b)] } else { [c.r, c.g, c.b] })
        });

        let mut fr = Frame {
            r,
            scene,
            w,
            ss,
            sw: w * ss,
            cam_pos,
            cam_fwd,
            lights,
            shadows,
            opaque: Vec::new(),
            transparent: Vec::new(),
            bins_opaque: Vec::new(),
            bins_transparent: Vec::new(),
            points: Vec::new(),
            clear: [0.0; 4],
            fog,
        };
        let enc = |c: Color| if r.output_srgb { [linear_to_srgb(c.r), linear_to_srgb(c.g), linear_to_srgb(c.b)] } else { [c.r, c.g, c.b] };
        fr.clear = match scene.background {
            Some(c) => {
                let e = enc(c);
                [e[0], e[1], e[2], 1.0]
            }
            None => {
                let e = enc(r.clear_color);
                let a = r.clear_alpha.clamp(0.0, 1.0);
                [e[0] * a, e[1] * a, e[2] * a, a]
            }
        };

        // ---- geometry -> screen triangles
        let (sw, sh) = ((w * ss) as f32, (h * ss) as f32);
        // opaque: no-depth-write first (sky domes), then the rest in scene order
        let mut opaque_bg = Vec::new();
        let mut opaque = Vec::new();
        let mut transp: Vec<(i32, f32, Vec<RTri>)> = Vec::new();
        for it in &meshes {
            let mat = scene.mat(super::scene::MatId(it.mat as usize));
            let mut tris = Vec::new();
            emit_mesh(it, mat, &vp, sw, sh, if r.vertex_snap { ss as f32 } else { 0.0 }, &mut tris);
            if mat.transparent {
                let z = vp.transform_point(it.world.get_position()).z;
                transp.push((it.order, z, tris));
            } else if !mat.depth_write {
                opaque_bg.extend(tris);
            } else {
                opaque.extend(tris);
            }
        }
        // three: renderOrder ascending, then farther (larger z) first
        transp.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)));
        opaque_bg.extend(opaque);
        fr.opaque = opaque_bg;
        fr.transparent = transp.into_iter().flat_map(|t| t.2).collect();

        // ---- points
        for (m, positions, color, size, atten, opacity, pfog) in raw_points {
            let lit = fr.encode(color, true);
            for p in positions.iter() {
                let wp = m.transform_affine(*p);
                let c = vp.transform_vec4([wp.x, wp.y, wp.z, 1.0]);
                if c[3] <= cam.near * 0.5 {
                    continue;
                }
                let ndc = [c[0] / c[3], c[1] / c[3], c[2] / c[3]];
                if ndc[2] > 1.0 {
                    continue;
                }
                let px_size = if atten { size * (h as f32 * 0.5) / c[3] } else { size };
                let mut rgb = lit;
                if pfog {
                    rgb = fr.apply_fog(rgb, wp);
                }
                let a = opacity.clamp(0.0, 1.0);
                fr.points.push(ScreenPoint {
                    x: (ndc[0] * 0.5 + 0.5) * sw,
                    y: (1.0 - (ndc[1] * 0.5 + 0.5)) * sh,
                    z: -1.0 / c[3],
                    half: (px_size * ss as f32 * 0.5).max(0.5),
                    rgba: [rgb[0] * a, rgb[1] * a, rgb[2] * a, a],
                });
            }
        }

        // ---- binning (bands of 16 output rows)
        let band_rows = 16 * ss;
        let nb = h.div_ceil(16);
        let bin = |tris: &[RTri]| {
            let mut bins: Vec<Vec<u32>> = vec![Vec::new(); nb];
            for (i, t) in tris.iter().enumerate() {
                let (_, y0, _, y1) = t.bbox();
                if y1 < 0.0 || y0 >= sh {
                    continue;
                }
                let b0 = ((y0.max(0.0) as usize) / band_rows).min(nb - 1);
                let b1 = ((y1.min(sh - 1.0).max(0.0) as usize) / band_rows).min(nb - 1);
                for b in bins.iter_mut().take(b1 + 1).skip(b0) {
                    b.push(i as u32);
                }
            }
            bins
        };
        fr.bins_opaque = bin(&fr.opaque);
        fr.bins_transparent = bin(&fr.transparent);
        fr
    }

    /// Tone map + output-encode a linear colour.
    fn encode(&self, c: Color, tone_mapped: bool) -> [f32; 3] {
        let mut v = [c.r, c.g, c.b];
        if tone_mapped {
            v = tone_map(self.r.tone_mapping, self.r.tone_mapping_exposure, v);
        }
        if self.r.output_srgb {
            v = [linear_to_srgb(v[0].clamp(0.0, 1.0)), linear_to_srgb(v[1].clamp(0.0, 1.0)), linear_to_srgb(v[2].clamp(0.0, 1.0))];
        }
        v
    }

    fn apply_fog(&self, rgb: [f32; 3], wpos: Vec3) -> [f32; 3] {
        let Some((fog, fc)) = &self.fog else { return rgb };
        let d = (wpos - self.cam_pos).dot(self.cam_fwd);
        let f = match *fog {
            Fog::Linear { near, far, .. } => smoothstep(near, far, d),
            Fog::Exp2 { density, .. } => 1.0 - (-density * density * d * d).exp(),
        };
        [rgb[0] + (fc[0] - rgb[0]) * f, rgb[1] + (fc[1] - rgb[1]) * f, rgb[2] + (fc[2] - rgb[2]) * f]
    }

    fn shadow_factor(&self, si: usize, wpos: Vec3, n_geo: Vec3) -> f32 {
        let sm = &self.shadows[si];
        let p = wpos + n_geo * sm.normal_bias;
        let c = sm.vp.transform_point(p);
        let (u, v) = (c.x * 0.5 + 0.5, c.y * 0.5 + 0.5);
        let z = c.z * 0.5 + 0.5 + sm.bias;
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) || z > 1.0 {
            return 1.0;
        }
        let s = sm.size as f32;
        let (fx, fy) = (u * s - 0.5, v * s - 0.5);
        let lookup = |x: i64, y: i64| -> f32 {
            let x = x.clamp(0, sm.size as i64 - 1) as usize;
            let y = y.clamp(0, sm.size as i64 - 1) as usize;
            if z <= sm.depth[y * sm.size + x] { 1.0 } else { 0.0 }
        };
        let bilin = |fx: f32, fy: f32| -> f32 {
            let (x0, y0) = (fx.floor(), fy.floor());
            let (tx, ty) = (fx - x0, fy - y0);
            let (x0, y0) = (x0 as i64, y0 as i64);
            let a = lookup(x0, y0) + (lookup(x0 + 1, y0) - lookup(x0, y0)) * tx;
            let b = lookup(x0, y0 + 1) + (lookup(x0 + 1, y0 + 1) - lookup(x0, y0 + 1)) * tx;
            a + (b - a) * ty
        };
        match self.r.shadow_type {
            ShadowType::Basic => lookup((fx + 0.5) as i64, (fy + 0.5) as i64),
            ShadowType::Pcf | ShadowType::PcfSoft => {
                let rad = if self.r.shadow_type == ShadowType::Pcf { sm.radius.max(1.0) } else { 1.0 };
                let mut acc = 0.0;
                for dy in [-1.0f32, 0.0, 1.0] {
                    for dx in [-1.0f32, 0.0, 1.0] {
                        acc += bilin(fx + dx * rad, fy + dy * rad);
                    }
                }
                acc / 9.0
            }
        }
    }

    /// Shade a triangle at sample-space point; returns premultiplied output-space RGBA,
    /// or `None` when alpha-tested away.
    fn shade(&self, t: &RTri, px: f32, py: f32) -> Option<[f32; 4]> {
        let mat: &Material = self.scene.mat(super::scene::MatId(t.mat as usize));
        let b = t.bary(px, py);
        let wts = persp_weights(t, b);
        let mut a = [0.0f32; NA];
        for (v, wt) in wts.iter().enumerate() {
            for k in 0..NA {
                a[k] += t.attr[v][k] * wt;
            }
        }
        let wpos = vec3(a[0], a[1], a[2]);
        let (u, v) = (a[6], a[7]);

        // base colour / alpha
        let mut base = mat.color;
        let mut alpha = mat.opacity;
        if let Some(tex) = &mat.map {
            // UV footprint per output pixel via finite differences of the interpolation
            let uv_at = |dx: f32, dy: f32| {
                let w2 = persp_weights(t, t.bary(px + dx, py + dy));
                (
                    t.attr[0][6] * w2[0] + t.attr[1][6] * w2[1] + t.attr[2][6] * w2[2],
                    t.attr[0][7] * w2[0] + t.attr[1][7] * w2[1] + t.attr[2][7] * w2[2],
                )
            };
            let (ux, vx) = uv_at(1.0, 0.0);
            let (uy, vy) = uv_at(0.0, 1.0);
            let fx = ((ux - u) * tex.repeat[0]).hypot((vx - v) * tex.repeat[1]);
            let fy = ((uy - u) * tex.repeat[0]).hypot((vy - v) * tex.repeat[1]);
            let foot = fx.max(fy) * self.ss as f32 / tex.repeat[0].abs().max(tex.repeat[1].abs()).max(1e-6);
            let s = tex.sample(u, v, foot);
            let ta = s[3];
            if ta > 0.0 {
                base = base.mul(Color::linear(s[0] / ta, s[1] / ta, s[2] / ta));
            }
            alpha *= ta;
        }
        if mat.alpha_test > 0.0 && alpha < mat.alpha_test {
            return None;
        }
        if self.r.grit > 0.0 && !matches!(mat.kind, MaterialKind::SkyGradient { .. }) {
            // Blocky value noise in world space: reads as a low-res, slightly dirty texture.
            let cell = |p: f32, k: f32| (p * k).floor();
            let h = |x: f32, y: f32, z: f32| {
                let v = (x * 127.1 + y * 311.7 + z * 74.7).sin() * 43758.547;
                v - v.floor()
            };
            let n = 0.65 * h(cell(wpos.x, 9.0), cell(wpos.y, 9.0), cell(wpos.z, 9.0)) + 0.35 * h(cell(wpos.x, 31.0), cell(wpos.y, 31.0), cell(wpos.z, 31.0));
            base = base.scale(1.0 + self.r.grit * (n - 0.5) * 2.0);
        }

        let out_lin: Color;
        match &mat.kind {
            MaterialKind::Basic => out_lin = base,
            MaterialKind::SkyGradient { top, mid, low } => {
                let vy = vec3(a[8], a[9], a[10]).normalize().y;
                out_lin = if vy > 0.1 { mid.lerp(*top, smoothstep(0.07, 0.4, vy)) } else { low.lerp(*mid, smoothstep(-0.02, 0.07, vy)) };
            }
            kind => {
                let to_cam = self.cam_pos - wpos;
                let vdir = to_cam.normalize();
                let geo_n = if t.face_n.dot(vdir) < 0.0 { -t.face_n } else { t.face_n };
                let n = if mat.flat_shading {
                    geo_n
                } else {
                    let n = vec3(a[3], a[4], a[5]).normalize();
                    if t.back { -n } else { n }
                };
                let (diffuse_col, spec_col, shin, rough) = match kind {
                    MaterialKind::Standard { roughness, metalness } => {
                        let r = roughness.clamp(0.0525, 1.0);
                        let alpha_r = r * r;
                        let s = (2.0 / (alpha_r * alpha_r) - 2.0).clamp(0.5, 8192.0);
                        let f0 = Color::linear(0.04, 0.04, 0.04).lerp(base, *metalness);
                        (base.scale(1.0 - metalness), Some(f0), s, r)
                    }
                    MaterialKind::Phong { shininess, specular } => (base, Some(*specular), shininess.max(1e-4), 1.0),
                    _ => (base, None, 0.0, 1.0),
                };
                let toon = match kind {
                    MaterialKind::Toon { gradient } => Some(gradient),
                    _ => None,
                };
                let mut direct = [0.0f32; 3];
                let mut indirect = [0.0f32; 3];
                let mut spec = [0.0f32; 3];
                let add_direct = |l: Vec3, rad: Color, direct: &mut [f32; 3], spec: &mut [f32; 3]| {
                    let ndl = n.dot(l);
                    let k = match toon {
                        Some(g) => toon_ramp(g.as_deref(), ndl * 0.5 + 0.5),
                        None => ndl.max(0.0),
                    };
                    if k <= 0.0 {
                        return;
                    }
                    direct[0] += rad.r * k;
                    direct[1] += rad.g * k;
                    direct[2] += rad.b * k;
                    if let Some(sc) = spec_col {
                        let hv = (l + vdir).normalize();
                        let ndh = n.dot(hv).max(0.0);
                        let vdh = vdir.dot(hv).clamp(0.0, 1.0);
                        let fres = (1.0 - vdh).powi(5);
                        let d = (shin * 0.5 + 1.0) / PI * ndh.powf(shin) * 0.25;
                        let ik = k * d;
                        spec[0] += rad.r * ik * (sc.r + (1.0 - sc.r) * fres);
                        spec[1] += rad.g * ik * (sc.g + (1.0 - sc.g) * fres);
                        spec[2] += rad.b * ik * (sc.b + (1.0 - sc.b) * fres);
                    }
                };
                for l in &self.lights {
                    match l {
                        LightW::Ambient(c) => {
                            indirect[0] += c.r;
                            indirect[1] += c.g;
                            indirect[2] += c.b;
                        }
                        LightW::Hemi { sky, ground, up } => {
                            let c = ground.lerp(*sky, n.dot(*up) * 0.5 + 0.5);
                            indirect[0] += c.r;
                            indirect[1] += c.g;
                            indirect[2] += c.b;
                        }
                        LightW::Dir { radiance, dir, shadow } => {
                            let mut rad = *radiance;
                            if let (Some(si), true) = (shadow, t.receive_shadow) {
                                let f = self.shadow_factor(*si, wpos, geo_n);
                                if f <= 0.0 && spec_col.is_none() && toon.is_none() {
                                    continue;
                                }
                                rad = rad.scale(f);
                            }
                            add_direct(*dir, rad, &mut direct, &mut spec);
                        }
                        LightW::Point { pos, radiance, distance, decay } => {
                            let lv = *pos - wpos;
                            let d = lv.length();
                            if d <= 0.0 {
                                continue;
                            }
                            let mut fall = 1.0 / d.powf(*decay).max(0.01);
                            if *distance > 0.0 {
                                let q = (1.0 - (d / distance).powi(4)).clamp(0.0, 1.0);
                                fall *= q * q;
                            }
                            if fall <= 0.0 {
                                continue;
                            }
                            add_direct(lv / d, radiance.scale(fall), &mut direct, &mut spec);
                        }
                    }
                }
                let inv_pi = 1.0 / PI;
                let mut o = [
                    (direct[0] + indirect[0]) * diffuse_col.r * inv_pi + spec[0],
                    (direct[1] + indirect[1]) * diffuse_col.g * inv_pi + spec[1],
                    (direct[2] + indirect[2]) * diffuse_col.b * inv_pi + spec[2],
                ];
                if let (Some(env), MaterialKind::Standard { .. }) = (&self.scene.environment, kind) {
                    let er = env.radiance.scale(env.intensity);
                    let ndv = n.dot(vdir).clamp(0.0, 1.0);
                    let f0 = spec_col.unwrap_or(Color::linear(0.04, 0.04, 0.04));
                    let (ea, eb) = env_brdf(rough, ndv);
                    o[0] += er.r * (diffuse_col.r + f0.r * ea + eb);
                    o[1] += er.g * (diffuse_col.g + f0.g * ea + eb);
                    o[2] += er.b * (diffuse_col.b + f0.b * ea + eb);
                }
                out_lin = Color::linear(o[0], o[1], o[2]);
            }
        }
        let emis = match mat.kind {
            MaterialKind::Basic | MaterialKind::SkyGradient { .. } => Color::BLACK,
            _ => mat.emissive.scale(mat.emissive_intensity),
        };
        let lin = Color::linear(out_lin.r + emis.r, out_lin.g + emis.g, out_lin.b + emis.b);
        let mut rgb = self.encode(lin, mat.tone_mapped);
        if mat.fog {
            rgb = self.apply_fog(rgb, wpos);
        }
        let a = if mat.transparent { alpha.clamp(0.0, 1.0) } else { 1.0 };
        Some([rgb[0] * a, rgb[1] * a, rgb[2] * a, a])
    }

    fn render_band(&self, bi: usize, y0_px: usize, rows_px: usize, out: &mut [u8]) {
        let ss = self.ss;
        let sw = self.sw;
        let sy0 = y0_px * ss;
        let srows = rows_px * ss;
        let n = sw * srows;
        let mut depth = vec![f32::INFINITY; n];
        let mut ids = vec![u32::MAX; n];
        let mut color = vec![self.clear; n];
        let band_top = sy0 as f32;
        let band_bot = (sy0 + srows) as f32;

        // 1. opaque visibility
        for &ti in &self.bins_opaque[bi] {
            let t = &self.opaque[ti as usize];
            let mat = self.scene.mat(super::scene::MatId(t.mat as usize));
            let dw = mat.depth_write;
            raster_samples(t, sw, band_top, band_bot, |x, y, z| {
                let i = (y - sy0) * sw + x;
                if !mat.depth_test || z < depth[i] {
                    if dw {
                        depth[i] = z;
                    }
                    ids[i] = ti;
                }
            });
        }
        // 2. shade once per pixel per covering triangle
        let spp = ss * ss;
        let mut uniq: Vec<(u32, [f32; 4])> = Vec::with_capacity(spp);
        for py in 0..rows_px {
            for px in 0..self.w {
                uniq.clear();
                for sy in 0..ss {
                    for sx in 0..ss {
                        let i = (py * ss + sy) * sw + px * ss + sx;
                        let id = ids[i];
                        if id == u32::MAX {
                            continue;
                        }
                        let c = match uniq.iter().find(|u| u.0 == id) {
                            Some(u) => u.1,
                            None => {
                                let t = &self.opaque[id as usize];
                                let c = self
                                    .shade(t, (px * ss + sx) as f32 + 0.5, (sy0 + py * ss + sy) as f32 + 0.5)
                                    .unwrap_or(self.clear);
                                uniq.push((id, c));
                                c
                            }
                        };
                        color[i] = c;
                    }
                }
            }
        }
        // 3. points
        for p in &self.points {
            if p.y + p.half < band_top || p.y - p.half >= band_bot {
                continue;
            }
            let xa = (p.x - p.half).round().max(0.0) as usize;
            let xb = ((p.x + p.half).round() as i64).clamp(0, sw as i64) as usize;
            let ya = (p.y - p.half).round().max(band_top) as usize;
            let yb = ((p.y + p.half).round()).min(band_bot).max(0.0) as usize;
            for y in ya..yb {
                for x in xa..xb {
                    let i = (y - sy0) * sw + x;
                    if p.z < depth[i] {
                        depth[i] = p.z;
                        blend(&mut color[i], p.rgba);
                    }
                }
            }
        }
        // 4. transparent, back to front, one shade per pixel per triangle
        for &ti in &self.bins_transparent[bi] {
            let t = &self.transparent[ti as usize];
            let mat = self.scene.mat(super::scene::MatId(t.mat as usize));
            let (x0, ya, x1, yb) = t.bbox();
            let px0 = ((x0 / ss as f32).floor().max(0.0)) as usize;
            let px1 = ((x1 / ss as f32).floor() as i64).clamp(-1, self.w as i64 - 1);
            let py0 = ((ya.max(band_top) - band_top) / ss as f32).floor().max(0.0) as usize;
            let py1 = (((yb.min(band_bot - 1.0) - band_top) / ss as f32).floor() as i64).clamp(-1, rows_px as i64 - 1);
            if px1 < 0 || py1 < 0 {
                continue;
            }
            let mut mask: Vec<(usize, f32)> = Vec::with_capacity(spp);
            for py in py0..=py1 as usize {
                for px in px0..=px1 as usize {
                    mask.clear();
                    for sy in 0..ss {
                        for sx in 0..ss {
                            let fx = (px * ss + sx) as f32 + 0.5;
                            let fy = (sy0 + py * ss + sy) as f32 + 0.5;
                            let b = t.bary(fx, fy);
                            if b[0] < -EDGE_EPS || b[1] < -EDGE_EPS || b[2] < -EDGE_EPS {
                                continue;
                            }
                            let z = t.depth(b);
                            let i = (py * ss + sy) * sw + px * ss + sx;
                            if mat.depth_test && z >= depth[i] {
                                continue;
                            }
                            mask.push((i, z));
                        }
                    }
                    if mask.is_empty() {
                        continue;
                    }
                    let (i0, _) = mask[0];
                    let (lx, ly) = (i0 % sw, i0 / sw);
                    let Some(c) = self.shade(t, lx as f32 + 0.5, (sy0 + ly) as f32 + 0.5) else { continue };
                    for &(i, z) in &mask {
                        blend(&mut color[i], c);
                        if mat.depth_write {
                            depth[i] = z;
                        }
                    }
                }
            }
        }
        // 5. resolve
        let inv = 1.0 / spp as f32;
        for py in 0..rows_px {
            for px in 0..self.w {
                let mut acc = [0.0f32; 4];
                for sy in 0..ss {
                    let row = (py * ss + sy) * sw + px * ss;
                    for c in &color[row..row + ss] {
                        for k in 0..4 {
                            acc[k] += c[k];
                        }
                    }
                }
                let a = (acc[3] * inv).clamp(0.0, 1.0);
                let o = (py * self.w + px) * 4;
                for k in 0..3 {
                    out[o + k] = ((acc[k] * inv).clamp(0.0, a) * 255.0 + 0.5) as u8;
                }
                out[o + 3] = (a * 255.0 + 0.5) as u8;
            }
        }
    }
}

#[inline]
fn blend(dst: &mut [f32; 4], src: [f32; 4]) {
    let k = 1.0 - src[3];
    for i in 0..4 {
        dst[i] = src[i] + dst[i] * k;
    }
}

#[inline]
fn persp_weights(t: &RTri, b: [f32; 3]) -> [f32; 3] {
    let w = [b[0] * t.iw[0], b[1] * t.iw[1], b[2] * t.iw[2]];
    let s = w[0] + w[1] + w[2];
    if s.abs() < 1e-20 {
        return [1.0 / 3.0; 3];
    }
    [w[0] / s, w[1] / s, w[2] / s]
}

pub(crate) fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    if e1 == e0 {
        return if x < e0 { 0.0 } else { 1.0 };
    }
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn toon_ramp(g: Option<&[f32]>, x: f32) -> f32 {
    match g {
        None => {
            if x < 0.7 { 0.7 } else { 1.0 }
        }
        Some(levels) if !levels.is_empty() => {
            let i = ((x.clamp(0.0, 1.0) * levels.len() as f32) as usize).min(levels.len() - 1);
            levels[i]
        }
        _ => 1.0,
    }
}

/// Karis' analytic environment BRDF approximation: returns (scale on F0, bias).
fn env_brdf(rough: f32, ndv: f32) -> (f32, f32) {
    let c0 = [-1.0, -0.0275, -0.572, 0.022];
    let c1 = [1.0, 0.0425, 1.04, -0.04];
    let r = [rough * c0[0] + c1[0], rough * c0[1] + c1[1], rough * c0[2] + c1[2], rough * c0[3] + c1[3]];
    let a004 = (r[0] * r[0]).min((-9.28 * ndv).exp2()) * r[0] + r[1];
    (-1.04 * a004 + r[2], 1.04 * a004 + r[3])
}

/// three.js tone-mapping operators (`tonemapping_pars_fragment`).
pub fn tone_map(tm: ToneMapping, exposure: f32, c: [f32; 3]) -> [f32; 3] {
    match tm {
        ToneMapping::None => c,
        ToneMapping::Linear => [c[0] * exposure, c[1] * exposure, c[2] * exposure],
        ToneMapping::Reinhard => {
            let f = |v: f32| {
                let v = v * exposure;
                (v / (1.0 + v)).clamp(0.0, 1.0)
            };
            [f(c[0]), f(c[1]), f(c[2])]
        }
        ToneMapping::AcesFilmic => {
            let e = exposure / 0.6;
            let (r, g, b) = (c[0] * e, c[1] * e, c[2] * e);
            let i = [
                0.59719 * r + 0.35458 * g + 0.04823 * b,
                0.07600 * r + 0.90834 * g + 0.01566 * b,
                0.02840 * r + 0.13383 * g + 0.83777 * b,
            ];
            let fit = |v: f32| {
                let a = v * (v + 0.0245786) - 0.000090537;
                let b = v * (0.983729 * v + 0.4329510) + 0.238081;
                a / b
            };
            let f = [fit(i[0]), fit(i[1]), fit(i[2])];
            [
                (1.60475 * f[0] - 0.53108 * f[1] - 0.07367 * f[2]).clamp(0.0, 1.0),
                (-0.10208 * f[0] + 1.10813 * f[1] - 0.00605 * f[2]).clamp(0.0, 1.0),
                (-0.00327 * f[0] - 0.07276 * f[1] + 1.07602 * f[2]).clamp(0.0, 1.0),
            ]
        }
    }
}

/// Iterate sample centres covered by `t` inside sample rows [top, bot).
#[inline]
fn raster_samples(t: &RTri, sw: usize, top: f32, bot: f32, mut f: impl FnMut(usize, usize, f32)) {
    let (x0, y0, x1, y1) = t.bbox();
    let xa = (x0 - 0.5).ceil().max(0.0) as i64;
    let xb = ((x1 - 0.5).floor() as i64).min(sw as i64 - 1);
    let ya = (y0 - 0.5).ceil().max(top) as i64;
    let yb = ((y1 - 0.5).floor()).min(bot - 1.0) as i64;
    if xa > xb || ya > yb {
        return;
    }
    for y in ya..=yb {
        let py = y as f32 + 0.5;
        let px0 = xa as f32 + 0.5;
        let mut b = t.bary(px0, py);
        // narrow the span analytically: b_i(x) = b_i + ea_i * (x - xa) >= 0
        let mut lo = xa as f32;
        let mut hi = xb as f32;
        let mut empty = false;
        for i in 0..3 {
            let a = t.ea[i];
            if a.abs() < 1e-20 {
                if b[i] < 0.0 {
                    empty = true;
                }
            } else {
                let xr = xa as f32 - b[i] / a; // where b_i crosses 0
                if a > 0.0 {
                    lo = lo.max(xr.ceil() - 1.0);
                } else {
                    hi = hi.min(xr.floor() + 1.0);
                }
            }
        }
        if empty || lo > hi {
            continue;
        }
        let (sx, ex) = (lo.max(xa as f32) as i64, hi.min(xb as f32) as i64);
        let d = (sx - xa) as f32;
        for i in 0..3 {
            b[i] += t.ea[i] * d;
        }
        for x in sx..=ex {
            if b[0] >= -EDGE_EPS && b[1] >= -EDGE_EPS && b[2] >= -EDGE_EPS {
                f(x as usize, y as usize, t.depth(b));
            }
            b[0] += t.ea[0];
            b[1] += t.ea[1];
            b[2] += t.ea[2];
        }
    }
}

// ----------------------------------------------------------------- vertex stage

type CV = [f32; 4 + NA]; // clip xyzw + attributes

fn clip_poly(poly: &mut Vec<CV>, tmp: &mut Vec<CV>, plane: impl Fn(&CV) -> f32) {
    tmp.clear();
    let n = poly.len();
    for i in 0..n {
        let a = &poly[i];
        let b = &poly[(i + 1) % n];
        let (da, db) = (plane(a), plane(b));
        if da >= 0.0 {
            tmp.push(*a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            let mut v = [0.0; 4 + NA];
            for k in 0..4 + NA {
                v[k] = a[k] + (b[k] - a[k]) * t;
            }
            tmp.push(v);
        }
    }
    std::mem::swap(poly, tmp);
}

fn emit_mesh(it: &MeshItem, mat: &Material, vp: &Mat4, sw: f32, sh: f32, snap: f32, out: &mut Vec<RTri>) {
    let g = it.mesh;
    let world = it.world;
    let nm = world.normal_matrix();
    let mirrored = world.determinant() < 0.0;
    let mvp = *vp * world;
    let verts: Vec<CV> = (0..g.positions.len())
        .map(|i| {
            let p = g.positions[i];
            let c = mvp.transform_vec4([p.x, p.y, p.z, 1.0]);
            let wp = world.transform_affine(p);
            let n = nm.transform_dir(g.normals.get(i).copied().unwrap_or(Vec3::Y));
            let uv = g.uvs.get(i).copied().unwrap_or([0.0, 0.0]);
            [c[0], c[1], c[2], c[3], wp.x, wp.y, wp.z, n.x, n.y, n.z, uv[0], uv[1], p.x, p.y, p.z]
        })
        .collect();
    let guard = 8.0f32;
    let mut poly: Vec<CV> = Vec::with_capacity(8);
    let mut tmp: Vec<CV> = Vec::with_capacity(8);
    for tri in g.indices.chunks_exact(3) {
        let v = [&verts[tri[0] as usize], &verts[tri[1] as usize], &verts[tri[2] as usize]];
        // trivial reject against frustum planes
        let out_all = |f: &dyn Fn(&CV) -> bool| v.iter().all(|c| f(c));
        if out_all(&|c| c[0] > c[3]) || out_all(&|c| c[0] < -c[3]) || out_all(&|c| c[1] > c[3]) || out_all(&|c| c[1] < -c[3]) || out_all(&|c| c[2] < -c[3]) || out_all(&|c| c[2] > c[3]) {
            continue;
        }
        let wa = vec3(v[0][4], v[0][5], v[0][6]);
        let wb = vec3(v[1][4], v[1][5], v[1][6]);
        let wc = vec3(v[2][4], v[2][5], v[2][6]);
        let face_n = (wb - wa).cross(wc - wa).normalize();
        poly.clear();
        poly.extend(v.iter().map(|c| **c));
        let needs_clip = v.iter().any(|c| c[2] < -c[3] || c[0].abs() > guard * c[3] || c[1].abs() > guard * c[3]);
        if needs_clip {
            clip_poly(&mut poly, &mut tmp, |c| c[2] + c[3]);
            clip_poly(&mut poly, &mut tmp, |c| guard * c[3] - c[0]);
            clip_poly(&mut poly, &mut tmp, |c| guard * c[3] + c[0]);
            clip_poly(&mut poly, &mut tmp, |c| guard * c[3] - c[1]);
            clip_poly(&mut poly, &mut tmp, |c| guard * c[3] + c[1]);
            if poly.len() < 3 {
                continue;
            }
        }
        // to screen
        let scr: Vec<(f32, f32, f32, f32)> = poly
            .iter()
            .map(|c| {
                let iw = 1.0 / c[3];
                let (x, y) = ((c[0] * iw * 0.5 + 0.5) * sw, (1.0 - (c[1] * iw * 0.5 + 0.5)) * sh);
                let (x, y) = if snap > 0.0 { ((x / snap).round() * snap, (y / snap).round() * snap) } else { (x, y) };
                (x, y, c[2] * iw, iw)
            })
            .collect();
        // facing (from the first fan triangle; the clipped polygon is planar/convex)
        let mut area = 0.0;
        for i in 0..scr.len() {
            let (a, b) = (scr[i], scr[(i + 1) % scr.len()]);
            area += a.0 * b.1 - b.0 * a.1;
        }
        // screen y is down, so CCW in NDC => negative area here
        let front = (area < 0.0) != mirrored;
        match mat.side {
            Side::Front if !front => continue,
            Side::Back if front => continue,
            _ => {}
        }
        for k in 1..poly.len() - 1 {
            let ids = [0, k, k + 1];
            let mut t = RTri {
                x: [0.0; 3],
                y: [0.0; 3],
                z: [0.0; 3],
                iw: [0.0; 3],
                attr: [[0.0; NA]; 3],
                ea: [0.0; 3],
                eb: [0.0; 3],
                ec: [0.0; 3],
                mat: it.mat,
                receive_shadow: it.receive,
                back: !front,
                face_n,
            };
            for (j, &pi) in ids.iter().enumerate() {
                let s = scr[pi];
                t.x[j] = s.0;
                t.y[j] = s.1;
                // depth key = -1/w (w-buffer: far better precision than NDC z)
                t.z[j] = -s.3;
                t.iw[j] = s.3;
                t.attr[j].copy_from_slice(&poly[pi][4..]);
            }
            if t.setup() {
                out.push(t);
            }
        }
    }
}

fn build_shadow_map(scene: &Scene, meshes: &[MeshItem], lvp: Mat4, sh: &super::scene::Shadow, _ty: ShadowType) -> ShadowMap {
    let size = sh.map_size.clamp(16, 8192) as usize;
    let s = size as f32;
    // collect light-space triangles (x, y in map texels, z in 0..1)
    let mut tris: Vec<RTri> = Vec::new();
    for it in meshes.iter().filter(|m| m.cast) {
        let mat = scene.mat(super::scene::MatId(it.mat as usize));
        if mat.transparent && mat.opacity < 0.5 {
            continue;
        }
        let m = lvp * it.world;
        let mirrored = it.world.determinant() < 0.0;
        let pts: Vec<Vec3> = it.mesh.positions.iter().map(|p| m.transform_point(*p)).collect();
        for tri in it.mesh.indices.chunks_exact(3) {
            let p = [pts[tri[0] as usize], pts[tri[1] as usize], pts[tri[2] as usize]];
            if p.iter().all(|q| q.x > 1.0) || p.iter().all(|q| q.x < -1.0) || p.iter().all(|q| q.y > 1.0) || p.iter().all(|q| q.y < -1.0) {
                continue;
            }
            let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
            let front = (area > 0.0) != mirrored;
            // three renders the opposite side into the shadow map (shadowSide)
            match mat.side {
                Side::Front if front => continue,
                Side::Back if !front => continue,
                _ => {}
            }
            let mut t = RTri {
                x: [0.0; 3],
                y: [0.0; 3],
                z: [0.0; 3],
                iw: [1.0; 3],
                attr: [[0.0; NA]; 3],
                ea: [0.0; 3],
                eb: [0.0; 3],
                ec: [0.0; 3],
                mat: 0,
                receive_shadow: false,
                back: false,
                face_n: Vec3::ZERO,
            };
            for j in 0..3 {
                t.x[j] = (p[j].x * 0.5 + 0.5) * s;
                t.y[j] = (p[j].y * 0.5 + 0.5) * s;
                t.z[j] = p[j].z;
            }
            if t.setup() {
                tris.push(t);
            }
        }
    }
    let band = 64usize;
    let nb = size.div_ceil(band);
    let mut bins: Vec<Vec<u32>> = vec![Vec::new(); nb];
    for (i, t) in tris.iter().enumerate() {
        let (_, y0, _, y1) = t.bbox();
        if y1 < 0.0 || y0 >= s {
            continue;
        }
        let b0 = (y0.max(0.0) as usize / band).min(nb - 1);
        let b1 = (y1.min(s - 1.0).max(0.0) as usize / band).min(nb - 1);
        for b in bins.iter_mut().take(b1 + 1).skip(b0) {
            b.push(i as u32);
        }
    }
    let mut depth = vec![1.0f32; size * size];
    depth.par_chunks_mut(size * band).enumerate().for_each(|(bi, chunk)| {
        let top = (bi * band) as f32;
        let rows = chunk.len() / size;
        for &ti in &bins[bi] {
            raster_samples(&tris[ti as usize], size, top, top + rows as f32, |x, y, z| {
                let i = (y - bi * band) * size + x;
                let d = z * 0.5 + 0.5;
                if (0.0..=1.0).contains(&d) && d < chunk[i] {
                    chunk[i] = d;
                }
            });
        }
    });
    ShadowMap { vp: lvp, size, depth, bias: sh.bias, normal_bias: sh.normal_bias, radius: sh.radius }
}

#[cfg(test)]
mod tests {
    use super::super::geometry::Geometry;
    use super::super::material::Material;
    use super::*;
    use std::sync::Arc;

    #[test]
    fn renders_a_box_in_the_middle() {
        let mut scene = Scene::new();
        let m = scene.material(Material::basic(0xff0000));
        let root = scene.root();
        scene.mesh(root, Arc::new(Geometry::cube(1.0, 1.0, 1.0)), m);
        let mut cam = PerspectiveCamera::new(50.0, 1.0, 0.1, 100.0);
        cam.position = vec3(0.0, 0.0, 5.0);
        let r = Renderer::new(64, 64);
        let p = r.render(&scene, &cam);
        let c = p.pixel(32, 32).unwrap();
        assert_eq!((c.red(), c.green(), c.blue(), c.alpha()), (255, 0, 0, 255));
        let corner = p.pixel(1, 1).unwrap();
        assert_eq!(corner.alpha(), 0);
    }

    #[test]
    fn backface_culled_and_double_sided() {
        let mut scene = Scene::new();
        let root = scene.root();
        let m = scene.material(Material::basic(0x00ff00));
        let plane = scene.mesh(root, Arc::new(Geometry::plane(2.0, 2.0, 1, 1)), m);
        scene[plane].rotation.y = PI; // facing away from the camera
        let mut cam = PerspectiveCamera::new(50.0, 1.0, 0.1, 100.0);
        cam.position = vec3(0.0, 0.0, 4.0);
        let r = Renderer::new(32, 32);
        assert_eq!(r.render(&scene, &cam).pixel(16, 16).unwrap().alpha(), 0);
        scene.mat_mut(m).side = Side::Double;
        assert_eq!(r.render(&scene, &cam).pixel(16, 16).unwrap().alpha(), 255);
    }

    #[test]
    fn near_plane_clipping_keeps_visible_part() {
        // A ground plane that passes behind the camera must still cover the bottom half.
        let mut scene = Scene::new();
        let root = scene.root();
        let m = scene.material(Material::basic(0xffffff));
        let g = scene.mesh(root, Arc::new(Geometry::plane(100.0, 100.0, 1, 1)), m);
        scene[g].rotation.x = -PI / 2.0;
        let mut cam = PerspectiveCamera::new(60.0, 1.0, 0.1, 100.0);
        cam.position = vec3(0.0, 1.0, 0.0);
        cam.look_at(vec3(0.0, 1.0, -1.0));
        let p = Renderer::new(32, 32).render(&scene, &cam);
        assert_eq!(p.pixel(16, 30).unwrap().alpha(), 255);
        assert_eq!(p.pixel(16, 2).unwrap().alpha(), 0);
    }

    #[test]
    fn aces_matches_three_reference() {
        // three.js ACESFilmicToneMapping(1.0) of linear 0.18 grey ~= 0.2 (approx.)
        let v = tone_map(ToneMapping::AcesFilmic, 1.0, [0.18, 0.18, 0.18]);
        assert!(v[0] > 0.15 && v[0] < 0.3, "{v:?}");
        let w = tone_map(ToneMapping::AcesFilmic, 1.0, [100.0, 100.0, 100.0]);
        assert!(w[0] > 0.99);
    }
}
