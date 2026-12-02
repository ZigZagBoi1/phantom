//! Colours, textures and materials.
//!
//! Colours are stored **linear** (three.js `ColorManagement.enabled = true`):
//! hex / CSS input is treated as sRGB and converted, exactly like `new THREE.Color("#ff8800")`.

use std::sync::Arc;
use tiny_skia::Pixmap;

pub fn srgb_to_linear(c: f32) -> f32 {
    if c < 0.04045 { c * 0.0773993808 } else { (c * 0.9478672986 + 0.0521327014).powf(2.4) }
}
pub fn linear_to_srgb(c: f32) -> f32 {
    if c < 0.0031308 { c * 12.92 } else { 1.055 * c.powf(0.41666) - 0.055 }
}

/// three.js `Color` (linear working space).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Default for Color {
    fn default() -> Self {
        Color::WHITE
    }
}

impl Color {
    pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0 };
    pub const BLACK: Color = Color { r: 0.0, g: 0.0, b: 0.0 };

    /// Linear components (`color.setRGB(r, g, b)` in the working space).
    pub const fn linear(r: f32, g: f32, b: f32) -> Color {
        Color { r, g, b }
    }
    /// sRGB components 0..1 (`color.setRGB(r, g, b, SRGBColorSpace)`).
    pub fn srgb(r: f32, g: f32, b: f32) -> Color {
        Color { r: srgb_to_linear(r), g: srgb_to_linear(g), b: srgb_to_linear(b) }
    }
    /// `new Color(0xff8800)`
    pub fn hex(h: u32) -> Color {
        Color::srgb(((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0)
    }
    /// `new Color("#f80")`, `"#ff8800"`, `"rgb(255,136,0)"`, `"white"`/`"black"`/`"red"`...
    /// Unparseable input gives white (three warns and keeps white too).
    pub fn css(s: &str) -> Color {
        let s = s.trim();
        if let Some(h) = s.strip_prefix('#') {
            if h.len() == 3 {
                if let Ok(v) = u32::from_str_radix(h, 16) {
                    let (r, g, b) = ((v >> 8) & 15, (v >> 4) & 15, v & 15);
                    return Color::hex((r * 17) << 16 | (g * 17) << 8 | b * 17);
                }
            } else if h.len() == 6 {
                if let Ok(v) = u32::from_str_radix(h, 16) {
                    return Color::hex(v);
                }
            }
        }
        if let Some(inner) = s.strip_prefix("rgb(").or_else(|| s.strip_prefix("rgba(")).and_then(|x| x.strip_suffix(')')) {
            let v: Vec<f32> = inner.split(',').filter_map(|p| p.trim().trim_end_matches('%').parse().ok()).collect();
            if v.len() >= 3 {
                return Color::srgb(v[0] / 255.0, v[1] / 255.0, v[2] / 255.0);
            }
        }
        match s.to_ascii_lowercase().as_str() {
            "black" => Color::BLACK,
            "red" => Color::hex(0xff0000),
            "green" => Color::hex(0x008000),
            "blue" => Color::hex(0x0000ff),
            "yellow" => Color::hex(0xffff00),
            "orange" => Color::hex(0xffa500),
            "gray" | "grey" => Color::hex(0x808080),
            _ => Color::WHITE,
        }
    }
    /// `color.lerp(other, t)` (in linear space, as three does).
    pub fn lerp(self, o: Color, t: f32) -> Color {
        Color { r: self.r + (o.r - self.r) * t, g: self.g + (o.g - self.g) * t, b: self.b + (o.b - self.b) * t }
    }
    /// `color.multiplyScalar(s)`
    pub fn scale(self, s: f32) -> Color {
        Color { r: self.r * s, g: self.g * s, b: self.b * s }
    }
    /// `color.multiply(other)`
    pub fn mul(self, o: Color) -> Color {
        Color { r: self.r * o.r, g: self.g * o.g, b: self.b * o.b }
    }
    /// `color.offsetHSL`-free helper: `color.getHex()` back to sRGB 0xRRGGBB.
    pub fn to_hex(self) -> u32 {
        let c = |v: f32| (linear_to_srgb(v.clamp(0.0, 1.0)) * 255.0 + 0.5) as u32;
        c(self.r) << 16 | c(self.g) << 8 | c(self.b)
    }
    /// `color.setHSL(h, s, l)` (sRGB HSL, like three).
    pub fn hsl(h: f32, s: f32, l: f32) -> Color {
        let h = h.rem_euclid(1.0);
        let hue = |p: f32, q: f32, mut t: f32| {
            if t < 0.0 {
                t += 1.0;
            }
            if t > 1.0 {
                t -= 1.0;
            }
            if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * 6.0 * (2.0 / 3.0 - t)
            } else {
                p
            }
        };
        if s == 0.0 {
            return Color::srgb(l, l, l);
        }
        let q = if l <= 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        Color::srgb(hue(p, q, h + 1.0 / 3.0), hue(p, q, h), hue(p, q, h - 1.0 / 3.0))
    }
}

