//! Story beat visuals: `X_` ([`draw_visual`]) and every visual it dispatches to
//! (title, number, chart, flow, dots, wallet, follow, bars, wallets, lag, steps,
//! card, cta, poll, stamp, coin, tier, chat, screen, crosshair, radar), plus the
//! story theme (`Iy`/`X4`), backgrounds (`zce`, `Wce`, `$ce`), headline (`Vce`,
//! `Gce`), kicker (`qce`) and the shared visual pieces (`Ux`, `zx`, `_o`, `Y_`).
//!
//! Visual functions take `(c, frame, theme, beat, local, appear)`: `local` is the
//! seconds into the beat (as passed by [`draw_visual`]), `appear` the 0..1 entrance.

use std::f32::consts::PI;

use tiny_skia::Pixmap;

use crate::canvas::{linear_gradient, radial_gradient, Style};
use crate::Canvas;

use super::beats::{chat_message_times, chat_messages, parse_zoom, poll_countdown_start, Beat, ChatMessage, POLL_STEP};
use super::draw::{burst, cursor, gradient, rgba, round_rect_path, scaled, with_alpha};
use super::frame::{app_background, logo, Frame, H, W};
use super::math::{clamp01, ease_in_out, ease_out, ease_out_back, hash01_b, lerp, progress};
use super::text::{
    accent_words, count_up, family, fit_headline_words, fit_text, draw_lines, locale_int, loose_number, real_minus, set_font,
    split_semi, to_fixed, AccentWord, Fit, Lines,
};

/// `Sn`: centre line of the beat visuals.
pub const VISUAL_Y: f32 = 1010.0;
/// `Oce`: kicker baseline.
pub const KICKER_Y: f32 = 292.0;
/// `Uce`: headline top.
pub const HEADLINE_Y: f32 = 340.0;

/// Story colour theme (`Iy` dark / `X4` light).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoryTheme {
    pub light: bool,
    pub ink: &'static str,
    pub sub: &'static str,
    pub panel: &'static str,
    pub stroke: &'static str,
    pub track: &'static str,
    pub pos: &'static str,
    pub neg: &'static str,
    pub blue: &'static str,
}

/// `Iy`: dark story theme.
pub const STORY_DARK: StoryTheme = StoryTheme {
    light: false,
    ink: "#FFFFFF",
    sub: "rgba(255,255,255,0.62)",
    panel: "rgba(22,22,30,0.95)",
    stroke: "rgba(255,255,255,0.12)",
    track: "rgba(255,255,255,0.1)",
    pos: "#22C55E",
    neg: "#F43F5E",
    blue: "#3B82F6",
};

/// `X4`: light story theme.
pub const STORY_LIGHT: StoryTheme = StoryTheme {
    light: true,
    ink: "#0B0B0F",
    sub: "rgba(11,11,15,0.55)",
    panel: "#FFFFFF",
    stroke: "rgba(0,0,0,0.08)",
    track: "rgba(0,0,0,0.08)",
    pos: "#16A34A",
    neg: "#E11D48",
    blue: "#2563EB",
};

/// `light ? X4 : Iy`.
pub fn story_theme(light: bool) -> StoryTheme {
    if light { STORY_LIGHT } else { STORY_DARK }
}

// ───────────────────────────── timing constants (49500–49620) ─────────────────────────────

/// `cU`: wallet rows start revealing values.
pub const WALLET_REVEAL_START: f32 = 0.9;
/// `dU`: delay between wallet rows.
pub const WALLET_REVEAL_STEP: f32 = 0.35;
/// `Qh`: when the follow button is clicked.
pub const FOLLOW_CLICK_AT: f32 = 1.05;
/// `kd`: when the stamp slams.
pub const STAMP_AT: f32 = 0.35;
/// `hc`: when the coin lands.
pub const COIN_LAND_AT: f32 = 1.0;
/// `iu`: when the first crosshair shows.
pub const CROSSHAIR_START: f32 = 0.45;
/// `KT`: seconds per crosshair shape.
pub const CROSSHAIR_STEP: f32 = 0.5;
/// `Rp`: when the radar starts.
pub const RADAR_START: f32 = 0.4;
/// `YT`: seconds per radar sound.
pub const RADAR_STEP: f32 = 1.0;
/// `ky`.
pub const KY_DELAY: f32 = 0.35;
/// `yu`: number count-up length.
pub const NUMBER_COUNT_SECONDS: f32 = 1.1;
/// `au`: when the tier item lands.
pub const TIER_LAND_AT: f32 = 0.6;
/// `yf`: tiers, top to bottom.
pub const TIERS: [&str; 6] = ["S", "A", "B", "C", "D", "F"];
/// `I0`: tier colours.
pub const TIER_COLORS: [(&str, &str); 6] = [("S", "#FF5E7E"), ("A", "#FF9F43"), ("B", "#FFD43B"), ("C", "#7BE07B"), ("D", "#4DABF7"), ("F", "#B197FC")];
/// `N8`: default crosshair colours.
pub const CROSSHAIR_COLORS: [&str; 8] = ["#22C55E", "#F43F5E", "#38BDF8", "#FACC15", "#E879F9", "#FFFFFF", "#FB923C", "#A3E635"];
/// `ude`: crosshair labels.
pub const CROSSHAIR_LABELS: [(&str, &str); 8] =
    [("cross", "Cross"), ("plus", "Plus"), ("dot", "Dot"), ("circle", "Circle"), ("t", "T-shape"), ("chevron", "Chevron"), ("x", "Diagonal X"), ("lineup", "Lineup")];
/// `mde`: radar colours by sound kind.
pub const RADAR_COLORS: [(&str, &str); 3] = [("steps", "#F59E0B"), ("shot", "#22D3EE"), ("other", "#A855F7")];
/// `HN`: radar side names → degrees.
pub const RADAR_SIDES: [(&str, f32); 12] = [
    ("ahead", 0.0), ("front", 0.0), ("frontright", 45.0), ("right", 90.0), ("behindright", 135.0), ("backright", 135.0),
    ("behind", 180.0), ("back", 180.0), ("behindleft", 225.0), ("backleft", 225.0), ("left", 270.0), ("frontleft", 315.0),
];
/// `Ree`: radar direction names per 45°.
pub const RADAR_DIRECTIONS: [&str; 8] = ["ahead", "front right", "right", "behind right", "behind", "behind left", "left", "front left"];

fn tier_color(t: &str) -> &'static str {
    TIER_COLORS.iter().find(|(k, _)| *k == t).map_or("#7BE07B", |(_, c)| c)
}

/// `oU(beat)`: how long the chart takes to draw (`dur - 1.1`, 1.2..2.8).
pub fn chart_draw_seconds(beat: &Beat) -> f32 {
    (beat.dur - 1.1).clamp(1.2, 2.8)
}

/// One chart point (`lU`).
#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    pub label: String,
    pub v: f32,
}

/// `lU(beat)`: chart values from `a`: `"0.2,0.5,7"` or `"2010:41;2013:7500000"`.
pub fn chart_points(a: &str) -> Vec<ChartPoint> {
    a.split([',', ';'])
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| match t.rfind(':') {
            Some(n) => ChartPoint { label: t[..n].trim().to_string(), v: loose_number(&t[n + 1..]) },
            None => ChartPoint { label: String::new(), v: loose_number(t) },
        })
        .collect()
}

/// `Fee(beat)`: just the chart values.
pub fn chart_values(a: &str) -> Vec<f32> {
    chart_points(a).into_iter().map(|p| p.v).collect()
}

/// `Qce(format, v)`: chart value text. `~` = compact (`$7.5M`, `$1.26B`, `12K`),
/// `%` = the number in place, else just the number (1 decimal under 100).
pub fn format_chart_value(fmt: &str, v: f32) -> String {
    let v = v as f64;
    if fmt.contains('~') {
        let a = v.abs();
        let r = |x: f64| (x + 0.5).floor();
        let s = if a >= 1e9 {
            format!("{}B", to_fixed(v / 1e9, 2))
        } else if a >= 1e8 {
            format!("{}M", r(v / 1e6))
        } else if a >= 1e6 {
            format!("{}M", to_fixed(v / 1e6, 1))
        } else if a >= 1e4 {
            format!("{}K", r(v / 1e3))
        } else {
            locale_int(v)
        };
        return fmt.replacen('~', &s, 1);
    }
    let n = if v.abs() >= 100.0 { locale_int(v) } else { to_fixed(v, 1) };
    if fmt.contains('%') { fmt.replacen('%', &n, 1) } else { n }
}

/// One radar sound (`hU`).
#[derive(Clone, Debug, PartialEq)]
pub struct RadarSound {
    pub label: String,
    /// Degrees, 0 = ahead, clockwise.
    pub deg: f32,
    pub dir: &'static str,
    /// `"steps" | "shot" | "other"`.
    pub kind: &'static str,
    pub color: Option<String>,
}

fn parse_float_prefix(s: &str) -> Option<f32> {
    let mut end = 0;
    let mut dot = false;
    for (i, ch) in s.char_indices() {
        if ch.is_ascii_digit() {
            end = i + 1;
        } else if ch == '.' && !dot {
            dot = true;
        } else {
            break;
        }
    }
    s[..end].parse().ok()
}

fn is_hex_color(s: &str) -> bool {
    s.starts_with('#') && (4..=9).contains(&s.len()) && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// `hU(a)`: radar sounds `"Footsteps:left;Gunshot:right:#hex"`.
pub fn radar_sounds(a: &str) -> Vec<RadarSound> {
    let src = if a.is_empty() { "Footsteps:left;Gunshot:right;Footsteps:front-right" } else { a };
    split_semi(src)
        .into_iter()
        .map(|t| {
            let parts: Vec<String> = t.split(':').map(|c| c.trim().to_string()).collect();
            let side: String = parts.get(1).map_or(String::new(), |s| s.to_lowercase()).chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '.').collect();
            let raw = RADAR_SIDES.iter().find(|(k, _)| *k == side).map(|(_, d)| *d).or_else(|| parse_float_prefix(&side)).unwrap_or(270.0);
            let deg = (raw % 360.0 + 360.0) % 360.0;
            let label = if parts[0].is_empty() { "Sound".to_string() } else { parts[0].clone() };
            let l = label.to_lowercase();
            let kind = if ["step", "foot", "walk", "run"].iter().any(|k| l.contains(k)) {
                "steps"
            } else if ["shot", "gun", "fire", "snip", "explo", "bang"].iter().any(|k| l.contains(k)) {
                "shot"
            } else {
                "other"
            };
            let dir = RADAR_DIRECTIONS[(((deg / 45.0) + 0.5).floor() as usize) % 8];
            let color = parts.get(2).filter(|c| is_hex_color(c)).cloned();
            RadarSound { label, deg, dir, kind, color }
        })
        .collect()
}

/// `uU(kind)`: pulse offsets per sound (footsteps pulse three times).
pub fn radar_pulses(kind: &str) -> &'static [f32] {
    if kind == "steps" { &[0.0, 0.3, 0.6] } else { &[0.0] }
}

/// `fU(skipIntro)`: radar time offset when the beat does not animate in.
pub fn radar_offset(skip: bool) -> f32 {
    if skip { RADAR_START + 0.1 } else { 0.0 }
}

/// A tier-list entry (`H2`).
#[derive(Clone, Debug, PartialEq)]
pub struct TierItem {
    pub tier: String,
    pub item: String,
}

/// `H2(a)`: `"S:Item"` (also `S=`/`S-`); no tier → C.
pub fn parse_tier(a: &str) -> TierItem {
    let t = a.trim_start();
    let mut ch = t.chars();
    if let Some(first) = ch.next() {
        let up = first.to_ascii_uppercase();
        if "SABCDF".contains(up) && first.is_ascii_alphabetic() {
            let rest = ch.as_str().trim_start();
            if let Some(r) = rest.strip_prefix([':', '=', '-']) {
                let item = r.trim();
                if !item.is_empty() {
                    return TierItem { tier: up.to_string(), item: item.to_string() };
                }
            }
        }
    }
    TierItem { tier: "C".into(), item: a.trim().to_string() }
}

/// One crosshair shape (`fde`).
#[derive(Clone, Debug, PartialEq)]
pub struct CrosshairShape {
    pub kind: String,
    pub color: String,
    pub label: String,
}

