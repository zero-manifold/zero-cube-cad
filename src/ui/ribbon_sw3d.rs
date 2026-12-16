//! Dedicated `SW3D` CommandManager Ribbon layout (large primary buttons + 3-row stacked commands).

use eframe::egui;

use crate::icons::{draw_tool_icon_styled, IconStyle, ToolIconKind};
use crate::theme::ThemeTokens;

use super::ribbon_model3d::select_primitive;
use super::ribbon_widgets::icon_ribbon_btn_styled;
use super::{PrimitiveKind, UiActions, UiState, WorkspaceKind};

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

/// SW3D: CommandManager with large primary buttons + 3-row stacked icon+label commands and no bottom group titles.
pub(super) fn draw_sw3d_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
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
    ui.separator();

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
    if icon_ribbon_btn_styled(
        ui,
        "Taladro",
        ToolIconKind::Hole,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.drill_hole = true;
    }
    if icon_ribbon_btn_styled(
        ui,
        "Corte rev.",
        ToolIconKind::RevolveCut,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.open_revolve_cut = true;
    }
    ui.vertical(|ui| {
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
        let _ = mini_cmd_row(
            ui,
            "Esfera",
            ToolIconKind::SpherePrim,
            false,
            tokens,
            state.icon_style,
        );
        let _ = mini_cmd_row(
            ui,
            "Cono",
            ToolIconKind::ConePrim,
            false,
            tokens,
            state.icon_style,
        );
    });
    ui.separator();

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
    if icon_ribbon_btn_styled(
        ui,
        "Matriz",
        ToolIconKind::Pattern,
        false,
        tokens,
        state.icon_style,
    ) {
        actions.apply_pattern = true;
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
            "Ángulo salida",
            ToolIconKind::DraftAnalysis,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.analyze_draft = true;
        }
    });
    ui.separator();

    let _ = icon_ribbon_btn_styled(
        ui,
        "Geom. ref.",
        ToolIconKind::Plane,
        false,
        tokens,
        state.icon_style,
    );
    ui.vertical(|ui| {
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
        let _ = mini_cmd_row(
            ui,
            "UCS",
            ToolIconKind::Ucs,
            false,
            tokens,
            state.icon_style,
        );
    });
    ui.separator();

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
        });
    });
}
