//! Left Model Browser panel (`Navegador`) with rounded container, document settings, views, origin, and feature tree.

use eframe::egui::{self, Color32, RichText, Stroke};

use crate::camera::OrbitCamera;
use crate::sketch_ui::{SketchPlane, SketchState};
use crate::theme::ThemeTokens;

use super::{MaterialKind, UiActions, UiState, WorkspaceKind};

pub fn draw_model_browser(
    ctx: &egui::Context,
    state: &mut UiState,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    egui::SidePanel::left("model_browser")
        .default_width(250.0)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_viewport)
                .inner_margin(egui::Margin::same(6)),
        )
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(8))
                .stroke(Stroke::new(1.0_f32, tokens.border))
                .show(ui, |ui| {
                    let body_count = usize::from(state.active_entity_id.is_some());
                    ui.horizontal(|ui| {
                        ui.strong("Navegador");
                        ui.label(
                            RichText::new(format!("{body_count} cuerpo(s)"))
                                .small()
                                .color(tokens.text_dim),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Props").clicked() {
                                state.show_properties = !state.show_properties;
                            }
                            let ag_text = if state.show_agentic {
                                RichText::new("Agentic").strong().color(tokens.accent_bright)
                            } else {
                                RichText::new("Agentic")
                            };
                            if ui
                                .selectable_label(state.show_agentic, ag_text)
                                .on_hover_text(
                                    "Asistente Agentic transversal (funciona en todos los workspaces)",
                                )
                                .clicked()
                            {
                                state.show_agentic = !state.show_agentic;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut state.tree_filter)
                            .hint_text("Buscar en árbol...")
                            .desired_width(f32::INFINITY),
                    );
                    ui.separator();

                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let filter = state.tree_filter.to_lowercase();
                            let matches = |name: &str| {
                                filter.is_empty() || name.to_lowercase().contains(&filter)
                            };

                            egui::CollapsingHeader::new(
                                RichText::new("Sin título (Part1)").strong(),
                            )
                            .default_open(true)
                            .show(ui, |ui| {
                                egui::CollapsingHeader::new(RichText::new("Historial").small())
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "Operaciones: {}",
                                                state.timeline.features.len()
                                            ))
                                            .small()
                                            .color(tokens.text_dim),
                                        );
                                    });

                                egui::CollapsingHeader::new(RichText::new("Anotaciones").small())
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new("Sin anotaciones 3D")
                                                .small()
                                                .color(tokens.text_dim),
                                        );
                                    });

                                egui::CollapsingHeader::new(RichText::new("Fórmulas (fx)").small())
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new("Sin variables globales")
                                                .small()
                                                .color(tokens.text_dim),
                                        );
                                    });

                                egui::CollapsingHeader::new(
                                    RichText::new(format!("Material: {}", state.material.label()))
                                        .small(),
                                )
                                .default_open(false)
                                .show(ui, |ui| {
                                    for mat in [
                                        MaterialKind::Aluminum6061,
                                        MaterialKind::PlaMatte,
                                        MaterialKind::Steel1045,
                                    ] {
                                        ui.selectable_value(&mut state.material, mat, mat.label());
                                    }
                                });

                                egui::CollapsingHeader::new(
                                    RichText::new("Planos de referencia").small(),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    for (lbl, pl) in [
                                        ("Alzado (XZ)", SketchPlane::Xz),
                                        ("Planta (XY)", SketchPlane::Xy),
                                        ("Vista lateral (YZ)", SketchPlane::Yz),
                                    ] {
                                        let selected = state.workspace == WorkspaceKind::Sketch
                                            && !sketch.awaiting_plane
                                            && sketch.plane == pl;
                                        if ui.selectable_label(selected, lbl).clicked() {
                                            sketch.plane = pl;
                                            sketch.awaiting_plane = false;
                                            pl.align_camera(camera);
                                        }
                                    }
                                });

                                egui::CollapsingHeader::new(
                                    RichText::new("Configuración del documento").small(),
                                )
                                .default_open(false)
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "Unidades: {}",
                                            state.unit_system.label()
                                        ))
                                        .small()
                                        .color(tokens.text_dim),
                                    );
                                    ui.label(
                                        RichText::new("Precisión: 0.00 mm, 0.0°")
                                            .small()
                                            .color(tokens.text_dim),
                                    );
                                });

                                egui::CollapsingHeader::new(
                                    RichText::new("Vistas guardadas").small(),
                                )
                                .default_open(false)
                                .show(ui, |ui| {
                                    if ui.selectable_label(false, "Superior").clicked() {
                                        camera.set_top();
                                    }
                                    if ui.selectable_label(false, "Frontal").clicked() {
                                        camera.set_front();
                                    }
                                    if ui.selectable_label(false, "Derecha").clicked() {
                                        camera.set_right();
                                    }
                                    if ui.selectable_label(false, "Isométrica").clicked() {
                                        camera.set_iso();
                                    }
                                });

                                egui::CollapsingHeader::new(RichText::new("Origen").small())
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        ui.checkbox(
                                            &mut state.show_origin,
                                            "Mostrar Origen/Planos",
                                        );
                                        for axis in ["O", "X", "Y", "Z"] {
                                            if matches(axis) {
                                                ui.label(
                                                    RichText::new(format!("  • {axis}"))
                                                        .small()
                                                        .color(tokens.text_dim),
                                                );
                                            }
                                        }
                                    });

                                ui.separator();
                                if matches("Cuerpos sólidos") {
                                    ui.label(
                                        RichText::new(format!("Cuerpos sólidos ({body_count})"))
                                            .small()
                                            .strong(),
                                    );
                                }
                                if let Some(_id) = state.active_entity_id {
                                    let node_name = state.primitive.node_name();
                                    if matches(node_name) {
                                        ui.horizontal(|ui| {
                                            if ui
                                                .selectable_label(
                                                    state.show_properties,
                                                    format!("{node_name} (B-Rep)"),
                                                )
                                                .clicked()
                                            {
                                                state.show_properties = true;
                                            }
                                            if ui
                                                .small_button("Del")
                                                .on_hover_text(
                                                    "Eliminar entidad (cierra panel contextual)",
                                                )
                                                .clicked()
                                            {
                                                actions.delete_entity = true;
                                            }
                                        });
                                    }
                                } else if ui.small_button("+ Restaurar sólido").clicked() {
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
                                            RichText::new("-- Fin de pieza (Rollback) --")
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
                                        crate::timeline::FeatureStatus::Active => {
                                            RichText::new(&f.name)
                                        }
                                        crate::timeline::FeatureStatus::Suppressed => {
                                            RichText::new(format!("{} (Suprimido)", f.name))
                                                .strikethrough()
                                                .color(tokens.text_dim)
                                        }
                                        crate::timeline::FeatureStatus::RolledBack => {
                                            RichText::new(format!("{} (Rollback)", f.name))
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
                                            .on_hover_text("Alternar supresión")
                                            .clicked()
                                        {
                                            supp_id = Some(f.id);
                                        }
                                        if ui
                                            .small_button("<-")
                                            .on_hover_text("Rollback aquí")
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
                                    RichText::new("× Fin de pieza")
                                        .small()
                                        .color(Color32::from_rgb(248, 113, 113)),
                                );
                            });
                        });
                });
        });

    if state.show_agentic {
        egui::Window::new("Agentic — Flujo Asistido")
            .default_pos([266.0, 120.0])
            .default_width(310.0)
            .resizable(true)
            .collapsible(true)
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(tokens.bg_panel)
                    .corner_radius(egui::CornerRadius::same(8))
                    .stroke(Stroke::new(1.0_f32, tokens.accent)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!(
                        "Workspace activo: {} • Pasos: {}",
                        state.workspace.label(),
                        state.timeline.features.len()
                    ))
                    .small()
                    .color(tokens.text_dim),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.agentic_prompt)
                        .hint_text("Describe operación o validación MCP...")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.small_button("DFM Check").clicked() {
                        actions.check_printability = true;
                    }
                    if ui.small_button("Export STEP").clicked() {
                        actions.export_step = true;
                    }
                    if ui.small_button("Export STL").clicked() {
                        actions.export_stl = true;
                    }
                });
            });
    }
}
