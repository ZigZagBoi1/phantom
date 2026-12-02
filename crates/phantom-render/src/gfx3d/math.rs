//! Vector / matrix / rotation math with three.js conventions:
//! right-handed, +Y up, camera looks down -Z, matrices column-major
//! (`m[col * 4 + row]`, same as `Matrix4.elements`), Euler angles in radians.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn vec3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    pub const ZERO: Vec3 = vec3(0.0, 0.0, 0.0);
    pub const ONE: Vec3 = vec3(1.0, 1.0, 1.0);
    pub const X: Vec3 = vec3(1.0, 0.0, 0.0);
    pub const Y: Vec3 = vec3(0.0, 1.0, 0.0);
    pub const Z: Vec3 = vec3(0.0, 0.0, 1.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        vec3(x, y, z)
    }
    pub fn splat(v: f32) -> Self {
        vec3(v, v, v)
    }
    /// `v.set(x, y, z)`
    pub fn set(&mut self, x: f32, y: f32, z: f32) {
        *self = vec3(x, y, z);
    }
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        vec3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }
    pub fn distance(self, o: Vec3) -> f32 {
        (self - o).length()
    }
    /// Unit vector; zero stays zero (like three).
    pub fn normalize(self) -> Vec3 {
        let l = self.length();
        if l > 0.0 { self / l } else { self }
    }
    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self + (o - self) * t
    }
    pub fn mul_elem(self, o: Vec3) -> Vec3 {
        vec3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn min(self, o: Vec3) -> Vec3 {
        vec3(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    pub fn max(self, o: Vec3) -> Vec3 {
        vec3(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
    /// `v.applyQuaternion(q)`
    pub fn apply_quat(self, q: Quat) -> Vec3 {
        q.rotate(self)
    }
    /// `v.applyAxisAngle(axis, angle)`
    pub fn apply_axis_angle(self, axis: Vec3, angle: f32) -> Vec3 {
        Quat::from_axis_angle(axis, angle).rotate(self)
    }
    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        vec3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        vec3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o;
    }
}
impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        vec3(self.x * s, self.y * s, self.z * s)
    }
}
impl MulAssign<f32> for Vec3 {
    fn mul_assign(&mut self, s: f32) {
        *self = *self * s;
    }
}
impl Div<f32> for Vec3 {
    type Output = Vec3;
    fn div(self, s: f32) -> Vec3 {
        vec3(self.x / s, self.y / s, self.z / s)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        vec3(-self.x, -self.y, -self.z)
    }
}

/// Euler rotation order (three.js `Euler.order`). Default `XYZ`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EulerOrder {
    #[default]
    XYZ,
    YXZ,
    ZXY,
    ZYX,
    YZX,
    XZY,
}

/// three.js `Euler` (radians).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Euler {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub order: EulerOrder,
}

impl Euler {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Euler { x, y, z, order: EulerOrder::XYZ }
    }
    pub fn with_order(x: f32, y: f32, z: f32, order: EulerOrder) -> Self {
        Euler { x, y, z, order }
    }
    /// `rotation.set(x, y, z)` (keeps the order)
    pub fn set(&mut self, x: f32, y: f32, z: f32) {
        self.x = x;
        self.y = y;
        self.z = z;
    }
    pub fn to_quat(self) -> Quat {
        Quat::from_euler(self)
    }
    /// `euler.setFromRotationMatrix(m, order)` (upper 3x3 must be unscaled).
    pub fn from_rotation_matrix(m: &Mat4, order: EulerOrder) -> Euler {
        let e = &m.m;
        let (m11, m12, m13) = (e[0], e[4], e[8]);
        let (m21, m22, m23) = (e[1], e[5], e[9]);
        let (m31, m32, m33) = (e[2], e[6], e[10]);
        let c = |v: f32| v.clamp(-1.0, 1.0);
        let (x, y, z);
        match order {
            EulerOrder::XYZ => {
                y = c(m13).asin();
                if m13.abs() < 0.9999999 {
                    x = (-m23).atan2(m33);
                    z = (-m12).atan2(m11);
                } else {
                    x = m32.atan2(m22);
                    z = 0.0;
                }
            }
            EulerOrder::YXZ => {
                x = (-c(m23)).asin();
                if m23.abs() < 0.9999999 {
                    y = m13.atan2(m33);
                    z = m21.atan2(m22);
                } else {
                    y = (-m31).atan2(m11);
                    z = 0.0;
                }
            }
            EulerOrder::ZXY => {
                x = c(m32).asin();
                if m32.abs() < 0.9999999 {
                    y = (-m31).atan2(m33);
                    z = (-m12).atan2(m22);
                } else {
                    y = 0.0;
                    z = m21.atan2(m11);
                }
            }
            EulerOrder::ZYX => {
                y = (-c(m31)).asin();
                if m31.abs() < 0.9999999 {
                    x = m32.atan2(m33);
                    z = m21.atan2(m11);
                } else {
                    x = 0.0;
                    z = (-m12).atan2(m22);
                }
            }
            EulerOrder::YZX => {
                z = c(m21).asin();
                if m21.abs() < 0.9999999 {
                    x = (-m23).atan2(m22);
                    y = (-m31).atan2(m11);
                } else {
                    x = 0.0;
                    y = m13.atan2(m33);
                }
            }
            EulerOrder::XZY => {
                z = (-c(m12)).asin();
                if m12.abs() < 0.9999999 {
                    x = m32.atan2(m22);
                    y = m13.atan2(m11);
                } else {
                    x = (-m23).atan2(m33);
                    y = 0.0;
                }
            }
        }
        Euler { x, y, z, order }
    }
    pub fn from_quat(q: Quat, order: EulerOrder) -> Euler {
        Euler::from_rotation_matrix(&Mat4::from_quat(q), order)
    }
}

