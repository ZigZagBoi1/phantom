//! `meme` scene: hard-cut meme panels (caption bar / impact / over layouts) showing
//! an image, a part of the video, the mascot acting, or plain text. Port of `Vde`
//! (deobfuscated.js 87562–87889).

use std::f32::consts::PI;

use super::clip::{fake_video, FAKE_H, FAKE_W};
use super::kit::{self, *};
use super::narrated::{beat_narration, fnv997, picture_standin, voice_and_brand_fields, VoiceDefaults};
use crate::{Canvas, FieldDef, FrameCtx, Narration, Preset};

pub struct Meme;

#[derive(Clone, Copy)]
struct Area {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Area {
    fn rect(self) -> Rect {
        Rect { x: self.x, y: self.y, w: self.w, h: self.h }
    }
}

/// `Wx`: stars removed, trimmed.
fn clean(s: &str) -> String {
    s.replace('*', "").trim().to_string()
}

/// `zde(t, beat)`: the media's natural size, if the panel has media.
fn media_size(b: &Beat) -> Option<(f32, f32)> {
    match b.visual.as_str() {
        "image" => {
            let (path, _) = parse_image_ref(&b.a);
            Some(load_image(&path).map_or((1080.0, 1080.0), |p| (p.width() as f32, p.height() as f32)))
        }
        // NOTE: the stand-in recording has the 16:9 shape of a usual video.
        "screen" => Some((1920.0, 1080.0)),
        "char" => Some((1080.0, 1080.0)),
        _ => None,
    }
}

/// `a(img, w, h, sx, sy, sw, sh)` inside `Wde`: cover-draw a source rect into the area.
#[allow(clippy::too_many_arguments)]
fn cover(c: &mut Canvas, img: &tiny_skia::Pixmap, area: Area, sx: f32, sy: f32, sw: f32, sh: f32) {
    let p = (area.w / sw).max(area.h / sh);
    let (m, g) = (sw * p, sh * p);
    c.draw_image_sub(img, sx, sy, sw, sh, area.x + (area.w - m) / 2.0, area.y + (area.h - g) / 2.0, m, g);
}

/// Seconds into the video a screen panel starts at (the number in `a`).
fn screen_start(a: &str) -> f32 {
    a.split_whitespace().next().filter(|t| !t.starts_with('@')).map_or(0.0, |t| t.parse().unwrap_or(0.0))
}

/// Pose of one arm: (upper angle, lower angle) from straight down, outward positive.
fn arm_pose(action: &str, right: bool, t: f32, local: f32) -> (f32, f32) {
    let wig = (t * 7.0).sin();
    match (action, right) {
        ("point", true) => (2.0, 0.1),
        ("point", false) => (0.25, 0.1),
        ("present", _) => (1.15, 0.35),
        ("shrug", _) => (0.55, 1.9),
        ("shock", _) => (2.5, 0.35),
        ("cheer", _) => (2.6 + wig * 0.12, 0.2),
        ("think", true) => (-0.3, 3.74),
        ("think", false) => (0.3, 0.6),
        ("wave", true) => (2.35, 0.3 + wig * 0.45),
        ("wave", false) => (0.25, 0.1),
        ("facepalm", true) => (-0.4, 4.04),
        ("facepalm", false) => (0.2, 0.05),
        ("sad", _) => (0.08, 0.0),
        ("laugh", _) => (0.5, 1.4 + (local * 14.0).sin() * 0.15),
        (_, true) => (0.45, 0.9 + (t * 5.0).sin() * 0.35),
        (_, false) => (0.3, 0.2),
    }
}

/// Built-in 2D stand-in for the 3D mascot acting out a move, around (540, 1150) in
/// frame space (the crop the panel shows is y 612–1692).
/// NOTE: the original rendered the three.js mascot rig (`Y4`), which Phantom does not
/// have for this scene; this flat character keeps the colour, the move and the mouth.
fn draw_mascot(c: &mut Canvas, f: &Frame, b: &Beat, action: &str, local: f32) {
    let body = character_color(f);
    let dark = shade(&body, -0.35);
    let light = shade(&body, 0.25);
    let t = f.t;
    let hop = match action {
        "cheer" => (local * 7.0).sin().abs() * 40.0,
        "laugh" => (local * 14.0).sin().abs() * 12.0,
        "shock" => (1.0 - ease_out(progress(local, 0.0, 0.25))) * -60.0,
        _ => (t * 2.4).sin() * 6.0,
    };
    let sag = if action == "sad" { 28.0 } else { 0.0 };
    let (cx, foot) = (540.0, 1620.0);
    let (bw, bh) = (360.0, 520.0 - sag);
    let top = foot - bh - hop;
    // floor shadow
    c.set_fill_style("rgba(0,0,0,0.18)");
    c.begin_path();
    c.ellipse(cx, foot + 8.0, 210.0 - hop * 0.8, 30.0, 0.0, 0.0, PI * 2.0, false);
    c.fill();
    // legs
    c.set_stroke_style(dark.as_str());
    c.set_line_cap("round");
    c.set_line_width(56.0);
    for s in [-1.0, 1.0] {
        c.begin_path();
        c.move_to(cx + s * 80.0, top + bh - 60.0);
        c.line_to(cx + s * 90.0, foot - 24.0 - hop * 0.2);
        c.stroke();
    }
    // arms (behind the body only when they hang down)
    let shoulder_y = top + 180.0;
    let draw_arm = |c: &mut Canvas, right: bool| {
        let s = if right { 1.0 } else { -1.0 };
        let (ua, la) = arm_pose(action, right, t, local);
        let (sx, sy) = (cx + s * (bw / 2.0 - 30.0), shoulder_y);
        let (ex, ey) = (sx + s * ua.sin() * 150.0, sy + ua.cos() * 150.0);
        let a2 = ua + la;
        let (hx, hy) = (ex + s * a2.sin() * 130.0, ey + a2.cos() * 130.0);
        c.set_stroke_style(body.as_str());
        c.set_line_width(54.0);
        c.set_line_cap("round");
        c.set_line_join("round");
        c.begin_path();
        c.move_to(sx, sy);
        c.line_to(ex, ey);
        c.line_to(hx, hy);
        c.stroke();
        c.set_fill_style(light.as_str());
        c.begin_path();
        c.arc(hx, hy, 36.0, 0.0, PI * 2.0, false);
        c.fill();
        c.set_stroke_style(dark.as_str());
        c.set_line_width(5.0);
        c.stroke();
    };
    // body
    c.save();
    c.set_shadow_color("rgba(0,0,0,0.25)");
    c.set_shadow_blur(30.0);
    round_rect_path(c, cx - bw / 2.0, top, bw, bh, 170.0);
    c.set_fill_style(crate::canvas::linear_gradient(cx - bw / 2.0, top, cx + bw / 2.0, top + bh, &[(0.0, &light), (0.55, &body), (1.0, &dark)]));
    c.fill();
    c.restore();
    round_rect_path(c, cx - bw / 2.0, top, bw, bh, 170.0);
    c.set_stroke_style(dark.as_str());
    c.set_line_width(6.0);
    c.stroke();
    // belly
    c.set_fill_style("rgba(255,255,255,0.16)");
    c.begin_path();
    c.ellipse(cx, top + bh * 0.68, bw * 0.3, bh * 0.2, 0.0, 0.0, PI * 2.0, false);
    c.fill();
    draw_arm(c, false);
    draw_arm(c, true);
    // eyes
    let eye_y = top + 150.0;
    let look = match action {
        "think" => (14.0, -16.0),
        "point" => (18.0, 0.0),
        "sad" => (0.0, 14.0),
        _ => ((t * 0.7).sin() * 6.0, 0.0),
    };
    let blink = ((t * 0.9).sin() > 0.985) as u8 as f32;
    let wide = if action == "shock" { 1.3 } else { 1.0 };
    for s in [-1.0, 1.0] {
        let ex = cx + s * 70.0;
        if action == "laugh" {
            c.set_stroke_style("#111");
            c.set_line_width(10.0);
            c.begin_path();
            c.arc(ex, eye_y + 10.0, 28.0, PI * 1.1, PI * 1.9, false);
            c.stroke();
            continue;
        }
        let ry = 46.0 * wide * (1.0 - blink * 0.9);
        c.set_fill_style("#FFFFFF");
        c.begin_path();
        c.ellipse(ex, eye_y, 40.0 * wide, ry, 0.0, 0.0, PI * 2.0, false);
        c.fill();
        c.set_stroke_style("#111");
        c.set_line_width(5.0);
        c.stroke();
        if blink < 1.0 {
            c.set_fill_style("#111");
            c.begin_path();
            c.arc(ex + look.0, eye_y + look.1 + 4.0, 18.0 / wide, 0.0, PI * 2.0, false);
            c.fill();
            c.set_fill_style("#FFFFFF");
            c.begin_path();
            c.arc(ex + look.0 + 6.0, eye_y + look.1 - 3.0, 6.0, 0.0, PI * 2.0, false);
            c.fill();
        }
        if action == "sad" {
            c.set_stroke_style("#111");
            c.set_line_width(8.0);
            c.begin_path();
            c.move_to(ex - s * 40.0, eye_y - 74.0);
            c.line_to(ex + s * 30.0, eye_y - 56.0);
            c.stroke();
        }
    }
    // mouth: lip sync while the line is read, else the move's expression
    let speak = mouth_open(&b.say, local, b.vo_start, b.vo_dur);
    let my = top + 270.0;
    c.set_fill_style("#3B0A1A");
    c.set_stroke_style("#111");
    c.set_line_width(6.0);
    let open = match action {
        "shock" => 1.0,
        "laugh" | "cheer" => 0.75,
        _ => speak,
    };
    if open > 0.08 {
        c.begin_path();
        c.ellipse(cx, my, 46.0 + open * 10.0, 10.0 + open * 40.0, 0.0, 0.0, PI * 2.0, false);
        c.fill();
        c.stroke();
    } else {
        c.begin_path();
        if action == "sad" {
            c.arc(cx, my + 30.0, 44.0, PI * 1.2, PI * 1.8, false);
        } else {
            c.arc(cx, my - 24.0, 50.0, PI * 0.2, PI * 0.8, false);
        }
        c.set_line_width(9.0);
        c.stroke();
    }
    if action == "think" {
        for (k, (dx, dy, r)) in [(150.0, -60.0, 14.0), (190.0, -110.0, 22.0), (250.0, -180.0, 34.0)].iter().enumerate() {
            let a = clamp01((local - 0.15 * k as f32) / 0.2);
            with_alpha(c, a, |c| {
                c.set_fill_style("rgba(255,255,255,0.9)");
                c.begin_path();
                c.arc(cx + dx, top + dy, *r, 0.0, PI * 2.0, false);
                c.fill();
            });
        }
    }
}

/// `Wde(e, t, beat, local, area)`: the panel media.
fn panel_media(c: &mut Canvas, f: &Frame, b: &Beat, local: f32, area: Area, transparent: bool) {
    if transparent && b.visual == "screen" {
        // NOTE: the clip plays underneath: leave the area see-through.
        return;
    }
    c.set_fill_style("#000");
    c.fill_rect(area.x, area.y, area.w, area.h);
    match b.visual.as_str() {
        "image" => {
            let (path, _) = parse_image_ref(&b.a);
            match load_image(&path) {
                Some(p) => cover(c, &p, area, 0.0, 0.0, p.width() as f32, p.height() as f32),
                None => {
                    // NOTE: stand-in picture instead of the user's meme template / photo.
                    let s = picture_standin(fnv997(&b.a));
                    cover(c, &s.pix, area, 0.0, 0.0, s.width(), s.height());
                }
            }
        }
        "screen" => {
            // NOTE: stand-in recording (see clip::fake_video) instead of the video field.
            let v = fake_video(screen_start(&b.a) + local);
            let (vw, vh) = (FAKE_W as f32, FAKE_H as f32);
            let l = parse_zoom(&b.a);
            let z = lerp(1.0, l.z, ease_in_out(progress(local, 0.2, 0.6)));
            let (h, u) = (vw / z, vh / z);
            let sx = (vw - h).min((l.x * vw - h / 2.0).max(0.0));
            let sy = (vh - u).min((l.y * vh - u / 2.0).max(0.0));
            cover(c, &v.pix, area, sx, sy, h, u);
        }
        "char" => {
            let art = match f.text("art").as_str() {
                a @ ("3d" | "cartoon" | "ps2") => a.to_string(),
                _ => "3d".into(),
            };
            let act = b.a.trim().to_lowercase();
            let act = if is_character_action(&act) { act } else { "talk".into() };
            // Only the square the panel shows (y = H*0.6 - W/2 .. + W) is rendered.
            let y0 = H * 0.6 - W / 2.0;
            let mut off = Canvas::new(W as u32, W as u32);
            off.translate(0.0, -y0);
            mascot_backdrop(&mut off, f.t, &art, 0);
            draw_mascot(&mut off, f, b, &act, local);
            cover(c, &off.pix, area, 0.0, 0.0, W, W);
        }
        _ => {}
    }
}

/// `o3`: classic impact text at the top or bottom of the area.
fn impact_text(c: &mut Canvas, text: &str, area: Area, top: bool, pop: f32) {
    let a = clean(text).to_uppercase();
    if a.is_empty() {
        return;
    }
    let r = fit_text(c, &a, &Fit::new(area.w - 70.0, 420f32.min(area.h * 0.34), 120.0).min(44.0).max_lines(3).weight(400).family(family::IMPACT).lh(1.04));
    let o = r.lines.len() as f32 * r.lh;
    let l = if top { (area.y + 26.0).max(230.0) } else { (area.y + area.h - 26.0).min(1560.0) - o };
    scaled(c, lerp(0.85, 1.0, ease_out_back(pop)), W / 2.0, l + o / 2.0, |c| {
        set_font(c, r.size, 400, family::IMPACT);
        c.set_text_align_str("center");
        c.set_line_join("round");
        for (h, line) in r.lines.iter().enumerate() {
            let y = l + r.lh * (h as f32 + 0.86);
            c.set_line_width(r.size * 0.16);
            c.set_stroke_style("#000");
            c.stroke_text(line, W / 2.0, y);
            c.set_fill_style("#FFF");
            c.fill_text(line, W / 2.0, y);
        }
    });
}

/// `W8`: meme-look caption over the picture with a soft dark band.
fn over_text(c: &mut Canvas, text: &str, y: f32, pop: f32, max: f32) -> f32 {
    let a = clean(text);
    if a.is_empty() {
        return y;
    }
    let r = fit_text(c, &a, &Fit::new(940.0, 400.0, max).min(40.0).max_lines(4).weight(900).family(family::MEME));
    let o = r.lines.len() as f32 * r.lh;
    c.set_fill_style(crate::canvas::linear_gradient(
        0.0,
        y - 120.0,
        0.0,
        y + o + 120.0,
        &[(0.0, "rgba(0,0,0,0)"), (0.5, "rgba(0,0,0,0.38)"), (1.0, "rgba(0,0,0,0)")],
    ));
    c.fill_rect(0.0, y - 120.0, W, o + 240.0);
    with_alpha(c, clamp01(pop * 2.0), |c| {
        scaled(c, lerp(0.88, 1.0, ease_out_back(pop)), W / 2.0, y + o / 2.0, |c| {
            set_font(c, r.size, 900, family::MEME);
            c.set_text_align_str("center");
            c.set_line_join("round");
            for (h, line) in r.lines.iter().enumerate() {
                let ly = y + r.lh * (h as f32 + 0.82);
                c.set_line_width(r.size * 0.22);
                c.set_stroke_style("#000");
                c.stroke_text(line, W / 2.0, ly);
                c.set_fill_style("#FFF");
                c.fill_text(line, W / 2.0, ly);
            }
        })
    });
    y + o
}

/// `$de`: a text-only panel (black, white, or a phone notes page).
fn text_panel(c: &mut Canvas, b: &Beat, local: f32) {
    let s = b.a.trim().to_lowercase();
    let i = clean(&b.headline);
    if s == "notes" {
        c.set_fill_style("#FFFFFF");
        c.fill_rect(0.0, 0.0, W, H);
        set_font(c, 40.0, 600, family::BOARD);
        c.set_fill_style("#E0A800");
        c.set_text_align_str("left");
        c.fill_text("‹ Notes", 60.0, 290.0);
        c.set_stroke_style("rgba(0,0,0,0.06)");
        c.set_line_width(2.0);
        let mut h = 420.0;
        while h < H {
            c.begin_path();
            c.move_to(60.0, h);
            c.line_to(W - 60.0, h);
            c.stroke();
            h += 74.0;
        }
        let r = fit_text(c, &i, &Fit::new(W - 140.0, 1100.0, 64.0).min(34.0).weight(600).family(family::BOARD).lh(1.25));
        set_font(c, r.size, 600, family::BOARD);
        c.set_fill_style("#111");
        for (u, line) in r.lines.iter().enumerate() {
            c.fill_text(line, 70.0, 400.0 + r.lh * (u as f32 + 0.8));
        }
        return;
    }
    let dark = s != "white";
    c.set_fill_style(if dark { "#000" } else { "#FFF" });
    c.fill_rect(0.0, 0.0, W, H);
    let r = fit_text(c, &i, &Fit::new(920.0, 1000.0, 96.0).min(40.0).weight(800).family(family::MEME).lh(1.16));
    let o = 940.0 - r.lines.len() as f32 * r.lh / 2.0;
    let l = ease_out(progress(local, 0.0, 0.12));
    with_alpha(c, lerp(0.6, 1.0, l), |c| {
        set_font(c, r.size, 800, family::MEME);
        c.set_fill_style(if dark { "#FFF" } else { "#000" });
        c.set_text_align_str("center");
        for (h, line) in r.lines.iter().enumerate() {
            c.fill_text(line, W / 2.0, o + r.lh * (h as f32 + 0.82));
        }
    });
}

/// `Hde(e, t, beats, i, local)`: one panel.
fn panel(c: &mut Canvas, f: &Frame, beats: &[Beat], s: usize, i: f32, transparent: bool) {
    let a = &beats[s];
    if !transparent {
        c.set_fill_style("#000");
        c.fill_rect(0.0, 0.0, W, H);
    }
    let o = camera(a, i, Rect::FRAME);
    c.save();
    c.translate(W / 2.0 + o.dx, H / 2.0 + o.dy);
    if o.rot != 0.0 {
        c.rotate(o.rot);
    }
    c.translate(-W / 2.0, -H / 2.0);
    if a.visual == "text" {
        text_panel(c, a, i);
        c.restore();
        return;
    }
    let l = if !a.layout.is_empty() {
        a.layout.clone()
    } else {
        let v = f.text("layout");
        if v.is_empty() { "top".into() } else { v }
    };
    let (mw, mh) = media_size(a).unwrap_or((1080.0, 1080.0));
    let ratio = mh / mw;
    let u = if s == 0 { 1.0 } else { progress(i, 0.0, 0.16) };
    let area = if l == "over" {
        Area { x: 0.0, y: 0.0, w: W, h: H }
    } else if l == "impact" {
        let g = 1500f32.min(W * ratio);
        Area { x: 0.0, y: 960.0 - g / 2.0, w: W, h: g }
    } else {
        let g = clean(&a.headline);
        let w = if g.is_empty() {
            None
        } else {
            Some(fit_text(c, &g, &Fit::new(960.0, 520.0, 64.0).min(36.0).max_lines(6).weight(800).family(family::MEME).lh(1.18)))
        };
        let y = w.as_ref().map_or(0.0, |w| w.lines.len() as f32 * w.lh + 70.0);
        let b = (1500.0 - y).min(W * ratio);
        let v = (960.0 - (y + b) / 2.0).max(230.0);
        if let Some(w) = &w {
            c.set_fill_style("#FFFFFF");
            c.fill_rect(0.0, v, W, y);
            set_font(c, w.size, 800, family::MEME);
            c.set_fill_style("#000");
            c.set_text_align_str("left");
            for (k, line) in w.lines.iter().enumerate() {
                c.fill_text(line, 60.0, v + 35.0 + w.lh * (k as f32 + 0.8));
            }
        }
        Area { x: 0.0, y: v + y, w: W, h: b }
    };
    c.save();
    c.begin_path();
    c.rect(area.x, area.y, area.w, area.h);
    c.clip();
    let p = camera(a, i, area.rect());
    let m = if s == 0 { 1.0 } else { lerp(1.05, 1.0, ease_out(progress(i, 0.0, 0.14))) };
    c.translate(area.x + area.w / 2.0, area.y + area.h / 2.0);
    c.scale(p.z * m, p.z * m);
    c.translate(-p.fx, -p.fy);
    panel_media(c, f, a, i, area, transparent);
    c.restore();
    if l == "impact" {
        impact_text(c, &a.headline, area, true, u);
        if a.visual != "char" && !a.b.is_empty() {
            impact_text(c, &a.b, area, false, u);
        }
    } else if l == "over" {
        over_text(c, &a.headline, 330.0, u, 84.0);
        if a.visual != "char" && !a.b.is_empty() {
            over_text(c, &a.b, 1330.0, u, 70.0);
        }
    }
    if a.visual == "char" && !a.b.is_empty() {
        let g = ease_out_back(progress(i, 0.25, 0.3));
        with_alpha(c, clamp01(g), |c| impact_text(c, &a.b, Area { x: area.x, y: area.y + area.h * 0.04, w: area.w, h: area.h }, true, g));
    }
    c.restore();
}

fn draw_meme(c: &mut Canvas, f: &Frame, transparent: bool) {
    let beats = f.beats();
    if beats.is_empty() {
        return;
    }
    let s = f.t.min(f.timing.body - 0.001);
    let (i, r) = beat_at(&beats, s).unwrap_or((0, s));
    panel(c, f, &beats, i, r, transparent);
    post_effects(c, &beats[i], r);
}

impl Preset for Meme {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { "meme" }
    fn name(&self) -> &'static str { "Meme" }
    fn about(&self) -> &'static str { "Hard-cut meme panels: caption bar, impact or over text on a picture, clip or the mascot." }

    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![
            FieldDef::lines("beats", "Panels", MEME_BEATS_DEFAULT, MEME_BEATS_HELP),
            FieldDef::select("layout", "Text layout", "top", &["top", "impact", "over"]).with_help(
                "top = the caption in a white bar above the picture (the modern meme); impact = big white outlined text at the top and the bottom of the picture (classic); over = the meme-look caption over the picture, which fills the screen (POV / reaction edits).",
            ),
            FieldDef::text("video", "Video", "")
                .with_help("The clip screen panels show (a stream clip, a screen recording, the user's own footage)."),
            FieldDef::select("art", "Mascot look", "3d", &["3d", "cartoon", "ps2"]).with_help("How the mascot in char panels looks."),
            FieldDef::text("char_name", "Character name", "the mascot"),
            FieldDef::text("char_color", "Character colour", "#8B5CF6").with_help("Body colour as #RRGGBB."),
            FieldDef::number("gap", "Pause after a line (s)", 0.35, 0.0, 1.5, 0.05).with_help("(hidden)"),
        ];
        f.extend(voice_and_brand_fields(&VoiceDefaults {
            voiceover: false,
            sfx_volume: 0.7,
            bed: "goofy",
            bed_volume: 0.55,
            wps: 3.4,
            wps_help: "(hidden)",
            loop_default: true,
            loop_label: "Loop",
            loop_help: "No end card: the reel replays from the first panel.",
        }));
        f
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help("meme") }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing("meme", ctx.fields).total }

    fn narration(&self, ctx: &FrameCtx) -> Vec<Narration> { beat_narration(ctx) }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = kit::FrameAssets::from_fields(ctx.fields);
        let transparent = ctx.transparent;
        kit::render_frame(ctx, c, "meme", &assets, |c, f| draw_meme(c, f, transparent));
    }
}

