//! Fonts, wrapping, fitting and drawing text (`Ae`, `Me`, `Cy`, `Xt`, `Gi`, `sf`, `zl`...).

use crate::Canvas;

use super::math::{clamp01, ease_out};

/// `Ae`: the CSS font stacks every scene uses. Pass them as `family` to [`set_font`].
pub mod family {
    /// `Ae.sans` (default): Chakra Petch.
    pub const SANS: &str = "\"Chakra Petch\", Inter, system-ui, sans-serif";
    /// `Ae.mono`: JetBrains Mono.
    pub const MONO: &str = "\"JetBrains Mono\", ui-monospace, monospace";
    /// `Ae.pixel`: Press Start 2P.
    pub const PIXEL: &str = "\"Press Start 2P\", monospace";
    /// `Ae.meme`: Montserrat (600/800/900 bundled).
    pub const MEME: &str = "Montserrat, \"Arial Black\", Arial, sans-serif";
    /// `Ae.impact`: Anton.
    pub const IMPACT: &str = "Anton, Impact, \"Arial Black\", sans-serif";
    /// `Ae.board`: Arial-ish (falls back to Montserrat, the closest bundled face).
    pub const BOARD: &str = "Arial, Helvetica, sans-serif";
}

/// `Me(e, size, weight = 700, family = Ae.sans)`: `ctx.font = "<weight> <round(size)>px <family>"`.
pub fn set_font(c: &mut Canvas, size: f32, weight: u16, family: &str) {
    c.set_font(&format!("{} {}px {}", weight, js_round(size), family));
}

/// [`set_font`] with the JS defaults (weight 700, [`family::SANS`]).
pub fn set_font_bold(c: &mut Canvas, size: f32) {
    set_font(c, size, 700, family::SANS);
}

/// `Math.round` (rounds .5 up, also for negatives).
#[inline]
pub fn js_round(x: f32) -> f32 {
    (x + 0.5).floor()
}

/// `Cy(e, text, maxW)`: greedy word wrap with the current font. `\n` starts a new
/// line, blank input lines stay as `""`, and a word wider than `max_w` is broken
/// between characters.
pub fn wrap_text(c: &Canvas, text: &str, max_w: f32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        if para.trim().is_empty() {
            out.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in para.split_whitespace() {
            let cand = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if c.measure_text(&cand) <= max_w {
                line = cand;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            if c.measure_text(word) <= max_w {
                line = word.to_string();
                continue;
            }
            let mut piece = String::new();
            for ch in word.chars() {
                let mut next = piece.clone();
                next.push(ch);
                if c.measure_text(&next) > max_w && !piece.is_empty() {
                    out.push(std::mem::replace(&mut piece, ch.to_string()));
                } else {
                    piece = next;
                }
            }
            line = piece;
        }
        out.push(line);
    }
    out
}

/// Options of [`fit_text`] (the JS `{maxW, maxH, max, min, maxLines, weight, family, lh}`).
#[derive(Clone, Debug)]
pub struct Fit<'a> {
    pub max_w: f32,
    pub max_h: f32,
    /// Starting (largest) size.
    pub max: f32,
    /// Smallest size (JS default 28).
    pub min: f32,
    pub max_lines: Option<usize>,
    /// JS default 700.
    pub weight: u16,
    /// JS default [`family::SANS`].
    pub family: &'a str,
    /// Line height factor (JS default 1.08).
    pub lh: f32,
}

impl Default for Fit<'_> {
    fn default() -> Self {
        Fit { max_w: 900.0, max_h: 200.0, max: 64.0, min: 28.0, max_lines: None, weight: 700, family: family::SANS, lh: 1.08 }
    }
}

