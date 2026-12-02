//! `versus` scene — two columns, rows tick in, verdict at the end.
//! Port of `Mne` / `mF` (renderer deobfuscated.js ~56248–56412).

use serde_json::json;

use super::kit::{self, *};
use crate::{Canvas, FieldDef, FrameCtx, Preset};

pub struct Versus;

const ID: &str = "versus";
/// `e1`: feature column left edge.
const E1: f32 = 70.0;
/// `t1`: left column centre.
const T1: f32 = 640.0;
/// `wf`: right column centre.
const WF: f32 = 880.0;
/// `jo`: column width.
const JO: f32 = 220.0;

impl Preset for Versus {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { ID }
    fn name(&self) -> &'static str { "Versus" }
    fn about(&self) -> &'static str { "Two columns, rows tick in, verdict at the end." }

    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![
            FieldDef::long("headline", "Headline", "Your AI on Kalshi.\nTwo ways."),
            FieldDef::text("left_name", "Left name", "A script you babysit"),
            FieldDef::text("left_price", "Left price", "your weekend"),
            FieldDef::text("right_name", "Right name", "Acme Trader"),
            FieldDef::text("right_price", "Right price", "$0"),
            FieldDef::lines(
                "rows",
                "Rows",
                "Desktop UI | no | yes\nPaper trading first | maybe | yes\nKeys stay on your PC | maybe | yes\nScored vs the market | no | yes\nHard risk rails | no | yes",
                "feature | left | right. \"yes\"/\"no\" become ticks and crosses.",
            ),
            FieldDef::number("beat", "Seconds per row", 0.9, 0.3, 4.0, 0.1),
            FieldDef::text("verdict", "Verdict", "Paper first. Live when you choose."),
            FieldDef::number("hold", "Verdict seconds", 2.0, 0.5, 6.0, 0.1),
        ];
        let b = with_default(brand_fields(), "cta", json!(""));
        f.extend(with_default(b, "disclaimer", json!("Not financial advice.")));
        f
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help(ID) }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing(ID, ctx.fields).total }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        kit::render_frame(ctx, c, ID, &assets, draw_versus);
    }
}

/// `mF`: a tick, a cross or a short text in a column cell.
fn mark(e: &mut Canvas, t: &str, n: f32, s: f32, p: f32, accent: &[&str; 3], hot: bool) {
    let o = ease_out_back(p);
    if o <= 0.0 {
        return;
    }
    let l = t.trim().to_lowercase();
    scaled(e, o, n, s, |e| {
        if l == "yes" || l == "✓" || l == "y" {
            e.begin_path();
            e.arc(n, s, 34.0, 0.0, std::f32::consts::TAU, false);
            if hot {
                e.set_fill_style(gradient(n - 34.0, s, n + 34.0, s, &["#10B981", "#22C55E"]));
            } else {
                e.set_fill_style("rgba(34,197,94,0.25)");
            }
            e.fill();
            e.set_stroke_style("#fff");
            e.set_line_width(8.0);
            e.set_line_cap("round");
            e.set_line_join("round");
            e.begin_path();
            e.move_to(n - 15.0, s);
            e.line_to(n - 3.0, s + 13.0);
            e.line_to(n + 17.0, s - 13.0);
            e.stroke();
        } else if l == "no" || l == "✗" || l == "x" || l == "n" {
            e.begin_path();
            e.arc(n, s, 34.0, 0.0, std::f32::consts::TAU, false);
            e.set_fill_style("rgba(239,68,68,0.22)");
            e.fill();
            e.set_stroke_style("#F87171");
            e.set_line_width(7.0);
            e.set_line_cap("round");
            e.begin_path();
            e.move_to(n - 12.0, s - 12.0);
            e.line_to(n + 12.0, s + 12.0);
            e.move_to(n + 12.0, s - 12.0);
            e.line_to(n - 12.0, s + 12.0);
            e.stroke();
        } else {
            set_font(e, 30.0, 600, family::MONO);
            e.set_text_align_str("center");
            e.set_fill_style(if hot { accent[1] } else { "rgba(255,255,255,0.55)" });
            let c: Vec<String> = wrap_text(e, t, JO - 20.0).into_iter().take(2).collect();
            let k = c.len() as f32;
            for (u, h) in c.iter().enumerate() {
                e.fill_text(h, n, s + 10.0 + (u as f32 - (k - 1.0) / 2.0) * 36.0);
            }
        }
    });
}

