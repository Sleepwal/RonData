use crate::core::sql_highlighter::{dangerous_query_description, highlight_sql, is_dangerous_query};

pub struct QueryEditor {
    pub query: String,
    pub selected_table: Option<String>,
    show_confirm_dialog: bool,
    pending_query: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum QueryEditorAction {
    ExecuteQuery(String),
    ExecuteConfirmed(String),
    ExplainQuery(String),
    ExplainAnalyzeQuery(String),
}

impl QueryEditor {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            selected_table: None,
            show_confirm_dialog: false,
            pending_query: None,
        }
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
    }

    pub fn get_query(&self) -> &str {
        &self.query
    }

    pub fn get_query_mut(&mut self) -> &mut String {
        &mut self.query
    }

    pub fn clear(&mut self) {
        self.query.clear();
    }

    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) -> Option<QueryEditorAction> {
        let mut action = None;

        ui.horizontal(|ui| {
            if ui.button("▶ Execute (Ctrl+Enter)").clicked()
                && !self.query.trim().is_empty()
            {
                if is_dangerous_query(&self.query) {
                    self.show_confirm_dialog = true;
                    self.pending_query = Some(self.query.clone());
                } else {
                    action = Some(QueryEditorAction::ExecuteQuery(self.query.clone()));
                }
            }
            if ui.button("📊 Explain (F7)").clicked()
                && !self.query.trim().is_empty()
            {
                action = Some(QueryEditorAction::ExplainQuery(self.query.clone()));
            }
            if ui.button("📊 Explain Analyze (F8)").clicked()
                && !self.query.trim().is_empty()
            {
                action = Some(QueryEditorAction::ExplainAnalyzeQuery(self.query.clone()));
            }
            if ui.button("🗑 Clear").clicked() {
                self.clear();
            }

            ui.separator();

            let line_count = self.query.lines().count();
            let char_count = self.query.len();
            ui.label(
                egui::RichText::new(format!("{} lines, {} chars", line_count, char_count))
                    .weak()
                    .small(),
            );
        });

        ui.separator();

        let response = ui.add(
            egui::TextEdit::multiline(&mut self.query)
                .layouter(&mut move |ui: &egui::Ui, text: &str, wrap_width: f32| {
                    let mut layout_job = highlight_sql(text, ui.visuals().dark_mode);
                    layout_job.wrap = egui::text::TextWrapping::wrap_at_width(wrap_width);
                    ui.fonts(|f| f.layout_job(layout_job))
                })
                .desired_rows(10)
                .lock_focus(true)
                .desired_width(f32::INFINITY),
        );

        if response.has_focus() {
            ctx.input(|input| {
                if input.modifiers.ctrl
                    && input.key_pressed(egui::Key::Enter)
                    && !self.query.trim().is_empty()
                {
                    if is_dangerous_query(&self.query) {
                        self.show_confirm_dialog = true;
                        self.pending_query = Some(self.query.clone());
                    } else {
                        action = Some(QueryEditorAction::ExecuteQuery(self.query.clone()));
                    }
                }
                if input.key_pressed(egui::Key::F7) && !self.query.trim().is_empty() {
                    action = Some(QueryEditorAction::ExplainQuery(self.query.clone()));
                }
                if input.key_pressed(egui::Key::F8) && !self.query.trim().is_empty() {
                    action = Some(QueryEditorAction::ExplainAnalyzeQuery(self.query.clone()));
                }
            });
        }

        if self.show_confirm_dialog
            && let Some(ref query) = self.pending_query {
                let mut confirmed = false;
                let mut cancelled = false;

                egui::Window::new("⚠ Confirm Dangerous Query")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.vertical(|ui| {
                            if let Some(desc) = dangerous_query_description(query) {
                                ui.colored_label(
                                    egui::Color32::from_rgb(255, 180, 0),
                                    format!("⚠ Warning: {}", desc),
                                );
                            }
                            ui.add_space(8.0);
                            ui.label("Query:");
                            ui.add_space(4.0);
                            egui::ScrollArea::vertical()
                                .max_height(150.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::TextEdit::multiline(&mut query.as_str())
                                            .code_editor()
                                            .desired_width(f32::INFINITY)
                                            .interactive(false),
                                    );
                                });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    egui::Color32::from_rgb(255, 100, 100),
                                    "Are you sure you want to execute this query?",
                                );
                            });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui.button("✗ Cancel").clicked() {
                                    cancelled = true;
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.colored_label(egui::Color32::RED, "▶ Execute Anyway");
                                    if ui.button("▶ Execute Anyway").clicked() {
                                        confirmed = true;
                                    }
                                });
                            });
                        });
                    });

                if confirmed {
                    self.show_confirm_dialog = false;
                    action = Some(QueryEditorAction::ExecuteConfirmed(
                        self.pending_query.take().unwrap_or_default(),
                    ));
                }
                if cancelled {
                    self.show_confirm_dialog = false;
                    self.pending_query = None;
                }
        }

        action
    }
}
