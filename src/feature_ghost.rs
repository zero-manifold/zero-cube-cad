//! Translucent ghost preview mesh builders for `Extrude` and `Revolve` (`F46`).

use glam::Vec3;

use crate::feature_op::ExtrudeDir;
use crate::protocol::MeshData;
use crate::sketch_ui::{SketchShape, SketchState};

pub(crate) fn extract_profile_2d(sketch: &SketchState) -> Vec<[f32; 2]> {
    for shape in &sketch.shapes {
        if let SketchShape::Circle { center, radius, .. } = shape {
            let n = 24;
            return (0..n)
                .map(|i| {
                    let a = std::f32::consts::TAU * (i as f32 / n as f32);
                    [
                        center[0] as f32 + (*radius as f32) * a.cos(),
                        center[1] as f32 + (*radius as f32) * a.sin(),
                    ]
                })
                .collect();
        }
    }
    vec![[-10.0, -7.5], [10.0, -7.5], [10.0, 7.5], [-10.0, 7.5]]
}

pub(crate) fn extract_revolve_profile_2d(sketch: &SketchState) -> Vec<[f32; 2]> {
    for shape in &sketch.shapes {
        if let SketchShape::Circle { center, radius, .. } = shape {
            let n = 16;
            let cx = (center[0].abs().max(radius + 4.0)) as f32;
            let cy = center[1] as f32;
            let r = (*radius as f32).max(1.0);
            return (0..n)
                .map(|i| {
                    let a = std::f32::consts::TAU * (i as f32 / n as f32);
                    [cx + r * a.cos(), cy + r * a.sin()]
                })
                .collect();
        }
    }
    vec![[8.0, -6.0], [16.0, -6.0], [16.0, 6.0], [8.0, 6.0]]
}

pub(crate) fn build_extrude_ghost(
    profile: &[[f32; 2]],
    distance: f64,
    dir: ExtrudeDir,
) -> MeshData {
    let n = profile.len();
    if n < 3 {
        return MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            edge_lines: Vec::new(),
        };
    }

    let d = distance as f32;
    let (z0, z1) = match dir {
        ExtrudeDir::Positive => {
            if d >= 0.0 {
                (0.0, d.max(0.05))
            } else {
                (d.min(-0.05), 0.0)
            }
        }
        ExtrudeDir::Negative => {
            let abs_d = d.abs().max(0.05);
            (-abs_d, 0.0)
        }
        ExtrudeDir::Symmetric => {
            let half = (d.abs() * 0.5).max(0.05);
            (-half, half)
        }
    };

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut edge_lines = Vec::new();

    // Bottom cap
    let bot_center = positions.len() as u32;
    let cx: f32 = profile.iter().map(|p| p[0]).sum::<f32>() / n as f32;
    let cy: f32 = profile.iter().map(|p| p[1]).sum::<f32>() / n as f32;
    positions.push([cx, cy, z0]);
    normals.push([0.0, 0.0, -1.0]);
    for p in profile {
        positions.push([p[0], p[1], z0]);
        normals.push([0.0, 0.0, -1.0]);
    }
    for i in 0..n {
        let next = (i + 1) % n;
        indices.extend_from_slice(&[
            bot_center,
            bot_center + 1 + next as u32,
            bot_center + 1 + i as u32,
        ]);
    }

    // Top cap
    let top_center = positions.len() as u32;
    positions.push([cx, cy, z1]);
    normals.push([0.0, 0.0, 1.0]);
    for p in profile {
        positions.push([p[0], p[1], z1]);
        normals.push([0.0, 0.0, 1.0]);
    }
    for i in 0..n {
        let next = (i + 1) % n;
        indices.extend_from_slice(&[
            top_center,
            top_center + 1 + i as u32,
            top_center + 1 + next as u32,
        ]);
    }

    // Side walls + crisp edges
    for i in 0..n {
        let a = profile[i];
        let b = profile[(i + 1) % n];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dx * dx + dy * dy).sqrt().max(1e-5);
        let nx = dy / len;
        let ny = -dx / len;
        let base = positions.len() as u32;
        positions.extend_from_slice(&[
            [a[0], a[1], z0],
            [b[0], b[1], z0],
            [b[0], b[1], z1],
            [a[0], a[1], z1],
        ]);
        normals.extend_from_slice(&[[nx, ny, 0.0]; 4]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);

        edge_lines.extend_from_slice(&[
            [a[0], a[1], z0],
            [b[0], b[1], z0],
            [a[0], a[1], z1],
            [b[0], b[1], z1],
            [a[0], a[1], z0],
            [a[0], a[1], z1],
        ]);
    }

    MeshData {
        positions,
        normals,
        indices,
        edge_lines,
    }
}

pub(crate) fn build_revolve_ghost(profile: &[[f32; 2]], angle_deg: f64) -> MeshData {
    let n = profile.len();
    if n < 3 {
        return MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            edge_lines: Vec::new(),
        };
    }

    let angle_rad = (angle_deg.clamp(1.0, 360.0) as f32).to_radians();
    let steps = ((angle_deg / 10.0).ceil() as usize).clamp(6, 48);

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut edge_lines = Vec::new();

    for s in 0..=steps {
        let t = angle_rad * (s as f32 / steps as f32);
        let ct = t.cos();
        let st = t.sin();
        for p in profile {
            let r = p[0];
            let y = p[1];
            let pos = [r * ct, y, r * st];
            let nrm = Vec3::new(ct, 0.0, st).normalize_or_zero();
            positions.push(pos);
            normals.push([nrm.x, nrm.y, nrm.z]);
        }
    }

    for s in 0..steps {
        let row0 = (s * n) as u32;
        let row1 = ((s + 1) * n) as u32;
        for i in 0..n {
            let next = ((i + 1) % n) as u32;
            let a = row0 + i as u32;
            let b = row0 + next;
            let c = row1 + next;
            let d = row1 + i as u32;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
            edge_lines.extend_from_slice(&[positions[a as usize], positions[d as usize]]);
            if s == 0 || s + 1 == steps {
                edge_lines.extend_from_slice(&[positions[a as usize], positions[b as usize]]);
            }
        }
    }

    MeshData {
        positions,
        normals,
        indices,
        edge_lines,
    }
}
