use crate::model::query_result::{ColumnInfo, QueryResultSet, Row};
use egui_extras::{Column, TableBuilder};

#[derive(Debug, Clone, Copy, PartialEq)]
enum SortDirection {
    Ascending,
    Descending,
}

#[derive(Debug, Clone)]
pub enum TableAction {
    CellEdited(usize, usize, String),
    RowDeleted(usize),
    NewRow,
    CommitChanges,
    RollbackChanges,
    CopyCell(String),
    CopyRow { values: Vec<String>, format: CopyFormat },
    ExportPage(ExportFormat),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CopyFormat {
    TabSeparated,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExportFormat {
    Csv,
    Json,
}

pub struct ResultTable {
    editing_cell: Option<(usize, usize)>,
    edit_value: String,
    page_size: usize,
    current_page: usize,
    sort_column: Option<usize>,
    sort_direction: SortDirection,
}

impl ResultTable {
    pub fn new() -> Self {
        Self {
            editing_cell: None,
            edit_value: String::new(),
            page_size: 100,
            current_page: 0,
            sort_column: None,
            sort_direction: SortDirection::Ascending,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, result: &mut QueryResultSet) -> Option<TableAction> {
        let mut action = None;

        match &mut result.result_type {
            crate::model::query_result::QueryResultType::Select {
                columns,
                rows,
                total_rows,
            } => {
                self.show_select_result(ui, columns, rows, *total_rows, &mut action);
            }
            crate::model::query_result::QueryResultType::Insert { rows_affected } => {
                ui.label(format!(
                    "✓ Insert completed. {} row(s) affected.",
                    rows_affected
                ));
            }
            crate::model::query_result::QueryResultType::Update { rows_affected } => {
                ui.label(format!(
                    "✓ Update completed. {} row(s) affected.",
                    rows_affected
                ));
            }
            crate::model::query_result::QueryResultType::Delete { rows_affected } => {
                ui.label(format!(
                    "✓ Delete completed. {} row(s) affected.",
                    rows_affected
                ));
            }
            crate::model::query_result::QueryResultType::Ddl { command, success } => {
                if *success {
                    ui.label(format!("✓ DDL command executed successfully: {}", command));
                } else {
                    ui.label(format!("✗ DDL command failed: {}", command));
                }
            }
        }

        action
    }

    fn show_select_result(
        &mut self,
        ui: &mut egui::Ui,
        columns: &[ColumnInfo],
        rows: &mut [Row],
        total_rows: usize,
        action: &mut Option<TableAction>,
    ) {
        let total_pages = if total_rows == 0 { 1 } else { (total_rows - 1) / self.page_size + 1 };
        let start_idx = self.current_page * self.page_size;
        let end_idx = (start_idx + self.page_size).min(total_rows);

        ui.horizontal(|ui| {
            ui.label(format!(
                "Showing {}-{} of {} rows | Page {} of {}",
                if total_rows == 0 { 0 } else { start_idx + 1 },
                end_idx,
                total_rows,
                self.current_page + 1,
                total_pages
            ));
            ui.separator();
            if ui.button("◀ Previous").clicked() && self.current_page > 0 {
                self.current_page -= 1;
            }
            if ui.button("Next ▶").clicked() && self.current_page < total_pages - 1 {
                self.current_page += 1;
            }
            ui.separator();

            if ui.button("📄 Export CSV").clicked() {
                *action = Some(TableAction::ExportPage(ExportFormat::Csv));
            }
            if ui.button("📋 Export JSON").clicked() {
                *action = Some(TableAction::ExportPage(ExportFormat::Json));
            }
        });

        ui.separator();

        let text_height = egui::TextStyle::Body.resolve(ui.style()).size;

        let mut sorted_indices: Vec<usize> = (start_idx..end_idx).collect();
        if let Some(col_idx) = self.sort_column {
            let dir = self.sort_direction;
            sorted_indices.sort_by(|&a, &b| {
                let va = &rows[a].values.get(col_idx);
                let vb = &rows[b].values.get(col_idx);
                let cmp = compare_cell_values(*va, *vb);
                match dir {
                    SortDirection::Ascending => cmp,
                    SortDirection::Descending => cmp.reverse(),
                }
            });
        }

        TableBuilder::new(ui)
            .columns(Column::auto().at_least(100.0).resizable(true), columns.len())
            .header(20.0, |mut header| {
                for (col_idx, col) in columns.iter().enumerate() {
                    header.col(|ui| {
                        let sort_indicator = if self.sort_column == Some(col_idx) {
                            match self.sort_direction {
                                SortDirection::Ascending => " ▲",
                                SortDirection::Descending => " ▼",
                            }
                        } else {
                            ""
                        };
                        let label = format!("{}{}", col.name, sort_indicator);
                        let response = ui.heading(&label);
                        if response.clicked() {
                            if self.sort_column == Some(col_idx) {
                                self.sort_direction = match self.sort_direction {
                                    SortDirection::Ascending => SortDirection::Descending,
                                    SortDirection::Descending => SortDirection::Ascending,
                                };
                            } else {
                                self.sort_column = Some(col_idx);
                                self.sort_direction = SortDirection::Ascending;
                            }
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(text_height + 4.0, sorted_indices.len(), |mut row| {
                    let sorted_row_idx = sorted_indices[row.index()];
                    let row_idx = sorted_row_idx;
                    let row_data = &rows[row_idx];

                    for (col_idx, value) in row_data.values.iter().enumerate() {
                        row.col(|ui| {
                            let is_editing = matches!(self.editing_cell, Some((r, c)) if r == row_idx && c == col_idx);

                            if is_editing {
                                ui.text_edit_singleline(&mut self.edit_value);
                                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    *action = Some(TableAction::CellEdited(row_idx, col_idx, self.edit_value.clone()));
                                    self.editing_cell = None;
                                }
                                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                    self.editing_cell = None;
                                }
                            } else {
                                let text = value.to_string();
                                let response = ui.selectable_label(false, &text);

                                response.context_menu(|ui| {
                                    if ui.button("Copy cell value").clicked() {
                                        *action = Some(TableAction::CopyCell(text.clone()));
                                        ui.close_menu();
                                    }
                                    if ui.button("Copy row (Tab-separated)").clicked() {
                                        let values: Vec<String> = row_data.values.iter().map(|v| v.to_string()).collect();
                                        *action = Some(TableAction::CopyRow { values, format: CopyFormat::TabSeparated });
                                        ui.close_menu();
                                    }
                                    if ui.button("Copy row (JSON)").clicked() {
                                        let values: Vec<String> = row_data.values.iter().map(|v| v.to_string()).collect();
                                        *action = Some(TableAction::CopyRow { values, format: CopyFormat::Json });
                                        ui.close_menu();
                                    }
                                });

                                if response.double_clicked() {
                                    self.editing_cell = Some((row_idx, col_idx));
                                    self.edit_value = value.to_string();
                                }
                            }
                        });
                    }
                });
            });
    }

    pub fn reset_page(&mut self) {
        self.current_page = 0;
    }
}

fn compare_cell_values(a: Option<&crate::model::cell_value::CellValue>, b: Option<&crate::model::cell_value::CellValue>) -> std::cmp::Ordering {
    use crate::model::cell_value::CellValue;
    use std::cmp::Ordering;

    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, _) => Ordering::Less,
        (_, None) => Ordering::Greater,
        (Some(CellValue::Null), Some(CellValue::Null)) => Ordering::Equal,
        (Some(CellValue::Null), _) => Ordering::Less,
        (_, Some(CellValue::Null)) => Ordering::Greater,
        (Some(CellValue::Int(a)), Some(CellValue::Int(b))) => a.cmp(b),
        (Some(CellValue::BigInt(a)), Some(CellValue::BigInt(b))) => a.cmp(b),
        (Some(CellValue::Float(a)), Some(CellValue::Float(b))) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
        (Some(CellValue::Text(a)), Some(CellValue::Text(b))) => a.cmp(b),
        (Some(CellValue::Bool(a)), Some(CellValue::Bool(b))) => a.cmp(b),
        (Some(a), Some(b)) => a.to_string().cmp(&b.to_string()),
    }
}

pub fn export_result_to_csv(result: &QueryResultSet) -> Option<String> {
    if let crate::model::query_result::QueryResultType::Select { columns, rows, .. } = &result.result_type {
        let mut csv = String::new();
        let headers: Vec<&str> = columns.iter().map(|c| c.name.as_str()).collect();
        csv.push_str(&headers.join(","));
        csv.push('\n');

        for row in rows {
            let values: Vec<String> = row.values.iter().map(|v| {
                let s = v.to_string();
                if s.contains(',') || s.contains('"') || s.contains('\n') {
                    format!("\"{}\"", s.replace('"', "\"\""))
                } else {
                    s
                }
            }).collect();
            csv.push_str(&values.join(","));
            csv.push('\n');
        }

        Some(csv)
    } else {
        None
    }
}

pub fn export_result_to_json(result: &QueryResultSet) -> Option<String> {
    if let crate::model::query_result::QueryResultType::Select { columns, rows, .. } = &result.result_type {
        let mut json_rows = Vec::new();
        for row in rows {
            let mut obj_parts = Vec::new();
            for (col, value) in columns.iter().zip(row.values.iter()) {
                let val_str = match value {
                    crate::model::cell_value::CellValue::Null => "null".to_string(),
                    crate::model::cell_value::CellValue::Bool(b) => b.to_string(),
                    crate::model::cell_value::CellValue::Int(i) => i.to_string(),
                    crate::model::cell_value::CellValue::BigInt(i) => i.to_string(),
                    crate::model::cell_value::CellValue::Float(f) => f.to_string(),
                    _ => format!("\"{}\"", value.to_string().replace('\\', "\\\\").replace('"', "\\\"")),
                };
                obj_parts.push(format!("\"{}\": {}", col.name, val_str));
            }
            json_rows.push(format!("{{{}}}", obj_parts.join(", ")));
        }
        Some(format!("[\n{}\n]", json_rows.join(",\n")))
    } else {
        None
    }
}
