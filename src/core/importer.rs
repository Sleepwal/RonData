use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImportFormat {
    Csv,
    Json,
    SqlFile,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportOptions {
    pub format: ImportFormat,
    pub target_schema: String,
    pub target_table: String,
    pub has_header: bool,
    pub csv_delimiter: char,
    pub batch_size: usize,
    pub use_transaction: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            format: ImportFormat::Csv,
            target_schema: "public".to_string(),
            target_table: String::new(),
            has_header: true,
            csv_delimiter: ',',
            batch_size: 100,
            use_transaction: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportResult {
    pub rows_imported: usize,
    pub errors: Vec<String>,
}

pub fn preview_file(
    file_path: &str,
    format: ImportFormat,
    has_header: bool,
    delimiter: char,
) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("File not found: {}", file_path));
    }

    let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;

    match format {
        ImportFormat::Csv => preview_csv(&content, has_header, delimiter),
        ImportFormat::Json => preview_json(&content),
        ImportFormat::SqlFile => preview_sql(&content),
    }
}

fn preview_csv(content: &str, has_header: bool, delimiter: char) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let lines: Vec<&str> = content.lines().take(101).collect();
    if lines.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }

    let headers = if has_header {
        parse_csv_line(lines[0], delimiter)
    } else {
        let first_line = parse_csv_line(lines[0], delimiter);
        first_line.iter().enumerate().map(|(i, _)| format!("col_{}", i + 1)).collect()
    };

    let start_idx = if has_header { 1 } else { 0 };
    let rows: Vec<Vec<String>> = lines[start_idx..]
        .iter()
        .filter(|l| !l.trim().is_empty())
        .take(100)
        .map(|l| parse_csv_line(l, delimiter))
        .collect();

    Ok((headers, rows))
}

fn parse_csv_line(line: &str, delimiter: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let chars: Vec<char> = line.chars().collect();

    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if in_quotes {
            if ch == '"' {
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    current.push('"');
                    i += 2;
                    continue;
                } else {
                    in_quotes = false;
                }
            } else {
                current.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == delimiter {
            fields.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
        i += 1;
    }
    fields.push(current.trim().to_string());
    fields
}

fn preview_json(content: &str) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let trimmed = content.trim();
    if !trimmed.starts_with('[') {
        return Err("JSON must be an array of objects".to_string());
    }

    let mut headers = Vec::new();
    let mut rows = Vec::new();

    let objects = simple_json_array_parse(trimmed);
    for (idx, obj) in objects.iter().enumerate() {
        if idx == 0 {
            headers = obj.keys().cloned().collect();
        }
        let row: Vec<String> = headers.iter().map(|h| obj.get(h).cloned().unwrap_or_default()).collect();
        rows.push(row);
        if rows.len() >= 100 {
            break;
        }
    }

    if headers.is_empty() {
        headers = (0..rows.first().map(|r| r.len()).unwrap_or(0))
            .map(|i| format!("col_{}", i + 1))
            .collect();
    }

    Ok((headers, rows))
}

fn simple_json_array_parse(content: &str) -> Vec<std::collections::HashMap<String, String>> {
    let mut results = Vec::new();
    let inner = content.trim_start_matches('[').trim_end_matches(']');
    let mut depth = 0;
    let mut obj_start = None;
    let chars: Vec<char> = inner.chars().collect();

    for (i, &ch) in chars.iter().enumerate() {
        if ch == '{' && depth == 0 {
            obj_start = Some(i);
        }
        if ch == '{' {
            depth += 1;
        }
        if ch == '}' {
            depth -= 1;
            if depth == 0 {
                if let Some(start) = obj_start {
                    let obj_str: String = chars[start..=i].iter().collect();
                    if let Ok(map) = parse_simple_json_object(&obj_str) {
                        results.push(map);
                    }
                    obj_start = None;
                }
            }
        }
    }

    results
}

fn parse_simple_json_object(s: &str) -> Result<std::collections::HashMap<String, String>, String> {
    let mut map = std::collections::HashMap::new();
    let inner = s.trim_start_matches('{').trim_end_matches('}');
    let mut in_string = false;
    let mut current = String::new();
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut key: Option<String> = None;
    let mut depth = 0;

    for ch in inner.chars() {
        if ch == '"' {
            in_string = !in_string;
            continue;
        }
        if in_string {
            current.push(ch);
        } else if ch == ':' {
            if key.is_none() {
                key = Some(current.trim().to_string());
                current.clear();
            }
        } else if ch == ',' && depth == 0 {
            if let Some(k) = key.take() {
                pairs.push((k, current.trim().to_string()));
                current.clear();
            }
        } else if ch == '{' || ch == '[' {
            depth += 1;
            current.push(ch);
        } else if ch == '}' || ch == ']' {
            depth -= 1;
            current.push(ch);
        } else {
            current.push(ch);
        }
    }
    if let Some(k) = key.take() {
        pairs.push((k, current.trim().to_string()));
    }

    for (k, v) in pairs {
        let clean_val = v.trim_matches('"').to_string();
        map.insert(k, clean_val);
    }

    Ok(map)
}

fn preview_sql(content: &str) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let headers = vec!["Statement".to_string()];
    let statements: Vec<Vec<String>> = content
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim().starts_with("--"))
        .take(100)
        .map(|l| vec![l.trim().to_string()])
        .collect();

    Ok((headers, statements))
}

fn escape_sql_string(v: &str) -> String {
    let escaped = v
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
        .replace('\0', "");
    format!("E'{}'", escaped)
}

