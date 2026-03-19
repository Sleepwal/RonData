pub struct QueryEditor {
    pub query: String,
    pub selected_table: Option<String>,
}

impl QueryEditor {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            selected_table: None,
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

    pub fn show(&mut self, ctx: &egui::Context, _ui: &mut egui::Ui) -> Option<String> {
        let mut execute_query = None;

        egui::TopBottomPanel::top("query_toolbar")
            .exact_height(40.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("▶ Execute").clicked() {
                        execute_query = Some(self.query.clone());
                    }
                    if ui.button("🗑 Clear").clicked() {
                        self.clear();
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(8.0))
            .show(ctx, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.query)
                        .code_editor()
                        .desired_rows(10)
                        .lock_focus(true)
                        .desired_width(f32::INFINITY),
                );
            });

        execute_query.filter(|q| !q.trim().is_empty())
    }
}
