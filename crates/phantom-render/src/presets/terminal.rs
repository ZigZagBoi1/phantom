//! `terminal` scene — a dev terminal types commands and prints results under a hook.
//! Port of `Cne` (renderer deobfuscated.js ~56414–56543).

use serde_json::json;

use super::kit::{self, *};
use crate::{Canvas, FieldDef, FrameCtx, Preset};

pub struct Terminal;

const ID: &str = "terminal";
/// `sd`: window left edge.
const SD: f32 = 56.0;
/// `S0`: window width.
const S0: f32 = W - 112.0;
/// `bf`: font size.
const BF: f32 = 34.0;
/// `n1`: line height.
const N1: f32 = 52.0;

impl Preset for Terminal {
    /// Effects from the beats, place ambience and the `bed` field (the shared builder).
    fn audio(&self, ctx: &crate::FrameCtx) -> crate::audio::AudioPlan {
        crate::audio::default_plan(ctx)
    }
    fn id(&self) -> &'static str { ID }
    fn name(&self) -> &'static str { "Terminal" }
    fn about(&self) -> &'static str { "A dev terminal types commands and prints results under a hook." }

    fn fields(&self) -> Vec<FieldDef> {
        let mut f = vec![
            FieldDef::long("headline", "Hook (top)", "I gave Claude a Kalshi account.\nWith fake money first."),
            FieldDef::text("title", "Window title", "acme-trader — agent"),
            FieldDef::lines(
                "lines",
                "Lines",
                "$ claude mcp add acme-trader\n✓ agent server on localhost\n$ forecast FED-DEC-CUT yes 0.62\n> market 0.55 · your edge +0.07\n$ trade --paper 25\n✓ filled 25 @ 0.55 (paper)\n! scored when the market settles",
                "\"$ \" = typed command, \"✓ \" = success, \"! \" = highlight, \"> \" = output, anything else = plain.",
            ),
            FieldDef::number("cps", "Typing speed (chars/s)", 30.0, 8.0, 120.0, 1.0),
            FieldDef::long("punch", "Punchline", "Find out if your AI beats the market\nbefore a dollar is at risk."),
            FieldDef::number("hold", "Punchline seconds", 2.4, 0.5, 6.0, 0.1),
        ];
        let b = with_default(brand_fields(), "cta", json!(""));
        f.extend(with_default(b, "disclaimer", json!("Not financial advice.")));
        f
    }

    fn ai_help(&self) -> &'static str { crate::styles::scene_ai_help(ID) }

    fn duration(&self, ctx: &FrameCtx) -> f32 { kit::timing(ID, ctx.fields).total }

    fn draw(&self, ctx: &FrameCtx, c: &mut Canvas) {
        let assets = FrameAssets::from_fields(ctx.fields);
        kit::render_frame(ctx, c, ID, &assets, draw_terminal);
    }
}

struct Row<'a> {
    line: &'a TermLine,
    text: String,
    first: bool,
    typing: bool,
}

/// Draw a prompt marker at a text baseline. The bundled mono face has no ❯ / ✓ / ›,
/// so those are drawn as strokes in the current fill colour (same size and spot).
fn prompt_glyph(e: &mut Canvas, glyph: &str, x: f32, y: f32, col: &str) {
    e.set_fill_style(col);
    let mid = y - BF * 0.36;
    let pts: &[(f32, f32)] = match glyph {
        "❯" => &[(0.22, -0.3), (0.52, 0.0), (0.22, 0.3)],
        "›" => &[(0.25, -0.2), (0.45, 0.0), (0.25, 0.2)],
        "✓" => &[(0.08, 0.0), (0.3, 0.24), (0.62, -0.3)],
        _ => {
            e.fill_text(glyph, x, y);
            return;
        }
    };
    e.save();
    e.set_stroke_style(col);
    e.set_line_width(if glyph == "›" { 3.0 } else { 4.5 });
    e.set_line_cap("round");
    e.set_line_join("round");
    e.begin_path();
    for (j, (px, py)) in pts.iter().enumerate() {
        let (qx, qy) = (x + px * BF, mid + py * BF);
        if j == 0 { e.move_to(qx, qy) } else { e.line_to(qx, qy) }
    }
    e.stroke();
    e.restore();
}

fn blink(n: f32) -> bool { ((n * 2.6).floor() as i64) % 2 == 0 }

