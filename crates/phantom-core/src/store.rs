use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::Db;

/// JSON-file store. Writes go to a temp file and are renamed into place,
/// so a crash mid-save never corrupts the database.
pub struct Store {
    path: PathBuf,
    pub db: Db,
}

impl Store {
    /// Default location: `%APPDATA%\Phantom\phantom.json` (platform equivalent elsewhere).
    pub fn default_dir() -> PathBuf {
        directories::ProjectDirs::from("", "", "Phantom")
            .map(|d| d.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    }

    pub fn open_default() -> Result<Self> {
        Self::open(Self::default_dir().join("phantom.json"))
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let db = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .with_context(|| format!("parsing {}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Db::default(),
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        Ok(Self { path, db })
    }

    pub fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&self.db)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    pub fn media_dir(&self) -> PathBuf {
        self.path.parent().unwrap_or(Path::new(".")).join("media")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reel;

    #[test]
    fn roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("db.json");
        let mut s = Store::open(&p).unwrap();
        s.db.reels.push(Reel::new("t", "slides"));
        s.save().unwrap();
        assert_eq!(Store::open(&p).unwrap().db.reels.len(), 1);
    }
}
