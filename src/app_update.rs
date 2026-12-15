//! Main eframe::App update loop for ZeroCubeApp.

use eframe::egui;
use std::sync::Arc;

use crate::app::ZeroCubeApp;
use crate::assembly::draw_assembly_panel;
use crate::backend::CoreBackend;
use crate::drawing::draw_drawing_workspace;
use crate::feature_op::{draw_feature_property_panel, FeatureOpKind, FeaturePanelAction};
use crate::preferences::draw_preferences_window;
use crate::protocol::{Command, CorePayload};
use crate::theme::ThemeTokens;
use crate::ui::{
    draw_agentic_dock, draw_bottom_timeline, draw_model_browser, draw_properties_panel,
    draw_radial_pie_menu, draw_top_chrome, PrimitiveKind, UiActions, WorkspaceKind,
};

impl eframe::App for ZeroCubeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            self.ui_state.zen_mode = !self.ui_state.zen_mode;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::K)) {
            self.palette.toggle();
        }
        if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::Z)) {
            self.undo();
        }
        if ctx.input(|i| {
            (i.modifiers.ctrl && i.key_pressed(egui::Key::Y))
                || (i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::Z))
        }) {
            self.redo();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::S)) {
            self.save_project();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::O)) {
            self.open_project();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Comma)) {
            self.ui_state.show_preferences = !self.ui_state.show_preferences;
        }
        if !ctx.wants_keyboard_input() {
            ctx.input(|i| {
                if i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft) {
                    let deg = if i.modifiers.shift {
                        -90.0_f32
                    } else {
                        -15.0_f32
                    };
                    self.camera.roll_by(deg.to_radians());
                }
                if i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight) {
                    let deg = if i.modifiers.shift {
                        90.0_f32
                    } else {
                        15.0_f32
                    };
                    self.camera.roll_by(deg.to_radians());
                }
            });
            if ctx.input(|i| i.key_pressed(egui::Key::T)) {
                self.ui_state.show_t_toolbar = !self.ui_state.show_t_toolbar;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::N)) {
                self.ui_state.show_properties = !self.ui_state.show_properties;
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Q)) && !self.palette.open {
            self.pie_center = if self.pie_center.is_some() {
                None
            } else {
                ctx.pointer_hover_pos()
            };
        }

        self.feature_op
            .sync_entity_alive(self.ui_state.active_entity_id);
        self.ui_state.feature_op_open = self.feature_op.is_open();

        let tokens = ThemeTokens::for_mode(self.ui_state.theme_mode)
            .with_workspace_accent(self.ui_state.workspace, self.ui_state.accent_follows_tab);
        if (ctx.zoom_factor() - self.ui_state.ui_scale).abs() > 0.01 {
            ctx.set_zoom_factor(self.ui_state.ui_scale);
        }
        let mut actions = UiActions {
            rebuild_active: false,
            theme_changed: false,
            undo_requested: false,
            redo_requested: false,
            save_requested: false,
            load_requested: false,
            open_extrude: false,
            open_revolve: false,
            delete_entity: false,
            timeline_changed: false,
            apply_chamfer: false,
            apply_fillet: false,
            apply_shell: false,
            apply_pattern: false,
            export_step: false,
            import_step: false,
            export_stl: false,
            export_3mf: false,
            apply_field_lattice: false,
            project_hlr: false,
            check_printability: false,
            create_torus: false,
            create_bspline_patch: false,
            run_ssi: false,
            finish_sketch: false,
            assembly_insert: false,
        };

        if !self.ui_state.zen_mode {
            draw_top_chrome(
                ctx,
                &mut self.ui_state,
                &mut self.sketch,
                &mut self.camera,
                tokens,
                &self.core_status,
                &mut actions,
            );
            draw_bottom_timeline(ctx, &mut self.ui_state, tokens, &mut actions);
            draw_agentic_dock(ctx, &mut self.ui_state, tokens, &mut actions);
            draw_model_browser(
                ctx,
                &mut self.ui_state,
                &mut self.sketch,
                &mut self.camera,
                tokens,
                &mut actions,
            );
            draw_properties_panel(
                ctx,
                &mut self.ui_state,
                tokens,
                self.last_error.as_deref(),
                &mut actions,
            );
            match draw_feature_property_panel(
                ctx,
                &mut self.feature_op,
                tokens,
                self.ui_state.layout_preset.op_panel_side(),
            ) {
                FeaturePanelAction::Confirm => {
                    if let Some(op) = &self.feature_op.active {
                        let profile: Vec<[f64; 2]> = if op.profile_2d.len() >= 3 {
                            op.profile_2d
                                .iter()
                                .map(|p| [p[0] as f64, p[1] as f64])
                                .collect()
                        } else {
                            let hw = (self.ui_state.width * 0.5).max(1.0);
                            let hh = (self.ui_state.height * 0.5).max(1.0);
                            vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]]
                        };
                        let ipc_cmd = match op.kind {
                            FeatureOpKind::Extrude => {
                                let dist = op.distance.abs().max(0.1);
                                let symmetric =
                                    op.direction == crate::feature_op::ExtrudeDir::Symmetric;
                                self.ui_state.primitive = PrimitiveKind::Box;
                                self.ui_state.depth = dist;
                                self.ui_state.timeline.add_feature(
                                    "Extrude",
                                    crate::timeline::TimelineFeatureKind::Extrude {
                                        distance: dist,
                                        symmetric,
                                    },
                                );
                                let op_str = match op.operation {
                                    crate::feature_op::BooleanMode::NewSolid => "new",
                                    crate::feature_op::BooleanMode::Join => "join",
                                    crate::feature_op::BooleanMode::Cut => "cut",
                                };
                                Command::ExtrudeProfile {
                                    points: profile,
                                    distance: dist,
                                    symmetric,
                                    operation: Some(op_str.to_string()),
                                }
                            }
                            FeatureOpKind::Revolve => {
                                let angle_deg = op.angle_deg.clamp(1.0, 360.0);
                                self.ui_state.primitive = PrimitiveKind::Cylinder;
                                self.ui_state.timeline.add_feature(
                                    "Revolve",
                                    crate::timeline::TimelineFeatureKind::Revolve { angle_deg },
                                );
                                Command::RevolveProfile {
                                    points: profile,
                                    axis: "y".to_string(),
                                    angle_radians: angle_deg.to_radians(),
                                    segments: self.ui_state.segments,
                                }
                            }
                        };
                        self.ui_state.active_entity_id = Some(1);
                        if self.ui_state.workspace == WorkspaceKind::Sketch {
                            self.ui_state.workspace = WorkspaceKind::Model3D;
                        }
                        self.feature_op.close();
                        self.commit_history();
                        if let Some(ref mut backend) = self.backend {
                            if let Ok(reply) = backend.execute(ipc_cmd) {
                                self.last_ipc_ms = reply.roundtrip.as_secs_f64() * 1000.0;
                                if let CorePayload::Mesh(m) = reply.payload {
                                    self.mesh = Some(Arc::new(m));
                                    self.mesh_version += 1;
                                    self.last_error = None;
                                }
                            }
                        }
                    } else {
                        self.feature_op.close();
                    }
                }
                FeaturePanelAction::Cancel => {
                    self.feature_op.close();
                }
                FeaturePanelAction::None => {}
            }
            draw_preferences_window(
                ctx,
                &mut self.ui_state,
                tokens,
                &self.core_status,
                &mut actions,
            );
        }

        if actions.theme_changed {
            ThemeTokens::for_mode(self.ui_state.theme_mode).apply(ctx, self.ui_state.theme_mode);
        }
        if actions.undo_requested {
            self.undo();
        }
        if actions.redo_requested {
            self.redo();
        }
        if actions.save_requested {
            self.save_project();
        }
        if actions.load_requested {
            self.open_project();
        }
        if actions.timeline_changed {
            if let Some(params) = self.ui_state.timeline.evaluate_active_params() {
                self.ui_state.primitive = params.primitive;
                self.ui_state.width = params.width;
                self.ui_state.height = params.height;
                self.ui_state.depth = params.depth;
                self.ui_state.radius = params.radius;
                self.ui_state.top_radius = params.top_radius;
                self.ui_state.segments = params.segments;
                self.ui_state.rings = params.rings;
                self.ui_state.active_entity_id = Some(1);
                self.commit_history();
                self.rebuild_active();
            } else {
                self.ui_state.active_entity_id = None;
                self.mesh = None;
            }
        }
        let ipc_out = crate::ipc_dispatch::dispatch_ribbon_ipc(
            &mut self.backend,
            &mut self.ui_state,
            &actions,
        );
        if let Some(ms) = ipc_out.last_ipc_ms {
            self.last_ipc_ms = ms;
        }
        if let Some(m) = ipc_out.new_mesh {
            self.mesh = Some(m);
            self.mesh_version += 1;
        }
        if ipc_out.clear_error {
            self.last_error = None;
        } else if let Some(err) = ipc_out.last_error {
            self.last_error = Some(err);
        }
        if actions.open_extrude {
            let id = self.ui_state.active_entity_id.unwrap_or(1);
            self.ui_state.active_entity_id = Some(id);
            let name = self.ui_state.primitive.node_name();
            self.feature_op.open_extrude(id, name, &self.sketch);
        }
        if actions.open_revolve {
            let id = self.ui_state.active_entity_id.unwrap_or(1);
            self.ui_state.active_entity_id = Some(id);
            let name = self.ui_state.primitive.node_name();
            self.feature_op.open_revolve(id, name, &self.sketch);
        }
        if actions.delete_entity {
            self.ui_state.active_entity_id = None;
            self.mesh = None;
            self.feature_op.sync_entity_alive(None);
        }
        if actions.rebuild_active {
            self.commit_history();
            self.rebuild_active();
        }

        let mut pending_cmd = self.palette.draw(ctx);

        if self.ui_state.workspace == WorkspaceKind::Drawing {
            let draw_acts = draw_drawing_workspace(ctx, &mut self.drawing, &tokens);
            if draw_acts.refresh_hlr {
                self.drawing.rebuild_basic_dimensions(
                    self.ui_state.width,
                    self.ui_state.height,
                    self.ui_state.depth,
                );
                if let Some(ref mut backend) = self.backend {
                    for view in &mut self.drawing.views {
                        if let Ok(reply) = backend.execute(Command::ProjectHlrBox {
                            width: self.ui_state.width,
                            height: self.ui_state.height,
                            depth: self.ui_state.depth,
                            view: view.kind.ipc_name().to_string(),
                        }) {
                            if let CorePayload::HlrProjection {
                                visible, hidden, ..
                            } = reply.payload
                            {
                                view.visible = visible;
                                view.hidden = hidden;
                            }
                        }
                    }
                    self.drawing.status_note = Some("HLR actualizado".to_string());
                } else {
                    self.drawing.status_note = Some("Core offline".to_string());
                }
            }
            if draw_acts.export_svg {
                let svg = self.drawing.to_svg();
                match std::fs::write("drawing_sheet.svg", svg) {
                    Ok(()) => {
                        self.drawing.status_note = Some("Guardado drawing_sheet.svg".to_string())
                    }
                    Err(err) => self.last_error = Some(format!("SVG export failed: {err}")),
                }
            }
            if draw_acts.export_pdf {
                let pdf = self.drawing.to_pdf();
                match std::fs::write("drawing_sheet.pdf", pdf) {
                    Ok(()) => {
                        self.drawing.status_note = Some("Guardado drawing_sheet.pdf".to_string())
                    }
                    Err(err) => self.last_error = Some(format!("PDF export failed: {err}")),
                }
            }
        } else {
            if self.ui_state.workspace == WorkspaceKind::Assembly {
                let asm_acts = draw_assembly_panel(ctx, &mut self.assembly, &tokens);
                if asm_acts.insert_active || actions.assembly_insert {
                    if let Some(ref m) = self.mesh {
                        let name = self.ui_state.primitive.node_name();
                        self.assembly.insert_part(name, m);
                        if let Some(composed) = self.assembly.compose_mesh() {
                            self.mesh = Some(Arc::new(composed));
                            self.mesh_version += 1;
                        }
                    }
                } else if asm_acts.changed {
                    if let Some(composed) = self.assembly.compose_mesh() {
                        self.mesh = Some(Arc::new(composed));
                        self.mesh_version += 1;
                    }
                }
            }
            pending_cmd = self.draw_central_viewport(ctx, tokens, &mut actions, pending_cmd);
        }
        if let Some(center) = self.pie_center {
            let (pie_cmd, close) =
                draw_radial_pie_menu(ctx, center, self.ui_state.workspace, tokens);
            if let Some(cmd) = pie_cmd {
                pending_cmd = Some(cmd);
            }
            if close {
                self.pie_center = None;
            }
        }

        if let Some(cmd) = pending_cmd {
            self.execute_command(ctx, cmd);
        }
    }
}
