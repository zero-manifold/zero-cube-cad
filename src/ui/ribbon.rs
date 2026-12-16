//! Workspace ribbon groups (`Diseño`, `Croquis`, `Render`, `Ensamble`, `Dibujo`, `Simulación`, `Animación`, `Fabricación`).

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};

use crate::camera::OrbitCamera;
use crate::icons::{draw_tool_icon_styled, IconStyle, ToolIconKind};
use crate::preferences::LayoutPreset;
use crate::sketch_ui::SketchState;
use crate::theme::ThemeTokens;

use super::{RenderEnvPreset, UiActions, UiState, WorkspaceKind};

pub(super) fn draw_ribbon_bar(
    ctx: &egui::Context,
    state: &mut UiState,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    let is_os3d = state.layout_preset == LayoutPreset::Os3d;
    let panel_max_h = if is_os3d { 52.0 } else { 98.0 };
    let scroll_max_h = if is_os3d { 40.0 } else { 84.0 };
    let ag_min = if is_os3d {
        egui::vec2(64.0, 30.0)
    } else {
        egui::vec2(78.0, 56.0)
    };

    // 3. Hierarchical Responsive Ribbon (Scrollable on small monitors, workspace-aware)
    egui::TopBottomPanel::top("ribbon_bar")
        .max_height(panel_max_h)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_viewport)
                .inner_margin(egui::Margin::symmetric(8, 4)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let ag_fill = if state.show_agentic {
                    tokens.accent.gamma_multiply(0.32)
                } else {
                    tokens.accent.gamma_multiply(0.14)
                };
                let ag_btn =
                    egui::Button::new(RichText::new("Agentic").strong().color(Color32::WHITE))
                        .fill(ag_fill)
                        .stroke(Stroke::new(1.5_f32, tokens.accent))
                        .corner_radius(egui::CornerRadius::same(8))
                        .min_size(ag_min);
                if ui
                    .add(ag_btn)
                    .on_hover_text("Asistente Agentic transversal (independiente de workspaces)")
                    .clicked()
                {
                    state.show_agentic = !state.show_agentic;
                }
                ui.add_space(6.0);

                egui::Frame::NONE
                    .fill(tokens.bg_ribbon)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .show(ui, |ui| {
                        egui::ScrollArea::horizontal()
                            .auto_shrink([false, true])
                            .max_height(scroll_max_h)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| match state.workspace {
                                    WorkspaceKind::Sketch => {
                                        super::ribbon_sketch::draw_sketch_ribbon(
                                            ui, state, sketch, camera, tokens, actions,
                                        );
                                    }
                                    WorkspaceKind::Surfaces => {
                                        ribbon_group(ui, "Superficies", tokens, |ui| {
                                            if ui.button("Torus").clicked() {
                                                actions.create_torus = true;
                                            }
                                            if ui.button("B-Spline").clicked() {
                                                actions.create_bspline_patch = true;
                                            }
                                            if ui.button("SSI Check").clicked() {
                                                actions.run_ssi = true;
                                            }
                                        });
                                        ribbon_group(ui, "Create", tokens, |ui| {
                                            if icon_ribbon_btn_styled(
                                                ui,
                                                "Extrude",
                                                ToolIconKind::Extrude,
                                                state.feature_op_open,
                                                tokens,
                                                state.icon_style,
                                            ) {
                                                actions.open_extrude = true;
                                            }
                                            if icon_ribbon_btn_styled(
                                                ui,
                                                "Revolve",
                                                ToolIconKind::Revolve,
                                                state.feature_op_open,
                                                tokens,
                                                state.icon_style,
                                            ) {
                                                actions.open_revolve = true;
                                            }
                                        });
                                    }
                                    WorkspaceKind::Am => {
                                        ribbon_group(ui, "Additive (AM)", tokens, |ui| {
                                            let _ = icon_ribbon_btn_styled(
                                                ui,
                                                "Slice B-Rep",
                                                ToolIconKind::SliceAm,
                                                true,
                                                tokens,
                                                state.icon_style,
                                            );
                                            ui.vertical(|ui| {
                                                if ui.small_button("DFM Check").clicked() {
                                                    actions.check_printability = true;
                                                }
                                                if ui.small_button("Field Lattice").clicked() {
                                                    actions.apply_field_lattice = true;
                                                }
                                                if ui.small_button("STL Out").clicked() {
                                                    actions.export_stl = true;
                                                }
                                                if ui.small_button("3MF Out").clicked() {
                                                    actions.export_3mf = true;
                                                }
                                            });
                                        });
                                    }
                                    WorkspaceKind::Assembly => {
                                        ribbon_group(ui, "Ensamblaje & Mates", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                if ui.button("+ Insertar Parte Activa").clicked() {
                                                    actions.assembly_insert = true;
                                                }
                                                if ui.button("STEP Out").clicked() {
                                                    actions.export_step = true;
                                                }
                                                if ui.button("STEP In").clicked() {
                                                    actions.import_step = true;
                                                }
                                            });
                                        });
                                    }
                                    WorkspaceKind::Drawing => {
                                        ribbon_group(ui, "Drawing & Export", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                if ui.button("HLR 2D").clicked() {
                                                    actions.project_hlr = true;
                                                }
                                                if ui.button("STEP Out").clicked() {
                                                    actions.export_step = true;
                                                }
                                                if ui.button("STEP In").clicked() {
                                                    actions.import_step = true;
                                                }
                                            });
                                        });
                                    }
                                    WorkspaceKind::Render => {
                                        ribbon_group(ui, "Motor PBR Tiempo Real", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label("Entorno:");
                                                for env in RenderEnvPreset::ALL {
                                                    ui.selectable_value(
                                                        &mut state.render_settings.env_preset,
                                                        env,
                                                        env.label(),
                                                    );
                                                }
                                            });
                                        });
                                        ribbon_group(ui, "Superficie & Luz", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.add(
                                                    egui::DragValue::new(
                                                        &mut state.render_settings.metallic,
                                                    )
                                                    .range(0.0..=1.0)
                                                    .speed(0.02)
                                                    .prefix("Metálico: "),
                                                );
                                                ui.add(
                                                    egui::DragValue::new(
                                                        &mut state.render_settings.roughness,
                                                    )
                                                    .range(0.05..=1.0)
                                                    .speed(0.02)
                                                    .prefix("Rugosidad: "),
                                                );
                                                ui.add(
                                                    egui::DragValue::new(
                                                        &mut state.render_settings.exposure,
                                                    )
                                                    .range(0.3..=2.5)
                                                    .speed(0.05)
                                                    .prefix("Exp: "),
                                                );
                                                ui.add(
                                                    egui::DragValue::new(
                                                        &mut state.render_settings.ao_strength,
                                                    )
                                                    .range(0.0..=1.0)
                                                    .speed(0.02)
                                                    .prefix("AO: "),
                                                );
                                                ui.add(
                                                    egui::DragValue::new(
                                                        &mut state.render_settings.rim_strength,
                                                    )
                                                    .range(0.0..=1.0)
                                                    .speed(0.02)
                                                    .prefix("Rim: "),
                                                );
                                                ui.checkbox(
                                                    &mut state.render_settings.show_edges,
                                                    "Aristas",
                                                );
                                                ui.checkbox(
                                                    &mut state.render_settings.show_grid,
                                                    "Grilla",
                                                );
                                            });
                                        });
                                    }
                                    WorkspaceKind::Simulation => {
                                        ribbon_group(
                                            ui,
                                            "Simulación & Validación",
                                            tokens,
                                            |ui| {
                                                ui.horizontal(|ui| {
                                                    if ui.button("DFM Check").clicked() {
                                                        actions.check_printability = true;
                                                    }
                                                    ui.add_enabled(
                                                        false,
                                                        egui::Button::new("Cargas (Previsto)"),
                                                    );
                                                    ui.add_enabled(
                                                        false,
                                                        egui::Button::new(
                                                            "Restricciones (Previsto)",
                                                        ),
                                                    );
                                                });
                                            },
                                        );
                                    }
                                    WorkspaceKind::SheetMetal => {
                                        ribbon_group(ui, "Chapa Metálica", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                if ui.button("Base Flange + Unfold").clicked() {
                                                    actions.sheet_unfold = true;
                                                }
                                                if ui.small_button("DXF Out").clicked() {
                                                    actions.export_dxf = true;
                                                }
                                            });
                                        });
                                    }
                                    WorkspaceKind::StructuresWeld => {
                                        ribbon_group(ui, "Estructuras & Perfiles", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                if ui.button("Square Tube").clicked() {
                                                    actions.build_frame = true;
                                                }
                                                if ui.small_button("Measure").clicked() {
                                                    actions.measure_solid = true;
                                                }
                                            });
                                        });
                                    }
                                    WorkspaceKind::Cam => {
                                        ribbon_group(ui, "Fabricación CAM / CNC", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                if ui.button("Contour G-Code").clicked() {
                                                    actions.generate_gcode = true;
                                                }
                                                if ui.small_button("DFM Check").clicked() {
                                                    actions.check_printability = true;
                                                }
                                            });
                                        });
                                    }
                                    WorkspaceKind::Animation => {
                                        ribbon_group(ui, "Animación & Movimiento", tokens, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.add_enabled(
                                                    false,
                                                    egui::Button::new(
                                                        "Vista Explosionada (Previsto)",
                                                    ),
                                                );
                                                ui.add_enabled(
                                                    false,
                                                    egui::Button::new(
                                                        "Estudio Movimiento (Previsto)",
                                                    ),
                                                );
                                            });
                                        });
                                    }
                                    _ => {
                                        super::ribbon_model3d::draw_model3d_ribbon(
                                            ui, state, tokens, actions,
                                        );
                                    }
                                });
                            });
                    });
            });
        });
}

