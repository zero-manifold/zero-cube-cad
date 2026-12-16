//! Bottom timeline, viewport `T` toolbar, ViewCube/status overlays, and radial pie menu.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use glam::Vec3;

use crate::camera::OrbitCamera;
use crate::commands::AppCommand;
use crate::icons::draw_viewcube;
use crate::navigation::{NavigationScheme, UnitSystem};
use crate::preferences::LayoutPreset;
use crate::theme::ThemeTokens;

use super::{PrimitiveKind, UiActions, UiState};

pub fn draw_bottom_timeline(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    use crate::timeline::FeatureStatus;

    if !state.show_timeline {
        return;
    }
    egui::TopBottomPanel::bottom("bottom_timeline")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_title)
                .inner_margin(egui::Margin::symmetric(10, 4))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong(&state.project_path);
                ui.separator();
                if ui
                    .small_button("|<")
                    .on_hover_text("Roll to start")
                    .clicked()
                {
                    state.timeline.set_rollback(0);
                    actions.timeline_changed = true;
                }
                if ui.small_button("<").on_hover_text("Step back").clicked() {
                    state.timeline.step_back();
                    actions.timeline_changed = true;
                }
                if ui.small_button(">").on_hover_text("Step forward").clicked() {
                    state.timeline.step_forward();
                    actions.timeline_changed = true;
                }
                if ui.small_button(">|").on_hover_text("Roll to end").clicked() {
                    state.timeline.roll_to_end();
                    actions.timeline_changed = true;
                }
                ui.separator();

                let count = state.timeline.features.len();
                for idx in 0..count {
                    if idx == state.timeline.rollback_index {
                        ui.label(RichText::new("||").strong().color(tokens.accent_bright));
                    }
                    let status = state.timeline.status_of(idx);
                    let f = &state.timeline.features[idx];
                    let selected = state.timeline.selected_id == Some(f.id);
                    let text = match status {
                        FeatureStatus::Active => RichText::new(&f.name),
                        FeatureStatus::Suppressed => RichText::new(format!("[S] {}", f.name))
                            .strikethrough()
                            .color(tokens.text_dim),
                        FeatureStatus::RolledBack => RichText::new(&f.name).color(tokens.text_dim),
                    };
                    let resp = ui
                        .selectable_label(selected, text)
                        .on_hover_text(f.kind.short_tag());
                    if resp.clicked() {
                        state.timeline.selected_id = Some(f.id);
                        state.show_properties = true;
                    }
                    if resp.double_clicked() {
                        state.timeline.set_rollback(idx + 1);
                        actions.timeline_changed = true;
                    }
                }
                if state.timeline.rollback_index >= count {
                    ui.label(RichText::new("||").strong().color(tokens.accent_bright));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} | GPL-3.0", state.workspace.label()))
                            .small()
                            .color(tokens.text_dim),
                    );
                    egui::ComboBox::from_id_salt("status_units")
                        .width(68.0)
                        .selected_text(state.unit_system.code())
                        .show_ui(ui, |ui| {
                            for u in UnitSystem::ALL {
                                if ui
                                    .selectable_value(&mut state.unit_system, u, u.label())
                                    .clicked()
                                {
                                    state.units = u.length_unit().to_string();
                                }
                            }
                        });
                    egui::ComboBox::from_id_salt("status_nav")
                        .width(96.0)
                        .selected_text(state.navigation_scheme.short_name())
                        .show_ui(ui, |ui| {
                            for nav in NavigationScheme::ALL {
                                ui.selectable_value(&mut state.navigation_scheme, nav, nav.label());
                            }
                        });
                });
            });
        });
}

