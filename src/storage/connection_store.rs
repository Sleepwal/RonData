use crate::core::{DbError, Result};
use crate::model::connection_config::ConnectionConfig;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
struct ConnectionsFile {
    connections: Vec<ConnectionConfig>,
}

pub struct ConnectionStore {
    config_dir: PathBuf,
}

impl ConnectionStore {
    pub fn new() -> Result<Self> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| DbError::IoError("Could not find config directory".to_string()))?
            .join("pg_browser");

        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)?;
        }

        Ok(Self { config_dir })
    }

    pub fn load_connections(&self) -> Result<Vec<ConnectionConfig>> {
        let file_path = self.config_dir.join("connections.toml");

        if !file_path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&file_path)?;
        let file: ConnectionsFile =
            toml::from_str(&content).map_err(|e| DbError::IoError(e.to_string()))?;

        Ok(file.connections)
    }

    pub fn save_connections(&self, configs: &[ConnectionConfig]) -> Result<()> {
        let file_path = self.config_dir.join("connections.toml");
        let file = ConnectionsFile {
            connections: configs.to_vec(),
        };
        let content = toml::to_string_pretty(&file)
            .map_err(|e| DbError::IoError(e.to_string()))?;
        fs::write(&file_path, content)?;
        Ok(())
    }

    pub fn save_connection(&self, config: &ConnectionConfig) -> Result<()> {
        let mut configs = self.load_connections()?;

        if let Some(idx) = configs.iter().position(|c| c.id == config.id) {
            configs[idx] = config.clone();
        } else {
            configs.push(config.clone());
        }

        self.save_connections(&configs)
    }

    pub fn delete_connection(&self, id: &uuid::Uuid) -> Result<()> {
        let mut configs = self.load_connections()?;
        configs.retain(|c| &c.id != id);
        self.save_connections(&configs)
    }
}

impl Default for ConnectionStore {
    fn default() -> Self {
        Self::new().expect("Failed to create ConnectionStore")
    }
}
