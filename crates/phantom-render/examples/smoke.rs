//! `cargo run -p phantom-render --example smoke -- out.mp4`
use phantom_core::{parse_script, Reel};

fn main() -> anyhow::Result<()> {
    let out = std::env::args().nth(1).unwrap_or_else(|| "smoke.mp4".into());
    let mut reel = Reel::new("Smoke test", "captions");
    reel.script = parse_script(
        "0 | Your phone is *stealing* your sleep\n2.5 | Blue light tells your brain it is *daytime*\n5 | Put it away *30 minutes* before bed",
    );
    phantom_render::render_reel(&reel, out.as_ref(), &Default::default())?;
    println!("wrote {out}");
    Ok(())
}
