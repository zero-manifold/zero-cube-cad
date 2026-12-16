//! 3D Modeling Ribbon groups (`SKETCH`, `CREATE`, `MODIFY`, `CONSTRUCT`, `INSPECT & EXPORT`, `ADDITIVE`).

use eframe::egui::{self, RichText};

use crate::icons::ToolIconKind;
use crate::preferences::LayoutPreset;
use crate::theme::ThemeTokens;

use super::ribbon::{icon_only_ribbon_btn, icon_ribbon_btn_styled, ribbon_group};
use super::{PrimitiveKind, UiActions, UiState, WorkspaceKind};

pub(super) fn select_primitive(state: &mut UiState, actions: &mut UiActions, kind: PrimitiveKind) {
    state.primitive = kind;
    state.active_entity_id = Some(1);
    state.show_properties = true;
    actions.rebuild_active = true;
}

pub(super) fn draw_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    match state.layout_preset {
        LayoutPreset::F3d => draw_f3d_model3d_ribbon(ui, state, tokens, actions),
        LayoutPreset::Os3d => {
            super::ribbon_presets::draw_os3d_model3d_ribbon(ui, state, tokens, actions)
        }
        LayoutPreset::Sw3d => {
            super::ribbon_presets::draw_sw3d_model3d_ribbon(ui, state, tokens, actions)
        }
        _ => draw_classic_model3d_ribbon(ui, state, tokens, actions),
    }
}

fn draw_classic_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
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
        if icon_ribbon_btn_styled(
            ui,
            "Box",
            ToolIconKind::BoxPrim,
            state.primitive == PrimitiveKind::Box && state.active_entity_id.is_some(),
            tokens,
            state.icon_style,
        ) {
            select_primitive(state, actions, PrimitiveKind::Box);
        }
        ui.menu_button("Más ▾", |ui| {
            for kind in PrimitiveKind::ALL {
                let selected = state.primitive == kind && state.active_entity_id.is_some();
                if ui.selectable_label(selected, kind.short_label()).clicked() {
                    select_primitive(state, actions, kind);
                    ui.close_menu();
                }
            }
            if ui.button("Torus").clicked() {
                actions.create_torus = true;
                ui.close_menu();
            }
        });
    });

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
    });

    super::ribbon_export::draw_export_check_group(ui, state, actions, tokens);
}

fn draw_f3d_model3d_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    // Group: SKETCH
    ribbon_group(ui, "SKETCH", tokens, |ui| {
        if icon_ribbon_btn_styled(
            ui,
            "Sketch",
            ToolIconKind::Sketch2D,
            state.workspace == WorkspaceKind::Sketch,
            tokens,
            state.icon_style,
        ) {
            state.workspace = WorkspaceKind::Sketch;
        }
    });

    // Group: CREATE
    let unified_ops = state.layout_preset.uses_unified_solid_ops();
    ribbon_group(ui, "CREATE", tokens, |ui| {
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
        let _ = icon_only_ribbon_btn(
            ui,
            "Sweep",
            ToolIconKind::Sweep,
            false,
            tokens,
            state.icon_style,
        );
        let _ = icon_only_ribbon_btn(
            ui,
            "Loft",
            ToolIconKind::Loft,
            false,
            tokens,
            state.icon_style,
        );
        if icon_only_ribbon_btn(
            ui,
            "Hole",
            ToolIconKind::Hole,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.drill_hole = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "Box",
            ToolIconKind::BoxPrim,
            state.primitive == PrimitiveKind::Box && state.active_entity_id.is_some(),
            tokens,
            state.icon_style,
        ) {
            select_primitive(state, actions, PrimitiveKind::Box);
        }
        if icon_only_ribbon_btn(
            ui,
            "Cylinder",
            ToolIconKind::CylinderPrim,
            state.primitive == PrimitiveKind::Cylinder && state.active_entity_id.is_some(),
            tokens,
            state.icon_style,
        ) {
            select_primitive(state, actions, PrimitiveKind::Cylinder);
        }
        ui.menu_button("▾", |ui| {
            if !unified_ops {
                if ui.button("Extrude Cut").clicked() {
                    actions.open_extrude_cut = true;
                    ui.close_menu();
                }
                if ui.button("Revolve Cut").clicked() {
                    actions.open_revolve_cut = true;
                    ui.close_menu();
                }
                let _ = ui.button("Sweep Cut");
                let _ = ui.button("Loft Cut");
                ui.separator();
            } else {
                let _ = ui.button("Coil");
            }
            for kind in PrimitiveKind::ALL {
                let selected = state.primitive == kind && state.active_entity_id.is_some();
                if ui.selectable_label(selected, kind.short_label()).clicked() {
                    select_primitive(state, actions, kind);
                    ui.close_menu();
                }
            }
            if ui.button("Torus").clicked() {
                actions.create_torus = true;
                ui.close_menu();
            }
            ui.separator();
            let _ = ui.button("Slot");
            let _ = ui.button("Rib");
        });
    });

    // Group: MODIFY
    ribbon_group(ui, "MODIFY", tokens, |ui| {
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
        if icon_only_ribbon_btn(
            ui,
            "Shell",
            ToolIconKind::Shell,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_shell = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "Pattern",
            ToolIconKind::Pattern,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_pattern = true;
        }
        ui.menu_button("▾", |ui| {
            ui.horizontal(|ui| {
                ui.label("Fillet:");
                ui.add(
                    egui::DragValue::new(&mut state.fillet_radius)
                        .prefix("r:")
                        .speed(0.2)
                        .range(0.1..=50.0),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Chamfer:");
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
                ui.label("Shell / Pattern:");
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
                ui.separator();
                ui.label(RichText::new(lbl).small().color(tokens.accent_bright));
            }
        });
    });

    super::ribbon_export::draw_export_check_group(ui, state, actions, tokens);

    // Group: CONSTRUCT
    ribbon_group(ui, "CONSTRUCT", tokens, |ui| {
        let _ = icon_only_ribbon_btn(
            ui,
            "Offset Plane",
            ToolIconKind::Plane,
            false,
            tokens,
            state.icon_style,
        );
        let _ = icon_only_ribbon_btn(
            ui,
            "Axis",
            ToolIconKind::Axis,
            false,
            tokens,
            state.icon_style,
        );
        let _ = icon_only_ribbon_btn(
            ui,
            "Point",
            ToolIconKind::Point,
            false,
            tokens,
            state.icon_style,
        );
        let _ = icon_only_ribbon_btn(
            ui,
            "UCS",
            ToolIconKind::Ucs,
            false,
            tokens,
            state.icon_style,
        );
    });

    // Group: ADDITIVE (AM)
    ribbon_group(ui, "ADDITIVE", tokens, |ui| {
        if icon_only_ribbon_btn(
            ui,
            "Slice B-Rep (AM)",
            ToolIconKind::SliceAm,
            state.workspace == WorkspaceKind::Am,
            tokens,
            state.icon_style,
        ) {
            actions.slice_brep = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "G-Code",
            ToolIconKind::GCode,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.generate_gcode = true;
        }
        if icon_only_ribbon_btn(
            ui,
            "Field Lattice",
            ToolIconKind::FieldLattice,
            false,
            tokens,
            state.icon_style,
        ) {
            actions.apply_field_lattice = true;
        }
    });
}
