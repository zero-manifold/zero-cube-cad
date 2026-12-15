//! `egui_wgpu` render callback for the 3D CAD viewport.

use std::sync::Arc;

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};

use crate::camera::OrbitCamera;
use crate::protocol::MeshData;
use crate::viewport::{GhostMeshData, Uniforms, ViewportResources};

pub struct ViewportCallback {
    pub camera: OrbitCamera,
    pub aspect: f32,
    pub material_color: [f32; 4],
    pub render_params: [f32; 4],
    pub env_color: [f32; 4],
    pub show_edges: bool,
    pub show_grid: bool,
    pub mesh: Option<(u64, Arc<MeshData>)>,
    pub ghost: Option<(u64, Arc<GhostMeshData>)>,
}

impl egui_wgpu::CallbackTrait for ViewportCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = callback_resources.get_mut::<ViewportResources>() {
            if let Some((ver, mesh)) = &self.mesh {
                if *ver != res.uploaded_version {
                    res.upload_mesh(device, mesh);
                    res.uploaded_version = *ver;
                }
            }
            if let Some((ver, ghost)) = &self.ghost {
                if *ver != res.ghost_version {
                    res.upload_ghost(device, ghost);
                    res.ghost_version = *ver;
                }
            } else if res.ghost_version != 0 {
                res.clear_ghost();
            }
            let ghost_color = self
                .ghost
                .as_ref()
                .map(|(_, g)| g.color)
                .unwrap_or([0.22, 0.74, 0.98, 0.35]);
            let view_proj = self.camera.view_proj(self.aspect).to_cols_array_2d();
            let eye = self.camera.eye();
            queue.write_buffer(
                &res.uniform_buf,
                0,
                bytemuck::bytes_of(&Uniforms {
                    view_proj,
                    eye_pos: [eye.x, eye.y, eye.z, 1.0],
                    ghost_color,
                    base_color: self.material_color,
                    render_params: self.render_params,
                    env_color: self.env_color,
                }),
            );
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(res) = callback_resources.get::<ViewportResources>() else {
            return;
        };

        if self.show_grid {
            render_pass.set_pipeline(&res.line_pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.set_vertex_buffer(0, res.grid_vb.slice(..));
            render_pass.draw(0..res.grid_vertex_count, 0..1);
        }

        if let (Some(vb), Some(ib)) = (&res.mesh_vb, &res.mesh_ib) {
            render_pass.set_pipeline(&res.mesh_pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.set_vertex_buffer(0, vb.slice(..));
            render_pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..res.mesh_index_count, 0, 0..1);
        }

        if self.show_edges {
            if let Some(edge_vb) = &res.edge_vb {
                render_pass.set_pipeline(&res.line_pipeline);
                render_pass.set_bind_group(0, &res.bind_group, &[]);
                render_pass.set_vertex_buffer(0, edge_vb.slice(..));
                render_pass.draw(0..res.edge_vertex_count, 0..1);
            }
        }

        if let (Some(vb), Some(ib)) = (&res.ghost_vb, &res.ghost_ib) {
            render_pass.set_pipeline(&res.ghost_pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.set_vertex_buffer(0, vb.slice(..));
            render_pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..res.ghost_index_count, 0, 0..1);
        }

        if let Some(ghost_edge_vb) = &res.ghost_edge_vb {
            render_pass.set_pipeline(&res.line_pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.set_vertex_buffer(0, ghost_edge_vb.slice(..));
            render_pass.draw(0..res.ghost_edge_vertex_count, 0..1);
        }
    }
}
