use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConnectionConfig {
    pub id: Uuid,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    #[serde(skip_serializing)]
    pub password: Option<String>, // Runtime plaintext, not saved to file
    #[serde(default)]
    pub encrypted_password: Option<String>, // Encrypted password for storage
    #[serde(default)]
    pub save_password: bool, // Whether to save the password
    pub use_ssl: bool,
}

impl ConnectionConfig {
    pub fn new(name: String, host: String, port: u16, database: String, username: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            host,
            port,
            database,
            username,
            password: None,
            encrypted_password: None,
            save_password: false,
            use_ssl: false,
        }
    }

    pub fn connection_string(&self) -> String {
        format!(
            "host={} port={} dbname={} user={}",
            self.host, self.port, self.database, self.username
        )
    }

    pub fn display_name(&self) -> String {
        if self.name.is_empty() {
            format!("{}@{}/{})", self.username, self.host, self.database)
        } else {
            self.name.clone()
        }
    }
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::new(),
            host: "localhost".to_string(),
            port: 5432,
            database: "postgres".to_string(),
            username: "postgres".to_string(),
            password: None,
            encrypted_password: None,
            save_password: false,
            use_ssl: false,
        }
    }
}
