use crate::model::connection_config::ConnectionConfig;

pub struct ConnectionDialog {
    pub is_open: bool,
    pub is_new: bool,
    pub config: ConnectionConfig,
    pub temp_password: String,
    pub pending_action: Option<DialogAction>,
    should_close: bool,
}

impl ConnectionDialog {
    pub fn new() -> Self {
        Self {
            is_open: false,
            is_new: true,
            config: ConnectionConfig::default(),
            temp_password: String::new(),
            pending_action: None,
            should_close: false,
        }
    }

    pub fn open_new(&mut self) {
        self.config = ConnectionConfig::default();
        self.temp_password.clear();
        self.is_new = true;
        self.is_open = true;
        self.pending_action = None;
        self.should_close = false;
    }

    pub fn open_edit(&mut self, config: &ConnectionConfig) {
        self.config = config.clone();
        self.temp_password = config.password.clone().unwrap_or_default();
        self.is_new = false;
        self.is_open = true;
        self.pending_action = None;
        self.should_close = false;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn get_config(&self) -> ConnectionConfig {
        let mut config = self.config.clone();
        if !self.temp_password.is_empty() {
            config.password = Some(self.temp_password.clone());
        }
        config
    }

    pub fn take_action(&mut self) -> Option<DialogAction> {
        self.pending_action.take()
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.is_open {
            return;
        }

        let title = if self.is_new {
            "New Connection"
        } else {
            "Edit Connection"
        };
        self.should_close = false;

        let mut is_open = self.is_open;
        egui::Window::new(title)
            .open(&mut is_open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(350.0);

                egui::Grid::new("connection_form")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut self.config.name);
                        ui.end_row();

                        ui.label("Host:");
                        ui.text_edit_singleline(&mut self.config.host);
                        ui.end_row();

                        ui.label("Port:");
                        ui.add(egui::DragValue::new(&mut self.config.port).range(1..=65535));
                        ui.end_row();

                        ui.label("Database:");
                        ui.text_edit_singleline(&mut self.config.database);
                        ui.end_row();

                        ui.label("Username:");
                        ui.text_edit_singleline(&mut self.config.username);
                        ui.end_row();

                        ui.label("Password:");
                        ui.add(egui::TextEdit::singleline(&mut self.temp_password).password(true));
                        ui.end_row();

                        ui.label("Save Password:");
                        ui.checkbox(&mut self.config.save_password, "");
                        ui.end_row();

                        ui.label("Use SSL:");
                        ui.checkbox(&mut self.config.use_ssl, "");
                        ui.end_row();
                    });

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cancel").clicked() {
                            self.should_close = true;
                        }
                        if ui.button("Save").clicked() && self.is_valid() {
                            self.pending_action = Some(DialogAction::Save(self.get_config()));
                            self.should_close = true;
                        }
                        if ui.button("Test").clicked() {
                            self.pending_action = Some(DialogAction::Test(self.get_config()));
                        }
                    });
                });
            });

        if !is_open || self.should_close {
            self.is_open = false;
        }
    }

    fn is_valid(&self) -> bool {
        !self.config.host.is_empty()
            && !self.config.database.is_empty()
            && !self.config.username.is_empty()
    }
}

#[derive(Debug, Clone)]
pub enum DialogAction {
    Save(ConnectionConfig),
    Test(ConnectionConfig),
}
