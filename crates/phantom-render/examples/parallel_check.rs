//! Check that every scene draws the same pixels whether frames are drawn in
//! order or in parallel (i.e. no scene keeps state between frames).
//! `cargo run --release -p phantom-render --example parallel_check`
use phantom_core::{parse_script, Reel};
use phantom_render::{presets, resolve_fields, styles, text::Fonts, Canvas, FrameCtx};
use rayon::prelude::*;

fn hash(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x100000001b3))
}

fn main() -> anyhow::Result<()> {
    let fonts = Fonts::load()?;
    let mut bad = 0;
    let mut ids: Vec<(String, String)> = vec![("captions".into(), "captions".into())];
    ids.extend(styles::all().iter().map(|s| (s.id.to_string(), s.scene.to_string())));
    for (id, scene) in ids {
        let preset = presets::by_id(&scene).unwrap();
        let mut reel = Reel::new("check", scene.clone());
        if let Some(s) = styles::by_id(&id) {
            reel.fields = s.defaults.iter().map(|(k, v)| (k.to_string(), serde_json::Value::String(v.to_string()))).collect();
        }
        reel.script = parse_script("Your phone is *stealing* your sleep\nBlue light says it is still *daytime*");
        let fields = resolve_fields(preset.as_ref(), &reel);
        let words = phantom_render::words_from_script(&reel);
        let probe = FrameCtx { reel: &reel, fields: &fields, words: &words, t: 0.0, duration: 0.0, width: 1080, height: 1920, fonts: &fonts, transparent: false };
        let duration = preset.duration(&probe);
        let times: Vec<f32> = (0..12).map(|i| duration * i as f32 / 12.0).collect();
        let draw = |t: f32| {
            let mut c = Canvas::new(1080, 1920);
            c.clear(tiny_skia::Color::BLACK);
            preset.draw(&FrameCtx { t, duration, ..probe }, &mut c);
            hash(c.pix.data())
        };
        let seq: Vec<u64> = times.iter().map(|&t| draw(t)).collect();
        let par: Vec<u64> = times.par_iter().rev().map(|&t| draw(t)).collect::<Vec<_>>().into_iter().rev().collect();
        let same = seq == par;
        if !same {
            bad += 1;
        }
        println!("{:<12} {:<10} {}", id, scene, if same { "identical" } else { "DIFFERENT" });
    }
    anyhow::ensure!(bad == 0, "{bad} style(s) draw differently in parallel");
    Ok(())
}