pub fn draw_t_toolbar(
    ctx: &egui::Context,
    rect: egui::Rect,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    if !state.show_t_toolbar || state.zen_mode {
        return;
    }

    // F3D: sleek centered floating navigation/display pill at bottom of viewport
    if state.layout_preset == LayoutPreset::F3d {
        egui::Area::new(egui::Id::new("f3d_bottom_nav_bar"))
            .fixed_pos(Pos2::new(
                (rect.center().x - 138.0).max(rect.left() + 12.0),
                rect.bottom() - 40.0,
            ))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(tokens.bg_panel.gamma_multiply(0.92))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let _ = ui.small_button("Orbit").on_hover_text("Orbit (MMB)");
                            let _ = ui.small_button("Look").on_hover_text("Look At");
                            let _ = ui.small_button("Pan").on_hover_text("Pan (Shift+MMB)");
                            let _ = ui.small_button("Zoom").on_hover_text("Zoom (Wheel)");
                            let _ = ui.small_button("Fit").on_hover_text("Zoom Fit (ISO)");
                            ui.separator();
                            let _ = ui.small_button("Grid").on_hover_text("Grid & Snaps");
                            if ui
                                .selectable_label(state.show_properties, "Props")
                                .on_hover_text("Toggle Properties (N)")
                                .clicked()
                            {
                                state.show_properties = !state.show_properties;
                            }
                        });
                    });
            });
        return;
    }

    // OS3D: right-side vertical tool rail (no left Tools box)
    if state.layout_preset == LayoutPreset::Os3d {
        egui::Area::new(egui::Id::new("os3d_right_rail"))
            .fixed_pos(Pos2::new(rect.right() - 40.0, rect.center().y - 70.0))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(tokens.bg_panel.gamma_multiply(0.92))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            if ui
                                .selectable_label(state.show_properties, "Prp")
                                .on_hover_text("Properties (N)")
                                .clicked()
                            {
                                state.show_properties = !state.show_properties;
                            }
                            if ui.small_button("Ms").on_hover_text("Measure").clicked() {
                                actions.measure_solid = true;
                            }
                            if ui.small_button("2D").on_hover_text("HLR 2D").clicked() {
                                actions.project_hlr = true;
                            }
                            if ui.small_button("DFM").on_hover_text("DFM Check").clicked() {
                                actions.check_printability = true;
                            }
                            if ui
                                .small_button("STP")
                                .on_hover_text("Export STEP")
                                .clicked()
                            {
                                actions.export_step = true;
                            }
                        });
                    });
            });
        return;
    }

    // SW3D: Heads-Up View Bar centered at top + compact right-side Task Pane rail
    if state.layout_preset == LayoutPreset::Sw3d {
        egui::Area::new(egui::Id::new("sw3d_headsup_bar"))
            .fixed_pos(Pos2::new(
                (rect.center().x - 110.0).max(rect.left() + 70.0),
                rect.top() + 10.0,
            ))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(tokens.bg_panel.gamma_multiply(0.92))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let _ = ui.small_button("Fit");
                            let _ = ui.small_button("Section");
                            let _ = ui.small_button("Shaded");
                            if ui.small_button("Props").clicked() {
                                state.show_properties = !state.show_properties;
                            }
                        });
                    });
            });
        egui::Area::new(egui::Id::new("sw3d_task_pane_rail"))
            .fixed_pos(Pos2::new(rect.right() - 36.0, rect.top() + 108.0))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(tokens.bg_panel.gamma_multiply(0.92))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            let _ = ui.small_button("Lib").on_hover_text("Design Library");
                            let _ = ui.small_button("Mat").on_hover_text("Appearances");
                            if ui
                                .selectable_label(state.show_properties, "Prp")
                                .on_hover_text("Custom Properties")
                                .clicked()
                            {
                                state.show_properties = !state.show_properties;
                            }
                        });
                    });
            });
        return;
    }

    egui::Area::new(egui::Id::new("viewport_t_toolbar"))
        .fixed_pos(Pos2::new(rect.left() + 10.0, rect.top() + 12.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(tokens.bg_panel.gamma_multiply(0.92))
                .stroke(Stroke::new(1.0_f32, tokens.border))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::same(5))
                .show(ui, |ui| {
                    ui.set_max_width(48.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Tools").size(9.5).color(tokens.text_dim));
                        ui.separator();
                        let _ = ui.small_button("Sel").on_hover_text("Select Filter");
                        let _ = ui
                            .small_button("Meas")
                            .on_hover_text("Measure Distance/Area");
                        let _ = ui.small_button("MBD").on_hover_text("3D Annotations");
                        let _ = ui.small_button("Sect").on_hover_text("Section View");
                        let _ = ui.small_button("Snap").on_hover_text("Snap Settings");
                        ui.separator();
                        for kind in PrimitiveKind::ALL {
                            let short = &kind.short_label()[..3];
                            let selected = state.primitive == kind;
                            if ui
                                .selectable_label(selected, short)
                                .on_hover_text(kind.short_label())
                                .clicked()
                            {
                                state.primitive = kind;
                                state.show_properties = true;
                                actions.rebuild_active = true;
                            }
                        }
                    });
                });
        });
}

