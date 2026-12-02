//! Geometry builders that reproduce three.js r170 vertex order, normals, UVs and
//! default parameters (`BoxGeometry`, `SphereGeometry`, ...), plus `Shape` /
//! `ShapeGeometry` / `ExtrudeGeometry` (no bevel) and the `RoundedBoxGeometry` addon.

use super::math::{vec3, Mat4, Vec3};
use std::f32::consts::{PI, TAU};

/// Indexed triangle mesh (`BufferGeometry` with position / normal / uv + index).
/// Non-indexed three geometries are stored with a trivial 0..n index.
#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<[f32; 2]>,
    /// Triangles, counter-clockwise = front face.
    pub indices: Vec<u32>,
}

impl Geometry {
    /// Custom `BufferGeometry` from positions + optional index (normals computed, UVs zero).
    pub fn from_triangles(positions: Vec<Vec3>, indices: Option<Vec<u32>>) -> Geometry {
        let n = positions.len();
        let indices = indices.unwrap_or_else(|| (0..n as u32).collect());
        let mut g = Geometry { positions, normals: vec![Vec3::ZERO; n], uvs: vec![[0.0, 0.0]; n], indices };
        g.compute_vertex_normals();
        g
    }
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
    fn push(&mut self, p: Vec3, n: Vec3, uv: [f32; 2]) -> u32 {
        self.positions.push(p);
        self.normals.push(n);
        self.uvs.push(uv);
        (self.positions.len() - 1) as u32
    }
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend_from_slice(&[a, b, c]);
    }

    /// `geometry.computeVertexNormals()` (area weighted; shared vertices give smooth normals,
    /// non-indexed geometry gives flat normals).
    pub fn compute_vertex_normals(&mut self) {
        let mut acc = vec![Vec3::ZERO; self.positions.len()];
        for t in self.indices.chunks_exact(3) {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let n = (self.positions[c] - self.positions[b]).cross(self.positions[a] - self.positions[b]);
            acc[a] += n;
            acc[b] += n;
            acc[c] += n;
        }
        self.normals = acc.into_iter().map(|n| n.normalize()).collect();
    }
    /// `geometry.toNonIndexed()`
    pub fn to_non_indexed(&self) -> Geometry {
        let mut g = Geometry::default();
        for &i in &self.indices {
            let i = i as usize;
            g.push(self.positions[i], self.normals[i], self.uvs[i]);
        }
        g.indices = (0..g.positions.len() as u32).collect();
        g
    }
    /// `geometry.applyMatrix4(m)` (normals use the normal matrix).
    pub fn apply_matrix(&mut self, m: &Mat4) {
        let nm = m.normal_matrix();
        for p in &mut self.positions {
            *p = m.transform_point(*p);
        }
        for n in &mut self.normals {
            *n = nm.transform_dir(*n).normalize();
        }
        if m.determinant() < 0.0 {
            for t in self.indices.chunks_exact_mut(3) {
                t.swap(1, 2);
            }
        }
    }
    /// `geometry.translate(x, y, z)`
    pub fn translate(mut self, x: f32, y: f32, z: f32) -> Self {
        self.apply_matrix(&Mat4::translation(vec3(x, y, z)));
        self
    }
    /// `geometry.rotateX(a)`
    pub fn rotate_x(mut self, a: f32) -> Self {
        self.apply_matrix(&Mat4::rotation_x(a));
        self
    }
    /// `geometry.rotateY(a)`
    pub fn rotate_y(mut self, a: f32) -> Self {
        self.apply_matrix(&Mat4::rotation_y(a));
        self
    }
    /// `geometry.rotateZ(a)`
    pub fn rotate_z(mut self, a: f32) -> Self {
        self.apply_matrix(&Mat4::rotation_z(a));
        self
    }
    /// `geometry.scale(x, y, z)`
    pub fn scale(mut self, x: f32, y: f32, z: f32) -> Self {
        self.apply_matrix(&Mat4::scaling(vec3(x, y, z)));
        self
    }
    /// `BufferGeometryUtils.mergeGeometries([a, b, ...])`
    pub fn merge(parts: &[Geometry]) -> Geometry {
        let mut g = Geometry::default();
        for p in parts {
            let base = g.positions.len() as u32;
            g.positions.extend_from_slice(&p.positions);
            g.normals.extend_from_slice(&p.normals);
            g.uvs.extend_from_slice(&p.uvs);
            g.indices.extend(p.indices.iter().map(|i| i + base));
        }
        g
    }
    /// Axis-aligned bounds (`geometry.computeBoundingBox()`): (min, max).
    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for p in &self.positions {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        (lo, hi)
    }

    // ------------------------------------------------------------------ builders

    /// `new BoxGeometry(width = 1, height = 1, depth = 1, widthSegments = 1, heightSegments = 1, depthSegments = 1)`
    pub fn box_geometry(width: f32, height: f32, depth: f32, ws: u32, hs: u32, ds: u32) -> Geometry {
        let mut g = Geometry::default();
        let (ws, hs, ds) = (ws.max(1), hs.max(1), ds.max(1));
        // (u, v, w) axis indices, udir, vdir, width, height, depth, gridX, gridY
        g.box_plane(2, 1, 0, -1.0, -1.0, depth, height, width, ds, hs);
        g.box_plane(2, 1, 0, 1.0, -1.0, depth, height, -width, ds, hs);
        g.box_plane(0, 2, 1, 1.0, 1.0, width, depth, height, ws, ds);
        g.box_plane(0, 2, 1, 1.0, -1.0, width, depth, -height, ws, ds);
        g.box_plane(0, 1, 2, 1.0, -1.0, width, height, depth, ws, hs);
        g.box_plane(0, 1, 2, -1.0, -1.0, width, height, -depth, ws, hs);
        g
    }
    #[allow(clippy::too_many_arguments)]
    fn box_plane(&mut self, u: usize, v: usize, w: usize, udir: f32, vdir: f32, width: f32, height: f32, depth: f32, gx: u32, gy: u32) {
        let (sw, sh) = (width / gx as f32, height / gy as f32);
        let (wh, hh, dh) = (width / 2.0, height / 2.0, depth / 2.0);
        let base = self.positions.len() as u32;
        for iy in 0..=gy {
            let y = iy as f32 * sh - hh;
            for ix in 0..=gx {
                let x = ix as f32 * sw - wh;
                let mut p = [0.0f32; 3];
                p[u] = x * udir;
                p[v] = y * vdir;
                p[w] = dh;
                let mut n = [0.0f32; 3];
                n[w] = if depth > 0.0 { 1.0 } else { -1.0 };
                self.push(vec3(p[0], p[1], p[2]), vec3(n[0], n[1], n[2]), [ix as f32 / gx as f32, 1.0 - iy as f32 / gy as f32]);
            }
        }
        let gx1 = gx + 1;
        for iy in 0..gy {
            for ix in 0..gx {
                let a = base + ix + gx1 * iy;
                let b = base + ix + gx1 * (iy + 1);
                let c = base + ix + 1 + gx1 * (iy + 1);
                let d = base + ix + 1 + gx1 * iy;
                self.tri(a, b, d);
                self.tri(b, c, d);
            }
        }
    }
    /// `new BoxGeometry(w, h, d)`
    pub fn cube(w: f32, h: f32, d: f32) -> Geometry {
        Geometry::box_geometry(w, h, d, 1, 1, 1)
    }

    /// `new PlaneGeometry(width = 1, height = 1, widthSegments = 1, heightSegments = 1)` (in XY, facing +Z)
    pub fn plane(width: f32, height: f32, ws: u32, hs: u32) -> Geometry {
        let mut g = Geometry::default();
        let (gx, gy) = (ws.max(1), hs.max(1));
        let (sw, sh) = (width / gx as f32, height / gy as f32);
        for iy in 0..=gy {
            let y = iy as f32 * sh - height / 2.0;
            for ix in 0..=gx {
                let x = ix as f32 * sw - width / 2.0;
                g.push(vec3(x, -y, 0.0), Vec3::Z, [ix as f32 / gx as f32, 1.0 - iy as f32 / gy as f32]);
            }
        }
        let gx1 = gx + 1;
        for iy in 0..gy {
            for ix in 0..gx {
                let a = ix + gx1 * iy;
                let b = ix + gx1 * (iy + 1);
                let c = ix + 1 + gx1 * (iy + 1);
                let d = ix + 1 + gx1 * iy;
                g.tri(a, b, d);
                g.tri(b, c, d);
            }
        }
        g
    }

    /// `new SphereGeometry(radius = 1, widthSegments = 32, heightSegments = 16, phiStart = 0, phiLength = 2π, thetaStart = 0, thetaLength = π)`
    pub fn sphere_full(radius: f32, ws: u32, hs: u32, phi_start: f32, phi_len: f32, theta_start: f32, theta_len: f32) -> Geometry {
        let ws = ws.max(3);
        let hs = hs.max(2);
        let theta_end = (theta_start + theta_len).min(PI);
        let mut g = Geometry::default();
        let mut grid = Vec::with_capacity(hs as usize + 1);
        for iy in 0..=hs {
            let v = iy as f32 / hs as f32;
            let u_off = if iy == 0 && theta_start == 0.0 {
                0.5 / ws as f32
            } else if iy == hs && theta_end == PI {
                -0.5 / ws as f32
            } else {
                0.0
            };
            let mut row = Vec::with_capacity(ws as usize + 1);
            for ix in 0..=ws {
                let u = ix as f32 / ws as f32;
                let (sp, cp) = (phi_start + u * phi_len).sin_cos();
                let (st, ct) = (theta_start + v * theta_len).sin_cos();
                let p = vec3(-radius * cp * st, radius * ct, radius * sp * st);
                row.push(g.push(p, p.normalize(), [u + u_off, 1.0 - v]));
            }
            grid.push(row);
        }
        for iy in 0..hs as usize {
            for ix in 0..ws as usize {
                let a = grid[iy][ix + 1];
                let b = grid[iy][ix];
                let c = grid[iy + 1][ix];
                let d = grid[iy + 1][ix + 1];
                if iy != 0 || theta_start > 0.0 {
                    g.tri(a, b, d);
                }
                if iy != hs as usize - 1 || theta_end < PI {
                    g.tri(b, c, d);
                }
            }
        }
        g
    }
    /// `new SphereGeometry(radius, widthSegments, heightSegments)`
    pub fn sphere(radius: f32, ws: u32, hs: u32) -> Geometry {
        Geometry::sphere_full(radius, ws, hs, 0.0, TAU, 0.0, PI)
    }

    /// `new CylinderGeometry(radiusTop = 1, radiusBottom = 1, height = 1, radialSegments = 32, heightSegments = 1, openEnded = false, thetaStart = 0, thetaLength = 2π)`
    #[allow(clippy::too_many_arguments)]
    pub fn cylinder_full(r_top: f32, r_bot: f32, height: f32, rs: u32, hs: u32, open: bool, theta_start: f32, theta_len: f32) -> Geometry {
        let (rs, hs) = (rs.max(3), hs.max(1));
        let mut g = Geometry::default();
        let half = height / 2.0;
        let slope = (r_bot - r_top) / height;
        let mut idx = Vec::new();
        for y in 0..=hs {
            let v = y as f32 / hs as f32;
            let radius = v * (r_bot - r_top) + r_top;
            let mut row = Vec::new();
            for x in 0..=rs {
                let u = x as f32 / rs as f32;
                let (s, c) = (u * theta_len + theta_start).sin_cos();
                row.push(g.push(vec3(radius * s, -v * height + half, radius * c), vec3(s, slope, c).normalize(), [u, 1.0 - v]));
            }
            idx.push(row);
        }
        for x in 0..rs as usize {
            for y in 0..hs as usize {
                let a = idx[y][x];
                let b = idx[y + 1][x];
                let c = idx[y + 1][x + 1];
                let d = idx[y][x + 1];
                if r_top > 0.0 || y != 0 {
                    g.tri(a, b, d);
                }
                if r_bot > 0.0 || y != hs as usize - 1 {
                    g.tri(b, c, d);
                }
            }
        }
        if !open {
            for top in [true, false] {
                let radius = if top { r_top } else { r_bot };
                if radius <= 0.0 {
                    continue;
                }
                let sign = if top { 1.0 } else { -1.0 };
                let n = vec3(0.0, sign, 0.0);
                let cs = g.positions.len() as u32;
                for _ in 1..=rs {
                    g.push(vec3(0.0, half * sign, 0.0), n, [0.5, 0.5]);
                }
                let ce = g.positions.len() as u32;
                for x in 0..=rs {
                    let u = x as f32 / rs as f32;
                    let (s, c) = (u * theta_len + theta_start).sin_cos();
                    g.push(vec3(radius * s, half * sign, radius * c), n, [c * 0.5 + 0.5, s * 0.5 * sign + 0.5]);
                }
                for x in 0..rs {
                    let (c, i) = (cs + x, ce + x);
                    if top {
                        g.tri(i, i + 1, c);
                    } else {
                        g.tri(i + 1, i, c);
                    }
                }
            }
        }
        g
    }
    /// `new CylinderGeometry(radiusTop, radiusBottom, height, radialSegments)`
    pub fn cylinder(r_top: f32, r_bot: f32, height: f32, rs: u32) -> Geometry {
        Geometry::cylinder_full(r_top, r_bot, height, rs, 1, false, 0.0, TAU)
    }
    /// `new ConeGeometry(radius = 1, height = 1, radialSegments = 32)`
    pub fn cone(radius: f32, height: f32, rs: u32) -> Geometry {
        Geometry::cylinder_full(0.0, radius, height, rs, 1, false, 0.0, TAU)
    }

    /// `new CircleGeometry(radius = 1, segments = 32, thetaStart = 0, thetaLength = 2π)` (XY, facing +Z)
    pub fn circle_full(radius: f32, segments: u32, theta_start: f32, theta_len: f32) -> Geometry {
        let segments = segments.max(3);
        let mut g = Geometry::default();
        g.push(Vec3::ZERO, Vec3::Z, [0.5, 0.5]);
        for s in 0..=segments {
            let a = theta_start + s as f32 / segments as f32 * theta_len;
            let (x, y) = (radius * a.cos(), radius * a.sin());
            g.push(vec3(x, y, 0.0), Vec3::Z, [(x / radius + 1.0) / 2.0, (y / radius + 1.0) / 2.0]);
        }
        for i in 1..=segments {
            g.tri(i, i + 1, 0);
        }
        g
    }
    pub fn circle(radius: f32, segments: u32) -> Geometry {
        Geometry::circle_full(radius, segments, 0.0, TAU)
    }

    /// `new RingGeometry(innerRadius = 0.5, outerRadius = 1, thetaSegments = 32, phiSegments = 1, thetaStart = 0, thetaLength = 2π)`
    pub fn ring_full(inner: f32, outer: f32, theta_seg: u32, phi_seg: u32, theta_start: f32, theta_len: f32) -> Geometry {
        let (ts, ps) = (theta_seg.max(3), phi_seg.max(1));
        let mut g = Geometry::default();
        let mut radius = inner;
        let step = (outer - inner) / ps as f32;
        for _ in 0..=ps {
            for i in 0..=ts {
                let a = theta_start + i as f32 / ts as f32 * theta_len;
                let (x, y) = (radius * a.cos(), radius * a.sin());
                g.push(vec3(x, y, 0.0), Vec3::Z, [(x / outer + 1.0) / 2.0, (y / outer + 1.0) / 2.0]);
            }
            radius += step;
        }
        for j in 0..ps {
            let level = j * (ts + 1);
            for i in 0..ts {
                let s = i + level;
                let (a, b, c, d) = (s, s + ts + 1, s + ts + 2, s + 1);
                g.tri(a, b, d);
                g.tri(b, c, d);
            }
        }
        g
    }
    pub fn ring(inner: f32, outer: f32, theta_seg: u32) -> Geometry {
        Geometry::ring_full(inner, outer, theta_seg, 1, 0.0, TAU)
    }

    /// `new TorusGeometry(radius = 1, tube = 0.4, radialSegments = 12, tubularSegments = 48, arc = 2π)`
    pub fn torus(radius: f32, tube: f32, radial: u32, tubular: u32, arc: f32) -> Geometry {
        let mut g = Geometry::default();
        for j in 0..=radial {
            for i in 0..=tubular {
                let u = i as f32 / tubular as f32 * arc;
                let v = j as f32 / radial as f32 * TAU;
                let p = vec3((radius + tube * v.cos()) * u.cos(), (radius + tube * v.cos()) * u.sin(), tube * v.sin());
                let c = vec3(radius * u.cos(), radius * u.sin(), 0.0);
                g.push(p, (p - c).normalize(), [i as f32 / tubular as f32, j as f32 / radial as f32]);
            }
        }
        for j in 1..=radial {
            for i in 1..=tubular {
                let a = (tubular + 1) * j + i - 1;
                let b = (tubular + 1) * (j - 1) + i - 1;
                let c = (tubular + 1) * (j - 1) + i;
                let d = (tubular + 1) * j + i;
                g.tri(a, b, d);
                g.tri(b, c, d);
            }
        }
        g
    }

    /// `new PolyhedronGeometry(vertices, indices, radius, detail)`
    pub fn polyhedron(verts: &[f32], idx: &[u32], radius: f32, detail: u32) -> Geometry {
        let v = |i: u32| vec3(verts[i as usize * 3], verts[i as usize * 3 + 1], verts[i as usize * 3 + 2]);
        let mut pts: Vec<Vec3> = Vec::new();
        let cols = detail + 1;
        for f in idx.chunks_exact(3) {
            let (a, b, c) = (v(f[0]), v(f[1]), v(f[2]));
            let mut grid: Vec<Vec<Vec3>> = Vec::new();
            for i in 0..=cols {
                let aj = a.lerp(c, i as f32 / cols as f32);
                let bj = b.lerp(c, i as f32 / cols as f32);
                let rows = cols - i;
                let mut row = Vec::new();
                for j in 0..=rows {
                    if j == 0 && i == cols {
                        row.push(aj);
                    } else {
                        row.push(aj.lerp(bj, j as f32 / rows as f32));
                    }
                }
                grid.push(row);
            }
            for i in 0..cols as usize {
                for j in 0..(2 * (cols as usize - i) - 1) {
                    let k = j / 2;
                    if j % 2 == 0 {
                        pts.extend_from_slice(&[grid[i][k + 1], grid[i + 1][k], grid[i][k]]);
                    } else {
                        pts.extend_from_slice(&[grid[i][k + 1], grid[i + 1][k + 1], grid[i + 1][k]]);
                    }
                }
            }
        }
        let mut g = Geometry::default();
        for p in pts {
            let n = p.normalize();
            let azimuth = n.z.atan2(-n.x);
            let incl = (-n.y).atan2((n.x * n.x + n.z * n.z).sqrt());
            g.push(n * radius, n, [azimuth / TAU + 0.5, incl / PI + 0.5]);
        }
        g.indices = (0..g.positions.len() as u32).collect();
        if detail == 0 {
            g.compute_vertex_normals(); // flat, like three
        }
        g
    }
    /// `new IcosahedronGeometry(radius = 1, detail = 0)`
    pub fn icosahedron(radius: f32, detail: u32) -> Geometry {
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        #[rustfmt::skip]
        let v = [-1.0, t, 0.0, 1.0, t, 0.0, -1.0, -t, 0.0, 1.0, -t, 0.0, 0.0, -1.0, t, 0.0, 1.0, t, 0.0, -1.0, -t, 0.0, 1.0, -t, t, 0.0, -1.0, t, 0.0, 1.0, -t, 0.0, -1.0, -t, 0.0, 1.0];
        #[rustfmt::skip]
        let i = [0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1];
        Geometry::polyhedron(&v, &i, radius, detail)
    }
    /// `new OctahedronGeometry(radius = 1, detail = 0)`
    pub fn octahedron(radius: f32, detail: u32) -> Geometry {
        let v = [1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0];
        let i = [0, 2, 4, 0, 4, 3, 0, 3, 5, 0, 5, 2, 1, 2, 5, 1, 5, 3, 1, 3, 4, 1, 4, 2];
        Geometry::polyhedron(&v, &i, radius, detail)
    }
    /// `new TetrahedronGeometry(radius = 1, detail = 0)`
    pub fn tetrahedron(radius: f32, detail: u32) -> Geometry {
        let v = [1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0];
        let i = [2, 1, 0, 0, 3, 2, 1, 3, 0, 2, 3, 1];
        Geometry::polyhedron(&v, &i, radius, detail)
    }
    /// `new DodecahedronGeometry(radius = 1, detail = 0)`
    pub fn dodecahedron(radius: f32, detail: u32) -> Geometry {
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        let r = 1.0 / t;
        #[rustfmt::skip]
        let v = [
            -1.0, -1.0, -1.0, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0,
            1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0,
            0.0, -r, -t, 0.0, -r, t, 0.0, r, -t, 0.0, r, t,
            -r, -t, 0.0, -r, t, 0.0, r, -t, 0.0, r, t, 0.0,
            -t, 0.0, -r, t, 0.0, -r, -t, 0.0, r, t, 0.0, r,
        ];
        #[rustfmt::skip]
        let i = [
            3, 11, 7, 3, 7, 15, 3, 15, 13, 7, 19, 17, 7, 17, 6, 7, 6, 15, 17, 4, 8, 17, 8, 10, 17, 10, 6,
            8, 0, 16, 8, 16, 2, 8, 2, 10, 0, 12, 1, 0, 1, 18, 0, 18, 16, 6, 10, 2, 6, 2, 13, 6, 13, 15,
            2, 16, 18, 2, 18, 3, 2, 3, 13, 18, 1, 9, 18, 9, 11, 18, 11, 3, 4, 14, 12, 4, 12, 0, 4, 0, 8,
            11, 9, 5, 11, 5, 19, 11, 19, 7, 19, 5, 14, 19, 14, 4, 19, 4, 17, 1, 12, 14, 1, 14, 5, 1, 5, 9,
        ];
        Geometry::polyhedron(&v, &i, radius, detail)
    }

    /// `new LatheGeometry(points, segments = 12, phiStart = 0, phiLength = 2π)`; points are (x, y).
    pub fn lathe(points: &[[f32; 2]], segments: u32, phi_start: f32, phi_len: f32) -> Geometry {
        let n = points.len();
        let mut g = Geometry::default();
        if n < 2 {
            return g;
        }
        let mut init = Vec::with_capacity(n);
        let mut prev = Vec3::ZERO;
        for j in 0..n {
            if j == n - 1 {
                init.push(prev.normalize());
            } else {
                let dx = points[j + 1][0] - points[j][0];
                let dy = points[j + 1][1] - points[j][1];
                let cur = vec3(dy, -dx, 0.0);
                if j == 0 {
                    init.push(cur.normalize());
                } else {
                    init.push((cur + prev).normalize());
                }
                prev = cur;
            }
        }
        for i in 0..=segments {
            let phi = phi_start + i as f32 / segments as f32 * phi_len;
            let (s, c) = phi.sin_cos();
            for (j, p) in points.iter().enumerate() {
                let nn = init[j];
                g.push(vec3(p[0] * s, p[1], p[0] * c), vec3(nn.x * s, nn.y, nn.x * c), [i as f32 / segments as f32, j as f32 / (n - 1) as f32]);
            }
        }
        let n = n as u32;
        for i in 0..segments {
            for j in 0..n - 1 {
                let base = j + i * n;
                let (a, b, c, d) = (base, base + n, base + n + 1, base + 1);
                g.tri(a, b, d);
                g.tri(c, d, b);
            }
        }
        g
    }

    /// `new CapsuleGeometry(radius = 1, length = 1, capSegments = 4, radialSegments = 8)` (r170 signature)
    pub fn capsule(radius: f32, length: f32, cap_segments: u32, radial_segments: u32) -> Geometry {
        let res = (cap_segments.max(1) * 2) as usize;
        let mut pts = Vec::new();
        for k in 0..=res {
            let a = 1.5 * PI + k as f32 / res as f32 * 0.5 * PI;
            pts.push([radius * a.cos(), -length / 2.0 + radius * a.sin()]);
        }
        for k in 0..=res {
            let a = k as f32 / res as f32 * 0.5 * PI;
            pts.push([radius * a.cos(), length / 2.0 + radius * a.sin()]);
        }
        Geometry::lathe(&pts, radial_segments.max(1), 0.0, TAU)
    }

    /// `new RoundedBoxGeometry(width = 1, height = 1, depth = 1, segments = 2, radius = 0.1)` (three/addons)
    pub fn rounded_box(width: f32, height: f32, depth: f32, segments: u32, radius: f32) -> Geometry {
        let seg = segments * 2 + 1;
        let radius = radius.min(width / 2.0).min(height / 2.0).min(depth / 2.0);
        let mut g = Geometry::box_geometry(1.0, 1.0, 1.0, seg, seg, seg);
        if seg == 1 {
            return Geometry::cube(width, height, depth);
        }
        g = g.to_non_indexed();
        let half_seg = 0.5 / seg as f32;
        let bx = vec3(width / 2.0 - radius, height / 2.0 - radius, depth / 2.0 - radius);
        let sign = |v: f32| if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 };
        for i in 0..g.positions.len() {
            let p = g.positions[i];
            let n = vec3(p.x - sign(p.x) * half_seg, p.y - sign(p.y) * half_seg, p.z - sign(p.z) * half_seg).normalize();
            g.positions[i] = vec3(bx.x * sign(p.x) + n.x * radius, bx.y * sign(p.y) + n.y * radius, bx.z * sign(p.z) + n.z * radius);
            g.normals[i] = n;
        }
        g
    }

    /// `new ShapeGeometry(shape, curveSegments = 12)` (XY plane, facing +Z, uv = (x, y))
    pub fn shape(shape: &Shape, curve_segments: u32) -> Geometry {
        let pts = shape.ccw_points(curve_segments);
        let mut g = Geometry::default();
        for p in &pts {
            g.push(vec3(p[0], p[1], 0.0), Vec3::Z, *p);
        }
        for t in earcut(&pts) {
            g.tri(t[0], t[1], t[2]);
        }
        g
    }

    /// `new ExtrudeGeometry(shape, { depth, bevelEnabled: false, curveSegments })`.
    /// Caps at z = 0 (facing -Z) and z = depth (facing +Z); flat side normals (non-indexed like three).
    pub fn extrude(shape: &Shape, depth: f32, curve_segments: u32) -> Geometry {
        let pts = shape.ccw_points(curve_segments);
        let tris = earcut(&pts);
        let mut g = Geometry::default();
        let p3 = |p: [f32; 2], z: f32| vec3(p[0], p[1], z);
        for t in &tris {
            // bottom (reversed), then top
            let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
            let i = g.push(p3(c, 0.0), -Vec3::Z, c);
            g.push(p3(b, 0.0), -Vec3::Z, b);
            g.push(p3(a, 0.0), -Vec3::Z, a);
            g.tri(i, i + 1, i + 2);
        }
        for t in &tris {
            let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
            let i = g.push(p3(a, depth), Vec3::Z, a);
            g.push(p3(b, depth), Vec3::Z, b);
            g.push(p3(c, depth), Vec3::Z, c);
            g.tri(i, i + 1, i + 2);
        }
        let n = pts.len();
        for k in 0..n {
            let (p0, p1) = (pts[k], pts[(k + 1) % n]);
            let f = vec3(p1[0] - p0[0], p1[1] - p0[1], 0.0);
            let nn = vec3(f.y, -f.x, 0.0).normalize();
            let len = f.length();
            let i = g.push(p3(p0, 0.0), nn, [0.0, 0.0]);
            g.push(p3(p1, 0.0), nn, [len, 0.0]);
            g.push(p3(p1, depth), nn, [len, depth]);
            g.push(p3(p0, depth), nn, [0.0, depth]);
            g.tri(i, i + 1, i + 2);
            g.tri(i, i + 2, i + 3);
        }
        g
    }
}

