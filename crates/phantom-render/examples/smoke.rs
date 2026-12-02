//! `cargo run -p phantom-render --example smoke -- out.mp4 [background.mp4]`
//! Renders a sample reel without voice (words spread over the script timings).
use phantom_core::{parse_script, Reel};
use phantom_render::RenderInput;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "smoke.mp4".into());
    let background = args.next().map(Into::into);
    let mut reel = Reel::new("Smoke test", "captions");
    reel.script = parse_script(
        "0 | Your phone is *stealing* your sleep\n2.5 | Blue light tells your brain it is still *daytime*\n5 | Put it away *30 minutes* before bed",
    );
    let input = RenderInput { background, ..Default::default() };
    phantom_render::render_reel(&reel, &input, out.as_ref(), &Default::default())?;
    println!("wrote {out}");
    Ok(())
}
