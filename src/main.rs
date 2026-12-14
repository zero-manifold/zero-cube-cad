#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! ZeroCubeCAD (`zero-cube-cad`) — Desktop application entry point (F18-F20).

mod assembly;
mod backend;
mod camera;
mod commands;
mod document;
mod drawing;
mod feature_ghost;
mod feature_op;
mod icons;
mod picking;
mod preferences;
mod protocol;
mod sketch_ui;
mod theme;
mod timeline;
mod ui;
mod viewport;

use std::sync::Arc;

use eframe::egui;
use eframe::egui_wgpu;

use crate::assembly::{draw_assembly_gizmo, draw_assembly_panel, AssemblyState};
use crate::backend::{CoreBackend, SidecarBackend};
use crate::camera::OrbitCamera;
use crate::commands::{AppCommand, CommandPaletteState};
use crate::document::{load_zcc, save_zcc, DocumentSnapshot, HistoryStack};
use crate::drawing::{draw_drawing_workspace, DrawingState};
use crate::feature_op::{
    draw_feature_gizmo, draw_feature_property_panel, FeatureOpKind, FeatureOpState,
    FeaturePanelAction,
};
use crate::preferences::draw_preferences_window;
use crate::protocol::{Command, CorePayload, MeshData, PROTOCOL_VERSION};
use crate::sketch_ui::{draw_sketch_hud_and_canvas, SketchState};
use crate::theme::{ThemeMode, ThemeTokens};
use crate::ui::{
    draw_bottom_timeline, draw_model_browser, draw_properties_panel, draw_radial_pie_menu,
    draw_t_toolbar, draw_top_chrome, draw_viewport_overlays, PrimitiveKind, UiActions, UiState,
    WorkspaceKind,
};
use crate::viewport::{ViewportCallback, ViewportResources};

struct ZeroCubeApp {
    backend: Option<SidecarBackend>,
    core_status: String,
    last_ipc_ms: f64,
    camera: OrbitCamera,
    ui_state: UiState,
    palette: CommandPaletteState,
    pie_center: Option<egui::Pos2>,
    mesh: Option<Arc<MeshData>>,
    mesh_version: u64,
    last_error: Option<String>,
    history: HistoryStack,
    last_snapshot: DocumentSnapshot,
    sketch: SketchState,
    feature_op: FeatureOpState,
    drawing: DrawingState,
    assembly: AssemblyState,
}

