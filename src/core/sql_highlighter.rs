use egui::text::LayoutJob;
use egui::{Color32, TextFormat};

const SQL_KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET",
    "DELETE", "CREATE", "ALTER", "DROP", "TABLE", "INDEX", "VIEW", "SCHEMA",
    "DATABASE", "TRUNCATE", "JOIN", "INNER", "LEFT", "RIGHT", "OUTER", "FULL",
    "CROSS", "ON", "AND", "OR", "NOT", "IN", "EXISTS", "BETWEEN", "LIKE",
    "IS", "NULL", "AS", "DISTINCT", "GROUP", "BY", "ORDER", "ASC", "DESC",
    "HAVING", "LIMIT", "OFFSET", "UNION", "ALL", "EXCEPT", "INTERSECT",
    "CASE", "WHEN", "THEN", "ELSE", "END", "BEGIN", "COMMIT", "ROLLBACK",
    "TRANSACTION", "GRANT", "REVOKE", "PRIMARY", "KEY", "FOREIGN", "REFERENCES",
    "UNIQUE", "CHECK", "DEFAULT", "CONSTRAINT", "IF", "EXISTS", "RETURNING",
    "WITH", "RECURSIVE", "OVER", "PARTITION", "WINDOW", "ROWS", "RANGE",
    "FETCH", "NEXT", "ONLY", "FIRST", "LAST", "COALESCE", "NULLIF",
    "CAST", "::", "TRUE", "FALSE", "USING", "NATURAL", "LATERAL",
];

const SQL_TYPES: &[&str] = &[
    "INTEGER", "BIGINT", "SMALLINT", "INT", "INT2", "INT4", "INT8",
    "FLOAT", "FLOAT4", "FLOAT8", "REAL", "DOUBLE", "PRECISION",
    "NUMERIC", "DECIMAL", "SERIAL", "BIGSERIAL",
    "VARCHAR", "CHAR", "TEXT", "BPCHAR", "NAME",
    "BOOLEAN", "BOOL", "DATE", "TIME", "TIMESTAMP", "TIMESTAMPTZ",
    "INTERVAL", "JSON", "JSONB", "UUID", "BYTEA", "BIT", "VARBIT",
    "POINT", "LINE", "LSEG", "BOX", "PATH", "POLYGON", "CIRCLE",
];

const SQL_FUNCTIONS: &[&str] = &[
    "COUNT", "SUM", "AVG", "MIN", "MAX",
    "COALESCE", "NULLIF", "GREATEST", "LEAST",
    "UPPER", "LOWER", "LENGTH", "SUBSTRING", "TRIM", "REPLACE",
    "CONCAT", "SPLIT_PART", "POSITION", "LEFT", "RIGHT",
    "TO_CHAR", "TO_DATE", "TO_NUMBER", "TO_TIMESTAMP",
    "NOW", "CURRENT_DATE", "CURRENT_TIME", "CURRENT_TIMESTAMP",
    "EXTRACT", "DATE_TRUNC", "AGE",
    "ARRAY_AGG", "STRING_AGG", "ROW_NUMBER", "RANK", "DENSE_RANK",
    "LAG", "LEAD", "FIRST_VALUE", "LAST_VALUE", "NTH_VALUE",
    "GENERATE_SERIES", "UNNEST", "ARRAY",
    "PG_SLEEP", "VERSION", "CURRENT_USER", "CURRENT_DATABASE",
    "MD5", "ENCODE", "DECODE",
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum TokenType {
    Keyword,
    Type,
    Function,
    String,
    Number,
    Comment,
    Operator,
    Identifier,
    Whitespace,
    Punctuation,
}

#[derive(Debug, Clone)]
struct Token {
    text: String,
    token_type: TokenType,
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        if chars[i].is_whitespace() {
            let start = i;
            while i < len && chars[i].is_whitespace() {
                i += 1;
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                token_type: TokenType::Whitespace,
            });
        } else if chars[i] == '-' && i + 1 < len && chars[i + 1] == '-' {
            let start = i;
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                token_type: TokenType::Comment,
            });
        } else if chars[i] == '\'' {
            let start = i;
            i += 1;
            while i < len {
                if chars[i] == '\'' {
                    i += 1;
                    if i < len && chars[i] == '\'' {
                        i += 1;
                    } else {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                token_type: TokenType::String,
            });
        } else if chars[i] == '"' {
            let start = i;
            i += 1;
            while i < len && chars[i] != '"' {
                i += 1;
            }
            if i < len {
                i += 1;
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                token_type: TokenType::Identifier,
            });
        } else if chars[i].is_ascii_digit() {
            let start = i;
            while i < len && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                token_type: TokenType::Number,
            });
        } else if chars[i].is_ascii_alphabetic() || chars[i] == '_' {
            let start = i;
            while i < len && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let upper = word.to_uppercase();
            let token_type = if SQL_KEYWORDS.contains(&upper.as_str()) {
                TokenType::Keyword
            } else if SQL_TYPES.contains(&upper.as_str()) {
                TokenType::Type
            } else if SQL_FUNCTIONS.contains(&upper.as_str()) {
                TokenType::Function
            } else {
                TokenType::Identifier
            };
            tokens.push(Token { text: word, token_type });
        } else if chars[i] == ':' && i + 1 < len && chars[i + 1] == ':' {
            tokens.push(Token {
                text: "::".to_string(),
                token_type: TokenType::Operator,
            });
            i += 2;
        } else if matches!(chars[i], '=' | '<' | '>' | '!' | '|' | '&' | '+' | '-' | '*' | '/' | '%') {
            let start = i;
            i += 1;
            if i < len && matches!(chars[i], '=' | '<' | '>' | '|') {
                i += 1;
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                token_type: TokenType::Operator,
            });
        } else if matches!(chars[i], '(' | ')' | ',' | ';' | '.') {
            tokens.push(Token {
                text: chars[i].to_string(),
                token_type: TokenType::Punctuation,
            });
            i += 1;
        } else {
            tokens.push(Token {
                text: chars[i].to_string(),
                token_type: TokenType::Identifier,
            });
            i += 1;
        }
    }

    tokens
}