impl<'a> Fit<'a> {
    /// `{maxW, maxH, max}` with the other options at their JS defaults.
    pub fn new(max_w: f32, max_h: f32, max: f32) -> Self {
        Fit { max_w, max_h, max, ..Default::default() }
    }
    pub fn min(mut self, v: f32) -> Self { self.min = v; self }
    pub fn max_lines(mut self, v: usize) -> Self { self.max_lines = Some(v); self }
    pub fn weight(mut self, v: u16) -> Self { self.weight = v; self }
    pub fn family(mut self, v: &'a str) -> Self { self.family = v; self }
    pub fn lh(mut self, v: f32) -> Self { self.lh = v; self }
}

/// Result of [`fit_text`]: font size, wrapped lines and line height in px.
#[derive(Clone, Debug, PartialEq)]
pub struct Fitted {
    pub size: f32,
    pub lines: Vec<String>,
    /// Line height in px (`size * opts.lh`).
    pub lh: f32,
}

/// `Xt(e, text, opts)`: shrink the font (×0.93 per step, floored, never below `min`)
/// until the wrapped text fits `max_w × max_h` and `max_lines`. Leaves the font set
/// on the canvas at the returned size.
pub fn fit_text(c: &mut Canvas, text: &str, o: &Fit) -> Fitted {
    let mut size = o.max;
    loop {
        set_font(c, size, o.weight, o.family);
        let lines = wrap_text(c, text, o.max_w);
        let lines_ok = o.max_lines.is_none_or(|m| lines.len() <= m);
        if (lines_ok && lines.len() as f32 * size * o.lh <= o.max_h) || size <= o.min {
            return Fitted { size, lines, lh: size * o.lh };
        }
        size = o.min.max((size * 0.93).floor());
    }
}

/// Options of [`draw_lines`] (`{align, fill, glow, shadow}`).
#[derive(Clone, Debug, Default)]
pub struct Lines {
    /// `"left" | "center" | "right"`; JS default `"center"`.
    pub align: Option<&'static str>,
    /// Fill style; default white.
    pub fill: Option<crate::canvas::Style>,
    /// Glow colour: shadowBlur 36 in this colour.
    pub glow: Option<String>,
    /// Soft drop shadow (rgba(0,0,0,0.6), blur 18, y 4). Ignored when `glow` is set.
    pub shadow: bool,
}

impl Lines {
    pub fn fill(s: impl Into<crate::canvas::Style>) -> Self { Lines { fill: Some(s.into()), ..Default::default() } }
    pub fn with_glow(mut self, g: impl Into<String>) -> Self { self.glow = Some(g.into()); self }
    pub fn with_shadow(mut self) -> Self { self.shadow = true; self }
    pub fn align(mut self, a: &'static str) -> Self { self.align = Some(a); self }
}

/// `Gi(e, lines, x, top, lh, opts)`: draw lines with baselines at
/// `top + lh * (i + 0.82)`. Sets textAlign, alphabetic baseline and fillStyle (left
/// set afterwards, as in JS). Returns the bottom `top + lh * lines.len()`.
pub fn draw_lines(c: &mut Canvas, lines: &[String], x: f32, top: f32, lh: f32, o: &Lines) -> f32 {
    c.set_text_align_str(o.align.unwrap_or("center"));
    c.set_text_baseline_str("alphabetic");
    c.set_fill_style(o.fill.clone().unwrap_or_else(|| "#FFFFFF".into()));
    for (i, line) in lines.iter().enumerate() {
        let y = top + lh * (i as f32 + 0.82);
        if let Some(glow) = &o.glow {
            c.save();
            c.set_shadow_color(glow);
            c.set_shadow_blur(36.0);
            c.fill_text(line, x, y);
            c.restore();
        } else if o.shadow {
            c.save();
            c.set_shadow_color("rgba(0,0,0,0.6)");
            c.set_shadow_blur(18.0);
            c.set_shadow_offset(0.0, 4.0);
            c.fill_text(line, x, y);
            c.restore();
        } else {
            c.fill_text(line, x, y);
        }
    }
    top + lh * lines.len() as f32
}

/// `sf(text, p)`: count up the first number in `text` to `p` of its value with
/// [`ease_out`] (`p` clamped). Keeps the prefix/suffix, the decimals and (when the
/// number had commas) en-US thousands separators: `sf("$1,250.5M", 0.5)` → `"$1,093.9M"`.
pub fn count_up(text: &str, p: f32) -> String {
    let Some((pre, num, post)) = split_first_number(text) else { return text.to_string() };
    let Ok(v) = num.replace(',', "").parse::<f64>() else { return text.to_string() };
    let decimals = num.split('.').nth(1).map_or(0, |d| d.len());
    let x = v * ease_out(clamp01(p)) as f64;
    let mut s = to_fixed(x, decimals);
    if num.contains(',') {
        s = group_thousands(&s);
    }
    format!("{pre}{s}{post}")
}

/// JS `Number.prototype.toFixed` (round half away from zero on the decimal value).
pub fn to_fixed(x: f64, decimals: usize) -> String {
    let k = 10f64.powi(decimals as i32);
    let r = (x * k).abs().round() / k * x.signum();
    let s = format!("{:.*}", decimals, r);
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') { s[1..].to_string() } else { s }
}

/// en-US grouping of a plain decimal string: `"1234567.5"` → `"1,234,567.5"`.
pub fn group_thousands(s: &str) -> String {
    let (sign, body) = if let Some(b) = s.strip_prefix('-') { ("-", b) } else { ("", s) };
    let (int, frac) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body, None),
    };
    let mut out = String::new();
    for (i, ch) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    match frac {
        Some(f) => format!("{sign}{out}.{f}"),
        None => format!("{sign}{out}"),
    }
}

