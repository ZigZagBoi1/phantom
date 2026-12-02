//! The whole job, start to finish:
//! idea → script (LLM) → speech per line (Kokoro) → word timings (Whisper)
//! → background / music pick → render + mix + encode (ffmpeg).

pub mod audit;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use phantom_ai::voice::{unload_ollama, VoiceClient};
use phantom_ai::Message;
use phantom_core::{parse_script, ProviderKind, Reel, ScriptLine, Settings, Word};
use phantom_render::{tokens, FieldKind, RenderInput, RenderOptions};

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

/// Voice a themed scene in two passes, the way v1.5.1 did:
/// 1. speak every narration line and record each clip's real length and word times
///    in the hidden `_voice` field, so the scene's beats stretch to fit the voice;
/// 2. ask the scene for its (now stretched) cues and lay each clip exactly on its cue.
///
/// Captions and visuals then follow the voice for every scene built on the kit's beats.
pub async fn voice_scene(s: &Settings, reel: &mut Reel, workdir: &Path) -> Result<Option<Voiced>> {
    let first = phantom_render::scene_info(reel)?;
    if first.narration.iter().all(|n| n.text.trim().is_empty()) {
        return Ok(None);
    }
    let client = VoiceClient::new(&s.voice.url);
    let mut rate = 24_000u32;
    let mut clips: std::collections::HashMap<String, (Vec<i16>, Vec<phantom_ai::voice::SpokenWord>)> = Default::default();
    let mut record = serde_json::Map::new();
    for (i, n) in first.narration.iter().enumerate() {
        let key = phantom_render::presets::kit::voice_key(&n.text);
        if key.is_empty() || clips.contains_key(&key) {
            continue;
        }
        let spoken = spoken_text(&n.text);
        let sp = client.speak(&spoken, &s.voice.voice, s.voice.speed).await.with_context(|| format!("speaking line {}", i + 1))?;
        let mut rd = hound::WavReader::new(std::io::Cursor::new(&sp.wav))?;
        rate = rd.spec().sample_rate;
        let samples: Vec<i16> = rd.samples::<i16>().filter_map(Result::ok).collect();
        let dur = samples.len() as f32 / rate as f32;
        record.insert(key.clone(), serde_json::json!({ "dur": dur, "words": sp.words.iter().map(|w| w.start).collect::<Vec<_>>() }));
        clips.insert(key, (samples, sp.words));
    }
    client.unload().await.ok();
    reel.fields.insert("_voice".into(), serde_json::Value::Object(record));

    // Pass 2: cues now account for the real clip lengths.
    let info = phantom_render::scene_info(reel)?;
    let mut all: Vec<i16> = Vec::new();
    let mut words = Vec::new();
    for (i, n) in info.narration.iter().enumerate() {
        let Some((samples, heard)) = clips.get(&phantom_render::presets::kit::voice_key(&n.text)) else { continue };
        let start = (n.at.max(0.0) * rate as f32) as usize;
        if all.len() < start + samples.len() {
            all.resize(start + samples.len(), 0);
        }
        // Mix (not overwrite) in case two cues overlap.
        for (k, x) in samples.iter().enumerate() {
            all[start + k] = all[start + k].saturating_add(*x);
        }
        words.extend(align(&n.text, heard, start as f32 / rate as f32, i));
    }
    let wav = workdir.join("voice.wav");
    let mut wr = hound::WavWriter::create(&wav, hound::WavSpec { channels: 1, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int })?;
    for x in &all {
        wr.write_sample(*x)?;
    }
    wr.finalize()?;
    let duration = (all.len() as f32 / rate as f32 + 0.6).max(info.duration);
    Ok(Some(Voiced { words, wav, duration }))
}

