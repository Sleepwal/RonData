use crate::model::connection_config::ConnectionConfig;
use crate::storage::ConnectionStore;
use crate::ui::components::connection_dialog::{ConnectionDialog, DialogAction};

pub struct ConnectScreen {
    connections: Vec<ConnectionConfig>,
    selected_connection: Option<usize>,
    dialog: ConnectionDialog,
    status_message: Option<String>,
    status_is_error: bool,
    password_prompt: PasswordPrompt,
    pending_action: Option<ConnectScreenAction>,
    databases: Vec<String>,
    db_fetch_pending: bool,
    selected_db: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ConnectScreenAction {
    Connect(ConnectionConfig),
    TestConnection(ConnectionConfig),
    ListDatabases(ConnectionConfig),
}

struct PasswordPrompt {
    is_open: bool,
    password: String,
    config: Option<ConnectionConfig>,
    mode: PasswordPromptMode,
    should_close: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum PasswordPromptMode {
    Connect,
    Test,
    ListDatabases,
}

impl PasswordPrompt {
    fn new() -> Self {
        Self {
            is_open: false,
            password: String::new(),
            config: None,
            mode: PasswordPromptMode::Connect,
            should_close: false,
        }
    }

    fn open(&mut self, config: ConnectionConfig, mode: PasswordPromptMode) {
        self.is_open = true;
        self.password.clear();
        self.config = Some(config);
        self.mode = mode;
    }

    fn close(&mut self) {
        self.is_open = false;
        self.config = None;
    }

    fn take_action(&mut self) -> Option<ConnectScreenAction> {
        if let Some(mut config) = self.config.take() {
            config.password = Some(self.password.clone());
            self.is_open = false;
            match self.mode {
                PasswordPromptMode::Connect => Some(ConnectScreenAction::Connect(config)),
                PasswordPromptMode::Test => Some(ConnectScreenAction::TestConnection(config)),
                PasswordPromptMode::ListDatabases => {
                    Some(ConnectScreenAction::ListDatabases(config))
                }
            }
        } else {
            None
        }
    }

    fn show(&mut self, ctx: &egui::Context) -> Option<ConnectScreenAction> {
        if !self.is_open {
            return None;
        }

        let mut action = None;
        self.should_close = false;

        let mut is_open = self.is_open;
        egui::Window::new("Enter Password")
            .open(&mut is_open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(300.0);

                ui.label("Password:");
                ui.add(egui::TextEdit::singleline(&mut self.password).password(true));

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cancel").clicked() {
                            self.should_close = true;
                        }
                        if ui.button("OK").clicked() {
                            action = self.take_action();
                        }
                    });
                });
            });

        if !is_open || self.should_close {
            self.is_open = false;
        }

        action
    }
}

impl ConnectScreen {
    pub fn new() -> Self {
        let store = ConnectionStore::new().unwrap_or_default();
        let connections = store.load_connections().unwrap_or_default();

        Self {
            connections,
            selected_connection: None,
            dialog: ConnectionDialog::new(),
            status_message: None,
            status_is_error: false,
            password_prompt: PasswordPrompt::new(),
            pending_action: None,
            databases: Vec::new(),
            db_fetch_pending: false,
            selected_db: None,
        }
    }

    pub fn refresh_connections(&mut self) {
        let store = ConnectionStore::new().unwrap_or_default();
        self.connections = store.load_connections().unwrap_or_default();
    }

    pub fn set_status(&mut self, message: String, is_error: bool) {
        self.status_message = Some(message);
        self.status_is_error = is_error;
    }

    pub fn clear_status(&mut self) {
        self.status_message = None;
    }

    pub fn set_databases(&mut self, dbs: Vec<String>) {
        self.databases = dbs;
        self.db_fetch_pending = false;
    }

    pub fn set_db_fetch_pending(&mut self, pending: bool) {
        self.db_fetch_pending = pending;
    }

