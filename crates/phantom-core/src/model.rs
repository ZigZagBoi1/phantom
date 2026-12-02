use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Social platforms Phantom can publish to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Instagram,
    Youtube,
    Tiktok,
    X,
    Threads,
}

/// Output frame shape of a rendered reel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Aspect {
    #[default]
    Vertical,
    Square,
    Portrait,
}

impl Aspect {
    pub fn size(self) -> (u32, u32) {
        match self {
            Aspect::Vertical => (1080, 1920),
            Aspect::Square => (1080, 1080),
            Aspect::Portrait => (1080, 1350),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReelStatus {
    #[default]
    Draft,
    Rendering,
    Ready,
    Posted,
    Failed,
}

/// One line of a reel script: the caption/voice line and when it starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptLine {
    pub seconds: f32,
    pub text: String,
    /// Optional different text for the voice to read (`None` = read `text`).
    #[serde(default)]
    pub say: Option<String>,
}

/// Parse a script: pipe rows (`seconds | line | ... | say`) or plain lines.
pub fn parse_script(src: &str) -> Vec<ScriptLine> {
    parse_lines(src)
}

/// One spoken word with its time on the reel's timeline (seconds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub text: String,
    pub start: f32,
    pub end: f32,
    /// Script line this word belongs to.
    pub line: usize,
    /// Marked `*like this*` in the script.
    pub highlight: bool,
}

/// Parse a pipe row or a bare line. Rows without a leading number still count
/// (voiced reels take their timing from the voice, not the script).
pub fn parse_lines(src: &str) -> Vec<ScriptLine> {
    let mut t = 0.0;
    src.lines()
        .filter_map(|row| {
            let row = row.trim();
            if row.is_empty() {
                return None;
            }
            let cols: Vec<&str> = row.split('|').map(str::trim).collect();
            let (seconds, text_col) = match cols.first().and_then(|c| c.parse::<f32>().ok()) {
                Some(s) => (s, 1),
                None => (t, 0),
            };
            let text = cols.get(text_col).copied().unwrap_or_default().to_string();
            if text.is_empty() {
                return None;
            }
            t = seconds + 2.5;
            let say = cols.get(text_col + 4).filter(|s| !s.is_empty()).map(|s| if *s == "-" { String::new() } else { s.to_string() });
            Some(ScriptLine { seconds, text, say })
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reel {
    pub id: Uuid,
    pub title: String,
    pub preset: String,
    pub aspect: Aspect,
    pub script: Vec<ScriptLine>,
    pub status: ReelStatus,
    #[serde(default)]
    pub output: Option<std::path::PathBuf>,
    pub created: DateTime<Utc>,
    #[serde(default)]
    pub posted: Vec<(Platform, DateTime<Utc>)>,
    /// The idea the script was written from.
    #[serde(default)]
    pub idea: String,
    /// Style id from the catalog (e.g. "reddit", "quiz"); empty = plain preset.
    #[serde(default)]
    pub style: String,
    /// The preset's own fields (headline, rows, colours, …), keyed by field key.
    /// Values are JSON strings, numbers or booleans; missing keys use the preset default.
    #[serde(default)]
    pub fields: std::collections::BTreeMap<String, serde_json::Value>,
    /// Result of the automatic post-render audit.
    #[serde(default)]
    pub audit: Option<serde_json::Value>,
}

impl Reel {
    pub fn new(title: impl Into<String>, preset: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            preset: preset.into(),
            aspect: Aspect::default(),
            script: Vec::new(),
            status: ReelStatus::Draft,
            output: None,
            created: Utc::now(),
            posted: Vec::new(),
            idea: String::new(),
            style: String::new(),
            fields: Default::default(),
            audit: None,
        }
    }

    pub fn duration(&self) -> f32 {
        self.script.last().map_or(0.0, |l| l.seconds + 3.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Uuid,
    pub platform: Platform,
    pub handle: String,
    #[serde(default)]
    pub niche: String,
    #[serde(default)]
    pub daily_post_limit: u32,
}

/// Everything Phantom persists.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Db {
    #[serde(default)]
    pub reels: Vec<Reel>,
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub settings: crate::Settings,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rows() {
        let s = parse_script("0 | Hello *world* | | | | \n1.5 | Next | x | | | read this\n\nplain line");
        assert_eq!(s.len(), 3);
        assert_eq!(s[2].text, "plain line");
        assert_eq!(s[0].text, "Hello *world*");
        assert_eq!(s[1].say.as_deref(), Some("read this"));
    }
}
