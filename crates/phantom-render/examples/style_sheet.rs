//! Render one still per style (default fields) and tile them into a contact sheet.
//! `cargo run --release -p phantom-render --example style_sheet -- <out_dir> [t_fraction]`
use phantom_core::{parse_script, Reel};
use phantom_render::{render_still, styles, Canvas};

fn main() -> anyhow::Result<()> {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "style-sheet".into()));
    let frac: Option<f32> = std::env::args().nth(2).and_then(|s| s.parse().ok());
    std::fs::create_dir_all(&out)?;
    let mut ids: Vec<(String, String, String)> = vec![("captions".into(), "captions".into(), "Captions".into())];
    ids.extend(styles::all().iter().map(|s| (s.id.to_string(), s.scene.to_string(), s.name.to_string())));
    let (tw, th, cols) = (240u32, 427u32, 8u32);
    let rows = (ids.len() as u32).div_ceil(cols);
    let mut sheet = Canvas::new(tw * cols, (th + 34) * rows);
    sheet.clear(tiny_skia::Color::from_rgba8(12, 11, 18, 255));
    for (i, (id, scene, name)) in ids.iter().enumerate() {
        let mut reel = Reel::new(name.clone(), scene.clone());
        if let Some(s) = styles::by_id(id) {
            reel.fields = s.defaults.iter().map(|(k, v)| (k.to_string(), serde_json::Value::String(v.to_string()))).collect();
        }
        reel.script = parse_script("Your phone is *stealing* your sleep\nBlue light says it is still *daytime*");
        let path = out.join(format!("{id}.png"));
        let start = std::time::Instant::now();
        let t = frac.map(|f| {
            let info = phantom_render::scene_info(&reel).map(|i| i.duration).unwrap_or(6.0);
            info * f
        });
        match render_still(&reel, t, tw, &path) {
            Ok(()) => {
                let img = tiny_skia::Pixmap::load_png(&path)?;
                let (x, y) = ((i as u32 % cols) * tw, (i as u32 / cols) * (th + 34));
                sheet.draw_image(&img, x as f32, y as f32, tw as f32, th as f32);
                sheet.set_font("600 16px Montserrat");
                sheet.set_fill_style("white");
                sheet.fill_text(&format!("{name} ({scene})"), x as f32 + 6.0, (y + th + 22) as f32);
                println!("{id:<12} {scene:<10} {:>5} ms", start.elapsed().as_millis());
            }
            Err(e) => println!("{id:<12} {scene:<10} ERROR {e:#}"),
        }
    }
    sheet.pix.save_png(out.join("sheet.png"))?;
    Ok(())
}
