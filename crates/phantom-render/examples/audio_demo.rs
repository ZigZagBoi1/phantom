//! `cargo run -p phantom-render --example audio_demo -- <scene> [out.wav] [voice.wav] [field=value ...]`
//! Mixes a scene's audio plan (default fields, plus any `field=value` overrides
//! such as `bed=phonk`) into a 48 kHz stereo WAV, and prints the plan.
use phantom_core::Reel;
use serde_json::Value;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let scene = args.first().cloned().unwrap_or_else(|| "story".into());
    let mut reel = Reel::new("Audio demo", &scene);
    let mut paths = Vec::new();
    for a in args.iter().skip(1) {
        if let Some((k, v)) = a.split_once('=') {
            let val = v.parse::<f64>().map(Value::from).unwrap_or_else(|_| match v {
                "true" | "false" => Value::Bool(v == "true"),
                _ => Value::String(v.to_string()),
            });
            reel.fields.insert(k.to_string(), val);
        } else {
            paths.push(a.clone());
        }
    }
    let out = paths.first().cloned().unwrap_or_else(|| format!("audio_demo_{scene}.wav"));
    let voice = paths.get(1).map(std::path::PathBuf::from);
    let info = phantom_render::scene_info(&reel)?;
    let plan = info.audio;
    println!(
        "{scene}: {:.1}s, bed {:?} at {:.2}, {} cues, {} voiced spans",
        plan.duration,
        plan.bed,
        plan.bed_gain,
        plan.cues.len(),
        plan.talk.len()
    );
    for c in plan.cues.iter().take(40) {
        println!("  {:6.2}s  {:<16} gain {:.3}{}", c.at, c.sound, c.gain, c.dur.map_or(String::new(), |d| format!("  dur {d:.2}")));
    }
    let sfx = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/sfx");
    phantom_render::audio::mix(&plan, voice.as_deref(), &sfx, out.as_ref())?;
    println!("wrote {out}");
    Ok(())
}
