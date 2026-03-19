use crate::model::query_result::{ColumnInfo, QueryResultSet, Row};
use egui_extras::{Column, TableBuilder};

pub struct ResultTable {
    editing_cell: Option<(usize, usize)>,
    edit_value: String,
    page_size: usize,
    current_page: usize,
}

impl ResultTable {
    pub fn new() -> Self {
        Self {
            editing_cell: None,
            edit_value: String::new(),
            page_size: 100,
            current_page: 0,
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
        let total_pages = (total_rows / self.page_size) + 1;
        let start_idx = self.current_page * self.page_size;
        let end_idx = (start_idx + self.page_size).min(total_rows);

        ui.horizontal(|ui| {
            ui.label(format!(
                "Total rows: {} | Page {} of {}",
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
        });

        ui.separator();

        let text_height = egui::TextStyle::Body.resolve(ui.style()).size;

        TableBuilder::new(ui)
            .columns(Column::auto().at_least(100.0), columns.len())
            .header(20.0, |mut header| {
                for col in columns {
                    header.col(|ui| {
                        ui.heading(&col.name);
                    });
                }
            })
            .body(|body| {
                let page_rows = &rows[start_idx..end_idx];
                body.rows(text_height + 4.0, page_rows.len(), |mut row| {
                    let row_idx = start_idx + row.index();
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
                                let response = ui.selectable_label(false, text);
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

#[derive(Debug, Clone)]
pub enum TableAction {
    CellEdited(usize, usize, String),
    RowDeleted(usize),
    NewRow,
    CommitChanges,
    RollbackChanges,
}
