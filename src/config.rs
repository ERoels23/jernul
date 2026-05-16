use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub notes_dir: PathBuf,
    pub editor: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            notes_dir: dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("/tmp"))
                .join("Documents/jernul"),
            editor: "nvim".to_string(),
        }
    }
}

fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("jernul/config.toml")
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = config_path();
        if !path.exists() {
            let config = Config::default();
            config.save()?;
            return Ok(config);
        }
        let content = std::fs::read_to_string(&path)?;
        Ok(toml::from_str(&content)?)
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, toml::to_string(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_notes_dir_ends_with_documents_jernul() {
        let config = Config::default();
        assert!(config.notes_dir.ends_with("Documents/jernul"));
    }

    #[test]
    fn default_editor_is_nvim() {
        assert_eq!(Config::default().editor, "nvim");
    }

    #[test]
    fn config_round_trips_through_toml() {
        let config = Config {
            notes_dir: PathBuf::from("/tmp/test-notes"),
            editor: "vim".to_string(),
        };
        let serialized = toml::to_string(&config).unwrap();
        let back: Config = toml::from_str(&serialized).unwrap();
        assert_eq!(back.notes_dir, PathBuf::from("/tmp/test-notes"));
        assert_eq!(back.editor, "vim");
    }
}
