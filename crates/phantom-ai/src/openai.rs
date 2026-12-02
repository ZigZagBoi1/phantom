use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use phantom_core::AiSettings;
use serde_json::{json, Value};

use crate::{strip_thinking, Message, Provider};

/// Any server implementing the OpenAI chat-completions API.
pub struct OpenAiCompatible {
    settings: AiSettings,
    http: reqwest::Client,
}

impl OpenAiCompatible {
    pub fn new(settings: AiSettings) -> Self {
        Self { settings, http: reqwest::Client::new() }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.settings.base_url.trim_end_matches('/'), path)
    }

    fn req(&self, b: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if self.settings.api_key.is_empty() { b } else { b.bearer_auth(&self.settings.api_key) }
    }
}

#[async_trait]
impl Provider for OpenAiCompatible {
    async fn chat(&self, messages: &[Message]) -> Result<String> {
        let body = json!({
            "model": self.settings.model,
            "messages": messages,
            "temperature": self.settings.temperature,
            "max_tokens": self.settings.max_tokens,
            "stream": false,
        });
        let res = self
            .req(self.http.post(self.url("chat/completions")))
            .json(&body)
            .send()
            .await
            .with_context(|| format!("could not reach {} — is the server running?", self.settings.base_url))?;
        let status = res.status();
        let v: Value = res.json().await.context("invalid JSON from AI server")?;
        if !status.is_success() {
            bail!("AI server returned {status}: {}", v["error"]["message"].as_str().unwrap_or(&v.to_string()));
        }
        let text = v["choices"][0]["message"]["content"]
            .as_str()
            .context("response had no message content")?;
        Ok(strip_thinking(text))
    }

    async fn models(&self) -> Result<Vec<String>> {
        let v: Value = self.req(self.http.get(self.url("models"))).send().await?.json().await?;
        Ok(v["data"]
            .as_array()
            .map(|a| a.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect())
            .unwrap_or_default())
    }
}
