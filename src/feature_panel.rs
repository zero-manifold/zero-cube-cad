//! Contextual Property Panel for `Extrude` and `Revolve` feature operations.

use eframe::egui::{self, RichText};

use crate::feature_op::{
    BooleanMode, ExtrudeDir, FeatureOpKind, FeatureOpState, FeaturePanelAction,
};
use crate::theme::ThemeTokens;

/// Draws the contextual Property Panel for `Extrude` / `Revolve` with live ghost preview.
pub fn draw_feature_property_panel(
    ctx: &egui::Context,
    state: &mut FeatureOpState,
    tokens: ThemeTokens,
) -> FeaturePanelAction {
    let Some(op) = state.active.as_mut() else {
        return FeaturePanelAction::None;
    };

    let mut changed = false;
    let mut action = FeaturePanelAction::None;
    let title = format!("{} — {}", op.kind.title(), op.target_name);

    egui::Window::new(title)
        .default_pos([255.0, 170.0])
        .default_width(260.0)
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!(
                    "Target: {} (ID #{})",
                    op.target_name, op.target_entity_id
                ))
                .small()
                .color(tokens.accent_bright),
            );
            ui.separator();

            egui::Grid::new("feature_op_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    match op.kind {
                        FeatureOpKind::Extrude => {
                            ui.label("Distance:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut op.distance)
                                        .range(-500.0..=500.0)
                                        .speed(0.25)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Direction:");
                            ui.horizontal(|ui| {
                                for dir in [
                                    ExtrudeDir::Positive,
                                    ExtrudeDir::Negative,
                                    ExtrudeDir::Symmetric,
                                ] {
                                    if ui
                                        .selectable_label(op.direction == dir, dir.label())
                                        .clicked()
                                    {
                                        op.direction = dir;
                                        changed = true;
                                    }
                                }
                            });
                            ui.end_row();
                        }
                        FeatureOpKind::Revolve => {
                            ui.label("Angle:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut op.angle_deg)
                                        .range(1.0..=360.0)
                                        .speed(1.0)
                                        .suffix("°"),
                                )
                                .changed();
                            ui.end_row();
                        }
                    }

                    ui.label("Operation:");
                    ui.horizontal(|ui| {
                        for mode in [BooleanMode::NewSolid, BooleanMode::Join, BooleanMode::Cut] {
                            if ui
                                .selectable_label(op.operation == mode, mode.label())
                                .clicked()
                            {
                                op.operation = mode;
                                changed = true;
                            }
                        }
                    });
                    ui.end_row();
                });

            ui.add_space(6.0);
            ui.label(
                RichText::new("Ghost preview active • Alt/Ctrl = free drag • Esc = cancel")
                    .small()
                    .color(tokens.text_dim),
            );
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    action = FeaturePanelAction::Confirm;
                }
                if ui.button("Cancel").clicked() {
                    action = FeaturePanelAction::Cancel;
                }
            });
        });

    if changed {
        state.rebuild_ghost();
    }
    action
}
