use crate::core::{DbError, Result};
use crate::model::cell_value::CellValue;
use crate::model::query_result::{ColumnInfo, QueryResultSet, QueryResultType, Row};
use chrono::TimeZone;
use tokio_postgres::Client;
use tokio_postgres::types::Type;

pub struct DbClient<'a> {
    client: &'a Client,
}

impl<'a> DbClient<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn execute_query(&mut self, query: &str) -> Result<QueryResultSet> {
        let start = std::time::Instant::now();

        let trimmed = query.trim().to_uppercase();

        if trimmed.starts_with("SELECT") || trimmed.starts_with("WITH") {
            self.execute_select(query, start.elapsed().as_millis())
                .await
        } else if trimmed.starts_with("INSERT") {
            self.execute_insert(query, start.elapsed().as_millis())
                .await
        } else if trimmed.starts_with("UPDATE") {
            self.execute_update(query, start.elapsed().as_millis())
                .await
        } else if trimmed.starts_with("DELETE") {
            self.execute_delete(query, start.elapsed().as_millis())
                .await
        } else {
            self.execute_ddl(query, start.elapsed().as_millis()).await
        }
    }

    async fn execute_select(&self, query: &str, execution_time_ms: u128) -> Result<QueryResultSet> {
        let stmt = self
            .client
            .prepare(query)
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        let columns: Vec<ColumnInfo> = stmt
            .columns()
            .iter()
            .map(|col| ColumnInfo {
                name: col.name().to_string(),
                data_type: col.type_().to_string(),
                is_nullable: true,
            })
            .collect();

        let rows = self
            .client
            .query(&stmt, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        let total_rows = rows.len();
        let converted_rows: Vec<Row> = rows
            .into_iter()
            .map(|row| {
                let values: Vec<CellValue> = (0..row.len())
                    .map(|i| convert_to_cell_value(&row, i))
                    .collect();
                Row::new(values)
            })
            .collect();

        Ok(QueryResultSet {
            query: query.to_string(),
            execution_time_ms,
            result_type: QueryResultType::Select {
                columns,
                rows: converted_rows,
                total_rows,
            },
        })
    }

    async fn execute_insert(&self, query: &str, execution_time_ms: u128) -> Result<QueryResultSet> {
        let result = self
            .client
            .execute(query, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        Ok(QueryResultSet {
            query: query.to_string(),
            execution_time_ms,
            result_type: QueryResultType::Insert {
                rows_affected: result,
            },
        })
    }

    async fn execute_update(&self, query: &str, execution_time_ms: u128) -> Result<QueryResultSet> {
        let result = self
            .client
            .execute(query, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        Ok(QueryResultSet {
            query: query.to_string(),
            execution_time_ms,
            result_type: QueryResultType::Update {
                rows_affected: result,
            },
        })
    }

    async fn execute_delete(&self, query: &str, execution_time_ms: u128) -> Result<QueryResultSet> {
        let result = self
            .client
            .execute(query, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        Ok(QueryResultSet {
            query: query.to_string(),
            execution_time_ms,
            result_type: QueryResultType::Delete {
                rows_affected: result,
            },
        })
    }

    async fn execute_ddl(&self, query: &str, execution_time_ms: u128) -> Result<QueryResultSet> {
        self.client
            .execute(query, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        Ok(QueryResultSet {
            query: query.to_string(),
            execution_time_ms,
            result_type: QueryResultType::Ddl {
                command: query.to_string(),
                success: true,
            },
        })
    }

    pub async fn update_row(
        &mut self,
        table: &str,
        pk: &[(String, CellValue)],
        updates: &[(String, CellValue)],
    ) -> Result<u64> {
        if updates.is_empty() {
            return Ok(0);
        }

        let set_clause = updates
            .iter()
            .map(|(col, val)| format!("{} = {}", col, val.to_sql_string()))
            .collect::<Vec<_>>()
            .join(", ");

        let where_clause = pk
            .iter()
            .map(|(col, val)| format!("{} = {}", col, val.to_sql_string()))
            .collect::<Vec<_>>()
            .join(" AND ");

        let query = format!("UPDATE {} SET {} WHERE {}", table, set_clause, where_clause);

        let rows_affected = self
            .client
            .execute(&query, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        Ok(rows_affected)
    }

    pub async fn insert_row(&mut self, table: &str, values: &[(String, CellValue)]) -> Result<u64> {
        if values.is_empty() {
            return Ok(0);
        }

        let columns: Vec<_> = values.iter().map(|(col, _)| col.clone()).collect();
        let vals: Vec<_> = values.iter().map(|(_, val)| val.to_sql_string()).collect();

        let query = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            table,
            columns.join(", "),
            vals.join(", ")
        );

        let rows_affected = self
            .client
            .execute(&query, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        Ok(rows_affected)
    }

    pub async fn delete_row(&mut self, table: &str, pk: &[(String, CellValue)]) -> Result<u64> {
        let where_clause = pk
            .iter()
            .map(|(col, val)| format!("{} = {}", col, val.to_sql_string()))
            .collect::<Vec<_>>()
            .join(" AND ");

        let query = format!("DELETE FROM {} WHERE {}", table, where_clause);

        let rows_affected = self
            .client
            .execute(&query, &[])
            .await
            .map_err(|e| DbError::QueryError(e.to_string()))?;

        Ok(rows_affected)
    }
}

fn convert_to_cell_value(row: &tokio_postgres::Row, idx: usize) -> CellValue {
    let column = &row.columns()[idx];
    let type_ = column.type_();

    match *type_ {
        Type::BOOL => row
            .try_get::<_, Option<bool>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Bool)
            .unwrap_or(CellValue::Null),
        Type::INT2 | Type::INT4 => row
            .try_get::<_, Option<i32>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Int)
            .unwrap_or(CellValue::Null),
        Type::INT8 => row
            .try_get::<_, Option<i64>>(idx)
            .ok()
            .flatten()
            .map(CellValue::BigInt)
            .unwrap_or(CellValue::Null),
        Type::FLOAT4 | Type::FLOAT8 => row
            .try_get::<_, Option<f64>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Float)
            .unwrap_or(CellValue::Null),
        Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME => row
            .try_get::<_, Option<String>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Text)
            .unwrap_or(CellValue::Null),
        Type::TIMESTAMP => row
            .try_get::<_, Option<chrono::NaiveDateTime>>(idx)
            .ok()
            .flatten()
            .map(|dt| CellValue::Timestamp(chrono::Local.from_local_datetime(&dt).unwrap()))
            .unwrap_or(CellValue::Null),
        Type::TIMESTAMPTZ => row
            .try_get::<_, Option<chrono::DateTime<chrono::Local>>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Timestamp)
            .unwrap_or(CellValue::Null),
        Type::DATE => row
            .try_get::<_, Option<chrono::NaiveDate>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Date)
            .unwrap_or(CellValue::Null),
        Type::TIME => row
            .try_get::<_, Option<chrono::NaiveTime>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Time)
            .unwrap_or(CellValue::Null),
        Type::JSON | Type::JSONB => row
            .try_get::<_, Option<String>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Json)
            .unwrap_or(CellValue::Null),
        Type::BYTEA => row
            .try_get::<_, Option<Vec<u8>>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Bytes)
            .unwrap_or(CellValue::Null),
        _ => row
            .try_get::<_, Option<String>>(idx)
            .ok()
            .flatten()
            .map(CellValue::Text)
            .unwrap_or(CellValue::Null),
    }
}
