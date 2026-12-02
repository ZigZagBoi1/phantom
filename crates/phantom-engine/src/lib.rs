//! The whole job, start to finish:
//! idea → script (LLM) → speech per line (Kokoro) → word timings (Whisper)
//! → background / music pick → render + mix + encode (ffmpeg).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use phantom_ai::voice::{unload_ollama, VoiceClient};
use phantom_ai::Message;
use phantom_core::{parse_script, ProviderKind, Reel, ScriptLine, Settings, Word};
use phantom_render::{tokens, RenderInput, RenderOptions};

pub const SCRIPT_PROMPT: &str = "You write voiceover scripts for short vertical videos (YouTube Shorts, Reels, TikTok).\n\
Rules:\n\
- 7 to 11 lines, one sentence or phrase per line, 4 to 14 words each. Total 25 to 45 seconds spoken.\n\
- Line 1 is the hook: a surprising claim, a question or a stake, under 10 words. No greetings.\n\
- Every line earns the next. Concrete facts, numbers and examples beat generic advice.\n\
- The last line pays off the hook or gives one clear takeaway. No 'like and subscribe'.\n\
- Wrap the single most important word of a line in *asterisks* (at most one per line).\n\
- Write how people talk: contractions, short words. No emojis, hashtags or stage directions.\n\
- Only state facts you are confident are true.\n\
Reply with ONLY the lines, one per line. No numbering, no title, no commentary.";

/// Ask the configured model for a script.
pub async fn write_script(s: &Settings, idea: &str) -> Result<Vec<ScriptLine>> {
    let provider = phantom_ai::from_settings(&s.ai);
    let text = provider.chat(&[Message::system(SCRIPT_PROMPT), Message::user(format!("Topic: {idea}"))]).await;
    if s.ai.provider == ProviderKind::Local {
        // Give the GPU back to the voice models.
        unload_ollama(&s.ai.base_url, &s.ai.model).await;
    }
    let lines: Vec<ScriptLine> = parse_script(&clean_reply(&text?));
    if lines.len() < 3 {
        bail!("the model's reply did not look like a script; try again or pick a bigger model");
    }
    Ok(lines)
}

/// Remove numbering/bullets/quotes models add despite instructions.
fn clean_reply(text: &str) -> String {
    text.lines()
        .map(|l| {
            let l = l.trim().trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ')' | '-' | '•'));
            l.trim().trim_matches('"').trim().to_string()
        })
        .filter(|l| !l.is_empty() && !l.ends_with(':'))
        .collect::<Vec<_>>()
        .join("\n")
}

pub struct Voiced {
    pub words: Vec<Word>,
    pub wav: PathBuf,
    pub duration: f32,
}

/// Speak every line, stitch the audio into one WAV and build the word timeline.
/// Updates each line's `seconds` to when it is actually spoken.
pub async fn voice_reel(s: &Settings, reel: &mut Reel, workdir: &Path) -> Result<Voiced> {
    let client = VoiceClient::new(&s.voice.url);
    let mut all: Vec<i16> = Vec::new();
    let mut rate = 24_000;
    let mut words = Vec::new();
    let gap_samples = |rate: u32| (s.voice.gap * rate as f32) as usize;
    let lead_in = 0.15;

    for (i, line) in reel.script.iter_mut().enumerate() {
        let spoken = line.say.clone().unwrap_or_else(|| line.text.replace('*', ""));
        if i == 0 {
            all.resize((lead_in * rate as f32) as usize, 0);
        }
        let offset = all.len() as f32 / rate as f32;
        line.seconds = offset;
        if spoken.trim().is_empty() {
            all.resize(all.len() + rate as usize, 0);
            continue;
        }
        let sp = client.speak(&spoken, &s.voice.voice, s.voice.speed).await.with_context(|| format!("speaking line {}", i + 1))?;
        let mut rd = hound::WavReader::new(std::io::Cursor::new(&sp.wav))?;
        rate = rd.spec().sample_rate;
        all.extend(rd.samples::<i16>().filter_map(Result::ok));
        all.resize(all.len() + gap_samples(rate), 0);
        words.extend(align(&line.text, &sp.words, offset, i));
    }
    client.unload().await.ok();

    let wav = workdir.join("voice.wav");
    let mut wr = hound::WavWriter::create(&wav, hound::WavSpec { channels: 1, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int })?;
    for x in &all {
        wr.write_sample(*x)?;
    }
    wr.finalize()?;
    let duration = all.len() as f32 / rate as f32 + 0.4;
    Ok(Voiced { words, wav, duration })
}