/// What the TTS should actually say for a caption line: no stage directions,
/// no markup, symbols written out ("$200/month" → "200 dollars a month").
pub fn spoken_text(line: &str) -> String {
    let mut t = strip_stage_directions(line).replace('*', "");
    // "$1,200" → "1,200 dollars"
    let mut out = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' && chars.peek().is_some_and(|d| d.is_ascii_digit()) {
            let mut num = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() || d == ',' || d == '.' { num.push(d); chars.next(); } else { break }
            }
            let mult = match chars.peek() {
                Some('k') | Some('K') => { chars.next(); " thousand" }
                Some('m') | Some('M') => { chars.next(); " million" }
                Some('b') | Some('B') => { chars.next(); " billion" }
                _ => "",
            };
            out += &format!("{num}{mult} dollars");
        } else {
            out.push(c);
        }
    }
    t = out;
    for (a, b) in [("/month", " a month"), ("/mo", " a month"), ("/year", " a year"), ("/yr", " a year"), ("/week", " a week"), ("/day", " a day"),
                   ("/hour", " an hour"), ("/hr", " an hour"), ("%", " percent"), (" & ", " and "), (" — ", ", "), ("—", ", "), ("–", ", "), ("…", "...")] {
        t = t.replace(a, b);
    }
    t.replace(['“', '”', '"'], "").replace(" ,", ",").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Remove `[stage directions]` and `(parentheticals in brackets)` models add to lines.
