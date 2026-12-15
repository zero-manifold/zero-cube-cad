//! Contextual primitive properties window.

use eframe::egui::{self, Color32, RichText};

use crate::theme::ThemeTokens;

use super::{PrimitiveKind, UiActions, UiState};

pub fn draw_properties_panel(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    last_error: Option<&str>,
    actions: &mut UiActions,
) {
    if !state.show_properties {
        return;
    }

    let screen = ctx.screen_rect();
    let right_x = (screen.right() - 270.0).max(screen.left() + 220.0);
    let feat_y = (screen.bottom() - 250.0).max(screen.top() + 180.0);
    let node_name = state.primitive.node_name();
    if let Some(sel_id) = state.timeline.selected_id {
        if let Some(feat) = state.timeline.features.iter_mut().find(|f| f.id == sel_id) {
            let mut tl_changed = false;
            egui::Window::new(format!("Feature History — {}", feat.name))
                .default_pos([right_x, feat_y])
                .default_width(255.0)
                .resizable(false)
                .collapsible(true)
                .show(ctx, |ui| {
                    use crate::timeline::TimelineFeatureKind;
                    tl_changed |= ui.checkbox(&mut feat.suppressed, "Suppressed").changed();
                    ui.separator();
                    match &mut feat.kind {
                        TimelineFeatureKind::Sketch {
                            plane,
                            width,
                            height,
                        } => {
                            ui.label(format!("Plane: {plane}"));
                            tl_changed |= ui
                                .add(
                                    egui::DragValue::new(width)
                                        .prefix("Width: ")
                                        .speed(0.5)
                                        .range(0.1..=5000.0),
                                )
                                .changed();
                            tl_changed |= ui
                                .add(
                                    egui::DragValue::new(height)
                                        .prefix("Height: ")
                                        .speed(0.5)
                                        .range(0.1..=5000.0),
                                )
                                .changed();
                        }
                        TimelineFeatureKind::Extrude {
                            distance,
                            symmetric,
                        } => {
                            tl_changed |= ui
                                .add(
                                    egui::DragValue::new(distance)
                                        .prefix("Distance: ")
                                        .speed(0.5)
                                        .range(0.1..=5000.0),
                                )
                                .changed();
                            tl_changed |= ui.checkbox(symmetric, "Symmetric").changed();
                        }
                        TimelineFeatureKind::Revolve { angle_deg } => {
                            tl_changed |= ui
                                .add(
                                    egui::DragValue::new(angle_deg)
                                        .prefix("Angle°: ")
                                        .speed(1.0)
                                        .range(1.0..=360.0),
                                )
                                .changed();
                        }
                        TimelineFeatureKind::Primitive {
                            width,
                            height,
                            depth,
                            ..
                        } => {
                            tl_changed |= ui
                                .add(
                                    egui::DragValue::new(width)
                                        .prefix("W: ")
                                        .speed(0.5)
                                        .range(0.1..=5000.0),
                                )
                                .changed();
                            tl_changed |= ui
                                .add(
                                    egui::DragValue::new(height)
                                        .prefix("H: ")
                                        .speed(0.5)
                                        .range(0.1..=5000.0),
                                )
                                .changed();
                            tl_changed |= ui
                                .add(
                                    egui::DragValue::new(depth)
                                        .prefix("D: ")
                                        .speed(0.5)
                                        .range(0.1..=5000.0),
                                )
                                .changed();
                        }
                    }
                });
            if tl_changed {
                actions.timeline_changed = true;
            }
        }
    }
    egui::Window::new(format!("Properties — {node_name}"))
        .default_pos([right_x, 158.0])
        .default_width(255.0)
        .resizable(false)
        .collapsible(true)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!(
                    "{node_name} > Feature F1 ({})",
                    state.unit_system.format_length(state.width)
                ))
                .small()
                .color(tokens.accent_bright),
            );
            ui.separator();

            let mut changed = false;
            match state.primitive {
                PrimitiveKind::Box => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("20x15x10").clicked() {
                            state.width = 20.0;
                            state.height = 15.0;
                            state.depth = 10.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("10 Cube").clicked() {
                            state.width = 10.0;
                            state.height = 10.0;
                            state.depth = 10.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Plate").clicked() {
                            state.width = 40.0;
                            state.height = 30.0;
                            state.depth = 5.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("box_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Width (X):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.width)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Height (Y):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.height)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Depth (Z):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.depth)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();
                        });
                }
                PrimitiveKind::Cylinder => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("R10 H20").clicked() {
                            state.radius = 10.0;
                            state.height = 20.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Pin").clicked() {
                            state.radius = 3.0;
                            state.height = 18.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Disk").clicked() {
                            state.radius = 15.0;
                            state.height = 4.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("cyl_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Radius:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.radius)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Height (Z):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.height)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Segments:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.segments).range(6..=128))
                                .changed();
                            ui.end_row();
                        });
                }
                PrimitiveKind::Sphere => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("R10").clicked() {
                            state.radius = 10.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("R5").clicked() {
                            state.radius = 5.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("R20").clicked() {
                            state.radius = 20.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("sphere_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Radius:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.radius)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Rings:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.rings).range(4..=64))
                                .changed();
                            ui.end_row();

                            ui.label("Sectors:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.segments).range(6..=128))
                                .changed();
                            ui.end_row();
                        });
                }
                PrimitiveKind::Cone => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("Cone").clicked() {
                            state.radius = 10.0;
                            state.top_radius = 0.0;
                            state.height = 20.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Frustum").clicked() {
                            state.radius = 10.0;
                            state.top_radius = 4.0;
                            state.height = 16.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("cone_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Bottom R:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.radius)
                                        .range(0.0..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Top R:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.top_radius)
                                        .range(0.0..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Height (Z):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.height)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Segments:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.segments).range(6..=128))
                                .changed();
                            ui.end_row();
                        });
                }
            }

            if changed {
                actions.rebuild_active = true;
            }

            if let Some(err) = last_error {
                ui.add_space(4.0);
                ui.colored_label(Color32::LIGHT_RED, err);
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    actions.rebuild_active = true;
                    state.show_properties = false;
                }
                if ui.button("Rebuild").clicked() {
                    actions.rebuild_active = true;
                }
            });
        });
}
