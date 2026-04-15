use crate::core::explain_analyzer::{ExplainNode, ExplainResult};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExplainTab {
    Plan,
    Suggestions,
    Raw,
}

pub struct ExplainView {
    current_tab: ExplainTab,
}

impl ExplainView {
    pub fn new() -> Self {
        Self {
            current_tab: ExplainTab::Plan,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, result: &ExplainResult, raw_output: &str) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.current_tab, ExplainTab::Plan, "📊 Plan");
            ui.selectable_value(&mut self.current_tab, ExplainTab::Suggestions, "💡 Suggestions");
            ui.selectable_value(&mut self.current_tab, ExplainTab::Raw, "📝 Raw");
        });
        ui.separator();

        match self.current_tab {
            ExplainTab::Plan => self.show_plan(ui, result),
            ExplainTab::Suggestions => self.show_suggestions(ui, result),
            ExplainTab::Raw => self.show_raw(ui, raw_output),
        }
    }

    fn show_plan(&self, ui: &mut egui::Ui, result: &ExplainResult) {
        ui.horizontal(|ui| {
            let score = result.performance_score();
            let score_color = if score >= 80.0 {
                egui::Color32::from_rgb(100, 180, 100)
            } else if score >= 50.0 {
                egui::Color32::from_rgb(220, 180, 80)
            } else {
                egui::Color32::from_rgb(220, 100, 100)
            };
            ui.label(egui::RichText::new(format!("Performance Score: {:.0}/100", score))
                .color(score_color)
                .strong());

            ui.separator();

            if let Some(plan_time) = result.planning_time {
                ui.label(format!("Planning: {:.2}ms", plan_time));
            }
            if let Some(exec_time) = result.execution_time {
                ui.label(format!("Execution: {:.2}ms", exec_time));
            }
            ui.label(format!("Total Cost: {:.2}", result.total_cost));
        });

        ui.add_space(8.0);
        ui.separator();

        egui::ScrollArea::vertical()
            .max_height(f32::INFINITY)
            .show(ui, |ui| {
                self.show_node(ui, &result.plan, 0);
            });
    }

    fn show_node(&self, ui: &mut egui::Ui, node: &ExplainNode, depth: usize) {
        let indent = (depth * 20) as f32;
        ui.horizontal(|ui| {
            ui.add_space(indent);

            let cost_color = if let Some((_, total)) = node.cost {
                if total > 1000.0 {
                    egui::Color32::from_rgb(220, 100, 100)
                } else if total > 100.0 {
                    egui::Color32::from_rgb(220, 180, 80)
                } else {
                    egui::Color32::from_rgb(100, 180, 100)
                }
            } else {
                egui::Color32::GRAY
            };

            let scan_indicator = if node.scan_type.as_deref() == Some("Seq Scan") {
                "⚠ "
            } else if node.scan_type.as_deref() == Some("Index Scan")
                || node.scan_type.as_deref() == Some("Index Only Scan")
            {
                "✓ "
            } else {
                ""
            };

            let label_text = format!(
                "{}{}",
                scan_indicator,
                node.to_string()
            );

            ui.label(egui::RichText::new(&label_text).color(cost_color));

            if let Some(ref filter) = node.filter {
                ui.label(
                    egui::RichText::new(format!("Filter: {}", filter))
                        .small()
                        .weak(),
                );
            }

            if let Some(ref idx) = node.index_name {
                ui.label(
                    egui::RichText::new(format!("Index: {}", idx))
                        .small()
                        .color(egui::Color32::from_rgb(100, 180, 100)),
                );
            }

            if let Some((actual_start, actual_end)) = node.actual_time {
                ui.label(
                    egui::RichText::new(format!("Actual: {:.3}..{:.3}ms", actual_start, actual_end))
                        .small()
                        .weak(),
                );
            }
        });

        for child in &node.children {
            self.show_node(ui, child, depth + 1);
        }
    }

    fn show_suggestions(&self, ui: &mut egui::Ui, result: &ExplainResult) {
        let suggestions = result.suggestions();

        if suggestions.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.label(egui::RichText::new("✓ No performance issues detected").color(egui::Color32::from_rgb(100, 180, 100)));
            });
            return;
        }

        for (i, suggestion) in suggestions.iter().enumerate() {
            egui::Frame::group(ui.style())
                .inner_margin(8.0)
                .outer_margin(2.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("💡 #{}", i + 1)).strong());
                        ui.label(suggestion);
                    });
                });
        }
    }

    fn show_raw(&self, ui: &mut egui::Ui, raw_output: &str) {
        egui::ScrollArea::vertical()
            .max_height(f32::INFINITY)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut raw_output.to_string())
                        .code_editor()
                        .desired_rows(20)
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                );
            });
    }
}