/// `fde(a)`: crosshair shapes `"cross;dot:#f00;..."`.
pub fn crosshair_shapes(a: &str) -> Vec<CrosshairShape> {
    let src = if a.is_empty() { "cross;dot;circle;t;chevron;x" } else { a };
    split_semi(src)
        .into_iter()
        .enumerate()
        .map(|(idx, n)| {
            let parts: Vec<String> = n.split(':').map(|o| o.trim().to_string()).collect();
            let raw = if parts[0].is_empty() { "cross".to_string() } else { parts[0].clone() };
            let mut kind: String = raw.to_lowercase().chars().filter(|c| c.is_ascii_lowercase()).collect();
            if kind.is_empty() {
                kind = "cross".into();
            }
            let color = parts.get(1).filter(|c| is_hex_color(c)).cloned().unwrap_or_else(|| CROSSHAIR_COLORS[idx % 8].to_string());
            let label = CROSSHAIR_LABELS.iter().find(|(k, _)| *k == kind).map_or(parts[0].clone(), |(_, l)| l.to_string());
            CrosshairShape { kind, color, label }
        })
        .collect()
}

// ───────────────────────────── backgrounds, headline, kicker ─────────────────────────────

/// `zce(e, t)`: light studio background with two soft dark blobs.
pub fn story_light_background(c: &mut Canvas, t: f32) {
    c.set_fill_style("#ECECEF");
    c.fill_rect(0.0, 0.0, W, H);
    c.set_fill_style(radial_gradient(W / 2.0, H * 0.45, 60.0, W / 2.0, H * 0.45, H * 0.6, &[(0.0, "rgba(255,255,255,0.95)"), (1.0, "rgba(255,255,255,0)")]));
    c.fill_rect(0.0, 0.0, W, H);
    for (x, y, r) in [
        (60.0 + (t * 0.4).sin() * 20.0, 140.0 + (t * 0.3).cos() * 16.0, 150.0),
        (W - 50.0 + (t * 0.35).cos() * 18.0, H - 170.0 + (t * 0.45).sin() * 14.0, 160.0),
    ] {
        c.set_fill_style(radial_gradient(x, y, 0.0, x, y, r, &[(0.0, "rgba(10,10,14,0.55)"), (0.55, "rgba(10,10,14,0.22)"), (1.0, "rgba(10,10,14,0)")]));
        c.fill_rect(0.0, 0.0, W, H);
    }
}

/// `Wce(e, t)`: dark story background ([`app_background`] plus a glow behind the visual).
pub fn story_dark_background(c: &mut Canvas, f: &Frame) {
    app_background(c, f.t, &f.accent);
    c.set_fill_style(radial_gradient(W / 2.0, VISUAL_Y, 40.0, W / 2.0, VISUAL_Y, 760.0, &[(0.0, "rgba(255,255,255,0.05)"), (1.0, "rgba(255,255,255,0)")]));
    c.fill_rect(0.0, 0.0, W, H);
}

/// `$ce(e, theme, t)`: 3 px dot grid (54 px) scrolling up.
pub fn dot_grid(c: &mut Canvas, theme: &StoryTheme, t: f32) {
    let off = (t * 16.0) % 54.0;
    c.set_fill_style(if theme.light { "rgba(11,11,15,0.07)" } else { "rgba(255,255,255,0.06)" });
    let mut y = -off;
    while y < H {
        let mut x = 27.0;
        while x < W {
            c.fill_rect(x - 1.5, y - 1.5, 3.0, 3.0);
            x += 54.0;
        }
        y += 54.0;
    }
}

/// `Vce(e, t, theme, beat, local, ghost = false)`: the story headline at
/// [`HEADLINE_Y`], words fading/unblurring in as spoken (or popping in, [`kinetic_word`],
/// when the beat is kinetic). `ghost` draws unspoken words at 78% first.
pub fn story_headline(c: &mut Canvas, f: &Frame, theme: &StoryTheme, beat: &Beat, local: f32, ghost: bool) {
    let words = accent_words(&beat.headline);
    if words.is_empty() {
        return;
    }
    let fitted = fit_headline_words(c, &words, 900.0);
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    let times = super::beats::headline_word_times(f.fields, beat, &texts);
    let size = fitted.size;
    set_font(c, size, 600, family::SANS);
    c.set_text_align_str("left");
    c.set_text_baseline_str("alphabetic");
    let space = c.measure_text(" ");
    let lh = size * 1.2;
    let mut p = 0;
    for (g, row) in fitted.rows.iter().enumerate() {
        let widths: Vec<f32> = row.iter().map(|x| c.measure_text(&x.text)).collect();
        let total = widths.iter().sum::<f32>() + space * (row.len() as f32 - 1.0);
        let mut x = W / 2.0 - total / 2.0;
        let y = HEADLINE_Y + lh * (g as f32 + 0.82);
        for (k, word) in row.iter().enumerate() {
            let since = local - times[p];
            if ghost && since < 0.0 {
                c.save();
                let a = c.global_alpha() * 0.78;
                c.set_global_alpha(a);
                c.set_fill_style(theme.ink);
                c.fill_text(&word.text, x, y);
                c.restore();
            }
            if beat.kinetic {
                kinetic_word(c, f, theme, word, x, y, widths[k], size, since);
                x += widths[k] + space;
                p += 1;
                continue;
            }
            let tt = ease_out(progress(local, times[p], 0.22));
            if tt > 0.01 {
                c.save();
                let a = c.global_alpha() * tt;
                c.set_global_alpha(a);
                if tt < 0.99 {
                    c.set_filter(&format!("blur({:.1}px)", (1.0 - tt) * 12.0));
                }
                let fill: Style = if word.accent {
                    if theme.light { theme.blue.into() } else { gradient(x, 0.0, x + widths[k], 0.0, &f.accent) }
                } else {
                    theme.ink.into()
                };
                c.set_fill_style(fill);
                c.fill_text(&word.text, x, y + (1.0 - tt) * 10.0);
                c.restore();
            }
            x += widths[k] + space;
            p += 1;
        }
    }
}

/// `Gce(...)`: one kinetic headline word popping in; accent words get a highlight
/// box that wipes in and turn white on it.
#[allow(clippy::too_many_arguments)]
pub fn kinetic_word(c: &mut Canvas, f: &Frame, theme: &StoryTheme, word: &AccentWord, x: f32, y: f32, w: f32, size: f32, since: f32) {
    let p = progress(since, 0.0, 0.3);
    if p <= 0.0 {
        return;
    }
    let h = ease_out_back(p);
    let cx = x + w / 2.0;
    let cy = y - size * 0.35;
    c.save();
    let a = c.global_alpha() * clamp01(p * 3.0);
    c.set_global_alpha(a);
    c.translate(cx, cy + (1.0 - ease_out(p)) * 40.0);
    c.scale(lerp(0.55, 1.0, h), lerp(0.55, 1.0, h));
    c.translate(-cx, -cy);
    let mut fill: Style = theme.ink.into();
    if word.accent {
        let m = ease_out(progress(since, 0.08, 0.26));
        if m > 0.0 {
            round_rect_path(c, x - 12.0, y - size * 0.86, (w + 24.0) * m, size * 1.12, 14.0);
            c.set_fill_style(if theme.light { theme.blue.into() } else { gradient(x, 0.0, x + w, 0.0, &f.accent) });
            c.fill();
        }
        fill = if m > 0.55 { "#FFFFFF".into() } else if theme.light { theme.blue.into() } else { f.accent[1].into() };
    }
    c.set_fill_style(fill);
    c.fill_text(&word.text, x, y);
    c.restore();
}

/// `qce(e, t, theme)`: the `kicker` field, uppercase mono with 4 px letter spacing at [`KICKER_Y`].
pub fn story_kicker(c: &mut Canvas, f: &Frame, theme: &StoryTheme) {
    let s = f.text("kicker");
    if s.is_empty() {
        return;
    }
    set_font(c, 26.0, 600, family::MONO);
    c.set_text_align_str("center");
    c.set_fill_style(theme.sub);
    c.set_letter_spacing(4.0);
    c.fill_text(&s.to_uppercase(), W / 2.0, KICKER_Y);
    c.set_letter_spacing(0.0);
}

/// `Ux(theme, text)`: `neg` for a leading minus, `pos` for a leading plus, else `None`.
pub fn sign_color(theme: &StoryTheme, text: &str) -> Option<&'static str> {
    let t = text.trim_start();
    if t.starts_with('-') || t.starts_with('−') {
        Some(theme.neg)
    } else if t.starts_with('+') {
        Some(theme.pos)
    } else {
        None
    }
}

/// `zx(e, t, theme, shown, raw, y, max)`: a big one-line value centred on `y`, sized
/// from `raw`, in the sign colour or the accent gradient (glowing on dark).
#[allow(clippy::too_many_arguments)]
pub fn big_value(c: &mut Canvas, f: &Frame, theme: &StoryTheme, shown: &str, raw: &str, y: f32, max: f32) {
    let o = fit_text(c, raw, &Fit::new(900.0, max * 1.1, max).max_lines(1).family(family::SANS));
    set_font(c, o.size, 700, family::SANS);
    let sc = sign_color(theme, raw);
    let fill: Style = match sc {
        Some(col) => col.into(),
        None if theme.light => theme.ink.into(),
        None => gradient(160.0, 0.0, 920.0, 0.0, &f.accent),
    };
    let mut opts = Lines { fill: Some(fill), ..Default::default() };
    if !theme.light {
        opts.glow = Some(rgba(sc.unwrap_or(f.accent[1]), 0.45));
    }
    draw_lines(c, &[shown.to_string()], W / 2.0, y - o.lh / 2.0, o.lh, &opts);
}

/// `_o(e, theme, text, top, size = 40)`: the small line under a visual (2 lines max, weight 500).
pub fn sub_line(c: &mut Canvas, theme: &StoryTheme, text: &str, top: f32, size: f32) {
    if text.is_empty() {
        return;
    }
    let a = fit_text(c, text, &Fit::new(880.0, size * 2.5, size).max_lines(2).weight(500));
    set_font(c, a.size, 500, family::SANS);
    draw_lines(c, &a.lines, W / 2.0, top, a.lh, &Lines::fill(theme.sub));
}

/// `Y_(e, theme, x, y, w, h, r = 36)`: a panel card with soft shadow and hairline border.
pub fn panel(c: &mut Canvas, theme: &StoryTheme, x: f32, y: f32, w: f32, h: f32, r: f32) {
    c.save();
    c.set_shadow_color(if theme.light { "rgba(0,0,0,0.10)" } else { "rgba(0,0,0,0.5)" });
    c.set_shadow_blur(50.0);
    c.set_shadow_offset(0.0, 12.0);
    round_rect_path(c, x, y, w, h, r);
    c.set_fill_style(theme.panel);
    c.fill();
    c.restore();
    round_rect_path(c, x, y, w, h, r);
    c.set_line_width(2.0);
    c.set_stroke_style(theme.stroke);
    c.stroke();
}

/// `xde(e, theme, local)`: the colour wipe into a `wipe` beat (0.5 s, top → bottom).
pub fn wipe(c: &mut Canvas, theme: &StoryTheme, local: f32) {
    let s = progress(local, 0.0, 0.5);
    if s >= 1.0 {
        return;
    }
    let band = 760.0;
    let y = lerp(-band, H, ease_in_out(s));
    let (a0, a1) = (rgba(theme.blue, 0.0), rgba(theme.blue, 1.0));
    c.set_fill_style(linear_gradient(0.0, y, 0.0, y + band, &[(0.0, &a0), (0.3, &a1), (0.7, &a1), (1.0, &a0)]));
    c.fill_rect(0.0, y, W, band);
}

// ───────────────────────────── visuals ─────────────────────────────

