use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

use crate::{text, Canvas, FrameCtx, Preset};

/// Word-by-word captions in the style top Shorts use: two or three words at a
/// time, thick outline, the spoken word pops and turns yellow; `*marked*` words
/// stay green. Draws a slow gradient underneath when there is no background clip.
pub struct Captions;

const BG_TOP: (u8, u8, u8) = (14, 10, 28);
const BG_BOTTOM: (u8, u8, u8) = (52, 22, 92);
const MAX_CHUNK_WORDS: usize = 3;
const MAX_CHUNK_CHARS: usize = 16;

fn active_color() -> Color { Color::from_rgba8(255, 221, 0, 255) }
fn marked_color() -> Color { Color::from_rgba8(80, 255, 140, 255) }

fn gradient(ctx: &FrameCtx, pix: &mut Pixmap) {
    let (w, h) = (ctx.width as f32, ctx.height as f32);
    let bands = 48;
    let drift = (ctx.t * 0.3).sin() * 0.15;
    for i in 0..bands {
        let f = (i as f32 / bands as f32 + drift).clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * f) as u8;
        let mut paint = Paint::default();
        paint.set_color_rgba8(mix(BG_TOP.0, BG_BOTTOM.0), mix(BG_TOP.1, BG_BOTTOM.1), mix(BG_TOP.2, BG_BOTTOM.2), 255);
        if let Some(r) = Rect::from_xywh(0.0, h * i as f32 / bands as f32, w, h / bands as f32 + 1.0) {
            pix.fill_rect(r, &paint, Transform::identity(), None);
        }
    }
}

/// Break one line's words into on-screen chunks; returns (start, end) index ranges.
fn chunks(words: &[&crate::Word]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = 0;
    for (i, w) in words.iter().enumerate() {
        let n = w.text.chars().count();
        let ends_sentence = w.text.ends_with(['.', '!', '?', ',', ':', ';']);
        if i > start && (i - start >= MAX_CHUNK_WORDS || chars + n > MAX_CHUNK_CHARS) {
            out.push((start, i));
            start = i;
            chars = 0;
        }
        chars += n + 1;
        if ends_sentence {
            out.push((start, i + 1));
            start = i + 1;
            chars = 0;
        }
    }
    if start < words.len() {
        out.push((start, words.len()));
    }
    out
}

impl Preset for Captions {
    /// No effect cues; a soft ambient bed that dips under each spoken line.
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::words_plan(ctx, "ambient", 0.35)
    }
    fn id(&self) -> &'static str { "captions" }
    fn name(&self) -> &'static str { "Captions" }

    fn about(&self) -> &'static str { "Word-by-word captions over your footage or a gradient, timed to the voice." }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let pix = &mut c.pix;
        if !ctx.transparent {
            gradient(ctx, pix);
        }
        let t = ctx.t;
        // Current word: the last one that has started, held until the next starts.
        let Some(cur) = ctx.words.iter().rposition(|w| w.start <= t) else { return };
        let line = ctx.words[cur].line;
        let line_words: Vec<&crate::Word> = ctx.words.iter().filter(|w| w.line == line).collect();
        let first_idx = ctx.words.iter().position(|w| w.line == line).unwrap_or(0);
        let local = cur - first_idx;
        // Hide captions during long silences after a line ends.
        if t > ctx.words[cur].end + 0.6 && ctx.words.get(cur + 1).is_some_and(|n| n.line != line) {
            return;
        }
        let Some(&(a, b)) = chunks(&line_words).iter().find(|(a, b)| local >= *a && local < *b) else { return };

        let (w, h) = (ctx.width as f32, ctx.height as f32);
        let font = &ctx.fonts.display;
        let base = w * 0.105;
        let chunk_start = line_words[a].start;
        // Chunk entrance: quick 90%→100% scale.
        let enter = ((t - chunk_start) / 0.12).clamp(0.0, 1.0);
        let size = base * (0.9 + 0.1 * enter);
        let space = text::line_width(font, size, " ");

        let words: Vec<(String, f32, Color)> = (a..b)
            .map(|i| {
                let wd = line_words[i];
                let active = i == local;
                let pop = if active { 1.0 + 0.12 * (1.0 - ((t - wd.start) / 0.15).clamp(0.0, 1.0)) } else { 1.0 };
                let color = if active { active_color() } else if wd.highlight { marked_color() } else { Color::WHITE };
                let clean: String = wd.text.trim_matches(|c: char| c == '*').to_uppercase();
                (clean, size * pop, color)
            })
            .collect();

        // Wrap the chunk onto at most two rows.
        let max_w = w * 0.86;
        let mut rows: Vec<Vec<usize>> = vec![vec![]];
        let mut row_w = 0.0;
        for (i, (s, sz, _)) in words.iter().enumerate() {
            let ww = text::line_width(font, *sz, s);
            if row_w + ww > max_w && !rows.last().unwrap().is_empty() {
                rows.push(vec![]);
                row_w = 0.0;
            }
            rows.last_mut().unwrap().push(i);
            row_w += ww + space;
        }

        let lh = size * 1.12;
        let center_y = h * 0.62;
        let mut y = center_y - lh * (rows.len() as f32 - 1.0) / 2.0 + size * 0.35;
        let stroke = (size * 0.085).max(3.0);
        for row in rows {
            let total: f32 = row.iter().map(|&i| text::line_width(font, words[i].1, &words[i].0)).sum::<f32>()
                + space * (row.len().saturating_sub(1)) as f32;
            let mut x = (w - total) / 2.0;
            for &i in &row {
                let (s, sz, color) = &words[i];
                text::draw_outlined(pix, font, *sz, x, y, s, *color, stroke);
                x += text::line_width(font, *sz, s) + space;
            }
            y += lh;
        }
    }
}
