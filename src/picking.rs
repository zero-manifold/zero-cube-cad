//! 3D edge and face picking (`TopoTag` / mesh raycasting) (`Ciclo 3 #1`).

use eframe::egui::{Pos2, Rect};
use glam::{Vec3, Vec4};

use crate::camera::OrbitCamera;
use crate::protocol::MeshData;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PickedEntity {
    Edge { index: usize, distance_px: f32 },
    Face { index: usize, t_ray: f32 },
}

/// Picks the nearest 3D edge (within `12 px` in screen space) or triangle face via raycast.
pub fn pick_mesh_entity(
    camera: &OrbitCamera,
    rect: Rect,
    cursor: Pos2,
    mesh: &MeshData,
) -> Option<PickedEntity> {
    // 1. Edge picking in screen space (prioritized for Chamfer / Fillet selection).
    let mut best_edge: Option<(usize, f32)> = None;
    for (edge_idx, seg) in mesh.edge_lines.as_chunks::<2>().0.iter().enumerate() {
        let a = Vec3::from_array(seg[0]);
        let b = Vec3::from_array(seg[1]);
        if let (Some(pa), Some(pb)) = (camera.project_world(a, rect), camera.project_world(b, rect))
        {
            let d = point_to_segment_dist_px(cursor, pa, pb);
            if d <= 12.0 && best_edge.is_none_or(|(_, bd)| d < bd) {
                best_edge = Some((edge_idx, d));
            }
        }
    }
    if let Some((index, distance_px)) = best_edge {
        return Some(PickedEntity::Edge { index, distance_px });
    }

    // 2. Fallback: Möller–Trumbore ray-triangle picking for faces.
    let (ray_origin, ray_dir) = screen_ray(camera, rect, cursor)?;
    let mut best_face: Option<(usize, f32)> = None;
    for (tri_idx, tri) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
        let v0 = Vec3::from_array(mesh.positions[tri[0] as usize]);
        let v1 = Vec3::from_array(mesh.positions[tri[1] as usize]);
        let v2 = Vec3::from_array(mesh.positions[tri[2] as usize]);
        if let Some(t) = ray_triangle_intersect(ray_origin, ray_dir, v0, v1, v2) {
            if best_face.is_none_or(|(_, bt)| t < bt) {
                best_face = Some((tri_idx / 2, t));
            }
        }
    }
    best_face.map(|(index, t_ray)| PickedEntity::Face { index, t_ray })
}

fn screen_ray(camera: &OrbitCamera, rect: Rect, cursor: Pos2) -> Option<(Vec3, Vec3)> {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let nx = ((cursor.x - rect.left()) / w) * 2.0 - 1.0;
    let ny = 1.0 - ((cursor.y - rect.top()) / h) * 2.0;
    let inv_vp = camera.view_proj(w / h).inverse();
    let near_h = inv_vp * Vec4::new(nx, ny, 0.0, 1.0);
    let far_h = inv_vp * Vec4::new(nx, ny, 1.0, 1.0);
    if near_h.w.abs() < 1e-6 || far_h.w.abs() < 1e-6 {
        return None;
    }
    let near = near_h.truncate() / near_h.w;
    let far = far_h.truncate() / far_h.w;
    let dir = (far - near).normalize_or_zero();
    (dir.length_squared() > 1e-6).then_some((near, dir))
}

fn point_to_segment_dist_px(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    if len_sq <= 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    let proj = a + ab * t;
    p.distance(proj)
}

fn ray_triangle_intersect(orig: Vec3, dir: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    let e1 = v1 - v0;
    let e2 = v2 - v0;
    let h = dir.cross(e2);
    let a = e1.dot(h);
    if a.abs() < 1e-6 {
        return None;
    }
    let f = 1.0 / a;
    let s = orig - v0;
    let u = f * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = f * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * e2.dot(q);
    (t > 1e-4).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_center_face_or_edge_on_box_mesh() {
        let cam = OrbitCamera::iso();
        let rect = Rect::from_min_size(Pos2::ZERO, eframe::egui::vec2(800.0, 600.0));
        let mesh = MeshData {
            positions: vec![
                [-10.0, -10.0, 0.0],
                [10.0, -10.0, 0.0],
                [10.0, 10.0, 0.0],
                [-10.0, 10.0, 0.0],
            ],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            indices: vec![0, 1, 2, 0, 2, 3],
            edge_lines: vec![[-10.0, -10.0, 0.0], [10.0, -10.0, 0.0]],
        };
        let hit = pick_mesh_entity(&cam, rect, rect.center(), &mesh);
        assert!(hit.is_some());
    }
}