/// `X_(e, t, theme, beats, i, local, appear, animateIn)`: draw beat `i`'s visual.
/// `video` is the current screen-recording frame (only the `screen` visual uses it).
#[allow(clippy::too_many_arguments)]
pub fn draw_visual(c: &mut Canvas, f: &Frame, theme: &StoryTheme, beats: &[Beat], i: usize, local: f32, appear: f32, animate_in: bool, video: Option<&Pixmap>) {
    let b = &beats[i];
    let settled = if animate_in { local } else { 5.0 };
    match b.visual.as_str() {
        "title" => visual_title(c, f, theme, b, appear),
        "number" => visual_number(c, f, theme, b, settled, appear),
        "chart" => visual_chart(c, f, theme, b, if animate_in { local } else { local + 10.0 }, appear),
        "flow" => visual_flow(c, f, theme, b, settled, appear),
        "dots" => visual_dots(c, f, theme, b, settled, appear),
        "wallet" => visual_wallet(c, f, theme, b, settled, appear),
        "follow" => visual_follow(c, f, theme, b, local, appear),
        "bars" => visual_bars(c, f, theme, b, settled, appear),
        "wallets" => visual_wallets(c, f, theme, b, settled, appear),
        "lag" => visual_lag(c, f, theme, b, settled, appear),
        "steps" => visual_steps(c, f, theme, b, settled, appear),
        "card" => visual_card(c, f, theme, b, settled, appear),
        "cta" => visual_cta(c, f, theme, b, local, appear),
        "poll" => visual_poll(c, f, theme, b, if animate_in { local } else { local.max(0.5) }, appear),
        "stamp" => visual_stamp(c, f, theme, b, if animate_in { local } else { 5.0 }, appear),
        "coin" => visual_coin(c, f, theme, b, if animate_in { local } else { 5.0 }, appear),
        "tier" => visual_tier(c, f, theme, beats, i, if animate_in { local } else { 5.0 }, appear),
        "chat" => visual_chat(c, f, theme, beats, i, local, appear),
        "screen" => visual_screen(c, f, theme, b, local, appear, video),
        "crosshair" => visual_crosshair(c, f, theme, b, if animate_in { local } else { local + CROSSHAIR_START + 0.3 }, appear),
        "radar" => visual_radar(c, f, theme, b, local + radar_offset(!animate_in), appear),
        _ => {}
    }
}

/// `Yce`: title visual (big `a`, small `b`).
pub fn visual_title(c: &mut Canvas, f: &Frame, th: &StoryTheme, s: &Beat, appear: f32) {
    scaled(c, lerp(1.08, 1.0, ease_out(appear)), W / 2.0, VISUAL_Y, |c| {
        with_alpha(c, appear, |c| {
            if !s.a.is_empty() {
                big_value(c, f, th, &s.a, &s.a, VISUAL_Y - 40.0, 250.0);
            }
            sub_line(c, th, &s.b, VISUAL_Y + 110.0, 40.0);
        })
    });
}

/// `Xce`: number visual (`a` counts up, burst on landing, `b` label).
pub fn visual_number(c: &mut Canvas, f: &Frame, th: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let yu = NUMBER_COUNT_SECONDS;
    let shown = real_minus(&count_up(&s.a.replacen('−', "-", 1), ease_in_out(progress(i, 0.2, yu - 0.2))));
    let pop = if s.kinetic && i >= yu && i < 5.0 { 1.0 + (1.0 - ease_out(progress(i, yu, 0.35))) * 0.12 } else { 1.0 };
    if s.kinetic && i < 5.0 {
        burst(c, W / 2.0, VISUAL_Y - 60.0, i - yu, sign_color(th, &s.a).unwrap_or(th.blue), 120.0, 420.0);
    }
    scaled(c, lerp(1.2, 1.0, ease_out_back(a)) * pop, W / 2.0, VISUAL_Y, |c| {
        with_alpha(c, a, |c| {
            big_value(c, f, th, &shown, &s.a, VISUAL_Y - 40.0, 240.0);
            with_alpha(c, ease_out(progress(i, 0.45, 0.4)), |c| sub_line(c, th, &s.b, VISUAL_Y + 110.0, 40.0));
        })
    });
}

/// `Zce`: line chart that draws itself, value counter above, crash bracket.
pub fn visual_chart(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let pts = chart_points(&s.a);
    let o: Vec<f32> = pts.iter().map(|p| p.v).collect();
    if o.len() < 2 {
        return;
    }
    let l = chart_draw_seconds(s);
    let (x0, x1, top, base) = (130.0, 950.0, 860.0, 1330.0);
    let p = o.iter().cloned().fold(f32::MIN, f32::max);
    let m = o.iter().cloned().fold(f32::MAX, f32::min);
    let g = if m > 0.0 && m > p * 0.4 { m - (p - m) * 0.3 } else { m.min(0.0) };
    let len = o.len();
    let wx = |k: usize| x0 + (x1 - x0) * k as f32 / (len - 1) as f32;
    let span = if p - g != 0.0 { p - g } else { 1.0 };
    let yv = |v: f32| base - (v - g) / span * (base - top);
    let b = clamp01((i - 0.2) / l) * (len - 1) as f32;
    let v = ((len - 2) as f32).min(b.floor()) as usize;
    let x = b - v as f32;
    let k = lerp(o[v], o[v + 1], ease_in_out(x));
    let sx = lerp(wx(v), wx(v + 1), x);
    let sy = lerp(yv(o[v]), yv(o[v + 1]), ease_in_out(x));
    let mut peak = 0;
    for q in 0..=((len - 1).min(b.ceil() as usize)) {
        if o[q] > o[peak] {
            peak = q;
        }
    }
    let mx = o[peak].max(k);
    let crashed = mx > 0.0 && k < mx * 0.5 && b > peak as f32;
    let col = if crashed || k < o[0] * 0.97 { n.neg } else if k > o[0] * 1.5 { n.pos } else { n.ink };
    with_alpha(c, a, |c| {
        c.set_fill_style(n.track);
        c.fill_rect(x0, base + 4.0, x1 - x0, 3.0);
        let line = |c: &mut Canvas| {
            c.begin_path();
            c.move_to(wx(0), yv(o[0]));
            for q in 1..=v {
                c.line_to(wx(q), yv(o[q]));
            }
            c.line_to(sx, sy);
        };
        if s.kinetic {
            line(c);
            c.line_to(sx, base);
            c.line_to(wx(0), base);
            c.close_path();
            c.set_fill_style(linear_gradient(0.0, top, 0.0, base, &[(0.0, &rgba(col, 0.28)), (1.0, &rgba(col, 0.0))]));
            c.fill();
        }
        line(c);
        c.save();
        if s.kinetic {
            c.set_shadow_color(&rgba(col, 0.6));
            c.set_shadow_blur(24.0);
        }
        c.set_stroke_style(if s.kinetic { col } else { n.ink });
        c.set_line_width(6.0);
        c.set_line_join("round");
        c.set_line_cap("round");
        c.stroke();
        c.restore();
        set_font(c, 28.0, 600, family::MONO);
        c.set_text_align_str("center");
        c.set_fill_style(n.sub);
        for (q, pt) in pts.iter().enumerate() {
            let na = clamp01((b - q as f32) * 4.0 + 1.0);
            if !pt.label.is_empty() && na > 0.0 {
                with_alpha(c, na, |c| c.fill_text(&pt.label, wx(q), base + 56.0));
            }
        }
        c.begin_path();
        c.arc(wx(0), yv(o[0]), 11.0, 0.0, PI * 2.0, false);
        c.set_line_width(5.0);
        c.set_stroke_style(n.blue);
        c.set_fill_style(if n.light { "#FFFFFF" } else { "#0B0B0F" });
        c.fill();
        c.stroke();
        c.begin_path();
        c.arc(sx, sy, 13.0, 0.0, PI * 2.0, false);
        c.set_fill_style(col);
        c.fill();
        if crashed {
            let fa = ease_out(progress(i - 0.2 - l * (peak + 1) as f32 / (len - 1) as f32, 0.0, 0.3));
            let bx = (x1 + 50.0).min(sx + 60.0);
            with_alpha(c, fa, |c| {
                c.set_stroke_style(n.neg);
                c.set_line_width(4.0);
                c.begin_path();
                c.move_to(bx - 14.0, yv(mx));
                c.line_to(bx, yv(mx));
                c.line_to(bx, sy);
                c.line_to(bx - 14.0, sy);
                c.stroke();
            });
        }
        set_font(c, 132.0, 700, family::SANS);
        c.set_text_align_str("center");
        c.set_fill_style(col);
        c.fill_text(&format_chart_value(&s.b, k), W / 2.0, 760.0);
        if crashed {
            set_font(c, 40.0, 600, family::MONO);
            c.set_fill_style(n.neg);
            let pct = ((k / mx - 1.0) * 100.0 + 0.5).floor() as i64;
            c.fill_text(&format!("{}% from the top", real_minus(&pct.to_string())), W / 2.0, 815.0);
        }
    });
}

/// `Jce`: flow visual: sources (labels or a count) flowing into one point, arrow label `b`.
pub fn visual_flow(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let r = split_semi(&s.a);
    let srcs: Vec<String> = if r.len() == 1 && !r[0].is_empty() && r[0].bytes().all(|b| b.is_ascii_digit()) {
        vec![String::new(); r[0].parse::<usize>().unwrap_or(0).min(9)]
    } else {
        r.into_iter().take(9).collect()
    };
    let l = srcs.len().max(1);
    let top = 840.0;
    let (hx, hy) = (W / 2.0, 1090.0);
    let bottom = 1330.0;
    let xs: Vec<f32> = (0..srcs.len()).map(|m| if l == 1 { W / 2.0 } else { 170.0 + m as f32 * 740.0 / (l - 1) as f32 }).collect();
    with_alpha(c, a, |c| {
        for (g, label) in srcs.iter().enumerate() {
            let w = ease_out_back(progress(i, 0.1 + g as f32 * 0.05, 0.3));
            if w <= 0.0 {
                continue;
            }
            let y = ease_in_out(progress(i, 0.3 + g as f32 * 0.04, 0.85));
            if y > 0.0 {
                c.begin_path();
                let steps = 40.0;
                let mut v = 0.0;
                while v <= steps * y {
                    let x = v / steps;
                    let k = 1.0 - x;
                    let px = k * k * k * xs[g] + k * 3.0 * k * x * xs[g] + k * 3.0 * x * x * hx + x * x * x * hx;
                    let py = k * k * k * top + k * 3.0 * k * x * (top + 160.0) + k * 3.0 * x * x * (hy - 150.0) + x * x * x * hy;
                    if v == 0.0 { c.move_to(px, py) } else { c.line_to(px, py) }
                    v += 1.0;
                }
                c.set_stroke_style(if n.light { "rgba(11,11,15,0.45)" } else { "rgba(255,255,255,0.45)" });
                c.set_line_width(3.0);
                c.stroke();
            }
            scaled(c, w, xs[g], top, |c| {
                c.begin_path();
                c.arc(xs[g], top, 14.0, 0.0, PI * 2.0, false);
                c.set_fill_style(n.ink);
                c.fill();
            });
            if !label.is_empty() {
                set_font(c, 26.0, 500, family::MONO);
                c.set_text_align_str("center");
                c.set_fill_style(n.sub);
                c.fill_text(label, xs[g], top - 32.0);
            }
        }
        let p = ease_out_back(progress(i, 1.2, 0.3));
        if p > 0.0 {
            scaled(c, p, hx, hy, |c| {
                c.begin_path();
                c.arc(hx, hy, 22.0, 0.0, PI * 2.0, false);
                c.set_fill_style(n.ink);
                c.fill();
            });
        }
        if !s.b.is_empty() {
            let m = ease_out(progress(i, 1.35, 0.4));
            if m > 0.0 {
                let g = lerp(hy + 30.0, bottom, m);
                c.set_stroke_style(n.blue);
                c.set_line_width(7.0);
                c.set_line_cap("round");
                c.begin_path();
                c.move_to(hx, hy + 30.0);
                c.line_to(hx, g);
                c.stroke();
                c.begin_path();
                c.arc(hx, g + 6.0, 16.0, 0.0, PI * 2.0, false);
                c.set_fill_style(n.blue);
                c.fill();
            }
            with_alpha(c, ease_out(progress(i, 1.6, 0.3)), |c| {
                set_font(c, 76.0, 700, family::SANS);
                c.set_text_align_str("right");
                c.set_fill_style(n.blue);
                c.fill_text(&s.b, hx - 44.0, (hy + bottom) / 2.0 + 26.0);
            });
        }
    });
}

/// `ede`: dots visual: a 32×20 dot field filling from the centre while `a` counts up.
pub fn visual_dots(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let left = W / 2.0 - 418.5;
    let top = VISUAL_Y - 150.0;
    let u = ease_in_out(progress(i, 0.2, 1.6));
    with_alpha(c, a, |c| {
        set_font(c, 132.0, 700, family::SANS);
        c.set_text_align_str("center");
        c.set_fill_style(n.ink);
        c.fill_text(&count_up(&s.a, u), W / 2.0, top - 70.0);
        c.set_fill_style(n.ink);
        for fx in 0..32 {
            for py in 0..20 {
                let m = (fx as f32 - 15.5) / 16.0;
                let g = (py as f32 - 9.5) / 10.0;
                let w = ((m * m + g * g).sqrt() * 0.75 + hash01_b((fx * 97 + py) as f32) * 0.25).min(1.0);
                let y = clamp01((u - w * 0.92) / 0.08);
                if y > 0.0 {
                    // JS sets globalAlpha directly here (overriding the fade).
                    c.set_global_alpha(y);
                    c.begin_path();
                    c.arc(left + fx as f32 * 27.0, top + py as f32 * 27.0, 6.5, 0.0, PI * 2.0, false);
                    c.fill();
                }
            }
        }
        c.set_global_alpha(1.0);
        with_alpha(c, ease_out(progress(i, 1.6, 0.4)), |c| sub_line(c, n, &s.b, top + 540.0 + 30.0, 34.0));
    });
}

