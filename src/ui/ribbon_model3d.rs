//! 3D Modeling Ribbon groups (`Sketch`, `Create`, `Modify`, `Export & Check`, `Work Features`, `Additive`).

use eframe::egui::{self, RichText};

use crate::icons::ToolIconKind;
use crate::theme::ThemeTokens;

use super::ribbon::{icon_ribbon_btn, ribbon_group};
use super::{PrimitiveKind, UiActions, UiState, WorkspaceKind};

pub(super) fn draw_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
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
                let selected = state.primitive == kind && state.active_entity_id.is_some();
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
            if ui.small_button("Hole").clicked() {
                actions.drill_hole = true;
            }
            let _ = ui.small_button("Slot");
            let _ = ui.small_button("Rib");
        });
    });

    // Group: Modify
    ribbon_group(ui, "Modify", tokens, |ui| {
        if icon_ribbon_btn(ui, "Fillet", ToolIconKind::Fillet, false, tokens) {
            actions.apply_fillet = true;
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut state.fillet_radius)
                        .prefix("r:")
                        .speed(0.2)
                        .range(0.1..=50.0),
                );
                if ui.small_button("Chamfer").clicked() {
                    actions.apply_chamfer = true;
                }
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut state.chamfer_distance)
                        .prefix("d:")
                        .speed(0.2)
                        .range(0.1..=50.0),
                );
                ui.add(
                    egui::DragValue::new(&mut state.chamfer_angle)
                        .prefix("a:")
                        .speed(1.0)
                        .range(1.0..=89.0),
                );
            });
            ui.horizontal(|ui| {
                if ui.small_button("Shell").clicked() {
                    actions.apply_shell = true;
                }
                ui.add(
                    egui::DragValue::new(&mut state.shell_thickness)
                        .prefix("t:")
                        .speed(0.1)
                        .range(0.1..=20.0),
                );
                if ui.small_button("Pattern").clicked() {
                    actions.apply_pattern = true;
                }
                ui.add(
                    egui::DragValue::new(&mut state.pattern_count)
                        .prefix("n:")
                        .range(1..=12),
                );
                ui.checkbox(&mut state.pattern_circular, "Circ");
            });
            if let Some(lbl) = &state.picked_label {
                ui.label(RichText::new(lbl).small().color(tokens.accent_bright));
            }
        });
    });

    super::ribbon_export::draw_export_check_group(ui, actions, tokens);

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
}
