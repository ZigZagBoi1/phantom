//! `post` scene — a social post types itself out, numbers tick up, a punchline lands.
//! Port of `xne` / `vne` / `kne` (renderer deobfuscated.js ~55956–56127).

use serde_json::json;

use super::kit::{self, *};
use crate::{Canvas, FieldDef, FrameCtx, Preset};

pub struct Post;

const ID: &str = "post";
/// `Ph`: card left edge.
const PH: f32 = 60.0;
/// `k0`: card width.
const K0: f32 = W - 120.0;
/// `ao`: card padding.
const AO: f32 = 48.0;

impl Preset for Post {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { ID }
    fn name(&self) -> &'static str { "Post card" }
    fn about(&self) -> &'static str { "A social post types itself out, numbers tick up, a punchline lands." }

    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![
            FieldDef::text("name", "Display name", "Acme"),
            FieldDef::text("handle", "Handle", "@example.com").with_help("Use our own accounts only, never someone else's."),
            FieldDef::toggle("verified", "Badge", true),
            FieldDef::long(
                "text",
                "Post text",
                "most AI trading \"edges\" are just the model being wrong.\n\nso we built a scoreboard that tells you before a dollar is at risk.",
            ),
            FieldDef::text("likes", "Likes", "12.4K"),
            FieldDef::text("reposts", "Reposts", "1,982"),
            FieldDef::text("views", "Views", "481K"),
            FieldDef::long("punch", "Punchline", "Acme Bot.\nBuilt for memecoins."),
            FieldDef::number("cps", "Typing speed (chars/s)", 42.0, 10.0, 200.0, 1.0),
            FieldDef::number("hold", "Punchline seconds", 2.2, 0.5, 6.0, 0.1),
        ];
        let b = with_default(brand_fields(), "cta", json!(""));
        f.extend(with_default(b, "disclaimer", json!("Not financial advice.")));
        f
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help(ID) }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing(ID, ctx.fields).total }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        kit::render_frame(ctx, c, ID, &assets, draw_post);
    }
}

/// `vne`: the action-row icons.
fn icon(e: &mut Canvas, kind: &str, n: f32, s: f32, i: f32, a: &str) {
    e.save();
    e.set_stroke_style(a);
    e.set_fill_style(a);
    e.set_line_width(3.2);
    e.set_line_cap("round");
    e.set_line_join("round");
    e.begin_path();
    match kind {
        "reply" => {
            e.round_rect(n, s - i * 0.4, i, i * 0.7, i * 0.3);
            e.move_to(n + i * 0.25, s + i * 0.3);
            e.line_to(n + i * 0.1, s + i * 0.5);
        }
        "repost" => {
            e.move_to(n, s - i * 0.15);
            e.line_to(n + i * 0.2, s - i * 0.35);
            e.line_to(n + i * 0.8, s - i * 0.35);
            e.line_to(n + i * 0.8, s);
            e.move_to(n + i, s + i * 0.15);
            e.line_to(n + i * 0.8, s + i * 0.35);
            e.line_to(n + i * 0.2, s + i * 0.35);
            e.line_to(n + i * 0.2, s);
        }
        "like" => {
            let r = n + i / 2.0;
            e.move_to(r, s + i * 0.4);
            e.bezier_curve_to(n - i * 0.1, s - i * 0.05, n + i * 0.15, s - i * 0.55, r, s - i * 0.15);
            e.bezier_curve_to(n + i * 0.85, s - i * 0.55, n + i * 1.1, s - i * 0.05, r, s + i * 0.4);
        }
        _ => {
            for r in 0..4 {
                let o = i * (0.3 + r as f32 * 0.2);
                e.move_to(n + r as f32 * i * 0.28, s + i * 0.4);
                e.line_to(n + r as f32 * i * 0.28, s + i * 0.4 - o);
            }
        }
    }
    if kind == "like" {
        e.fill();
    } else {
        e.stroke();
    }
    e.restore();
}

/// `kne`: the typed prefix of each wrapped line, `t` characters in total.
fn typed_lines(lines: &[String], t: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut s = t as i64;
    for l in lines {
        if s <= 0 {
            break;
        }
        out.push(l.chars().take(s as usize).collect());
        s -= l.chars().count() as i64 + 1;
    }
    out
}

