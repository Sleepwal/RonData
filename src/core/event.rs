use crate::model::cell_value::CellValue;
use crate::model::connection_config::ConnectionConfig;
use crate::model::query_history::QueryHistory;
use crate::model::query_result::QueryResultSet;
use crate::model::schema::SchemaTree;

#[derive(Debug, Clone)]
pub enum DbCommand {
    Connect(ConnectionConfig),
    Disconnect,
    TestConnection(ConnectionConfig),
    FetchSchema,
    ExecuteQuery(String),
    UpdateRow {
        table: String,
        pk: Vec<(String, CellValue)>,
        updates: Vec<(String, CellValue)>,
    },
    InsertRow {
        table: String,
        values: Vec<(String, CellValue)>,
    },
    DeleteRow {
        table: String,
        pk: Vec<(String, CellValue)>,
    },
    ListDatabases(ConnectionConfig),
    SaveQueryHistory {
        query: String,
        execution_time_ms: u128,
        rows_affected: usize,
        connection_name: String,
    },
    LoadQueryHistory,
    DeleteQueryHistoryEntry(uuid::Uuid),
    ToggleQueryHistoryFavorite(uuid::Uuid),
    ClearQueryHistory,
    ExecuteImport {
        statements: Vec<String>,
    },
    ExplainQuery(String),
    ExplainAnalyzeQuery(String),
}

#[derive(Debug, Clone)]
pub enum DbResult {
    Connected,
    Disconnected,
    ConnectionTested(bool, String),
    SchemaLoaded(SchemaTree),
    QueryResults(QueryResultSet),
    RowUpdated { rows_affected: u64 },
    RowInserted { rows_affected: u64 },
    RowDeleted { rows_affected: u64 },
    DatabasesListed(Vec<String>),
    QueryHistoryLoaded(QueryHistory),
    QueryHistorySaved(QueryHistory),
    ImportCompleted { rows_imported: usize },
    ExplainResult { raw_output: String, is_analyze: bool },
    Error(String),
}
