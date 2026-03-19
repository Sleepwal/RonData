use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CellValue {
    Null,
    Bool(bool),
    Int(i32),
    BigInt(i64),
    Float(f64),
    Text(String),
    Timestamp(DateTime<Local>),
    Date(chrono::NaiveDate),
    Time(chrono::NaiveTime),
    Json(String),
    Bytes(Vec<u8>),
}

impl CellValue {
    pub fn to_sql_string(&self) -> String {
        match self {
            CellValue::Null => "NULL".to_string(),
            CellValue::Bool(b) => b.to_string(),
            CellValue::Int(i) => i.to_string(),
            CellValue::BigInt(i) => i.to_string(),
            CellValue::Float(f) => f.to_string(),
            CellValue::Text(s) => format!("'{}'", s.replace('\'', "''")),
            CellValue::Timestamp(dt) => format!("'{}'", dt.format("%Y-%m-%d %H:%M:%S")),
            CellValue::Date(d) => format!("'{}'", d.format("%Y-%m-%d")),
            CellValue::Time(t) => format!("'{}'", t.format("%H:%M:%S")),
            CellValue::Json(s) => format!("'{}'", s.replace('\'', "''")),
            CellValue::Bytes(_) => "'<binary>'".to_string(),
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, CellValue::Null)
    }

    pub fn data_type(&self) -> &'static str {
        match self {
            CellValue::Null => "NULL",
            CellValue::Bool(_) => "boolean",
            CellValue::Int(_) => "integer",
            CellValue::BigInt(_) => "bigint",
            CellValue::Float(_) => "float",
            CellValue::Text(_) => "text",
            CellValue::Timestamp(_) => "timestamp",
            CellValue::Date(_) => "date",
            CellValue::Time(_) => "time",
            CellValue::Json(_) => "json",
            CellValue::Bytes(_) => "bytea",
        }
    }
}

impl fmt::Display for CellValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CellValue::Null => write!(f, "NULL"),
            CellValue::Bool(b) => write!(f, "{}", b),
            CellValue::Int(i) => write!(f, "{}", i),
            CellValue::BigInt(i) => write!(f, "{}", i),
            CellValue::Float(fl) => write!(f, "{}", fl),
            CellValue::Text(s) => write!(f, "{}", s),
            CellValue::Timestamp(dt) => write!(f, "{}", dt.format("%Y-%m-%d %H:%M:%S")),
            CellValue::Date(d) => write!(f, "{}", d.format("%Y-%m-%d")),
            CellValue::Time(t) => write!(f, "{}", t.format("%H:%M:%S")),
            CellValue::Json(s) => write!(f, "{}", s),
            CellValue::Bytes(b) => write!(f, "<{} bytes>", b.len()),
        }
    }
}

impl Default for CellValue {
    fn default() -> Self {
        CellValue::Null
    }
}
