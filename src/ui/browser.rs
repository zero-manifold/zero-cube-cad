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
                    if !state.mesh_ws.ops.is_empty() {
                        ui.separator();
                        let mesh_header = format!("Mesh Ops ({})", state.mesh_ws.ops.len());
                        if matches(&mesh_header) {
                            ui.label(RichText::new(mesh_header).color(tokens.accent_bright));
                        }
                        let mut remove_id = None;
                        let mut toggled = false;
                        for op in &mut state.mesh_ws.ops {
                            if !matches(&op.name) {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut op.enabled, "").changed() {
                                    toggled = true;
                                }
                                let selected = state.mesh_ws.selected_op_id == Some(op.id);
                                if ui.selectable_label(selected, &op.name).clicked() {
                                    state.mesh_ws.selected_op_id = Some(op.id);
                                    state.show_properties = true;
                                }
                                if ui.small_button("x").clicked() {
                                    remove_id = Some(op.id);
                                }
                            });
                        }
                        if let Some(id) = remove_id {
                            state.mesh_ws.remove_op(id);
                            toggled = true;
                        }
                        if toggled {
                            actions.rebuild_mesh_requested = true;
                        }
                    }
                    ui.label(
                        RichText::new("x End of Part").color(Color32::from_rgb(248, 113, 113)),
                    );
                });
        });
}