/// three.js `Shape` (a closed 2D path). No holes.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    cmds: Vec<PathCmd>,
    cur: [f32; 2],
}

#[derive(Clone, Debug)]
enum PathCmd {
    Move([f32; 2]),
    Line([f32; 2]),
    Quad([f32; 2], [f32; 2], [f32; 2]),
    Cubic([f32; 2], [f32; 2], [f32; 2], [f32; 2]),
    Arc { c: [f32; 2], r: f32, a0: f32, a1: f32, cw: bool },
}

impl Shape {
    pub fn new() -> Shape {
        Shape::default()
    }
    /// `new Shape(points)`
    pub fn from_points(points: &[[f32; 2]]) -> Shape {
        let mut s = Shape::new();
        if let Some(p) = points.first() {
            s.move_to(p[0], p[1]);
        }
        for p in points.iter().skip(1) {
            s.line_to(p[0], p[1]);
        }
        s
    }
    pub fn move_to(&mut self, x: f32, y: f32) -> &mut Self {
        self.cmds.push(PathCmd::Move([x, y]));
        self.cur = [x, y];
        self
    }
    pub fn line_to(&mut self, x: f32, y: f32) -> &mut Self {
        self.cmds.push(PathCmd::Line([x, y]));
        self.cur = [x, y];
        self
    }
    pub fn quadratic_curve_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) -> &mut Self {
        self.cmds.push(PathCmd::Quad(self.cur, [cx, cy], [x, y]));
        self.cur = [x, y];
        self
    }
    pub fn bezier_curve_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) -> &mut Self {
        self.cmds.push(PathCmd::Cubic(self.cur, [c1x, c1y], [c2x, c2y], [x, y]));
        self.cur = [x, y];
        self
    }
    /// `shape.absarc(x, y, radius, startAngle, endAngle, clockwise = false)`
    pub fn absarc(&mut self, x: f32, y: f32, r: f32, a0: f32, a1: f32, clockwise: bool) -> &mut Self {
        self.cmds.push(PathCmd::Arc { c: [x, y], r, a0, a1, cw: clockwise });
        self.cur = [x + r * a1.cos(), y + r * a1.sin()];
        self
    }
    /// `shape.closePath()` (shapes are always closed; kept for parity)
    pub fn close_path(&mut self) -> &mut Self {
        self
    }
    /// `shape.getPoints(divisions)` (closing duplicate removed).
    pub fn points(&self, div: u32) -> Vec<[f32; 2]> {
        let div = div.max(1);
        let mut out: Vec<[f32; 2]> = Vec::new();
        let push = |p: [f32; 2], out: &mut Vec<[f32; 2]>| {
            if out.last().map_or(true, |l| (l[0] - p[0]).abs() > 1e-6 || (l[1] - p[1]).abs() > 1e-6) {
                out.push(p);
            }
        };
        for c in &self.cmds {
            match *c {
                PathCmd::Move(p) | PathCmd::Line(p) => push(p, &mut out),
                PathCmd::Quad(a, b, e) => {
                    for k in 0..=div {
                        let t = k as f32 / div as f32;
                        let u = 1.0 - t;
                        push([u * u * a[0] + 2.0 * u * t * b[0] + t * t * e[0], u * u * a[1] + 2.0 * u * t * b[1] + t * t * e[1]], &mut out);
                    }
                }
                PathCmd::Cubic(a, b, c2, e) => {
                    for k in 0..=div {
                        let t = k as f32 / div as f32;
                        let u = 1.0 - t;
                        let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                        push([w0 * a[0] + w1 * b[0] + w2 * c2[0] + w3 * e[0], w0 * a[1] + w1 * b[1] + w2 * c2[1] + w3 * e[1]], &mut out);
                    }
                }
                PathCmd::Arc { c, r, a0, a1, cw } => {
                    let mut d = a1 - a0;
                    while d < 0.0 {
                        d += TAU;
                    }
                    while d > TAU {
                        d -= TAU;
                    }
                    if d < 1e-6 {
                        d = if (a1 - a0).abs() > 1e-6 { TAU } else { 0.0 };
                    }
                    if cw {
                        d = if d == TAU { -TAU } else { d - TAU };
                    }
                    let res = div * 2;
                    for k in 0..=res {
                        let a = a0 + d * k as f32 / res as f32;
                        push([c[0] + r * a.cos(), c[1] + r * a.sin()], &mut out);
                    }
                }
            }
        }
        if out.len() > 2 {
            let (f, l) = (out[0], out[out.len() - 1]);
            if (f[0] - l[0]).abs() < 1e-6 && (f[1] - l[1]).abs() < 1e-6 {
                out.pop();
            }
        }
        out
    }
    fn ccw_points(&self, div: u32) -> Vec<[f32; 2]> {
        let mut p = self.points(div);
        if signed_area(&p) < 0.0 {
            p.reverse();
        }
        p
    }
}

