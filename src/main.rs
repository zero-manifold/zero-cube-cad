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
mod feature_panel;
#[cfg(not(target_arch = "wasm32"))]
mod headless;
mod icons;
mod ipc_dispatch;
mod navigation;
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
use crate::sketch_ui::{draw_reference_planes_3d, draw_sketch_hud_and_canvas, SketchState};
use crate::theme::{ThemeMode, ThemeTokens};
use crate::ui::{
    draw_agentic_dock, draw_bottom_timeline, draw_model_browser, draw_properties_panel,
    draw_radial_pie_menu, draw_t_toolbar, draw_top_chrome, draw_viewport_overlays, PrimitiveKind,
    UiActions, UiState, WorkspaceKind,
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
        if app.ui_state.active_entity_id.is_some() {
            app.rebuild_active();
        }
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
        #[cfg(not(target_arch = "wasm32"))]
        {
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
        #[cfg(target_arch = "wasm32")]
        {
            self.last_error = Some("Guardado local .zcc disponible en build nativa".to_string());
        }
    }

    fn open_project(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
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
        #[cfg(target_arch = "wasm32")]
        {
            self.last_error = Some("Apertura local .zcc disponible en build nativa".to_string());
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
                self.ui_state.theme_mode = if self.ui_state.theme_mode.is_dark() {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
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
                    let in_sketch_draw = self.ui_state.workspace == WorkspaceKind::Sketch
                        && !self.sketch.awaiting_plane;
                    let response = ui.interact(
                        rect,
                        ui.id().with("viewport_drag"),
                        if in_sketch_draw {
                            egui::Sense::drag()
                        } else {
                            egui::Sense::click_and_drag()
                        },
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

                    if !gizmo_busy {
                        navigation::apply_viewport_navigation(
                            ui,
                            &response,
                            &mut self.camera,
                            self.ui_state.navigation_scheme,
                            self.ui_state.invert_zoom,
                        );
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
                    let is_render_ws = self.ui_state.workspace == WorkspaceKind::Render;
                    let rs = self.ui_state.render_settings;
                    let env_rgb = rs.env_preset.env_rgb();
                    let cb = egui_wgpu::Callback::new_paint_callback(
                        rect,
                        ViewportCallback {
                            camera: self.camera,
                            aspect,
                            material_color: self.ui_state.material.viewport_color(),
                            render_params: [
                                if is_render_ws { 1.0 } else { 0.0 },
                                rs.metallic,
                                rs.roughness,
                                rs.exposure,
                            ],
                            env_color: [env_rgb[0], env_rgb[1], env_rgb[2], rs.rim_strength],
                            show_edges: !is_render_ws || rs.show_edges,
                            show_grid: if is_render_ws {
                                rs.show_grid
                            } else {
                                self.ui_state.show_origin
                            },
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
                    let show_planes = self.ui_state.show_origin
                        || (self.ui_state.workspace == WorkspaceKind::Sketch
                            && self.sketch.awaiting_plane);
                    if show_planes
                        && (self.ui_state.workspace != WorkspaceKind::Sketch
                            || self.sketch.awaiting_plane)
                    {
                        let awaiting = self.ui_state.workspace == WorkspaceKind::Sketch
                            && self.sketch.awaiting_plane;
                        if let Some(pl) = draw_reference_planes_3d(
                            ctx,
                            rect,
                            &self.camera,
                            awaiting,
                            self.sketch.plane,
                            tokens,
                        ) {
                            self.sketch.plane = pl;
                            self.sketch.awaiting_plane = false;
                            pl.align_camera(&mut self.camera);
                        }
                    }

                    if actions.finish_sketch
                        || (self.ui_state.workspace == WorkspaceKind::Sketch
                            && draw_sketch_hud_and_canvas(
                                ctx,
                                rect,
                                &mut self.sketch,
                                &mut self.camera,
                                tokens,
                            ))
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

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    if let Some(code) = headless::try_run_headless() {
        std::process::exit(code);
    }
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

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(canvas) = document
            .get_element_by_id("zerocube_canvas")
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        else {
            return;
        };
        let _ = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(ZeroCubeApp::new(cc)))),
            )
            .await;
    });
}
