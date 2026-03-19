use crate::core::{DbError, Result};
use crate::model::connection_config::ConnectionConfig;
use tokio_postgres::{Client, Config, NoTls};

pub struct ConnectionManager {
    client: Option<Client>,
    config: Option<ConnectionConfig>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            client: None,
            config: None,
        }
    }

    pub async fn connect(&mut self, config: &ConnectionConfig) -> Result<()> {
        tracing::info!(
            "Connecting to {}@{}:{}/{}",
            config.username,
            config.host,
            config.port,
            config.database
        );

        let mut pg_config = Config::new();
        pg_config
            .host(&config.host)
            .port(config.port)
            .dbname(&config.database)
            .user(&config.username);

        if let Some(ref password) = config.password {
            if password.is_empty() {
                tracing::warn!("Password is empty");
            }
            pg_config.password(password);
        } else {
            tracing::warn!("No password provided");
        }

        let (client, connection) = pg_config.connect(NoTls).await.map_err(|e| {
            let error_msg = match e.code() {
                Some(code) => format!("PostgreSQL error {}: {}", code.code(), e),
                None => format!("Connection failed: {} (check host/port/network)", e),
            };
            DbError::ConnectionError(error_msg)
        })?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("Connection error: {}", e);
            }
        });

        self.client = Some(client);
        self.config = Some(config.clone());
        Ok(())
    }

    pub async fn disconnect(&mut self) -> Result<()> {
        if let Some(_client) = self.client.take() {
            // tokio-postgres client doesn't have explicit disconnect,
            // it's handled when the client is dropped
        }
        self.config = None;
        Ok(())
    }

    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }

    pub fn client(&self) -> Option<&Client> {
        self.client.as_ref()
    }

    pub fn config(&self) -> Option<&ConnectionConfig> {
        self.config.as_ref()
    }

    pub async fn test_connection(config: &ConnectionConfig) -> Result<(bool, String)> {
        let mut pg_config = Config::new();
        pg_config
            .host(&config.host)
            .port(config.port)
            .dbname(&config.database)
            .user(&config.username);

        if let Some(ref password) = config.password {
            pg_config.password(password);
        }

        let (client, connection) = pg_config.connect(NoTls).await.map_err(|e| {
            let error_msg = match e.code() {
                Some(code) => format!("PostgreSQL error {}: {}", code.code(), e),
                None => format!("Connection failed: {} (check host/port/network)", e),
            };
            DbError::ConnectionError(error_msg)
        })?;

        let connection_handle = tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("Connection error: {}", e);
            }
        });

        let version: String = client
            .query_one("SELECT version()", &[])
            .await
            .map(|row| row.get(0))
            .map_err(|e| DbError::ConnectionError(format!("Query failed: {}", e)))?;

        drop(client);
        connection_handle.abort();

        Ok((true, version))
    }

    pub async fn list_databases(config: &ConnectionConfig) -> Result<Vec<String>> {
        let mut pg_config = Config::new();
        pg_config
            .host(&config.host)
            .port(config.port)
            .dbname("postgres")
            .user(&config.username);

        if let Some(ref password) = config.password {
            pg_config.password(password);
        }

        let (client, connection) = pg_config.connect(NoTls).await.map_err(|e| {
            let error_msg = match e.code() {
                Some(code) => format!("PostgreSQL error {}: {}", code.code(), e),
                None => format!("Connection failed: {} (check host/port/network)", e),
            };
            DbError::ConnectionError(error_msg)
        })?;

        let connection_handle = tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("Connection error: {}", e);
            }
        });

        let rows = client
            .query(
                "SELECT datname FROM pg_catalog.pg_database \
                 WHERE datistemplate = false ORDER BY datname",
                &[],
            )
            .await
            .map_err(|e| DbError::ConnectionError(format!("Query failed: {}", e)))?;

        let databases: Vec<String> = rows.iter().map(|row| row.get(0)).collect();

        drop(client);
        connection_handle.abort();

        Ok(databases)
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}