fn token_color(token_type: TokenType) -> Color32 {
    match token_type {
        TokenType::Keyword => Color32::from_rgb(86, 156, 214),
        TokenType::Type => Color32::from_rgb(78, 201, 176),
        TokenType::Function => Color32::from_rgb(220, 220, 170),
        TokenType::String => Color32::from_rgb(206, 145, 120),
        TokenType::Number => Color32::from_rgb(181, 206, 168),
        TokenType::Comment => Color32::from_rgb(106, 153, 85),
        TokenType::Operator => Color32::from_rgb(180, 180, 180),
        TokenType::Identifier => Color32::from_rgb(212, 212, 212),
        TokenType::Whitespace => Color32::from_rgb(212, 212, 212),
        TokenType::Punctuation => Color32::from_rgb(180, 180, 180),
    }
}

pub fn highlight_sql(code: &str, dark_mode: bool) -> LayoutJob {
    let mut job = LayoutJob::default();

    if !dark_mode {
        let tokens = tokenize(code);
        for token in tokens {
            let color = match token.token_type {
                TokenType::Keyword => Color32::from_rgb(0, 0, 180),
                TokenType::Type => Color32::from_rgb(0, 128, 128),
                TokenType::Function => Color32::from_rgb(128, 128, 0),
                TokenType::String => Color32::from_rgb(163, 21, 21),
                TokenType::Number => Color32::from_rgb(128, 0, 128),
                TokenType::Comment => Color32::from_rgb(0, 128, 0),
                TokenType::Operator => Color32::from_rgb(0, 0, 0),
                TokenType::Identifier => Color32::from_rgb(0, 0, 0),
                TokenType::Whitespace => Color32::from_rgb(0, 0, 0),
                TokenType::Punctuation => Color32::from_rgb(0, 0, 0),
            };
            job.append(
                &token.text,
                0.0,
                TextFormat::simple(egui::TextStyle::Monospace.resolve(&egui::Style::default()), color),
            );
        }
        return job;
    }

    let tokens = tokenize(code);
    for token in tokens {
        let color = token_color(token.token_type);
        job.append(
            &token.text,
            0.0,
            TextFormat::simple(egui::TextStyle::Monospace.resolve(&egui::Style::default()), color),
        );
    }

    job
}

pub fn is_dangerous_query(query: &str) -> bool {
    let upper = query.trim().to_uppercase();
    upper.starts_with("DROP")
        || upper.starts_with("TRUNCATE")
        || (upper.starts_with("DELETE") && !upper.contains("WHERE"))
        || (upper.starts_with("UPDATE") && !upper.contains("WHERE"))
}

pub fn dangerous_query_description(query: &str) -> Option<&'static str> {
    let upper = query.trim().to_uppercase();
    if upper.starts_with("DROP") {
        Some("This query will permanently delete a database object (DROP).")
    } else if upper.starts_with("TRUNCATE") {
        Some("This query will remove all rows from a table (TRUNCATE).")
    } else if upper.starts_with("DELETE") && !upper.contains("WHERE") {
        Some("This DELETE has no WHERE clause and will remove ALL rows.")
    } else if upper.starts_with("UPDATE") && !upper.contains("WHERE") {
        Some("This UPDATE has no WHERE clause and will modify ALL rows.")
    } else {
        None
    }
}
