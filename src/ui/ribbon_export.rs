//! Export, Field Lattice, HLR 2D, and DFM Check ribbon group.

use eframe::egui;

use super::ribbon::ribbon_group;
use super::UiActions;
use crate::theme::ThemeTokens;

pub(super) fn draw_export_check_group(
    ui: &mut egui::Ui,
    actions: &mut UiActions,
    tokens: ThemeTokens,
) {
    ribbon_group(ui, "Export & Check", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if ui.small_button("STEP Out").clicked() {
                    actions.export_step = true;
                }
                if ui.small_button("STEP In").clicked() {
                    actions.import_step = true;
                }
                if ui.small_button("STL Out").clicked() {
                    actions.export_stl = true;
                }
                if ui.small_button("3MF Out").clicked() {
                    actions.export_3mf = true;
                }
                if ui.small_button("DXF Out").clicked() {
                    actions.export_dxf = true;
                }
            });
            ui.horizontal(|ui| {
                if ui.small_button("Field Lattice").clicked() {
                    actions.apply_field_lattice = true;
                }
                if ui.small_button("HLR 2D").clicked() {
                    actions.project_hlr = true;
                }
                if ui.small_button("DFM Check").clicked() {
                    actions.check_printability = true;
                }
                if ui.small_button("Measure").clicked() {
                    actions.measure_solid = true;
                }
                if ui.small_button("Draft").clicked() {
                    actions.analyze_draft = true;
                }
                if ui.small_button("Torus").clicked() {
                    actions.create_torus = true;
                }
                if ui.small_button("B-Spline").clicked() {
                    actions.create_bspline_patch = true;
                }
                if ui.small_button("SSI Check").clicked() {
                    actions.run_ssi = true;
                }
            });
        });
    });
}
