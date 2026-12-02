use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use phantom_core::AiSettings;
use serde_json::{json, Value};

use crate::{Message, Provider, Role};

const API_VERSION: &str = "2023-06-01";

pub struct Anthropic {
    settings: AiSettings,
    http: reqwest::Client,
}

impl Anthropic {
    pub fn new(settings: AiSettings) -> Self {
        Self { settings, http: reqwest::Client::new() }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/v1/{}", self.settings.base_url.trim_end_matches('/'), path)
    }
}

#[async_trait]
impl Provider for Anthropic {
    async fn chat(&self, messages: &[Message]) -> Result<String> {
        let system: Vec<&str> = messages.iter().filter(|m| m.role == Role::System).map(|m| m.content.as_str()).collect();
        let turns: Vec<&Message> = messages.iter().filter(|m| m.role != Role::System).collect();
        let mut body = json!({
            "model": self.settings.model,
            "max_tokens": self.settings.max_tokens,
            "temperature": self.settings.temperature,
            "messages": turns,
        });
        if !system.is_empty() {
            body["system"] = json!(system.join("\n\n"));
        }
        let res = self
            .http
            .post(self.url("messages"))
            .header("x-api-key", &self.settings.api_key)
            .header("anthropic-version", API_VERSION)
            .json(&body)
            .send()
            .await?;
        let status = res.status();
        let v: Value = res.json().await?;
        if !status.is_success() {
            bail!("Anthropic returned {status}: {}", v["error"]["message"].as_str().unwrap_or_default());
        }
        let text: String = v["content"]
            .as_array()
            .context("no content")?
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect();
        Ok(text)
    }

    async fn models(&self) -> Result<Vec<String>> {
        let v: Value = self
            .http
            .get(self.url("models"))
            .header("x-api-key", &self.settings.api_key)
            .header("anthropic-version", API_VERSION)
            .send()
            .await?
            .json()
            .await?;
        Ok(v["data"]
            .as_array()
            .map(|a| a.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect())
            .unwrap_or_default())
    }
}
