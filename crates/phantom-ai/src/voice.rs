//! Client for the Phantom voice service (`services/voice`): Kokoro speech
//! plus Whisper word timings.

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Clone, Deserialize)]
pub struct SpokenWord {
    pub word: String,
    pub start: f32,
    pub end: f32,
}

#[derive(Debug, Clone)]
pub struct Speech {
    /// 16-bit mono WAV bytes.
    pub wav: Vec<u8>,
    pub sample_rate: u32,
    pub duration: f32,
    pub words: Vec<SpokenWord>,
}

#[derive(Deserialize)]
struct Raw {
    sample_rate: u32,
    duration: f32,
    audio_b64: String,
    words: Vec<SpokenWord>,
}

pub struct VoiceClient {
    base: String,
    http: reqwest::Client,
}

impl VoiceClient {
    pub fn new(base: impl Into<String>) -> Self {
        Self { base: base.into().trim_end_matches('/').to_string(), http: reqwest::Client::new() }
    }

    pub async fn speak(&self, text: &str, voice: &str, speed: f32) -> Result<Speech> {
        let res = self
            .http
            .post(format!("{}/speak", self.base))
            .json(&json!({ "text": text, "voice": voice, "speed": speed }))
            .send()
            .await
            .with_context(|| format!("voice service at {} is not reachable", self.base))?;
        if !res.status().is_success() {
            bail!("voice service: {}", res.text().await.unwrap_or_default());
        }
        let raw: Raw = res.json().await?;
        use base64::Engine;
        let wav = base64::engine::general_purpose::STANDARD.decode(raw.audio_b64)?;
        Ok(Speech { wav, sample_rate: raw.sample_rate, duration: raw.duration, words: raw.words })
    }

    pub async fn voices(&self) -> Result<Vec<String>> {
        Ok(self.http.get(format!("{}/voices", self.base)).send().await?.json().await?)
    }

    /// Word-timed transcript of a local media file (the service must see the same path).
    pub async fn transcribe(&self, path: &std::path::Path) -> Result<Vec<SpokenWord>> {
        #[derive(Deserialize)]
        struct T { words: Vec<SpokenWord> }
        let res = self.http.post(format!("{}/transcribe", self.base)).json(&json!({ "path": path })).send().await?;
        if !res.status().is_success() {
            bail!("transcribe: {}", res.text().await.unwrap_or_default());
        }
        Ok(res.json::<T>().await?.words)
    }

    /// Ask the service to free its GPU memory now.
    pub async fn unload(&self) -> Result<()> {
        self.http.post(format!("{}/unload", self.base)).send().await?;
        Ok(())
    }
}

/// If `base_url` is an Ollama server, tell it to drop `model` from VRAM so the
/// voice models get the GPU. Harmless on other servers.
pub async fn unload_ollama(base_url: &str, model: &str) {
    let root = base_url.trim_end_matches('/').trim_end_matches("/v1");
    let _ = reqwest::Client::new()
        .post(format!("{root}/api/generate"))
        .json(&json!({ "model": model, "keep_alive": 0 }))
        .send()
        .await;
}