pub(super) fn ribbon_group(
    ui: &mut egui::Ui,
    title: &str,
    tokens: ThemeTokens,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let group_res = ui.vertical(|ui| {
        ui.horizontal(add_contents);
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.label(RichText::new(title).size(10.0).color(tokens.text_dim));
        });
    });
    let sep_h = group_res.response.rect.height().clamp(44.0, 74.0);
    let (sep_rect, _) = ui.allocate_exact_size(egui::vec2(6.0, sep_h), egui::Sense::hover());
    if ui.is_rect_visible(sep_rect) {
        ui.painter().vline(
            sep_rect.center().x,
            sep_rect.y_range(),
            Stroke::new(1.0_f32, tokens.border),
        );
    }
}

pub(super) fn icon_only_ribbon_btn(
    ui: &mut egui::Ui,
    tooltip: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
    icon_style: IconStyle,
) -> bool {
    let size = egui::vec2(38.0, 42.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            tokens.accent.gamma_multiply(0.28)
        } else if response.hovered() {
            tokens.bg_prop
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            Stroke::new(1.0_f32, tokens.accent)
        } else if response.hovered() {
            Stroke::new(1.0_f32, tokens.border)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(4),
            fill,
            border,
            egui::StrokeKind::Inside,
        );
        let icon_rect = Rect::from_center_size(rect.center(), egui::vec2(26.0, 26.0));
        let icon_color = if active || response.hovered() {
            tokens.accent_bright
        } else {
            tokens.text_dim
        };
        draw_tool_icon_styled(ui.painter(), icon_rect, kind, icon_color, icon_style);
    }
    response.on_hover_text(tooltip).clicked()
}

pub(super) fn icon_ribbon_btn_styled(
    ui: &mut egui::Ui,
    label: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
    icon_style: IconStyle,
) -> bool {
    let size = egui::vec2(58.0, 48.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            tokens.accent.gamma_multiply(0.28)
        } else if response.hovered() {
            tokens.bg_prop
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            Stroke::new(1.0_f32, tokens.accent)
        } else if response.hovered() {
            Stroke::new(1.0_f32, tokens.border)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(2),
            fill,
            border,
            egui::StrokeKind::Inside,
        );

        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 17.0),
            egui::vec2(26.0, 26.0),
        );
        let icon_color = if active || response.hovered() {
            tokens.accent_bright
        } else {
            tokens.text_dim
        };
        let label_color = if active || response.hovered() {
            tokens.text
        } else {
            tokens.text_dim
        };
        draw_tool_icon_styled(ui.painter(), icon_rect, kind, icon_color, icon_style);
        ui.painter().text(
            Pos2::new(rect.center().x, rect.bottom() - 10.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(10.5),
            label_color,
        );
    }
    response.clicked()
}
