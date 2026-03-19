use crate::model::cell_value::CellValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResultSet {
    pub query: String,
    pub execution_time_ms: u128,
    pub result_type: QueryResultType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QueryResultType {
    Select {
        columns: Vec<ColumnInfo>,
        rows: Vec<Row>,
        total_rows: usize,
    },
    Insert {
        rows_affected: u64,
    },
    Update {
        rows_affected: u64,
    },
    Delete {
        rows_affected: u64,
    },
    Ddl {
        command: String,
        success: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub is_nullable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Row {
    pub values: Vec<CellValue>,
    #[serde(skip)]
    pub is_modified: bool,
    #[serde(skip)]
    pub is_deleted: bool,
    #[serde(skip)]
    pub is_new: bool,
}

impl Row {
    pub fn new(values: Vec<CellValue>) -> Self {
        Self {
            values,
            is_modified: false,
            is_deleted: false,
            is_new: false,
        }
    }

    pub fn with_new(values: Vec<CellValue>) -> Self {
        Self {
            values,
            is_modified: true,
            is_deleted: false,
            is_new: true,
        }
    }

    pub fn get_value(&self, index: usize) -> Option<&CellValue> {
        self.values.get(index)
    }

    pub fn set_value(&mut self, index: usize, value: CellValue) {
        if let Some(v) = self.values.get_mut(index) {
            *v = value;
            if !self.is_new {
                self.is_modified = true;
            }
        }
    }
}

impl QueryResultSet {
    pub fn empty() -> Self {
        Self {
            query: String::new(),
            execution_time_ms: 0,
            result_type: QueryResultType::Select {
                columns: Vec::new(),
                rows: Vec::new(),
                total_rows: 0,
            },
        }
    }

    pub fn is_select(&self) -> bool {
        matches!(self.result_type, QueryResultType::Select { .. })
    }

    pub fn rows_affected(&self) -> Option<u64> {
        match &self.result_type {
            QueryResultType::Insert { rows_affected } => Some(*rows_affected),
            QueryResultType::Update { rows_affected } => Some(*rows_affected),
            QueryResultType::Delete { rows_affected } => Some(*rows_affected),
            _ => None,
        }
    }
}
