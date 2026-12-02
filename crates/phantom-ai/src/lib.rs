//! AI providers behind one trait.
//!
//! * [`openai::OpenAiCompatible`] speaks `/v1/chat/completions` and `/v1/models`,
//!   which covers local servers (Ollama, LM Studio, llama.cpp, vLLM) as well as
//!   OpenAI and OpenRouter.
//! * [`anthropic::Anthropic`] speaks the Anthropic Messages API.

pub mod anthropic;
pub mod openai;
pub mod voice;

use anyhow::Result;
use async_trait::async_trait;
use phantom_core::{AiSettings, ProviderKind};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

impl Message {
    pub fn system(c: impl Into<String>) -> Self { Self { role: Role::System, content: c.into() } }
    pub fn user(c: impl Into<String>) -> Self { Self { role: Role::User, content: c.into() } }
    pub fn assistant(c: impl Into<String>) -> Self { Self { role: Role::Assistant, content: c.into() } }
}

#[async_trait]
pub trait Provider: Send + Sync {
    /// One chat completion; returns the assistant's text.
    async fn chat(&self, messages: &[Message]) -> Result<String>;
    /// Model ids the server offers (for the settings dropdown).
    async fn models(&self) -> Result<Vec<String>>;
}

/// Build the provider the settings describe.
pub fn from_settings(s: &AiSettings) -> Box<dyn Provider> {
    match s.provider {
        ProviderKind::Anthropic => Box::new(anthropic::Anthropic::new(s.clone())),
        ProviderKind::Local | ProviderKind::OpenAi | ProviderKind::OpenRouter => {
            Box::new(openai::OpenAiCompatible::new(s.clone()))
        }
    }
}

/// Strip `<think>…</think>` blocks that reasoning models (Qwen3, DeepSeek-R1)
/// put before their answer.
pub fn strip_thinking(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</think>") {
            Some(end) => rest = &rest[start + end + "</think>".len()..],
            None => { rest = ""; break; }
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn strips_think() {
        assert_eq!(super::strip_thinking("<think>hmm\nok</think>\n\nAnswer"), "Answer");
        assert_eq!(super::strip_thinking("plain"), "plain");
    }
}
