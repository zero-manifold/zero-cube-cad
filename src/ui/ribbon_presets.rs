//! Dedicated 3D Modeling Ribbon layouts for `OS3D` (flat 1-row) and `SW3D` (CommandManager stacked).

use eframe::egui::{self, Color32, Rect, Stroke};

use crate::icons::{draw_tool_icon_styled, IconStyle, ToolIconKind};
use crate::theme::ThemeTokens;

use super::ribbon::{icon_ribbon_btn_styled, ribbon_group};
use super::ribbon_model3d::select_primitive;
use super::{PrimitiveKind, UiActions, UiState, WorkspaceKind};

fn mini_icon_btn(
    ui: &mut egui::Ui,
    tooltip: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
    icon_style: IconStyle,
) -> bool {
    let size = egui::vec2(30.0, 30.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            tokens.accent.gamma_multiply(0.28)
        } else if response.hovered() {
            tokens.bg_prop
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            Stroke::new(1.0_f32, tokens.accent)
        } else if response.hovered() {
            Stroke::new(1.0_f32, tokens.border)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(3),
            fill,
            border,
            egui::StrokeKind::Inside,
        );
        let icon_rect = Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
        let icon_color = if active || response.hovered() {
            tokens.accent_bright
        } else {
            tokens.text_dim
        };
        draw_tool_icon_styled(ui.painter(), icon_rect, kind, icon_color, icon_style);
    }
    response.on_hover_text(tooltip).clicked()
}

fn mini_cmd_row(
    ui: &mut egui::Ui,
    label: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
    icon_style: IconStyle,
) -> bool {
    ui.horizontal(|ui| {
        let (icon_rect, icon_resp) =
            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::click());
        if ui.is_rect_visible(icon_rect) {
            let color = if active {
                tokens.accent_bright
            } else {
                tokens.text_dim
            };
            draw_tool_icon_styled(ui.painter(), icon_rect, kind, color, icon_style);
        }
        let lbl_resp = ui.selectable_label(active, label);
        icon_resp.clicked() || lbl_resp.clicked()
    })
    .inner
}

/// OS3D: Ultra-flat single-row toolbar with monochrome/compact icons and thin dividers.
pub(super) fn draw_os3d_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    if ui
        .selectable_label(state.workspace == WorkspaceKind::Sketch, "Sketch")
        .on_hover_text("2D Sketch")
        .clicked()
    {
        state.workspace = WorkspaceKind::Sketch;
    }
    ui.separator();

    if mini_icon_btn(
        ui,
        "Extrude",
        ToolIconKind::Extrude,
        state.feature_op_open,
        tokens,
        state.icon_style,
    ) {
        actions.open_extrude = true;
    }
    if mini_icon_btn(
        ui,
        "Revolve",
        ToolIconKind::Revolve,
        state.feature_op_open,
        tokens,
        state.icon_style,
    ) {
        actions.open_revolve = true;
    }
    let _ = mini_icon_btn(
        ui,
        "Sweep",
        ToolIconKind::Sweep,
        false,
        tokens,
        state.icon_style,
    );
    let _ = mini_icon_btn(
        ui,
        "Loft",
        ToolIconKind::Loft,
        false,
        tokens,
        state.icon_style,
    );
    if mini_icon_btn(
        ui,
        "Hole",
        ToolIconKind::Hole,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.drill_hole = true;
    }
    ui.separator();

    if mini_icon_btn(
        ui,
        "Fillet",
        ToolIconKind::Fillet,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.apply_fillet = true;
    }
    if mini_icon_btn(
        ui,
        "Chamfer",
        ToolIconKind::Chamfer,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.apply_chamfer = true;
    }
    if mini_icon_btn(
        ui,
        "Shell",
        ToolIconKind::Shell,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.apply_shell = true;
    }
    if mini_icon_btn(
        ui,
        "Pattern",
        ToolIconKind::Pattern,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.apply_pattern = true;
    }
    ui.separator();

    if mini_icon_btn(
        ui,
        "Box",
        ToolIconKind::BoxPrim,
        state.primitive == PrimitiveKind::Box && state.active_entity_id.is_some(),
        tokens,
        state.icon_style,
    ) {
        select_primitive(state, actions, PrimitiveKind::Box);
    }
    if mini_icon_btn(
        ui,
        "Cylinder",
        ToolIconKind::CylinderPrim,
        state.primitive == PrimitiveKind::Cylinder && state.active_entity_id.is_some(),
        tokens,
        state.icon_style,
    ) {
        select_primitive(state, actions, PrimitiveKind::Cylinder);
    }
    let _ = mini_icon_btn(
        ui,
        "Plane",
        ToolIconKind::Plane,
        false,
        tokens,
        state.icon_style,
    );
    let _ = mini_icon_btn(
        ui,
        "Axis",
        ToolIconKind::Axis,
        false,
        tokens,
        state.icon_style,
    );
    ui.separator();

    if mini_icon_btn(
        ui,
        "Measure",
        ToolIconKind::Measure,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.measure_solid = true;
    }
    if mini_icon_btn(
        ui,
        "HLR 2D",
        ToolIconKind::Hlr2d,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.project_hlr = true;
    }
    if mini_icon_btn(
        ui,
        "DFM Check",
        ToolIconKind::DfmCheck,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.check_printability = true;
    }
    if mini_icon_btn(
        ui,
        "Export STEP",
        ToolIconKind::ExportStep,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.export_step = true;
    }
    if mini_icon_btn(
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
        for kind in PrimitiveKind::ALL {
            let selected = state.primitive == kind && state.active_entity_id.is_some();
            if ui.selectable_label(selected, kind.short_label()).clicked() {
                select_primitive(state, actions, kind);
                ui.close_menu();
            }
        }
        ui.separator();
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
        if ui.button("Field Lattice").clicked() {
            actions.apply_field_lattice = true;
            ui.close_menu();
        }
    });
}