pub fn strip_stage_directions(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut depth = 0;
    for c in line.chars() {
        match c {
            '[' => depth += 1,
            ']' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Ask the model to fill a themed scene's fields for `idea` in `style`.
/// Returns field values to store in `reel.fields` (style defaults included).
pub async fn write_fields(s: &Settings, idea: &str, style_id: &str) -> Result<(String, std::collections::BTreeMap<String, serde_json::Value>)> {
    use phantom_render::styles;
    let style = styles::by_id(style_id).with_context(|| format!("unknown style '{style_id}'"))?;
    let preset = phantom_render::presets::by_id(style.scene).with_context(|| format!("style {style_id} uses unknown scene {}", style.scene))?;
    let defs = preset.fields();
    // Only content goes to the model; looks, sound and branding stay at the style's settings.
    const SETTINGS: &[&str] = &[
        "logo", "voice", "disclaimer", "cta", "cta_sub", "card_by", "banner", "music", "font", "video", "vo_cache", "voice_standin",
        "voice_free", "screen", "image", "images", "audio", "char_color", "logo_text",
    ];
    let is_fixed = |k: &str| style.defaults.iter().any(|(dk, _)| *dk == k);
    let content: Vec<&phantom_render::FieldDef> = defs
        .iter()
        .filter(|f| !is_fixed(f.key))
        .filter(|f| match f.kind {
            FieldKind::Lines | FieldKind::LongText => true,
            FieldKind::Text => !SETTINGS.contains(&f.key),
            _ => false,
        })
        .collect();
    let required: Vec<&str> = content.iter().filter(|f| f.kind == FieldKind::Lines).map(|f| f.key).take(1).collect();
    let mut field_doc = String::new();
    for f in &content {
        let example = match &f.default {
            serde_json::Value::String(d) if !d.is_empty() => d.chars().take(700).collect::<String>(),
            _ => String::new(),
        };
        field_doc += &format!(
            "### \"{key}\" — {label}{req}\n{help}{ex}\n",
            key = f.key,
            label = f.label,
            req = if required.contains(&f.key) { " (REQUIRED)" } else { "" },
            help = if f.help.is_empty() { String::new() } else { format!("{}\n", f.help) },
            ex = if example.is_empty() { String::new() } else { format!("Example of the exact format (about a different topic; do NOT reuse its content):\n{example}\n") },
        );
    }
    let keys: Vec<&str> = content.iter().map(|f| f.key).collect();
    let system = format!(
        "{playbook}\n\n## Style: {name}\n{rules}\n\n## Scene \"{scene}\"\n{help}\n\n## Fields to write\n{field_doc}\n\
         Reply with ONLY one JSON object. Allowed keys: {keys}. Values are strings; a multi-row field is ONE string with \n between rows, \
         keeping the exact `|` column format shown in its example. Every word must be about the user's topic — write all-new content, never \
         the example's. Fill every REQUIRED field.",
        playbook = styles::WRITING_PLAYBOOK, name = style.name, rules = style.rules, scene = style.scene,
        help = styles::scene_ai_help(style.scene), keys = keys.join(", "),
    );
    let provider = phantom_ai::from_settings(&s.ai);
    let mut msgs = vec![Message::system(system), Message::user(format!("Make one video about: {idea}"))];
    let mut got = serde_json::Map::new();
    for attempt in 0..2 {
        let reply = provider.chat(&msgs).await?;
        tracing::debug!(target: "phantom_engine::fields", "model reply for style {style_id} (attempt {attempt}):\n{reply}");
        if let Some(serde_json::Value::Object(m)) = extract_json(&reply) {
            for (k, v) in m {
                if keys.contains(&k.as_str()) {
                    let v = match v {
                        serde_json::Value::Array(a) => serde_json::Value::String(a.iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).collect::<Vec<_>>().join("\n")),
                        v => v,
                    };
                    got.insert(k, v);
                }
            }
        }
        let missing: Vec<&str> = required.iter().copied().filter(|k| got.get(*k).and_then(|v| v.as_str()).is_none_or(|v| v.trim().is_empty())).collect();
        if missing.is_empty() {
            break;
        }
        msgs.push(Message::assistant(reply));
        msgs.push(Message::user(format!("You did not fill {}. Reply again with the full JSON object, including {} in the exact row format.", missing.join(", "), missing.join(", "))));
    }
    // Review pass: the model checks its draft against the scene's rules and fixes it.
    if required.iter().all(|k| got.contains_key(*k)) {
        msgs.push(Message::assistant(serde_json::Value::Object(got.clone()).to_string()));
        msgs.push(Message::user(format!(
            "{REVIEW_PROMPT}\n\nThe video MUST stay about: {idea}\nKeep the same story, characters and jokes from your draft. \
             Fix only the problems in the checklist; do not write a different story."
        )));
        match provider.chat(&msgs).await {
            Ok(reply) => {
                tracing::debug!(target: "phantom_engine::fields", "review reply for style {style_id}:
{reply}");
                if let Some(serde_json::Value::Object(m)) = extract_json(&reply) {
                    for (k, v) in m {
                        if keys.contains(&k.as_str()) && v.as_str().is_some_and(|x| !x.trim().is_empty()) {
                            got.insert(k, v);
                        }
                    }
                }
            }
            Err(e) => tracing::warn!("review pass failed, keeping the draft: {e:#}"),
        }
    }
    if s.ai.provider == ProviderKind::Local {
        unload_ollama(&s.ai.base_url, &s.ai.model).await;
    }
    // Stage directions never belong on screen or in the voice.
    for v in got.values_mut() {
        if let serde_json::Value::String(t) = v {
            *t = t.lines().map(strip_stage_directions).collect::<Vec<_>>().join("
");
        }
    }
    if let Some(k) = required.iter().find(|k| !got.contains_key(**k)) {
        bail!("the model never wrote the \"{k}\" field; try again or use a bigger model");
    }
    let mut fields: std::collections::BTreeMap<String, serde_json::Value> =
        style.defaults.iter().map(|(k, v)| (k.to_string(), serde_json::Value::String(v.to_string()))).collect();
    fields.extend(got);
    // Old demo disclaimers ("not financial advice") only belong where the style sets one.
    if !is_fixed("disclaimer") && defs.iter().any(|f| f.key == "disclaimer") {
        fields.insert("disclaimer".into(), serde_json::Value::String(String::new()));
    }
    // Turn the scene's voice-over on when a voice service is configured.
    if !s.voice.url.is_empty() && defs.iter().any(|f| f.key == "voiceover") {
        fields.insert("voiceover".into(), serde_json::Value::Bool(true));
    }
    Ok((style.scene.to_string(), fields))
}

/// Second pass: lessons from audited videos, applied to every script.
const REVIEW_PROMPT: &str = "Review your JSON line by line against the scene rules above and fix every problem. Checklist:
1. Only use the moves, props, sets, shots, visuals, flags and cast members the scene lists. Replace anything else with the closest listed one    (e.g. there is no cat prop: show the person, or use a listed prop that fits).
2. The cast are the scene's own people. A character can be NAMED anything in the narration, but who= must point at the cast slot playing them,    and don't describe a cast member as something they visibly are not (an animal, a child) unless the scene can show it.
3. The first column is how many SECONDS that line stays on screen (about 2 to 5), not a running timestamp.
4. No stage directions, brackets, notes or 'End card' text inside narration or captions: every caption is a line the voice says.
5. Labels, numbers and stamps must be real facts from this story; never leave an example's value (years, percentages) in.
6. Every line moves the story forward; the first line hooks; the last line pays it off.
7. Each line names what's on screen, and the props/shot of that line show exactly that.
8. Narration is what a narrator or character SAYS to the viewer. Never describe the camera, music, cuts, fades or the screen
   (no 'the camera whips', 'the music swells', 'fade to black'): use the shot and sound flags for those.
Reply with ONLY the corrected JSON object, same keys.";

/// First balanced `{...}` in a model reply (handles ```json fences and prose around it).
fn extract_json(text: &str) -> Option<serde_json::Value> {
    let bytes = text.as_bytes();
    let mut start = None;
    let (mut depth, mut in_str, mut esc) = (0i32, false, false);
    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            match (esc, b) { (true, _) => esc = false, (_, b'\\') => esc = true, (_, b'"') => in_str = false, _ => {} }
            continue;
        }
        match b {
            b'"' if start.is_some() => in_str = true,
            b'{' => { if depth == 0 { start = Some(i) } depth += 1 }
            b'}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    if let Ok(v) = serde_json::from_str(&text[start?..=i]) { return Some(v) }
                    start = None;
                }
            }
            _ => {}
        }
    }
    None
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

/// The bundled CC0 sound-effect pack (`assets/sfx`), or `PHANTOM_SFX_DIR`.
pub fn sfx_dir() -> PathBuf {
    std::env::var_os("PHANTOM_SFX_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/sfx")))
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
        let voiced = if reel.preset == "captions" { Some(voice_reel(s, reel, &workdir).await?) } else { voice_scene(s, reel, &workdir).await? };
        if let Some(v) = voiced {
            input.words = v.words;
            input.voice = Some(v.wav);
            input.duration = v.duration;
        }
    }
    input.background = pick_file(&s.backgrounds_dir, VIDEO_EXTS);
    input.music = pick_file(&s.music_dir, AUDIO_EXTS);

    // Sound effects, synthesized music bed and ambience, mixed with the voice.
    progress("sound", 0.0);
    let info = phantom_render::scene_info(reel)?;
    let mut plan = info.audio;
    plan.duration = plan.duration.max(input.duration).max(info.duration);
    if input.music.is_some() {
        plan.bed = None; // the user's own track replaces the synthesized bed
    }
    if !plan.cues.is_empty() || plan.bed.is_some() || plan.ambience.is_some() {
        let mixed = workdir.join("mix.wav");
        let voice = input.voice.clone();
        let sfx_dir = sfx_dir();
        let m2 = mixed.clone();
        tokio::task::spawn_blocking(move || phantom_render::audio::mix(&plan, voice.as_deref(), &sfx_dir, &m2)).await??;
        input.voice = Some(mixed);
        if input.duration <= 0.0 {
            input.duration = info.duration;
        }
    }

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
    progress("audit", 0.0);
    match audit::audit(s, reel, out).await {
        Ok(report) => {
            if !report.ok {
                tracing::warn!("audit found {} issue(s): {}", report.issues.len(), report.issues.join("; "));
            }
            reel.audit = serde_json::to_value(&report).ok();
        }
        Err(e) => tracing::warn!("audit could not run: {e:#}"),
    }
    progress("done", 1.0);
    Ok(out.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_symbols() {
        assert_eq!(spoken_text("[Note on the door] 'Rent is now $200/month.'"), "'Rent is now 200 dollars a month.'");
        assert_eq!(spoken_text("Up 12% — in *one* day"), "Up 12 percent, in one day");
        assert_eq!(spoken_text("$1.5M raised"), "1.5 million dollars raised");
    }

    #[test]
    fn finds_json() {
        let v = extract_json("<think>x</think>Sure:
```json
{\"a\": \"b}\", \"n\": {\"x\": 1}}
```").unwrap();
        assert_eq!(v["a"], "b}");
        assert_eq!(v["n"]["x"], 1);
    }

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
