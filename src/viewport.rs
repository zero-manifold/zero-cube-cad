//! `wgpu` 3D CAD viewport renderer: shaded B-Rep mesh, crisp edges, and origin grid.

use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use wgpu::util::DeviceExt;

use crate::camera::OrbitCamera;
use crate::protocol::MeshData;

const SHADER_WGSL: &str = r#"
struct Uniforms {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    ghost_color: vec4<f32>,
    base_color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct MeshIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct MeshOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

@vertex
fn vs_mesh(in: MeshIn) -> MeshOut {
    var out: MeshOut;
    out.clip_pos = uniforms.view_proj * vec4<f32>(in.pos, 1.0);
    out.world_pos = in.pos;
    out.normal = in.normal;
    return out;
}

@fragment
fn fs_mesh(in: MeshOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let key_dir = normalize(vec3<f32>(0.55, 0.35, 0.75));
    let fill_dir = normalize(vec3<f32>(-0.6, -0.4, 0.25));
    let key = max(dot(n, key_dir), 0.0) * 0.65;
    let fill = max(dot(n, fill_dir), 0.0) * 0.25;
    let ambient = 0.24;

    let base_color = uniforms.base_color.rgb;
    let spec_strength = uniforms.base_color.a;
    let view_dir = normalize(uniforms.eye_pos.xyz - in.world_pos);
    let half_vec = normalize(key_dir + view_dir);
    let spec = pow(max(dot(n, half_vec), 0.0), 32.0) * spec_strength;
    let lit = base_color * (ambient + key + fill) + vec3<f32>(spec);
    return vec4<f32>(lit, 1.0);
}

@fragment
fn fs_ghost(in: MeshOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let key_dir = normalize(vec3<f32>(0.55, 0.35, 0.75));
    let key = max(abs(dot(n, key_dir)), 0.25) * 0.75 + 0.25;
    return vec4<f32>(uniforms.ghost_color.rgb * key, uniforms.ghost_color.a);
}

struct LineIn {
    @location(0) pos: vec3<f32>,
    @location(1) color: vec3<f32>,
};

struct LineOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_line(in: LineIn) -> LineOut {
    var out: LineOut;
    out.clip_pos = uniforms.view_proj * vec4<f32>(in.pos, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_line(in: LineOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    eye_pos: [f32; 4],
    ghost_color: [f32; 4],
    base_color: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct GhostMeshData {
    pub mesh: MeshData,
    pub color: [f32; 4],
    pub edge_color: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MeshVertex {
    pos: [f32; 3],
    normal: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LineVertex {
    pos: [f32; 3],
    color: [f32; 3],
}

pub struct ViewportResources {
    mesh_pipeline: wgpu::RenderPipeline,
    ghost_pipeline: wgpu::RenderPipeline,
    line_pipeline: wgpu::RenderPipeline,
    uniform_buf: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    uploaded_version: u64,
    mesh_vb: Option<wgpu::Buffer>,
    mesh_ib: Option<wgpu::Buffer>,
    mesh_index_count: u32,
    edge_vb: Option<wgpu::Buffer>,
    edge_vertex_count: u32,
    ghost_version: u64,
    ghost_vb: Option<wgpu::Buffer>,
    ghost_ib: Option<wgpu::Buffer>,
    ghost_index_count: u32,
    ghost_edge_vb: Option<wgpu::Buffer>,
    ghost_edge_vertex_count: u32,
    grid_vb: wgpu::Buffer,
    grid_vertex_count: u32,
}

impl ViewportResources {
    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("zc_viewport_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_WGSL.into()),
        });

        let uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("zc_uniform_buf"),
            contents: bytemuck::bytes_of(&Uniforms {
                view_proj: glam::Mat4::IDENTITY.to_cols_array_2d(),
                eye_pos: [0.0, 0.0, 0.0, 1.0],
                ghost_color: [0.22, 0.74, 0.98, 0.35],
                base_color: [0.76, 0.80, 0.85, 0.45],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("zc_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("zc_bg"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buf.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("zc_pipeline_layout"),
            bind_group_layouts: &[&bgl],
            push_constant_ranges: &[],
        });

        let depth_stencil = Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        });

        let mesh_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("zc_mesh_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_mesh"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<MeshVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_mesh"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: depth_stencil.clone(),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let ghost_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("zc_ghost_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_mesh"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<MeshVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_ghost"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("zc_line_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_line"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<LineVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_line"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let grid_vertices = build_origin_grid();
        let grid_vertex_count = grid_vertices.len() as u32;
        let grid_vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("zc_grid_vb"),
            contents: bytemuck::cast_slice(&grid_vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        Self {
            mesh_pipeline,
            ghost_pipeline,
            line_pipeline,
            uniform_buf,
            bind_group,
            uploaded_version: 0,
            mesh_vb: None,
            mesh_ib: None,
            mesh_index_count: 0,
            edge_vb: None,
            edge_vertex_count: 0,
            ghost_version: 0,
            ghost_vb: None,
            ghost_ib: None,
            ghost_index_count: 0,
            ghost_edge_vb: None,
            ghost_edge_vertex_count: 0,
            grid_vb,
            grid_vertex_count,
        }
    }

    fn build_mesh_buffers(
        device: &wgpu::Device,
        label_prefix: &str,
        mesh: &MeshData,
        edge_color: [f32; 3],
    ) -> (
        Option<wgpu::Buffer>,
        Option<wgpu::Buffer>,
        u32,
        Option<wgpu::Buffer>,
        u32,
    ) {
        let vertices: Vec<MeshVertex> = mesh
            .positions
            .iter()
            .zip(mesh.normals.iter())
            .map(|(&pos, &normal)| MeshVertex { pos, normal })
            .collect();

        let (vb, ib, index_count) = if !vertices.is_empty() && !mesh.indices.is_empty() {
            (
                Some(
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(&format!("{label_prefix}_vb")),
                        contents: bytemuck::cast_slice(&vertices),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                ),
                Some(
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(&format!("{label_prefix}_ib")),
                        contents: bytemuck::cast_slice(&mesh.indices),
                        usage: wgpu::BufferUsages::INDEX,
                    }),
                ),
                mesh.indices.len() as u32,
            )
        } else {
            (None, None, 0)
        };

        let (edge_vb, edge_count) = if !mesh.edge_lines.is_empty() {
            let edges: Vec<LineVertex> = mesh
                .edge_lines
                .iter()
                .map(|&pos| LineVertex {
                    pos,
                    color: edge_color,
                })
                .collect();
            (
                Some(
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(&format!("{label_prefix}_edge_vb")),
                        contents: bytemuck::cast_slice(&edges),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                ),
                edges.len() as u32,
            )
        } else {
            (None, 0)
        };

        (vb, ib, index_count, edge_vb, edge_count)
    }

    pub fn upload_mesh(&mut self, device: &wgpu::Device, mesh: &MeshData) {
        let (vb, ib, count, edge_vb, edge_count) =
            Self::build_mesh_buffers(device, "zc_mesh", mesh, [0.08, 0.11, 0.14]);
        self.mesh_vb = vb;
        self.mesh_ib = ib;
        self.mesh_index_count = count;
        self.edge_vb = edge_vb;
        self.edge_vertex_count = edge_count;
    }

    pub fn upload_ghost(&mut self, device: &wgpu::Device, ghost: &GhostMeshData) {
        let (vb, ib, count, edge_vb, edge_count) =
            Self::build_mesh_buffers(device, "zc_ghost", &ghost.mesh, ghost.edge_color);
        self.ghost_vb = vb;
        self.ghost_ib = ib;
        self.ghost_index_count = count;
        self.ghost_edge_vb = edge_vb;
        self.ghost_edge_vertex_count = edge_count;
    }

    pub fn clear_ghost(&mut self) {
        self.ghost_version = 0;
        self.ghost_vb = None;
        self.ghost_ib = None;
        self.ghost_index_count = 0;
        self.ghost_edge_vb = None;
        self.ghost_edge_vertex_count = 0;
    }
}

pub struct ViewportCallback {
    pub camera: OrbitCamera,
    pub aspect: f32,
    pub material_color: [f32; 4],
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

        render_pass.set_pipeline(&res.line_pipeline);
        render_pass.set_bind_group(0, &res.bind_group, &[]);
        render_pass.set_vertex_buffer(0, res.grid_vb.slice(..));
        render_pass.draw(0..res.grid_vertex_count, 0..1);

        if let (Some(vb), Some(ib)) = (&res.mesh_vb, &res.mesh_ib) {
            render_pass.set_pipeline(&res.mesh_pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.set_vertex_buffer(0, vb.slice(..));
            render_pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..res.mesh_index_count, 0, 0..1);
        }

        if let Some(edge_vb) = &res.edge_vb {
            render_pass.set_pipeline(&res.line_pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.set_vertex_buffer(0, edge_vb.slice(..));
            render_pass.draw(0..res.edge_vertex_count, 0..1);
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

fn build_origin_grid() -> Vec<LineVertex> {
    let mut lines = Vec::new();
    let extent = 50.0_f32;
    let step = 5.0_f32;
    let grid_color = [0.22, 0.25, 0.30];

    let steps = (extent / step) as i32;
    for i in -steps..=steps {
        let coord = i as f32 * step;
        if i != 0 {
            lines.push(LineVertex {
                pos: [-extent, coord, 0.0],
                color: grid_color,
            });
            lines.push(LineVertex {
                pos: [extent, coord, 0.0],
                color: grid_color,
            });
            lines.push(LineVertex {
                pos: [coord, -extent, 0.0],
                color: grid_color,
            });
            lines.push(LineVertex {
                pos: [coord, extent, 0.0],
                color: grid_color,
            });
        }
    }

    // X (Red), Y (Green), Z (Blue) origin triad axes.
    lines.push(LineVertex {
        pos: [0.0, 0.0, 0.0],
        color: [0.90, 0.25, 0.25],
    });
    lines.push(LineVertex {
        pos: [extent, 0.0, 0.0],
        color: [0.90, 0.25, 0.25],
    });
    lines.push(LineVertex {
        pos: [0.0, 0.0, 0.0],
        color: [0.25, 0.85, 0.35],
    });
    lines.push(LineVertex {
        pos: [0.0, extent, 0.0],
        color: [0.25, 0.85, 0.35],
    });
    lines.push(LineVertex {
        pos: [0.0, 0.0, 0.0],
        color: [0.25, 0.55, 0.95],
    });
    lines.push(LineVertex {
        pos: [0.0, 0.0, 25.0],
        color: [0.25, 0.55, 0.95],
    });

    lines
}
