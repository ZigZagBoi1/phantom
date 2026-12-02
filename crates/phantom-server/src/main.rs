//! `phantom` — headless Phantom.
//!
//! * `phantom serve` — web UI + API (default 0.0.0.0:7860)
//! * `phantom make "idea"` — one reel from the command line
//! * `phantom doctor` — check ffmpeg, the AI server and the voice service

mod api;
mod jobs;

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::{Parser, Subcommand};
use phantom_core::{Reel, Store};

#[derive(Parser)]
#[command(name = "phantom", version, about = "Make short vertical videos with local AI")]
struct Cli {
    /// Database file (default: ~/.local/share/phantom/phantom.json).
    #[arg(long, global = true)]
    db: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run the web UI and API.
    Serve {
        #[arg(long, default_value = "0.0.0.0:7860")]
        addr: String,
    },
    /// Write, voice and render one reel.
    Make {
        idea: String,
        /// Style id (see the gallery); default "captions".
        #[arg(short, long, default_value = "captions")]
        style: String,
        /// Use this AI model for this video only (e.g. gemma4:12b).
        #[arg(short, long)]
        model: Option<String>,
        /// Use these field values (a JSON file) instead of asking the AI to write them.
        #[arg(long)]
        fields: Option<PathBuf>,
        /// Output file (default: the media folder).
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Check that every dependency is reachable.
    Doctor,
}

pub fn open_store(db: Option<PathBuf>) -> Result<Store> {
    match db {
        Some(p) => Store::open(p),
        None => Store::open_default(),
    }
}

pub fn output_dir(store: &Store) -> PathBuf {
    let s = &store.db.settings.output_dir;
    if s.is_empty() { store.media_dir() } else { PathBuf::from(s) }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
    let cli = Cli::parse();
    let store = open_store(cli.db)?;
    match cli.cmd {
        Cmd::Serve { addr } => api::serve(store, &addr).await,
        Cmd::Make { idea, style, model, fields, out } => make(store, idea, style, model, fields, out).await,
        Cmd::Doctor => doctor(store).await,
    }
}

async fn make(mut store: Store, idea: String, style: String, model: Option<String>, fields: Option<PathBuf>, out: Option<PathBuf>) -> Result<()> {
    let mut s = store.db.settings.clone();
    if let Some(m) = model {
        s.ai.model = m;
    }
    eprintln!("✍  writing script with {} …", s.ai.model);
    let mut reel = Reel::new(idea.chars().take(60).collect::<String>(), "captions");
    reel.idea = idea.clone();
    if let Some(path) = fields {
        let def = phantom_render::styles::by_id(&style);
        reel.style = style.clone();
        reel.preset = def.map(|d| d.scene.to_string()).unwrap_or_else(|| style.clone());
        reel.fields = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        eprintln!("   using hand-written fields from {}", path.display());
    } else if style == "captions" {
        reel.script = phantom_engine::write_script(&s, &idea).await?;
        for l in &reel.script {
            eprintln!("   {}", l.text);
        }
    } else {
        let (scene, fields) = phantom_engine::write_fields(&s, &idea, &style).await?;
        reel.style = style.clone();
        reel.preset = scene;
        for (k, v) in &fields {
            eprintln!("   {k}: {}", v.to_string().chars().take(140).collect::<String>());
        }
        reel.fields = fields;
    }
    let dir = output_dir(&store);
    std::fs::create_dir_all(&dir)?;
    let out = out.unwrap_or_else(|| dir.join(format!("{}.mp4", reel.id)));
    let last = std::sync::atomic::AtomicU32::new(u32::MAX);
    let progress: phantom_engine::Progress = Arc::new(move |stage: &str, f: f32| {
        // Print each stage once, and the render every 10%.
        let key = if stage == "render" { (f * 10.0) as u32 } else { 100 + stage.len() as u32 };
        if last.swap(key, std::sync::atomic::Ordering::Relaxed) != key {
            eprintln!("   {stage} {:>3.0}%", f * 100.0);
        }
    });
    let path = phantom_engine::produce(&s, &mut reel, &out, progress).await?;
    reel.output = Some(path.clone());
    reel.status = phantom_core::ReelStatus::Ready;
    if let Some(a) = &reel.audit {
        eprintln!("   audit: {}", a);
    }
    store.db.reels.insert(0, reel);
    store.save()?;
    println!("{}", path.display());
    Ok(())
}

async fn doctor(store: Store) -> Result<()> {
    let s = &store.db.settings;
    let ok = |b: bool| if b { "✔" } else { "✖" };
    let ff = std::process::Command::new(&s.ffmpeg_path).arg("-hide_banner").arg("-encoders").output();
    let encoders = ff.as_ref().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    println!("{} ffmpeg ({})", ok(ff.is_ok()), s.ffmpeg_path);
    println!("{} libx264   {} h264_nvenc", ok(encoders.contains("libx264")), ok(encoders.contains("h264_nvenc")));
    let models = phantom_ai::from_settings(&s.ai).models().await;
    let has = models.as_ref().map(|m| m.iter().any(|x| x == &s.ai.model)).unwrap_or(false);
    println!("{} AI server {} — model {} {}", ok(models.is_ok()), s.ai.base_url, s.ai.model, if has { "installed" } else { "NOT FOUND" });
    if s.voice.url.is_empty() {
        println!("- voice disabled");
    } else {
        let v = phantom_ai::voice::VoiceClient::new(&s.voice.url).voices().await;
        println!("{} voice service {} ({} voices)", ok(v.is_ok()), s.voice.url, v.map(|v| v.len()).unwrap_or(0));
    }
    println!("  data: {}", output_dir(&store).display());
    Ok(())
}