/// `Math.round(v).toLocaleString("en-US")`.
pub fn locale_int(v: f64) -> String {
    group_thousands(&format!("{}", (v + 0.5).floor() as i64))
}

/// Regex `^(.*?)(\d[\d,]*(?:\.\d+)?)(.*)$` as (prefix, number, suffix).
pub fn split_first_number(text: &str) -> Option<(&str, &str, &str)> {
    let b = text.as_bytes();
    let start = b.iter().position(|c| c.is_ascii_digit())?;
    let mut end = start + 1;
    while end < b.len() && (b[end].is_ascii_digit() || b[end] == b',') {
        end += 1;
    }
    if end + 1 < b.len() && b[end] == b'.' && b[end + 1].is_ascii_digit() {
        end += 2;
        while end < b.len() && b[end].is_ascii_digit() {
            end += 1;
        }
    }
    Some((&text[..start], &text[start..end], &text[end..]))
}

/// `Q_(s)`: remove the `*accent*` markers.
pub fn strip_stars(s: &str) -> String {
    s.replace('*', "")
}

/// `Em(s)`: a leading ASCII minus becomes a real minus sign (`−`).
pub fn real_minus(s: &str) -> String {
    match s.strip_prefix('-') {
        Some(rest) => format!("−{rest}"),
        None => s.to_string(),
    }
}

/// `or(s)`: split on `;`, trim, drop empties.
pub fn split_semi(s: &str) -> Vec<String> {
    s.split(';').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect()
}

/// `W2(s)`: loose number parse: unicode minus/en dash → `-`, every other
/// non-`[0-9.-]` character dropped, `0` when that fails.
pub fn loose_number(s: &str) -> f32 {
    let t: String = s.replace(['−', '–'], "-").chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    let v: f32 = t.parse().unwrap_or(0.0);
    if v.is_finite() { v } else { 0.0 }
}

/// One word of an accent-marked line.
#[derive(Clone, Debug, PartialEq)]
pub struct AccentWord {
    pub text: String,
    /// The word was inside `*...*`.
    pub accent: bool,
}

/// `zl(line)`: split on whitespace into words, tracking `*accent*` spans (which can
/// cover several words). The stars are removed.
pub fn accent_words(line: &str) -> Vec<AccentWord> {
    let mut out = Vec::new();
    let mut on = false;
    for word in line.split_whitespace() {
        let mut text = String::new();
        let mut acc = on;
        for ch in word.chars() {
            if ch == '*' {
                on = !on;
                if text.is_empty() {
                    acc = on;
                } else if on {
                    acc = true;
                }
                continue;
            }
            text.push(ch);
        }
        if !text.is_empty() {
            out.push(AccentWord { text, accent: acc || on });
        }
    }
    out
}

/// Word rows from [`fit_words`].
#[derive(Clone, Debug)]
pub struct FittedWords {
    pub size: f32,
    pub rows: Vec<Vec<AccentWord>>,
}

/// `Kz(e, words, maxW, max, min, maxLines, weight, family)`: shrink (×0.94, floored)
/// from `max` until the words wrap into at most `max_lines` rows of `max_w` (or the
/// size reaches `min`). `Hce(e, words, maxW)` is `fit_words(c, words, maxW, 66.0, 40.0, 3, 600, SANS)`.
#[allow(clippy::too_many_arguments)]
pub fn fit_words(c: &mut Canvas, words: &[AccentWord], max_w: f32, max: f32, min: f32, max_lines: usize, weight: u16, fam: &str) -> FittedWords {
    let mut size = max;
    loop {
        set_font(c, size, weight, fam);
        let space = c.measure_text(" ");
        let mut rows: Vec<Vec<AccentWord>> = vec![vec![]];
        let mut w = 0.0;
        for word in words {
            let ww = c.measure_text(&word.text);
            if !rows.last().unwrap().is_empty() && w + space + ww > max_w {
                rows.push(vec![]);
                w = 0.0;
            }
            w += if rows.last().unwrap().is_empty() { 0.0 } else { space } + ww;
            rows.last_mut().unwrap().push(word.clone());
        }
        if rows.len() <= max_lines || size <= min {
            return FittedWords { size, rows };
        }
        size = (size * 0.94).floor();
    }
}

