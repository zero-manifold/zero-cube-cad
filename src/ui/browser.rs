//! Left Model Browser panel.

use eframe::egui::{self, Color32, RichText, Stroke};

use crate::theme::ThemeTokens;

use super::{UiActions, UiState};

pub fn draw_model_browser(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    egui::SidePanel::left("model_browser")
        .default_width(235.0)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(8))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Model");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Props").clicked() {
                        state.show_properties = !state.show_properties;
                    }
                });
            });
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.tree_filter)
                    .hint_text("Search tree...")
                    .desired_width(f32::INFINITY),
            );
            ui.separator();

            let filter = state.tree_filter.to_lowercase();
            let matches = |name: &str| filter.is_empty() || name.to_lowercase().contains(&filter);

            egui::CollapsingHeader::new(RichText::new("Part1").strong())
                .default_open(true)
                .show(ui, |ui| {
                    if matches("Solid Bodies (1)") {
                        ui.label("Solid Bodies (1)");
                    }
                    if matches("Origin (XY, XZ, YZ)") {
                        ui.label(RichText::new("Origin (XY, XZ, YZ)").color(tokens.text_dim));
                    }
                    if let Some(_id) = state.active_entity_id {
                        let node_name = state.primitive.node_name();
                        if matches(node_name) {
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(
                                        state.show_properties,
                                        format!("{node_name} (B-Rep Solid)"),
                                    )
                                    .clicked()
                                {
                                    state.show_properties = true;
                                }
                                if ui
                                    .small_button("Del")
                                    .on_hover_text("Delete entity (autocloses contextual panel)")
                                    .clicked()
                                {
                                    actions.delete_entity = true;
                                }
                            });
                        }
                    } else if ui.small_button("+ Restore Solid").clicked() {
                        state.active_entity_id = Some(1);
                        actions.rebuild_active = true;
                    }
                    ui.separator();
                    let tl_len = state.timeline.features.len();
                    let mut supp_id = None;
                    let mut rollback_to = None;
                    for idx in 0..tl_len {
                        if idx == state.timeline.rollback_index {
                            ui.label(
                                RichText::new("-- End of Part (Rollback) --")
                                    .small()
                                    .color(Color32::from_rgb(248, 113, 113)),
                            );
                        }
                        let status = state.timeline.status_of(idx);
                        let f = &state.timeline.features[idx];
                        if !matches(&f.name) {
                            continue;
                        }
                        let label_txt = match status {
                            crate::timeline::FeatureStatus::Active => RichText::new(&f.name),
                            crate::timeline::FeatureStatus::Suppressed => {
                                RichText::new(format!("{} (Suppressed)", f.name))
                                    .strikethrough()
                                    .color(tokens.text_dim)
                            }
                            crate::timeline::FeatureStatus::RolledBack => {
                                RichText::new(format!("{} (Rolled back)", f.name))
                                    .color(tokens.text_dim)
                            }
                        };
                        ui.horizontal(|ui| {
                            let sel = state.timeline.selected_id == Some(f.id);
                            if ui.selectable_label(sel, label_txt).clicked() {
                                state.timeline.selected_id = Some(f.id);
                                state.show_properties = true;
                            }
                            if ui
                                .small_button("S")
                                .on_hover_text("Toggle suppress")
                                .clicked()
                            {
                                supp_id = Some(f.id);
                            }
                            if ui
                                .small_button("<-")
                                .on_hover_text("Roll back here")
                                .clicked()
                            {
                                rollback_to = Some(idx + 1);
                            }
                        });
                    }
                    if let Some(id) = supp_id {
                        state.timeline.toggle_suppress(id);
                        actions.timeline_changed = true;
                    }
                    if let Some(idx) = rollback_to {
                        state.timeline.set_rollback(idx);
                        actions.timeline_changed = true;
                    }
                    ui.label(
                        RichText::new("x End of Part").color(Color32::from_rgb(248, 113, 113)),
                    );
                });
        });
}