pub fn generate_insert_sql(
    options: &ImportOptions,
    headers: &[String],
    rows: &[Vec<String>],
) -> Result<Vec<String>, String> {
    let full_table = format!("{}.{}", options.target_schema, options.target_table);
    let col_list = headers.join(", ");
    let mut statements = Vec::new();

    if options.use_transaction {
        statements.push("BEGIN;".to_string());
    }

    for row in rows {
        let values: Vec<String> = row
            .iter()
            .map(|v| {
                if v.is_empty() || v.eq_ignore_ascii_case("null") {
                    "NULL".to_string()
                } else if v.parse::<i64>().is_ok() || v.parse::<f64>().is_ok() {
                    v.clone()
                } else if v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("false") {
                    v.to_lowercase()
                } else {
                    escape_sql_string(v)
                }
            })
            .collect();

        statements.push(format!(
            "INSERT INTO {} ({}) VALUES ({});",
            full_table,
            col_list,
            values.join(", ")
        ));
    }

    if options.use_transaction {
        statements.push("COMMIT;".to_string());
    }

    Ok(statements)
}

pub fn read_file_for_import(file_path: &str, options: &ImportOptions) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let (headers, rows) = preview_file(file_path, options.format, options.has_header, options.csv_delimiter)?;
    Ok((headers, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_options() -> ImportOptions {
        ImportOptions {
            format: ImportFormat::Csv,
            target_schema: "public".to_string(),
            target_table: "test_table".to_string(),
            has_header: true,
            csv_delimiter: ',',
            batch_size: 100,
            use_transaction: false,
        }
    }

    #[test]
    fn test_escape_sql_string_simple() {
        assert_eq!(escape_sql_string("hello"), "E'hello'");
    }

    #[test]
    fn test_escape_sql_string_single_quote() {
        assert_eq!(escape_sql_string("it's"), "E'it\\'s'");
    }

    #[test]
    fn test_escape_sql_string_backslash() {
        assert_eq!(escape_sql_string("C:\\Users"), "E'C:\\\\Users'");
    }

    #[test]
    fn test_escape_sql_string_newline() {
        assert_eq!(escape_sql_string("line1\nline2"), "E'line1\\nline2'");
    }

    #[test]
    fn test_escape_sql_string_tab() {
        assert_eq!(escape_sql_string("col1\tcol2"), "E'col1\\tcol2'");
    }

    #[test]
    fn test_escape_sql_string_carriage_return() {
        assert_eq!(escape_sql_string("line1\rline2"), "E'line1\\rline2'");
    }

    #[test]
    fn test_escape_sql_string_null_byte() {
        assert_eq!(escape_sql_string("abc\0def"), "E'abcdef'");
    }

    #[test]
    fn test_escape_sql_string_combined() {
        assert_eq!(
            escape_sql_string("it's a \\path\nwith\tnewlines"),
            "E'it\\'s a \\\\path\\nwith\\tnewlines'"
        );
    }

    #[test]
    fn test_generate_insert_sql_null_value() {
        let options = default_options();
        let headers = vec!["name".to_string()];
        let rows = vec![vec!["null".to_string()]];
        let sql = generate_insert_sql(&options, &headers, &rows).unwrap();
        assert_eq!(sql[0], "INSERT INTO public.test_table (name) VALUES (NULL);");
    }

    #[test]
    fn test_generate_insert_sql_empty_value() {
        let options = default_options();
        let headers = vec!["name".to_string()];
        let rows = vec![vec!["".to_string()]];
        let sql = generate_insert_sql(&options, &headers, &rows).unwrap();
        assert_eq!(sql[0], "INSERT INTO public.test_table (name) VALUES (NULL);");
    }

    #[test]
    fn test_generate_insert_sql_numeric() {
        let options = default_options();
        let headers = vec!["age".to_string()];
        let rows = vec![vec!["42".to_string()]];
        let sql = generate_insert_sql(&options, &headers, &rows).unwrap();
        assert_eq!(sql[0], "INSERT INTO public.test_table (age) VALUES (42);");
    }

    #[test]
    fn test_generate_insert_sql_boolean() {
        let options = default_options();
        let headers = vec!["active".to_string()];
        let rows = vec![vec!["TRUE".to_string()], vec!["False".to_string()]];
        let sql = generate_insert_sql(&options, &headers, &rows).unwrap();
        assert_eq!(sql[0], "INSERT INTO public.test_table (active) VALUES (true);");
        assert_eq!(sql[1], "INSERT INTO public.test_table (active) VALUES (false);");
    }

    #[test]
    fn test_generate_insert_sql_string_with_special_chars() {
        let options = default_options();
        let headers = vec!["path".to_string()];
        let rows = vec![vec!["C:\\Users\\admin".to_string()]];
        let sql = generate_insert_sql(&options, &headers, &rows).unwrap();
        assert_eq!(sql[0], "INSERT INTO public.test_table (path) VALUES (E'C:\\\\Users\\\\admin');");
    }

    #[test]
    fn test_generate_insert_sql_with_transaction() {
        let mut options = default_options();
        options.use_transaction = true;
        let headers = vec!["name".to_string()];
        let rows = vec![vec!["test".to_string()]];
        let sql = generate_insert_sql(&options, &headers, &rows).unwrap();
        assert_eq!(sql[0], "BEGIN;");
        assert_eq!(sql[2], "COMMIT;");
    }
}
