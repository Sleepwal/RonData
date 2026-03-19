use crate::model::schema::{SchemaTree, Table, View};

pub struct SchemaTreeView {
    expanded_schemas: Vec<String>,
    selected_item: Option<TreeItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TreeItem {
    Schema(String),
    Table(String, String),
    View(String, String),
}

impl SchemaTreeView {
    pub fn new() -> Self {
        Self {
            expanded_schemas: vec!["public".to_string()],
            selected_item: None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, schema_tree: &SchemaTree) -> Option<TreeAction> {
        let mut action = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            for schema in &schema_tree.schemas {
                let schema_id = format!("schema_{}", schema.name);
                let is_expanded = self.expanded_schemas.contains(&schema.name);

                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(if is_expanded { "▼" } else { "▶" }).frame(false))
                        .clicked()
                    {
                        if is_expanded {
                            self.expanded_schemas.retain(|s| s != &schema.name);
                        } else {
                            self.expanded_schemas.push(schema.name.clone());
                        }
                    }

                    let schema_icon = "📁";
                    let is_selected = matches!(
                        self.selected_item,
                        Some(TreeItem::Schema(ref name)) if name == &schema.name
                    );

                    let response = ui
                        .selectable_label(is_selected, format!("{} {}", schema_icon, schema.name));
                    if response.clicked() {
                        self.selected_item = Some(TreeItem::Schema(schema.name.clone()));
                    }
                });

                if is_expanded {
                    ui.indent(&schema_id, |ui| {
                        if !schema.tables.is_empty() {
                            ui.label(egui::RichText::new("Tables").weak().size(10.0));
                            for table in &schema.tables {
                                self.show_table(ui, &schema.name, table, &mut action);
                            }
                        }

                        if !schema.views.is_empty() {
                            ui.label(egui::RichText::new("Views").weak().size(10.0));
                            for view in &schema.views {
                                self.show_view(ui, &schema.name, view, &mut action);
                            }
                        }
                    });
                }
            }
        });

        action
    }

    fn show_table(
        &mut self,
        ui: &mut egui::Ui,
        schema_name: &str,
        table: &Table,
        action: &mut Option<TreeAction>,
    ) {
        let is_selected = matches!(
            self.selected_item,
            Some(TreeItem::Table(ref s, ref t)) if s == schema_name && t == &table.name
        );

        ui.horizontal(|ui| {
            let response = ui.selectable_label(
                is_selected,
                format!("📋 {} ({} rows)", table.name, table.estimated_rows),
            );

            response.context_menu(|ui| {
                if ui.button("Select * FROM").clicked() {
                    *action = Some(TreeAction::SelectTable(
                        schema_name.to_string(),
                        table.name.clone(),
                    ));
                    ui.close_menu();
                }
                if ui.button("Show Structure").clicked() {
                    *action = Some(TreeAction::ShowStructure(
                        schema_name.to_string(),
                        table.name.clone(),
                    ));
                    ui.close_menu();
                }
            });

            if response.clicked() {
                self.selected_item =
                    Some(TreeItem::Table(schema_name.to_string(), table.name.clone()));
                *action = Some(TreeAction::SelectTable(
                    schema_name.to_string(),
                    table.name.clone(),
                ));
            }
        });
    }

    fn show_view(
        &mut self,
        ui: &mut egui::Ui,
        schema_name: &str,
        view: &View,
        action: &mut Option<TreeAction>,
    ) {
        let is_selected = matches!(
            self.selected_item,
            Some(TreeItem::View(ref s, ref v)) if s == schema_name && v == &view.name
        );

        ui.horizontal(|ui| {
            let response = ui.selectable_label(is_selected, format!("👁 {}", view.name));

            if response.clicked() {
                self.selected_item =
                    Some(TreeItem::View(schema_name.to_string(), view.name.clone()));
                *action = Some(TreeAction::SelectView(
                    schema_name.to_string(),
                    view.name.clone(),
                ));
            }
        });
    }

    pub fn get_selected(&self) -> Option<&TreeItem> {
        self.selected_item.as_ref()
    }
}

#[derive(Debug, Clone)]
pub enum TreeAction {
    SelectTable(String, String),
    SelectView(String, String),
    ShowStructure(String, String),
}

#[derive(Debug, Clone)]
pub struct TableSelection {
    pub schema: String,
    pub table: String,
}
