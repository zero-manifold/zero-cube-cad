//! ZeroCubeCAD (`zero-cube-cad`) — Desktop application entry point (F04-F05).

mod backend;
mod camera;
mod protocol;
mod viewport;

use std::sync::Arc;

use eframe::egui;
use eframe::egui_wgpu;

use crate::backend::{CoreBackend, SidecarBackend};
use crate::camera::OrbitCamera;
use crate::protocol::{Command, CorePayload, MeshData, PROTOCOL_VERSION};
use crate::viewport::{ViewportCallback, ViewportResources};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WorkspaceKind {
    Part,
    Sketch,
    Am,
    Drawing,
}

impl WorkspaceKind {
    fn label(self) -> &'static str {
        match self {
            Self::Part => "3D Model",
            Self::Sketch => "Sketch",
            Self::Am => "AM (3D Print)",
            Self::Drawing => "Drawing",
        }
    }
}

struct ZeroCubeApp {
    backend: Option<SidecarBackend>,
    core_status: String,
    last_ipc_ms: f64,
    camera: OrbitCamera,
    workspace: WorkspaceKind,
    zen_mode: bool,
    width: f64,
    height: f64,
    depth: f64,
    mesh: Option<Arc<MeshData>>,
    mesh_dirty: bool,
    last_error: Option<String>,
}

impl ZeroCubeApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_inventor_dark_theme(&cc.egui_ctx);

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

        let mut app = Self {
            backend,
            core_status,
            last_ipc_ms,
            camera: OrbitCamera::default(),
            workspace: WorkspaceKind::Part,
            zen_mode: false,
            width: 20.0,
            height: 15.0,
            depth: 10.0,
            mesh: None,
            mesh_dirty: false,
            last_error: None,
        };
        app.rebuild_box();
        app
    }

    fn rebuild_box(&mut self) {
        let Some(ref mut backend) = self.backend else {
            return;
        };
        match backend.execute(Command::CreateBox {
            width: self.width,
            height: self.height,
            depth: self.depth,
        }) {
            Ok(reply) => {
                self.last_ipc_ms = reply.roundtrip.as_secs_f64() * 1000.0;
                if let CorePayload::Mesh(m) = reply.payload {
                    self.mesh = Some(Arc::new(m));
                    self.mesh_dirty = true;
                    self.last_error = None;
                }
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
            }
        }
    }
}

impl eframe::App for ZeroCubeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            self.zen_mode = !self.zen_mode;
        }

        if !self.zen_mode {
            egui::TopBottomPanel::top("top_workspaces").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("ZeroCubeCAD");
                    ui.separator();
                    for ws in [
                        WorkspaceKind::Part,
                        WorkspaceKind::Sketch,
                        WorkspaceKind::Am,
                        WorkspaceKind::Drawing,
                    ] {
                        if ui
                            .selectable_label(self.workspace == ws, ws.label())
                            .clicked()
                        {
                            self.workspace = ws;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Zen (F12)").clicked() {
                            self.zen_mode = true;
                        }
                        ui.label(&self.core_status);
                    });
                });
            });

            egui::SidePanel::left("model_browser")
                .default_width(250.0)
                .show(ctx, |ui| {
                    ui.heading("Model");
                    ui.separator();
                    ui.collapsing("Part1", |ui| {
                        ui.label("Origin (XY, XZ, YZ)");
                        ui.label("Solid1 (Box1)");
                    });

                    ui.add_space(12.0);
                    ui.heading("Properties — Box1");
                    ui.separator();

                    let mut changed = false;
                    egui::Grid::new("box_props").num_columns(2).show(ui, |ui| {
                        ui.label("Width (X):");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.width)
                                    .range(0.1..=500.0)
                                    .speed(0.2),
                            )
                            .changed();
                        ui.end_row();

                        ui.label("Height (Y):");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.height)
                                    .range(0.1..=500.0)
                                    .speed(0.2),
                            )
                            .changed();
                        ui.end_row();

                        ui.label("Depth (Z):");
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut self.depth)
                                    .range(0.1..=500.0)
                                    .speed(0.2),
                            )
                            .changed();
                        ui.end_row();
                    });

                    if changed || ui.button("Rebuild").clicked() {
                        self.rebuild_box();
                    }

                    if let Some(ref err) = self.last_error {
                        ui.colored_label(egui::Color32::LIGHT_RED, err);
                    }
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(20, 23, 28)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let response = ui.interact(
                    rect,
                    ui.id().with("viewport_drag"),
                    egui::Sense::click_and_drag(),
                );

                if response.dragged_by(egui::PointerButton::Middle)
                    || response.dragged_by(egui::PointerButton::Primary)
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

                let pending_mesh = if self.mesh_dirty {
                    self.mesh_dirty = false;
                    self.mesh.clone()
                } else {
                    None
                };

                let aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
                let cb = egui_wgpu::Callback::new_paint_callback(
                    rect,
                    ViewportCallback {
                        camera: self.camera,
                        aspect,
                        pending_mesh,
                    },
                );
                ui.painter().add(cb);

                // ViewCube quick-orientation overlay (top-right).
                egui::Area::new(egui::Id::new("viewcube_hud"))
                    .fixed_pos(egui::pos2(rect.right() - 165.0, rect.top() + 10.0))
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.small_button("ISO").clicked() {
                                    self.camera.set_iso();
                                }
                                if ui.small_button("TOP").clicked() {
                                    self.camera.set_top();
                                }
                                if ui.small_button("FRT").clicked() {
                                    self.camera.set_front();
                                }
                                if ui.small_button("RGT").clicked() {
                                    self.camera.set_right();
                                }
                            });
                        });
                    });

                // Live telemetry HUD (bottom-left).
                let tri_count = self.mesh.as_ref().map(|m| m.indices.len() / 3).unwrap_or(0);
                egui::Area::new(egui::Id::new("telemetry_hud"))
                    .fixed_pos(egui::pos2(rect.left() + 12.0, rect.bottom() - 28.0))
                    .show(ctx, |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}  |  IPC: {:.2} ms  |  Tris: {}",
                                self.core_status, self.last_ipc_ms, tri_count
                            ))
                            .small()
                            .color(egui::Color32::from_rgb(165, 175, 190)),
                        );
                    });
            });
    }
}

fn configure_inventor_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::from_rgb(33, 37, 43);
    visuals.window_fill = egui::Color32::from_rgb(38, 43, 50);
    visuals.selection.bg_fill = egui::Color32::from_rgb(0, 145, 230);
    ctx.set_visuals(visuals);
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ZeroCubeCAD")
            .with_inner_size([1280.0, 760.0]),
        depth_buffer: 32,
        ..Default::default()
    };
    eframe::run_native(
        "ZeroCubeCAD",
        options,
        Box::new(|cc| Ok(Box::new(ZeroCubeApp::new(cc)))),
    )
}
