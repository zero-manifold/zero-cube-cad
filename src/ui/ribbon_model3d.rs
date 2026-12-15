//! 3D Modeling Ribbon groups (`Sketch`, `Create`, `Modify`, `Export & Check`, `Work Features`, `Additive`).

use eframe::egui::{self, RichText};

use crate::icons::ToolIconKind;
use crate::theme::ThemeTokens;

use super::ribbon::{icon_ribbon_btn_styled, ribbon_group};
use super::{PrimitiveKind, UiActions, UiState, WorkspaceKind};

pub(super) fn draw_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    // Group: Sketch
    ribbon_group(ui, "Sketch", tokens, |ui| {
        if icon_ribbon_btn_styled(
            ui,
            "2D Sketch",
            ToolIconKind::Sketch2D,
            state.workspace == WorkspaceKind::Sketch,
            tokens,
            state.icon_style,
        ) {
            state.workspace = WorkspaceKind::Sketch;
        }
    });

    // Group: Create
    let unified_ops = state.layout_preset.uses_unified_solid_ops();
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
        if !unified_ops
            && icon_ribbon_btn_styled(
                ui,
                "Extrude Cut",
                ToolIconKind::ExtrudeCut,
                false,
                tokens,
                state.icon_style,
            )
        {
            actions.open_extrude_cut = true;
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
        if !unified_ops
            && icon_ribbon_btn_styled(
                ui,
                "Revolve Cut",
                ToolIconKind::RevolveCut,
                false,
                tokens,
                state.icon_style,
            )
        {
            actions.open_revolve_cut = true;
        }
        let _ = icon_ribbon_btn_styled(
            ui,
            "Sweep",
            ToolIconKind::Sweep,
            false,
            tokens,
            state.icon_style,
        );
        let _ = icon_ribbon_btn_styled(
            ui,
            "Loft",
            ToolIconKind::Loft,
            false,
            tokens,
            state.icon_style,
        );
        if icon_ribbon_btn_styled(
            ui,
            "Hole",
            ToolIconKind::Hole,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.drill_hole = true;
        }
        ui.vertical(|ui| {
            if !unified_ops {
                let _ = ui.small_button("Sweep Cut");
                let _ = ui.small_button("Loft Cut");
            } else {
                let _ = ui.small_button("Coil");
            }
            let _ = ui.small_button("Slot");
            let _ = ui.small_button("Rib");
        });
    });

    // Group: Modify
    ribbon_group(ui, "Modify", tokens, |ui| {
        if icon_ribbon_btn_styled(
            ui,
            "Fillet",
            ToolIconKind::Fillet,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_fillet = true;
        }
        if icon_ribbon_btn_styled(
            ui,
            "Chamfer",
            ToolIconKind::Chamfer,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_chamfer = true;
        }
        if icon_ribbon_btn_styled(
            ui,
            "Shell",
            ToolIconKind::Shell,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_shell = true;
        }
        if icon_ribbon_btn_styled(
            ui,
            "Pattern",
            ToolIconKind::Pattern,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_pattern = true;
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut state.fillet_radius)
                        .prefix("r:")
                        .speed(0.2)
                        .range(0.1..=50.0),
                );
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
                ui.add(
                    egui::DragValue::new(&mut state.shell_thickness)
                        .prefix("t:")
                        .speed(0.1)
                        .range(0.1..=20.0),
                );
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
        let _ = icon_ribbon_btn_styled(
            ui,
            "Plane",
            ToolIconKind::Plane,
            false,
            tokens,
            state.icon_style,
        );
        ui.vertical(|ui| {
            let _ = ui.small_button("Axis");
            let _ = ui.small_button("Point");
            let _ = ui.small_button("UCS");
        });
    });

    // Group: Additive (AM)
    ribbon_group(ui, "Additive (AM)", tokens, |ui| {
        let _ = icon_ribbon_btn_styled(
            ui,
            "Slice B-Rep",
            ToolIconKind::SliceAm,
            state.workspace == WorkspaceKind::Am,
            tokens,
            state.icon_style,
        );
        ui.vertical(|ui| {
            let _ = ui.small_button("Gyroid Infill");
            let _ = ui.small_button("Supports");
            let _ = ui.small_button("G-Code");
        });
    });
}