fn signed_area(p: &[[f32; 2]]) -> f32 {
    let n = p.len();
    let mut a = 0.0;
    for i in 0..n {
        let (q, r) = (p[i], p[(i + 1) % n]);
        a += q[0] * r[1] - r[0] * q[1];
    }
    a * 0.5
}

/// Ear clipping for a simple CCW polygon; returns CCW triangles.
fn earcut(p: &[[f32; 2]]) -> Vec<[u32; 3]> {
    let mut idx: Vec<usize> = (0..p.len()).collect();
    let mut out = Vec::new();
    let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let n = idx.len();
        let mut clipped = false;
        for i in 0..n {
            let (ia, ib, ic) = (idx[(i + n - 1) % n], idx[i], idx[(i + 1) % n]);
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            if cross(a, b, c) <= 1e-12 {
                continue;
            }
            let inside = idx.iter().any(|&j| {
                if j == ia || j == ib || j == ic {
                    return false;
                }
                let q = p[j];
                cross(a, b, q) >= 0.0 && cross(b, c, q) >= 0.0 && cross(c, a, q) >= 0.0
            });
            if inside {
                continue;
            }
            out.push([ia as u32, ib as u32, ic as u32]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            // degenerate input: fan the rest
            break;
        }
    }
    for k in 1..idx.len().saturating_sub(1) {
        out.push([idx[0] as u32, idx[k] as u32, idx[k + 1] as u32]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outward(g: &Geometry) -> bool {
        g.indices.chunks_exact(3).all(|t| {
            let (a, b, c) = (g.positions[t[0] as usize], g.positions[t[1] as usize], g.positions[t[2] as usize]);
            let n = (b - a).cross(c - a);
            n.length() < 1e-6 || n.dot((a + b + c) / 3.0) > 0.0
        })
    }

    #[test]
    fn closed_solids_wind_outward() {
        assert!(outward(&Geometry::cube(1.0, 2.0, 3.0)));
        assert!(outward(&Geometry::sphere(1.0, 12, 8)));
        assert!(outward(&Geometry::cylinder(1.0, 1.0, 2.0, 10)));
        assert!(outward(&Geometry::cone(1.0, 2.0, 10)));
        assert!(outward(&Geometry::icosahedron(1.0, 0)));
        assert!(outward(&Geometry::icosahedron(1.0, 2)));
        assert!(outward(&Geometry::octahedron(1.0, 0)));
        assert!(outward(&Geometry::tetrahedron(1.0, 0)));
        assert!(outward(&Geometry::dodecahedron(1.0, 0)));
        assert!(outward(&Geometry::capsule(0.5, 1.0, 4, 8)));
        assert!(outward(&Geometry::rounded_box(1.0, 1.0, 1.0, 2, 0.2)));
        let tri = Shape::from_points(&[[-0.5, -0.5], [0.5, -0.5], [0.0, 0.5]]);
        assert!(outward(&Geometry::extrude(&tri, 1.0, 12).translate(0.0, 0.0, -0.5)));
    }

    #[test]
    fn plane_faces_plus_z() {
        let g = Geometry::plane(2.0, 2.0, 1, 1);
        let t = &g.indices[0..3];
        let (a, b, c) = (g.positions[t[0] as usize], g.positions[t[1] as usize], g.positions[t[2] as usize]);
        assert!((b - a).cross(c - a).z > 0.0);
        assert_eq!(g.uvs[0], [0.0, 1.0]); // top-left vertex has v = 1
    }
}