/// `tde`: wallet visual: panel with logo, title `a`, rows `b` ("Label:value;...")
/// that show "checking…" then their values.
pub fn visual_wallet(c: &mut Canvas, f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let rows: Vec<(String, String)> = split_semi(&s.b)
        .into_iter()
        .map(|p| match p.rfind(':') {
            Some(m) => (p[..m].trim().to_string(), p[m + 1..].trim().to_string()),
            None => (p, String::new()),
        })
        .collect();
    let (w, rh, head) = (900.0, 104.0, 140.0);
    let h = head + rows.len() as f32 * rh + 30.0;
    let x = W / 2.0 - w / 2.0;
    let y = VISUAL_Y - h / 2.0;
    scaled(c, lerp(0.92, 1.0, ease_out_back(a)), W / 2.0, VISUAL_Y, |c| {
        with_alpha(c, a, |c| {
            panel(c, n, x, y, w, h, 36.0);
            logo(c, f, x + 80.0, y + 72.0, 64.0);
            set_font(c, 46.0, 700, family::SANS);
            c.set_text_align_str("left");
            c.set_fill_style(n.ink);
            c.fill_text(if s.a.is_empty() { "Wallet" } else { &s.a }, x + 130.0, y + 86.0);
            c.set_fill_style(n.track);
            c.fill_rect(x + 44.0, y + head - 14.0, w - 88.0, 2.0);
            for (m, (label, value)) in rows.iter().enumerate() {
                let g = y + head + m as f32 * rh + rh / 2.0 + 12.0;
                set_font(c, 38.0, 500, family::SANS);
                c.set_text_align_str("left");
                c.set_fill_style(n.sub);
                c.fill_text(label, x + 50.0, g);
                let at = WALLET_REVEAL_START + m as f32 * WALLET_REVEAL_STEP;
                c.set_text_align_str("right");
                if i < at {
                    set_font(c, 34.0, 500, family::MONO);
                    c.set_fill_style(n.sub);
                    let dots = 1 + ((i * 6.0).floor() as i64).rem_euclid(3) as usize;
                    c.fill_text(&format!("checking{}", ".".repeat(dots)), x + w - 50.0, g);
                } else {
                    let yv = ease_out(progress(i, at, 0.3));
                    set_font(c, 48.0, 700, family::MONO);
                    c.set_fill_style(sign_color(n, value).unwrap_or(n.ink));
                    c.fill_text(&real_minus(&count_up(&value.replacen('−', "-", 1), yv)), x + w - 50.0, g);
                }
            }
        })
    });
}

/// `nde`: follow visual: a cursor glides to the button `a` and clicks it ("Following").
pub fn visual_follow(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let q = FOLLOW_CLICK_AT;
    let clicked = i >= q;
    let press = clamp01(1.0 - (i - q).abs() / 0.12);
    let label = if clicked { "Following" } else if s.a.is_empty() { "Follow" } else { &s.a };
    with_alpha(c, a, |c| {
        scaled(c, 1.0 - press * 0.06, W / 2.0, VISUAL_Y, |c| {
            set_font(c, 46.0, 700, family::SANS);
            let bw = c.measure_text(label) + 110.0;
            round_rect_path(c, W / 2.0 - bw / 2.0, VISUAL_Y - 52.0, bw, 104.0, 52.0);
            c.set_fill_style(if clicked {
                if n.light { "#E4E4E9" } else { "#2A2A33" }
            } else if n.light {
                "#0B0B0F"
            } else {
                "#FFFFFF"
            });
            c.fill();
            c.set_text_align_str("center");
            c.set_fill_style(if clicked { n.ink } else if n.light { "#FFFFFF" } else { "#0B0B0F" });
            c.fill_text(label, W / 2.0, VISUAL_Y + 16.0);
        });
        sub_line(c, n, &s.b, VISUAL_Y + 150.0, 38.0);
        let m = ease_in_out(progress(i, 0.2, q - 0.25));
        let away = if clicked { ease_out(progress(i, q + 0.3, 0.5)) } else { 0.0 };
        let x = lerp(880.0, W / 2.0 + 40.0, m) + away * 60.0;
        let y = lerp(1480.0, VISUAL_Y + 14.0, m) + away * 80.0;
        cursor(c, x, y, press);
        if s.kinetic {
            burst(c, W / 2.0, VISUAL_Y, i - q, n.blue, 80.0, 300.0);
        }
    });
}

/// `sde`: bars visual (`a` = "Label:-9.9;*Highlight:-4.7;!Bad:82.5", `b` unit; `%…` = percent).
pub fn visual_bars(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    struct Bar {
        label: String,
        hi: bool,
        bad: bool,
        v: f32,
        raw: String,
    }
    let bars: Vec<Bar> = split_semi(&s.a)
        .into_iter()
        .map(|p| {
            let (g, w) = match p.rfind(':') {
                Some(m) => (p[..m].trim().to_string(), p[m + 1..].trim().to_string()),
                None => (p.trim().to_string(), "0".to_string()),
            };
            let label = g.strip_prefix(['*', '!']).unwrap_or(&g).to_string();
            Bar { label, hi: g.starts_with('*'), bad: g.starts_with('!'), v: loose_number(&w), raw: real_minus(&w) }
        })
        .collect();
    if bars.is_empty() {
        return;
    }
    let max = bars.iter().map(|b| b.v.abs()).fold(0.001, f32::max);
    let (bh, gap) = (118.0, 34.0);
    let top = VISUAL_Y - (bars.len() as f32 * bh + (bars.len() as f32 - 1.0) * gap) / 2.0 - 20.0;
    let (x, w) = (100.0, 880.0);
    let pct = if s.b.starts_with('%') { "%" } else { "" };
    with_alpha(c, a, |c| {
        for (g, m) in bars.iter().enumerate() {
            let y0 = top + g as f32 * (bh + gap);
            let y = ease_out(progress(i, 0.25 + g as f32 * 0.22, 0.6));
            with_alpha(c, clamp01(y * 1.6), |c| {
                set_font(c, if m.hi { 44.0 } else { 40.0 }, if m.hi { 700 } else { 600 }, family::SANS);
                c.set_text_align_str("left");
                c.set_fill_style(if m.hi { n.ink } else { n.sub });
                c.fill_text(&m.label, x, y0 + 44.0);
                set_font(c, if m.hi { 50.0 } else { 44.0 }, 700, family::MONO);
                c.set_text_align_str("right");
                let col = if m.v < 0.0 || m.bad { n.neg } else { n.pos };
                c.set_fill_style(if m.hi { n.blue } else { col });
                c.fill_text(&format!("{}{}", real_minus(&count_up(&m.raw.replacen('−', "-", 1), y)), pct), x + w, y0 + 46.0);
                round_rect_path(c, x, y0 + 70.0, w, 30.0, 15.0);
                c.set_fill_style(n.track);
                c.fill();
                let grow = if s.kinetic { ease_out_back(progress(i, 0.25 + g as f32 * 0.22, 0.6)).min(1.04) } else { y };
                let len = (m.v.abs() / max * w * grow).max(30.0);
                round_rect_path(c, x, y0 + 70.0, len, 30.0, 15.0);
                c.set_fill_style(if m.hi { n.blue.to_string() } else { rgba(col, 0.85) });
                c.fill();
            });
        }
        let unit = s.b.strip_prefix('%').map_or(s.b.as_str(), |r| r.trim_start());
        with_alpha(c, ease_out(progress(i, 0.4 + bars.len() as f32 * 0.22, 0.4)), |c| {
            sub_line(c, n, unit, top + bars.len() as f32 * (bh + gap) + 10.0, 36.0)
        });
    });
}

/// `ide`: wallets visual: big `a`, a 10×7 grid of red dots popping in, `b` label.
pub fn visual_wallets(c: &mut Canvas, f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let left = W / 2.0 - 342.0;
    let top = VISUAL_Y - 150.0;
    with_alpha(c, a, |c| {
        if !s.a.is_empty() {
            big_value(c, f, n, &s.a, &s.a, top - 120.0, 150.0);
        }
        for u in 0..10 {
            for fy in 0..7 {
                let p = (u * 7 + fy) as f32;
                let m = ease_out(progress(i, 0.2 + hash01_b(p) * 0.9, 0.3));
                if m > 0.0 {
                    c.begin_path();
                    c.arc(left + u as f32 * 76.0, top + 40.0 + fy as f32 * 62.0, lerp(4.0, 17.0, m), 0.0, PI * 2.0, false);
                    c.set_fill_style(rgba(n.neg, 0.35 + hash01_b(p + 99.0) * 0.55));
                    c.fill();
                }
            }
            set_font(c, 24.0, 500, family::MONO);
            c.set_text_align_str("center");
            c.set_fill_style(n.sub);
            c.fill_text(&(u + 1).to_string(), left + u as f32 * 76.0, top + 40.0 + 434.0 + 10.0);
        }
        with_alpha(c, ease_out(progress(i, 0.9, 0.4)), |c| sub_line(c, n, &s.b, top + 40.0 + 434.0 + 50.0, 38.0));
    });
}

/// `ade`: lag visual: an S-curve with the leader tag `a` (early, green) and the
/// follower tag `b` (late, red), the gap shaded.
pub fn visual_lag(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let curve = |m: f32| 1290.0 - 1.0 / (1.0 + (-(m - 0.42) * 16.0).exp()) * 490.0 + (hash01_b((m * 60.0).floor()) - 0.5) * 18.0;
    let p = ease_out(progress(i, 0.15, 1.3));
    with_alpha(c, a, |c| {
        c.set_fill_style(n.track);
        c.fill_rect(110.0, 1330.0, 860.0, 3.0);
        let m = ease_out(progress(i, 0.9, 0.5));
        if m > 0.0 {
            c.set_fill_style(rgba(n.blue, m * 0.14));
            c.fill_rect(368.0, 740.0, 137.6, 590.0);
        }
        c.begin_path();
        let steps = 120.0;
        let mut y = 0.0;
        while y <= steps * p {
            let b = y / steps;
            let x = 110.0 + b * 860.0;
            if y == 0.0 { c.move_to(x, curve(b)) } else { c.line_to(x, curve(b)) }
            y += 1.0;
        }
        c.set_stroke_style(n.ink);
        c.set_line_width(6.0);
        c.set_line_join("round");
        c.stroke();
        let tag = |c: &mut Canvas, at: f32, text: &str, col: &str, delay: f32, above: bool| {
            let sc = ease_out_back(progress(i, delay, 0.35));
            if sc <= 0.0 || text.is_empty() {
                return;
            }
            let tx = 110.0 + at * 860.0;
            let ty = curve(at);
            scaled(c, sc, tx, ty, |c| {
                c.begin_path();
                c.arc(tx, ty, 16.0, 0.0, PI * 2.0, false);
                c.set_fill_style(col);
                c.fill();
                c.set_line_width(5.0);
                c.set_stroke_style(if n.light { "#FFFFFF" } else { "#0A0A0F" });
                c.stroke();
                set_font(c, 34.0, 700, family::MONO);
                let w = c.measure_text(text) + 40.0;
                let py = if above { ty - 96.0 } else { ty + 40.0 };
                round_rect_path(c, tx - w / 2.0, py, w, 58.0, 29.0);
                c.set_fill_style(col);
                c.fill();
                c.set_fill_style("#FFFFFF");
                c.set_text_align_str("center");
                c.fill_text(text, tx, py + 40.0);
            });
        };
        tag(c, 0.3, &s.a, n.pos, 0.55, false);
        tag(c, 0.46, &s.b, n.neg, 1.0, true);
    });
}

