use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct ExplainNode {
    pub node_type: String,
    pub relation_name: Option<String>,
    pub alias: Option<String>,
    pub scan_type: Option<String>,
    pub index_name: Option<String>,
    pub cost: Option<(f64, f64)>,
    pub rows: Option<f64>,
    pub width: Option<f64>,
    pub actual_rows: Option<f64>,
    pub actual_loops: Option<f64>,
    pub actual_time: Option<(f64, f64)>,
    pub filter: Option<String>,
    pub sort_key: Option<Vec<String>>,
    pub sort_method: Option<String>,
    pub join_type: Option<String>,
    pub hash_cond: Option<String>,
    pub merge_cond: Option<String>,
    pub children: Vec<ExplainNode>,
    pub raw_line: String,
}

#[derive(Debug, Clone)]
pub struct ExplainResult {
    pub plan: ExplainNode,
    pub total_cost: f64,
    pub planning_time: Option<f64>,
    pub execution_time: Option<f64>,
    pub is_analyze: bool,
    pub warnings: Vec<String>,
}

impl ExplainResult {
    pub fn total_execution_time_ms(&self) -> Option<f64> {
        self.execution_time
    }

    pub fn has_sequential_scan(&self) -> bool {
        has_sequential_scan(&self.plan)
    }

    pub fn performance_score(&self) -> f64 {
        let mut score: f64 = 100.0;

        if self.has_sequential_scan() {
            score -= 20.0;
        }

        if let Some(exec_time) = self.execution_time {
            if exec_time > 1000.0 {
                score -= 30.0;
            } else if exec_time > 100.0 {
                score -= 15.0;
            } else if exec_time > 10.0 {
                score -= 5.0;
            }
        }

        if let Some(plan_time) = self.planning_time {
            if plan_time > 100.0 {
                score -= 10.0;
            }
        }

        score.max(0.0)
    }

    pub fn suggestions(&self) -> Vec<String> {
        let mut suggestions = Vec::new();
        collect_suggestions(&self.plan, &mut suggestions);

        if let Some(exec_time) = self.execution_time {
            if exec_time > 1000.0 {
                suggestions.push("Query takes over 1 second. Consider adding indexes or restructuring the query.".to_string());
            }
        }

        suggestions
    }
}

fn has_sequential_scan(node: &ExplainNode) -> bool {
    if node.scan_type.as_deref() == Some("Seq Scan") {
        return true;
    }
    node.children.iter().any(has_sequential_scan)
}

fn collect_suggestions(node: &ExplainNode, suggestions: &mut Vec<String>) {
    if node.scan_type.as_deref() == Some("Seq Scan") {
        let table = node.relation_name.as_deref().unwrap_or("unknown");
        if let Some(ref filter) = node.filter {
            suggestions.push(format!(
                "Sequential scan on \"{}\" with filter \"{}\". Consider adding an index on the filtered column(s).",
                table, filter
            ));
        } else {
            suggestions.push(format!(
                "Sequential scan on \"{}\". Consider adding an index if this table is large.",
                table
            ));
        }
    }

    if node.scan_type.as_deref() == Some("Subquery Scan") {
        suggestions.push("Subquery scan detected. Consider rewriting as a JOIN for better performance.".to_string());
    }

    if let Some(ref sort_key) = node.sort_key {
        if !sort_key.is_empty() {
            let table = node.relation_name.as_deref().unwrap_or("table");
            suggestions.push(format!(
                "Sort on \"{}\" using key(s): {}. Consider adding an index to avoid sorting.",
                table,
                sort_key.join(", ")
            ));
        }
    }

    if let Some(ref method) = node.sort_method {
        if method == "external merge" || method == "external" {
            suggestions.push("External merge sort detected. Query requires disk-based sorting. Consider increasing work_mem or adding indexes.".to_string());
        }
    }

    for child in &node.children {
        collect_suggestions(child, suggestions);
    }
}

