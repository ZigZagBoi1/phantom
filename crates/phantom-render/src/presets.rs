//! Built-in presets. Each lives in its own type; register new ones in [`all`].

use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

use crate::{active_line, text, FrameCtx, Preset};

pub fn all() -> Vec<Box<dyn Preset>> {
    vec![Box::new(Captions)]
}

pub fn by_id(id: &str) -> Option<Box<dyn Preset>> {
    all().into_iter().find(|p| p.id() == id)
}

/// Big centred captions on a slow gradient, one script line at a time.
/// `*word*` in a line is drawn in the highlight colour.
pub struct Captions;

const BG_TOP: (u8, u8, u8) = (14, 10, 28);
const BG_BOTTOM: (u8, u8, u8) = (52, 22, 92);
fn highlight() -> Color { Color::from_rgba8(255, 214, 10, 255) }

impl Preset for Captions {
    fn id(&self) -> &'static str { "captions" }
    fn name(&self) -> &'static str { "Captions" }

    fn draw(&self, ctx: &FrameCtx, pix: &mut Pixmap) {
        let (w, h) = (ctx.width as f32, ctx.height as f32);
        // Vertical gradient in 32 bands, drifting slowly with time.
        let bands = 32;
        let drift = (ctx.t * 0.3).sin() * 0.15;
        for i in 0..bands {
            let f = (i as f32 / bands as f32 + drift).clamp(0.0, 1.0);
            let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * f) as u8;
            let mut paint = Paint::default();
            paint.set_color_rgba8(mix(BG_TOP.0, BG_BOTTOM.0), mix(BG_TOP.1, BG_BOTTOM.1), mix(BG_TOP.2, BG_BOTTOM.2), 255);
            let y0 = h * i as f32 / bands as f32;
            if let Some(r) = Rect::from_xywh(0.0, y0, w, h / bands as f32 + 1.0) {
                pix.fill_rect(r, &paint, Transform::identity(), None);
            }
        }

        let Some(idx) = active_line(ctx.reel, ctx.t) else { return };
        let line = &ctx.reel.script[idx];
        let since = ctx.t - line.seconds;
        // Pop-in: scale from 85% to 100% over 0.18s.
        let pop = (since / 0.18).clamp(0.0, 1.0);
        let size = 110.0 * (0.85 + 0.15 * pop);
        let font = &ctx.fonts.display;
        let plain = line.text.replace('*', "");
        let rows = text::wrap(font, size, &plain.to_uppercase(), w - 160.0);
        let lh = size * 1.1;
        let mut y = h / 2.0 - lh * rows.len() as f32 / 2.0 + size;
        let highlighted: Vec<String> = line
            .text
            .split('*')
            .enumerate()
            .filter(|(i, _)| i % 2 == 1)
            .flat_map(|(_, s)| s.split_whitespace().map(|w| w.to_uppercase()).collect::<Vec<_>>())
            .collect();
        for row in rows {
            let mut x = (w - text::line_width(font, size, &row)) / 2.0;
            for (i, word) in row.split(' ').enumerate() {
                let token = if i == 0 { word.to_string() } else { format!(" {word}") };
                let color = if highlighted.iter().any(|h| h == word) { highlight() } else { Color::WHITE };
                // Drop shadow, then the word.
                text::draw_line(pix, font, size, x + 5.0, y + 6.0, &token, Color::from_rgba8(0, 0, 0, 160));
                text::draw_line(pix, font, size, x, y, &token, color);
                x += text::line_width(font, size, &token);
            }
            y += lh;
        }
    }
}
