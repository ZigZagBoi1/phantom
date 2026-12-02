use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use anyhow::{Context, Result};
use tiny_skia::{Color, Pixmap};

/// Fonts loaded once from the system, in order of preference.
pub struct Fonts {
    pub display: FontArc,
}

impl Fonts {
    pub fn load() -> Result<Self> {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        let families = ["Anton", "Impact", "Arial Black", "Arial", "DejaVu Sans", "Helvetica"];
        let id = families
            .iter()
            .find_map(|f| {
                db.query(&fontdb::Query {
                    families: &[fontdb::Family::Name(f)],
                    weight: fontdb::Weight::BOLD,
                    ..Default::default()
                })
            })
            .or_else(|| db.faces().next().map(|f| f.id))
            .context("no usable system font found")?;
        let (src, index) = db.face_source(id).context("font source")?;
        let bytes = match src {
            fontdb::Source::File(p) => std::fs::read(p)?,
            fontdb::Source::Binary(b) | fontdb::Source::SharedFile(_, b) => b.as_ref().as_ref().to_vec(),
        };
        let display = FontArc::new(ab_glyph::FontVec::try_from_vec_and_index(bytes, index).context("parsing font")?);
        Ok(Self { display })
    }
}

/// Word-wrap `text` to `max_w` pixels at `size`.
pub fn wrap(font: &FontArc, size: f32, text: &str, max_w: f32) -> Vec<String> {
    let sf = font.as_scaled(PxScale::from(size));
    let width = |s: &str| s.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum::<f32>();
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let cur = lines.last_mut().unwrap();
        let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if width(&candidate) > max_w && !cur.is_empty() {
            lines.push(word.to_string());
        } else {
            *cur = candidate;
        }
    }
    lines
}

pub fn line_width(font: &FontArc, size: f32, s: &str) -> f32 {
    let sf = font.as_scaled(PxScale::from(size));
    s.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum()
}

/// Draw one line of text with its left edge at `x` and baseline at `y`.
pub fn draw_line(pix: &mut Pixmap, font: &FontArc, size: f32, x: f32, y: f32, s: &str, color: Color) {
    let scale = PxScale::from(size);
    let sf = font.as_scaled(scale);
    let (w, h) = (pix.width() as i32, pix.height() as i32);
    let c = color.to_color_u8();
    let data = pix.data_mut();
    let mut pen = x;
    for ch in s.chars() {
        let gid = font.glyph_id(ch);
        let glyph = gid.with_scale_and_position(scale, ab_glyph::point(pen, y));
        pen += sf.h_advance(gid);
        let Some(outline) = font.outline_glyph(glyph) else { continue };
        let b = outline.px_bounds();
        outline.draw(|gx, gy, cov| {
            let px = b.min.x as i32 + gx as i32;
            let py = b.min.y as i32 + gy as i32;
            if px < 0 || py < 0 || px >= w || py >= h {
                return;
            }
            let i = ((py * w + px) * 4) as usize;
            // Premultiplied source-over, so it is correct on transparent frames too.
            let a = cov.clamp(0.0, 1.0) * (c.alpha() as f32 / 255.0);
            for (k, v) in [c.red(), c.green(), c.blue(), 255].into_iter().enumerate() {
                data[i + k] = (v as f32 * a + data[i + k] as f32 * (1.0 - a)).round() as u8;
            }
        });
    }
}

/// Text with a solid black outline of `stroke` px and a soft drop shadow.
#[allow(clippy::too_many_arguments)]
pub fn draw_outlined(pix: &mut Pixmap, font: &FontArc, size: f32, x: f32, y: f32, s: &str, color: Color, stroke: f32) {
    let shadow = Color::from_rgba8(0, 0, 0, 90);
    let off = stroke * 0.9;
    draw_line(pix, font, size, x + off, y + off * 1.4, s, shadow);
    let black = Color::BLACK;
    const DIRS: usize = 24;
    for k in 0..DIRS {
        let a = k as f32 / DIRS as f32 * std::f32::consts::TAU;
        draw_line(pix, font, size, x + a.cos() * stroke, y + a.sin() * stroke, s, black);
    }
    draw_line(pix, font, size, x, y, s, color);
}
