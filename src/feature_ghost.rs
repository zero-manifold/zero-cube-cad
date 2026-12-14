//! Translucent ghost preview mesh builders for `Extrude` and `Revolve` (`F46`).

use glam::Vec3;

use crate::feature_op::ExtrudeDir;
use crate::protocol::MeshData;
use crate::sketch_ui::{SketchShape, SketchState};

fn extract_closed_loop_from_sketch(sketch: &SketchState) -> Option<Vec<[f32; 2]>> {
    for shape in &sketch.shapes {
        if let SketchShape::Circle { center, radius, .. } = shape {
            if *radius > 0.05 {
                let n = 32;
                return Some(
                    (0..n)
                        .map(|i| {
                            let a = std::f32::consts::TAU * (i as f32 / n as f32);
                            [
                                center[0] as f32 + (*radius as f32) * a.cos(),
                                center[1] as f32 + (*radius as f32) * a.sin(),
                            ]
                        })
                        .collect(),
                );
            }
        }
    }

    let segs: Vec<([f32; 2], [f32; 2])> = sketch
        .shapes
        .iter()
        .filter_map(|s| match s {
            SketchShape::Line { a, b, .. } => {
                let pa = [a[0] as f32, a[1] as f32];
                let pb = [b[0] as f32, b[1] as f32];
                let dx = pb[0] - pa[0];
                let dy = pb[1] - pa[1];
                ((dx * dx + dy * dy).sqrt() > 1e-4).then_some((pa, pb))
            }
            _ => None,
        })
        .collect();

    if segs.len() < 3 {
        return None;
    }

    let tol_sq = 0.1_f32 * 0.1_f32;
    let dist_sq = |p: [f32; 2], q: [f32; 2]| -> f32 {
        let dx = p[0] - q[0];
        let dy = p[1] - q[1];
        dx * dx + dy * dy
    };

    let mut used = vec![false; segs.len()];
    for start_idx in 0..segs.len() {
        if used[start_idx] {
            continue;
        }
        used[start_idx] = true;
        let start_pt = segs[start_idx].0;
        let mut cur_end = segs[start_idx].1;
        let mut pts = vec![start_pt];

        loop {
            if pts.len() >= 3 && dist_sq(cur_end, start_pt) <= tol_sq {
                let area2: f32 = (0..pts.len())
                    .map(|i| {
                        let p = pts[i];
                        let q = pts[(i + 1) % pts.len()];
                        p[0] * q[1] - q[0] * p[1]
                    })
                    .sum();
                if area2.abs() > 1e-3 {
                    if area2 < 0.0 {
                        pts.reverse();
                    }
                    return Some(pts);
                }
                break;
            }
            let mut next_found = None;
            for (i, &(a, b)) in segs.iter().enumerate() {
                if used[i] {
                    continue;
                }
                if dist_sq(cur_end, a) <= tol_sq {
                    next_found = Some((i, b));
                    break;
                }
                if dist_sq(cur_end, b) <= tol_sq {
                    next_found = Some((i, a));
                    break;
                }
            }
            let Some((ni, next_end)) = next_found else {
                break;
            };
            used[ni] = true;
            pts.push(cur_end);
            cur_end = next_end;
        }
    }
    None
}

pub(crate) fn extract_profile_2d(sketch: &SketchState) -> Vec<[f32; 2]> {
    extract_closed_loop_from_sketch(sketch)
        .unwrap_or_else(|| vec![[-10.0, -7.5], [10.0, -7.5], [10.0, 7.5], [-10.0, 7.5]])
}

pub(crate) fn extract_revolve_profile_2d(sketch: &SketchState) -> Vec<[f32; 2]> {
    if let Some(mut pts) = extract_closed_loop_from_sketch(sketch) {
        let min_x = pts.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
        if min_x <= 0.5 {
            let shift = -min_x + 2.0;
            for p in &mut pts {
                p[0] += shift;
            }
        }
        return pts;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_closed_line_loop_and_circle_from_sketch() {
        let mut sketch = SketchState::default();
        sketch.shapes.clear();
        sketch.shapes.push(SketchShape::Line {
            a: [0.0, 0.0],
            b: [30.0, 0.0],
            glyphs: Vec::new(),
            has_dim: false,
        });
        sketch.shapes.push(SketchShape::Line {
            a: [30.0, 0.0],
            b: [30.0, 20.0],
            glyphs: Vec::new(),
            has_dim: false,
        });
        sketch.shapes.push(SketchShape::Line {
            a: [30.0, 20.0],
            b: [0.0, 20.0],
            glyphs: Vec::new(),
            has_dim: false,
        });
        sketch.shapes.push(SketchShape::Line {
            a: [0.0, 20.0],
            b: [0.0, 0.0],
            glyphs: Vec::new(),
            has_dim: false,
        });
        let loop_pts = extract_profile_2d(&sketch);
        assert_eq!(loop_pts.len(), 4);
        assert_eq!(loop_pts[0], [0.0, 0.0]);

        let rev_pts = extract_revolve_profile_2d(&sketch);
        assert!(rev_pts.iter().all(|p| p[0] > 0.5));

        sketch.shapes.clear();
        sketch.shapes.push(SketchShape::Circle {
            center: [5.0, -3.0],
            radius: 12.0,
            has_dim: false,
        });
        let circle_pts = extract_profile_2d(&sketch);
        assert_eq!(circle_pts.len(), 32);
    }
}
