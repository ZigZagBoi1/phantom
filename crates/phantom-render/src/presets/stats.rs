//! `stats` scene — Big numbers: one giant number per beat, counting up, with a glitch hit.
//! Port of `Tne` / `Sne` (renderer deobfuscated.js ~56129–56246).

use serde_json::json;

use super::kit::{self, *};
use crate::canvas::Style;
use crate::{Canvas, FieldDef, FrameCtx, Preset};

pub struct Stats;

const ID: &str = "stats";

impl Preset for Stats {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { ID }
    fn name(&self) -> &'static str { "Big numbers" }
    fn about(&self) -> &'static str { "One giant number per beat, counting up, with a glitch hit." }

    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![
            FieldDef::long("headline", "Headline", "Acme PolyBot\nin 4 numbers"),
            FieldDef::lines(
                "stats",
                "Numbers",
                "$0 | price. MIT licensed.\n0 | times your wallet key leaves your PC\n3 | hard rails on every AI trader\n1 | scoreboard against the market",
                "One per line: value | label. Digits in the value count up.",
            ),
            FieldDef::number("beat", "Seconds per number", 1.9, 0.8, 5.0, 0.1),
        ];
        let b = with_default(brand_fields(), "cta", json!(""));
        f.extend(with_default(b, "disclaimer", json!("Not financial advice. Trading carries risk.")));
        f
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help(ID) }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing(ID, ctx.fields).total }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        kit::render_frame(ctx, c, ID, &assets, draw_stats);
    }
}

/// `Sne`: the number with an RGB split and horizontal slice glitch while `a` > 0.
#[allow(clippy::too_many_arguments)]
fn glitch_lines(e: &mut Canvas, lines: &[String], top: f32, lh: f32, fill: Style, a: f32, frame: u64) {
    if a > 0.01 {
        let o = a * 14.0;
        e.save();
        e.set_composite("lighter");
        e.set_global_alpha(a * 0.7);
        draw_lines(e, lines, W / 2.0 - o, top, lh, &Lines::fill("#FF2D55"));
        draw_lines(e, lines, W / 2.0 + o, top + o * 0.3, lh, &Lines::fill("#22D3EE"));
        e.restore();
    }
    draw_lines(e, lines, W / 2.0, top, lh, &Lines::fill(fill).with_glow("rgba(168,85,247,0.35)"));
    if a > 0.2 {
        let r = frame as f32;
        // JS drawImage(canvas, 0, l, D, c, h*a, l, D, c): the source rect is in canvas
        // pixels, the destination goes through the current transform.
        let k = e.width() / W;
        for o in 0..3 {
            let of = o as f32;
            let l = top + (r * 97.0 + of * 131.0) % (lh * lines.len() as f32).max(1.0);
            let c = 10.0 + (r * 13.0 + of * 7.0) % 26.0;
            let h = (r + of) * 53.0 % 60.0 - 30.0;
            let snap = e.pix.clone();
            e.draw_image_sub(&snap, 0.0, l * k, W * k, c * k, h * a, l, W, c);
        }
    }
}

fn draw_stats(e: &mut Canvas, t: &Frame) {
    let n = t.t;
    let s = t.fields;
    let i = t.accent;
    let a = field_rows(s, "stats");
    let r = field_num(s, "beat", 1.9);
    let o = ease_in_out(progress(n, INTRO - 0.35, 0.45));
    let head = field_str(s, "headline");
    let l = fit_text(e, &head, &Fit::new(900.0, 520.0, 132.0).max_lines(4));
    let c = fit_text(e, &head.replace('\n', " "), &Fit::new(900.0, 140.0, 54.0).max_lines(2).weight(600));
    let h = l.lh * l.lines.len() as f32;
    with_alpha(e, settle_default(n) * (1.0 - o), |e| {
        scaled(e, lerp(0.9, 1.0, ease_out(progress(n, 0.0, 0.35))), W / 2.0, 880.0, |e| {
            set_font(e, l.size, 700, family::SANS);
            draw_lines(e, &l.lines, W / 2.0, 880.0 - h / 2.0, l.lh, &Lines::fill(gradient(100.0, 0.0, 980.0, 0.0, &["#FFFFFF", "#FFFFFF", i[1]])).with_shadow());
        })
    });
    with_alpha(e, o, |e| {
        set_font(e, c.size, 600, family::SANS);
        draw_lines(e, &c.lines, W / 2.0, SAFE.top + 30.0, c.lh, &Lines::fill("rgba(255,255,255,0.85)"));
    });
    if n < INTRO - 0.1 || a.is_empty() {
        return;
    }
    let u = ((((n - INTRO) / r).floor()).max(0.0) as usize).min(a.len() - 1);
    let f = n - INTRO - u as f32 * r;
    let p = a[u].first().cloned().unwrap_or_default();
    let m = a[u].get(1).cloned().unwrap_or_default();
    let g = if u < a.len() - 1 { progress(f, r - 0.22, 0.22) } else { 0.0 };
    let w = progress(f, 0.0, 0.3);
    with_alpha(e, ease_out(w) * (1.0 - g), |e| {
        e.save();
        e.translate(0.0, ease_out(g) * -120.0);
        let v = fit_text(e, &count_up(&p, progress(f, 0.05, 0.7)), &Fit::new(940.0, 340.0, 320.0).max_lines(1).family(family::SANS));
        let x = fit_text(e, &p, &Fit::new(940.0, 340.0, 320.0).max_lines(1).family(family::SANS));
        let k = (1.0 - f / 0.18).max(0.0);
        scaled(e, lerp(1.25, 1.0, ease_out_back(w)), W / 2.0, 820.0, |e| {
            set_font(e, x.size, 700, family::SANS);
            glitch_lines(e, &v.lines, 820.0 - x.lh / 2.0, x.lh, gradient(140.0, 0.0, 940.0, 0.0, &i), k, t.frame);
        });
        let sp = progress(f, 0.18, 0.4);
        with_alpha(e, ease_out(sp), |e| {
            let tt = fit_text(e, &m, &Fit::new(860.0, 220.0, 60.0).max_lines(3).weight(500));
            set_font(e, tt.size, 500, family::SANS);
            draw_lines(e, &tt.lines, W / 2.0, 1060.0 + (1.0 - ease_out(sp)) * 30.0, tt.lh, &Lines::fill("rgba(255,255,255,0.86)"));
        });
        e.restore();
    });
    let y = 56.0;
    let b = a.len() as f32 * y + (a.len() as f32 - 1.0) * 14.0;
    for x in 0..a.len() {
        let k = W / 2.0 - b / 2.0 + x as f32 * (y + 14.0);
        round_rect_path(e, k, 1420.0, y, 10.0, 5.0);
        let st: Style = if x < u {
            rgba(i[1], 0.7).into()
        } else if x == u {
            gradient(k, 0.0, k + y, 0.0, &i)
        } else {
            "rgba(255,255,255,0.15)".into()
        };
        e.set_fill_style(st);
        e.fill();
    }
}
