//! Post-render audit: the checks done by hand on the first ink cartoon, run
//! automatically on every video so mistakes are caught before anyone sees them.
//!
//! * **Sync**: transcribe the finished video and compare when each line is heard
//!   with when the scene shows it.
//! * **Frozen picture**: stretches longer than 3 s where nothing on screen changes.
//! * **Sound**: are there sound effects and a music bed in the mix?
//! * **Script**: stage directions or brackets that slipped into captions.

use std::path::Path;

use anyhow::Result;
use phantom_core::{Reel, Settings};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct AuditReport {
    /// No problems that a viewer would notice.
    pub ok: bool,
    /// Human-readable problems, worst first.
    pub issues: Vec<String>,
    /// Largest gap between when a line is shown and when it is heard (seconds).
    pub max_drift: f32,
    /// Longest stretch with a frozen picture (seconds).
    pub longest_freeze: f32,
    pub sfx_cues: usize,
    pub music: bool,
}

fn norm(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).flat_map(char::to_lowercase).collect()
}

/// Audit `out`, the rendered video of `reel` (after voicing, so `_voice` is set).
pub async fn audit(s: &Settings, reel: &Reel, out: &Path) -> Result<AuditReport> {
    let mut r = AuditReport::default();
    let info = phantom_render::scene_info(reel)?;
    r.sfx_cues = info.audio.cues.len();
    r.music = info.audio.bed.as_deref().is_some_and(|b| b != "none");

    // Sync: where is each narration line actually heard?
    if !s.voice.url.is_empty() && info.narration.iter().any(|n| !n.text.trim().is_empty()) {
        let heard = phantom_ai::voice::VoiceClient::new(&s.voice.url).transcribe(out).await?;
        let heard_norm: Vec<String> = heard.iter().map(|w| norm(&w.word)).collect();
        let mut from = 0usize;
        for n in &info.narration {
            let first: Vec<String> = norm(&crate::spoken_text(&n.text)).split_whitespace().take(2).map(String::from).collect();
            if first.is_empty() {
                continue;
            }
            let found = (from..heard.len()).find(|&i| {
                heard_norm[i] == first[0] && first.get(1).is_none_or(|w2| heard_norm.get(i + 1).is_some_and(|h| h == w2))
            });
            if let Some(i) = found {
                let drift = heard[i].start - n.at;
                r.max_drift = r.max_drift.max(drift.abs());
                if drift.abs() > 0.6 {
                    r.issues.push(format!("\"{}…\" is heard at {:.1}s but shown at {:.1}s ({:+.1}s)", first.join(" "), heard[i].start, n.at, drift));
                }
                from = i + 1;
            }
        }
    }

    // Frozen picture.
    let fd = tokio::process::Command::new(&s.ffmpeg_path)
        .args(["-hide_banner", "-i"])
        .arg(out)
        .args(["-vf", "freezedetect=n=0.002:d=3", "-map", "0:v", "-f", "null", "-"])
        .output()
        .await?;
    for line in String::from_utf8_lossy(&fd.stderr).lines() {
        if let Some(v) = line.split("freeze_duration: ").nth(1) {
            let d: f32 = v.trim().parse().unwrap_or(0.0);
            r.longest_freeze = r.longest_freeze.max(d);
        }
    }
    if r.longest_freeze > 3.0 {
        r.issues.push(format!("the picture is frozen for {:.1}s", r.longest_freeze));
    }

    // Sound.
    // Only scenes that had sound in v1.5.1 (an sfx / bed field) are expected to have it.
    let wants = |k: &str| phantom_render::presets::by_id(&reel.preset).is_some_and(|p| p.fields().iter().any(|f| f.key == k));
    let field_off = |k: &str| reel.fields.get(k).is_some_and(|v| v == &serde_json::Value::Bool(false) || v.as_str() == Some("none"));
    if wants("sfx") && !field_off("sfx") && r.sfx_cues == 0 {
        r.issues.push("no sound effects".into());
    }
    if (wants("bed") || reel.preset == "captions") && !field_off("bed") && !r.music {
        r.issues.push("no music bed".into());
    }

    // Topic: did the script stay about the idea it was written from?
    if !reel.idea.trim().is_empty() && !info.narration.is_empty() {
        const SKIP: &[&str] = &[
            "about", "which", "their", "there", "these", "those", "thinks", "starts", "every", "being", "would", "could",
            "should", "after", "before", "while", "where", "when", "what", "with", "from", "that", "this", "your", "they",
            "them", "have", "into", "once", "used",
        ];
        let said = norm(&info.narration.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(" "));
        let keys: Vec<String> = norm(&reel.idea)
            .split_whitespace()
            .filter(|w| w.len() >= 4 && !SKIP.contains(w))
            .map(|w| w.trim_end_matches('s').to_string())
            .collect();
        let hits = keys.iter().filter(|k| said.contains(k.as_str())).count();
        if !keys.is_empty() && hits * 3 < keys.len() {
            r.issues.push(format!("the script drifted off topic (mentions {hits} of {} key words from the idea)", keys.len()));
        }
    }
    // Narration that describes the edit instead of telling the story.
    const EDIT_TALK: &[&str] = &["the camera", "music swells", "fade to black", "fades to black", "the screen", "cut to"];
    if let Some((n, p)) = info.narration.iter().find_map(|n| {
        let l = n.text.to_lowercase();
        EDIT_TALK.iter().find(|p| l.contains(**p)).map(|p| (n, p))
    }) {
        r.issues.push(format!("narration describes the edit (\"{p}\"): {}", n.text));
    }

    // Script.
    for (k, v) in &reel.fields {
        if k.starts_with('_') {
            continue;
        }
        if let Some(t) = v.as_str() {
            if t.contains('[') || t.to_lowercase().contains("end card") {
                r.issues.push(format!("field \"{k}\" still has a stage direction"));
            }
        }
    }

    r.ok = r.issues.is_empty();
    Ok(r)
}