    fn needs_password(config: &ConnectionConfig) -> bool {
        config
            .password
            .as_ref()
            .map(|p| p.is_empty())
            .unwrap_or(true)
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Option<ConnectScreenAction> {
        let mut action = self.pending_action.take();

        // Handle password prompt
        if let Some(prompt_action) = self.password_prompt.show(ctx) {
            action = Some(prompt_action);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("PostgreSQL Database Browser");
            ui.add_space(20.0);

            ui.horizontal(|ui| {
                ui.set_width(ui.available_width());

                ui.vertical(|ui| {
                    ui.set_width(300.0);
                    ui.label("Saved Connections:");

                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_height(300.0);
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (idx, conn) in self.connections.iter().enumerate() {
                                let is_selected = self.selected_connection == Some(idx);
                                let has_password = !Self::needs_password(conn);
                                let label = if has_password {
                                    conn.display_name()
                                } else {
                                    format!("{} 🔒", conn.display_name())
                                };
                                if ui.selectable_label(is_selected, label).clicked() {
                                    if self.selected_connection != Some(idx) {
                                        self.selected_connection = Some(idx);
                                        self.databases.clear();
                                        self.selected_db = None;
                                    }
                                }
                            }
                        });
                    });

                    ui.horizontal(|ui| {
                        if ui.button("New").clicked() {
                            self.dialog.open_new();
                        }
                        if ui.button("Edit").clicked() {
                            if let Some(idx) = self.selected_connection {
                                if let Some(conn) = self.connections.get(idx) {
                                    self.dialog.open_edit(conn);
                                }
                            }
                        }
                        if ui.button("Delete").clicked() {
                            if let Some(idx) = self.selected_connection {
                                if let Some(conn) = self.connections.get(idx) {
                                    let store = ConnectionStore::new().unwrap_or_default();
                                    let _ = store.delete_connection(&conn.id);
                                    self.refresh_connections();
                                    self.selected_connection = None;
                                    self.databases.clear();
                                    self.selected_db = None;
                                }
                            }
                        }
                    });
                });

                ui.separator();

                // Clone the parts we need before the vertical closure
                let selected_idx = self.selected_connection;
                let conn_clone = selected_idx.and_then(|idx| self.connections.get(idx).cloned());

                ui.vertical(|ui| {
                    ui.set_width(320.0);

                    if let Some(conn) = conn_clone {
                        ui.label("Connection Details:");
                        ui.add_space(10.0);

                        // Determine effective database name to display
                        let display_db = self
                            .selected_db
                            .clone()
                            .unwrap_or_else(|| conn.database.clone());

                        egui::Grid::new("connection_details")
                            .num_columns(2)
                            .spacing([10.0, 8.0])
                            .show(ui, |ui| {
                                ui.label("Name:");
                                ui.label(&conn.name);
                                ui.end_row();

                                ui.label("Host:");
                                ui.label(format!("{}:{}", conn.host, conn.port));
                                ui.end_row();

                                ui.label("Database:");
                                if self.databases.is_empty() {
                                    ui.label(&display_db);
                                } else {
                                    egui::ComboBox::from_id_salt("db_selector")
                                        .selected_text(&display_db)
                                        .show_ui(ui, |ui| {
                                            for db in &self.databases {
                                                let is_selected = self
                                                    .selected_db
                                                    .as_deref()
                                                    .map(|s| s == db)
                                                    .unwrap_or(db == &conn.database);
                                                if ui
                                                    .selectable_label(is_selected, db)
                                                    .clicked()
                                                {
                                                    self.selected_db = Some(db.clone());
                                                }
                                            }
                                        });
                                }
                                ui.end_row();

                                ui.label("Username:");
                                ui.label(&conn.username);
                                ui.end_row();

                                ui.label("SSL:");
                                ui.label(if conn.use_ssl { "Yes" } else { "No" });
                                ui.end_row();

                                ui.label("Password:");
                                let has_pwd = !Self::needs_password(&conn);
                                ui.label(if has_pwd {
                                    "✓ Saved"
                                } else {
                                    "🔒 Required"
                                });
                                ui.end_row();
                            });

                        ui.add_space(20.0);

                        ui.horizontal(|ui| {
                            if ui.button("Connect").clicked() {
                                let mut target = conn.clone();
                                if let Some(ref db) = self.selected_db {
                                    target.database = db.clone();
                                }
                                if Self::needs_password(&target) {
                                    self.password_prompt
                                        .open(target, PasswordPromptMode::Connect);
                                } else {
                                    action = Some(ConnectScreenAction::Connect(target));
                                }
                            }

                            if ui.button("Test Connection").clicked() {
                                if Self::needs_password(&conn) {
                                    self.password_prompt
                                        .open(conn.clone(), PasswordPromptMode::Test);
                                } else {
                                    action =
                                        Some(ConnectScreenAction::TestConnection(conn.clone()));
                                }
                            }

                            let list_btn_text = if self.db_fetch_pending {
                                "Loading..."
                            } else {
                                "List Databases"
                            };
                            let list_btn =
                                ui.add_enabled(!self.db_fetch_pending, egui::Button::new(list_btn_text));
                            if list_btn.clicked() {
                                if Self::needs_password(&conn) {
                                    self.password_prompt.open(
                                        conn.clone(),
                                        PasswordPromptMode::ListDatabases,
                                    );
                                } else {
                                    action =
                                        Some(ConnectScreenAction::ListDatabases(conn.clone()));
                                }
                            }
                        });
                    } else {
                        ui.label("Select or create a connection");
                    }
                });
            });

            ui.add_space(20.0);

            if let Some(ref message) = self.status_message {
                let color = if self.status_is_error {
                    ui.visuals().error_fg_color
                } else {
                    ui.visuals().hyperlink_color
                };
                ui.colored_label(color, message);
            }
        });

        self.dialog.show(ctx);
        if let Some(dialog_action) = self.dialog.take_action() {
            match dialog_action {
                DialogAction::Save(config) => {
                    let store = ConnectionStore::new().unwrap_or_default();
                    if let Err(e) = store.save_connection(&config) {
                        self.set_status(format!("Failed to save: {}", e), true);
                    } else {
                        self.refresh_connections();
                        self.set_status("Connection saved".to_string(), false);
                    }
                }
                DialogAction::Test(config) => {
                    action = Some(ConnectScreenAction::TestConnection(config));
                }
            }
        }

        action
    }
}
