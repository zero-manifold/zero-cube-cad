//! Top menu bar, quick-access bar, workspace tabs, and ribbon groups.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};

use crate::camera::OrbitCamera;
use crate::icons::{draw_tool_icon, ToolIconKind};
use crate::preferences::{LayoutPreset, PreferencesTab};
use crate::sketch_ui::SketchState;
use crate::theme::{ThemeMode, ThemeTokens};

use super::{PrimitiveKind, RenderEnvPreset, TopWorkspace, UiActions, UiState, WorkspaceKind};

pub fn draw_top_chrome(
    ctx: &egui::Context,
    state: &mut UiState,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
    core_status: &str,
    actions: &mut UiActions,
) {
    // 0. Classic Menu Bar (Logo + File, Edit, View, Insert, Tools, Window, Help)
    egui::TopBottomPanel::top("classic_menu_bar")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_title)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.label(
                    RichText::new(" Z ")
                        .strong()
                        .color(Color32::WHITE)
                        .background_color(tokens.accent),
                );
                ui.strong("ZeroCubeCAD");
                ui.separator();

                ui.menu_button("File", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Archivo:");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.project_path)
                                .desired_width(110.0)
                                .hint_text("Part1.zcc"),
                        );
                    });
                    ui.separator();
                    if ui.button("Save .zcc  (Ctrl+S)").clicked() {
                        actions.save_requested = true;
                        ui.close_menu();
                    }
                    if ui.button("Open .zcc  (Ctrl+O)").clicked() {
                        actions.load_requested = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Reset Part").clicked() {
                        state.primitive = PrimitiveKind::Box;
                        state.width = 20.0;
                        state.height = 15.0;
                        state.depth = 10.0;
                        actions.rebuild_active = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(state.can_undo, egui::Button::new("Undo  (Ctrl+Z)"))
                        .clicked()
                    {
                        actions.undo_requested = true;
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(state.can_redo, egui::Button::new("Redo  (Ctrl+Y)"))
                        .clicked()
                    {
                        actions.redo_requested = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Rebuild Active  (F5)").clicked() {
                        actions.rebuild_active = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Preferences...  (Ctrl+,)").clicked() {
                        state.show_preferences = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui
                        .checkbox(&mut state.show_t_toolbar, "Toolbar (T)")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(&mut state.show_properties, "Properties (N)")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(&mut state.show_viewcube, "ViewCube 3D")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui.checkbox(&mut state.show_timeline, "Timeline").clicked() {
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Zen Mode  (F12)").clicked() {
                        state.zen_mode = !state.zen_mode;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Insert", |ui| {
                    for kind in PrimitiveKind::ALL {
                        if ui.button(kind.short_label()).clicked() {
                            state.primitive = kind;
                            state.show_properties = true;
                            actions.rebuild_active = true;
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Tools", |ui| {
                    if ui.button("Measure").clicked() {
                        state.show_t_toolbar = true;
                        ui.close_menu();
                    }
                    if ui.button("Annotations / MBD").clicked() {
                        state.show_t_toolbar = true;
                        ui.close_menu();
                    }
                    if ui.button("Section View").clicked() {
                        state.show_t_toolbar = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Window", |ui| {
                    ui.label(
                        RichText::new("Layout Presets")
                            .small()
                            .color(tokens.text_dim),
                    );
                    for preset in LayoutPreset::ALL {
                        if ui
                            .radio(state.layout_preset == preset, preset.label())
                            .clicked()
                        {
                            state.layout_preset = preset;
                            if preset == LayoutPreset::B3d {
                                state.show_t_toolbar = true;
                            }
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Help", |ui| {
                    ui.label("ZeroCubeCAD 0.1.x (GPL-3.0)");
                    ui.label("Ctrl+K: Command Palette | Q: Pie Menu");
                    ui.label("T: Toolbar | N: Properties | Ctrl+,: Preferences");
                });

                ui.add_space(12.0);

                let active_top = TopWorkspace::from_workspace(state.workspace);
                egui::Frame::NONE
                    .fill(tokens.bg_panel)
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(6, 2))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .show(ui, |ui| {
                        for top in TopWorkspace::ALL {
                            let selected = active_top == top;
                            let text = if selected {
                                RichText::new(top.label())
                                    .strong()
                                    .color(tokens.accent_bright)
                            } else {
                                RichText::new(top.label()).color(tokens.text_dim)
                            };
                            if ui.selectable_label(selected, text).clicked() && !selected {
                                state.workspace = top.default_workspace();
                            }
                        }
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button("Zen")
                        .on_hover_text("Zen Mode (F12)")
                        .clicked()
                    {
                        state.zen_mode = true;
                    }
                    let theme_lbl = if state.theme_mode.is_dark() {
                        "Light"
                    } else {
                        "Dark"
                    };
                    if ui.small_button(theme_lbl).clicked() {
                        state.theme_mode = if state.theme_mode.is_dark() {
                            ThemeMode::Light
                        } else {
                            ThemeMode::Dark
                        };
                        actions.theme_changed = true;
                    }
                    if ui
                        .small_button(format!("UI: {}", state.layout_preset.code()))
                        .on_hover_text("Cambiar perfil de interfaz (Edit -> Preferences)")
                        .clicked()
                    {
                        state.prefs_tab = PreferencesTab::Layout;
                        state.show_preferences = true;
                    }
                    ui.label(
                        RichText::new(core_status)
                            .small()
                            .color(Color32::from_rgb(52, 211, 153)),
                    );
                });
            });
        });

    if state.layout_preset == LayoutPreset::Sw3d {
        draw_ribbon_bar(ctx, state, sketch, camera, tokens, actions);
        draw_workspace_tabs(ctx, state, tokens);
    } else if matches!(state.layout_preset, LayoutPreset::B3d | LayoutPreset::Os3d) {
        draw_workspace_tabs(ctx, state, tokens);
    } else {
        draw_workspace_tabs(ctx, state, tokens);
        draw_ribbon_bar(ctx, state, sketch, camera, tokens, actions);
    }
}

fn draw_workspace_tabs(ctx: &egui::Context, state: &mut UiState, tokens: ThemeTokens) {
    let active_top = TopWorkspace::from_workspace(state.workspace);
    let subs = active_top.sub_workspaces();
    if subs.len() <= 1 {
        return;
    }
    egui::TopBottomPanel::top("workspace_tabs")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::symmetric(8, 2))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Ámbito:").small().color(tokens.text_dim));
                for &ws in subs {
                    let selected = state.workspace == ws;
                    if ui
                        .selectable_label(selected, RichText::new(ws.label()).small())
                        .clicked()
                    {
                        state.workspace = ws;
                    }
                }
            });
        });
}