fn draw_terminal(e: &mut Canvas, t: &Frame) {
    let n = t.t;
    let s = t.fields;
    let i = t.accent;
    let a = fit_text(e, &field_str(s, "headline"), &Fit::new(940.0, 300.0, 86.0).max_lines(3));
    let top = SAFE.top + 10.0;
    let mut r = top;
    scaled(e, lerp(0.9, 1.0, ease_out(progress(n, 0.0, 0.35))), W / 2.0, top + 100.0, |e| {
        with_alpha(e, settle_default(n), |e| {
            set_font(e, a.size, 700, family::SANS);
            r = draw_lines(e, &a.lines, W / 2.0, top, a.lh, &Lines::default().with_shadow());
        })
    });
    let (script, end) = terminal_script(s);
    let l = n - 0.6;
    let c = (r + 60.0).max(600.0);
    let u = 1470.0 - c;
    let f = ease_out_back(progress(n, 0.1, 0.5));
    scaled(e, lerp(0.9, 1.0, f), W / 2.0, c + u / 2.0, |e| {
        with_alpha(e, lerp(0.4, 1.0, ease_out(progress(n, 0.0, 0.4))), |e| {
            e.save();
            e.set_shadow_color(&rgba(i[1], 0.4));
            e.set_shadow_blur(70.0);
            round_rect_path(e, SD, c, S0, u, 28.0);
            e.set_fill_style("#07070B");
            e.fill();
            e.restore();
            round_rect_path(e, SD, c, S0, u, 28.0);
            e.set_stroke_style("rgba(255,255,255,0.14)");
            e.set_line_width(2.0);
            e.stroke();
            for (k, x) in ["#F43F5E", "#F59E0B", "#22C55E"].iter().enumerate() {
                e.begin_path();
                e.arc(SD + 44.0 + k as f32 * 40.0, c + 44.0, 12.0, 0.0, std::f32::consts::TAU, false);
                e.set_fill_style(*x);
                e.fill();
            }
            set_font(e, 28.0, 500, family::MONO);
            e.set_fill_style("rgba(255,255,255,0.45)");
            e.set_text_align_str("center");
            e.fill_text(&field_str(s, "title"), W / 2.0, c + 54.0);
            e.set_fill_style("rgba(255,255,255,0.08)");
            e.fill_rect(SD, c + 88.0, S0, 2.0);
            set_font(e, BF, 500, family::MONO);
            let g = e.measure_text("M");
            let w = (((S0 - 80.0 - g * 2.0) / g).floor() as usize).max(1);
            let cps = field_num(s, "cps", 30.0);
            let mut y: Vec<Row> = Vec::new();
            for x in &script {
                if l < x.start {
                    break;
                }
                let chars: Vec<char> = x.text.chars().collect();
                let k = if x.kind == "cmd" { (chars.len() as f32).min((l - x.start) * cps).floor().max(0.0) as usize } else { chars.len() };
                let sl = &chars[..k];
                let typing = x.kind == "cmd" && l < x.end + 0.25;
                let mut aa = 0;
                while aa == 0 || aa < sl.len() {
                    let piece: String = sl[aa.min(sl.len())..(aa + w).min(sl.len())].iter().collect();
                    y.push(Row { line: x, text: piece, first: aa == 0, typing: typing && aa + w >= sl.len() });
                    aa += w;
                }
            }
            let b = ((u - 130.0) / N1).floor().max(0.0) as usize;
            let v = &y[y.len().saturating_sub(b)..];
            e.set_text_align_str("left");
            for (k, x) in v.iter().enumerate() {
                let sy = c + 130.0 + k as f32 * N1;
                let tx = SD + 40.0;
                let ax = tx + g * 2.0;
                let mm = l - x.line.start;
                let kind = x.line.kind;
                let alpha = if kind == "cmd" { 1.0 } else { ease_out(progress(mm, 0.0, 0.18)) };
                with_alpha(e, alpha, |e| {
                    if x.first {
                        let glyph = match kind {
                            "cmd" => "❯",
                            "ok" => "✓",
                            "hi" => "!",
                            "out" => "›",
                            _ => "",
                        };
                        let col = match kind {
                            "cmd" => i[1],
                            "ok" => "#22C55E",
                            "hi" => "#F59E0B",
                            _ => "rgba(255,255,255,0.4)",
                        };
                        prompt_glyph(e, glyph, tx, sy, col);
                    }
                    if kind == "hi" {
                        e.set_fill_style("rgba(245,158,11,0.14)");
                        let tw = e.measure_text(&x.text);
                        e.fill_rect(ax - 8.0, sy - BF, tw + 16.0, N1 - 4.0);
                    }
                    e.set_fill_style(match kind {
                        "cmd" => "#FFFFFF",
                        "ok" => "#86EFAC",
                        "hi" => "#FCD34D",
                        "out" => "rgba(255,255,255,0.62)",
                        _ => "rgba(255,255,255,0.85)",
                    });
                    e.fill_text(&x.text, ax, sy);
                    if x.typing && blink(n) {
                        e.set_fill_style(i[1]);
                        let tw = e.measure_text(&x.text);
                        e.fill_rect(ax + tw + 4.0, sy - BF + 4.0, g * 0.6, BF + 4.0);
                    }
                });
            }
            if l > end && v.len() < b && blink(n) {
                let sy = c + 130.0 + v.len() as f32 * N1;
                e.set_fill_style(i[1]);
                prompt_glyph(e, "❯", SD + 40.0, sy, i[1]);
                e.fill_rect(SD + 40.0 + g * 2.0, sy - BF + 4.0, g * 0.6, BF + 4.0);
            }
        })
    });
    let p = 0.6 + end + 0.8;
    let m = progress(n, p, 0.45);
    if m > 0.0 {
        with_alpha(e, ease_out(m) * 0.94, |e| {
            round_rect_path(e, SD, c, S0, u, 28.0);
            e.set_fill_style("#050508");
            e.fill();
        });
        let g = fit_text(e, &field_str(s, "punch"), &Fit::new(880.0, u - 120.0, 84.0).max_lines(4));
        let w = g.lh * g.lines.len() as f32;
        scaled(e, lerp(0.85, 1.0, ease_out_back(m)), W / 2.0, c + u / 2.0, |e| {
            with_alpha(e, ease_out(m), |e| {
                set_font(e, g.size, 700, family::SANS);
                draw_lines(e, &g.lines, W / 2.0, c + u / 2.0 - w / 2.0, g.lh, &Lines::fill(gradient(140.0, 0.0, 940.0, 0.0, &i)).with_glow(rgba(i[1], 0.45)));
            })
        });
    }
}
