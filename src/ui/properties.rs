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

    if state.workspace == super::WorkspaceKind::Mesh {
        if let Some(op_id) = state.mesh_ws.selected_op_id {
            if let Some(op) = state.mesh_ws.ops.iter_mut().find(|o| o.id == op_id) {
                let mut mesh_changed = false;
                egui::Window::new(format!("Mesh Op — {}", op.name))
                    .default_pos([250.0, 158.0])
                    .default_width(265.0)
                    .resizable(false)
                    .collapsible(true)
                    .show(ctx, |ui| {
                        use crate::mesh_ws::{MeshDatumPlane, MeshOpKind};
                        mesh_changed |= ui
                            .checkbox(&mut op.enabled, "Enabled (Depsgraph)")
                            .changed();
                        ui.separator();
                        match &mut op.kind {
                            MeshOpKind::Import {
                                source_name,
                                triangles,
                            } => {
                                ui.label(format!("Source: {source_name}"));
                                ui.label(format!("Triangles: {triangles}"));
                            }
                            MeshOpKind::Transform {
                                translate,
                                rotate_deg,
                                scale,
                            } => {
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut translate[0])
                                            .prefix("Tx: ")
                                            .speed(0.5),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut translate[1])
                                            .prefix("Ty: ")
                                            .speed(0.5),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut translate[2])
                                            .prefix("Tz: ")
                                            .speed(0.5),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut rotate_deg[2])
                                            .prefix("Rz°: ")
                                            .speed(1.0),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(scale)
                                            .prefix("Scale: ")
                                            .speed(0.05)
                                            .range(0.01..=100.0),
                                    )
                                    .changed();
                            }
                            MeshOpKind::Mirror {
                                plane,
                                keep_original,
                            } => {
                                ui.horizontal(|ui| {
                                    for p in
                                        [MeshDatumPlane::XY, MeshDatumPlane::XZ, MeshDatumPlane::YZ]
                                    {
                                        if ui.selectable_label(*plane == p, p.label()).clicked() {
                                            *plane = p;
                                            mesh_changed = true;
                                        }
                                    }
                                });
                                mesh_changed |=
                                    ui.checkbox(keep_original, "Keep original").changed();
                            }
                            MeshOpKind::PatternLinear {
                                direction,
                                count,
                                spacing,
                            } => {
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(count).prefix("Count: ").range(1..=64),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(spacing)
                                            .prefix("Spacing: ")
                                            .speed(0.5),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut direction[0])
                                            .prefix("Dx: ")
                                            .speed(0.1),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut direction[1])
                                            .prefix("Dy: ")
                                            .speed(0.1),
                                    )
                                    .changed();
                            }
                            MeshOpKind::PatternCircular {
                                count, angle_deg, ..
                            } => {
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(count).prefix("Count: ").range(1..=64),
                                    )
                                    .changed();
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(angle_deg)
                                            .prefix("Angle°: ")
                                            .speed(1.0)
                                            .range(1.0..=360.0),
                                    )
                                    .changed();
                            }
                            MeshOpKind::Clean {
                                weld_tol,
                                flip_normals,
                            } => {
                                mesh_changed |= ui
                                    .add(
                                        egui::DragValue::new(weld_tol)
                                            .prefix("Weld tol: ")
                                            .speed(0.0001)
                                            .range(1e-6..=1.0),
                                    )
                                    .changed();
                                mesh_changed |= ui.checkbox(flip_normals, "Flip normals").changed();
                            }
                        }
                    });
                if mesh_changed {
                    actions.rebuild_mesh_requested = true;
                }
                return;
            }
        }
    }

    let node_name = state.primitive.node_name();
    egui::Window::new(format!("Properties — {node_name}"))
        .default_pos([250.0, 158.0])
        .default_width(255.0)
        .resizable(false)
        .collapsible(true)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!("{node_name} > Feature F1"))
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
