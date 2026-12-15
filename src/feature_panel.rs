//! Contextual Property Panel for `Extrude` and `Revolve` feature operations.

use eframe::egui::{self, RichText};

use crate::feature_op::{
    BooleanMode, ExtrudeDir, FeatureOpKind, FeatureOpState, FeaturePanelAction,
};
use crate::preferences::OpPanelSide;
use crate::theme::ThemeTokens;

/// Draws the contextual Property Panel for `Extrude` / `Revolve` on the side defined by the active layout preset.
pub fn draw_feature_property_panel(
    ctx: &egui::Context,
    state: &mut FeatureOpState,
    tokens: ThemeTokens,
    side: OpPanelSide,
    unified_ops: bool,
) -> FeaturePanelAction {
    let Some(op) = state.active.as_mut() else {
        return FeaturePanelAction::None;
    };

    let mut changed = false;
    let mut action = FeaturePanelAction::None;
    let title = format!("Opciones: {} — {}", op.kind.title(), op.target_name);

    let side_panel = match side {
        OpPanelSide::Left => egui::SidePanel::left("feature_op_side"),
        OpPanelSide::Right => egui::SidePanel::right("feature_op_side"),
    };

    side_panel
        .default_width(275.0)
        .resizable(false)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_viewport)
                .inner_margin(egui::Margin::same(6)),
        )
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(10))
                .stroke(egui::Stroke::new(1.0_f32, tokens.accent))
                .show(ui, |ui| {
                    ui.strong(title);
                    ui.label(
                        RichText::new(format!(
                            "Objetivo: {} (ID #{})",
                            op.target_name, op.target_entity_id
                        ))
                        .small()
                        .color(tokens.accent_bright),
                    );
                    ui.separator();

                    egui::Grid::new("feature_op_grid")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            match op.kind {
                                FeatureOpKind::Extrude => {
                                    ui.label("Distancia:");
                                    changed |= ui
                                        .add(
                                            egui::DragValue::new(&mut op.distance)
                                                .range(-500.0..=500.0)
                                                .speed(0.25)
                                                .suffix(" mm"),
                                        )
                                        .changed();
                                    ui.end_row();

                                    ui.label("Dirección:");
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
                                    ui.label("Ángulo:");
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

                            ui.label("Operación:");
                            if unified_ops {
                                ui.horizontal(|ui| {
                                    for mode in
                                        [BooleanMode::NewSolid, BooleanMode::Join, BooleanMode::Cut]
                                    {
                                        if ui
                                            .selectable_label(op.operation == mode, mode.label())
                                            .clicked()
                                        {
                                            op.operation = mode;
                                            changed = true;
                                        }
                                    }
                                });
                            } else if op.operation == BooleanMode::Cut {
                                ui.label(
                                    RichText::new("Cut (preconfigurado por Layout)")
                                        .color(tokens.accent_bright),
                                );
                            } else {
                                ui.horizontal(|ui| {
                                    for mode in [BooleanMode::NewSolid, BooleanMode::Join] {
                                        if ui
                                            .selectable_label(op.operation == mode, mode.label())
                                            .clicked()
                                        {
                                            op.operation = mode;
                                            changed = true;
                                        }
                                    }
                                });
                            }
                            ui.end_row();
                        });

                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Preview activo • Alt/Ctrl = arrastre libre • Esc = cancelar",
                        )
                        .small()
                        .color(tokens.text_dim),
                    );
                    ui.separator();

                    ui.horizontal(|ui| {
                        if ui.button("Aceptar").clicked() {
                            action = FeaturePanelAction::Confirm;
                        }
                        if ui.button("Cancelar").clicked() {
                            action = FeaturePanelAction::Cancel;
                        }
                    });
                });
        });

    if changed {
        state.rebuild_ghost();
    }
    action
}
