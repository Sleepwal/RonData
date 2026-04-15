use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use crate::core::{DbCommand, DbResult};
use crate::model::connection_config::ConnectionConfig;
use crate::model::query_result::QueryResultSet;
use crate::model::schema::SchemaTree;
use crate::ui::screens::browser_screen::{BrowserScreen, BrowserScreenAction};
use crate::ui::screens::connect_screen::{ConnectScreen, ConnectScreenAction};

pub struct PgBrowserApp {
    current_screen: Screen,
    command_tx: Sender<DbCommand>,
    result_rx: Receiver<DbResult>,
    connect_screen: ConnectScreen,
    browser_screen: Option<BrowserScreen>,
    schema_tree: SchemaTree,
    query_result: Option<QueryResultSet>,
    current_connection: Option<ConnectionConfig>,
    pending_operations: Vec<String>,
    last_query_execution_time_ms: u128,
    last_query_rows_affected: usize,
}

#[derive(Debug, Clone, PartialEq)]
enum Screen {
    Connect,
    Browser,
}

impl PgBrowserApp {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        command_tx: Sender<DbCommand>,
        result_rx: Receiver<DbResult>,
    ) -> Self {
        Self {
            current_screen: Screen::Connect,
            command_tx,
            result_rx,
            connect_screen: ConnectScreen::new(),
            browser_screen: None,
            schema_tree: SchemaTree::default(),
            query_result: None,
            current_connection: None,
            pending_operations: Vec::new(),
            last_query_execution_time_ms: 0,
            last_query_rows_affected: 0,
        }
    }

    fn process_db_results(&mut self) {
        while let Ok(result) = self.result_rx.try_recv() {
            self.handle_db_result(result);
        }
    }

    fn handle_db_result(&mut self, result: DbResult) {
        match result {
            DbResult::Connected => {
                self.connect_screen
                    .set_status("Connected successfully".to_string(), false);
                self.current_screen = Screen::Browser;
                if self.browser_screen.is_none() {
                    self.browser_screen = Some(BrowserScreen::new());
                }
                self.pending_operations.retain(|op| op != "connect");
                self.send_command(DbCommand::FetchSchema);
                self.send_command(DbCommand::LoadQueryHistory);
            }
            DbResult::Disconnected => {
                self.current_screen = Screen::Connect;
                self.browser_screen = None;
                self.schema_tree = SchemaTree::default();
                self.query_result = None;
                self.current_connection = None;
                self.pending_operations.clear();
            }
            DbResult::ConnectionTested(success, message) => {
                self.connect_screen.set_status(
                    if success {
                        format!("✓ Connection successful: {}", message)
                    } else {
                        format!("✗ Connection failed: {}", message)
                    },
                    !success,
                );
                self.pending_operations.retain(|op| op != "test");
            }
            DbResult::SchemaLoaded(tree) => {
                self.schema_tree = tree;
                if let Some(ref mut browser) = self.browser_screen {
                    browser
                        .set_status(format!("Loaded {} schemas", self.schema_tree.schemas.len()));
                }
                self.pending_operations.retain(|op| op != "schema");
            }
            DbResult::QueryResults(results) => {
                self.last_query_execution_time_ms = results.execution_time_ms;
                let row_count = match &results.result_type {
                    crate::model::query_result::QueryResultType::Select { total_rows, .. } => {
                        *total_rows
                    }
                    crate::model::query_result::QueryResultType::Insert { rows_affected } => {
                        *rows_affected as usize
                    }
                    crate::model::query_result::QueryResultType::Update { rows_affected } => {
                        *rows_affected as usize
                    }
                    crate::model::query_result::QueryResultType::Delete { rows_affected } => {
                        *rows_affected as usize
                    }
                    _ => 0,
                };
                self.last_query_rows_affected = row_count;
                self.query_result = Some(results);
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_status(format!("Query executed. {} rows affected", row_count));
                    browser.set_executing(false);
                }
                self.pending_operations.retain(|op| op != "query");

                if let Some(ref config) = self.current_connection {
                    let query = self.query_result.as_ref().map(|r| r.query.clone()).unwrap_or_default();
                    if !query.is_empty() {
                        self.send_command(DbCommand::SaveQueryHistory {
                            query,
                            execution_time_ms: self.last_query_execution_time_ms,
                            rows_affected: self.last_query_rows_affected,
                            connection_name: config.display_name(),
                        });
                    }
                }
            }
            DbResult::RowUpdated { rows_affected } => {
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_status(format!("Updated {} row(s)", rows_affected));
                }
            }
            DbResult::RowInserted { rows_affected } => {
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_status(format!("Inserted {} row(s)", rows_affected));
                }
            }
            DbResult::RowDeleted { rows_affected } => {
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_status(format!("Deleted {} row(s)", rows_affected));
                }
            }
            DbResult::DatabasesListed(dbs) => {
                self.connect_screen.set_databases(dbs);
                self.connect_screen
                    .set_status("Database list loaded".to_string(), false);
                self.pending_operations.retain(|op| op != "list_dbs");
            }
            DbResult::QueryHistoryLoaded(history) => {
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_query_history(history);
                }
                self.pending_operations.retain(|op| op != "load_history");
            }
            DbResult::QueryHistorySaved(history) => {
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_query_history(history);
                }
                self.pending_operations.retain(|op| op != "save_history");
            }
            DbResult::ImportCompleted { rows_imported } => {
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_import_result(rows_imported);
                }
                self.pending_operations.retain(|op| op != "import");
            }
            DbResult::ExplainResult { raw_output, is_analyze } => {
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_explain_result(raw_output, is_analyze);
                }
                self.pending_operations.retain(|op| op != "explain");
            }
            DbResult::Error(error) => {
                self.connect_screen
                    .set_status(format!("Error: {}", error), true);
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_status(format!("Error: {}", error));
                    browser.set_executing(false);
                }
                self.pending_operations.clear();
            }
        }
    }

    fn send_command(&mut self, command: DbCommand) {
        if let Err(e) = self.command_tx.send(command) {
            eprintln!("Failed to send command: {}", e);
        }
    }

    fn handle_connect_action(&mut self, action: ConnectScreenAction) {
        match action {
            ConnectScreenAction::Connect(config) => {
                self.current_connection = Some(config.clone());
                self.pending_operations.push("connect".to_string());
                self.connect_screen
                    .set_status("Connecting...".to_string(), false);
                self.send_command(DbCommand::Connect(config));
            }
            ConnectScreenAction::TestConnection(config) => {
                self.pending_operations.push("test".to_string());
                self.connect_screen
                    .set_status("Testing connection...".to_string(), false);
                self.send_command(DbCommand::TestConnection(config));
            }
            ConnectScreenAction::ListDatabases(config) => {
                self.pending_operations.push("list_dbs".to_string());
                self.connect_screen
                    .set_status("Fetching database list...".to_string(), false);
                self.connect_screen.set_db_fetch_pending(true);
                self.send_command(DbCommand::ListDatabases(config));
            }
        }
    }

    fn handle_browser_action(&mut self, action: BrowserScreenAction) {
        match action {
            BrowserScreenAction::ExecuteQuery(query) => {
                self.pending_operations.push("query".to_string());
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_executing(true);
                }
                self.send_command(DbCommand::ExecuteQuery(query));
            }
            BrowserScreenAction::Disconnect => {
                self.send_command(DbCommand::Disconnect);
            }
            BrowserScreenAction::RefreshSchema => {
                self.pending_operations.push("schema".to_string());
                self.send_command(DbCommand::FetchSchema);
            }
            BrowserScreenAction::SaveQueryHistory {
                query,
                execution_time_ms,
                rows_affected,
            } => {
                let connection_name = self
                    .current_connection
                    .as_ref()
                    .map(|c| c.display_name())
                    .unwrap_or_default();
                self.send_command(DbCommand::SaveQueryHistory {
                    query,
                    execution_time_ms,
                    rows_affected,
                    connection_name,
                });
            }
            BrowserScreenAction::LoadQueryHistory => {
                self.pending_operations.push("load_history".to_string());
                self.send_command(DbCommand::LoadQueryHistory);
            }
            BrowserScreenAction::DeleteQueryHistoryEntry(id) => {
                self.send_command(DbCommand::DeleteQueryHistoryEntry(id));
            }
            BrowserScreenAction::ToggleQueryHistoryFavorite(id) => {
                self.send_command(DbCommand::ToggleQueryHistoryFavorite(id));
            }
            BrowserScreenAction::ClearQueryHistory => {
                self.send_command(DbCommand::ClearQueryHistory);
            }
            BrowserScreenAction::ExecuteImport { statements } => {
                self.send_command(DbCommand::ExecuteImport { statements });
            }
            BrowserScreenAction::ExplainQuery(query) => {
                self.pending_operations.push("explain".to_string());
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_executing(true);
                }
                self.send_command(DbCommand::ExplainQuery(query));
            }
            BrowserScreenAction::ExplainAnalyzeQuery(query) => {
                self.pending_operations.push("explain".to_string());
                if let Some(ref mut browser) = self.browser_screen {
                    browser.set_executing(true);
                }
                self.send_command(DbCommand::ExplainAnalyzeQuery(query));
            }
        }
    }
}

impl eframe::App for PgBrowserApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_db_results();

        match self.current_screen {
            Screen::Connect => {
                if let Some(action) = self.connect_screen.show(ctx) {
                    self.handle_connect_action(action);
                }
            }
            Screen::Browser => {
                if let Some(ref mut browser) = self.browser_screen {
                    let config_name = self
                        .current_connection
                        .as_ref()
                        .map(|c| c.display_name())
                        .unwrap_or_else(|| "Unknown".to_string());
                    if let Some(action) =
                        browser.show(ctx, &self.schema_tree, &mut self.query_result, &config_name)
                    {
                        self.handle_browser_action(action);
                    }
                }
            }
        }

        if !self.pending_operations.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}