fn draw_ribbon_bar(
    ctx: &egui::Context,
    state: &mut UiState,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    // 3. Hierarchical Responsive Ribbon (Scrollable on small monitors, workspace-aware)
    egui::TopBottomPanel::top("ribbon_bar")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_viewport)
                .inner_margin(egui::Margin::symmetric(8, 5)),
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
                        .min_size(egui::vec2(78.0, 56.0));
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
                                            if icon_ribbon_btn(
                                                ui,
                                                "Extrude",
                                                ToolIconKind::Extrude,
                                                state.feature_op_open,
                                                tokens,
                                            ) {
                                                actions.open_extrude = true;
                                            }
                                            if icon_ribbon_btn(
                                                ui,
                                                "Revolve",
                                                ToolIconKind::Revolve,
                                                state.feature_op_open,
                                                tokens,
                                            ) {
                                                actions.open_revolve = true;
                                            }
                                        });
                                    }
                                    WorkspaceKind::Am => {
                                        ribbon_group(ui, "Additive (AM)", tokens, |ui| {
                                            let _ = icon_ribbon_btn(
                                                ui,
                                                "Slice B-Rep",
                                                ToolIconKind::SliceAm,
                                                true,
                                                tokens,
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
    ui.vertical(|ui| {
        ui.horizontal(add_contents);
        ui.label(RichText::new(title).size(10.0).color(tokens.text_dim));
    });
    ui.separator();
}

pub(super) fn icon_ribbon_btn(
    ui: &mut egui::Ui,
    label: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
) -> bool {
    let size = egui::vec2(66.0, 52.0);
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
        draw_tool_icon(ui.painter(), icon_rect, kind, icon_color);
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
