//! Render still frames of a scene with its default fields, for checking ports.
//!
//! `cargo run -p phantom-render --example stills -- <scene> <out_dir> [t1 t2 ...] [--fields fields.json]`
//!
//! Writes `<out_dir>/<scene>-<t>.png` for each time (default: 0.5, 2, 4, 7 seconds)
//! and `<out_dir>/<scene>-sheet.png`, all frames side by side at 1/3 scale.
use std::path::PathBuf;

use phantom_core::Reel;
use phantom_render::{presets, resolve_fields, text::Fonts, Canvas, FrameCtx};

fn main() -> anyhow::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut fields_file = None;
    if let Some(i) = args.iter().position(|a| a == "--fields") {
        fields_file = Some(args.remove(i + 1));
        args.remove(i);
    }
    let scene = args.first().cloned().unwrap_or_else(|| "captions".into());
    let out = PathBuf::from(args.get(1).cloned().unwrap_or_else(|| "stills".into()));
    let times: Vec<f32> = if args.len() > 2 { args[2..].iter().filter_map(|t| t.parse().ok()).collect() } else { vec![0.5, 2.0, 4.0, 7.0] };
    std::fs::create_dir_all(&out)?;

    let preset = presets::by_id(&scene).ok_or_else(|| anyhow::anyhow!("unknown scene {scene}"))?;
    let mut reel = Reel::new("Stills", scene.clone());
    reel.script = phantom_core::parse_script("0 | Your phone is *stealing* your sleep\n2.5 | Blue light says it is still *daytime*");
    if let Some(f) = fields_file {
        reel.fields = serde_json::from_str(&std::fs::read_to_string(f)?)?;
    }
    let fields = resolve_fields(preset.as_ref(), &reel);
    let fonts = Fonts::load()?;
    let words = phantom_render::words_from_script(&reel);
    let probe = FrameCtx { reel: &reel, fields: &fields, words: &words, t: 0.0, duration: 0.0, width: 1080, height: 1920, fonts: &fonts, transparent: false };
    let duration = preset.duration(&probe);
    println!("{scene}: duration {duration:.2}s, narration {} lines", preset.narration(&probe).len());

    let mut sheet = Canvas::new(360 * times.len() as u32, 640);
    for (i, t) in times.iter().enumerate() {
        let ctx = FrameCtx { t: *t, duration, ..probe };
        let mut c = Canvas::new(1080, 1920);
        c.clear(tiny_skia::Color::BLACK);
        let start = std::time::Instant::now();
        preset.draw(&ctx, &mut c);
        let ms = start.elapsed().as_millis();
        let path = out.join(format!("{scene}-{t}.png"));
        c.pix.save_png(&path)?;
        sheet.draw_image(&c.pix, 360.0 * i as f32, 0.0, 360.0, 640.0);
        println!("  t={t:<5} {ms:>4} ms  {}", path.display());
    }
    sheet.pix.save_png(out.join(format!("{scene}-sheet.png")))?;
    Ok(())
}
