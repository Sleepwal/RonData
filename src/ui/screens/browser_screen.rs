use crate::model::query_result::QueryResultSet;
use crate::model::schema::SchemaTree;
use crate::ui::components::query_editor::QueryEditor;
use crate::ui::components::result_table::ResultTable;
use crate::ui::components::schema_tree::{SchemaTreeView, TreeAction};

pub struct BrowserScreen {
    schema_tree: SchemaTreeView,
    query_editor: QueryEditor,
    result_table: ResultTable,
    current_query: Option<String>,
    status_message: String,
    show_executing: bool,
}

#[derive(Debug, Clone)]
pub enum BrowserScreenAction {
    ExecuteQuery(String),
    Disconnect,
    RefreshSchema,
}

impl BrowserScreen {
    pub fn new() -> Self {
        Self {
            schema_tree: SchemaTreeView::new(),
            query_editor: QueryEditor::new(),
            result_table: ResultTable::new(),
            current_query: None,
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

                ui.add(
                    egui::TextEdit::multiline(self.query_editor.get_query_mut())
                        .code_editor()
                        .desired_rows(10)
                        .desired_width(f32::INFINITY),
                );
            });

            ui.separator();

            ui.vertical(|ui| {
                ui.heading("Results");
                ui.separator();

                if let Some(result) = query_result {
                    self.result_table.show(ui, result);
                } else {
                    ui.label("Execute a query to see results");
                }
            });
        });

        action
    }
}