/// SW3D: CommandManager with large primary buttons + 3-row stacked icon+label commands and separated Cut ops.
pub(super) fn draw_sw3d_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    ribbon_group(ui, "Croquis", tokens, |ui| {
        if icon_ribbon_btn_styled(
            ui,
            "Croquis",
            ToolIconKind::Sketch2D,
            state.workspace == WorkspaceKind::Sketch,
            tokens,
            state.icon_style,
        ) {
            state.workspace = WorkspaceKind::Sketch;
        }
    });

    ribbon_group(ui, "Operaciones", tokens, |ui| {
        if icon_ribbon_btn_styled(
            ui,
            "Extruir",
            ToolIconKind::Extrude,
            state.feature_op_open,
            tokens,
            state.icon_style,
        ) {
            actions.open_extrude = true;
        }
        if icon_ribbon_btn_styled(
            ui,
            "Revolución",
            ToolIconKind::Revolve,
            state.feature_op_open,
            tokens,
            state.icon_style,
        ) {
            actions.open_revolve = true;
        }
        ui.vertical(|ui| {
            let _ = mini_cmd_row(
                ui,
                "Barrido",
                ToolIconKind::Sweep,
                false,
                tokens,
                state.icon_style,
            );
            let _ = mini_cmd_row(
                ui,
                "Recubrir",
                ToolIconKind::Loft,
                false,
                tokens,
                state.icon_style,
            );
            if mini_cmd_row(
                ui,
                "Caja",
                ToolIconKind::BoxPrim,
                state.primitive == PrimitiveKind::Box && state.active_entity_id.is_some(),
                tokens,
                state.icon_style,
            ) {
                select_primitive(state, actions, PrimitiveKind::Box);
            }
        });
        ui.separator();
        if icon_ribbon_btn_styled(
            ui,
            "Extruir corte",
            ToolIconKind::ExtrudeCut,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.open_extrude_cut = true;
        }
        ui.vertical(|ui| {
            if mini_cmd_row(
                ui,
                "Taladro",
                ToolIconKind::Hole,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.drill_hole = true;
            }
            if mini_cmd_row(
                ui,
                "Corte rev.",
                ToolIconKind::RevolveCut,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.open_revolve_cut = true;
            }
            if mini_cmd_row(
                ui,
                "Cilindro",
                ToolIconKind::CylinderPrim,
                state.primitive == PrimitiveKind::Cylinder && state.active_entity_id.is_some(),
                tokens,
                state.icon_style,
            ) {
                select_primitive(state, actions, PrimitiveKind::Cylinder);
            }
        });
    });

    ribbon_group(ui, "Modificar & Ref.", tokens, |ui| {
        if icon_ribbon_btn_styled(
            ui,
            "Redondeo",
            ToolIconKind::Fillet,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_fillet = true;
        }
        ui.vertical(|ui| {
            if mini_cmd_row(
                ui,
                "Chaflán",
                ToolIconKind::Chamfer,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.apply_chamfer = true;
            }
            if mini_cmd_row(
                ui,
                "Vaciado",
                ToolIconKind::Shell,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.apply_shell = true;
            }
            if mini_cmd_row(
                ui,
                "Matriz",
                ToolIconKind::Pattern,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.apply_pattern = true;
            }
        });
        ui.vertical(|ui| {
            let _ = mini_cmd_row(
                ui,
                "Plano",
                ToolIconKind::Plane,
                false,
                tokens,
                state.icon_style,
            );
            let _ = mini_cmd_row(
                ui,
                "Eje",
                ToolIconKind::Axis,
                false,
                tokens,
                state.icon_style,
            );
            let _ = mini_cmd_row(
                ui,
                "Punto",
                ToolIconKind::Point,
                false,
                tokens,
                state.icon_style,
            );
        });
    });

    ribbon_group(ui, "Calcular & Exportar", tokens, |ui| {
        ui.vertical(|ui| {
            if mini_cmd_row(
                ui,
                "Medir",
                ToolIconKind::Measure,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.measure_solid = true;
            }
            if mini_cmd_row(
                ui,
                "HLR 2D",
                ToolIconKind::Hlr2d,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.project_hlr = true;
            }
            if mini_cmd_row(
                ui,
                "DFM",
                ToolIconKind::DfmCheck,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.check_printability = true;
            }
        });
        ui.vertical(|ui| {
            if mini_cmd_row(
                ui,
                "STEP Out",
                ToolIconKind::ExportStep,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.export_step = true;
            }
            if mini_cmd_row(
                ui,
                "STL Out",
                ToolIconKind::ExportStl,
                false,
                tokens,
                state.icon_style,
            ) {
                actions.export_stl = true;
            }
            ui.menu_button("Más ▾", |ui| {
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
                if ui.button("Ángulo de salida").clicked() {
                    actions.analyze_draft = true;
                    ui.close_menu();
                }
            });
        });
    });
}