/// `rde`: steps visual: numbered pills (`a` = "One;Two;!Bad").
pub fn visual_steps(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let r = split_semi(&s.a);
    let (h, gap) = (104.0, 26.0);
    set_font(c, 44.0, 600, family::SANS);
    let widest = r.iter().map(|m| c.measure_text(m.strip_prefix('!').unwrap_or(m))).fold(0.0, f32::max);
    let w = (widest + 190.0).clamp(760.0, 960.0).min(960.0);
    let text_x = W / 2.0 - w / 2.0 + 100.0;
    let text_w = w - 100.0 - 44.0;
    let top = VISUAL_Y - (r.len() as f32 * h + (r.len() as f32 - 1.0) * gap) / 2.0;
    with_alpha(c, a, |c| {
        for (g, m) in r.iter().enumerate() {
            let bad = m.starts_with('!');
            let text = m.strip_prefix('!').unwrap_or(m);
            let b = ease_out_back(progress(i, 0.2 + g as f32 * 0.3, 0.4));
            if b <= 0.0 {
                continue;
            }
            let y = top + g as f32 * (h + gap);
            let slide = if s.kinetic { (1.0 - ease_out(clamp01(b))) * 160.0 } else { 0.0 };
            c.save();
            c.translate(slide, 0.0);
            scaled(c, lerp(0.85, 1.0, b), W / 2.0, y + h / 2.0, |c| {
                with_alpha(c, clamp01(b), |c| {
                    round_rect_path(c, W / 2.0 - w / 2.0, y, w, h, h / 2.0);
                    c.set_fill_style(n.panel);
                    c.fill();
                    c.set_line_width(3.0);
                    c.set_stroke_style(if bad { n.neg } else { n.stroke });
                    c.stroke();
                    set_font(c, 40.0, 700, family::MONO);
                    c.set_text_align_str("left");
                    c.set_fill_style(if bad { n.neg } else { n.blue });
                    c.fill_text(&(g + 1).to_string(), W / 2.0 - w / 2.0 + 44.0, y + h / 2.0 + 14.0);
                    set_font(c, 44.0, 600, family::SANS);
                    let k = c.measure_text(text);
                    let size = if k > text_w { (text_w * 44.0 / k).floor().max(30.0) } else { 44.0 };
                    set_font(c, size, 600, family::SANS);
                    c.set_text_align_str("center");
                    c.set_fill_style(if bad { n.neg } else { n.ink });
                    c.fill_text(text, text_x + text_w / 2.0, y + h / 2.0 + size * 0.34);
                })
            });
            c.restore();
        }
    });
}

/// `ode`: card visual: panel with logo, title `a`, the `card_by` field, and ticked rows `b`.
pub fn visual_card(c: &mut Canvas, f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let rows = split_semi(&s.b);
    let (w, rh, head) = (900.0, 96.0, 150.0);
    let h = head + rows.len() as f32 * rh + 40.0;
    let x = W / 2.0 - w / 2.0;
    let y = VISUAL_Y - h / 2.0;
    scaled(c, lerp(0.9, 1.0, ease_out_back(a)), W / 2.0, VISUAL_Y, |c| {
        with_alpha(c, a, |c| {
            panel(c, n, x, y, w, h, 40.0);
            logo(c, f, x + 90.0, y + 82.0, 84.0);
            set_font(c, 54.0, 700, family::SANS);
            c.set_text_align_str("left");
            c.set_fill_style(n.ink);
            c.fill_text(&s.a, x + 160.0, y + 82.0);
            set_font(c, 28.0, 500, family::MONO);
            c.set_fill_style(n.sub);
            c.fill_text(&f.text("card_by"), x + 162.0, y + 120.0);
            c.set_fill_style(n.track);
            c.fill_rect(x + 50.0, y + head, w - 100.0, 2.0);
            for (m, row) in rows.iter().enumerate() {
                let g = ease_out(progress(i, 0.35 + m as f32 * 0.35, 0.35));
                if g <= 0.0 {
                    continue;
                }
                let ry = y + head + 30.0 + m as f32 * rh;
                with_alpha(c, g, |c| {
                    if s.kinetic {
                        c.translate((1.0 - g) * 90.0, 0.0);
                    }
                    let cx = x + 84.0;
                    let cy = ry + rh / 2.0 - 6.0;
                    c.begin_path();
                    c.arc(cx, cy, 22.0, 0.0, PI * 2.0, false);
                    c.set_fill_style(if n.light { n.blue.into() } else { gradient(cx - 22.0, 0.0, cx + 22.0, 0.0, &f.accent) });
                    c.fill();
                    c.set_stroke_style("#FFFFFF");
                    c.set_line_width(5.0);
                    c.set_line_cap("round");
                    c.begin_path();
                    c.move_to(cx - 9.0, cy);
                    c.line_to(cx - 2.0, cy + 8.0);
                    c.line_to(cx + 10.0, cy - 8.0);
                    c.stroke();
                    let v = fit_text(c, row, &Fit::new(w - 200.0, 60.0, 40.0).max_lines(1).weight(600));
                    set_font(c, v.size, 600, family::SANS);
                    c.set_text_align_str("left");
                    c.set_fill_style(n.ink);
                    c.fill_text(row, x + 136.0, cy + v.size * 0.36);
                });
            }
        })
    });
}

/// `lde`: cta visual: pulsing logo, title `a`, line `b`.
pub fn visual_cta(c: &mut Canvas, f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    scaled(c, lerp(0.9, 1.0, ease_out(a)), W / 2.0, VISUAL_Y, |c| {
        with_alpha(c, a, |c| {
            let pulse = 1.0 + (i * 4.0).sin() * 0.03;
            scaled(c, pulse, W / 2.0, VISUAL_Y - 130.0, |c| logo(c, f, W / 2.0, VISUAL_Y - 130.0, 230.0));
            if !s.a.is_empty() {
                big_value(c, f, n, &s.a, &s.a, VISUAL_Y + 70.0, 130.0);
            }
            sub_line(c, n, &s.b, VISUAL_Y + 160.0, 42.0);
        })
    });
}

/// `cde`: poll visual: two answers (`a` = "Copy;Skip") and a 3-2-1 countdown ring.
pub fn visual_poll(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let mut r: Vec<String> = split_semi(if s.a.is_empty() { "Copy;Skip" } else { &s.a }).into_iter().take(2).collect();
    while r.len() < 2 {
        r.push(if r.is_empty() { "Copy".into() } else { "Skip".into() });
    }
    let o = poll_countdown_start(s.vo_start, s.vo_dur);
    let step = POLL_STEP;
    let l = ((i - o) / step).floor();
    let counting = i >= o && l < 3.0;
    let done = i >= o + step * 3.0;
    let y = VISUAL_Y - 110.0;
    with_alpha(c, a, |c| {
        for (b, text) in r.iter().enumerate() {
            let v = ease_out_back(progress(i, 0.1 + b as f32 * 0.12, 0.35));
            let hot = if counting && (l as i64).rem_euclid(2) as usize == b { 1.0 } else { 0.0 };
            let x = W / 2.0 + if b == 1 { 230.0 } else { -230.0 };
            scaled(c, lerp(0.6, 1.0, v) * (1.0 + hot * 0.05), x, y, |c| {
                with_alpha(c, clamp01(v), |c| {
                    round_rect_path(c, x - 200.0, y - 80.0, 400.0, 160.0, 80.0);
                    let col = if b == 1 { n.neg } else { n.pos };
                    c.set_fill_style(rgba(col, if hot > 0.0 { 0.16 } else { 0.07 }));
                    c.fill();
                    c.set_line_width(5.0);
                    c.set_stroke_style(rgba(col, if hot > 0.0 { 1.0 } else { 0.55 }));
                    c.stroke();
                    set_font(c, 62.0, 700, family::SANS);
                    c.set_text_align_str("center");
                    c.set_fill_style(col);
                    c.fill_text(&text.to_uppercase(), x, y + 22.0);
                })
            });
        }
        let cy = VISUAL_Y + 150.0;
        let rad = 78.0;
        c.begin_path();
        c.arc(W / 2.0, cy, rad, 0.0, PI * 2.0, false);
        c.set_line_width(12.0);
        c.set_stroke_style(n.track);
        c.stroke();
        let m = 1.0 - clamp01((i - o) / (step * 3.0));
        if i >= o && !done {
            c.begin_path();
            c.arc(W / 2.0, cy, rad, -PI / 2.0, -PI / 2.0 + PI * 2.0 * m, false);
            c.set_line_cap("round");
            c.set_stroke_style(n.blue);
            c.stroke();
            c.set_line_cap("butt");
        }
        let label = if done { "?".to_string() } else if i < o { "3".to_string() } else { (3 - l as i64).to_string() };
        let w = if done { progress(i, o + step * 3.0, 0.25) } else if i < o { 1.0 } else { progress(i, o + l * step, 0.2) };
        scaled(c, lerp(1.35, 1.0, ease_out(w)), W / 2.0, cy, |c| {
            set_font(c, 84.0, 700, family::MONO);
            c.set_text_align_str("center");
            c.set_fill_style(n.ink);
            c.fill_text(&label, W / 2.0, cy + 30.0);
        });
        with_alpha(c, ease_out(progress(i, 0.5, 0.4)), |c| sub_line(c, n, &s.b, cy + 150.0, 38.0));
    });
}

fn has_word(text: &str, words: &[&str]) -> bool {
    text.to_lowercase().split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| words.contains(&w))
}

/// `dde`: stamp visual: verdict `a` slams in rotated with a shake, burst and flash.
pub fn visual_stamp(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let text = real_minus(if s.a.is_empty() { "VERDICT" } else { &s.a });
    let col = sign_color(n, &text).unwrap_or_else(|| {
        if has_word(&text, &["bust", "busted", "false", "fake", "myth", "skip", "no", "lost", "rekt"]) {
            n.neg
        } else if has_word(&text, &["true", "confirmed", "yes", "real", "copy"]) {
            n.pos
        } else {
            n.blue
        }
    });
    let kd = STAMP_AT;
    let l = progress(i, kd, 0.16);
    if l <= 0.0 {
        return;
    }
    let shake = (i * 95.0).sin() * 9.0 * (1.0 - progress(i, kd + 0.16, 0.3)) * if l >= 1.0 { 1.0 } else { 0.0 };
    with_alpha(c, a * clamp01(l * 1.6), |c| {
        c.save();
        c.translate(W / 2.0 + shake, VISUAL_Y - 30.0 + shake * 0.4);
        c.rotate(-0.12);
        let k = lerp(2.3, 1.0, l * l);
        c.scale(k, k);
        let u = fit_text(c, &text, &Fit::new(700.0, 230.0, 200.0).max_lines(1).family(family::SANS));
        set_font(c, u.size, 800, family::SANS);
        let w = (c.measure_text(&text) + 120.0).min(860.0);
        let h = u.size * 1.25 + 40.0;
        round_rect_path(c, -w / 2.0, -h / 2.0, w, h, 26.0);
        c.set_fill_style(rgba(col, 0.08));
        c.fill();
        c.set_line_width(12.0);
        c.set_stroke_style(col);
        c.stroke();
        c.set_text_align_str("center");
        c.set_fill_style(col);
        c.fill_text(&text, 0.0, u.size * 0.36);
        c.restore();
    });
    if s.kinetic && i < 5.0 {
        burst(c, W / 2.0, VISUAL_Y - 30.0, i - kd - 0.16, col, 200.0, 560.0);
        let h = 1.0 - progress(i, kd + 0.14, 0.2);
        if i >= kd + 0.14 && h > 0.0 {
            c.set_fill_style(rgba(if n.light { "#FFFFFF" } else { col }, (if n.light { 0.55 } else { 0.25 }) * h));
            c.fill_rect(0.0, 0.0, W, H);
        }
    }
    with_alpha(c, a * ease_out(progress(i, kd + 0.35, 0.4)), |c| sub_line(c, n, &s.b, VISUAL_Y + 200.0, 40.0));
}