pub fn parse_explain_output(raw: &str, is_analyze: bool) -> ExplainResult {
    let lines: Vec<&str> = raw.lines().collect();
    let warnings = Vec::new();
    let mut planning_time = None;
    let mut execution_time = None;

    let mut plan_lines = Vec::new();
    for line in &lines {
        let trimmed = line.trim();
        if trimmed.starts_with("Planning Time:") {
            if let Some(val) = trimmed.strip_prefix("Planning Time:").and_then(|s| s.trim().strip_suffix(" ms")) {
                planning_time = val.parse().ok();
            }
        } else if trimmed.starts_with("Execution Time:") {
            if let Some(val) = trimmed.strip_prefix("Execution Time:").and_then(|s| s.trim().strip_suffix(" ms")) {
                execution_time = val.parse().ok();
            }
        } else {
            plan_lines.push(*line);
        }
    }

    let plan = parse_plan_lines(&plan_lines);
    let total_cost = plan.cost.map(|c| c.1).unwrap_or(0.0);

    ExplainResult {
        plan,
        total_cost,
        planning_time,
        execution_time,
        is_analyze,
        warnings,
    }
}

fn parse_plan_lines(lines: &[&str]) -> ExplainNode {
    if lines.is_empty() {
        return ExplainNode {
            node_type: "Empty".to_string(),
            relation_name: None,
            alias: None,
            scan_type: None,
            index_name: None,
            cost: None,
            rows: None,
            width: None,
            actual_rows: None,
            actual_loops: None,
            actual_time: None,
            filter: None,
            sort_key: None,
            sort_method: None,
            join_type: None,
            hash_cond: None,
            merge_cond: None,
            children: Vec::new(),
            raw_line: String::new(),
        };
    }

    let root_line = lines[0].trim();
    let mut root = parse_single_node(root_line);

    let mut children_lines: Vec<Vec<&str>> = Vec::new();
    let mut current_group: Vec<&str> = Vec::new();
    let mut current_depth = i32::MAX;

    for line in lines.iter().skip(1) {
        let depth = indent_depth(line);
        if depth <= current_depth && !current_group.is_empty() {
            children_lines.push(current_group.clone());
            current_group.clear();
        }
        current_group.push(*line);
        current_depth = depth;
    }
    if !current_group.is_empty() {
        children_lines.push(current_group);
    }

    for group in &children_lines {
        let child = parse_plan_lines(group);
        root.children.push(child);
    }

    root
}

fn indent_depth(line: &str) -> i32 {
    let mut depth = 0i32;
    for ch in line.chars() {
        match ch {
            ' ' | '│' | '├' | '└' | '─' => depth += 1,
            _ => break,
        }
    }
    depth / 2
}

