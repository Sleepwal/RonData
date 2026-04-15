use crate::model::query_history::{QueryHistory, QueryHistoryEntry};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub enum HistoryAction {
    LoadQuery(String),
    DeleteEntry(Uuid),
    ToggleFavorite(Uuid),
    ClearNonFavorites,
}

pub struct QueryHistoryPanel {
    search_filter: String,
    show_favorites_only: bool,
}

impl QueryHistoryPanel {
    pub fn new() -> Self {
        Self {
            search_filter: String::new(),
            show_favorites_only: false,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, history: &QueryHistory) -> Option<HistoryAction> {
        let mut action = None;

        ui.horizontal(|ui| {
            ui.label("🔍");
            let search_response = ui.text_edit_singleline(&mut self.search_filter);
            if search_response.changed() {
                self.search_filter = self.search_filter.to_lowercase();
            }

            let fav_text = if self.show_favorites_only {
                "★ Favorites"
            } else {
                "☆ Favorites"
            };
            if ui.selectable_label(self.show_favorites_only, fav_text).clicked() {
                self.show_favorites_only = !self.show_favorites_only;
            }
        });

        ui.separator();

        let entries: Vec<&QueryHistoryEntry> = if self.search_filter.is_empty() {
            if self.show_favorites_only {
                history.favorites()
            } else {
                history.entries.iter().collect()
            }
        } else {
            history
                .search(&self.search_filter)
                .into_iter()
                .filter(|e| !self.show_favorites_only || e.is_favorite)
                .collect()
        };

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("{} entries", entries.len()))
                    .weak()
                    .small(),
            );
            if ui.button("🗑 Clear non-favorites").clicked() {
                action = Some(HistoryAction::ClearNonFavorites);
            }
        });

        ui.separator();

        egui::ScrollArea::vertical()
            .max_height(f32::INFINITY)
            .show(ui, |ui| {
                for entry in &entries {
                    let response = self.show_entry(ui, entry);
                    if action.is_none() {
                        action = response;
                    }
                }
            });

        action
    }

    fn show_entry(
        &self,
        ui: &mut egui::Ui,
        entry: &QueryHistoryEntry,
    ) -> Option<HistoryAction> {
        let mut action = None;

        let query_type = entry.query_type();
        let type_color = match query_type {
            "SELECT" => egui::Color32::from_rgb(100, 180, 100),
            "INSERT" => egui::Color32::from_rgb(100, 150, 220),
            "UPDATE" => egui::Color32::from_rgb(220, 180, 80),
            "DELETE" => egui::Color32::from_rgb(220, 100, 100),
            "CREATE" => egui::Color32::from_rgb(150, 120, 220),
            "ALTER" => egui::Color32::from_rgb(180, 140, 200),
            "DROP" => egui::Color32::from_rgb(220, 80, 80),
            "TRUNCATE" => egui::Color32::from_rgb(220, 80, 80),
            _ => egui::Color32::GRAY,
        };

        egui::Frame::group(ui.style())
            .inner_margin(4.0)
            .outer_margin(1.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(query_type)
                            .small()
                            .strong()
                            .color(type_color),
                    );

                    let fav_icon = if entry.is_favorite { "★" } else { "☆" };
                    if ui
                        .selectable_label(entry.is_favorite, fav_icon)
                        .clicked()
                    {
                        action = Some(HistoryAction::ToggleFavorite(entry.id));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("🗑").clicked() {
                            action = Some(HistoryAction::DeleteEntry(entry.id));
                        }
                        if ui.button("📋").clicked() {
                            action = Some(HistoryAction::LoadQuery(entry.query.clone()));
                        }

                        let time_str = entry.executed_at.format("%H:%M:%S").to_string();
                        ui.label(
                            egui::RichText::new(format!(
                                "{}ms | {} rows | {}",
                                entry.execution_time_ms, entry.rows_affected, time_str
                            ))
                            .small()
                            .weak(),
                        );
                    });
                });

                let short_query = entry.short_query(80);
                let query_response = ui.selectable_label(false, &short_query);
                if query_response.clicked() {
                    action = Some(HistoryAction::LoadQuery(entry.query.clone()));
                }

                query_response.context_menu(|ui| {
                    if ui.button("Load to editor").clicked() {
                        action = Some(HistoryAction::LoadQuery(entry.query.clone()));
                        ui.close_menu();
                    }
                    if ui.button("Copy query").clicked() {
                        ui.output_mut(|o| o.copied_text = entry.query.clone());
                        ui.close_menu();
                    }
                    if ui
                        .button(if entry.is_favorite {
                            "Remove from favorites"
                        } else {
                            "Add to favorites"
                        })
                        .clicked()
                    {
                        action = Some(HistoryAction::ToggleFavorite(entry.id));
                        ui.close_menu();
                    }
                    if ui.button("Delete").clicked() {
                        action = Some(HistoryAction::DeleteEntry(entry.id));
                        ui.close_menu();
                    }
                });
            });

        action
    }
}