const MEME_BEATS_DEFAULT: &str = "2.4 | me opening the fridge for the 9th time hoping new food appeared | char | think\n2.0 | the same 3 eggs: | char | shock | | | zoom boom shake\n2.4 | me after doing one (1) thing today | char | cheer\n2.4 | my body: time for a 4 hour nap | char | sad | | | fry bass";

const MEME_BEATS_HELP: &str = "One panel per line: seconds | caption | media | a | b | say | flags. caption = the meme text (where it goes: layout). media: image (a = an image file: a meme template, a screenshot, a photo; b = bottom text in the impact layout) · screen (a part of the video field: a = the second to start at, optionally \"@0.6,0.4 x2\" to zoom there; b = bottom text in the impact layout) · char (the mascot acting it out: a = its move: talk, point, present, shrug, shock, cheer, think, wave, facepalm, sad, laugh; b = a big word over it) · text (just the caption, big: a = white, black or notes for the look). Panels cut hard, each with a pop. say = what the voice reads on that panel when voice-over is on (default the caption; - = silent). Flags: top / impact / over (this panel's layout), pause=0.5. Effects (flags, any number): sounds boom (deep vine-boom hit), horn (air horn), scratch (record scratch), ding, buzzer (wrong answer), boing, honk (clown horn), sad (sad trombone), bass (distorted bass drop), whoosh, pop, impact, riser; picture effects zoom (sudden punch-in, zoom=0.5,0.3 onto that point of the frame), shake, fry (deep-fried colours), flash (white flash), freeze (the video stops), slowzoom (slow push-in). Each plays at the start of the beat, or add @seconds into the beat: \"zoom@1.2=0.45,0.3 boom@1.2 shake@1.2\". Use them on the punchline, not on every beat. Real recorded sounds (flags too, same @seconds): coin (coins), cash (banknotes), paper (paper / a page), book (a book), door (a door), creak (a creak), keys (keys / a lock), step (footsteps), punch (a punch), thud (a body or bag hitting the floor), clang (metal), bell (a bell), glass (glass), drink (a sip), cloth (clothes moving), splash (a splash), squish (a squish), phone (a phone buzz), ring (a phone ringing), camera (a camera shutter), chop (a knife / a chop), swish (a fast swish), engine (a car starting), cardoor (a car door), dog (a dog), cat (a cat), squeak (a squeaky toy), thunder (thunder), applause (applause), uiclick (an app click), uiok (an app confirm chime), uierror (an app error), laser (an 8-bit laser), zap (an 8-bit zap), powerup (an 8-bit power-up), jump (an 8-bit jump), blip (an 8-bit blip), nes (an 8-bit jingle), pizzi (a plucky comedy sting), sax (a sax sting), stinger (a short music hit). Each one needs a cause on screen at that moment (a coin on the coins, door when a door moves): what made it, where, why now.";
