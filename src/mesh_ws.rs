//! Workspace `Mesh` (`F48c`): STL/OBJ import, parametric Depsgraph operation tree,
//! datum-based mirror/patterns, and `.zcc` snapshot persistence.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use glam::{EulerRot, Mat4, Vec3};
use serde::{Deserialize, Serialize};

use crate::protocol::MeshData;

pub const MAX_TRIANGLES: usize = 1_000_000;

/// Raw triangle mesh payload stored once in `Arc` and shared across operations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeshPayload {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl MeshPayload {
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn sample_box(w: f32, h: f32, d: f32) -> Self {
        let hw = w * 0.5;
        let hh = h * 0.5;
        let hd = d * 0.5;
        let corners = [
            [-hw, -hh, -hd],
            [hw, -hh, -hd],
            [hw, hh, -hd],
            [-hw, hh, -hd],
            [-hw, -hh, hd],
            [hw, -hh, hd],
            [hw, hh, hd],
            [-hw, hh, hd],
        ];
        let quads = [
            ([0, 3, 2, 1], [0.0, 0.0, -1.0]),
            ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
            ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
            ([2, 3, 7, 6], [0.0, 1.0, 0.0]),
            ([0, 4, 7, 3], [-1.0, 0.0, 0.0]),
            ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
        ];
        let mut positions = Vec::with_capacity(24);
        let mut normals = Vec::with_capacity(24);
        let mut indices = Vec::with_capacity(36);
        for (q, n) in quads {
            let base = positions.len() as u32;
            for idx in q {
                positions.push(corners[idx]);
                normals.push(n);
            }
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        Self {
            positions,
            normals,
            indices,
        }
    }
}

/// Parametric datum plane used by mirror operations.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MeshDatumPlane {
    XY,
    XZ,
    YZ,
    Custom { normal: [f64; 3], offset: f64 },
}

impl MeshDatumPlane {
    pub fn label(self) -> &'static str {
        match self {
            Self::XY => "XY",
            Self::XZ => "XZ",
            Self::YZ => "YZ",
            Self::Custom { .. } => "Custom",
        }
    }

    pub fn plane_normal_and_offset(self) -> (Vec3, f32) {
        match self {
            Self::XY => (Vec3::Z, 0.0),
            Self::XZ => (Vec3::Y, 0.0),
            Self::YZ => (Vec3::X, 0.0),
            Self::Custom { normal, offset } => {
                let n = Vec3::new(normal[0] as f32, normal[1] as f32, normal[2] as f32);
                let len = n.length();
                if len > 1e-6 {
                    (n / len, offset as f32)
                } else {
                    (Vec3::X, offset as f32)
                }
            }
        }
    }
}

/// Parametric operation node in the Mesh Workspace Depsgraph tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MeshOpKind {
    Import {
        source_name: String,
        triangles: usize,
    },
    Transform {
        translate: [f64; 3],
        rotate_deg: [f64; 3],
        scale: f64,
    },
    Mirror {
        plane: MeshDatumPlane,
        keep_original: bool,
    },
    PatternLinear {
        direction: [f64; 3],
        count: u32,
        spacing: f64,
    },
    PatternCircular {
        axis: [f64; 3],
        count: u32,
        angle_deg: f64,
    },
    Clean {
        weld_tol: f64,
        flip_normals: bool,
    },
}

