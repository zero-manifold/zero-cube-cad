//! Viewport-first right-side split dock for `LayoutPreset::B3d` (Outliner top + vertical Ámbito icon rail & ops bottom).

use eframe::egui::{self, Color32, Rect, RichText, Stroke};

use crate::camera::OrbitCamera;
use crate::icons::{draw_tool_icon_styled, ToolIconKind};
use crate::sketch_ui::SketchState;
use crate::theme::ThemeTokens;

use super::browser::draw_browser_tree_contents;
use super::ribbon_model3d::select_primitive;
use super::{PrimitiveKind, UiActions, UiState, WorkspaceKind};

fn ambito_icon(ws: WorkspaceKind) -> ToolIconKind {
    match ws {
        WorkspaceKind::Model3D => ToolIconKind::BoxPrim,
        WorkspaceKind::Sketch => ToolIconKind::Sketch2D,
        WorkspaceKind::Surfaces => ToolIconKind::BSplinePatch,
        WorkspaceKind::SheetMetal => ToolIconKind::Shell,
        WorkspaceKind::StructuresWeld => ToolIconKind::Axis,
        WorkspaceKind::Mesh => ToolIconKind::FieldLattice,
        WorkspaceKind::Am | WorkspaceKind::Cam => ToolIconKind::SliceAm,
        _ => ToolIconKind::Plane,
    }
}

fn b3d_op_btn(
    ui: &mut egui::Ui,
    label: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
    state: &UiState,
) -> bool {
    ui.horizontal(|ui| {
        let (rect, icon_resp) =
            ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
        if ui.is_rect_visible(rect) {
            let col = if active {
                tokens.accent_bright
            } else {
                tokens.text_dim
            };
            draw_tool_icon_styled(ui.painter(), rect, kind, col, state.icon_style);
        }
        let btn_resp = ui.selectable_label(active, label);
        icon_resp.clicked() || btn_resp.clicked()
    })
    .inner
}