/// `Hce(e, words, maxW)`: story headline fit (66 → 40 px, 3 rows, weight 600).
pub fn fit_headline_words(c: &mut Canvas, words: &[AccentWord], max_w: f32) -> FittedWords {
    fit_words(c, words, max_w, 66.0, 40.0, 3, 600, family::SANS)
}

/// The text measured with the current font plus letter spacing (`measureText(s).width`).
pub fn width(c: &Canvas, s: &str) -> f32 {
    c.measure_text(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_up_formats() {
        assert_eq!(count_up("no digits", 0.5), "no digits");
        assert_eq!(count_up("$100K", 1.0), "$100K");
        assert_eq!(count_up("$100K", 0.0), "$0K");
        assert_eq!(count_up("$100K", 0.5), "$88K"); // 100 * 0.875 = 87.5 → toFixed(0) = 88
        assert_eq!(count_up("9.3M trades", 1.0), "9.3M trades");
        assert_eq!(count_up("1,250,000 users", 1.0), "1,250,000 users");
        assert_eq!(count_up("1,250.50", 1.0), "1,250.50");
        assert_eq!(count_up("-14.3%", 1.0), "-14.3%");
        assert_eq!(count_up("x", 2.0), "x");
    }

    #[test]
    fn number_helpers() {
        assert_eq!(group_thousands("1234567.25"), "1,234,567.25");
        assert_eq!(group_thousands("-1234"), "-1,234");
        assert_eq!(group_thousands("999"), "999");
        assert_eq!(locale_int(41.5), "42");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(-0.04, 1), "0.0");
        assert_eq!(split_first_number("abc 12,3.45x"), Some(("abc ", "12,3.45", "x")));
        assert_eq!(real_minus("-9.4%"), "−9.4%");
        assert_eq!(loose_number("−9.9%"), -9.9);
        assert_eq!(loose_number("abc"), 0.0);
        assert_eq!(split_semi(" a; ;b ;"), vec!["a", "b"]);
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
    }

    #[test]
    fn accents() {
        let w = accent_words("copy the *smart money*. We *tested* it");
        let acc: Vec<bool> = w.iter().map(|x| x.accent).collect();
        assert_eq!(w.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["copy", "the", "smart", "money.", "We", "tested", "it"]);
        assert_eq!(acc, [false, false, true, true, false, true, false]);
        assert!(accent_words("  ").is_empty());
        assert_eq!(accent_words("**").len(), 0);
    }

    #[test]
    fn wrap_and_fit() {
        let mut c = Canvas::new(10, 10);
        set_font(&mut c, 40.0, 700, family::SANS);
        let w = c.measure_text("hello world");
        assert_eq!(wrap_text(&c, "hello world", w + 1.0), vec!["hello world"]);
        assert_eq!(wrap_text(&c, "hello world", w - 1.0), vec!["hello", "world"]);
        assert_eq!(wrap_text(&c, "a\n\nb", 1000.0), vec!["a", "", "b"]);
        // a long word is broken between characters
        let broken = wrap_text(&c, "abcdefghijklmnop", c.measure_text("abcde"));
        assert!(broken.len() > 2 && broken.concat() == "abcdefghijklmnop");

        let f = fit_text(&mut c, "short", &Fit::new(900.0, 200.0, 120.0).max_lines(1));
        assert_eq!(f.size, 120.0);
        assert_eq!(f.lines, vec!["short"]);
        assert!((f.lh - 120.0 * 1.08).abs() < 1e-3);
        // too long for one line: shrinks by floor(x * 0.93) steps
        let g = fit_text(&mut c, "a much longer headline that needs to shrink", &Fit::new(400.0, 100.0, 120.0).max_lines(1));
        let mut s = 120.0f32;
        let mut sizes = vec![s];
        while s > 28.0 {
            s = 28f32.max((s * 0.93).floor());
            sizes.push(s);
        }
        assert!(sizes.contains(&g.size));
        assert!(g.size < 120.0);
        // floor at min
        let h = fit_text(&mut c, "x x x x x x x x x x x x x x x x x x", &Fit::new(10.0, 10.0, 60.0).min(30.0));
        assert_eq!(h.size, 30.0);
    }

    #[test]
    fn word_fit() {
        let mut c = Canvas::new(10, 10);
        let words = accent_words("one two three four five six seven eight nine ten eleven twelve");
        let f = fit_headline_words(&mut c, &words, 400.0);
        assert!(f.rows.len() <= 3 || f.size <= 40.0);
        assert_eq!(f.rows.iter().map(|r| r.len()).sum::<usize>(), words.len());
    }
}
