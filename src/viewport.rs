//! `wgpu` 3D CAD viewport renderer: shaded B-Rep mesh, crisp edges, and origin grid.

use bytemuck::{Pod, Zeroable};
use eframe::egui_wgpu::wgpu;
use wgpu::util::DeviceExt;

use crate::protocol::MeshData;

pub use crate::viewport_callback::ViewportCallback;

const SHADER_WGSL: &str = include_str!("shader.wgsl");

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Uniforms {
    pub(crate) view_proj: [[f32; 4]; 4],
    pub(crate) eye_pos: [f32; 4],
    pub(crate) ghost_color: [f32; 4],
    pub(crate) base_color: [f32; 4],
    pub(crate) render_params: [f32; 4],
    pub(crate) env_color: [f32; 4],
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
    pub(crate) mesh_pipeline: wgpu::RenderPipeline,
    pub(crate) ghost_pipeline: wgpu::RenderPipeline,
    pub(crate) line_pipeline: wgpu::RenderPipeline,
    pub(crate) uniform_buf: wgpu::Buffer,
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) uploaded_version: u64,
    pub(crate) mesh_vb: Option<wgpu::Buffer>,
    pub(crate) mesh_ib: Option<wgpu::Buffer>,
    pub(crate) mesh_index_count: u32,
    pub(crate) edge_vb: Option<wgpu::Buffer>,
    pub(crate) edge_vertex_count: u32,
    pub(crate) ghost_version: u64,
    pub(crate) ghost_vb: Option<wgpu::Buffer>,
    pub(crate) ghost_ib: Option<wgpu::Buffer>,
    pub(crate) ghost_index_count: u32,
    pub(crate) ghost_edge_vb: Option<wgpu::Buffer>,
    pub(crate) ghost_edge_vertex_count: u32,
    pub(crate) grid_vb: wgpu::Buffer,
    pub(crate) grid_vertex_count: u32,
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
                render_params: [0.0, 0.35, 0.32, 1.0],
                env_color: [0.88, 0.92, 0.98, 0.40],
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