pub(super) fn draw_b3d_right_dock(
    ctx: &egui::Context,
    state: &mut UiState,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    egui::SidePanel::right("b3d_right_dock")
        .default_width(305.0)
        .min_width(240.0)
        .max_width(340.0)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_viewport)
                .inner_margin(egui::Margin::same(6)),
        )
        .show(ctx, |ui| {
            let total_h = ui.available_height();
            let top_h = (total_h * 0.42).clamp(160.0, 340.0);

            // Top-right: Outliner / Navegador
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(8))
                .stroke(Stroke::new(1.0_f32, tokens.border))
                .show(ui, |ui| {
                    ui.set_height(top_h);
                    draw_browser_tree_contents(ui, state, sketch, camera, tokens, actions);
                });

            ui.add_space(6.0);

            // Bottom-right: Vertical Ámbito icon rail + Operations panel
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(6))
                .stroke(Stroke::new(1.0_f32, tokens.border))
                .show(ui, |ui| {
                    ui.set_min_height((total_h - top_h - 24.0).max(160.0));
                    ui.horizontal_top(|ui| {
                        // Left vertical Ámbito icon strip
                        ui.vertical(|ui| {
                            ui.set_width(30.0);
                            let ambitos = [
                                WorkspaceKind::Model3D,
                                WorkspaceKind::Sketch,
                                WorkspaceKind::Surfaces,
                                WorkspaceKind::SheetMetal,
                                WorkspaceKind::StructuresWeld,
                                WorkspaceKind::Mesh,
                                WorkspaceKind::Am,
                            ];
                            for ws in ambitos {
                                let active = state.workspace == ws;
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(26.0, 26.0),
                                    egui::Sense::click(),
                                );
                                if ui.is_rect_visible(rect) {
                                    let fill = if active {
                                        tokens.accent.gamma_multiply(0.28)
                                    } else if resp.hovered() {
                                        tokens.bg_prop
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    ui.painter().rect(
                                        rect,
                                        egui::CornerRadius::same(4),
                                        fill,
                                        if active {
                                            Stroke::new(1.0_f32, tokens.accent)
                                        } else {
                                            Stroke::NONE
                                        },
                                        egui::StrokeKind::Inside,
                                    );
                                    let icon_r = Rect::from_center_size(
                                        rect.center(),
                                        egui::vec2(18.0, 18.0),
                                    );
                                    let col = if active || resp.hovered() {
                                        tokens.accent_bright
                                    } else {
                                        tokens.text_dim
                                    };
                                    draw_tool_icon_styled(
                                        ui.painter(),
                                        icon_r,
                                        ambito_icon(ws),
                                        col,
                                        state.icon_style,
                                    );
                                }
                                if resp.on_hover_text(ws.label()).clicked() {
                                    state.workspace = ws;
                                }
                            }
                        });

                        ui.separator();

                        // Right operations content for the selected Ámbito (explicit vertical layout!)
                        ui.vertical(|ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.strong(
                                        RichText::new(state.workspace.label())
                                            .color(tokens.accent_bright),
                                    );
                                    ui.separator();
                                    match state.workspace {
                                        WorkspaceKind::Sketch => {
                                            ui.label(
                                                RichText::new("Herramientas 2D")
                                                    .small()
                                                    .color(tokens.text_dim),
                                            );
                                            if ui.button("Finalizar Croquis").clicked() {
                                                actions.finish_sketch = true;
                                                state.workspace = WorkspaceKind::Model3D;
                                            }
                                            if ui.button("Cancelar").clicked() {
                                                state.workspace = WorkspaceKind::Model3D;
                                            }
                                        }
                                        WorkspaceKind::Surfaces => {
                                            if b3d_op_btn(
                                                ui,
                                                "Torus",
                                                ToolIconKind::TorusPrim,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.create_torus = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "B-Spline Patch",
                                                ToolIconKind::BSplinePatch,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.create_bspline_patch = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "SSI Check",
                                                ToolIconKind::SsiCheck,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.run_ssi = true;
                                            }
                                        }
                                        WorkspaceKind::SheetMetal => {
                                            if b3d_op_btn(
                                                ui,
                                                "Sheet Flange",
                                                ToolIconKind::Shell,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.sheet_unfold = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Unfold DXF",
                                                ToolIconKind::ExportDxf,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.export_dxf = true;
                                            }
                                        }
                                        WorkspaceKind::StructuresWeld => {
                                            if b3d_op_btn(
                                                ui,
                                                "Square Tube",
                                                ToolIconKind::Axis,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.build_frame = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Measure",
                                                ToolIconKind::Measure,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.measure_solid = true;
                                            }
                                        }
                                        WorkspaceKind::Mesh
                                        | WorkspaceKind::Am
                                        | WorkspaceKind::Cam => {
                                            if b3d_op_btn(
                                                ui,
                                                "Field Lattice",
                                                ToolIconKind::FieldLattice,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.apply_field_lattice = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "G-Code",
                                                ToolIconKind::GCode,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.generate_gcode = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "DFM Check",
                                                ToolIconKind::DfmCheck,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.check_printability = true;
                                            }
                                        }
                                        _ => {
                                            if b3d_op_btn(
                                                ui,
                                                "Extrude",
                                                ToolIconKind::Extrude,
                                                state.feature_op_open,
                                                tokens,
                                                state,
                                            ) {
                                                actions.open_extrude = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Extrude Cut",
                                                ToolIconKind::ExtrudeCut,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.open_extrude_cut = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Revolve",
                                                ToolIconKind::Revolve,
                                                state.feature_op_open,
                                                tokens,
                                                state,
                                            ) {
                                                actions.open_revolve = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Revolve Cut",
                                                ToolIconKind::RevolveCut,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.open_revolve_cut = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Hole",
                                                ToolIconKind::Hole,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.drill_hole = true;
                                            }
                                            ui.separator();
                                            if b3d_op_btn(
                                                ui,
                                                "Fillet",
                                                ToolIconKind::Fillet,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.apply_fillet = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Chamfer",
                                                ToolIconKind::Chamfer,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.apply_chamfer = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Shell",
                                                ToolIconKind::Shell,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.apply_shell = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Pattern",
                                                ToolIconKind::Pattern,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.apply_pattern = true;
                                            }
                                            ui.separator();
                                            for kind in PrimitiveKind::ALL {
                                                let sel = state.primitive == kind
                                                    && state.active_entity_id.is_some();
                                                let icon = match kind {
                                                    PrimitiveKind::Box => ToolIconKind::BoxPrim,
                                                    PrimitiveKind::Cylinder => {
                                                        ToolIconKind::CylinderPrim
                                                    }
                                                    PrimitiveKind::Sphere => {
                                                        ToolIconKind::SpherePrim
                                                    }
                                                    PrimitiveKind::Cone => ToolIconKind::ConePrim,
                                                };
                                                if b3d_op_btn(
                                                    ui,
                                                    kind.short_label(),
                                                    icon,
                                                    sel,
                                                    tokens,
                                                    state,
                                                ) {
                                                    select_primitive(state, actions, kind);
                                                }
                                            }
                                            ui.separator();
                                            if b3d_op_btn(
                                                ui,
                                                "Measure",
                                                ToolIconKind::Measure,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.measure_solid = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "HLR 2D",
                                                ToolIconKind::Hlr2d,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.project_hlr = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Export STEP",
                                                ToolIconKind::ExportStep,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.export_step = true;
                                            }
                                            if b3d_op_btn(
                                                ui,
                                                "Export STL",
                                                ToolIconKind::ExportStl,
                                                false,
                                                tokens,
                                                state,
                                            ) {
                                                actions.export_stl = true;
                                            }
                                        }
                                    }
                                });
                        });
                    });
                });
        });
}
