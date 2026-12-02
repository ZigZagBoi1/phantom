//! `list` scene — Top-N list: a headline, then repo-style rows land one per beat.
//! Port of `bne` (renderer deobfuscated.js ~55848–55954).

use serde_json::json;

use super::kit::{self, *};
use crate::{Canvas, FieldDef, FrameCtx, Preset};

pub struct List;

const ID: &str = "list";

impl Preset for List {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { ID }
    fn name(&self) -> &'static str { "Top-N list" }
    fn about(&self) -> &'static str { "Headline, then repo-style rows land one per beat." }

    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![
            FieldDef::text("kicker", "Kicker", "ACME TOOLS ▽"),
            FieldDef::long("headline", "Headline", "3 crypto tools that run on your own PC"),
            FieldDef::lines(
                "items",
                "Rows",
                "acme / polybot | AI agents on Polymarket, under hard rails | FREE\nacme / trader | Put your AI on Kalshi. Paper first. | FREE\nacme / editor | CapCut-style editor. No watermark. | FREE",
                "One row per line: name | description | badge",
            ),
            FieldDef::number("beat", "Seconds per row", 1.7, 0.6, 5.0, 0.1),
            FieldDef::number("hold", "Hold after last row", 1.6, 0.0, 6.0, 0.1),
        ];
        f.extend(with_default(brand_fields(), "cta", json!("")));
        f
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help(ID) }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing(ID, ctx.fields).total }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        kit::render_frame(ctx, c, ID, &assets, draw_list);
    }
}

fn draw_list(e: &mut Canvas, t: &Frame) {
    let n = t.t;
    let s = t.fields;
    let i = t.accent;
    let a = field_rows(s, "items");
    let r = field_num(s, "beat", 1.7);
    let o = settle_default(n);
    let mut l = SAFE.top + 40.0;
    with_alpha(e, o, |e| {
        let w = field_str(s, "kicker");
        if !w.is_empty() {
            pill(
                e,
                &w,
                W / 2.0,
                l,
                &Pill {
                    size: 28.0,
                    stroke: Some(rgba(i[1], 0.8).into()),
                    fill: Some(rgba(i[1], 0.12).into()),
                    align: "center",
                    ..Default::default()
                },
            );
        }
    });
    l += 90.0;
    let c = fit_text(e, &field_str(s, "headline"), &Fit::new(SAFE.right - SAFE.left, 330.0, 100.0).max_lines(3));
    let top = l;
    scaled(e, lerp(0.9, 1.0, ease_out(progress(n, 0.0, 0.35))), W / 2.0, top + 120.0, |e| {
        with_alpha(e, o, |e| {
            set_font(e, c.size, 700, family::SANS);
            draw_lines(e, &c.lines, W / 2.0, top, c.lh, &Lines::default().with_shadow());
        })
    });
    // Gi returns the bottom even when Ye skipped drawing (alpha 0) only if it ran; JS
    // assigns inside the callback, so when o ≈ 0 `l` stays at the top.
    if o > 0.001 {
        l = top + c.lh * c.lines.len() as f32;
    }
    let h = ease_out(progress(n, 0.15, 0.6)) * 420.0;
    e.set_fill_style(gradient(W / 2.0 - 210.0, 0.0, W / 2.0 + 210.0, 0.0, &i));
    round_rect_path(e, W / 2.0 - h / 2.0, l + 22.0, h, 8.0, 4.0);
    e.fill();

    let u = l + 80.0;
    let f = 24.0;
    let p = SAFE.bottom - u;
    let count = a.len() as f32;
    let m = 200f32.min((p - f * (count - 1.0)) / count.max(1.0));
    let g = ((n - INTRO) / r).floor();
    for (y, w) in a.iter().enumerate() {
        let b = INTRO + y as f32 * r;
        let v = progress(n, b, 0.42);
        if v <= 0.0 {
            continue;
        }
        let x = u + y as f32 * (m + f);
        let k = lerp(140.0, 0.0, ease_out(v));
        let sel = y as f32 == g.min(count - 1.0);
        with_alpha(e, ease_out(v) * if sel { 1.0 } else { 0.78 }, |e| {
            e.save();
            e.translate(k, 0.0);
            let tx = SAFE.left - 10.0;
            let aw = SAFE.right - SAFE.left + 20.0;
            round_rect_path(e, tx, x, aw, m, 30.0);
            e.set_fill_style("rgba(17,17,26,0.92)");
            e.fill();
            e.set_line_width(if sel { 4.0 } else { 2.0 });
            if sel {
                e.set_stroke_style(gradient(tx, 0.0, tx + aw, 0.0, &i));
                e.save();
                e.set_shadow_color(&rgba(i[1], 0.55));
                e.set_shadow_blur(40.0);
                e.stroke();
                e.restore();
            } else {
                e.set_stroke_style("rgba(255,255,255,0.1)");
                e.stroke();
            }
            let mm = 34.0;
            set_font(e, 40f32.min(m * 0.26), 600, family::MONO);
            e.set_fill_style(i[1]);
            e.set_text_align_str("left");
            e.fill_text(&format!("{:02}", y + 1), tx + mm, x + m * 0.42);
            let badge = w.get(2).cloned().unwrap_or_default();
            let mut right = tx + aw - mm;
            if !badge.is_empty() {
                let nn = 28f32.min(m * 0.18);
                let ee = ease_out_back(progress(n, b + 0.2, 0.35));
                let r0 = right;
                scaled(e, ee, r0 - 60.0, x + m / 2.0, |e| {
                    let j = pill(
                        e,
                        &badge,
                        r0,
                        x + m / 2.0 - nn * 0.95,
                        &Pill { size: nn, fill: Some(gradient(r0 - 200.0, 0.0, r0, 0.0, &i)), align: "right", weight: 600, ..Default::default() },
                    );
                    right -= j + 20.0;
                });
            }
            let ix = tx + mm + 86.0;
            let fw = right - ix;
            set_font(e, 46f32.min(m * 0.3), 600, family::MONO);
            e.set_fill_style("#FFFFFF");
            let name = w.first().cloned().unwrap_or_default();
            let pl = wrap_text(e, &name, fw).into_iter().next().unwrap_or_default();
            e.fill_text(&pl, ix, x + m * 0.44);
            if let Some(desc) = w.get(1).filter(|d| !d.is_empty()) {
                set_font(e, 32f32.min(m * 0.21), 500, family::SANS);
                e.set_fill_style("rgba(255,255,255,0.68)");
                let nl = wrap_text(e, desc, fw).into_iter().next().unwrap_or_default();
                e.fill_text(&nl, ix, x + m * 0.76);
            }
            e.restore();
        });
    }
}
