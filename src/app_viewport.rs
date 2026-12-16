//! Central 3D wgpu viewport, gizmo interaction, and 2D sketch overlay.

use eframe::{egui, egui_wgpu};
use std::sync::Arc;

use crate::app::ZeroCubeApp;
use crate::assembly::draw_assembly_gizmo;
use crate::commands::AppCommand;
use crate::feature_op::draw_feature_gizmo;
use crate::navigation;
use crate::picking;
use crate::sketch_ui::{draw_reference_planes_3d, draw_sketch_hud_and_canvas};
use crate::theme::ThemeTokens;
use crate::ui::{draw_t_toolbar, draw_viewport_overlays, UiActions, WorkspaceKind};
use crate::viewport::ViewportCallback;

impl ZeroCubeApp {
    pub(crate) fn draw_central_viewport(
        &mut self,
        ctx: &egui::Context,
        tokens: ThemeTokens,
        actions: &mut UiActions,
        mut pending_cmd: Option<AppCommand>,
    ) -> Option<AppCommand> {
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
                let in_sketch_draw =
                    self.ui_state.workspace == WorkspaceKind::Sketch && !self.sketch.awaiting_plane;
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
                draw_t_toolbar(ctx, rect, &mut self.ui_state, tokens, actions);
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
                    let vp_painter = ui.painter_at(rect);
                    if let Some(pl) = draw_reference_planes_3d(
                        ctx,
                        &vp_painter,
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

        pending_cmd
    }
}
