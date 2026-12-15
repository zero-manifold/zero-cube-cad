//! Interactive 3D ViewCube widget.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

use crate::camera::OrbitCamera;
use crate::commands::AppCommand;

/// Interactive 3D ViewCube drawn from the active [`OrbitCamera`] orientation.
pub fn draw_viewcube(ui: &mut egui::Ui, rect: Rect, camera: &OrbitCamera) -> Option<AppCommand> {
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let scale = rect.width().min(rect.height()) * 0.27;

    let eye = camera.eye();
    let forward = (camera.target - eye).normalize_or_zero();
    let right = forward.cross(glam::Vec3::Z).normalize_or_zero();
    let up = right.cross(forward).normalize_or_zero();

    let project = |v: glam::Vec3| -> (Pos2, f32) {
        let sx = v.dot(right) * scale;
        let sy = -v.dot(up) * scale;
        let depth = v.dot(forward);
        (Pos2::new(center.x + sx, center.y + sy), depth)
    };

    let faces: [([glam::Vec3; 4], glam::Vec3, &str, AppCommand); 6] = [
        (
            [
                glam::Vec3::new(-1.0, -1.0, 1.0),
                glam::Vec3::new(1.0, -1.0, 1.0),
                glam::Vec3::new(1.0, 1.0, 1.0),
                glam::Vec3::new(-1.0, 1.0, 1.0),
            ],
            glam::Vec3::Z,
            "TOP",
            AppCommand::ViewTop,
        ),
        (
            [
                glam::Vec3::new(-1.0, 1.0, -1.0),
                glam::Vec3::new(1.0, 1.0, -1.0),
                glam::Vec3::new(1.0, -1.0, -1.0),
                glam::Vec3::new(-1.0, -1.0, -1.0),
            ],
            -glam::Vec3::Z,
            "BOT",
            AppCommand::ViewIso,
        ),
        (
            [
                glam::Vec3::new(-1.0, -1.0, -1.0),
                glam::Vec3::new(1.0, -1.0, -1.0),
                glam::Vec3::new(1.0, -1.0, 1.0),
                glam::Vec3::new(-1.0, -1.0, 1.0),
            ],
            -glam::Vec3::Y,
            "FRT",
            AppCommand::ViewFront,
        ),
        (
            [
                glam::Vec3::new(1.0, 1.0, -1.0),
                glam::Vec3::new(-1.0, 1.0, -1.0),
                glam::Vec3::new(-1.0, 1.0, 1.0),
                glam::Vec3::new(1.0, 1.0, 1.0),
            ],
            glam::Vec3::Y,
            "BCK",
            AppCommand::ViewBack,
        ),
        (
            [
                glam::Vec3::new(1.0, -1.0, -1.0),
                glam::Vec3::new(1.0, 1.0, -1.0),
                glam::Vec3::new(1.0, 1.0, 1.0),
                glam::Vec3::new(1.0, -1.0, 1.0),
            ],
            glam::Vec3::X,
            "RGT",
            AppCommand::ViewRight,
        ),
        (
            [
                glam::Vec3::new(-1.0, 1.0, -1.0),
                glam::Vec3::new(-1.0, -1.0, -1.0),
                glam::Vec3::new(-1.0, -1.0, 1.0),
                glam::Vec3::new(-1.0, 1.0, 1.0),
            ],
            -glam::Vec3::X,
            "LFT",
            AppCommand::ViewLeft,
        ),
    ];

    let pointer = ui.ctx().pointer_hover_pos();
    let clicked = ui.ctx().input(|i| i.pointer.primary_clicked());
    let mut result = None;

    let mut visible: Vec<(f32, [Pos2; 4], &str, AppCommand)> = faces
        .into_iter()
        .filter(|(_, n, _, _)| n.dot(forward) < -0.05)
        .map(|(pts, n, lbl, cmd)| {
            let projected = [
                project(pts[0]).0,
                project(pts[1]).0,
                project(pts[2]).0,
                project(pts[3]).0,
            ];
            (n.dot(forward), projected, lbl, cmd)
        })
        .collect();

    visible.sort_by(|a, b| b.0.total_cmp(&a.0));

    for (facing, poly, lbl, cmd) in visible {
        let face_center = Pos2::new(
            (poly[0].x + poly[1].x + poly[2].x + poly[3].x) * 0.25,
            (poly[0].y + poly[1].y + poly[2].y + poly[3].y) * 0.25,
        );
        let hovered = pointer.is_some_and(|p| p.distance(face_center) < scale * 0.85);
        let shade = (185.0 + (-facing) * 55.0).clamp(150.0, 240.0) as u8;
        let fill = if hovered {
            Color32::from_rgb(56, 189, 248)
        } else {
            Color32::from_rgb(shade, shade.saturating_add(4), shade.saturating_add(10))
        };
        painter.add(egui::Shape::convex_polygon(
            poly.to_vec(),
            fill,
            Stroke::new(1.2_f32, Color32::from_rgb(75, 85, 102)),
        ));
        painter.text(
            face_center,
            egui::Align2::CENTER_CENTER,
            lbl,
            egui::FontId::proportional(9.5),
            Color32::from_rgb(20, 26, 36),
        );
        if hovered && clicked {
            result = Some(cmd);
        }
    }

    result
}
