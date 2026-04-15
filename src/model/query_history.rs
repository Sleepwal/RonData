use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryHistoryEntry {
    pub id: Uuid,
    pub query: String,
    pub execution_time_ms: u128,
    pub rows_affected: usize,
    pub executed_at: DateTime<Local>,
    pub connection_name: String,
    pub is_favorite: bool,
}

impl QueryHistoryEntry {
    pub fn new(query: String, execution_time_ms: u128, rows_affected: usize, connection_name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            query,
            execution_time_ms,
            rows_affected,
            executed_at: Local::now(),
            connection_name,
            is_favorite: false,
        }
    }

    pub fn is_dangerous(&self) -> bool {
        let upper = self.query.trim().to_uppercase();
        upper.starts_with("DROP")
            || upper.starts_with("TRUNCATE")
            || (upper.starts_with("DELETE") && !upper.contains("WHERE"))
            || (upper.starts_with("UPDATE") && !upper.contains("WHERE"))
    }

    pub fn query_type(&self) -> &'static str {
        let upper = self.query.trim().to_uppercase();
        if upper.starts_with("SELECT") || upper.starts_with("WITH") {
            "SELECT"
        } else if upper.starts_with("INSERT") {
            "INSERT"
        } else if upper.starts_with("UPDATE") {
            "UPDATE"
        } else if upper.starts_with("DELETE") {
            "DELETE"
        } else if upper.starts_with("CREATE") {
            "CREATE"
        } else if upper.starts_with("ALTER") {
            "ALTER"
        } else if upper.starts_with("DROP") {
            "DROP"
        } else if upper.starts_with("TRUNCATE") {
            "TRUNCATE"
        } else {
            "OTHER"
        }
    }

    pub fn short_query(&self, max_len: usize) -> String {
        let single_line: String = self.query.lines().collect::<Vec<_>>().join(" ");
        let trimmed = single_line.trim();
        if trimmed.len() > max_len {
            format!("{}...", &trimmed[..max_len])
        } else {
            trimmed.to_string()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QueryHistory {
    pub entries: Vec<QueryHistoryEntry>,
    pub max_entries: usize,
}

impl QueryHistory {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
        }
    }

    pub fn add(&mut self, entry: QueryHistoryEntry) {
        self.entries.insert(0, entry);
        if self.entries.len() > self.max_entries {
            let non_favorites: Vec<usize> = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| !e.is_favorite)
                .rev()
                .map(|(i, _)| i)
                .collect();

            let excess = self.entries.len() - self.max_entries;
            for (count, idx) in non_favorites.into_iter().enumerate() {
                if count >= excess {
                    break;
                }
                self.entries.remove(idx);
            }
        }
    }

    pub fn remove(&mut self, id: &Uuid) {
        self.entries.retain(|e| e.id != *id);
    }

    pub fn toggle_favorite(&mut self, id: &Uuid) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == *id) {
            entry.is_favorite = !entry.is_favorite;
        }
    }

    pub fn clear_non_favorites(&mut self) {
        self.entries.retain(|e| e.is_favorite);
    }

    pub fn search(&self, pattern: &str) -> Vec<&QueryHistoryEntry> {
        let lower = pattern.to_lowercase();
        self.entries
            .iter()
            .filter(|e| e.query.to_lowercase().contains(&lower))
            .collect()
    }

    pub fn favorites(&self) -> Vec<&QueryHistoryEntry> {
        self.entries.iter().filter(|e| e.is_favorite).collect()
    }
}
