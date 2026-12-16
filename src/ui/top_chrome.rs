//! Top menu bar, workspace tabs, and theme/layout quick controls.

use eframe::egui::{self, Color32, RichText, Stroke};

use crate::camera::OrbitCamera;
use crate::preferences::{LayoutPreset, PreferencesTab};
use crate::sketch_ui::SketchState;
use crate::theme::{ThemeMode, ThemeTokens};

use super::ribbon::draw_ribbon_bar;
use super::{PrimitiveKind, TopWorkspace, UiActions, UiState};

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
                            state.theme_preset = crate::preferences::ThemePreset::detect(
                                state.theme_mode,
                                state.layout_preset,
                                state.icon_style,
                            );
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Help", |ui| {
                    ui.label("ZeroCubeCAD 0.2.x (GPL-3.0)");
                    ui.label("Ctrl+K: Command Palette | Q: Pie Menu");
                    ui.label("T: Toolbar | N: Properties | Ctrl+,: Preferences");
                });

                ui.add_space(6.0);

                let active_top = TopWorkspace::from_workspace(state.workspace);
                let max_ws_w = (ui.available_width() - 230.0).max(140.0);
                egui::Frame::NONE
                    .fill(tokens.bg_panel)
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(6, 2))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .show(ui, |ui| {
                        ui.set_max_width(max_ws_w);
                        egui::ScrollArea::horizontal()
                            .id_salt("top_ws_scroll")
                            .auto_shrink([true, true])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    for top in TopWorkspace::ALL {
                                        let selected = active_top == top;
                                        let text = if selected {
                                            RichText::new(top.label())
                                                .strong()
                                                .color(tokens.accent_bright)
                                        } else {
                                            RichText::new(top.label()).color(tokens.text_dim)
                                        };
                                        if ui.selectable_label(selected, text).clicked()
                                            && !selected
                                        {
                                            state.workspace = top.default_workspace();
                                        }
                                    }
                                });
                            });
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
                        state.theme_preset = crate::preferences::ThemePreset::detect(
                            state.theme_mode,
                            state.layout_preset,
                            state.icon_style,
                        );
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

    if matches!(state.layout_preset, LayoutPreset::F3d | LayoutPreset::Sw3d) {
        // F3D & SW3D: sub-tabs live inside the Ribbon card (top in F3D, bottom in SW3D).
        draw_ribbon_bar(ctx, state, sketch, camera, tokens, actions);
    } else if state.layout_preset != LayoutPreset::B3d {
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
                if state.layout_preset != LayoutPreset::Sw3d {
                    ui.label(RichText::new("Ámbito:").small().color(tokens.text_dim));
                }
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