fn draw_versus(e: &mut Canvas, t: &Frame) {
    let n = t.t;
    let s = t.fields;
    let i = t.accent;
    let a = field_rows(s, "rows");
    let r = field_num(s, "beat", 0.9);
    let o = fit_text(e, &field_str(s, "headline"), &Fit::new(920.0, 260.0, 96.0).max_lines(3));
    let top = SAFE.top + 20.0;
    let mut l = top;
    scaled(e, lerp(0.9, 1.0, ease_out(progress(n, 0.0, 0.35))), W / 2.0, top + 100.0, |e| {
        with_alpha(e, settle_default(n), |e| {
            set_font(e, o.size, 700, family::SANS);
            l = draw_lines(e, &o.lines, W / 2.0, top, o.lh, &Lines::default().with_shadow());
        })
    });
    let c = l + 60.0;
    let h = ease_out(progress(n, INTRO, 0.5));
    let u = c + 190.0;
    let f = 16.0;
    let count = a.len() as f32;
    let p = 124f32.min((1300.0 - u - f * (count - 1.0)) / count.max(1.0));
    let m = u + count * (p + f) - f;
    with_alpha(e, h, |e| {
        e.save();
        e.set_shadow_color(&rgba(i[1], 0.5));
        e.set_shadow_blur(50.0);
        round_rect_path(e, WF - JO / 2.0, c - 20.0, JO, m - c + 40.0, 32.0);
        e.set_fill_style(rgba(i[1], 0.12));
        e.fill();
        e.restore();
        round_rect_path(e, WF - JO / 2.0, c - 20.0, JO, m - c + 40.0, 32.0);
        e.set_line_width(3.0);
        e.set_stroke_style(gradient(WF - JO / 2.0, 0.0, WF + JO / 2.0, 0.0, &i));
        e.stroke();
        let col = |e: &mut Canvas, name: &str, price: &str, k: f32, hot: bool| {
            let tt = fit_text(e, name, &Fit::new(JO - 24.0, 90.0, 34.0).min(20.0).max_lines(2).weight(700));
            set_font(e, tt.size, 700, family::SANS);
            draw_lines(e, &tt.lines, k, c, tt.lh, &Lines::fill(if hot { "#FFFFFF" } else { "rgba(255,255,255,0.6)" }));
            let aa = fit_text(e, price, &Fit::new(JO - 24.0, 60.0, 44.0).min(22.0).max_lines(1).weight(700).family(family::MONO));
            set_font(e, aa.size, 700, family::MONO);
            let fill = if hot { gradient(k - 90.0, 0.0, k + 90.0, 0.0, &i) } else { "rgba(255,255,255,0.45)".into() };
            draw_lines(e, &aa.lines, k, c + 100.0, aa.lh, &Lines::fill(fill));
        };
        col(e, &field_str(s, "left_name"), &field_str(s, "left_price"), T1, false);
        col(e, &field_str(s, "right_name"), &field_str(s, "right_price"), WF, true);
    });
    let g = INTRO + 0.6;
    for (v, b) in a.iter().enumerate() {
        let x = g + v as f32 * r;
        let k = progress(n, x, 0.35);
        if k <= 0.0 {
            continue;
        }
        let sy = u + v as f32 * (p + f);
        let ty = sy + p / 2.0;
        with_alpha(e, ease_out(k), |e| {
            e.set_fill_style("rgba(255,255,255,0.08)");
            e.fill_rect(E1, sy + p + f / 2.0, T1 + JO / 2.0 - E1 - 20.0, 2.0);
            let aa = fit_text(e, b.first().map(String::as_str).unwrap_or(""), &Fit::new(T1 - JO / 2.0 - E1 - 20.0, p - 10.0, 42.0).min(24.0).max_lines(2).weight(600));
            set_font(e, aa.size, 600, family::SANS);
            draw_lines(e, &aa.lines, E1 + (1.0 - ease_out(k)) * 30.0, ty - aa.lh * aa.lines.len() as f32 / 2.0, aa.lh, &Lines::default().align("left"));
        });
        mark(e, b.get(1).map(String::as_str).unwrap_or(""), T1, ty, progress(n, x + 0.08, 0.35), &i, false);
        mark(e, b.get(2).map(String::as_str).unwrap_or(""), WF, ty, progress(n, x + 0.22, 0.35), &i, true);
    }
    let w = g + count * r + 0.4;
    let y = progress(n, w, 0.45);
    if y > 0.0 {
        let b = fit_text(e, &field_str(s, "verdict"), &Fit::new(940.0, 150.0, 70.0).max_lines(2));
        let v = (m + 70.0).min(1500.0 - b.lh * b.lines.len() as f32);
        scaled(e, lerp(0.8, 1.0, ease_out_back(y)), W / 2.0, v + 50.0, |e| {
            with_alpha(e, ease_out(y), |e| {
                set_font(e, b.size, 700, family::SANS);
                draw_lines(e, &b.lines, W / 2.0, v, b.lh, &Lines::fill(gradient(120.0, 0.0, 960.0, 0.0, &i)).with_glow(rgba(i[1], 0.45)));
            })
        });
    }
}