impl MeshOpKind {
    pub fn short_name(&self) -> &'static str {
        match self {
            Self::Import { .. } => "ImportMesh",
            Self::Transform { .. } => "Transform",
            Self::Mirror { .. } => "Mirror",
            Self::PatternLinear { .. } => "LinearPattern",
            Self::PatternCircular { .. } => "CircularPattern",
            Self::Clean { .. } => "CleanMesh",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeshOpNode {
    pub id: u64,
    pub name: String,
    pub enabled: bool,
    pub kind: MeshOpKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeshWorkspaceSnapshot {
    pub source_mesh: Option<MeshPayload>,
    pub ops: Vec<MeshOpNode>,
}

#[derive(Debug, Clone)]
pub struct MeshWorkspaceState {
    pub source_mesh: Option<Arc<MeshPayload>>,
    pub ops: Vec<MeshOpNode>,
    pub selected_op_id: Option<u64>,
    pub next_op_id: u64,
    pub import_path: String,
    pub last_error: Option<String>,
}

impl Default for MeshWorkspaceState {
    fn default() -> Self {
        Self {
            source_mesh: None,
            ops: Vec::new(),
            selected_op_id: None,
            next_op_id: 1,
            import_path: String::new(),
            last_error: None,
        }
    }
}

impl MeshWorkspaceState {
    pub fn to_snapshot(&self) -> Option<MeshWorkspaceSnapshot> {
        if self.source_mesh.is_none() && self.ops.is_empty() {
            return None;
        }
        Some(MeshWorkspaceSnapshot {
            source_mesh: self.source_mesh.as_ref().map(|m| (**m).clone()),
            ops: self.ops.clone(),
        })
    }

    pub fn apply_snapshot(&mut self, snap: Option<&MeshWorkspaceSnapshot>) {
        match snap {
            Some(s) => {
                self.source_mesh = s.source_mesh.clone().map(Arc::new);
                self.ops = s.ops.clone();
                self.next_op_id = self.ops.iter().map(|n| n.id).max().unwrap_or(0) + 1;
                self.selected_op_id = self.ops.first().map(|n| n.id);
                self.last_error = None;
            }
            None => {
                *self = Self::default();
            }
        }
    }

    pub fn load_payload(&mut self, source_name: impl Into<String>, payload: MeshPayload) {
        let name = source_name.into();
        let triangles = payload.triangle_count();
        self.source_mesh = Some(Arc::new(payload));
        self.ops.clear();
        self.next_op_id = 1;
        let id = self.alloc_id();
        self.ops.push(MeshOpNode {
            id,
            name: format!("Import: {name}"),
            enabled: true,
            kind: MeshOpKind::Import {
                source_name: name,
                triangles,
            },
        });
        self.selected_op_id = Some(id);
        self.last_error = None;
    }

    pub fn add_op(&mut self, kind: MeshOpKind) -> u64 {
        let id = self.alloc_id();
        let label = format!("{}#{id}", kind.short_name());
        self.ops.push(MeshOpNode {
            id,
            name: label,
            enabled: true,
            kind,
        });
        self.selected_op_id = Some(id);
        id
    }

    pub fn remove_op(&mut self, id: u64) {
        self.ops.retain(|op| op.id != id);
        if self.selected_op_id == Some(id) {
            self.selected_op_id = self.ops.last().map(|op| op.id);
        }
    }

    pub fn evaluate(&self) -> Option<MeshData> {
        let base = self.source_mesh.as_ref()?;
        let mut current = (**base).clone();
        for op in &self.ops {
            if !op.enabled {
                continue;
            }
            apply_op(&mut current, &op.kind);
        }
        Some(payload_to_mesh_data(&current))
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_op_id;
        self.next_op_id += 1;
        id
    }
}

pub fn import_mesh_file(path: &Path) -> Result<MeshPayload, String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    import_mesh_bytes(&ext, &bytes)
}

pub fn import_mesh_bytes(ext: &str, bytes: &[u8]) -> Result<MeshPayload, String> {
    match ext {
        "stl" => parse_stl(bytes),
        "obj" => parse_obj(bytes),
        other => Err(format!(
            "unsupported mesh extension '.{other}' (use .stl or .obj)"
        )),
    }
}

fn parse_stl(bytes: &[u8]) -> Result<MeshPayload, String> {
    if bytes.starts_with(b"solid") {
        if let Ok(text) = std::str::from_utf8(bytes) {
            if text.contains("facet normal") && text.contains("endsolid") {
                return parse_stl_ascii(text);
            }
        }
    }
    parse_stl_binary(bytes)
}

fn parse_stl_ascii(text: &str) -> Result<MeshPayload, String> {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut current_normal = [0.0_f32, 0.0, 1.0];
    let mut tri_verts: Vec<[f32; 3]> = Vec::with_capacity(3);

    for (line_no, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix("facet normal") {
            let nums = parse_f32_triple(rest, line_no + 1)?;
            current_normal = nums;
            tri_verts.clear();
        } else if let Some(rest) = line.strip_prefix("vertex") {
            let v = parse_f32_triple(rest, line_no + 1)?;
            tri_verts.push(v);
        } else if line.starts_with("endfacet") {
            if tri_verts.len() != 3 {
                return Err(format!(
                    "line {}: facet does not have 3 vertices",
                    line_no + 1
                ));
            }
            if indices.len() / 3 >= MAX_TRIANGLES {
                return Err(format!("mesh exceeds MAX_TRIANGLES ({MAX_TRIANGLES})"));
            }
            let n = normalize_or_compute(current_normal, tri_verts[0], tri_verts[1], tri_verts[2]);
            let base = positions.len() as u32;
            positions.extend_from_slice(&tri_verts);
            normals.extend_from_slice(&[n, n, n]);
            indices.extend_from_slice(&[base, base + 1, base + 2]);
            tri_verts.clear();
        }
    }

    if indices.is_empty() {
        return Err("ASCII STL contains no triangles".to_string());
    }
    Ok(MeshPayload {
        positions,
        normals,
        indices,
    })
}

fn parse_stl_binary(bytes: &[u8]) -> Result<MeshPayload, String> {
    if bytes.len() < 84 {
        return Err("binary STL shorter than 84-byte header".to_string());
    }
    let tri_count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    if tri_count == 0 {
        return Err("binary STL contains 0 triangles".to_string());
    }
    if tri_count > MAX_TRIANGLES {
        return Err(format!(
            "binary STL has {tri_count} triangles (max {MAX_TRIANGLES})"
        ));
    }
    let expected = 84 + tri_count * 50;
    if bytes.len() < expected {
        return Err(format!(
            "binary STL truncated: expected {expected} bytes, got {}",
            bytes.len()
        ));
    }

    let mut positions = Vec::with_capacity(tri_count * 3);
    let mut normals = Vec::with_capacity(tri_count * 3);
    let mut indices = Vec::with_capacity(tri_count * 3);

    for i in 0..tri_count {
        let off = 84 + i * 50;
        let read_vec = |start: usize| -> [f32; 3] {
            [
                f32::from_le_bytes(bytes[start..start + 4].try_into().unwrap_or([0; 4])),
                f32::from_le_bytes(bytes[start + 4..start + 8].try_into().unwrap_or([0; 4])),
                f32::from_le_bytes(bytes[start + 8..start + 12].try_into().unwrap_or([0; 4])),
            ]
        };
        let n_raw = read_vec(off);
        let v0 = read_vec(off + 12);
        let v1 = read_vec(off + 24);
        let v2 = read_vec(off + 36);
        let n = normalize_or_compute(n_raw, v0, v1, v2);
        let base = positions.len() as u32;
        positions.extend_from_slice(&[v0, v1, v2]);
        normals.extend_from_slice(&[n, n, n]);
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    Ok(MeshPayload {
        positions,
        normals,
        indices,
    })
}

fn parse_obj(bytes: &[u8]) -> Result<MeshPayload, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("OBJ is not valid UTF-8: {e}"))?;
    let mut raw_verts: Vec<[f32; 3]> = Vec::new();
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();

    for (line_no, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("v ") {
            raw_verts.push(parse_f32_triple(rest, line_no + 1)?);
        } else if let Some(rest) = line.strip_prefix("f ") {
            let mut face_idx = Vec::new();
            for tok in rest.split_whitespace() {
                let v_str = tok.split('/').next().unwrap_or("");
                let idx_1: isize = v_str
                    .parse()
                    .map_err(|_| format!("line {}: invalid OBJ face index '{tok}'", line_no + 1))?;
                let resolved = if idx_1 > 0 {
                    (idx_1 - 1) as usize
                } else if idx_1 < 0 {
                    let abs = (-idx_1) as usize;
                    raw_verts.len().checked_sub(abs).ok_or_else(|| {
                        format!("line {}: negative OBJ index out of range", line_no + 1)
                    })?
                } else {
                    return Err(format!("line {}: OBJ index 0 is invalid", line_no + 1));
                };
                if resolved >= raw_verts.len() {
                    return Err(format!(
                        "line {}: OBJ vertex index out of range",
                        line_no + 1
                    ));
                }
                face_idx.push(resolved);
            }
            if face_idx.len() < 3 {
                continue;
            }
            for fan in 1..(face_idx.len() - 1) {
                if indices.len() / 3 >= MAX_TRIANGLES {
                    return Err(format!("OBJ exceeds MAX_TRIANGLES ({MAX_TRIANGLES})"));
                }
                let v0 = raw_verts[face_idx[0]];
                let v1 = raw_verts[face_idx[fan]];
                let v2 = raw_verts[face_idx[fan + 1]];
                let n = normalize_or_compute([0.0, 0.0, 0.0], v0, v1, v2);
                let base = positions.len() as u32;
                positions.extend_from_slice(&[v0, v1, v2]);
                normals.extend_from_slice(&[n, n, n]);
                indices.extend_from_slice(&[base, base + 1, base + 2]);
            }
        }
    }

    if indices.is_empty() {
        return Err("OBJ contains no valid faces".to_string());
    }
    Ok(MeshPayload {
        positions,
        normals,
        indices,
    })
}

fn parse_f32_triple(rest: &str, line_no: usize) -> Result<[f32; 3], String> {
    let mut it = rest.split_whitespace();
    let parse_one = |s: Option<&str>| -> Result<f32, String> {
        let raw = s.ok_or_else(|| format!("line {line_no}: expected 3 coordinates"))?;
        raw.parse::<f32>()
            .map_err(|_| format!("line {line_no}: invalid float '{raw}'"))
    };
    Ok([
        parse_one(it.next())?,
        parse_one(it.next())?,
        parse_one(it.next())?,
    ])
}

fn normalize_or_compute(hint: [f32; 3], v0: [f32; 3], v1: [f32; 3], v2: [f32; 3]) -> [f32; 3] {
    let h = Vec3::from_array(hint);
    if h.length_squared() > 1e-12 {
        return h.normalize().to_array();
    }
    let e1 = Vec3::from_array(v1) - Vec3::from_array(v0);
    let e2 = Vec3::from_array(v2) - Vec3::from_array(v0);
    let c = e1.cross(e2);
    if c.length_squared() > 1e-12 {
        c.normalize().to_array()
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn apply_op(mesh: &mut MeshPayload, op: &MeshOpKind) {
    match op {
        MeshOpKind::Import { .. } => {}
        MeshOpKind::Transform {
            translate,
            rotate_deg,
            scale,
        } => {
            let s = (*scale as f32).max(1e-4);
            let rot = Mat4::from_euler(
                EulerRot::XYZ,
                (rotate_deg[0] as f32).to_radians(),
                (rotate_deg[1] as f32).to_radians(),
                (rotate_deg[2] as f32).to_radians(),
            );
            let mat = Mat4::from_translation(Vec3::new(
                translate[0] as f32,
                translate[1] as f32,
                translate[2] as f32,
            )) * rot
                * Mat4::from_scale(Vec3::splat(s));
            transform_in_place(mesh, mat);
        }
        MeshOpKind::Mirror {
            plane,
            keep_original,
        } => {
            let (n, offset) = plane.plane_normal_and_offset();
            let mut mirrored = mesh.clone();
            for p in &mut mirrored.positions {
                let v = Vec3::from_array(*p);
                let dist = v.dot(n) - offset;
                *p = (v - 2.0 * dist * n).to_array();
            }
            for norm in &mut mirrored.normals {
                let nv = Vec3::from_array(*norm);
                *norm = (nv - 2.0 * nv.dot(n) * n).to_array();
            }
            for tri in mirrored.indices.as_chunks_mut::<3>().0 {
                tri.swap(1, 2);
            }
            if *keep_original {
                append_mesh(mesh, &mirrored);
            } else {
                *mesh = mirrored;
            }
        }
        MeshOpKind::PatternLinear {
            direction,
            count,
            spacing,
        } => {
            let copies = (*count).clamp(1, 64);
            let dir = Vec3::new(
                direction[0] as f32,
                direction[1] as f32,
                direction[2] as f32,
            );
            let step = if dir.length_squared() > 1e-12 {
                dir.normalize() * (*spacing as f32)
            } else {
                Vec3::X * (*spacing as f32)
            };
            let base = mesh.clone();
            for i in 1..copies {
                let mut copy = base.clone();
                transform_in_place(&mut copy, Mat4::from_translation(step * (i as f32)));
                append_mesh(mesh, &copy);
            }
        }
        MeshOpKind::PatternCircular {
            axis,
            count,
            angle_deg,
        } => {
            let copies = (*count).clamp(1, 64);
            let ax = Vec3::new(axis[0] as f32, axis[1] as f32, axis[2] as f32);
            let unit_ax = if ax.length_squared() > 1e-12 {
                ax.normalize()
            } else {
                Vec3::Z
            };
            let base = mesh.clone();
            let step_rad = (*angle_deg as f32).to_radians() / (copies as f32);
            for i in 1..copies {
                let mut copy = base.clone();
                transform_in_place(
                    &mut copy,
                    Mat4::from_axis_angle(unit_ax, step_rad * (i as f32)),
                );
                append_mesh(mesh, &copy);
            }
        }
        MeshOpKind::Clean {
            weld_tol,
            flip_normals,
        } => {
            weld_vertices(mesh, (*weld_tol as f32).max(1e-6));
            if *flip_normals {
                for n in &mut mesh.normals {
                    *n = [-n[0], -n[1], -n[2]];
                }
                for tri in mesh.indices.as_chunks_mut::<3>().0 {
                    tri.swap(1, 2);
                }
            }
        }
    }
}

fn transform_in_place(mesh: &mut MeshPayload, mat: Mat4) {
    let normal_mat = mat.inverse().transpose();
    for p in &mut mesh.positions {
        *p = mat.transform_point3(Vec3::from_array(*p)).to_array();
    }
    for n in &mut mesh.normals {
        let nv = normal_mat.transform_vector3(Vec3::from_array(*n));
        *n = if nv.length_squared() > 1e-12 {
            nv.normalize().to_array()
        } else {
            [0.0, 0.0, 1.0]
        };
    }
}

fn append_mesh(dst: &mut MeshPayload, src: &MeshPayload) {
    let base = dst.positions.len() as u32;
    dst.positions.extend_from_slice(&src.positions);
    dst.normals.extend_from_slice(&src.normals);
    dst.indices.extend(src.indices.iter().map(|i| i + base));
}

fn weld_vertices(mesh: &mut MeshPayload, tol: f32) {
    let inv = 1.0 / tol;
    let mut map: HashMap<(i64, i64, i64), u32> = HashMap::new();
    let mut new_pos = Vec::new();
    let mut new_norm = Vec::new();
    let mut remap = Vec::with_capacity(mesh.positions.len());

    for (i, p) in mesh.positions.iter().enumerate() {
        let key = (
            (p[0] * inv).round() as i64,
            (p[1] * inv).round() as i64,
            (p[2] * inv).round() as i64,
        );
        let idx = *map.entry(key).or_insert_with(|| {
            let next = new_pos.len() as u32;
            new_pos.push(*p);
            new_norm.push(mesh.normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]));
            next
        });
        remap.push(idx);
    }

    mesh.positions = new_pos;
    mesh.normals = new_norm;
    for idx in &mut mesh.indices {
        *idx = remap[*idx as usize];
    }
}

fn payload_to_mesh_data(payload: &MeshPayload) -> MeshData {
    let mut edge_lines = Vec::new();
    // Emit triangle wireframe edges up to a reasonable cap to keep viewport fast.
    let max_wire_tris = 4_000;
    for tri in payload
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .take(max_wire_tris)
    {
        let a = payload.positions[tri[0] as usize];
        let b = payload.positions[tri[1] as usize];
        let c = payload.positions[tri[2] as usize];
        edge_lines.extend_from_slice(&[a, b, b, c, c, a]);
    }
    MeshData {
        positions: payload.positions.clone(),
        normals: payload.normals.clone(),
        indices: payload.indices.clone(),
        edge_lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_stl_ascii_and_binary() {
        let ascii = b"solid tri\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid tri\n";
        let m1 = import_mesh_bytes("stl", ascii).expect("ASCII STL should parse");
        assert_eq!(m1.triangle_count(), 1);

        let mut bin = vec![0u8; 84 + 50];
        bin[80..84].copy_from_slice(&1u32.to_le_bytes());
        bin[84 + 12..84 + 16].copy_from_slice(&0.0f32.to_le_bytes());
        bin[84 + 24..84 + 28].copy_from_slice(&1.0f32.to_le_bytes());
        bin[84 + 40..84 + 44].copy_from_slice(&1.0f32.to_le_bytes());
        let m2 = import_mesh_bytes("stl", &bin).expect("Binary STL should parse");
        assert_eq!(m2.triangle_count(), 1);
    }

    #[test]
    fn import_obj_quad_triangulates() {
        let obj = b"v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";
        let m = import_mesh_bytes("obj", obj).expect("OBJ quad should triangulate");
        assert_eq!(m.triangle_count(), 2);
    }

    #[test]
    fn mirror_and_patterns_evaluate_tree() {
        let mut ws = MeshWorkspaceState::default();
        ws.load_payload("box", MeshPayload::sample_box(10.0, 10.0, 10.0));
        ws.add_op(MeshOpKind::Mirror {
            plane: MeshDatumPlane::YZ,
            keep_original: true,
        });
        ws.add_op(MeshOpKind::PatternLinear {
            direction: [1.0, 0.0, 0.0],
            count: 3,
            spacing: 20.0,
        });
        let data = ws.evaluate().expect("mesh tree should evaluate");
        // Base box = 12 tris; mirror(keep) = 24 tris; linear(3) = 72 tris.
        assert_eq!(data.indices.len() / 3, 72);
    }
}
