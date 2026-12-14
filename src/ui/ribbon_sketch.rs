//! Dedicated 2D Sketch Ribbon groups (`Plano`, `Crear`, `Restringir`, `Salir`).

use eframe::egui::{self, RichText};

use crate::camera::OrbitCamera;
use crate::sketch_ui::{ConstraintGlyph, SketchPlane, SketchState, SketchTool};
use crate::theme::ThemeTokens;

use super::ribbon::ribbon_group;
use super::{UiActions, UiState, WorkspaceKind};

pub(super) fn draw_sketch_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    // Group: Plane
    ribbon_group(ui, "Plano", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for plane in [SketchPlane::Xy, SketchPlane::Xz, SketchPlane::Yz] {
                    if ui
                        .selectable_label(sketch.plane == plane, plane.label())
                        .clicked()
                    {
                        sketch.plane = plane;
                        plane.align_camera(camera);
                    }
                }
            });
            ui.label(
                RichText::new(format!("Entidades: {}", sketch.shapes.len()))
                    .small()
                    .color(tokens.text_dim),
            );
        });
    });

    // Group: Create 2D entities
    ribbon_group(ui, "Crear", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for tool in SketchTool::ALL {
                    if ui
                        .selectable_label(sketch.tool == tool, tool.label())
                        .clicked()
                    {
                        sketch.tool = tool;
                        sketch.pending_pts.clear();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut sketch.grid_snap, "Snap");
                ui.checkbox(&mut sketch.construction_mode, "Constructiva");
                if ui.small_button("H").on_hover_text("Horizontal").clicked() {
                    sketch.apply_constraint_glyph(ConstraintGlyph::Horizontal);
                }
                if ui.small_button("V").on_hover_text("Vertical").clicked() {
                    sketch.apply_constraint_glyph(ConstraintGlyph::Vertical);
                }
                if ui
                    .small_button("Mirror")
                    .on_hover_text("Simetría eje Y")
                    .clicked()
                {
                    sketch.mirror_all_x();
                }
                if ui
                    .small_button("LinPat")
                    .on_hover_text("Patrón lineal +15 mm (×3)")
                    .clicked()
                {
                    sketch.linear_pattern_selected(15.0, 3);
                }
                if ui.small_button("Clear").clicked() {
                    sketch.shapes.clear();
                    sketch.pending_pts.clear();
                    sketch.selected = None;
                }
            });
        });
    });

    // Group: Dimensions & Constraints
    ribbon_group(ui, "Cota / Restringir", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Dim:").small().color(tokens.text_dim));
                let dim_edit = ui.add(
                    egui::TextEdit::singleline(&mut sketch.dim_input)
                        .desired_width(64.0)
                        .hint_text(state.unit_system.length_unit()),
                );
                if (dim_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || ui.small_button("Set").clicked()
                {
                    let normalized = sketch.dim_input.trim().replace(',', ".");
                    if let Ok(v) = normalized.parse::<f64>() {
                        sketch.apply_live_dimension(v);
                    } else {
                        sketch.conflict = true;
                    }
                }
            });
            if sketch.conflict {
                ui.label(
                    RichText::new("Valor inválido (> 0.01)")
                        .small()
                        .color(egui::Color32::from_rgb(248, 113, 113)),
                );
            } else {
                ui.label(
                    RichText::new("H / V auto-inferido al trazar")
                        .small()
                        .color(tokens.text_dim),
                );
            }
        });
    });

    // Group: Exit Sketch
    ribbon_group(ui, "Salir", tokens, |ui| {
        ui.vertical(|ui| {
            if ui
                .button(
                    RichText::new("Finish Sketch")
                        .strong()
                        .color(tokens.accent_bright),
                )
                .clicked()
            {
                actions.finish_sketch = true;
            }
            if ui.small_button("Cancelar").clicked() {
                sketch.pending_pts.clear();
                state.workspace = WorkspaceKind::Model3D;
            }
        });
    });
}
