//! Inspect, Export, and Validation Ribbon group (`INSPECT & EXPORT`).

use eframe::egui;

use super::ribbon::{icon_only_ribbon_btn, ribbon_group};
use super::{UiActions, UiState};
use crate::icons::ToolIconKind;
use crate::theme::ThemeTokens;

pub(super) fn draw_export_check_group(
    ui: &mut egui::Ui,
    state: &UiState,
    actions: &mut UiActions,
    tokens: ThemeTokens,
) {
    ribbon_group(ui, "INSPECT & EXPORT", tokens, |ui| {
        if icon_only_ribbon_btn(
            ui,
            "Measure",
            ToolIconKind::Measure,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.measure_solid = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "HLR 2D",
            ToolIconKind::Hlr2d,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.project_hlr = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "DFM Check",
            ToolIconKind::DfmCheck,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.check_printability = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "Export STEP",
            ToolIconKind::ExportStep,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.export_step = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "Export STL",
            ToolIconKind::ExportStl,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.export_stl = true;
        }
        ui.menu_button("▾", |ui| {
            if ui.button("STEP In").clicked() {
                actions.import_step = true;
                ui.close_menu();
            }
            if ui.button("3MF Out").clicked() {
                actions.export_3mf = true;
                ui.close_menu();
            }
            if ui.button("DXF Out").clicked() {
                actions.export_dxf = true;
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Draft Analysis").clicked() {
                actions.analyze_draft = true;
                ui.close_menu();
            }
            if ui.button("Field Lattice").clicked() {
                actions.apply_field_lattice = true;
                ui.close_menu();
            }
            if ui.button("B-Spline Patch").clicked() {
                actions.create_bspline_patch = true;
                ui.close_menu();
            }
            if ui.button("SSI Check").clicked() {
                actions.run_ssi = true;
                ui.close_menu();
            }
        });
    });
}