impl From<u32> for Color {
    fn from(h: u32) -> Color {
        Color::hex(h)
    }
}
impl From<&str> for Color {
    fn from(s: &str) -> Color {
        Color::css(s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Wrap {
    /// `ClampToEdgeWrapping` (three default)
    #[default]
    Clamp,
    /// `RepeatWrapping`
    Repeat,
    /// `MirroredRepeatWrapping`
    Mirror,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Filter {
    /// `NearestFilter`
    Nearest,
    /// `LinearFilter`
    Linear,
    /// `LinearMipmapLinearFilter` (three's default `minFilter`)
    #[default]
    Mipmap,
}

/// One mip level, linear premultiplied RGBA floats.
#[derive(Clone, Debug)]
struct Level {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

/// three.js `Texture` / `CanvasTexture` / `DataTexture`.
/// Build from a `tiny_skia::Pixmap` (what the old code's `<canvas>` became).
#[derive(Clone, Debug)]
pub struct Texture {
    levels: Vec<Level>,
    pub wrap_s: Wrap,
    pub wrap_t: Wrap,
    pub mag_filter: Filter,
    pub min_filter: Filter,
    /// `texture.repeat`
    pub repeat: [f32; 2],
    /// `texture.offset`
    pub offset: [f32; 2],
    /// `texture.flipY` (true for canvas/image textures: v = 0 is the image bottom).
    pub flip_y: bool,
}

impl Texture {
    /// `new CanvasTexture(canvas)` with `colorSpace = SRGBColorSpace` (what every scene sets).
    pub fn from_pixmap(p: &Pixmap) -> Texture {
        Texture::from_pixmap_space(p, true)
    }
    /// `srgb = false` treats the pixels as raw data (`NoColorSpace`, e.g. toon gradient maps).
    pub fn from_pixmap_space(p: &Pixmap, srgb: bool) -> Texture {
        let px = p
            .pixels()
            .iter()
            .map(|c| {
                let a = c.alpha() as f32 / 255.0;
                let un = |v: u8| if a > 0.0 { (v as f32 / 255.0 / a).min(1.0) } else { 0.0 };
                let conv = |v: f32| if srgb { srgb_to_linear(v) } else { v };
                [conv(un(c.red())) * a, conv(un(c.green())) * a, conv(un(c.blue())) * a, a]
            })
            .collect();
        Texture::from_level(Level { w: p.width() as usize, h: p.height() as usize, px })
    }
    /// `new DataTexture(rgbaBytes, w, h)` (raw data, nearest filtering like the toon gradient maps).
    pub fn from_rgba8(w: usize, h: usize, data: &[u8], srgb: bool) -> Texture {
        let px = data
            .chunks_exact(4)
            .take(w * h)
            .map(|c| {
                let conv = |v: u8| if srgb { srgb_to_linear(v as f32 / 255.0) } else { v as f32 / 255.0 };
                let a = c[3] as f32 / 255.0;
                [conv(c[0]) * a, conv(c[1]) * a, conv(c[2]) * a, a]
            })
            .collect();
        let mut t = Texture::from_level(Level { w, h, px });
        t.mag_filter = Filter::Nearest;
        t.min_filter = Filter::Nearest;
        t.flip_y = false;
        t
    }
    fn from_level(l: Level) -> Texture {
        let mut levels = vec![l];
        loop {
            let prev = levels.last().unwrap();
            if prev.w <= 1 && prev.h <= 1 {
                break;
            }
            let (w, h) = ((prev.w / 2).max(1), (prev.h / 2).max(1));
            let mut px = vec![[0.0; 4]; w * h];
            for y in 0..h {
                for x in 0..w {
                    let mut acc = [0.0; 4];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = (x * 2 + dx).min(prev.w - 1);
                        let sy = (y * 2 + dy).min(prev.h - 1);
                        let s = prev.px[sy * prev.w + sx];
                        for k in 0..4 {
                            acc[k] += s[k] * 0.25;
                        }
                    }
                    px[y * w + x] = acc;
                }
            }
            levels.push(Level { w, h, px });
        }
        Texture {
            levels,
            wrap_s: Wrap::Clamp,
            wrap_t: Wrap::Clamp,
            mag_filter: Filter::Linear,
            min_filter: Filter::Mipmap,
            repeat: [1.0, 1.0],
            offset: [0.0, 0.0],
            flip_y: true,
        }
    }
    /// `tex.wrapS = tex.wrapT = RepeatWrapping; tex.repeat.set(x, y)`
    pub fn repeating(mut self, x: f32, y: f32) -> Self {
        self.wrap_s = Wrap::Repeat;
        self.wrap_t = Wrap::Repeat;
        self.repeat = [x, y];
        self
    }
    /// `tex.magFilter = tex.minFilter = NearestFilter`
    pub fn nearest(mut self) -> Self {
        self.mag_filter = Filter::Nearest;
        self.min_filter = Filter::Nearest;
        self
    }
    pub fn width(&self) -> usize {
        self.levels[0].w
    }
    pub fn height(&self) -> usize {
        self.levels[0].h
    }

    /// Sample with `footprint` = UV-space size of one pixel (for mip selection). Returns linear premultiplied RGBA.
    pub fn sample(&self, u: f32, v: f32, footprint: f32) -> [f32; 4] {
        let u = u * self.repeat[0] + self.offset[0];
        let mut v = v * self.repeat[1] + self.offset[1];
        if self.flip_y {
            v = 1.0 - v;
        }
        let base = &self.levels[0];
        let texels = footprint * base.w.max(base.h) as f32;
        if texels <= 1.0 || self.levels.len() == 1 {
            return match self.mag_filter {
                Filter::Nearest => self.nearest_at(0, u, v),
                _ => self.bilinear(0, u, v),
            };
        }
        match self.min_filter {
            Filter::Nearest => self.nearest_at(0, u, v),
            Filter::Linear => self.bilinear(0, u, v),
            Filter::Mipmap => {
                let lod = texels.log2().clamp(0.0, (self.levels.len() - 1) as f32);
                let l0 = lod.floor() as usize;
                let l1 = (l0 + 1).min(self.levels.len() - 1);
                let f = lod - l0 as f32;
                let a = self.bilinear(l0, u, v);
                if f < 0.01 || l0 == l1 {
                    return a;
                }
                let b = self.bilinear(l1, u, v);
                [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f, a[3] + (b[3] - a[3]) * f]
            }
        }
    }
    fn wrap(mode: Wrap, i: i64, n: usize) -> usize {
        let n = n as i64;
        (match mode {
            Wrap::Clamp => i.clamp(0, n - 1),
            Wrap::Repeat => i.rem_euclid(n),
            Wrap::Mirror => {
                let m = i.rem_euclid(2 * n);
                if m < n { m } else { 2 * n - 1 - m }
            }
        }) as usize
    }
    fn nearest_at(&self, lv: usize, u: f32, v: f32) -> [f32; 4] {
        let l = &self.levels[lv];
        let x = Self::wrap(self.wrap_s, (u * l.w as f32).floor() as i64, l.w);
        let y = Self::wrap(self.wrap_t, (v * l.h as f32).floor() as i64, l.h);
        l.px[y * l.w + x]
    }
    fn bilinear(&self, lv: usize, u: f32, v: f32) -> [f32; 4] {
        let l = &self.levels[lv];
        let fx = u * l.w as f32 - 0.5;
        let fy = v * l.h as f32 - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let xa = Self::wrap(self.wrap_s, x0, l.w);
        let xb = Self::wrap(self.wrap_s, x0 + 1, l.w);
        let ya = Self::wrap(self.wrap_t, y0, l.h);
        let yb = Self::wrap(self.wrap_t, y0 + 1, l.h);
        let (p00, p10, p01, p11) = (l.px[ya * l.w + xa], l.px[ya * l.w + xb], l.px[yb * l.w + xa], l.px[yb * l.w + xb]);
        let mut o = [0.0; 4];
        for k in 0..4 {
            let top = p00[k] + (p10[k] - p00[k]) * tx;
            let bot = p01[k] + (p11[k] - p01[k]) * tx;
            o[k] = top + (bot - top) * ty;
        }
        o
    }
}

/// `material.side`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Side {
    /// `FrontSide` (counter-clockwise faces)
    #[default]
    Front,
    /// `BackSide`
    Back,
    /// `DoubleSide`
    Double,
}

/// Which three.js material class (and its lighting model).
#[derive(Clone, Debug, PartialEq)]
pub enum MaterialKind {
    /// `MeshBasicMaterial` — unlit.
    Basic,
    /// `MeshLambertMaterial` — diffuse only.
    Lambert,
    /// `MeshPhongMaterial` — diffuse + Blinn-Phong (`shininess`, `specular`).
    Phong { shininess: f32, specular: Color },
    /// `MeshStandardMaterial` — approximated: Lambert diffuse + normalised Blinn-Phong
    /// whose exponent comes from roughness, F0 = mix(0.04, color, metalness).
    Standard { roughness: f32, metalness: f32 },
    /// `MeshToonMaterial`. `gradient` = the gradientMap texels (0..1 each, raw data),
    /// e.g. `DataTexture([90,175,255])` -> `vec![90./255., 175./255., 1.0]`. `None` = three's default 2-step ramp.
    Toon { gradient: Option<Vec<f32>> },
    /// The app's sky-dome `ShaderMaterial`: vertical gradient by `normalize(position).y`
    /// (`vy > 0.1 ? mix(mid, top, smoothstep(0.07, 0.4, vy)) : mix(low, mid, smoothstep(-0.02, 0.07, vy))`).
    SkyGradient { top: Color, mid: Color, low: Color },
}

/// A three.js mesh material. Construct with `Material::standard(color)` etc. and chain setters.
#[derive(Clone, Debug)]
pub struct Material {
    pub kind: MaterialKind,
    pub color: Color,
    pub emissive: Color,
    pub emissive_intensity: f32,
    pub map: Option<Arc<Texture>>,
    pub opacity: f32,
    pub transparent: bool,
    /// `alphaTest`: fragments with alpha below this are discarded.
    pub alpha_test: f32,
    pub side: Side,
    pub flat_shading: bool,
    /// `material.fog` (default true)
    pub fog: bool,
    pub depth_write: bool,
    pub depth_test: bool,
    pub tone_mapped: bool,
    pub visible: bool,
}

impl Material {
    fn base(kind: MaterialKind, color: Color) -> Material {
        Material {
            kind,
            color,
            emissive: Color::BLACK,
            emissive_intensity: 1.0,
            map: None,
            opacity: 1.0,
            transparent: false,
            alpha_test: 0.0,
            side: Side::Front,
            flat_shading: false,
            fog: true,
            depth_write: true,
            depth_test: true,
            tone_mapped: true,
            visible: true,
        }
    }
    /// `new MeshBasicMaterial({ color })`
    pub fn basic(color: impl Into<Color>) -> Material {
        Material::base(MaterialKind::Basic, color.into())
    }
    /// `new MeshLambertMaterial({ color })`
    pub fn lambert(color: impl Into<Color>) -> Material {
        Material::base(MaterialKind::Lambert, color.into())
    }
    /// `new MeshPhongMaterial({ color })` (shininess 30, specular 0x111111)
    pub fn phong(color: impl Into<Color>) -> Material {
        Material::base(MaterialKind::Phong { shininess: 30.0, specular: Color::hex(0x111111) }, color.into())
    }
    /// `new MeshStandardMaterial({ color })` (roughness 1, metalness 0)
    pub fn standard(color: impl Into<Color>) -> Material {
        Material::base(MaterialKind::Standard { roughness: 1.0, metalness: 0.0 }, color.into())
    }
    /// `new MeshToonMaterial({ color })`
    pub fn toon(color: impl Into<Color>) -> Material {
        Material::base(MaterialKind::Toon { gradient: None }, color.into())
    }
    /// The sky-dome gradient shader (use on a big sphere with `side: BackSide`, fog off, depthWrite off).
    pub fn sky_gradient(top: impl Into<Color>, mid: impl Into<Color>, low: impl Into<Color>) -> Material {
        let mut m = Material::base(MaterialKind::SkyGradient { top: top.into(), mid: mid.into(), low: low.into() }, Color::WHITE);
        m.side = Side::Back;
        m.fog = false;
        m.depth_write = false;
        m.tone_mapped = false;
        m
    }

    // ---- chainable setters (mirror the constructor-parameter object) ----
    pub fn roughness(mut self, r: f32) -> Self {
        if let MaterialKind::Standard { roughness, .. } = &mut self.kind {
            *roughness = r;
        }
        self
    }
    pub fn metalness(mut self, v: f32) -> Self {
        if let MaterialKind::Standard { metalness, .. } = &mut self.kind {
            *metalness = v;
        }
        self
    }
    pub fn shininess(mut self, s: f32) -> Self {
        if let MaterialKind::Phong { shininess, .. } = &mut self.kind {
            *shininess = s;
        }
        self
    }
    pub fn gradient(mut self, levels: Vec<f32>) -> Self {
        if let MaterialKind::Toon { gradient } = &mut self.kind {
            *gradient = Some(levels);
        }
        self
    }
    pub fn emissive(mut self, c: impl Into<Color>, intensity: f32) -> Self {
        self.emissive = c.into();
        self.emissive_intensity = intensity;
        self
    }
    pub fn map(mut self, t: Arc<Texture>) -> Self {
        self.map = Some(t);
        self
    }
    /// `transparent: true, opacity: o`
    pub fn opacity(mut self, o: f32) -> Self {
        self.opacity = o;
        self.transparent = true;
        self
    }
    pub fn transparent(mut self, t: bool) -> Self {
        self.transparent = t;
        self
    }
    pub fn side(mut self, s: Side) -> Self {
        self.side = s;
        self
    }
    pub fn double_sided(self) -> Self {
        self.side(Side::Double)
    }
    pub fn flat(mut self) -> Self {
        self.flat_shading = true;
        self
    }
    pub fn no_fog(mut self) -> Self {
        self.fog = false;
        self
    }
    pub fn depth_write(mut self, d: bool) -> Self {
        self.depth_write = d;
        self
    }
    pub fn depth_test(mut self, d: bool) -> Self {
        self.depth_test = d;
        self
    }
    pub fn alpha_test(mut self, a: f32) -> Self {
        self.alpha_test = a;
        self
    }
    pub fn tone_mapped(mut self, t: bool) -> Self {
        self.tone_mapped = t;
        self
    }
}
