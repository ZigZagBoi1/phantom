use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};
use phantom_core::Reel;
use tiny_skia::Pixmap;

use crate::{presets, text::Fonts, FrameCtx};

pub struct RenderOptions {
    pub ffmpeg: PathBuf,
    pub fps: u32,
    /// Called with progress in 0.0..=1.0.
    pub on_progress: Option<Box<dyn Fn(f32) + Send>>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self { ffmpeg: "ffmpeg".into(), fps: 30, on_progress: None }
    }
}

/// Render `reel` to an H.264 MP4 at `out`.
pub fn render_reel(reel: &Reel, out: &Path, opts: &RenderOptions) -> Result<()> {
    let preset = presets::by_id(&reel.preset)
        .with_context(|| format!("unknown preset '{}'", reel.preset))?;
    let fonts = Fonts::load()?;
    let (w, h) = reel.aspect.size();
    let frames = (reel.duration() * opts.fps as f32).ceil().max(1.0) as u32;

    let mut ff = Command::new(&opts.ffmpeg)
        .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba"])
        .args(["-s", &format!("{w}x{h}"), "-r", &opts.fps.to_string(), "-i", "-"])
        .args(["-c:v", "libx264", "-preset", "medium", "-crf", "20", "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
        .arg(out)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("starting ffmpeg ({}) — is it installed?", opts.ffmpeg.display()))?;

    let mut stdin = ff.stdin.take().context("ffmpeg stdin")?;
    let mut pix = Pixmap::new(w, h).context("allocating frame")?;
    for f in 0..frames {
        pix.fill(tiny_skia::Color::BLACK);
        let ctx = FrameCtx { reel, t: f as f32 / opts.fps as f32, width: w, height: h, fonts: &fonts };
        preset.draw(&ctx, &mut pix);
        // tiny-skia stores premultiplied RGBA; all our frames are opaque, so it is plain RGBA.
        if stdin.write_all(pix.data()).is_err() {
            break; // ffmpeg exited; its stderr explains why
        }
        if let Some(cb) = &opts.on_progress {
            cb((f + 1) as f32 / frames as f32);
        }
    }
    drop(stdin);
    let output = ff.wait_with_output()?;
    if !output.status.success() {
        bail!("ffmpeg failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    Ok(())
}
