use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::NativeOptions;

use crate::app::PgBrowserApp;
use crate::core::{DbCommand, DbResult};

mod app;
mod core;
mod db;
mod model;
mod storage;
mod ui;

fn main() -> eframe::Result {
    let rt = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime");
    let _enter = rt.enter();

    let (command_tx, command_rx): (Sender<DbCommand>, Receiver<DbCommand>) = channel();
    let (result_tx, result_rx): (Sender<DbResult>, Receiver<DbResult>) = channel();

    std::thread::spawn(move || {
        rt.block_on(run_db_worker(command_rx, result_tx));
    });

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "PostgreSQL Database Browser",
        options,
        Box::new(|cc| Ok(Box::new(PgBrowserApp::new(cc, command_tx, result_rx)))),
    )
}

async fn run_db_worker(command_rx: Receiver<DbCommand>, result_tx: Sender<DbResult>) {
    use crate::db::connection::ConnectionManager;

    let mut connection_manager = ConnectionManager::new();

    while let Ok(command) = command_rx.recv() {
        let result = handle_command(&mut connection_manager, command).await;
        if result_tx.send(result).is_err() {
            break;
        }
    }
}

async fn handle_command(
    connection_manager: &mut crate::db::connection::ConnectionManager,
    command: DbCommand,
) -> DbResult {
    use crate::core::DbResult;
    use crate::db::client::DbClient;
    use crate::db::schema::SchemaQueries;
    use crate::model::query_history::QueryHistoryEntry;
    use crate::storage::QueryHistoryStore;

    match command {
        DbCommand::Connect(config) => match connection_manager.connect(&config).await {
            Ok(_) => DbResult::Connected,
            Err(e) => DbResult::Error(e.to_string()),
        },
        DbCommand::Disconnect => match connection_manager.disconnect().await {
            Ok(_) => DbResult::Disconnected,
            Err(e) => DbResult::Error(e.to_string()),
        },
        DbCommand::TestConnection(config) => {
            match crate::db::connection::ConnectionManager::test_connection(&config).await {
                Ok((success, message)) => DbResult::ConnectionTested(success, message),
                Err(e) => DbResult::ConnectionTested(false, e.to_string()),
            }
        }
        DbCommand::FetchSchema => {
            if let Some(client) = connection_manager.client() {
                match SchemaQueries::fetch_all(client).await {
                    Ok(tree) => DbResult::SchemaLoaded(tree),
                    Err(e) => DbResult::Error(e.to_string()),
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
        DbCommand::ExecuteQuery(query) => {
            if let Some(client) = connection_manager.client() {
                let mut db_client = DbClient::new(client);
                match db_client.execute_query(&query).await {
                    Ok(result) => DbResult::QueryResults(result),
                    Err(e) => DbResult::Error(e.to_string()),
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
        DbCommand::UpdateRow { table, pk, updates } => {
            if let Some(client) = connection_manager.client() {
                let mut db_client = DbClient::new(client);
                match db_client.update_row(&table, &pk, &updates).await {
                    Ok(rows_affected) => DbResult::RowUpdated { rows_affected },
                    Err(e) => DbResult::Error(e.to_string()),
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
        DbCommand::InsertRow { table, values } => {
            if let Some(client) = connection_manager.client() {
                let mut db_client = DbClient::new(client);
                match db_client.insert_row(&table, &values).await {
                    Ok(rows_affected) => DbResult::RowInserted { rows_affected },
                    Err(e) => DbResult::Error(e.to_string()),
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
        DbCommand::ListDatabases(config) => {
            match crate::db::connection::ConnectionManager::list_databases(&config).await {
                Ok(dbs) => DbResult::DatabasesListed(dbs),
                Err(e) => DbResult::Error(e.to_string()),
            }
        }
        DbCommand::DeleteRow { table, pk } => {
            if let Some(client) = connection_manager.client() {
                let mut db_client = DbClient::new(client);
                match db_client.delete_row(&table, &pk).await {
                    Ok(rows_affected) => DbResult::RowDeleted { rows_affected },
                    Err(e) => DbResult::Error(e.to_string()),
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
        DbCommand::SaveQueryHistory {
            query,
            execution_time_ms,
            rows_affected,
            connection_name,
        } => {
            let store = match QueryHistoryStore::new() {
                Ok(s) => s,
                Err(e) => return DbResult::Error(e.to_string()),
            };
            let entry = QueryHistoryEntry::new(query, execution_time_ms, rows_affected, connection_name);
            match store.add_entry(entry) {
                Ok(history) => DbResult::QueryHistorySaved(history),
                Err(e) => DbResult::Error(e.to_string()),
            }
        }
        DbCommand::LoadQueryHistory => {
            let store = match QueryHistoryStore::new() {
                Ok(s) => s,
                Err(e) => return DbResult::Error(e.to_string()),
            };
            match store.load_history() {
                Ok(history) => DbResult::QueryHistoryLoaded(history),
                Err(e) => DbResult::Error(e.to_string()),
            }
        }
        DbCommand::DeleteQueryHistoryEntry(id) => {
            let store = match QueryHistoryStore::new() {
                Ok(s) => s,
                Err(e) => return DbResult::Error(e.to_string()),
            };
            match store.remove_entry(&id) {
                Ok(history) => DbResult::QueryHistorySaved(history),
                Err(e) => DbResult::Error(e.to_string()),
            }
        }
        DbCommand::ToggleQueryHistoryFavorite(id) => {
            let store = match QueryHistoryStore::new() {
                Ok(s) => s,
                Err(e) => return DbResult::Error(e.to_string()),
            };
            match store.toggle_favorite(&id) {
                Ok(history) => DbResult::QueryHistorySaved(history),
                Err(e) => DbResult::Error(e.to_string()),
            }
        }
        DbCommand::ClearQueryHistory => {
            let store = match QueryHistoryStore::new() {
                Ok(s) => s,
                Err(e) => return DbResult::Error(e.to_string()),
            };
            match store.clear_non_favorites() {
                Ok(history) => DbResult::QueryHistorySaved(history),
                Err(e) => DbResult::Error(e.to_string()),
            }
        }
        DbCommand::ExecuteImport { statements } => {
            if let Some(client) = connection_manager.client() {
                let mut total_imported = 0usize;
                for stmt in &statements {
                    if stmt.trim().eq_ignore_ascii_case("BEGIN")
                        || stmt.trim().eq_ignore_ascii_case("COMMIT")
                    {
                        if let Err(e) = client.execute(stmt, &[]).await {
                            return DbResult::Error(format!("Import transaction error: {}", e));
                        }
                        continue;
                    }
                    match client.execute(stmt, &[]).await {
                        Ok(rows) => total_imported += rows as usize,
                        Err(e) => return DbResult::Error(format!("Import error at statement: {}", e)),
                    }
                }
                DbResult::ImportCompleted {
                    rows_imported: total_imported,
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
        DbCommand::ExplainQuery(query) => {
            if let Some(client) = connection_manager.client() {
                let explain_query = format!("EXPLAIN (FORMAT TEXT) {}", query);
                match client.query(&explain_query, &[]).await {
                    Ok(rows) => {
                        let output: String = rows
                            .iter()
                            .filter_map(|row| row.get::<_, Option<String>>(0))
                            .collect::<Vec<_>>()
                            .join("\n");
                        DbResult::ExplainResult {
                            raw_output: output,
                            is_analyze: false,
                        }
                    }
                    Err(e) => DbResult::Error(format!("Explain error: {}", e)),
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
        DbCommand::ExplainAnalyzeQuery(query) => {
            if let Some(client) = connection_manager.client() {
                let explain_query = format!("EXPLAIN (ANALYZE, FORMAT TEXT) {}", query);
                match client.query(&explain_query, &[]).await {
                    Ok(rows) => {
                        let output: String = rows
                            .iter()
                            .filter_map(|row| row.get::<_, Option<String>>(0))
                            .collect::<Vec<_>>()
                            .join("\n");
                        DbResult::ExplainResult {
                            raw_output: output,
                            is_analyze: true,
                        }
                    }
                    Err(e) => DbResult::Error(format!("Explain Analyze error: {}", e)),
                }
            } else {
                DbResult::Error("Not connected".to_string())
            }
        }
    }
}