impl ZeroCubeApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ui_state = UiState::default();
        ThemeTokens::for_mode(ui_state.theme_mode).apply(&cc.egui_ctx, ui_state.theme_mode);

        if let Some(render_state) = &cc.wgpu_render_state {
            let res = ViewportResources::new(&render_state.device, render_state.target_format);
            render_state.renderer.write().callback_resources.insert(res);
        }

        let mut backend =
            SidecarBackend::discover_binary().and_then(|path| SidecarBackend::spawn(&path).ok());

        let mut core_status = String::from("Offline (zc-server not found)");
        let mut last_ipc_ms = 0.0;

        if let Some(ref mut b) = backend {
            if let Ok(reply) = b.execute(Command::Ping) {
                last_ipc_ms = reply.roundtrip.as_secs_f64() * 1000.0;
                if let CorePayload::Pong {
                    protocol_version,
                    core_version,
                } = reply.payload
                {
                    if protocol_version == PROTOCOL_VERSION {
                        core_status = format!("Core v{core_version} (proto {protocol_version})");
                    } else {
                        core_status = format!(
                            "Protocol mismatch: core={protocol_version}, app={PROTOCOL_VERSION}"
                        );
                    }
                }
            }
        }

        let last_snapshot = DocumentSnapshot::from_ui(&ui_state);
        let mut app = Self {
            backend,
            core_status,
            last_ipc_ms,
            camera: OrbitCamera::default(),
            ui_state,
            palette: CommandPaletteState::default(),
            pie_center: None,
            mesh: None,
            mesh_version: 0,
            last_error: None,
            history: HistoryStack::default(),
            last_snapshot,
            sketch: SketchState::default(),
            feature_op: FeatureOpState::default(),
            drawing: DrawingState::default(),
            assembly: AssemblyState::default(),
        };
        app.rebuild_active();
        app
    }

    fn commit_history(&mut self) {
        let current = DocumentSnapshot::from_ui(&self.ui_state);
        self.history.record(self.last_snapshot.clone(), &current);
        self.last_snapshot = current;
        self.sync_history_flags();
    }

    fn sync_history_flags(&mut self) {
        self.ui_state.can_undo = self.history.can_undo();
        self.ui_state.can_redo = self.history.can_redo();
    }

    fn undo(&mut self) {
        let current = DocumentSnapshot::from_ui(&self.ui_state);
        if let Some(prev) = self.history.undo(&current) {
            prev.apply_to_ui(&mut self.ui_state);
            self.last_snapshot = prev;
            self.sync_history_flags();
            self.rebuild_active();
        }
    }

    fn redo(&mut self) {
        let current = DocumentSnapshot::from_ui(&self.ui_state);
        if let Some(next) = self.history.redo(&current) {
            next.apply_to_ui(&mut self.ui_state);
            self.last_snapshot = next;
            self.sync_history_flags();
            self.rebuild_active();
        }
    }

    fn save_project(&mut self) {
        let path_str = self.ui_state.project_path.trim();
        let path = std::path::Path::new(if path_str.is_empty() {
            "Part1.zcc"
        } else {
            path_str
        });
        let snap = DocumentSnapshot::from_ui(&self.ui_state);
        match save_zcc(path, &snap) {
            Ok(()) => self.last_error = None,
            Err(err) => self.last_error = Some(err),
        }
    }

    fn open_project(&mut self) {
        let path_str = self.ui_state.project_path.trim();
        let path = std::path::Path::new(if path_str.is_empty() {
            "Part1.zcc"
        } else {
            path_str
        });
        match load_zcc(path) {
            Ok((snap, _meta)) => {
                snap.apply_to_ui(&mut self.ui_state);
                self.commit_history();
                self.rebuild_active();
                self.last_error = None;
            }
            Err(err) => self.last_error = Some(err),
        }
    }

    fn rebuild_active(&mut self) {
        let Some(ref mut backend) = self.backend else {
            return;
        };
        let cmd = match self.ui_state.primitive {
            PrimitiveKind::Box => Command::CreateBox {
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
            },
            PrimitiveKind::Cylinder => Command::CreateCylinder {
                radius: self.ui_state.radius,
                height: self.ui_state.height,
                segments: self.ui_state.segments,
            },
            PrimitiveKind::Sphere => Command::CreateSphere {
                radius: self.ui_state.radius,
                rings: self.ui_state.rings,
                sectors: self.ui_state.segments,
            },
            PrimitiveKind::Cone => Command::CreateCone {
                bottom_radius: self.ui_state.radius,
                top_radius: self.ui_state.top_radius,
                height: self.ui_state.height,
                segments: self.ui_state.segments,
            },
        };
        match backend.execute(cmd) {
            Ok(reply) => {
                self.last_ipc_ms = reply.roundtrip.as_secs_f64() * 1000.0;
                if let CorePayload::Mesh(m) = reply.payload {
                    self.mesh = Some(Arc::new(m));
                    self.mesh_version += 1;
                    self.last_error = None;
                }
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
            }
        }
    }

    fn execute_command(&mut self, ctx: &egui::Context, cmd: AppCommand) {
        match cmd {
            AppCommand::ViewIso => self.camera.set_iso(),
            AppCommand::ViewTop => self.camera.set_top(),
            AppCommand::ViewFront => self.camera.set_front(),
            AppCommand::ViewRight => self.camera.set_right(),
            AppCommand::ViewBack => self.camera.set_back(),
            AppCommand::ViewLeft => self.camera.set_left(),
            AppCommand::ResetCamera => self.camera.reset(),
            AppCommand::ToggleProperties => {
                self.ui_state.show_properties = !self.ui_state.show_properties;
            }
            AppCommand::ToggleToolbar => {
                self.ui_state.show_t_toolbar = !self.ui_state.show_t_toolbar;
            }
            AppCommand::ToggleTheme => {
                self.ui_state.theme_mode = match self.ui_state.theme_mode {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                ThemeTokens::for_mode(self.ui_state.theme_mode)
                    .apply(ctx, self.ui_state.theme_mode);
            }
            AppCommand::ToggleZen => {
                self.ui_state.zen_mode = !self.ui_state.zen_mode;
            }
            AppCommand::OpenPreferences => {
                self.ui_state.show_preferences = true;
            }
            AppCommand::CreateBox => {
                self.ui_state.primitive = PrimitiveKind::Box;
                self.ui_state.show_properties = true;
                self.commit_history();
                self.rebuild_active();
            }
            AppCommand::CreateCylinder => {
                self.ui_state.primitive = PrimitiveKind::Cylinder;
                self.ui_state.show_properties = true;
                self.commit_history();
                self.rebuild_active();
            }
            AppCommand::CreateSphere => {
                self.ui_state.primitive = PrimitiveKind::Sphere;
                self.ui_state.show_properties = true;
                self.commit_history();
                self.rebuild_active();
            }
            AppCommand::CreateCone => {
                self.ui_state.primitive = PrimitiveKind::Cone;
                self.ui_state.show_properties = true;
                self.commit_history();
                self.rebuild_active();
            }
            AppCommand::RebuildActive => self.rebuild_active(),
            AppCommand::Undo => self.undo(),
            AppCommand::Redo => self.redo(),
            AppCommand::SaveProject => self.save_project(),
            AppCommand::OpenProject => self.open_project(),
            AppCommand::RollLeft15 => self.camera.roll_by(-15.0_f32.to_radians()),
            AppCommand::RollRight15 => self.camera.roll_by(15.0_f32.to_radians()),
            AppCommand::SketchLine => {
                self.sketch.tool = crate::sketch_ui::SketchTool::Line;
            }
            AppCommand::SketchRect => {
                self.sketch.tool = crate::sketch_ui::SketchTool::Rectangle;
            }
            AppCommand::SketchCircle => {
                self.sketch.tool = crate::sketch_ui::SketchTool::Circle;
            }
            AppCommand::SketchArc => {
                self.sketch.tool = crate::sketch_ui::SketchTool::Arc;
            }
            AppCommand::ExitSketch => {
                self.ui_state.workspace = WorkspaceKind::Model3D;
            }
            AppCommand::BenchmarkBracketStep => {
                self.ui_state.primitive = PrimitiveKind::Box;
                self.ui_state.width = 60.0;
                self.ui_state.height = 40.0;
                self.ui_state.depth = 8.0;
                self.rebuild_active();
                if let Some(ref mut backend) = self.backend {
                    if let Ok(reply) = backend.execute(Command::ExportStep {
                        name: "BracketBenchmark".to_string(),
                        width: 60.0,
                        height: 40.0,
                        depth: 8.0,
                        material: Some("Aluminum 6061".to_string()),
                        density_kg_m3: Some(2700.0),
                        placement: [0.0, 0.0, 0.0],
                    }) {
                        if let CorePayload::StepText { step_text } = reply.payload {
                            let _ = std::fs::write("bracket_benchmark.step", step_text);
                            self.ui_state.picked_label =
                                Some("Benchmark: bracket_benchmark.step".to_string());
                        }
                    }
                }
            }
        }
    }
}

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

        let tokens = ThemeTokens::for_mode(self.ui_state.theme_mode);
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
        };

        if !self.ui_state.zen_mode {
            draw_top_chrome(
                ctx,
                &mut self.ui_state,
                tokens,
                &self.core_status,
                &mut actions,
            );
            draw_bottom_timeline(ctx, &mut self.ui_state, tokens, &mut actions);
            draw_model_browser(ctx, &mut self.ui_state, tokens, &mut actions);
            draw_properties_panel(
                ctx,
                &mut self.ui_state,
                tokens,
                self.last_error.as_deref(),
                &mut actions,
            );
            match draw_feature_property_panel(ctx, &mut self.feature_op, tokens) {
                FeaturePanelAction::Confirm => {
                    if let Some(op) = &self.feature_op.active {
                        let hw = (self.ui_state.width * 0.5).max(1.0);
                        let hh = (self.ui_state.height * 0.5).max(1.0);
                        let profile = vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
                        let ipc_cmd = match op.kind {
                            FeatureOpKind::Extrude => {
                                let dist = op.distance.abs().max(0.1);
                                self.ui_state.primitive = PrimitiveKind::Box;
                                self.ui_state.depth = dist;
                                self.ui_state.timeline.add_feature(
                                    "Extrude",
                                    crate::timeline::TimelineFeatureKind::Extrude {
                                        distance: dist,
                                        symmetric: false,
                                    },
                                );
                                Command::ExtrudeProfile {
                                    points: profile,
                                    distance: dist,
                                    symmetric: false,
                                }
                            }
                            FeatureOpKind::Revolve => {
                                self.ui_state.primitive = PrimitiveKind::Cylinder;
                                self.ui_state.timeline.add_feature(
                                    "Revolve",
                                    crate::timeline::TimelineFeatureKind::Revolve {
                                        angle_deg: 360.0,
                                    },
                                );
                                let rev_prof =
                                    vec![[4.0, -hh], [4.0 + hw, -hh], [4.0 + hw, hh], [4.0, hh]];
                                Command::RevolveProfile {
                                    points: rev_prof,
                                    axis: "y".to_string(),
                                    angle_radians: std::f64::consts::TAU,
                                    segments: self.ui_state.segments,
                                }
                            }
                        };
                        self.ui_state.active_entity_id = Some(1);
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
        let modify_cmd = if actions.apply_chamfer {
            let edge_idx = self.ui_state.selected_edge_index.unwrap_or(0) % 12;
            Some(Command::ChamferBox {
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                edge_indices: vec![edge_idx],
                distance: self.ui_state.chamfer_distance,
                angle_deg: self.ui_state.chamfer_angle,
            })
        } else if actions.apply_fillet {
            let edge_idx = self.ui_state.selected_edge_index.unwrap_or(0) % 12;
            Some(Command::FilletBox {
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                edge_indices: vec![edge_idx],
                radius: self.ui_state.fillet_radius,
                segments: 8,
            })
        } else if actions.apply_shell {
            Some(Command::ShellBox {
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                open_face_indices: vec![1],
                thickness: self.ui_state.shell_thickness,
            })
        } else if actions.apply_pattern {
            Some(Command::PatternBox {
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                circular: self.ui_state.pattern_circular,
                count1: self.ui_state.pattern_count,
                spacing1: self.ui_state.pattern_spacing,
                count2: 1,
                spacing2: self.ui_state.pattern_spacing,
                total_angle_deg: 360.0,
            })
        } else if actions.export_step {
            Some(Command::ExportStep {
                name: self.ui_state.primitive.node_name().to_string(),
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                material: Some(self.ui_state.material.label().to_string()),
                density_kg_m3: Some(2700.0),
                placement: [0.0, 0.0, 0.0],
            })
        } else if actions.import_step {
            match std::fs::read_to_string("export.step") {
                Ok(step_text) => Some(Command::ImportStep { step_text }),
                Err(err) => {
                    self.last_error = Some(format!("read export.step failed: {err}"));
                    None
                }
            }
        } else if actions.export_stl || actions.export_3mf {
            let fmt = if actions.export_3mf { "3mf" } else { "stl" };
            Some(Command::ExportMesh {
                name: self.ui_state.primitive.node_name().to_string(),
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                format: fmt.to_string(),
            })
        } else if actions.apply_field_lattice {
            let n = self.ui_state.pattern_count.clamp(2, 6);
            let sp = self.ui_state.pattern_spacing.max(self.ui_state.width + 2.0);
            Some(Command::FieldPatternBox {
                width: (self.ui_state.width * 0.4).max(2.0),
                height: (self.ui_state.height * 0.4).max(2.0),
                depth: (self.ui_state.depth * 0.4).max(2.0),
                counts: [n, n, 1],
                spacing: [sp, sp, sp],
                field_kind: if self.ui_state.pattern_circular {
                    "gyroid".to_string()
                } else {
                    "radial".to_string()
                },
                min_scale: 0.3,
                max_scale: 1.0,
                threshold: 0.1,
            })
        } else if actions.project_hlr {
            Some(Command::ProjectHlrBox {
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                view: "iso".to_string(),
            })
        } else if actions.check_printability {
            Some(Command::CheckPrintabilityBox {
                width: self.ui_state.width,
                height: self.ui_state.height,
                depth: self.ui_state.depth,
                min_wall_mm: 0.8,
            })
        } else {
            None
        };
        if let Some(cmd) = modify_cmd {
            if let Some(ref mut backend) = self.backend {
                match backend.execute(cmd) {
                    Ok(reply) => {
                        self.last_ipc_ms = reply.roundtrip.as_secs_f64() * 1000.0;
                        if let CorePayload::Mesh(m) = reply.payload {
                            self.mesh = Some(Arc::new(m));
                            self.mesh_version += 1;
                            self.last_error = None;
                        } else if let CorePayload::StepText { step_text } = reply.payload {
                            if let Err(err) = std::fs::write("export.step", step_text) {
                                self.last_error = Some(format!("write export.step failed: {err}"));
                            } else {
                                self.last_error = None;
                            }
                        } else if let CorePayload::ExportedMesh {
                            format,
                            content,
                            watertight: _,
                            slivers_removed: _,
                        } = reply.payload
                        {
                            let path = if format == "3mf" {
                                "export.3mf"
                            } else {
                                "export.stl"
                            };
                            if let Err(err) = std::fs::write(path, content) {
                                self.last_error = Some(format!("write {path} failed: {err}"));
                            } else {
                                self.last_error = None;
                            }
                        } else if let CorePayload::HlrProjection {
                            view,
                            visible,
                            hidden,
                        } = reply.payload
                        {
                            self.ui_state.picked_label = Some(format!(
                                "HLR({view}): {} vis / {} hid",
                                visible.len(),
                                hidden.len()
                            ));
                            self.last_error = None;
                        } else if let CorePayload::Printability {
                            printable,
                            min_dim_mm,
                            warnings,
                            ..
                        } = reply.payload
                        {
                            self.ui_state.picked_label = Some(if printable {
                                format!("DFM: OK ({min_dim_mm:.1} mm)")
                            } else {
                                format!(
                                    "DFM: {}",
                                    warnings.first().map(String::as_str).unwrap_or("Warn")
                                )
                            });
                            self.last_error = None;
                        }
                    }
                    Err(err) => self.last_error = Some(err.to_string()),
                }
            }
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
                if asm_acts.insert_active {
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
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(tokens.bg_viewport))
                .show(ctx, |ui| {
                    let rect = ui.max_rect();
                    let asm_gizmo_busy = self.ui_state.workspace == WorkspaceKind::Assembly
                        && draw_assembly_gizmo(ui, rect, &self.camera, &mut self.assembly);
                    if asm_gizmo_busy {
                        if let Some(composed) = self.assembly.compose_mesh() {
                            self.mesh = Some(Arc::new(composed));
                            self.mesh_version += 1;
                        }
                    }
                    let gizmo_busy = asm_gizmo_busy
                        || draw_feature_gizmo(ui, rect, &self.camera, &mut self.feature_op, tokens);
                    let response = ui.interact(
                        rect,
                        ui.id().with("viewport_drag"),
                        egui::Sense::click_and_drag(),
                    );

                    if response.secondary_clicked() {
                        self.pie_center = response.interact_pointer_pos();
                    }
                    if !gizmo_busy
                        && self.ui_state.workspace != WorkspaceKind::Sketch
                        && response.clicked()
                    {
                        if let (Some(pos), Some(active_mesh)) =
                            (response.interact_pointer_pos(), self.mesh.as_ref())
                        {
                            match picking::pick_mesh_entity(&self.camera, rect, pos, active_mesh) {
                                Some(picking::PickedEntity::Edge { index, .. }) => {
                                    self.ui_state.selected_edge_index = Some(index);
                                    self.ui_state.picked_label = Some(format!("Edge #{index}"));
                                }
                                Some(picking::PickedEntity::Face { index, .. }) => {
                                    self.ui_state.picked_label = Some(format!("Face #{index}"));
                                }
                                None => {
                                    self.ui_state.picked_label = None;
                                }
                            }
                        }
                    }

                    if !gizmo_busy
                        && (response.dragged_by(egui::PointerButton::Middle)
                            || response.dragged_by(egui::PointerButton::Primary))
                    {
                        let delta = response.drag_delta();
                        if ui.input(|i| i.modifiers.shift) {
                            self.camera.pan(delta.x, delta.y);
                        } else {
                            self.camera.orbit(-delta.x * 0.008, delta.y * 0.008);
                        }
                    }

                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll.abs() > 0.0 && response.hovered() {
                        self.camera.zoom(1.0 - (scroll * 0.0015).clamp(-0.3, 0.3));
                    }

                    let mesh = self
                        .mesh
                        .as_ref()
                        .map(|m| (self.mesh_version, Arc::clone(m)));
                    let ghost = self
                        .feature_op
                        .ghost_mesh
                        .as_ref()
                        .map(|g| (self.feature_op.ghost_version, Arc::clone(g)));
                    let aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
                    let cb = egui_wgpu::Callback::new_paint_callback(
                        rect,
                        ViewportCallback {
                            camera: self.camera,
                            aspect,
                            material_color: self.ui_state.material.viewport_color(),
                            mesh,
                            ghost,
                        },
                    );
                    ui.painter().add(cb);

                    let tri_count = self.mesh.as_ref().map(|m| m.indices.len() / 3).unwrap_or(0);
                    draw_t_toolbar(ctx, rect, &mut self.ui_state, tokens, &mut actions);
                    if actions.rebuild_active {
                        self.commit_history();
                        self.rebuild_active();
                    }
                    if self.ui_state.workspace == WorkspaceKind::Sketch
                        && draw_sketch_hud_and_canvas(
                            ctx,
                            rect,
                            &mut self.sketch,
                            &mut self.camera,
                            tokens,
                        )
                    {
                        self.ui_state.workspace = WorkspaceKind::Model3D;
                    }
                    if let Some(cmd) = draw_viewport_overlays(
                        ctx,
                        rect,
                        &mut self.camera,
                        self.ui_state.show_viewcube,
                        &self.core_status,
                        self.last_ipc_ms,
                        tri_count,
                    ) {
                        pending_cmd = Some(cmd);
                    }
                });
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

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ZeroCubeCAD")
            .with_inner_size([1360.0, 820.0]),
        depth_buffer: 32,
        ..Default::default()
    };
    eframe::run_native(
        "ZeroCubeCAD",
        options,
        Box::new(|cc| Ok(Box::new(ZeroCubeApp::new(cc)))),
    )
}
