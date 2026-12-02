use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};
use phantom_core::{Encoder, Reel, Word};

use crate::{presets, text::Fonts, Canvas, FrameCtx};

pub struct RenderOptions {
    pub ffmpeg: PathBuf,
    pub fps: u32,
    pub encoder: Encoder,
    /// Called with progress in 0.0..=1.0.
    pub on_progress: Option<Box<dyn Fn(f32) + Send>>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self { ffmpeg: "ffmpeg".into(), fps: 30, encoder: Encoder::X264, on_progress: None }
    }
}

/// What goes into one render besides the reel itself.
#[derive(Default)]
pub struct RenderInput {
    /// Word timeline; empty = spread over the script timings.
    pub words: Vec<Word>,
    /// Voice track (WAV). Sets the video length when present.
    pub voice: Option<PathBuf>,
    /// Background clip, looped, scaled and cropped to fill the frame.
    pub background: Option<PathBuf>,
    /// Music bed, looped and ducked under the voice.
    pub music: Option<PathBuf>,
    /// Length in seconds; 0 = from the reel.
    pub duration: f32,
}

fn encoder_args(e: Encoder) -> &'static [&'static str] {
    match e {
        Encoder::X264 => &["-c:v", "libx264", "-preset", "slow", "-crf", "19", "-profile:v", "high", "-pix_fmt", "yuv420p"],
        Encoder::Nvenc => &[
            "-c:v", "h264_nvenc", "-preset", "p7", "-tune", "hq", "-rc", "vbr", "-cq", "20", "-b:v", "0",
            "-maxrate", "30M", "-bufsize", "60M", "-spatial-aq", "1", "-temporal-aq", "1", "-profile:v", "high", "-pix_fmt", "yuv420p",
        ],
    }
}

/// Render `reel` to an MP4 at `out`.
pub fn render_reel(reel: &Reel, input: &RenderInput, out: &Path, opts: &RenderOptions) -> Result<()> {
    let preset = presets::by_id(&reel.preset).with_context(|| format!("unknown preset '{}'", reel.preset))?;
    let fonts = Fonts::load()?;
    let (w, h) = reel.aspect.size();
    let fields = crate::resolve_fields(preset.as_ref(), reel);
    let words = if input.words.is_empty() { crate::words_from_script(reel) } else { input.words.clone() };
    let transparent = input.background.is_some();
    let mk = |t: f32, duration: f32| FrameCtx {
        reel, fields: &fields, words: &words, t, duration, width: w, height: h, fonts: &fonts, transparent,
    };
    let duration = if input.duration > 0.0 { input.duration } else { preset.duration(&mk(0.0, 0.0)) };
    let frames = (duration * opts.fps as f32).ceil().max(1.0) as u32;

    let mut cmd = Command::new(&opts.ffmpeg);
    cmd.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba"])
        .args(["-s", &format!("{w}x{h}"), "-r", &opts.fps.to_string(), "-i", "-"]);
    let mut next = 1;
    let mut idx = |cmd: &mut Command, args: &[&str], p: &Path| {
        cmd.args(args).arg("-i").arg(p);
        next += 1;
        next - 1
    };
    let bg = input.background.as_deref().map(|p| idx(&mut cmd, &["-stream_loop", "-1"], p));
    let voice = input.voice.as_deref().map(|p| idx(&mut cmd, &[], p));
    let music = input.music.as_deref().map(|p| idx(&mut cmd, &["-stream_loop", "-1"], p));

    let fps = opts.fps;
    let mut graph = match bg {
        Some(b) => format!(
            "[{b}:v]scale={w}:{h}:force_original_aspect_ratio=increase:flags=lanczos,crop={w}:{h},setsar=1,fps={fps},\
             eq=brightness=-0.05:saturation=1.08[bg];[bg][0:v]overlay=format=auto:alpha=premultiplied:shortest=1[v]"
        ),
        None => "[0:v]null[v]".to_string(),
    };
    let loud = "loudnorm=I=-14:TP=-1.5:LRA=11";
    let audio = match (voice, music) {
        (Some(v), Some(m)) => {
            graph += &format!(
                ";[{v}:a]aresample=48000,aformat=channel_layouts=stereo,asplit[v1][v2];\
                 [{m}:a]aresample=48000,aformat=channel_layouts=stereo,volume=0.22[mus];\
                 [mus][v1]sidechaincompress=threshold=0.02:ratio=12:attack=15:release=400[duck];\
                 [v2][duck]amix=inputs=2:duration=first:normalize=0,{loud}[a]"
            );
            true
        }
        (Some(v), None) => {
            graph += &format!(";[{v}:a]aresample=48000,aformat=channel_layouts=stereo,{loud}[a]");
            true
        }
        (None, Some(m)) => {
            graph += &format!(";[{m}:a]aresample=48000,aformat=channel_layouts=stereo,volume=0.5,{loud}[a]");
            true
        }
        (None, None) => false,
    };
    cmd.args(["-filter_complex", &graph, "-map", "[v]"]);
    if audio {
        cmd.args(["-map", "[a]", "-c:a", "aac", "-b:a", "192k", "-ar", "48000"]);
    }
    cmd.args(encoder_args(opts.encoder))
        .args(["-r", &fps.to_string(), "-t", &format!("{duration:.3}"), "-movflags", "+faststart"])
        .arg(out)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped());

    tracing::debug!(?cmd, "ffmpeg");
    let mut ff = cmd.spawn().with_context(|| format!("starting ffmpeg ({}) — is it installed?", opts.ffmpeg.display()))?;
    let mut stdin = ff.stdin.take().context("ffmpeg stdin")?;

    // Frames are independent, so draw a batch of them at once on every core
    // while a writer thread feeds the previous batch to ffmpeg, in order.
    let batch = (rayon::current_num_threads() * 2).max(2) as u32;
    let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<Vec<u8>>>(1);
    let writer = std::thread::spawn(move || -> bool {
        for frames in rx {
            for f in frames {
                if stdin.write_all(&f).is_err() {
                    return false; // ffmpeg exited; its stderr explains why
                }
            }
        }
        true
    });
    let draw = |f: u32| -> Vec<u8> {
        let mut canvas = Canvas::new(w, h);
        canvas.clear(if transparent { tiny_skia::Color::TRANSPARENT } else { tiny_skia::Color::BLACK });
        preset.draw(&mk(f as f32 / fps as f32, duration), &mut canvas);
        canvas.pix.take()
    };
    let mut done = 0u32;
    while done < frames {
        let end = (done + batch).min(frames);
        let out: Vec<Vec<u8>> = {
            use rayon::prelude::*;
            (done..end).into_par_iter().map(draw).collect()
        };
        if tx.send(out).is_err() {
            break;
        }
        done = end;
        if let Some(cb) = &opts.on_progress {
            cb(done as f32 / frames as f32);
        }
    }
    drop(tx);
    writer.join().map_err(|_| anyhow::anyhow!("frame writer panicked"))?;
    let output = ff.wait_with_output()?;
    if !output.status.success() {
        bail!("ffmpeg failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    Ok(())
}
