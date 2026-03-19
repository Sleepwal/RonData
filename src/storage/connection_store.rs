use crate::core::{DbError, Result, decrypt, encrypt, get_or_create_master_key};
use crate::model::connection_config::ConnectionConfig;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tracing::{debug, warn};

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
        let mut file: ConnectionsFile =
            toml::from_str(&content).map_err(|e| DbError::IoError(e.to_string()))?;

        // Try to get master key for decryption (may fail if keyring is not available)
        let master_key = match get_or_create_master_key() {
            Ok(key) => Some(key),
            Err(e) => {
                warn!("Failed to get master key for password decryption: {}", e);
                None
            }
        };

        // Decrypt passwords if we have a master key
        if let Some(key) = master_key {
            for config in &mut file.connections {
                if let Some(encrypted) = &config.encrypted_password {
                    match decrypt(encrypted, &key) {
                        Ok(decrypted) => {
                            config.password = Some(decrypted);
                            debug!("Decrypted password for connection: {}", config.name);
                        }
                        Err(e) => {
                            warn!(
                                "Failed to decrypt password for connection '{}': {}. Password will be empty.",
                                config.name, e
                            );
                            // Clear encrypted password so user can re-enter
                            config.encrypted_password = None;
                            config.password = None;
                        }
                    }
                }
            }
        } else {
            // No master key available, clear encrypted passwords
            for config in &mut file.connections {
                if config.encrypted_password.is_some() {
                    warn!(
                        "Cannot decrypt password for connection '{}': no master key available",
                        config.name
                    );
                    config.password = None;
                }
            }
        }

        Ok(file.connections)
    }

    pub fn save_connections(&self, configs: &[ConnectionConfig]) -> Result<()> {
        let file_path = self.config_dir.join("connections.toml");

        // Clone configs so we can modify them for saving (encrypt passwords)
        let mut configs_to_save: Vec<ConnectionConfig> = configs.to_vec();

        // Try to get master key for encryption
        let master_key = match get_or_create_master_key() {
            Ok(key) => Some(key),
            Err(e) => {
                warn!("Failed to get master key for password encryption: {}", e);
                None
            }
        };

        // Encrypt passwords before saving
        if let Some(key) = master_key {
            for config in &mut configs_to_save {
                if config.save_password {
                    if let Some(password) = &config.password {
                        if !password.is_empty() {
                            match encrypt(password, &key) {
                                Ok(encrypted) => {
                                    config.encrypted_password = Some(encrypted);
                                    debug!("Encrypted password for connection: {}", config.name);
                                }
                                Err(e) => {
                                    warn!(
                                        "Failed to encrypt password for connection '{}': {}. Password will not be saved.",
                                        config.name, e
                                    );
                                    config.encrypted_password = None;
                                }
                            }
                        } else {
                            config.encrypted_password = None;
                        }
                    }
                } else {
                    // Don't save password if save_password is false
                    config.encrypted_password = None;
                }
                // Always clear plaintext password before serialization
                config.password = None;
            }
        } else {
            // No master key available, don't save any passwords
            for config in &mut configs_to_save {
                config.encrypted_password = None;
                config.password = None;
            }
        }

        let file = ConnectionsFile {
            connections: configs_to_save,
        };
        let content = toml::to_string_pretty(&file).map_err(|e| DbError::IoError(e.to_string()))?;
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