pub fn draw_viewport_overlays(
    ctx: &egui::Context,
    rect: egui::Rect,
    camera: &mut OrbitCamera,
    show_viewcube: bool,
    core_status: &str,
    last_ipc_ms: f64,
    tri_count: usize,
) -> Option<AppCommand> {
    let mut triggered = None;

    // 1. Interactive 3D ViewCube + Mini Navigation Bar (top-right)
    if show_viewcube {
        let cube_rect = Rect::from_min_size(
            Pos2::new(rect.right() - 96.0, rect.top() + 12.0),
            egui::vec2(82.0, 82.0),
        );
        egui::Area::new(egui::Id::new("viewcube_3d"))
            .fixed_pos(cube_rect.min)
            .show(ctx, |ui| {
                let (allocated, _) = ui.allocate_exact_size(cube_rect.size(), egui::Sense::hover());
                if let Some(cmd) = draw_viewcube(ui, allocated, camera) {
                    triggered = Some(cmd);
                }
            });
    }

    egui::Area::new(egui::Id::new("viewport_nav_bar"))
        .fixed_pos(Pos2::new(rect.right() - 42.0, rect.top() + 102.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    if ui.small_button("ISO").on_hover_text("Isometric").clicked() {
                        triggered = Some(AppCommand::ViewIso);
                    }
                    if ui
                        .small_button("RST")
                        .on_hover_text("Reset Camera")
                        .clicked()
                    {
                        triggered = Some(AppCommand::ResetCamera);
                    }
                    if ui
                        .small_button("ZEN")
                        .on_hover_text("Toggle Zen (F12)")
                        .clicked()
                    {
                        triggered = Some(AppCommand::ToggleZen);
                    }
                });
            });
        });

    // 2. Dynamic XYZ Triad (bottom-left)
    let origin = egui::pos2(rect.left() + 42.0, rect.bottom() - 56.0);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("xyz_triad"),
    ));
    let len = 24.0_f32;
    for (axis, color, label) in [
        (Vec3::X, Color32::from_rgb(235, 75, 75), "X"),
        (Vec3::Y, Color32::from_rgb(65, 215, 95), "Y"),
        (Vec3::Z, Color32::from_rgb(70, 145, 245), "Z"),
    ] {
        let [dx, dy] = camera.project_axis_2d(axis);
        let tip = egui::pos2(origin.x + dx * len, origin.y + dy * len);
        painter.line_segment([origin, tip], Stroke::new(2.0_f32, color));
        painter.text(
            egui::pos2(tip.x + dx * 8.0, tip.y + dy * 8.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::monospace(10.0),
            color,
        );
    }

    // 3. Live Telemetry HUD (bottom-right)
    egui::Area::new(egui::Id::new("telemetry_hud"))
        .fixed_pos(egui::pos2(rect.right() - 295.0, rect.bottom() - 26.0))
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!(
                    "{core_status}  |  IPC: {last_ipc_ms:.2} ms  |  Tris: {tri_count}"
                ))
                .small()
                .monospace()
                .color(Color32::from_rgb(180, 190, 205)),
            );
        });

    triggered
}

/// Radial Pie Menu triggered by `Q` or right-click inside the viewport (`F19`).
pub fn draw_radial_pie_menu(
    ctx: &egui::Context,
    center: Pos2,
    workspace: super::WorkspaceKind,
    tokens: ThemeTokens,
) -> (Option<AppCommand>, bool) {
    let items: [(&str, AppCommand); 6] = if workspace == super::WorkspaceKind::Sketch {
        [
            ("Line", AppCommand::SketchLine),
            ("Rect", AppCommand::SketchRect),
            ("Circle", AppCommand::SketchCircle),
            ("Arc", AppCommand::SketchArc),
            ("TOP", AppCommand::ViewTop),
            ("Exit Sketch", AppCommand::ExitSketch),
        ]
    } else {
        [
            ("TOP", AppCommand::ViewTop),
            ("ISO", AppCommand::ViewIso),
            ("Cylinder", AppCommand::CreateCylinder),
            ("Sphere", AppCommand::CreateSphere),
            ("Cone", AppCommand::CreateCone),
            ("Box", AppCommand::CreateBox),
        ]
    };

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("radial_pie_menu"),
    ));
    let radius = 78.0_f32;
    painter.circle(
        center,
        18.0_f32,
        tokens.bg_prop,
        Stroke::new(1.5_f32, tokens.accent),
    );

    let pointer = ctx.pointer_hover_pos();
    let clicked = ctx.input(|i| i.pointer.primary_clicked());
    let mut selected = None;

    for (idx, (label, cmd)) in items.iter().enumerate() {
        let angle = (idx as f32) * (std::f32::consts::TAU / 6.0) - std::f32::consts::FRAC_PI_2;
        let item_pos = Pos2::new(
            center.x + angle.cos() * radius,
            center.y + angle.sin() * radius,
        );
        let pill_rect = Rect::from_center_size(item_pos, egui::vec2(74.0, 24.0));
        let hovered = pointer.is_some_and(|p| pill_rect.contains(p));
        let bg = if hovered {
            tokens.accent
        } else {
            tokens.bg_prop
        };
        let border = if hovered {
            tokens.accent_bright
        } else {
            tokens.border
        };
        painter.rect(
            pill_rect,
            egui::CornerRadius::same(3),
            bg,
            Stroke::new(1.2_f32, border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            item_pos,
            egui::Align2::CENTER_CENTER,
            *label,
            egui::FontId::proportional(11.0),
            if hovered { Color32::WHITE } else { tokens.text },
        );
        if hovered && clicked {
            selected = Some(*cmd);
        }
    }

    let close = selected.is_some()
        || ctx.input(|i| i.key_pressed(egui::Key::Escape) || (clicked && selected.is_none()));
    (selected, close)
}
