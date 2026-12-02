//! Spoken-word captions shared by the character scenes (`ww` word pops, `vw` line
//! captions), the duo/lecture end card (`fW`), and the mascot backdrop and
//! constants (`qz`, `_8`, `E8`, `P8`, `Rce`, `Fce`).

use std::f32::consts::PI;

use crate::Canvas;

use super::beats::{word_times, Beat};
use super::draw::{rgba, round_rect_path, scaled, with_alpha};
use super::frame::{logo, Frame, H, W};
use super::math::{clamp01, ease_out, ease_out_back, lerp, progress};
use super::text::{accent_words, family, fit_text, set_font, strip_stars, AccentWord, Fit};

/// `D8`: caption highlight colours by name (`caption_color` field).
pub const CAPTION_COLORS: [(&str, &str); 3] = [("yellow", "#FFE03D"), ("green", "#4ADE80"), ("white", "#FFFFFF")];

/// `caption_color` field → colour: `"accent"` = accent[1], a name from
/// [`CAPTION_COLORS`], default yellow.
pub fn caption_color(f: &Frame) -> String {
    let h = f.text("caption_color");
    if h == "accent" {
        return f.accent[1].to_string();
    }
    CAPTION_COLORS.iter().find(|(n, _)| *n == h).map_or("#FFE03D", |(_, c)| c).to_string()
}