/// `hde`: coin visual: a gold coin (symbol `a`) spins in, lands, shines; label `b`.
pub fn visual_coin(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let hc = COIN_LAND_AT;
    let o = VISUAL_Y - 70.0;
    let spin = (1.0 - ease_out(progress(i, 0.0, hc))) * PI * 6.0;
    let h = spin.cos().abs().max(0.04);
    let bob = if i >= hc { ((i - hc) * 2.2).sin() * 10.0 } else { 0.0 };
    let drop = (1.0 - ease_out_back(progress(i, 0.0, 0.5))) * -260.0;
    let p = o + bob + drop;
    with_alpha(c, a, |c| {
        c.save();
        c.begin_path();
        c.ellipse(W / 2.0, o + 220.0 + 70.0, (0.85 + h * 0.15) * 176.0, 22.0, 0.0, 0.0, PI * 2.0, false);
        c.set_fill_style(if n.light { "rgba(0,0,0,0.12)" } else { "rgba(0,0,0,0.45)" });
        c.set_filter("blur(10px)");
        c.fill();
        c.restore();
        let edge = spin.sin() * 22.0;
        c.begin_path();
        c.ellipse(W / 2.0 + edge, p, h * 220.0, 220.0, 0.0, 0.0, PI * 2.0, false);
        c.set_fill_style("#B45309");
        c.fill();
        c.begin_path();
        c.ellipse(W / 2.0, p, h * 220.0, 220.0, 0.0, 0.0, PI * 2.0, false);
        c.set_fill_style(linear_gradient(W / 2.0 - 220.0, p - 220.0, W / 2.0 + 220.0, p + 220.0, &[(0.0, "#FDE68A"), (0.45, "#F59E0B"), (1.0, "#B45309")]));
        c.fill();
        c.begin_path();
        c.ellipse(W / 2.0, p, h * 180.4, 180.4, 0.0, 0.0, PI * 2.0, false);
        c.set_line_width(8.0);
        c.set_stroke_style("rgba(255,255,255,0.35)");
        c.stroke();
        c.save();
        c.translate(W / 2.0, p);
        c.scale(h, 1.0);
        let sym = if s.a.is_empty() { "₿" } else { &s.a };
        let y = fit_text(c, sym, &Fit::new(286.0, 286.0, 250.0).max_lines(1).family(family::SANS));
        set_font(c, y.size, 800, family::SANS);
        c.set_text_align_str("center");
        c.set_text_baseline_str("middle");
        c.set_fill_style("rgba(124,45,18,0.85)");
        c.fill_text(sym, 0.0, y.size * 0.04);
        c.set_text_baseline_str("alphabetic");
        c.restore();
        let b = progress(i, hc + 0.1, 0.55);
        if b > 0.0 && b < 1.0 {
            c.save();
            c.begin_path();
            c.ellipse(W / 2.0, p, h * 220.0, 220.0, 0.0, 0.0, PI * 2.0, false);
            c.clip();
            let v = lerp(W / 2.0 - 352.0, W / 2.0 + 352.0, ease_in_out(b));
            c.set_fill_style(linear_gradient(v - 90.0, 0.0, v + 90.0, 0.0, &[(0.0, "rgba(255,255,255,0)"), (0.5, "rgba(255,255,255,0.7)"), (1.0, "rgba(255,255,255,0)")]));
            c.fill_rect(W / 2.0 - 220.0, p - 220.0, 440.0, 440.0);
            c.restore();
        }
        if s.kinetic && i < 5.0 {
            burst(c, W / 2.0, o, i - hc, "#F59E0B", 220.0, 420.0);
        }
        if !s.b.is_empty() {
            let v = ease_out_back(progress(i, hc + 0.1, 0.35));
            if v > 0.0 {
                scaled(c, lerp(0.6, 1.0, v), W / 2.0, o + 220.0 + 160.0, |c| {
                    with_alpha(c, clamp01(v), |c| {
                        let x = fit_text(c, &s.b, &Fit::new(900.0, 100.0, 84.0).max_lines(1).family(family::SANS));
                        set_font(c, x.size, 700, family::SANS);
                        c.set_text_align_str("center");
                        c.set_fill_style(n.ink);
                        c.fill_text(&s.b, W / 2.0, o + 220.0 + 190.0);
                    })
                });
            }
        }
    });
}

/// `yde`: tier visual: a tier-list board keeping earlier tier beats' items; this
/// beat's `a` ("S:Item") flies onto its row.
pub fn visual_tier(c: &mut Canvas, _f: &Frame, n: &StoryTheme, beats: &[Beat], idx: usize, a: f32, r: f32) {
    let o = &beats[idx];
    let earlier: Vec<TierItem> = beats[..idx].iter().filter(|k| k.visual == "tier").map(|k| parse_tier(&k.a)).collect();
    let cur = parse_tier(&o.a);
    let (rh, gap, bw) = (112.0, 10.0, 960.0);
    let left = W / 2.0 - bw / 2.0;
    let top = VISUAL_Y - TIERS.len() as f32 * (rh + gap) / 2.0 + 30.0;
    let (head, chip_h) = (124.0, 76.0);
    let landed = a >= TIER_LAND_AT;
    let items: Vec<Vec<String>> = TIERS
        .iter()
        .map(|t| {
            let mut v: Vec<String> = earlier.iter().filter(|e| e.tier == *t).map(|e| e.item.clone()).collect();
            if cur.tier == *t {
                v.push(cur.item.clone());
            }
            v
        })
        .collect();
    // chip layout per tier: (x, w, size)
    let layout: Vec<Vec<(f32, f32, f32)>> = items
        .iter()
        .map(|list| {
            let mut size = 36.0;
            let mut ws: Vec<f32>;
            loop {
                set_font(c, size, 700, family::SANS);
                ws = list.iter().map(|t| c.measure_text(t) + size * 1.1).collect();
                let total = ws.iter().sum::<f32>() + (list.len() as f32 - 1.0).max(0.0) * 12.0;
                if total <= bw - head - 36.0 || size <= 20.0 {
                    break;
                }
                size -= 2.0;
            }
            let mut x = left + head + 18.0;
            ws.iter()
                .map(|w| {
                    let r = (x, *w, size);
                    x += w + 12.0;
                    r
                })
                .collect()
        })
        .collect();
    let cur_row = TIERS.iter().position(|t| *t == cur.tier).unwrap_or(3);
    with_alpha(c, r, |c| {
        for (k, tier) in TIERS.iter().enumerate() {
            let y = top + k as f32 * (rh + gap);
            round_rect_path(c, left, y, bw, rh, 18.0);
            c.set_fill_style(if n.light { "rgba(0,0,0,0.05)" } else { "rgba(255,255,255,0.05)" });
            c.fill();
            round_rect_path(c, left, y, head, rh, 18.0);
            c.set_fill_style(tier_color(tier));
            c.fill();
            set_font(c, 64.0, 800, family::SANS);
            c.set_text_align_str("center");
            c.set_fill_style("#111114");
            c.fill_text(tier, left + head / 2.0, y + rh / 2.0 + 23.0);
            for (m, text) in items[k].iter().enumerate() {
                let is_new = k == cur_row && m == items[k].len() - 1;
                if is_new && !landed {
                    continue;
                }
                let (x, w, size) = layout[k][m];
                let cy = y + rh / 2.0;
                let glow = if is_new { 1.0 - clamp01((a - TIER_LAND_AT) / 0.8) } else { 0.0 };
                c.save();
                if glow > 0.0 {
                    c.set_shadow_color(&rgba(tier_color(tier), 0.9));
                    c.set_shadow_blur(glow * 40.0);
                }
                round_rect_path(c, x, cy - chip_h / 2.0, w, chip_h, 16.0);
                c.set_fill_style(n.panel);
                c.fill();
                c.restore();
                round_rect_path(c, x, cy - chip_h / 2.0, w, chip_h, 16.0);
                c.set_line_width(if is_new { 4.0 } else { 2.0 });
                c.set_stroke_style(if is_new { tier_color(tier) } else { n.stroke });
                c.stroke();
                set_font(c, size, 700, family::SANS);
                c.set_text_align_str("center");
                c.set_fill_style(n.ink);
                c.fill_text(text, x + w / 2.0, cy + size * 0.36);
                if is_new {
                    burst(c, x + w / 2.0, cy, a - TIER_LAND_AT, tier_color(tier), 30.0, 170.0);
                }
            }
        }
        if !landed {
            let (x, w, size) = *layout[cur_row].last().unwrap();
            let tx = x + w / 2.0;
            let ty = top + cur_row as f32 * (rh + gap) + rh / 2.0;
            let (sx, sy) = (W / 2.0, top - 90.0);
            let pop = ease_out_back(progress(a, 0.0, 0.25));
            let fly = ease_in_out(progress(a, 0.3, TIER_LAND_AT - 0.3));
            let fx = lerp(sx, tx, fly);
            let fy = lerp(sy, ty, fly);
            let k = lerp(1.35, 1.0, fly) * lerp(0.6, 1.0, pop);
            let col = tier_color(&cur.tier);
            scaled(c, k, fx, fy, |c| {
                with_alpha(c, clamp01(pop * 2.0), |c| {
                    c.save();
                    c.set_shadow_color("rgba(0,0,0,0.35)");
                    c.set_shadow_blur(30.0);
                    round_rect_path(c, fx - w / 2.0, fy - chip_h / 2.0, w, chip_h, 16.0);
                    c.set_fill_style(n.panel);
                    c.fill();
                    c.restore();
                    round_rect_path(c, fx - w / 2.0, fy - chip_h / 2.0, w, chip_h, 16.0);
                    c.set_line_width(4.0);
                    c.set_stroke_style(col);
                    c.stroke();
                    set_font(c, size, 700, family::SANS);
                    c.set_text_align_str("center");
                    c.set_fill_style(n.ink);
                    c.fill_text(&cur.item, fx, fy + size * 0.36);
                })
            });
        }
    });
    if !o.b.is_empty() {
        with_alpha(c, r * ease_out(progress(a, TIER_LAND_AT, 0.4)), |c| sub_line(c, n, &o.b, top + TIERS.len() as f32 * (rh + gap) + 40.0, 40.0));
    }
}

