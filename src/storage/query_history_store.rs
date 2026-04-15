use crate::core::{DbError, Result};
use crate::model::query_history::{QueryHistory, QueryHistoryEntry};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
struct HistoryFile {
    entries: Vec<QueryHistoryEntry>,
    max_entries: usize,
}

pub struct QueryHistoryStore {
    config_dir: PathBuf,
}

impl QueryHistoryStore {
    pub fn new() -> Result<Self> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| DbError::IoError("Could not find config directory".to_string()))?
            .join("pg_browser");

        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)?;
        }

        Ok(Self { config_dir })
    }

    pub fn load_history(&self) -> Result<QueryHistory> {
        let file_path = self.config_dir.join("query_history.toml");

        if !file_path.exists() {
            return Ok(QueryHistory::new(500));
        }

        let content = fs::read_to_string(&file_path)?;
        let file: HistoryFile =
            toml::from_str(&content).map_err(|e| DbError::IoError(e.to_string()))?;

        Ok(QueryHistory {
            entries: file.entries,
            max_entries: file.max_entries,
        })
    }

    pub fn save_history(&self, history: &QueryHistory) -> Result<()> {
        let file_path = self.config_dir.join("query_history.toml");

        let file = HistoryFile {
            entries: history.entries.clone(),
            max_entries: history.max_entries,
        };

        let content = toml::to_string_pretty(&file).map_err(|e| DbError::IoError(e.to_string()))?;
        fs::write(&file_path, content)?;
        Ok(())
    }

    pub fn add_entry(&self, entry: QueryHistoryEntry) -> Result<QueryHistory> {
        let mut history = self.load_history()?;
        history.add(entry);
        self.save_history(&history)?;
        Ok(history)
    }

    pub fn remove_entry(&self, id: &uuid::Uuid) -> Result<QueryHistory> {
        let mut history = self.load_history()?;
        history.remove(id);
        self.save_history(&history)?;
        Ok(history)
    }

    pub fn toggle_favorite(&self, id: &uuid::Uuid) -> Result<QueryHistory> {
        let mut history = self.load_history()?;
        history.toggle_favorite(id);
        self.save_history(&history)?;
        Ok(history)
    }

    pub fn clear_non_favorites(&self) -> Result<QueryHistory> {
        let mut history = self.load_history()?;
        history.clear_non_favorites();
        self.save_history(&history)?;
        Ok(history)
    }
}

impl Default for QueryHistoryStore {
    fn default() -> Self {
        Self::new().expect("Failed to create QueryHistoryStore")
    }
}