/// `jde(words)`: group words into on-screen chunks: at most 3 words / 16 chars, and a
/// chunk ends after `.,!?;:`. Returns word indices.
pub fn word_chunks(words: &[&str]) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    let mut chars = 0usize;
    for (i, w) in words.iter().enumerate() {
        let n = w.chars().count();
        if !cur.is_empty() && (cur.len() >= 3 || chars + n > 16) {
            out.push(std::mem::take(&mut cur));
            chars = 0;
        }
        cur.push(i);
        chars += n + 1;
        if w.ends_with(['.', ',', '!', '?', ';', ':']) {
            out.push(std::mem::take(&mut cur));
            chars = 0;
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `B8(e, words, active, y, size, color, pop)`: meme-style caption block centred on
/// `y`: Montserrat 900, black outline (`size * 0.2`), wrapped at 920 px, the
/// `active` word in `color`, the block popping from 72% with [`ease_out_back`].
pub fn draw_caption_words(c: &mut Canvas, words: &[&str], active: Option<usize>, y: f32, size: f32, color: &str, pop: f32) {
    set_font(c, size, 900, family::MEME);
    let space = c.measure_text(" ");
    let mut rows: Vec<Vec<usize>> = vec![vec![]];
    let mut w = 0.0;
    for (i, word) in words.iter().enumerate() {
        let m = c.measure_text(word);
        if !rows.last().unwrap().is_empty() && w + space + m > 920.0 {
            rows.push(vec![]);
            w = 0.0;
        }
        w += if rows.last().unwrap().is_empty() { 0.0 } else { space } + m;
        rows.last_mut().unwrap().push(i);
    }
    let lh = size * 1.12;
    let top = y - rows.len() as f32 * lh / 2.0;
    scaled(c, lerp(0.72, 1.0, ease_out_back(pop)), W / 2.0, y, |c| {
        c.set_text_align_str("left");
        c.set_line_join("round");
        for (r, row) in rows.iter().enumerate() {
            let widths: Vec<f32> = row.iter().map(|&i| c.measure_text(words[i])).collect();
            let mut x = W / 2.0 - (widths.iter().sum::<f32>() + space * (row.len() as f32 - 1.0)) / 2.0;
            let by = top + r as f32 * lh + lh * 0.8;
            for (k, &i) in row.iter().enumerate() {
                c.set_line_width(size * 0.2);
                c.set_stroke_style("#000");
                c.stroke_text(words[i], x, by);
                c.set_fill_style(if Some(i) == active { color } else { "#FFFFFF" });
                c.fill_text(words[i], x, by);
                x += widths[k] + space;
            }
        }
    });
}

/// `ww(e, t, beat, local, y, color?)`: word-by-word captions of the beat headline
/// centred on `y` (`captions` field: `"words"` default chunks of ≤3 words, `"line"`
/// the whole line, `"off"`). Words light up as they are spoken (`wps` default 3.2).
pub fn word_captions(c: &mut Canvas, f: &Frame, beat: &Beat, local: f32, y: f32, color: Option<&str>) {
    let mode = {
        let m = f.text("captions");
        if m.is_empty() { "words".to_string() } else { m }
    };
    if mode == "off" {
        return;
    }
    let text = strip_stars(&beat.headline).trim().to_string();
    if text.is_empty() {
        return;
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let times = word_times(beat, &words, f.num("wps", 3.2));
    let color = color.map(String::from).unwrap_or_else(|| caption_color(f));
    let mut active = None;
    for (i, t) in times.iter().enumerate() {
        if local >= *t {
            active = Some(i);
        }
    }
    if mode == "line" {
        if local < times[0] - 0.05 {
            return;
        }
        let size = fit_text(c, &text, &Fit::new(920.0, 420.0, 86.0).max_lines(4).weight(900).family(family::MEME)).size;
        draw_caption_words(c, &words, active, y, size, &color, progress(local, times[0], 0.14));
        return;
    }
    let chunks = word_chunks(&words);
    let Some(m) = chunks
        .iter()
        .enumerate()
        .position(|(v, ch)| local >= times[ch[0]] && (v == chunks.len() - 1 || local < times[chunks[v + 1][0]]))
    else {
        return;
    };
    let g = &chunks[m];
    let shown: Vec<&str> = g.iter().map(|&i| words[i]).collect();
    let size = fit_text(c, &shown.join(" "), &Fit::new(900.0, 300.0, 112.0).max_lines(2).weight(900).family(family::MEME)).size;
    let act = active.and_then(|a| g.iter().position(|&i| i == a));
    draw_caption_words(c, &shown, act, y, size, &color, progress(local, times[g[0]], 0.12));
}

/// `mue(words, maxWords, maxChars)`: chunk accent words for line captions; a chunk
/// also ends after `.!?` (unless it is the last word).
pub fn line_chunks(words: &[AccentWord], max_words: usize, max_chars: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![vec![]];
    let mut chars = 0usize;
    for (r, a) in words.iter().enumerate() {
        let n = a.text.chars().count();
        let cur_len = out.last().unwrap().len();
        if cur_len > 0 && (cur_len >= max_words || chars + n > max_chars) {
            out.push(vec![]);
            chars = 0;
        }
        out.last_mut().unwrap().push(r);
        chars += n + 1;
        if a.text.ends_with(['.', '!', '?']) && r < words.len() - 1 {
            out.push(vec![]);
            chars = 0;
        }
    }
    out.into_iter().filter(|c| !c.is_empty()).collect()
}

/// `vw(e, t, beat, local, y, color)`: subtitle-style captions centred on `y`
/// (`captions` field: `"line"` default: Chakra 52/600, chunks of 4 words / 24 chars;
/// `"words"`: Montserrat 78/800, 3 words / 14 chars, popping in; `"off"`). The
/// spoken word (and in words mode the `*accent*` words) are drawn in `color`.
pub fn line_captions(c: &mut Canvas, f: &Frame, beat: &Beat, local: f32, y: f32, color: &str) {
    let mode = {
        let m = f.text("captions");
        if m.is_empty() { "line".to_string() } else { m }
    };
    if mode == "off" {
        return;
    }
    let words = accent_words(&beat.headline);
    if words.is_empty() {
        return;
    }
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    let times = word_times(beat, &texts, f.num("wps", 3.0));
    let mut cur = 0;
    for (i, t) in times.iter().enumerate() {
        if local >= *t {
            cur = i;
        }
    }
    let wm = mode == "words";
    let chunks = line_chunks(&words, if wm { 3 } else { 4 }, if wm { 14 } else { 24 });
    let chunk = chunks.iter().find(|ch| ch.contains(&cur)).unwrap_or(&chunks[0]).clone();
    let size = if wm { 78.0 } else { 52.0 };
    set_font(c, size, if wm { 800 } else { 600 }, if wm { family::MEME } else { family::SANS });
    let space = c.measure_text(" ");
    let widths: Vec<f32> = chunk.iter().map(|&i| c.measure_text(&words[i].text)).collect();
    let total = widths.iter().sum::<f32>() + space * (chunk.len() as f32 - 1.0);
    let fit = (940.0 / total).min(1.0);
    let since = local - times[chunk[0]];
    let pop = if wm { lerp(0.7, 1.0, ease_out_back(progress(since, 0.0, 0.18))) } else { 1.0 };
    c.save();
    c.translate(W / 2.0, y);
    c.scale(fit * pop, fit * pop);
    c.set_text_align_str("left");
    c.set_text_baseline_str("middle");
    c.set_line_join("round");
    let mut x = -total / 2.0;
    for (k, &i) in chunk.iter().enumerate() {
        let spoken = i == cur && local >= times[i];
        c.set_line_width(size * if wm { 0.2 } else { 0.16 });
        c.set_stroke_style("rgba(6,6,10,0.82)");
        c.stroke_text(&words[i].text, x, 0.0);
        c.set_fill_style(if spoken || (wm && words[i].accent) { color } else { "#FFFFFF" });
        c.fill_text(&words[i].text, x, 0.0);
        x += widths[k] + space;
    }
    c.restore();
    c.set_text_baseline_str("alphabetic");
}

/// `yue(e, text, y, size, color)`: one line centred on `y` where `*accent*` runs
/// (merged) sit in `color` pills with dark text; scaled down to fit 920 px.
pub fn accent_line(c: &mut Canvas, text: &str, y: f32, size: f32, color: &str) {
    let mut parts: Vec<AccentWord> = Vec::new();
    for w in accent_words(text) {
        match parts.last_mut() {
            Some(last) if w.accent && last.accent => {
                last.text.push(' ');
                last.text.push_str(&w.text);
            }
            _ => parts.push(w),
        }
    }
    set_font(c, size, 600, family::SANS);
    let space = c.measure_text(" ");
    let widths: Vec<f32> = parts.iter().map(|p| c.measure_text(&p.text) + if p.accent { 28.0 } else { 0.0 }).collect();
    let total = widths.iter().sum::<f32>() + space * (parts.len() as f32 - 1.0);
    let k = (920.0 / total).min(1.0);
    c.save();
    c.translate(W / 2.0, y);
    c.scale(k, k);
    c.set_text_align_str("left");
    c.set_text_baseline_str("middle");
    let mut x = -total / 2.0;
    for (i, p) in parts.iter().enumerate() {
        if p.accent {
            round_rect_path(c, x, -size * 0.66, widths[i], size * 1.3, 12.0);
            c.set_fill_style(color);
            c.fill();
            c.set_fill_style("#0B0B0F");
            c.fill_text(&p.text, x + 14.0, 2.0);
        } else {
            c.set_fill_style("rgba(255,255,255,0.88)");
            c.fill_text(&p.text, x, 2.0);
        }
        x += widths[i] + space;
    }
    c.restore();
    c.set_text_baseline_str("alphabetic");
}

/// `fW(e, t, beat, local, color)`: the closing card of the duo/lecture scenes:
/// dark veil, the logo in a glowing disc (when there is one), the headline (78 → 44
/// px, 3 lines), `a` as an [`accent_line`], `b` as small mono text.
pub fn closing_card(c: &mut Canvas, f: &Frame, beat: &Beat, local: f32, color: &str) {
    let a = ease_out(progress(local, 0.0, 0.45));
    with_alpha(c, a, |c| {
        c.set_fill_style("rgba(8,8,12,0.9)");
        c.fill_rect(0.0, 0.0, W, H);
    });
    let has_logo = f.logo.is_some();
    let r = if has_logo { 660.0 } else { 560.0 };
    if has_logo {
        let h = ease_out_back(progress(local, 0.1, 0.4));
        scaled(c, lerp(0.6, 1.0, h) * (1.0 + (local * 3.0).sin() * 0.02), W / 2.0, r, |c| {
            with_alpha(c, clamp01(h), |c| {
                c.set_fill_style(crate::canvas::radial_gradient(W / 2.0, r, 20.0, W / 2.0, r, 230.0, &[(0.0, &rgba(color, 0.22)), (1.0, &rgba(color, 0.03))]));
                c.begin_path();
                c.arc(W / 2.0, r, 230.0, 0.0, PI * 2.0, false);
                c.fill();
                logo(c, f, W / 2.0, r, 190.0);
            })
        });
    }
    let o = fit_text(c, &strip_stars(&beat.headline), &Fit::new(900.0, 330.0, 78.0).min(44.0).max_lines(3).weight(700).lh(1.16));
    let top = r + if has_logo { 280.0 } else { 60.0 };
    with_alpha(c, ease_out(progress(local, 0.25, 0.4)), |c| {
        set_font(c, o.size, 700, family::SANS);
        c.set_text_align_str("center");
        c.set_fill_style("#FFFFFF");
        for (i, l) in o.lines.iter().enumerate() {
            c.fill_text(l, W / 2.0, top + o.lh * (i as f32 + 0.8));
        }
    });
    let below = top + o.lines.len() as f32 * o.lh + 90.0;
    if !beat.a.is_empty() {
        with_alpha(c, ease_out(progress(local, 0.55, 0.4)), |c| accent_line(c, &beat.a, below, 44.0, color));
    }
    if !beat.b.is_empty() {
        with_alpha(c, ease_out(progress(local, 0.8, 0.4)), |c| {
            set_font(c, 30.0, 500, family::MONO);
            c.set_text_align_str("center");
            c.set_fill_style("rgba(255,255,255,0.55)");
            c.fill_text(&beat.b, W / 2.0, below + 92.0);
        });
    }
}

// ───────────────────────────── mascot ─────────────────────────────

/// `_8`: cartoon backdrop colours, cycled per beat.
pub const MASCOT_BACKDROPS: [&str; 5] = ["#FFC83D", "#4CC9F0", "#FF6B9A", "#8BE07A", "#B79CFF"];
/// `E8`: the mascot's sideways position per beat (−1..1 of the frame).
pub const MASCOT_SIDES: [f32; 5] = [0.0, -0.55, 0.55, -0.3, 0.3];
/// `P8`: camera zoom-in per character action.
pub const ACTION_ZOOM: [(&str, f32); 11] = [
    ("talk", 0.45), ("point", 0.1), ("present", 0.2), ("shrug", 0.3), ("shock", 0.65), ("cheer", 0.0), ("think", 0.6),
    ("wave", 0.2), ("facepalm", 0.55), ("sad", 0.45), ("laugh", 0.4),
];
/// `Ice`: mascot head size used by the story layouts.
pub const MASCOT_SIZE: f32 = 340.0;

/// `P8[action]` (0 when unknown).
pub fn action_zoom(action: &str) -> f32 {
    ACTION_ZOOM.iter().find(|(a, _)| *a == action).map_or(0.0, |(_, z)| *z)
}

/// `Fce(fields)`: `art` field → `"cartoon" | "ps2" | "3d" | "flat"`.
pub fn art_style(f: &Frame) -> &'static str {
    match f.text("art").as_str() {
        "cartoon" => "cartoon",
        "ps2" => "ps2",
        "3d" => "3d",
        _ => "flat",
    }
}

/// `Rce(fields)`: `char_color` field when it is `#rrggbb`, else `#8B5CF6`.
pub fn character_color(f: &Frame) -> String {
    let s = f.text("char_color");
    if s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()) { s } else { "#8B5CF6".into() }
}

/// `qz(e, t, art, beatIndex)`: the backdrop behind the mascot: cartoon = flat colour
/// with 18 slowly turning rays and a corner halftone; 3d = lilac gradient with a
/// floor glow; otherwise black.
pub fn mascot_backdrop(c: &mut Canvas, t: f32, art: &str, beat_index: usize) {
    if art == "cartoon" {
        c.set_fill_style(MASCOT_BACKDROPS[beat_index % MASCOT_BACKDROPS.len()]);
        c.fill_rect(0.0, 0.0, W, H);
        let (cx, cy) = (W / 2.0, H * 0.56);
        let n = 18;
        let turn = t * 0.12;
        c.save();
        c.set_fill_style("rgba(255,255,255,0.2)");
        for h in 0..n {
            let u = turn + h as f32 / n as f32 * PI * 2.0;
            let v = u + PI / n as f32;
            c.begin_path();
            c.move_to(cx, cy);
            c.line_to(cx + u.cos() * 2400.0, cy + u.sin() * 2400.0);
            c.line_to(cx + v.cos() * 2400.0, cy + v.sin() * 2400.0);
            c.close_path();
            c.fill();
        }
        c.set_fill_style("rgba(0,0,0,0.09)");
        let step = 34.0;
        let mut y = 0.0;
        while y < H {
            let mut x = if (y / step) as i32 % 2 != 0 { step / 2.0 } else { 0.0 };
            while x < W {
                let d = x.hypot(y).min((W - x).hypot(H - y)) / 900.0;
                let r = (1.0 - d.min(1.0)) * 9.0;
                if r >= 0.8 {
                    c.begin_path();
                    c.arc(x, y, r, 0.0, PI * 2.0, false);
                    c.fill();
                }
                x += step;
            }
            y += step;
        }
        c.restore();
        return;
    }
    if art == "3d" {
        c.set_fill_style(crate::canvas::linear_gradient(0.0, 0.0, 0.0, H, &[(0.0, "#F6F3FF"), (0.62, "#E4DDF7"), (1.0, "#CFC5EE")]));
        c.fill_rect(0.0, 0.0, W, H);
        c.set_fill_style(crate::canvas::radial_gradient(W / 2.0, H * 0.8, 40.0, W / 2.0, H * 0.8, 700.0, &[(0.0, "rgba(255,255,255,0.75)"), (1.0, "rgba(255,255,255,0)")]));
        c.fill_rect(0.0, 0.0, W, H);
        return;
    }
    c.set_fill_style("#000");
    c.fill_rect(0.0, 0.0, W, H);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks() {
        let w = ["one", "two", "three", "four.", "five"];
        assert_eq!(word_chunks(&w), vec![vec![0, 1, 2], vec![3], vec![4]]);
        assert_eq!(word_chunks(&["supercalifragilistic", "x"]), vec![vec![0], vec![1]]);
        let aw = accent_words("Hi there. How are you doing today friend");
        let ch = line_chunks(&aw, 4, 24);
        assert_eq!(ch[0], vec![0, 1]);
        assert_eq!(ch.iter().map(|c| c.len()).sum::<usize>(), aw.len());
        assert_eq!(action_zoom("shock"), 0.65);
    }
}
