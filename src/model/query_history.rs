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
            let excess = self.entries.len() - self.max_entries;
            let non_fav_count = self.entries.iter().filter(|e| !e.is_favorite).count();
            let non_fav_to_keep = non_fav_count.saturating_sub(excess);
            let mut kept = 0;
            self.entries.retain(|e| {
                if e.is_favorite {
                    return true;
                }
                if kept < non_fav_to_keep {
                    kept += 1;
                    true
                } else {
                    false
                }
            });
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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entry(query: &str, is_favorite: bool) -> QueryHistoryEntry {
        let mut entry = QueryHistoryEntry::new(
            query.to_string(),
            100,
            1,
            "test_conn".to_string(),
        );
        entry.is_favorite = is_favorite;
        entry
    }

    #[test]
    fn test_add_removes_oldest_non_favorites() {
        let mut history = QueryHistory::new(4);
        history.add(make_entry("Q1", false));
        history.add(make_entry("Q2", true));
        history.add(make_entry("Q3", false));
        history.add(make_entry("Q4", false));
        assert_eq!(history.entries.len(), 4);

        history.add(make_entry("Q5", false));
        assert_eq!(history.entries.len(), 4);

        let queries: Vec<&str> = history.entries.iter().map(|e| e.query.as_str()).collect();
        assert_eq!(queries, ["Q5", "Q4", "Q3", "Q2"],
            "Should remove oldest non-favorite (Q1), keep favorite (Q2)");
    }

    #[test]
    fn test_add_interleaved_removes_oldest_non_favorites() {
        let mut history = QueryHistory::new(4);
        history.add(make_entry("A", false));
        history.add(make_entry("B", true));
        history.add(make_entry("C", false));
        history.add(make_entry("D", true));
        history.add(make_entry("E", false));
        history.add(make_entry("F", true));

        assert_eq!(history.entries.len(), 4);

        let queries: Vec<&str> = history.entries.iter().map(|e| e.query.as_str()).collect();
        assert_eq!(queries, ["F", "E", "D", "B"],
            "Should remove 2 oldest non-favorites (A, C), keep newest non-favorite (E)");
    }

    #[test]
    fn test_add_no_index_shift_bug() {
        let mut history = QueryHistory::new(3);
        history.add(make_entry("A", false));
        history.add(make_entry("B", true));
        history.add(make_entry("C", false));
        history.add(make_entry("D", false));
        history.add(make_entry("E", true));

        assert_eq!(history.entries.len(), 3);

        let queries: Vec<&str> = history.entries.iter().map(|e| e.query.as_str()).collect();
        assert_eq!(queries, ["E", "D", "B"],
            "Each overflow removes 1 oldest non-fav: add D removes A, add E removes C");
    }

    #[test]
    fn test_add_removes_correct_entries_with_many_non_favorites() {
        let mut history = QueryHistory::new(3);
        history.add(make_entry("N1", false));
        history.add(make_entry("N2", false));
        history.add(make_entry("F1", true));
        history.add(make_entry("N3", false));
        history.add(make_entry("N4", false));
        assert_eq!(history.entries.len(), 3);

        let queries: Vec<&str> = history.entries.iter().map(|e| e.query.as_str()).collect();
        assert_eq!(queries, ["N4", "N3", "F1"],
            "Should keep favorite F1 and two newest non-favorites");
    }
}
