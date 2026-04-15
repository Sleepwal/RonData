use crate::core::exporter::{ExportFormat, ExportOptions, export_result};
use crate::model::query_result::{QueryResultSet, QueryResultType};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExportDialogAction {
    ExportToClipboard,
    Cancel,
}

pub struct ExportDialog {
    pub visible: bool,
    pub format: ExportFormat,
    pub include_headers: bool,
    pub csv_delimiter: char,
    pub table_name: String,
}

impl ExportDialog {
    pub fn new() -> Self {
        Self {
            visible: false,
            format: ExportFormat::Csv,
            include_headers: true,
            csv_delimiter: ',',
            table_name: "exported_table".to_string(),
        }
    }

    pub fn open(&mut self) {
        self.visible = true;
    }

    pub fn show(&mut self, ctx: &egui::Context, result: &QueryResultSet) -> Option<ExportDialogAction> {
        if !self.visible {
            return None;
        }

        let mut action = None;
        let mut visible = self.visible;

        egui::Window::new("Export Data")
            .open(&mut visible)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_min_width(400.0);

                ui.vertical(|ui| {
                    ui.heading("Export Format");
                    ui.separator();

                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.format, ExportFormat::Csv, "CSV");
                        ui.selectable_value(&mut self.format, ExportFormat::Json, "JSON");
                        ui.selectable_value(&mut self.format, ExportFormat::SqlInsert, "SQL INSERT");
                    });

                    ui.add_space(8.0);

                    match self.format {
                        ExportFormat::Csv => {
                            ui.checkbox(&mut self.include_headers, "Include column headers");
                            ui.horizontal(|ui| {
                                ui.label("Delimiter:");
                                let delim_options = [(',', "Comma (,)"), ('\t', "Tab"), (';', "Semicolon (;)"), ('|', "Pipe (|)")];
                                for (ch, label) in delim_options {
                                    if ui.selectable_label(self.csv_delimiter == ch, label).clicked() {
                                        self.csv_delimiter = ch;
                                    }
                                }
                            });
                        }
                        ExportFormat::Json => {
                            ui.label("Export as JSON array of objects");
                        }
                        ExportFormat::SqlInsert => {
                            ui.horizontal(|ui| {
                                ui.label("Table name:");
                                ui.text_edit_singleline(&mut self.table_name);
                            });
                        }
                    }

                    ui.add_space(8.0);
                    ui.separator();

                    if let QueryResultType::Select { total_rows, .. } = &result.result_type {
                        ui.label(format!("Rows to export: {}", total_rows));
                    }

                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            action = Some(ExportDialogAction::Cancel);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("📋 Copy to Clipboard").clicked() {
                                action = Some(ExportDialogAction::ExportToClipboard);
                            }
                        });
                    });
                });
            });

        self.visible = visible;
        action
    }

    pub fn build_options(&self) -> ExportOptions {
        ExportOptions {
            format: self.format,
            include_headers: self.include_headers,
            csv_delimiter: self.csv_delimiter,
            table_name: self.table_name.clone(),
        }
    }

    pub fn perform_export(&self, result: &QueryResultSet) -> Result<String, String> {
        let options = self.build_options();
        export_result(result, &options)
    }
}