/// Unit quaternion (x, y, z, w), three.js `Quaternion`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Quat::IDENTITY
    }
}

impl Quat {
    pub const IDENTITY: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Quat {
        let a = axis.normalize();
        let (s, c) = (angle * 0.5).sin_cos();
        Quat { x: a.x * s, y: a.y * s, z: a.z * s, w: c }
    }
    /// `quaternion.setFromEuler(e)`
    pub fn from_euler(e: Euler) -> Quat {
        let (s1, c1) = (e.x / 2.0).sin_cos();
        let (s2, c2) = (e.y / 2.0).sin_cos();
        let (s3, c3) = (e.z / 2.0).sin_cos();
        let (x, y, z, w) = match e.order {
            EulerOrder::XYZ => (
                s1 * c2 * c3 + c1 * s2 * s3,
                c1 * s2 * c3 - s1 * c2 * s3,
                c1 * c2 * s3 + s1 * s2 * c3,
                c1 * c2 * c3 - s1 * s2 * s3,
            ),
            EulerOrder::YXZ => (
                s1 * c2 * c3 + c1 * s2 * s3,
                c1 * s2 * c3 - s1 * c2 * s3,
                c1 * c2 * s3 - s1 * s2 * c3,
                c1 * c2 * c3 + s1 * s2 * s3,
            ),
            EulerOrder::ZXY => (
                s1 * c2 * c3 - c1 * s2 * s3,
                c1 * s2 * c3 + s1 * c2 * s3,
                c1 * c2 * s3 + s1 * s2 * c3,
                c1 * c2 * c3 - s1 * s2 * s3,
            ),
            EulerOrder::ZYX => (
                s1 * c2 * c3 - c1 * s2 * s3,
                c1 * s2 * c3 + s1 * c2 * s3,
                c1 * c2 * s3 - s1 * s2 * c3,
                c1 * c2 * c3 + s1 * s2 * s3,
            ),
            EulerOrder::YZX => (
                s1 * c2 * c3 + c1 * s2 * s3,
                c1 * s2 * c3 + s1 * c2 * s3,
                c1 * c2 * s3 - s1 * s2 * c3,
                c1 * c2 * c3 - s1 * s2 * s3,
            ),
            EulerOrder::XZY => (
                s1 * c2 * c3 - c1 * s2 * s3,
                c1 * s2 * c3 - s1 * c2 * s3,
                c1 * c2 * s3 + s1 * s2 * c3,
                c1 * c2 * c3 + s1 * s2 * s3,
            ),
        };
        Quat { x, y, z, w }
    }
    /// `quaternion.setFromRotationMatrix(m)` (unscaled upper 3x3).
    pub fn from_rotation_matrix(m: &Mat4) -> Quat {
        let e = &m.m;
        let (m11, m12, m13) = (e[0], e[4], e[8]);
        let (m21, m22, m23) = (e[1], e[5], e[9]);
        let (m31, m32, m33) = (e[2], e[6], e[10]);
        let trace = m11 + m22 + m33;
        if trace > 0.0 {
            let s = 0.5 / (trace + 1.0).sqrt();
            Quat { w: 0.25 / s, x: (m32 - m23) * s, y: (m13 - m31) * s, z: (m21 - m12) * s }
        } else if m11 > m22 && m11 > m33 {
            let s = 2.0 * (1.0 + m11 - m22 - m33).sqrt();
            Quat { w: (m32 - m23) / s, x: 0.25 * s, y: (m12 + m21) / s, z: (m13 + m31) / s }
        } else if m22 > m33 {
            let s = 2.0 * (1.0 + m22 - m11 - m33).sqrt();
            Quat { w: (m13 - m31) / s, x: (m12 + m21) / s, y: 0.25 * s, z: (m23 + m32) / s }
        } else {
            let s = 2.0 * (1.0 + m33 - m11 - m22).sqrt();
            Quat { w: (m21 - m12) / s, x: (m13 + m31) / s, y: (m23 + m32) / s, z: 0.25 * s }
        }
    }
    pub fn conjugate(self) -> Quat {
        Quat { x: -self.x, y: -self.y, z: -self.z, w: self.w }
    }
    pub fn normalize(self) -> Quat {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if l == 0.0 { Quat::IDENTITY } else { Quat { x: self.x / l, y: self.y / l, z: self.z / l, w: self.w / l } }
    }
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let q = vec3(self.x, self.y, self.z);
        let t = q.cross(v) * 2.0;
        v + t * self.w + q.cross(t)
    }
    /// `qa.slerp(qb, t)`
    pub fn slerp(self, b: Quat, t: f32) -> Quat {
        let mut cos = self.x * b.x + self.y * b.y + self.z * b.z + self.w * b.w;
        let mut b = b;
        if cos < 0.0 {
            cos = -cos;
            b = Quat { x: -b.x, y: -b.y, z: -b.z, w: -b.w };
        }
        if cos > 0.9995 {
            return Quat {
                x: self.x + (b.x - self.x) * t,
                y: self.y + (b.y - self.y) * t,
                z: self.z + (b.z - self.z) * t,
                w: self.w + (b.w - self.w) * t,
            }
            .normalize();
        }
        let th = cos.acos();
        let s = th.sin();
        let (wa, wb) = (((1.0 - t) * th).sin() / s, (t * th).sin() / s);
        Quat { x: self.x * wa + b.x * wb, y: self.y * wa + b.y * wb, z: self.z * wa + b.z * wb, w: self.w * wa + b.w * wb }
    }
}