fn parse_single_node(line: &str) -> ExplainNode {
    let mut node = ExplainNode {
        node_type: String::new(),
        relation_name: None,
        alias: None,
        scan_type: None,
        index_name: None,
        cost: None,
        rows: None,
        width: None,
        actual_rows: None,
        actual_loops: None,
        actual_time: None,
        filter: None,
        sort_key: None,
        sort_method: None,
        join_type: None,
        hash_cond: None,
        merge_cond: None,
        children: Vec::new(),
        raw_line: line.to_string(),
    };

    if let Some(start) = line.find("cost=") {
        if let Some(end) = line[start..].find(' ') {
            let cost_str = &line[start + 5..start + end];
            let parts: Vec<&str> = cost_str.split("..").collect();
            if parts.len() == 2 {
                node.cost = Some((
                    parts[0].parse().unwrap_or(0.0),
                    parts[1].parse().unwrap_or(0.0),
                ));
            }
        }
    }

    if let Some(start) = line.find("rows=") {
        let remaining = &line[start + 5..];
        if let Some(end) = remaining.find(' ') {
            node.rows = remaining[..end].parse().ok();
        } else {
            node.rows = remaining.parse().ok();
        }
    }

    if let Some(start) = line.find("width=") {
        let remaining = &line[start + 6..];
        if let Some(end) = remaining.find(')') {
            node.width = remaining[..end].parse().ok();
        } else if let Some(end) = remaining.find(' ') {
            node.width = remaining[..end].parse().ok();
        }
    }

    if let Some(start) = line.find("actual time=") {
        let remaining = &line[start + 12..];
        if let Some(end) = remaining.find(')') {
            let time_str = &remaining[..end];
            let parts: Vec<&str> = time_str.split("..").collect();
            if parts.len() == 2 {
                node.actual_time = Some((
                    parts[0].parse().unwrap_or(0.0),
                    parts[1].parse().unwrap_or(0.0),
                ));
            }
        }
    }

    if let Some(start) = line.find("actual rows=") {
        let remaining = &line[start + 12..];
        if let Some(end) = remaining.find(' ') {
            node.actual_rows = remaining[..end].parse().ok();
        }
    }

    if let Some(start) = line.find("loops=") {
        let remaining = &line[start + 6..];
        if let Some(end) = remaining.find(')') {
            node.actual_loops = remaining[..end].parse().ok();
        }
    }

    if let Some(start) = line.find("Filter:") {
        node.filter = Some(line[start + 7..].trim().to_string());
    } else if let Some(start) = line.find("Filter: ") {
        node.filter = Some(line[start + 8..].trim().to_string());
    }

    if let Some(start) = line.find("Sort Key:") {
        let sort_str = line[start + 9..].trim().to_string();
        node.sort_key = Some(sort_str.split(", ").map(|s| s.to_string()).collect());
    }

    if let Some(start) = line.find("Sort Method:") {
        node.sort_method = Some(line[start + 12..].trim().to_string());
    }

    if let Some(start) = line.find("Hash Cond:") {
        node.hash_cond = Some(line[start + 10..].trim().to_string());
    }

    if let Some(start) = line.find("Merge Cond:") {
        node.merge_cond = Some(line[start + 11..].trim().to_string());
    }

    let trimmed = line.trim();
    let scan_types = [
        "Seq Scan", "Index Scan", "Index Only Scan", "Bitmap Heap Scan",
        "Bitmap Index Scan", "Subquery Scan", "Function Scan", "CTE Scan",
        "Tid Scan", "Sample Scan",
    ];
    for scan_type in scan_types {
        if trimmed.contains(scan_type) {
            node.scan_type = Some(scan_type.to_string());
            break;
        }
    }

    if let Some(on_pos) = trimmed.find(" on ") {
        let after_on = &trimmed[on_pos + 4..];
        let table_part = after_on.split_whitespace().next().unwrap_or("");
        if !table_part.is_empty() {
            if let Some(paren) = table_part.find('(') {
                node.relation_name = Some(table_part[..paren].to_string());
                node.alias = Some(table_part[paren + 1..].trim_end_matches(')').to_string());
            } else {
                node.relation_name = Some(table_part.to_string());
            }
        }
    }

    let join_types = ["Hash Join", "Merge Join", "Nested Loop", "Hash Anti Join", "Hash Semi Join"];
    for join_type in join_types {
        if trimmed.contains(join_type) {
            node.join_type = Some(join_type.to_string());
            break;
        }
    }

    if let Some(using_pos) = trimmed.find(" using ") {
        let after_using = &trimmed[using_pos + 7..];
        if let Some(end) = after_using.find('(') {
            node.index_name = Some(after_using[..end].trim().to_string());
        }
    }

    let type_keywords = [
        "Aggregate", "Sort", "Hash", "Hash Join", "Merge Join", "Nested Loop",
        "Limit", "Offset", "Gather", "Gather Merge", "Append", "Merge Append",
        "Unique", "LockRows", "ModifyTable", "Result", "ProjectSet",
        "WindowAgg", "Group", "GroupAggregate", "HashAggregate",
        "Values Scan", "WorkTable Scan", "Named Tuplestore Scan",
    ];
    for keyword in type_keywords {
        if trimmed.starts_with(keyword) || trimmed.contains(&format!("-> {}", keyword)) {
            node.node_type = keyword.to_string();
            break;
        }
    }

    if node.node_type.is_empty() {
        if let Some(scan) = &node.scan_type {
            node.node_type = scan.clone();
        } else if let Some(join) = &node.join_type {
            node.node_type = join.clone();
        } else {
            let first_part = trimmed.split("  ").next().unwrap_or(trimmed);
            let cleaned = first_part
                .trim_start_matches("-> ")
                .split_whitespace()
                .next()
                .unwrap_or("Unknown");
            node.node_type = cleaned.to_string();
        }
    }

    node
}

impl fmt::Display for ExplainNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.node_type)?;
        if let Some(ref rel) = self.relation_name {
            write!(f, " on {}", rel)?;
        }
        if let Some((startup, total)) = self.cost {
            write!(f, " (cost={:.2}..{:.2}", startup, total)?;
            if let Some(rows) = self.rows {
                write!(f, ", rows={:.0}", rows)?;
            }
            write!(f, ")")?;
        }
        Ok(())
    }
}