fn norm(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Put Whisper's timings on the script's own words (keeping its spelling,
/// punctuation and `*marks*`). Falls back to Whisper's words if they differ.
fn align(script_line: &str, heard: &[phantom_ai::voice::SpokenWord], offset: f32, line: usize) -> Vec<Word> {
    let toks = tokens(script_line);
    let same = toks.len() == heard.len()
        && toks.iter().zip(heard).filter(|((t, _), h)| norm(t) == norm(&h.word)).count() * 2 >= toks.len();
    if same {
        toks.into_iter()
            .zip(heard)
            .map(|((text, hl), h)| Word { text, start: offset + h.start, end: offset + h.end, line, highlight: hl })
            .collect()
    } else {
        let marked: Vec<String> = toks.iter().filter(|(_, hl)| *hl).map(|(t, _)| norm(t)).collect();
        heard
            .iter()
            .map(|h| Word { text: h.word.clone(), start: offset + h.start, end: offset + h.end, line, highlight: marked.contains(&norm(&h.word)) })
            .collect()
    }
}

/// Random file with one of `exts` in `dir` (non-recursive). None if dir is empty/unset.
pub fn pick_file(dir: &str, exts: &[&str]) -> Option<PathBuf> {
    use rand::seq::SliceRandom;
    if dir.is_empty() {
        return None;
    }
    let files: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| exts.contains(&e.to_ascii_lowercase().as_str())))
        .collect();
    files.choose(&mut rand::thread_rng()).cloned()
}

pub const VIDEO_EXTS: &[&str] = &["mp4", "mov", "webm", "mkv", "m4v"];
pub const AUDIO_EXTS: &[&str] = &["mp3", "wav", "m4a", "ogg", "flac", "opus"];

pub type Progress = Arc<dyn Fn(&str, f32) + Send + Sync>;

/// Voice (if configured) and render `reel` to `out`.
pub async fn produce(s: &Settings, reel: &mut Reel, out: &Path, progress: Progress) -> Result<PathBuf> {
    let workdir = out.with_extension("work");
    std::fs::create_dir_all(&workdir)?;
    let mut input = RenderInput::default();
    if !s.voice.url.is_empty() {
        progress("voice", 0.0);
        let v = voice_reel(s, reel, &workdir).await?;
        input.words = v.words;
        input.voice = Some(v.wav);
        input.duration = v.duration;
    }
    input.background = pick_file(&s.backgrounds_dir, VIDEO_EXTS);
    input.music = pick_file(&s.music_dir, AUDIO_EXTS);

    let reel2 = reel.clone();
    let out2 = out.to_path_buf();
    let p2 = progress.clone();
    let opts = RenderOptions {
        ffmpeg: s.ffmpeg_path.clone().into(),
        fps: s.fps,
        encoder: s.encoder,
        on_progress: Some(Box::new(move |f| p2("render", f))),
    };
    tokio::task::spawn_blocking(move || phantom_render::render_reel(&reel2, &input, &out2, &opts)).await??;
    let _ = std::fs::remove_dir_all(&workdir);
    progress("done", 1.0);
    Ok(out.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_numbering() {
        assert_eq!(clean_reply("1. Hook here\n2) Next *one*\nScript:\n\"Quoted\""), "Hook here\nNext *one*\nQuoted");
    }

    #[test]
    fn aligns_to_script_words() {
        let heard = vec![
            phantom_ai::voice::SpokenWord { word: "Your".into(), start: 0.0, end: 0.2 },
            phantom_ai::voice::SpokenWord { word: "sleep.".into(), start: 0.2, end: 0.6 },
        ];
        let w = align("Your *sleep.*", &heard, 1.0, 0);
        assert_eq!(w[1].text, "sleep.");
        assert!(w[1].highlight);
        assert_eq!(w[1].start, 1.2);
    }
}