impl Mul for Quat {
    type Output = Quat;
    /// Hamilton product (`a.multiply(b)`): applies `b` first, then `a`.
    fn mul(self, b: Quat) -> Quat {
        let a = self;
        Quat {
            x: a.x * b.w + a.w * b.x + a.y * b.z - a.z * b.y,
            y: a.y * b.w + a.w * b.y + a.z * b.x - a.x * b.z,
            z: a.z * b.w + a.w * b.z + a.x * b.y - a.y * b.x,
            w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
        }
    }
}

/// 4x4 matrix, column-major (`m[col * 4 + row]`) exactly like `Matrix4.elements`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    pub m: [f32; 16],
}

impl Default for Mat4 {
    fn default() -> Self {
        Mat4::IDENTITY
    }
}

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4 { m: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0] };

    /// Row-major argument order, like `Matrix4.set(n11, n12, ...)`.
    #[allow(clippy::too_many_arguments)]
    pub fn from_rows(r: [[f32; 4]; 4]) -> Mat4 {
        let mut m = [0.0; 16];
        for (row, rv) in r.iter().enumerate() {
            for (col, v) in rv.iter().enumerate() {
                m[col * 4 + row] = *v;
            }
        }
        Mat4 { m }
    }
    pub fn get(&self, row: usize, col: usize) -> f32 {
        self.m[col * 4 + row]
    }
    pub fn translation(t: Vec3) -> Mat4 {
        let mut r = Mat4::IDENTITY;
        r.m[12] = t.x;
        r.m[13] = t.y;
        r.m[14] = t.z;
        r
    }
    pub fn scaling(s: Vec3) -> Mat4 {
        let mut r = Mat4::IDENTITY;
        r.m[0] = s.x;
        r.m[5] = s.y;
        r.m[10] = s.z;
        r
    }
    pub fn rotation_x(a: f32) -> Mat4 {
        Mat4::from_quat(Quat::from_axis_angle(Vec3::X, a))
    }
    pub fn rotation_y(a: f32) -> Mat4 {
        Mat4::from_quat(Quat::from_axis_angle(Vec3::Y, a))
    }
    pub fn rotation_z(a: f32) -> Mat4 {
        Mat4::from_quat(Quat::from_axis_angle(Vec3::Z, a))
    }
    pub fn from_quat(q: Quat) -> Mat4 {
        Mat4::compose(Vec3::ZERO, q, Vec3::ONE)
    }
    /// `matrix.compose(position, quaternion, scale)`
    pub fn compose(p: Vec3, q: Quat, s: Vec3) -> Mat4 {
        let (x, y, z, w) = (q.x, q.y, q.z, q.w);
        let (x2, y2, z2) = (x + x, y + y, z + z);
        let (xx, xy, xz) = (x * x2, x * y2, x * z2);
        let (yy, yz, zz) = (y * y2, y * z2, z * z2);
        let (wx, wy, wz) = (w * x2, w * y2, w * z2);
        Mat4 {
            m: [
                (1.0 - (yy + zz)) * s.x,
                (xy + wz) * s.x,
                (xz - wy) * s.x,
                0.0,
                (xy - wz) * s.y,
                (1.0 - (xx + zz)) * s.y,
                (yz + wx) * s.y,
                0.0,
                (xz + wy) * s.z,
                (yz - wx) * s.z,
                (1.0 - (xx + yy)) * s.z,
                0.0,
                p.x,
                p.y,
                p.z,
                1.0,
            ],
        }
    }
    /// `matrix.decompose(position, quaternion, scale)`
    pub fn decompose(&self) -> (Vec3, Quat, Vec3) {
        let e = &self.m;
        let mut sx = vec3(e[0], e[1], e[2]).length();
        let sy = vec3(e[4], e[5], e[6]).length();
        let sz = vec3(e[8], e[9], e[10]).length();
        if self.determinant() < 0.0 {
            sx = -sx;
        }
        let mut r = *self;
        let (ix, iy, iz) = (1.0 / sx, 1.0 / sy, 1.0 / sz);
        for i in 0..3 {
            r.m[i] *= ix;
            r.m[4 + i] *= iy;
            r.m[8 + i] *= iz;
        }
        (vec3(e[12], e[13], e[14]), Quat::from_rotation_matrix(&r), vec3(sx, sy, sz))
    }
    /// three.js `Matrix4.lookAt(eye, target, up)`: rotation whose +Z points from target to eye.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let mut z = eye - target;
        if z.length_sq() == 0.0 {
            z.z = 1.0;
        }
        z = z.normalize();
        let mut x = up.cross(z);
        if x.length_sq() == 0.0 {
            if up.z.abs() == 1.0 {
                z.x += 0.0001;
            } else {
                z.z += 0.0001;
            }
            z = z.normalize();
            x = up.cross(z);
        }
        x = x.normalize();
        let y = z.cross(x);
        Mat4 { m: [x.x, x.y, x.z, 0.0, y.x, y.y, y.z, 0.0, z.x, z.y, z.z, 0.0, 0.0, 0.0, 0.0, 1.0] }
    }
    /// `camera.projectionMatrix` for `PerspectiveCamera(fov°, aspect, near, far)` (WebGL NDC z in -1..1).
    pub fn perspective(fov_deg: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let top = near * (fov_deg.to_radians() * 0.5).tan();
        let height = 2.0 * top;
        let width = aspect * height;
        let left = -0.5 * width;
        Mat4::frustum(left, left + width, top, top - height, near, far)
    }
    /// `Matrix4.makePerspective(left, right, top, bottom, near, far)`
    pub fn frustum(left: f32, right: f32, top: f32, bottom: f32, near: f32, far: f32) -> Mat4 {
        let x = 2.0 * near / (right - left);
        let y = 2.0 * near / (top - bottom);
        let a = (right + left) / (right - left);
        let b = (top + bottom) / (top - bottom);
        let c = -(far + near) / (far - near);
        let d = -2.0 * far * near / (far - near);
        Mat4::from_rows([[x, 0.0, a, 0.0], [0.0, y, b, 0.0], [0.0, 0.0, c, d], [0.0, 0.0, -1.0, 0.0]])
    }
    /// `Matrix4.makeOrthographic(left, right, top, bottom, near, far)`
    pub fn orthographic(left: f32, right: f32, top: f32, bottom: f32, near: f32, far: f32) -> Mat4 {
        let w = 1.0 / (right - left);
        let h = 1.0 / (top - bottom);
        let p = 1.0 / (far - near);
        Mat4::from_rows([
            [2.0 * w, 0.0, 0.0, -(right + left) * w],
            [0.0, 2.0 * h, 0.0, -(top + bottom) * h],
            [0.0, 0.0, -2.0 * p, -(far + near) * p],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }
    pub fn transpose(&self) -> Mat4 {
        let mut r = [0.0; 16];
        for c in 0..4 {
            for row in 0..4 {
                r[row * 4 + c] = self.m[c * 4 + row];
            }
        }
        Mat4 { m: r }
    }
    pub fn determinant(&self) -> f32 {
        let e = &self.m;
        let (n11, n12, n13, n14) = (e[0], e[4], e[8], e[12]);
        let (n21, n22, n23, n24) = (e[1], e[5], e[9], e[13]);
        let (n31, n32, n33, n34) = (e[2], e[6], e[10], e[14]);
        let (n41, n42, n43, n44) = (e[3], e[7], e[11], e[15]);
        n41 * (n14 * n23 * n32 - n13 * n24 * n32 - n14 * n22 * n33 + n12 * n24 * n33 + n13 * n22 * n34 - n12 * n23 * n34)
            + n42 * (n11 * n23 * n34 - n11 * n24 * n33 + n14 * n21 * n33 - n13 * n21 * n34 + n13 * n24 * n31 - n14 * n23 * n31)
            + n43 * (n11 * n24 * n32 - n11 * n22 * n34 - n14 * n21 * n32 + n12 * n21 * n34 + n14 * n22 * n31 - n12 * n24 * n31)
            + n44 * (-n13 * n22 * n31 - n11 * n23 * n32 + n11 * n22 * n33 + n13 * n21 * n32 - n12 * n21 * n33 + n12 * n23 * n31)
    }
    /// General inverse; returns the zero matrix when singular (like three).
    pub fn inverse(&self) -> Mat4 {
        let a = &self.m;
        let mut inv = [0.0f32; 16];
        inv[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15] + a[9] * a[7] * a[14] + a[13] * a[6] * a[11] - a[13] * a[7] * a[10];
        inv[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15] - a[8] * a[7] * a[14] - a[12] * a[6] * a[11] + a[12] * a[7] * a[10];
        inv[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15] + a[8] * a[7] * a[13] + a[12] * a[5] * a[11] - a[12] * a[7] * a[9];
        inv[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14] - a[8] * a[6] * a[13] - a[12] * a[5] * a[10] + a[12] * a[6] * a[9];
        inv[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15] - a[9] * a[3] * a[14] - a[13] * a[2] * a[11] + a[13] * a[3] * a[10];
        inv[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15] + a[8] * a[3] * a[14] + a[12] * a[2] * a[11] - a[12] * a[3] * a[10];
        inv[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15] - a[8] * a[3] * a[13] - a[12] * a[1] * a[11] + a[12] * a[3] * a[9];
        inv[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14] + a[8] * a[2] * a[13] + a[12] * a[1] * a[10] - a[12] * a[2] * a[9];
        inv[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15] + a[5] * a[3] * a[14] + a[13] * a[2] * a[7] - a[13] * a[3] * a[6];
        inv[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15] - a[4] * a[3] * a[14] - a[12] * a[2] * a[7] + a[12] * a[3] * a[6];
        inv[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15] + a[4] * a[3] * a[13] + a[12] * a[1] * a[7] - a[12] * a[3] * a[5];
        inv[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14] - a[4] * a[2] * a[13] - a[12] * a[1] * a[6] + a[12] * a[2] * a[5];
        inv[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11] - a[5] * a[3] * a[10] - a[9] * a[2] * a[7] + a[9] * a[3] * a[6];
        inv[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11] + a[4] * a[3] * a[10] + a[8] * a[2] * a[7] - a[8] * a[3] * a[6];
        inv[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11] - a[4] * a[3] * a[9] - a[8] * a[1] * a[7] + a[8] * a[3] * a[5];
        inv[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10] + a[4] * a[2] * a[9] + a[8] * a[1] * a[6] - a[8] * a[2] * a[5];
        let det = a[0] * inv[0] + a[1] * inv[4] + a[2] * inv[8] + a[3] * inv[12];
        if det == 0.0 {
            return Mat4 { m: [0.0; 16] };
        }
        let id = 1.0 / det;
        for v in inv.iter_mut() {
            *v *= id;
        }
        Mat4 { m: inv }
    }
    /// Inverse-transpose of the upper 3x3 (for normals), returned as a Mat4.
    pub fn normal_matrix(&self) -> Mat4 {
        let mut r = *self;
        r.m[12] = 0.0;
        r.m[13] = 0.0;
        r.m[14] = 0.0;
        r.inverse().transpose()
    }
    /// Transform a point (w = 1) with perspective divide (`v.applyMatrix4(m)`).
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let [x, y, z, w] = self.transform_vec4([p.x, p.y, p.z, 1.0]);
        let iw = if w != 0.0 { 1.0 / w } else { 1.0 };
        vec3(x * iw, y * iw, z * iw)
    }
    /// Transform a point (w = 1) assuming an affine matrix (no divide).
    pub fn transform_affine(&self, p: Vec3) -> Vec3 {
        let e = &self.m;
        vec3(
            e[0] * p.x + e[4] * p.y + e[8] * p.z + e[12],
            e[1] * p.x + e[5] * p.y + e[9] * p.z + e[13],
            e[2] * p.x + e[6] * p.y + e[10] * p.z + e[14],
        )
    }
    /// Transform a direction (w = 0, `v.transformDirection` without normalising).
    pub fn transform_dir(&self, d: Vec3) -> Vec3 {
        let e = &self.m;
        vec3(e[0] * d.x + e[4] * d.y + e[8] * d.z, e[1] * d.x + e[5] * d.y + e[9] * d.z, e[2] * d.x + e[6] * d.y + e[10] * d.z)
    }
    pub fn transform_vec4(&self, v: [f32; 4]) -> [f32; 4] {
        let e = &self.m;
        let mut o = [0.0; 4];
        for (r, out) in o.iter_mut().enumerate() {
            *out = e[r] * v[0] + e[4 + r] * v[1] + e[8 + r] * v[2] + e[12 + r] * v[3];
        }
        o
    }
    pub fn get_position(&self) -> Vec3 {
        vec3(self.m[12], self.m[13], self.m[14])
    }
}

