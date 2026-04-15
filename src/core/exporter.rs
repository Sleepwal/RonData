use crate::model::cell_value::CellValue;
use crate::model::query_result::{QueryResultSet, QueryResultType};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExportFormat {
    Csv,
    Json,
    SqlInsert,
}

#[derive(Debug, Clone)]
pub struct ExportOptions {
    pub format: ExportFormat,
    pub include_headers: bool,
    pub csv_delimiter: char,
    pub table_name: String,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            format: ExportFormat::Csv,
            include_headers: true,
            csv_delimiter: ',',
            table_name: "exported_table".to_string(),
        }
    }
}

pub fn export_result(result: &QueryResultSet, options: &ExportOptions) -> Result<String, String> {
    match &result.result_type {
        QueryResultType::Select {
            columns,
            rows,
            total_rows: _,
        } => match options.format {
            ExportFormat::Csv => export_csv(columns, rows, options),
            ExportFormat::Json => export_json(columns, rows),
            ExportFormat::SqlInsert => export_sql_insert(columns, rows, &options.table_name),
        },
        _ => Err("Only SELECT results can be exported".to_string()),
    }
}

fn escape_csv_field(s: &str, delimiter: char) -> String {
    if s.contains(delimiter) || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn export_csv(
    columns: &[crate::model::query_result::ColumnInfo],
    rows: &[crate::model::query_result::Row],
    options: &ExportOptions,
) -> Result<String, String> {
    let mut output = String::new();

    if options.include_headers {
        let headers: Vec<String> = columns
            .iter()
            .map(|c| escape_csv_field(&c.name, options.csv_delimiter))
            .collect();
        output.push_str(&headers.join(&options.csv_delimiter.to_string()));
        output.push('\n');
    }

    for row in rows {
        let values: Vec<String> = row
            .values
            .iter()
            .map(|v| escape_csv_field(&cell_to_export_string(v), options.csv_delimiter))
            .collect();
        output.push_str(&values.join(&options.csv_delimiter.to_string()));
        output.push('\n');
    }

    Ok(output)
}

fn export_json(
    columns: &[crate::model::query_result::ColumnInfo],
    rows: &[crate::model::query_result::Row],
) -> Result<String, String> {
    let mut json_rows = Vec::new();

    for row in rows {
        let mut obj_parts = Vec::new();
        for (col, value) in columns.iter().zip(row.values.iter()) {
            let val_str = cell_to_json_value(value);
            obj_parts.push(format!("\"{}\": {}", escape_json_string(&col.name), val_str));
        }
        json_rows.push(format!("  {{{}}}", obj_parts.join(", ")));
    }

    Ok(format!("[\n{}\n]", json_rows.join(",\n")))
}

fn export_sql_insert(
    columns: &[crate::model::query_result::ColumnInfo],
    rows: &[crate::model::query_result::Row],
    table_name: &str,
) -> Result<String, String> {
    let col_names: Vec<&str> = columns.iter().map(|c| c.name.as_str()).collect();
    let col_list = col_names.join(", ");
    let mut output = String::new();

    for row in rows {
        let values: Vec<String> = row.values.iter().map(|v| cell_to_sql_value(v)).collect();
        output.push_str(&format!(
            "INSERT INTO {} ({}) VALUES ({});\n",
            table_name,
            col_list,
            values.join(", ")
        ));
    }

    Ok(output)
}

fn cell_to_export_string(value: &CellValue) -> String {
    match value {
        CellValue::Null => String::new(),
        CellValue::Bool(b) => b.to_string(),
        CellValue::Int(i) => i.to_string(),
        CellValue::BigInt(i) => i.to_string(),
        CellValue::Float(f) => f.to_string(),
        CellValue::Text(s) => s.clone(),
        CellValue::Timestamp(dt) => dt.format("%Y-%m-%d %H:%M:%S").to_string(),
        CellValue::Date(d) => d.format("%Y-%m-%d").to_string(),
        CellValue::Time(t) => t.format("%H:%M:%S").to_string(),
        CellValue::Json(s) => s.clone(),
        CellValue::Bytes(b) => format!("<{} bytes>", b.len()),
    }
}

fn cell_to_json_value(value: &CellValue) -> String {
    match value {
        CellValue::Null => "null".to_string(),
        CellValue::Bool(b) => b.to_string(),
        CellValue::Int(i) => i.to_string(),
        CellValue::BigInt(i) => i.to_string(),
        CellValue::Float(f) => f.to_string(),
        CellValue::Text(s) => format!("\"{}\"", escape_json_string(s)),
        CellValue::Timestamp(dt) => format!("\"{}\"", dt.format("%Y-%m-%d %H:%M:%S")),
        CellValue::Date(d) => format!("\"{}\"", d.format("%Y-%m-%d")),
        CellValue::Time(t) => format!("\"{}\"", t.format("%H:%M:%S")),
        CellValue::Json(s) => s.clone(),
        CellValue::Bytes(b) => format!("\"<{} bytes>\"", b.len()),
    }
}

fn cell_to_sql_value(value: &CellValue) -> String {
    value.to_sql_string()
}

fn escape_json_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

pub fn format_file_extension(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Csv => "csv",
        ExportFormat::Json => "json",
        ExportFormat::SqlInsert => "sql",
    }
}

pub fn format_display_name(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Csv => "CSV",
        ExportFormat::Json => "JSON",
        ExportFormat::SqlInsert => "SQL INSERT",
    }
}