/// `wde(e, text, maxW)`: word wrap for chat bubbles (no character breaking; `[""]` when empty).
pub fn wrap_bubble(c: &Canvas, text: &str, max_w: f32) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for w in text.split_whitespace() {
        let cand = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        if !cur.is_empty() && c.measure_text(&cand) > max_w {
            out.push(std::mem::replace(&mut cur, w.to_string()));
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() { vec![String::new()] } else { out }
}

/// `bde`: chat visual: a phone thread with contact `b`; messages `a` pop in as the
/// line is read (with typing dots before received ones). Earlier chat beats with
/// the same contact stay in the thread.
pub fn visual_chat(c: &mut Canvas, f: &Frame, n: &StoryTheme, beats: &[Beat], idx: usize, local: f32, r: f32) {
    let o = &beats[idx];
    let contact = if o.b.trim().is_empty() { "Unknown".to_string() } else { o.b.trim().to_string() };
    let mut history: Vec<ChatMessage> = Vec::new();
    for k in (0..idx).rev() {
        let t = &beats[k];
        if t.visual == "chat" {
            let name = if t.b.trim().is_empty() { "Unknown" } else { t.b.trim() };
            if name != contact {
                break;
            }
            let mut m = chat_messages(&t.a);
            m.extend(history);
            history = m;
        }
    }
    let msgs = chat_messages(&o.a);
    let times = chat_message_times(&o.a, o.vo_start, o.vo_dur);
    let mut a = local;
    if idx == 0 && !times.is_empty() {
        a = a.max(times[0] + 0.3);
    }
    let (w, h) = (900.0, 1060.0);
    let x = W / 2.0 - w / 2.0;
    let y = VISUAL_Y - h / 2.0 + 40.0;
    let (head, font, line_h, max_w) = (120.0, 40.0, 52.0, 600.0);
    let recv = if n.light { "#E9E9EE" } else { "#2A2A33" };
    let sent = if n.light { n.blue } else { "#2F6BFF" };
    // (message, appear, typing)
    let mut shown: Vec<(ChatMessage, f32, bool)> = history.into_iter().map(|m| (m, 1.0, false)).collect();
    for (k, m) in msgs.iter().enumerate() {
        let since = a - times[k];
        if since >= 0.0 {
            shown.push((m.clone(), clamp01(since / 0.28), false));
        } else if !m.me && since > -0.55 && (k == 0 || a >= times[k - 1] + 0.2) {
            shown.push((m.clone(), clamp01((since + 0.55) / 0.2), true));
        }
    }
    with_alpha(c, r, |c| {
        panel(c, n, x, y, w, h, 54.0);
        c.begin_path();
        c.arc(x + 92.0, y + head / 2.0 + 6.0, 38.0, 0.0, PI * 2.0, false);
        c.set_fill_style(gradient(x + 54.0, 0.0, x + 130.0, 0.0, &f.accent));
        c.fill();
        set_font(c, 38.0, 700, family::SANS);
        c.set_text_align_str("center");
        c.set_fill_style("#FFFFFF");
        c.fill_text(&contact.chars().take(1).collect::<String>().to_uppercase(), x + 92.0, y + head / 2.0 + 20.0);
        set_font(c, 40.0, 700, family::SANS);
        c.set_text_align_str("left");
        c.set_fill_style(n.ink);
        c.fill_text(&contact, x + 152.0, y + head / 2.0 + 20.0);
        c.set_fill_style(n.track);
        c.fill_rect(x + 30.0, y + head + 10.0, w - 60.0, 2.0);
        let top = y + head + 24.0;
        let mut bottom = y + h - 36.0;
        c.save();
        round_rect_path(c, x, top, w, y + h - top, 0.0);
        c.clip();
        set_font(c, font, 500, family::SANS);
        for (m, ap, typing) in shown.iter().rev() {
            if bottom <= top - 200.0 {
                break;
            }
            let lines = if *typing { vec!["•••".to_string()] } else { wrap_bubble(c, &m.text, max_w) };
            let bw = lines.iter().map(|l| c.measure_text(l)).fold(f32::MIN, f32::max) + 56.0;
            let bh = lines.len() as f32 * line_h + 34.0;
            bottom -= (bh + 18.0) * ease_out(*ap);
            let by = bottom;
            let bx = if m.me { x + w - 40.0 - bw } else { x + 40.0 };
            let anchor = if m.me { bx + bw } else { bx };
            scaled(c, lerp(0.6, 1.0, ease_out_back(*ap)), anchor, by + bh, |c| {
                with_alpha(c, clamp01(ap * 1.5), |c| {
                    round_rect_path(c, bx, by, bw, bh, 30.0);
                    c.set_fill_style(if m.me { sent } else { recv });
                    c.fill();
                    if *typing {
                        for j in 0..3 {
                            let bob = (f.t * 9.0 - j as f32 * 0.9).sin() * 6.0;
                            c.begin_path();
                            c.arc(bx + 34.0 + j as f32 * 22.0, by + bh / 2.0 + bob, 7.0, 0.0, PI * 2.0, false);
                            c.set_fill_style(n.sub);
                            c.fill();
                        }
                        return;
                    }
                    c.set_text_align_str("left");
                    c.set_fill_style(if m.me { "#FFFFFF" } else { n.ink });
                    for (k, l) in lines.iter().enumerate() {
                        c.fill_text(l, bx + 28.0, by + 17.0 + line_h * (k as f32 + 0.78));
                    }
                })
            });
        }
        c.restore();
    });
}

/// `vde`: screen visual: the screen recording (`video` = current frame), zoomed per
/// `a` ("12 @0.7,0.3 x2"), with an optional gradient callout `b`. Without a frame a
/// dashed placeholder is drawn.
pub fn visual_screen(c: &mut Canvas, f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32, video: Option<&Pixmap>) {
    let (max_w, max_h) = (1000.0, 1080.0);
    let cy = VISUAL_Y + 30.0;
    let mut bottom = cy + 300.0;
    match video.filter(|v| v.width() > 0 && v.height() > 0) {
        None => with_alpha(c, a, |c| {
            round_rect_path(c, W / 2.0 - 460.0, cy - 300.0, 920.0, 600.0, 28.0);
            c.set_fill_style(if n.light { "rgba(0,0,0,0.04)" } else { "rgba(255,255,255,0.04)" });
            c.fill();
            c.set_line_dash(&[16.0, 14.0]);
            c.set_stroke_style(if n.light { "rgba(0,0,0,0.2)" } else { "rgba(255,255,255,0.2)" });
            c.set_line_width(3.0);
            c.stroke();
            c.set_line_dash(&[]);
            set_font(c, 36.0, 600, family::MONO);
            c.set_fill_style(n.sub);
            c.set_text_align_str("center");
            c.fill_text(if f.text("video").is_empty() { "screen recording goes here" } else { "loading recording…" }, W / 2.0, cy + 12.0);
        }),
        Some(img) => {
            let (vw, vh) = (img.width() as f32, img.height() as f32);
            let z = parse_zoom(&s.a);
            let k = lerp(1.0, z.z, ease_in_out(progress(i, 0.25, 0.7)));
            let (sw, sh) = (vw / k, vh / k);
            let sx = (vw - sw).min((z.x * vw - sw / 2.0).max(0.0));
            let sy = (vh - sh).min((z.y * vh - sh / 2.0).max(0.0));
            let fit = (max_w / vw).min(max_h / vh);
            let (dw, dh) = (vw * fit, vh * fit);
            let dx = W / 2.0 - dw / 2.0;
            let dy = cy - dh / 2.0;
            if a > 0.001 {
                bottom = dy + dh;
            }
            with_alpha(c, a, |c| {
                c.save();
                c.set_shadow_color(&rgba(f.accent[1], 0.35));
                c.set_shadow_blur(60.0);
                round_rect_path(c, dx, dy, dw, dh, 22.0);
                c.set_fill_style("#000");
                c.fill();
                c.restore();
                c.save();
                round_rect_path(c, dx, dy, dw, dh, 22.0);
                c.clip();
                c.draw_image_sub(img, sx, sy, sw, sh, dx, dy, dw, dh);
                c.restore();
                round_rect_path(c, dx, dy, dw, dh, 22.0);
                c.set_line_width(3.0);
                c.set_stroke_style(if n.light { "rgba(0,0,0,0.12)" } else { "rgba(255,255,255,0.16)" });
                c.stroke();
            });
        }
    }
    if !s.b.is_empty() {
        let p = ease_out_back(progress(i, 0.35, 0.35));
        let fitted = fit_text(c, &s.b, &Fit::new(860.0, 140.0, 52.0).max_lines(2));
        let top = bottom + 46.0;
        with_alpha(c, a * clamp01(p), |c| {
            scaled(c, lerp(0.8, 1.0, p), W / 2.0, top + 40.0, |c| {
                set_font(c, fitted.size, 700, family::SANS);
                c.set_text_align_str("center");
                for (k, line) in fitted.lines.iter().enumerate() {
                    let w = c.measure_text(line);
                    let y = top + k as f32 * fitted.lh * 1.15;
                    round_rect_path(c, W / 2.0 - w / 2.0 - 26.0, y, w + 52.0, fitted.lh * 1.08, 18.0);
                    c.set_fill_style(gradient(W / 2.0 - w / 2.0, 0.0, W / 2.0 + w / 2.0, 0.0, &f.accent));
                    c.fill();
                    c.set_fill_style("#FFFFFF");
                    c.fill_text(line, W / 2.0, y + fitted.lh * 0.82);
                }
            })
        });
    }
}

/// `Xz(e, kind, x, y, size, color, lineupR)`: one crosshair shape (cross, plus, dot,
/// circle, t, chevron, x, lineup) with a black outline and glow.
#[allow(clippy::too_many_arguments)]
pub fn crosshair_shape(c: &mut Canvas, kind: &str, x: f32, y: f32, size: f32, color: &str, lineup_r: f32) {
    let o = (size * 0.16).max(5.0);
    let l = size * 0.42;
    let mut segs: Vec<[f32; 4]> = Vec::new();
    let mut dot = false;
    let mut ring = 0.0;
    let i = size;
    match kind {
        "dot" => dot = true,
        "plus" => {
            segs.push([x - i, y, x + i, y]);
            segs.push([x, y - i, x, y + i]);
        }
        "circle" => {
            ring = i * 0.8;
            dot = true;
        }
        "t" => {
            segs.push([x - i - l, y, x - l, y]);
            segs.push([x + l, y, x + i + l, y]);
            segs.push([x, y + l, x, y + i + l]);
        }
        "chevron" => {
            segs.push([x - i * 0.9, y + i * 0.7, x, y]);
            segs.push([x, y, x + i * 0.9, y + i * 0.7]);
        }
        "x" => {
            let g = i * 0.75;
            let w = l * 0.75;
            segs.push([x - w - g, y - w - g, x - w, y - w]);
            segs.push([x + w, y + w, x + w + g, y + w + g]);
            segs.push([x + w, y - w, x + w + g, y - w - g]);
            segs.push([x - w, y + w, x - w - g, y + w + g]);
        }
        "lineup" => {
            segs.push([x - lineup_r, y, x + lineup_r, y]);
            segs.push([x, y - lineup_r * 0.7, x, y + lineup_r * 0.7]);
            dot = true;
        }
        _ => {
            segs.push([x - i - l, y, x - l, y]);
            segs.push([x + l, y, x + i + l, y]);
            segs.push([x, y - i - l, x, y - l]);
            segs.push([x, y + l, x, y + i + l]);
        }
    }
    let p = if kind == "lineup" { o * 0.45 } else { o };
    let pass = |c: &mut Canvas, lw: f32, col: &str, blur: f32| {
        c.save();
        c.set_line_cap("butt");
        c.set_line_width(lw);
        c.set_stroke_style(col);
        c.set_fill_style(col);
        if blur > 0.0 {
            c.set_shadow_color(color);
            c.set_shadow_blur(blur);
        }
        c.begin_path();
        for s in &segs {
            c.move_to(s[0], s[1]);
            c.line_to(s[2], s[3]);
        }
        if !segs.is_empty() {
            c.stroke();
        }
        if ring > 0.0 {
            c.begin_path();
            c.arc(x, y, ring, 0.0, PI * 2.0, false);
            c.stroke();
        }
        if dot {
            c.begin_path();
            c.arc(x, y, (if kind == "dot" { o * 1.25 } else { o * 0.7 }) + (lw - p) / 2.0, 0.0, PI * 2.0, false);
            c.fill();
        }
        c.restore();
    };
    pass(c, p + 8.0, "rgba(0,0,0,0.85)", 0.0);
    pass(c, p, color, 26.0);
    pass(c, p, color, 0.0);
}

/// `Qz(e, x, y, w, h, t, enemy)`: the game scene behind crosshair/radar: dusk sky,
/// ridge, floor grid, crates, a warm light, an optional swaying enemy, vignette.
#[allow(clippy::too_many_arguments)]
pub fn game_backdrop(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, t: f32, enemy: bool) {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    c.set_fill_style(linear_gradient(0.0, y, 0.0, y + h, &[(0.0, "#1E293B"), (0.55, "#334155"), (0.551, "#1F2937"), (1.0, "#0B1120")]));
    c.fill_rect(x, y, w, h);
    let hz = y + h * 0.55;
    c.set_fill_style("#273449");
    c.begin_path();
    c.move_to(x, hz);
    for p in 0..=12 {
        c.line_to(x + w * p as f32 / 12.0, hz - 40.0 - (p as f32 * 1.7).sin().abs() * 50.0);
    }
    c.line_to(x + w, hz);
    c.fill();
    c.set_stroke_style("rgba(148,163,184,0.16)");
    c.set_line_width(2.0);
    for p in -8..=8 {
        c.begin_path();
        c.move_to(cx + p as f32 * 40.0, hz);
        c.line_to(cx + p as f32 * 190.0, y + h);
        c.stroke();
    }
    for p in 1..=5 {
        let m = hz + h * 0.45 * (p as f32 / 5.0).powf(1.8);
        c.begin_path();
        c.move_to(x, m);
        c.line_to(x + w, m);
        c.stroke();
    }
    c.set_fill_style("#475569");
    c.fill_rect(x + 70.0, hz - 150.0, 170.0, 230.0);
    c.fill_rect(x + w - 250.0, hz - 110.0, 190.0, 190.0);
    c.set_fill_style("rgba(255,255,255,0.06)");
    c.fill_rect(x + 70.0, hz - 150.0, 170.0, 14.0);
    c.fill_rect(x + w - 250.0, hz - 110.0, 190.0, 14.0);
    c.set_fill_style(radial_gradient(cx - 120.0, hz - 30.0, 10.0, cx - 120.0, hz - 30.0, 420.0, &[(0.0, "rgba(251,191,36,0.22)"), (1.0, "rgba(251,191,36,0)")]));
    c.fill_rect(x, y, w, h);
    if enemy {
        let ex = cx + 150.0 + (t * 1.3).sin() * 12.0;
        let ey = hz + 40.0;
        let body = |c: &mut Canvas| {
            c.begin_path();
            c.arc(ex, ey - 120.0, 26.0, 0.0, PI * 2.0, false);
            c.fill();
            round_rect_path(c, ex - 36.0, ey - 88.0, 72.0, 112.0, 16.0);
            c.fill();
            c.fill_rect(ex - 26.0, ey + 20.0, 20.0, 60.0);
            c.fill_rect(ex + 6.0, ey + 20.0, 20.0, 60.0);
        };
        c.save();
        c.translate(3.0, 0.0);
        c.set_fill_style("rgba(244,63,94,0.75)");
        body(c);
        c.restore();
        c.set_fill_style("#0F172A");
        body(c);
    }
    c.set_fill_style(radial_gradient(cx, cy, h * 0.3, cx, cy, w * 0.75, &[(0.0, "rgba(0,0,0,0)"), (1.0, "rgba(0,0,0,0.55)")]));
    c.fill_rect(x, y, w, h);
}

fn game_frame_border(c: &mut Canvas, n: &StoryTheme, x: f32, y: f32, w: f32, h: f32, title: &str, count: &str) {
    round_rect_path(c, x, y, w, h, 34.0);
    c.set_line_width(3.0);
    c.set_stroke_style(if n.light { "rgba(0,0,0,0.12)" } else { "rgba(255,255,255,0.14)" });
    c.stroke();
    set_font(c, 26.0, 700, family::MONO);
    c.set_text_align_str("left");
    c.set_fill_style("rgba(255,255,255,0.55)");
    c.fill_text(title, x + 30.0, y + 48.0);
    c.set_text_align_str("right");
    c.fill_text(count, x + w - 30.0, y + 48.0);
}

/// `pde`: crosshair visual: a game scene where the crosshair snaps through the
/// shapes in `a` every 0.5 s, its name under it.
pub fn visual_crosshair(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let shapes = crosshair_shapes(&s.a);
    let (w, h) = (900.0, 620.0);
    let x = (W - w) / 2.0;
    let y = VISUAL_Y - 60.0 - h / 2.0;
    let (cx, cy) = (W / 2.0, y + h / 2.0);
    let p = (((i - CROSSHAIR_START) / CROSSHAIR_STEP).floor().max(0.0) as usize).min(shapes.len() - 1);
    let m = i - CROSSHAIR_START - p as f32 * CROSSHAIR_STEP;
    with_alpha(c, a, |c| {
        c.save();
        round_rect_path(c, x, y, w, h, 34.0);
        c.clip();
        game_backdrop(c, x, y, w, h, i, true);
        if i >= CROSSHAIR_START {
            let g = &shapes[p];
            let k = lerp(1.7, 1.0, ease_out_back(clamp01(m / 0.22)));
            with_alpha(c, clamp01(m / 0.08), |c| crosshair_shape(c, &g.kind, cx, cy, k * 50.0, &g.color, w / 2.0));
            let b = clamp01(m / 0.35);
            if b < 1.0 {
                c.begin_path();
                c.arc(cx, cy, lerp(30.0, 150.0, ease_out(b)), 0.0, PI * 2.0, false);
                c.set_line_width((1.0 - b) * 6.0);
                c.set_stroke_style(rgba(&g.color, (1.0 - b) * 0.8));
                c.stroke();
            }
        }
        c.restore();
        game_frame_border(c, n, x, y, w, h, "OVERLAY", &format!("{}/{}", shapes.len().min(p + 1), shapes.len()));
    });
    if i >= CROSSHAIR_START {
        let g = &shapes[p];
        let k = ease_out_back(clamp01(m / 0.25));
        let ly = y + h + 92.0;
        with_alpha(c, a * clamp01(k), |c| {
            scaled(c, lerp(0.7, 1.0, k), cx, ly, |c| {
                set_font(c, 64.0, 800, family::SANS);
                let tw = c.measure_text(&g.label);
                let d = 34.0;
                let total = tw + d + 22.0;
                c.set_text_align_str("left");
                c.set_fill_style(n.ink);
                c.fill_text(&g.label, cx - total / 2.0 + d + 22.0, ly + 22.0);
                c.begin_path();
                c.arc(cx - total / 2.0 + d / 2.0, ly, d / 2.0, 0.0, PI * 2.0, false);
                c.set_fill_style(g.color.as_str());
                c.fill();
                c.set_line_width(3.0);
                c.set_stroke_style(if n.light { "rgba(0,0,0,0.2)" } else { "rgba(255,255,255,0.3)" });
                c.stroke();
            })
        });
    }
    if !s.b.is_empty() {
        with_alpha(c, a * ease_out(progress(i, CROSSHAIR_START + 0.2, 0.4)), |c| sub_line(c, n, &s.b, y + h + 180.0, 40.0));
    }
}

/// `gde`: radar visual: a ring round the crosshair lighting up on each sound's side,
/// one sound a second, its name and side under it.
pub fn visual_radar(c: &mut Canvas, _f: &Frame, n: &StoryTheme, s: &Beat, i: f32, a: f32) {
    let sounds = radar_sounds(&s.a);
    let (w, h) = (900.0, 620.0);
    let x = (W - w) / 2.0;
    let y = VISUAL_Y - 60.0 - h / 2.0;
    let (cx, cy) = (W / 2.0, y + h / 2.0);
    let ring = 200.0;
    let on = i >= RADAR_START;
    let g = (((i - RADAR_START) / RADAR_STEP).floor().max(0.0) as usize).min(sounds.len() - 1);
    let since = i - RADAR_START - g as f32 * RADAR_STEP;
    let snd = &sounds[g];
    let col: String = snd.color.clone().unwrap_or_else(|| RADAR_COLORS.iter().find(|(k, _)| *k == snd.kind).map_or("#A855F7", |(_, c)| c).to_string());
    let pulses = radar_pulses(snd.kind);
    with_alpha(c, a, |c| {
        c.save();
        round_rect_path(c, x, y, w, h, 34.0);
        c.clip();
        game_backdrop(c, x, y, w, h, i, false);
        let ang = (snd.deg - 90.0) * PI / 180.0;
        let mut k: f32 = 0.0;
        if on {
            for &t in pulses {
                if since >= t {
                    k = k.max((-(since - t) / if snd.kind == "shot" { 0.34 } else { 0.2 }).exp());
                }
            }
        }
        let strength = if on { 0.32 + k * 0.68 } else { 0.0 };
        if on {
            let tx = cx + ang.cos() * (w / 2.0);
            let ty = cy + ang.sin() * (h / 2.0);
            c.set_fill_style(radial_gradient(tx, ty, 10.0, tx, ty, 330.0, &[(0.0, &rgba(&col, strength * 0.42)), (1.0, &rgba(&col, 0.0))]));
            c.fill_rect(x, y, w, h);
        }
        c.begin_path();
        c.arc(cx, cy, ring, 0.0, PI * 2.0, false);
        c.set_line_width(30.0);
        c.set_stroke_style("rgba(2,6,23,0.42)");
        c.stroke();
        c.set_line_width(2.0);
        c.set_stroke_style("rgba(255,255,255,0.2)");
        for r in [ring - 15.0, ring + 15.0] {
            c.begin_path();
            c.arc(cx, cy, r, 0.0, PI * 2.0, false);
            c.stroke();
        }
        crosshair_shape(c, "cross", cx, cy, 18.0, "#FFFFFF", w / 2.0);
        if on {
            let half = (if snd.kind == "shot" { 36.0 } else { 28.0 }) * PI / 180.0;
            c.save();
            c.set_line_cap("round");
            for q in 0..5 {
                let m = half * (1.0 - q as f32 * 0.18);
                c.begin_path();
                c.arc(cx, cy, ring, ang - m, ang + m, false);
                c.set_line_width(24.0);
                c.set_shadow_color(&col);
                c.set_shadow_blur(if q == 4 { strength * 60.0 } else { 0.0 });
                c.set_stroke_style(rgba(&col, strength * (0.2 + q as f32 * 0.12)));
                c.stroke();
            }
            c.begin_path();
            c.arc(cx, cy, ring, ang - half * 0.16, ang + half * 0.16, false);
            c.set_line_width(10.0);
            c.set_stroke_style(format!("rgba(255,255,255,{:.3})", k * 0.85));
            c.stroke();
            for &t in pulses {
                let m = (since - t) / 0.6;
                if !(0.0..1.0).contains(&m) {
                    continue;
                }
                let spread = PI * 11.0 / 180.0;
                c.begin_path();
                c.arc(cx, cy, ring + 34.0 + ease_out(m) * 120.0, ang - spread, ang + spread, false);
                c.set_line_width((1.0 - m) * 14.0 + 2.0);
                c.set_shadow_color(&col);
                c.set_shadow_blur((1.0 - m) * 24.0);
                c.set_stroke_style(rgba(&col, (1.0 - m) * 0.95));
                c.stroke();
            }
            c.restore();
        }
        c.restore();
        game_frame_border(c, n, x, y, w, h, "SOUND RADAR", &format!("{}/{}", sounds.len().min(g + 1), sounds.len()));
    });
    if on {
        let k = ease_out_back(clamp01(since / 0.25));
        let ly = y + h + 92.0;
        with_alpha(c, a * clamp01(k), |c| {
            scaled(c, lerp(0.7, 1.0, k), cx, ly, |c| {
                set_font(c, 64.0, 800, family::SANS);
                let side = format!("  {}", snd.dir);
                let tw = c.measure_text(&snd.label);
                let sw = c.measure_text(&side);
                let d = 34.0;
                let total = tw + sw + d + 22.0;
                let left = cx - total / 2.0;
                c.set_text_align_str("left");
                c.set_fill_style(n.ink);
                c.fill_text(&snd.label, left + d + 22.0, ly + 22.0);
                c.set_fill_style(col.as_str());
                c.fill_text(&side, left + d + 22.0 + tw, ly + 22.0);
                c.begin_path();
                c.arc(left + d / 2.0, ly, d / 2.0, 0.0, PI * 2.0, false);
                c.set_fill_style(col.as_str());
                c.fill();
                c.set_line_width(3.0);
                c.set_stroke_style(if n.light { "rgba(0,0,0,0.2)" } else { "rgba(255,255,255,0.3)" });
                c.stroke();
            })
        });
    }
    if !s.b.is_empty() {
        with_alpha(c, a * ease_out(progress(i, RADAR_START + 0.2, 0.4)), |c| sub_line(c, n, &s.b, y + h + 180.0, 40.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_format() {
        assert_eq!(format_chart_value("$~", 41.0), "$41");
        assert_eq!(format_chart_value("$~", 7_500_000.0), "$7.5M");
        assert_eq!(format_chart_value("$~", 1_260_000_000.0), "$1.26B");
        assert_eq!(format_chart_value("$~", 250_000_000.0), "$250M");
        assert_eq!(format_chart_value("~", 12_400.0), "12K");
        assert_eq!(format_chart_value("$%M", 12.34), "$12.3M");
        assert_eq!(format_chart_value("", 1234.4), "1,234");
        assert_eq!(format_chart_value("x", 9.96), "10.0");
    }

    #[test]
    fn chart_parse() {
        assert_eq!(chart_values("0.2,0.5,7.3"), vec![0.2, 0.5, 7.3]);
        let p = chart_points("2010:41;2013:7500000");
        assert_eq!(p[0], ChartPoint { label: "2010".into(), v: 41.0 });
        assert_eq!(p[1].v, 7_500_000.0);
        assert_eq!(chart_points("a:b:−3")[0], ChartPoint { label: "a:b".into(), v: -3.0 });
    }

    #[test]
    fn radar_parse() {
        let r = radar_sounds("Footsteps:left;Gunshot:right:#ff0000;Reload:front-left;Thing:100");
        assert_eq!(r[0].deg, 270.0);
        assert_eq!(r[0].kind, "steps");
        assert_eq!(r[0].dir, "left");
        assert_eq!(r[1].kind, "shot");
        assert_eq!(r[1].color.as_deref(), Some("#ff0000"));
        assert_eq!(r[2].deg, 315.0);
        assert_eq!(r[2].dir, "front left");
        assert_eq!(r[3].deg, 100.0);
        assert_eq!(r[3].dir, "right");
        assert_eq!(radar_sounds("").len(), 3);
        assert_eq!(radar_sounds(":?")[0].label, "Sound");
    }

    #[test]
    fn tier_and_crosshair_parse() {
        assert_eq!(parse_tier("s: Bitcoin"), TierItem { tier: "S".into(), item: "Bitcoin".into() });
        assert_eq!(parse_tier("F-Rug"), TierItem { tier: "F".into(), item: "Rug".into() });
        assert_eq!(parse_tier("Something"), TierItem { tier: "C".into(), item: "Something".into() });
        let x = crosshair_shapes("cross;dot:#abc;Weird Shape");
        assert_eq!(x[0].label, "Cross");
        assert_eq!(x[1].color, "#abc");
        assert_eq!(x[2].kind, "weirdshape");
        assert_eq!(x[2].label, "Weird Shape");
        assert_eq!(x[2].color, CROSSHAIR_COLORS[2]);
    }
}
