//! Top menu bar, quick-access bar, workspace tabs, and ribbon groups.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};

use crate::icons::{draw_tool_icon, ToolIconKind};
use crate::preferences::{LayoutPreset, PreferencesTab};
use crate::theme::{ThemeMode, ThemeTokens};

use super::{MaterialKind, PrimitiveKind, UiActions, UiState, WorkspaceKind};

pub fn draw_top_chrome(
    ctx: &egui::Context,
    state: &mut UiState,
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

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(format!("UI: {}", state.layout_preset.code()))
                        .on_hover_text("Cambiar perfil de interfaz (Edit -> Preferences)")
                        .clicked()
                    {
                        state.prefs_tab = PreferencesTab::Layout;
                        state.show_preferences = true;
                    }
                });
            });
        });

    // 1. Quick Access & Engineering Bar
    egui::TopBottomPanel::top("quick_access_bar")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_title)
                .inner_margin(egui::Margin::symmetric(10, 4))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            if state.workspace == WorkspaceKind::Mesh {
                draw_mesh_ribbon_groups(ui, state, tokens, actions);
                return;
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(state.can_undo, egui::Button::new("Undo"))
                    .on_hover_text("Ctrl+Z")
                    .clicked()
                {
                    actions.undo_requested = true;
                }
                if ui
                    .add_enabled(state.can_redo, egui::Button::new("Redo"))
                    .on_hover_text("Ctrl+Y")
                    .clicked()
                {
                    actions.redo_requested = true;
                }
                ui.separator();

                ui.add(
                    egui::TextEdit::singleline(&mut state.project_path)
                        .desired_width(92.0)
                        .hint_text("Part1.zcc"),
                );
                if ui.button("Save").on_hover_text("Ctrl+S (.zcc)").clicked() {
                    actions.save_requested = true;
                }
                if ui.button("Open").on_hover_text("Ctrl+O (.zcc)").clicked() {
                    actions.load_requested = true;
                }
                ui.separator();

                egui::ComboBox::from_id_salt("material_combo")
                    .selected_text(state.material.label())
                    .width(125.0)
                    .show_ui(ui, |ui| {
                        for mat in [
                            MaterialKind::Aluminum6061,
                            MaterialKind::PlaMatte,
                            MaterialKind::Steel1045,
                        ] {
                            ui.selectable_value(&mut state.material, mat, mat.label());
                        }
                    });

                let _ = ui.button(
                    RichText::new("fx")
                        .italics()
                        .strong()
                        .color(tokens.accent_bright),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Zen (F12)").clicked() {
                        state.zen_mode = true;
                    }
                    let theme_lbl = match state.theme_mode {
                        ThemeMode::Dark => "Light",
                        ThemeMode::Light => "Dark",
                    };
                    if ui.button(theme_lbl).clicked() {
                        state.theme_mode = match state.theme_mode {
                            ThemeMode::Dark => ThemeMode::Light,
                            ThemeMode::Light => ThemeMode::Dark,
                        };
                        actions.theme_changed = true;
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
        draw_ribbon_bar(ctx, state, tokens, actions);
        draw_workspace_tabs(ctx, state, tokens);
    } else if matches!(state.layout_preset, LayoutPreset::B3d | LayoutPreset::Os3d) {
        draw_workspace_tabs(ctx, state, tokens);
    } else {
        draw_workspace_tabs(ctx, state, tokens);
        draw_ribbon_bar(ctx, state, tokens, actions);
    }
}

fn draw_workspace_tabs(ctx: &egui::Context, state: &mut UiState, tokens: ThemeTokens) {
    egui::TopBottomPanel::top("workspace_tabs")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for ws in WorkspaceKind::ALL {
                    let selected = state.workspace == ws;
                    if ui.selectable_label(selected, ws.label()).clicked() {
                        state.workspace = ws;
                    }
                }
            });
        });
}

