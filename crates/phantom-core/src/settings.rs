use serde::{Deserialize, Serialize};

/// Which kind of AI backend to talk to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    /// Local OpenAI-compatible server (Ollama, LM Studio, llama.cpp, vLLM).
    #[default]
    Local,
    Anthropic,
    OpenAi,
    OpenRouter,
}

impl ProviderKind {
    pub const ALL: [ProviderKind; 4] = [Self::Local, Self::Anthropic, Self::OpenAi, Self::OpenRouter];

    pub fn label(self) -> &'static str {
        match self {
            Self::Local => "Local (Ollama / LM Studio / llama.cpp)",
            Self::Anthropic => "Anthropic",
            Self::OpenAi => "OpenAI",
            Self::OpenRouter => "OpenRouter",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            Self::Local => "http://localhost:11434/v1",
            Self::Anthropic => "https://api.anthropic.com",
            Self::OpenAi => "https://api.openai.com/v1",
            Self::OpenRouter => "https://openrouter.ai/api/v1",
        }
    }

    pub fn needs_key(self) -> bool {
        self != Self::Local
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiSettings {
    pub provider: ProviderKind,
    pub base_url: String,
    /// Free-form so any local model tag works (e.g. `qwen3:32b`).
    pub model: String,
    /// Stored in the OS keychain in a later milestone; plain here for now.
    #[serde(default)]
    pub api_key: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: ProviderKind::Local,
            base_url: ProviderKind::Local.default_base_url().into(),
            model: "qwen3:8b".into(),
            api_key: String::new(),
            temperature: 0.7,
            max_tokens: 4096,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub ai: AiSettings,
    pub fps: u32,
    pub ffmpeg_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self { ai: AiSettings::default(), fps: 30, ffmpeg_path: "ffmpeg".into() }
    }
}
