use crate::core::importer::{ImportFormat, ImportOptions, preview_file};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImportStep {
    SelectFile,
    Preview,
    Options,
    Executing,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImportDialogAction {
    Import { file_path: String, options: ImportOptions },
    Cancel,
}

pub struct ImportDialog {
    pub visible: bool,
    pub step: ImportStep,
    pub file_path: String,
    pub format: ImportFormat,
    pub target_table: String,
    pub target_schema: String,
    pub has_header: bool,
    pub csv_delimiter: char,
    pub batch_size: usize,
    pub use_transaction: bool,
    pub preview_data: Vec<Vec<String>>,
    pub preview_headers: Vec<String>,
    pub status_message: String,
    pub rows_imported: usize,
    pub error_message: Option<String>,
}

impl ImportDialog {
    pub fn new() -> Self {
        Self {
            visible: false,
            step: ImportStep::SelectFile,
            file_path: String::new(),
            format: ImportFormat::Csv,
            target_table: String::new(),
            target_schema: "public".to_string(),
            has_header: true,
            csv_delimiter: ',',
            batch_size: 100,
            use_transaction: true,
            preview_data: Vec::new(),
            preview_headers: Vec::new(),
            status_message: String::new(),
            rows_imported: 0,
            error_message: None,
        }
    }

    pub fn open(&mut self) {
        self.visible = true;
        self.step = ImportStep::SelectFile;
        self.file_path.clear();
        self.target_table.clear();
        self.preview_data.clear();
        self.preview_headers.clear();
        self.status_message.clear();
        self.rows_imported = 0;
        self.error_message = None;
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Option<ImportDialogAction> {
        if !self.visible {
            return None;
        }

        let mut action = None;
        let mut visible = self.visible;

        egui::Window::new("Import Data")
            .open(&mut visible)
            .resizable(true)
            .default_size([500.0, 400.0])
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    self.show_step_indicator(ui);
                    ui.separator();

                    match self.step {
                        ImportStep::SelectFile => self.show_select_file_step(ui, &mut action),
                        ImportStep::Preview => self.show_preview_step(ui, &mut action),
                        ImportStep::Options => self.show_options_step(ui, &mut action),
                        ImportStep::Executing => self.show_executing_step(ui),
                    }
                });
            });

        self.visible = visible;
        action
    }

    fn show_step_indicator(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let steps = ["1. Select File", "2. Preview", "3. Options", "4. Execute"];
            for (i, step) in steps.iter().enumerate() {
                let current = match self.step {
                    ImportStep::SelectFile => 0,
                    ImportStep::Preview => 1,
                    ImportStep::Options => 2,
                    ImportStep::Executing => 3,
                };
                let is_current = i == current;
                let is_done = i < current;
                let label = if is_done {
                    format!("✓ {}", step)
                } else if is_current {
                    format!("► {}", step)
                } else {
                    format!("  {}", step)
                };
                let color = if is_done {
                    egui::Color32::from_rgb(100, 180, 100)
                } else if is_current {
                    egui::Color32::from_rgb(100, 150, 220)
                } else {
                    egui::Color32::GRAY
                };
                ui.label(egui::RichText::new(label).color(color).strong());
                if i < 3 {
                    ui.label("→");
                }
            }
        });
    }

    fn show_select_file_step(&mut self, ui: &mut egui::Ui, action: &mut Option<ImportDialogAction>) {
        ui.heading("Select File");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("File path:");
            ui.text_edit_singleline(&mut self.file_path);
        });

        ui.add_space(8.0);
        ui.label("File format:");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.format, ImportFormat::Csv, "CSV");
            ui.selectable_value(&mut self.format, ImportFormat::Json, "JSON");
            ui.selectable_value(&mut self.format, ImportFormat::SqlFile, "SQL File");
        });

        ui.add_space(8.0);

        if self.format == ImportFormat::Csv {
            ui.checkbox(&mut self.has_header, "First row contains headers");
            ui.horizontal(|ui| {
                ui.label("Delimiter:");
                for (ch, label) in [(',', "Comma"), ('\t', "Tab"), (';', "Semicolon")] {
                    if ui.selectable_label(self.csv_delimiter == ch, label).clicked() {
                        self.csv_delimiter = ch;
                    }
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Target table:");
            ui.text_edit_singleline(&mut self.target_table);
        });
        ui.horizontal(|ui| {
            ui.label("Target schema:");
            ui.text_edit_singleline(&mut self.target_schema);
        });

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                self.visible = false;
                *action = Some(ImportDialogAction::Cancel);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Next →").clicked()
                    && !self.file_path.is_empty()
                    && !self.target_table.is_empty()
                {
                    self.step = ImportStep::Preview;
                    self.load_preview();
                }
            });
        });
    }

    fn show_preview_step(&mut self, ui: &mut egui::Ui, action: &mut Option<ImportDialogAction>) {
        ui.heading("Data Preview");
        ui.add_space(8.0);

        if self.preview_headers.is_empty() && self.preview_data.is_empty() {
            ui.label("No preview data available. Check file path and format.");
        } else {
            egui_extras::TableBuilder::new(ui)
                .columns(egui_extras::Column::auto().at_least(80.0), self.preview_headers.len().max(1))
                .header(20.0, |mut header| {
                    for h in &self.preview_headers {
                        header.col(|ui| {
                            ui.heading(h);
                        });
                    }
                })
                .body(|body| {
                    body.rows(18.0, self.preview_data.len(), |mut row| {
                        if let Some(row_data) = self.preview_data.get(row.index()) {
                            for cell in row_data {
                                row.col(|ui| {
                                    ui.label(cell);
                                });
                            }
                        }
                    });
                });

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("Showing first {} rows", self.preview_data.len()))
                    .weak()
                    .small(),
            );
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("← Back").clicked() {
                self.step = ImportStep::SelectFile;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Next →").clicked() {
                    self.step = ImportStep::Options;
                }
            });
        });
    }

    fn show_options_step(&mut self, ui: &mut egui::Ui, action: &mut Option<ImportDialogAction>) {
        ui.heading("Import Options");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Batch size:");
            ui.add(egui::DragValue::new(&mut self.batch_size).range(1..=10000));
            ui.label("rows per batch");
        });

        ui.checkbox(&mut self.use_transaction, "Use transaction (rollback on error)");

        ui.add_space(8.0);
        ui.label(egui::RichText::new("Summary:").strong());
        ui.label(format!("File: {}", self.file_path));
        ui.label(format!("Format: {:?}", self.format));
        ui.label(format!("Target: {}.{}", self.target_schema, self.target_table));

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("← Back").clicked() {
                self.step = ImportStep::Preview;
            }
            if ui.button("Cancel").clicked() {
                self.visible = false;
                *action = Some(ImportDialogAction::Cancel);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("▶ Start Import").clicked() {
                    let options = self.build_options();
                    *action = Some(ImportDialogAction::Import {
                        file_path: self.file_path.clone(),
                        options,
                    });
                    self.step = ImportStep::Executing;
                }
            });
        });
    }

    fn show_executing_step(&mut self, ui: &mut egui::Ui) {
        ui.heading("Importing...");
        ui.add_space(8.0);

        if let Some(ref err) = self.error_message {
            ui.colored_label(egui::Color32::RED, format!("Error: {}", err));
        } else if self.rows_imported > 0 {
            ui.label(format!("Rows imported: {}", self.rows_imported));
        } else {
            ui.add(egui::widgets::Spinner::new().size(32.0));
            ui.label(&self.status_message);
        }

        ui.add_space(12.0);
        if self.error_message.is_some() || self.rows_imported > 0 {
            if ui.button("Close").clicked() {
                self.visible = false;
            }
        }
    }

    fn load_preview(&mut self) {
        match preview_file(&self.file_path, self.format, self.has_header, self.csv_delimiter) {
            Ok((headers, rows)) => {
                self.preview_headers = headers;
                self.preview_data = rows;
            }
            Err(e) => {
                self.preview_headers = vec!["Error".to_string()];
                self.preview_data = vec![vec![e]];
            }
        }
    }

    fn build_options(&self) -> ImportOptions {
        ImportOptions {
            format: self.format,
            target_schema: self.target_schema.clone(),
            target_table: self.target_table.clone(),
            has_header: self.has_header,
            csv_delimiter: self.csv_delimiter,
            batch_size: self.batch_size,
            use_transaction: self.use_transaction,
        }
    }
}