impl Mul for Mat4 {
    type Output = Mat4;
    /// `a.multiply(b)` = a * b (b applied first).
    fn mul(self, b: Mat4) -> Mat4 {
        let a = &self.m;
        let b = &b.m;
        let mut r = [0.0f32; 16];
        for c in 0..4 {
            for row in 0..4 {
                r[c * 4 + row] = a[row] * b[c * 4] + a[4 + row] * b[c * 4 + 1] + a[8 + row] * b[c * 4 + 2] + a[12 + row] * b[c * 4 + 3];
            }
        }
        Mat4 { m: r }
    }
}

/// `THREE.MathUtils.degToRad`
pub fn deg(d: f32) -> f32 {
    d.to_radians()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }
    fn vclose(a: Vec3, b: Vec3) -> bool {
        close(a.x, b.x) && close(a.y, b.y) && close(a.z, b.z)
    }
    fn mclose(a: &Mat4, b: &Mat4) -> bool {
        a.m.iter().zip(b.m.iter()).all(|(x, y)| (x - y).abs() < 1e-4)
    }

    #[test]
    fn identity_and_multiply() {
        let t = Mat4::translation(vec3(1.0, 2.0, 3.0));
        let s = Mat4::scaling(vec3(2.0, 2.0, 2.0));
        assert!(mclose(&(Mat4::IDENTITY * t), &t));
        // scale first, then translate
        let p = (t * s).transform_point(vec3(1.0, 1.0, 1.0));
        assert!(vclose(p, vec3(3.0, 4.0, 5.0)));
        let p = (s * t).transform_point(vec3(1.0, 1.0, 1.0));
        assert!(vclose(p, vec3(4.0, 6.0, 8.0)));
    }

    #[test]
    fn inverse_roundtrip() {
        let m = Mat4::compose(vec3(1.0, -2.0, 5.0), Quat::from_euler(Euler::new(0.3, -1.1, 2.0)), vec3(1.5, 0.5, 2.0));
        assert!(mclose(&(m * m.inverse()), &Mat4::IDENTITY));
        assert!(close(m.determinant(), 1.5 * 0.5 * 2.0));
    }

    #[test]
    fn rotation_conventions() {
        // Right-handed: rotating +X by 90deg around +Y gives -Z.
        let r = Mat4::rotation_y(std::f32::consts::FRAC_PI_2);
        assert!(vclose(r.transform_dir(Vec3::X), vec3(0.0, 0.0, -1.0)));
        // Around +Z: +X -> +Y
        assert!(vclose(Mat4::rotation_z(std::f32::consts::FRAC_PI_2).transform_dir(Vec3::X), Vec3::Y));
    }

    #[test]
    fn euler_xyz_matches_matrix_product() {
        // three: XYZ order means matrix = Rx * Ry * Rz
        let e = Euler::new(0.4, -0.7, 1.2);
        let m = Mat4::from_quat(Quat::from_euler(e));
        let m2 = Mat4::rotation_x(0.4) * Mat4::rotation_y(-0.7) * Mat4::rotation_z(1.2);
        assert!(mclose(&m, &m2));
        for order in [EulerOrder::XYZ, EulerOrder::YXZ, EulerOrder::ZXY, EulerOrder::ZYX, EulerOrder::YZX, EulerOrder::XZY] {
            let e = Euler::with_order(0.4, -0.7, 1.2, order);
            let back = Euler::from_quat(Quat::from_euler(e), order);
            assert!(close(back.x, e.x) && close(back.y, e.y) && close(back.z, e.z), "{order:?}");
        }
    }

    #[test]
    fn compose_decompose() {
        let q = Quat::from_euler(Euler::new(0.1, 0.2, 0.3));
        let m = Mat4::compose(vec3(4.0, 5.0, 6.0), q, vec3(2.0, 3.0, 4.0));
        let (p, q2, s) = m.decompose();
        assert!(vclose(p, vec3(4.0, 5.0, 6.0)));
        assert!(vclose(s, vec3(2.0, 3.0, 4.0)));
        assert!(close(q.x, q2.x) && close(q.w, q2.w));
    }

    #[test]
    fn perspective_projection() {
        let p = Mat4::perspective(90.0, 1.0, 1.0, 100.0);
        // A point on the near plane at the top edge maps to NDC y = 1, z = -1.
        let n = p.transform_point(vec3(0.0, 1.0, -1.0));
        assert!(vclose(n, vec3(0.0, 1.0, -1.0)));
        // Far plane maps to z = +1.
        let f = p.transform_point(vec3(0.0, 0.0, -100.0));
        assert!(close(f.z, 1.0));
        // Aspect stretches x.
        let p2 = Mat4::perspective(90.0, 2.0, 1.0, 100.0);
        assert!(close(p2.transform_point(vec3(2.0, 0.0, -1.0)).x, 1.0));
    }

    #[test]
    fn look_at_camera_faces_target() {
        // Camera convention: -Z of the look_at rotation points at the target.
        let eye = vec3(0.0, 5.0, 10.0);
        let r = Mat4::look_at(eye, Vec3::ZERO, Vec3::Y);
        let fwd = r.transform_dir(vec3(0.0, 0.0, -1.0));
        assert!(vclose(fwd, (Vec3::ZERO - eye).normalize()));
        // View matrix places the target straight ahead.
        let view = (Mat4::translation(eye) * r).inverse();
        let t = view.transform_point(Vec3::ZERO);
        assert!(close(t.x, 0.0) && close(t.y, 0.0) && t.z < 0.0);
    }

    #[test]
    fn orthographic_maps_box() {
        let o = Mat4::orthographic(-2.0, 2.0, 3.0, -3.0, 0.5, 10.5);
        assert!(vclose(o.transform_point(vec3(2.0, 3.0, -0.5)), vec3(1.0, 1.0, -1.0)));
        assert!(vclose(o.transform_point(vec3(-2.0, -3.0, -10.5)), vec3(-1.0, -1.0, 1.0)));
    }
}
