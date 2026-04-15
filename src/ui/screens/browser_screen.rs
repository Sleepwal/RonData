use crate::model::query_history::QueryHistory;
use crate::model::query_result::QueryResultSet;
use crate::model::schema::SchemaTree;
use crate::ui::components::query_editor::{QueryEditor, QueryEditorAction};
use crate::ui::components::query_history_panel::{HistoryAction, QueryHistoryPanel};
use crate::ui::components::result_table::{export_result_to_csv, export_result_to_json, CopyFormat, ExportFormat, ResultTable, TableAction};
use crate::ui::components::schema_tree::{SchemaTreeView, TreeAction};

pub struct BrowserScreen {
    schema_tree: SchemaTreeView,
    query_editor: QueryEditor,
    result_table: ResultTable,
    history_panel: QueryHistoryPanel,
    query_history: QueryHistory,
    show_history_panel: bool,
    status_message: String,
    show_executing: bool,
}

#[derive(Debug, Clone)]
pub enum BrowserScreenAction {
    ExecuteQuery(String),
    Disconnect,
    RefreshSchema,
    SaveQueryHistory {
        query: String,
        execution_time_ms: u128,
        rows_affected: usize,
    },
    LoadQueryHistory,
    DeleteQueryHistoryEntry(uuid::Uuid),
    ToggleQueryHistoryFavorite(uuid::Uuid),
    ClearQueryHistory,
}

impl BrowserScreen {
    pub fn new() -> Self {
        Self {
            schema_tree: SchemaTreeView::new(),
            query_editor: QueryEditor::new(),
            result_table: ResultTable::new(),
            history_panel: QueryHistoryPanel::new(),
            query_history: QueryHistory::new(500),
            show_history_panel: false,
            status_message: String::new(),
            show_executing: false,
        }
    }

    pub fn set_executing(&mut self, executing: bool) {
        self.show_executing = executing;
        if executing {
            self.status_message = "Executing...".to_string();
        }
    }

    pub fn set_status(&mut self, message: String) {
        self.status_message = message;
        self.show_executing = false;
    }

    pub fn set_query_history(&mut self, history: QueryHistory) {
        self.query_history = history;
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        schema_tree: &SchemaTree,
        query_result: &mut Option<QueryResultSet>,
        connected_config_name: &str,
    ) -> Option<BrowserScreenAction> {
        let mut action = None;

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Connected: {}", connected_config_name));
                ui.separator();
                if ui.button("🔌 Disconnect").clicked() {
                    action = Some(BrowserScreenAction::Disconnect);
                }
                ui.separator();
                if ui.button("🔄 Refresh Schema").clicked() {
                    action = Some(BrowserScreenAction::RefreshSchema);
                }
                ui.separator();
                if ui.button("▶ Execute").clicked() {
                    let query = self.query_editor.get_query().to_string();
                    if !query.trim().is_empty() {
                        action = Some(BrowserScreenAction::ExecuteQuery(query));
                    }
                }
                ui.separator();
                let history_icon = if self.show_history_panel { "📜 Hide History" } else { "📜 History" };
                if ui.button(history_icon).clicked() {
                    self.show_history_panel = !self.show_history_panel;
                }
            });
        });

        egui::SidePanel::left("schema_panel")
            .resizable(true)
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.heading("Database Schema");
                ui.separator();

                if let Some(tree_action) = self.schema_tree.show(ui, schema_tree) {
                    match tree_action {
                        TreeAction::SelectTable(schema, table) => {
                            let query =
                                format!("SELECT * FROM \"{}\".\"{}\" LIMIT 100", schema, table);
                            self.query_editor.set_query(query.clone());
                            action = Some(BrowserScreenAction::ExecuteQuery(query));
                        }
                        TreeAction::SelectView(schema, view) => {
                            let query =
                                format!("SELECT * FROM \"{}\".\"{}\" LIMIT 100", schema, view);
                            self.query_editor.set_query(query.clone());
                            action = Some(BrowserScreenAction::ExecuteQuery(query));
                        }
                        TreeAction::ShowStructure(schema, table) => {
                            let query = format!(
                                "SELECT column_name, data_type, is_nullable, column_default\n\
                                 FROM information_schema.columns\n\
                                 WHERE table_schema = '{}' AND table_name = '{}'\n\
                                 ORDER BY ordinal_position",
                                schema, table
                            );
                            self.query_editor.set_query(query.clone());
                            action = Some(BrowserScreenAction::ExecuteQuery(query));
                        }
                    }
                }
            });

        if self.show_history_panel {
            egui::SidePanel::right("history_panel")
                .resizable(true)
                .default_width(300.0)
                .min_width(200.0)
                .show(ctx, |ui| {
                    ui.heading("Query History");
                    ui.separator();

                    if let Some(history_action) = self.history_panel.show(ui, &self.query_history) {
                        match history_action {
                            HistoryAction::LoadQuery(query) => {
                                self.query_editor.set_query(query);
                            }
                            HistoryAction::DeleteEntry(id) => {
                                action = Some(BrowserScreenAction::DeleteQueryHistoryEntry(id));
                            }
                            HistoryAction::ToggleFavorite(id) => {
                                action = Some(BrowserScreenAction::ToggleQueryHistoryFavorite(id));
                            }
                            HistoryAction::ClearNonFavorites => {
                                action = Some(BrowserScreenAction::ClearQueryHistory);
                            }
                        }
                    }
                });
        }

        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(25.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if self.show_executing {
                        ui.add(egui::widgets::Spinner::new().size(14.0));
                    }
                    ui.label(&self.status_message);
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.set_height(ui.available_height() * 0.4);
                ui.heading("SQL Query");
                ui.separator();

                if let Some(editor_action) = self.query_editor.show(ui, ctx) {
                    match editor_action {
                        QueryEditorAction::ExecuteQuery(query) => {
                            action = Some(BrowserScreenAction::ExecuteQuery(query));
                        }
                        QueryEditorAction::ExecuteConfirmed(query) => {
                            action = Some(BrowserScreenAction::ExecuteQuery(query));
                        }
                    }
                }
            });

            ui.separator();

            ui.vertical(|ui| {
                ui.heading("Results");
                ui.separator();

                if let Some(result) = query_result {
                    if let Some(table_action) = self.result_table.show(ui, result) {
                        match table_action {
                            TableAction::CopyCell(value) => {
                                ui.output_mut(|o| o.copied_text = value);
                            }
                            TableAction::CopyRow { values, format } => {
                                let text = match format {
                                    CopyFormat::TabSeparated => values.join("\t"),
                                    CopyFormat::Json => {
                                        let parts: Vec<String> = values
                                            .iter()
                                            .enumerate()
                                            .map(|(i, v)| format!("\"col_{}\": \"{}\"", i, v.replace('"', "\\\"")))
                                            .collect();
                                        format!("{{{}}}", parts.join(", "))
                                    }
                                };
                                ui.output_mut(|o| o.copied_text = text);
                            }
                            TableAction::ExportPage(export_format) => {
                                let exported = match export_format {
                                    ExportFormat::Csv => export_result_to_csv(result),
                                    ExportFormat::Json => export_result_to_json(result),
                                };
                                if let Some(content) = exported {
                                    ui.output_mut(|o| o.copied_text = content);
                                    self.status_message = format!("Exported as {:?} to clipboard", export_format);
                                }
                            }
                            _ => {}
                        }
                    }
                } else {
                    ui.label("Execute a query to see results");
                }
            });
        });

        action
    }
}