fn draw_ribbon_bar(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    // 3. Hierarchical Ribbon (Big Buttons + Compact Stacks)
    egui::TopBottomPanel::top("ribbon_bar")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_ribbon)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            if state.workspace == WorkspaceKind::Mesh {
                draw_mesh_ribbon_groups(ui, state, tokens, actions);
                return;
            }
            ui.horizontal(|ui| {
                // Group: Sketch
                ribbon_group(ui, "Sketch", tokens, |ui| {
                    if icon_ribbon_btn(
                        ui,
                        "2D Sketch",
                        ToolIconKind::Sketch2D,
                        state.workspace == WorkspaceKind::Sketch,
                        tokens,
                    ) {
                        state.workspace = WorkspaceKind::Sketch;
                    }
                });

                // Group: Create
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
                    ui.vertical(|ui| {
                        for kind in PrimitiveKind::ALL {
                            let selected =
                                state.primitive == kind && state.active_entity_id.is_some();
                            if ui.selectable_label(selected, kind.short_label()).clicked() {
                                state.primitive = kind;
                                state.active_entity_id = Some(1);
                                state.show_properties = true;
                                actions.rebuild_active = true;
                            }
                        }
                    });
                    if icon_ribbon_btn(
                        ui,
                        "Revolve",
                        ToolIconKind::Revolve,
                        state.feature_op_open,
                        tokens,
                    ) {
                        actions.open_revolve = true;
                    }
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Sweep");
                        let _ = ui.small_button("Loft");
                        let _ = ui.small_button("Coil");
                    });
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Hole");
                        let _ = ui.small_button("Slot");
                        let _ = ui.small_button("Rib");
                    });
                });

                // Group: Modify
                ribbon_group(ui, "Modify", tokens, |ui| {
                    let _ = icon_ribbon_btn(ui, "Fillet", ToolIconKind::Fillet, false, tokens);
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Chamfer");
                        let _ = ui.small_button("Shell");
                        let _ = ui.small_button("Boolean");
                    });
                });

                // Group: Work Features
                ribbon_group(ui, "Work Features", tokens, |ui| {
                    let _ = icon_ribbon_btn(ui, "Plane", ToolIconKind::Plane, false, tokens);
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Axis");
                        let _ = ui.small_button("Point");
                        let _ = ui.small_button("UCS");
                    });
                });

                // Group: Additive (AM)
                ribbon_group(ui, "Additive (AM)", tokens, |ui| {
                    let _ = icon_ribbon_btn(
                        ui,
                        "Slice B-Rep",
                        ToolIconKind::SliceAm,
                        state.workspace == WorkspaceKind::Am,
                        tokens,
                    );
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Gyroid Infill");
                        let _ = ui.small_button("Supports");
                        let _ = ui.small_button("G-Code");
                    });
                });
            });
        });
}

fn ribbon_group(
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

fn icon_ribbon_btn(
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
        draw_tool_icon(ui.painter(), icon_rect, kind, tokens.accent_bright);
        ui.painter().text(
            Pos2::new(rect.center().x, rect.bottom() - 10.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(10.5),
            tokens.text,
        );
    }
    response.clicked()
}

fn draw_mesh_ribbon_groups(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    use crate::mesh_ws::{MeshDatumPlane, MeshOpKind, MeshPayload};

    ui.horizontal(|ui| {
        ribbon_group(ui, "Import Mesh", tokens, |ui| {
            ui.vertical(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.mesh_ws.import_path)
                        .hint_text("path/to/model.stl or .obj")
                        .desired_width(180.0),
                );
                ui.horizontal(|ui| {
                    if ui.small_button("Import STL/OBJ").clicked() {
                        actions.import_mesh_requested = true;
                    }
                    if ui.small_button("Sample Cube").clicked() {
                        state
                            .mesh_ws
                            .load_payload("SampleCube", MeshPayload::sample_box(16.0, 16.0, 16.0));
                        state.show_properties = true;
                        actions.rebuild_mesh_requested = true;
                    }
                });
            });
        });

        let has_mesh = state.mesh_ws.source_mesh.is_some();
        ribbon_group(ui, "Transform & Datum", tokens, |ui| {
            ui.add_enabled_ui(has_mesh, |ui| {
                ui.vertical(|ui| {
                    if ui.small_button("Move / Scale").clicked() {
                        actions.add_mesh_op = Some(MeshOpKind::Transform {
                            translate: [10.0, 0.0, 0.0],
                            rotate_deg: [0.0, 0.0, 0.0],
                            scale: 1.0,
                        });
                    }
                    if ui.small_button("Mirror (YZ Datum)").clicked() {
                        actions.add_mesh_op = Some(MeshOpKind::Mirror {
                            plane: MeshDatumPlane::YZ,
                            keep_original: true,
                        });
                    }
                });
            });
        });

        ribbon_group(ui, "Pattern", tokens, |ui| {
            ui.add_enabled_ui(has_mesh, |ui| {
                ui.vertical(|ui| {
                    if ui.small_button("Linear Pattern").clicked() {
                        actions.add_mesh_op = Some(MeshOpKind::PatternLinear {
                            direction: [1.0, 0.0, 0.0],
                            count: 3,
                            spacing: 24.0,
                        });
                    }
                    if ui.small_button("Circular Pattern").clicked() {
                        actions.add_mesh_op = Some(MeshOpKind::PatternCircular {
                            axis: [0.0, 0.0, 1.0],
                            count: 4,
                            angle_deg: 360.0,
                        });
                    }
                });
            });
        });

        ribbon_group(ui, "Repair", tokens, |ui| {
            ui.add_enabled_ui(has_mesh, |ui| {
                if ui.small_button("Weld & Clean").clicked() {
                    actions.add_mesh_op = Some(MeshOpKind::Clean {
                        weld_tol: 1e-4,
                        flip_normals: false,
                    });
                }
            });
        });
    });
}