fn draw_post(e: &mut Canvas, t: &Frame) {
    let n = t.t;
    let s = t.fields;
    let i = t.accent;
    let a = field_str(s, "text");
    let a_len = a.chars().count();
    let r = 0.7 + post_typing_seconds(s);
    set_font(e, 50.0, 500, family::SANS);
    let o = wrap_text(e, &a, K0 - AO * 2.0);
    let l = o.first().map(|x| x.chars().count()).unwrap_or(0) + 1 + ((n - 0.5).max(0.0) * field_num(s, "cps", 42.0)).floor().max(0.0) as usize;
    let typed = a_len.min(l);
    let h = 66.0;
    let u = 130.0;
    let f = 110.0;
    let p = AO + u + 24.0 + o.len() as f32 * h + 30.0 + f;
    let m = r + 1.0;
    let g = ease_out(progress(n, m, 0.5)) * 140.0;
    let w = (860.0 - p / 2.0).max(260.0) - g;
    let y = ease_out_back(progress(n, 0.0, 0.55));
    scaled(e, lerp(0.86, 1.0, y), W / 2.0, w + p / 2.0, |e| {
        with_alpha(e, lerp(0.75, 1.0, ease_out(progress(n, 0.0, 0.3))), |e| {
            e.save();
            e.set_shadow_color(&rgba(i[1], 0.35));
            e.set_shadow_blur(60.0);
            round_rect_path(e, PH, w, K0, p, 36.0);
            e.set_fill_style("#0B0B10");
            e.fill();
            e.restore();
            round_rect_path(e, PH, w, K0, p, 36.0);
            e.set_stroke_style("rgba(255,255,255,0.14)");
            e.set_line_width(2.0);
            e.stroke();
            let x = PH + AO + 50.0;
            let k = w + AO + 50.0;
            e.begin_path();
            e.arc(x, k, 52.0, 0.0, std::f32::consts::TAU, false);
            e.set_fill_style("#000");
            e.fill();
            e.set_line_width(4.0);
            e.set_stroke_style(gradient(x - 52.0, k, x + 52.0, k, &i));
            e.stroke();
            if t.logo().is_some() {
                logo(e, t, x, k, 78.0);
            } else if field_str(s, "logo").trim() != "none" {
                // NOTE: the original showed the bundled brand logo here; it is not shipped
                // with Phantom, so draw the name's initial in the accent gradient instead.
                let name = field_str(s, "name");
                let ini: String = name.chars().find(|c| !c.is_whitespace()).map(|c| c.to_uppercase().collect()).unwrap_or_default();
                set_font(e, 54.0, 700, family::SANS);
                e.set_text_align_str("center");
                e.set_fill_style(gradient(x - 40.0, k, x + 40.0, k, &i));
                e.fill_text(&ini, x, k + 19.0);
            }
            let sx = x + 80.0;
            set_font(e, 46.0, 700, family::SANS);
            e.set_text_align_str("left");
            e.set_fill_style("#FFFFFF");
            let tn = field_str(s, "name");
            e.fill_text(&tn, sx, k - 6.0);
            if field_is_true(s, "verified") {
                let nx = sx + e.measure_text(&tn) + 34.0;
                e.begin_path();
                e.arc(nx, k - 22.0, 20.0, 0.0, std::f32::consts::TAU, false);
                e.set_fill_style(i[1]);
                e.fill();
                e.set_stroke_style("#fff");
                e.set_line_width(5.0);
                e.begin_path();
                e.move_to(nx - 9.0, k - 22.0);
                e.line_to(nx - 2.0, k - 14.0);
                e.line_to(nx + 10.0, k - 30.0);
                e.stroke();
            }
            set_font(e, 36.0, 500, family::SANS);
            e.set_fill_style("rgba(255,255,255,0.5)");
            e.fill_text(&format!("{} · 2h", field_str(s, "handle")), sx, k + 42.0);
            set_font(e, 50.0, 500, family::SANS);
            e.set_fill_style("#F4F4F5");
            let aa = typed_lines(&o, typed);
            let mut my = w + AO + u + 24.0;
            for line in &aa {
                e.fill_text(line, PH + AO, my + h * 0.78);
                my += h;
            }
            if (typed < a_len || n < r + 0.6) && ((n * 2.4).floor() as i64) % 2 == 0 {
                let last = aa.last().cloned().unwrap_or_default();
                let ex = PH + AO + e.measure_text(&last) + 6.0;
                let jy = w + AO + u + 24.0 + (aa.len() as f32 - 1.0) * h;
                e.set_fill_style(i[1]);
                e.fill_rect(ex, jy + 12.0, 5.0, h - 14.0);
            }
            let by = w + p - f / 2.0;
            e.set_fill_style("rgba(255,255,255,0.1)");
            e.fill_rect(PH + AO, by - f / 2.0 + 6.0, K0 - AO * 2.0, 2.0);
            let ip = progress(n, r - 0.2, 1.1);
            let items = [("reply", String::new()), ("repost", field_str(s, "reposts")), ("like", field_str(s, "likes")), ("views", field_str(s, "views"))];
            let step = (K0 - AO * 2.0) / items.len() as f32;
            for (j, (kind, val)) in items.iter().enumerate() {
                let lx = PH + AO + j as f32 * step;
                let hot = *kind == "like" && ip > 0.3;
                icon(e, kind, lx, by, 34.0, if hot { "#F43F5E" } else { "rgba(255,255,255,0.55)" });
                if !val.is_empty() && ip > 0.0 {
                    set_font(e, 32.0, 500, family::MONO);
                    e.set_fill_style(if hot { "#F43F5E" } else { "rgba(255,255,255,0.6)" });
                    e.set_text_align_str("left");
                    e.fill_text(&count_up(val, ip), lx + 50.0, by + 11.0);
                }
            }
        })
    });
    let b = progress(n, m, 0.45);
    if b > 0.0 {
        let x = w + p + 70.0;
        let k = fit_text(e, &field_str(s, "punch"), &Fit::new(920.0, (1500.0 - x).max(120.0), 92.0).max_lines(3));
        scaled(e, lerp(0.8, 1.0, ease_out_back(b)), W / 2.0, x + 80.0, |e| {
            with_alpha(e, ease_out(b), |e| {
                set_font(e, k.size, 700, family::SANS);
                draw_lines(e, &k.lines, W / 2.0, x, k.lh, &Lines::fill(gradient(120.0, 0.0, 960.0, 0.0, &i)).with_glow(rgba(i[1], 0.45)));
            })
        });
    }
}
