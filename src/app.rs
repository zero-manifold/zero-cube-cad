//! Application state and command/IPC actions.

use std::sync::Arc;

use eframe::egui;

use crate::assembly::AssemblyState;
use crate::backend::{CoreBackend, SidecarBackend};
use crate::camera::OrbitCamera;
use crate::commands::{AppCommand, CommandPaletteState};
use crate::document::{load_zcc, save_zcc, DocumentSnapshot, HistoryStack};
use crate::drawing::DrawingState;
use crate::feature_op::FeatureOpState;
use crate::protocol::{Command, CorePayload, MeshData, PROTOCOL_VERSION};
use crate::sketch_ui::SketchState;
use crate::theme::{ThemeMode, ThemeTokens};
use crate::ui::{PrimitiveKind, UiState, WorkspaceKind};
use crate::viewport::ViewportResources;

pub(crate) struct ZeroCubeApp {
    pub(crate) backend: Option<SidecarBackend>,
    pub(crate) core_status: String,
    pub(crate) last_ipc_ms: f64,
    pub(crate) camera: OrbitCamera,
    pub(crate) ui_state: UiState,
    pub(crate) palette: CommandPaletteState,
    pub(crate) pie_center: Option<egui::Pos2>,
    pub(crate) mesh: Option<Arc<MeshData>>,
    pub(crate) mesh_version: u64,
    pub(crate) last_error: Option<String>,
    pub(crate) history: HistoryStack,
    pub(crate) last_snapshot: DocumentSnapshot,
    pub(crate) sketch: SketchState,
    pub(crate) feature_op: FeatureOpState,
    pub(crate) drawing: DrawingState,
    pub(crate) assembly: AssemblyState,
}

impl ZeroCubeApp {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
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

    pub(crate) fn commit_history(&mut self) {
        let current = DocumentSnapshot::from_ui(&self.ui_state);
        self.history.record(self.last_snapshot.clone(), &current);
        self.last_snapshot = current;
        self.sync_history_flags();
    }

    fn sync_history_flags(&mut self) {
        self.ui_state.can_undo = self.history.can_undo();
        self.ui_state.can_redo = self.history.can_redo();
    }

    pub(crate) fn undo(&mut self) {
        let current = DocumentSnapshot::from_ui(&self.ui_state);
        if let Some(prev) = self.history.undo(&current) {
            prev.apply_to_ui(&mut self.ui_state);
            self.last_snapshot = prev;
            self.sync_history_flags();
            self.rebuild_active();
        }
    }

    pub(crate) fn redo(&mut self) {
        let current = DocumentSnapshot::from_ui(&self.ui_state);
        if let Some(next) = self.history.redo(&current) {
            next.apply_to_ui(&mut self.ui_state);
            self.last_snapshot = next;
            self.sync_history_flags();
            self.rebuild_active();
        }
    }

    pub(crate) fn save_project(&mut self) {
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

    pub(crate) fn open_project(&mut self) {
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

    pub(crate) fn rebuild_active(&mut self) {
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

    pub(crate) fn execute_command(&mut self, ctx: &egui::Context, cmd: AppCommand) {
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
