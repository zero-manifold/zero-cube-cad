//! Procedural vector isometric tool icons and interactive 3D ViewCube (`F20`).

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

use crate::camera::OrbitCamera;
use crate::commands::AppCommand;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolIconKind {
    Sketch2D,
    Extrude,
    Revolve,
    Fillet,
    Plane,
    SliceAm,
}

/// Draws a crisp two-tone isometric vector CAD icon inside `rect`.
pub fn draw_tool_icon(painter: &egui::Painter, rect: Rect, kind: ToolIconKind, accent: Color32) {
    let base = Color32::from_rgb(205, 214, 226);
    let dim = Color32::from_rgb(130, 145, 165);
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.36;

    match kind {
        ToolIconKind::Sketch2D => {
            let box_rect =
                Rect::from_center_size(c + Vec2::new(-r * 0.15, r * 0.15), Vec2::splat(r * 1.3));
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(1),
                Stroke::new(1.4_f32, dim),
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    c + Vec2::new(-r * 0.2, r * 0.2),
                    c + Vec2::new(r * 0.85, -r * 0.85),
                ],
                Stroke::new(2.0_f32, accent),
            );
            painter.circle_filled(c + Vec2::new(-r * 0.2, r * 0.2), 2.2_f32, accent);
        }
        ToolIconKind::Extrude => {
            let dx = r * 0.85;
            let dy = r * 0.36;
            let h = r * 0.52;
            let top = [
                c + Vec2::new(0.0, -h - dy),
                c + Vec2::new(dx, -h),
                c + Vec2::new(0.0, -h + dy),
                c + Vec2::new(-dx, -h),
            ];
            let bot = [
                c + Vec2::new(-dx, h * 0.3),
                c + Vec2::new(0.0, h * 0.3 + dy),
                c + Vec2::new(dx, h * 0.3),
            ];
            painter.add(egui::Shape::convex_polygon(
                top.to_vec(),
                accent.gamma_multiply(0.45),
                Stroke::new(1.4_f32, accent),
            ));
            painter.line_segment([top[3], bot[0]], Stroke::new(1.4_f32, base));
            painter.line_segment([top[2], bot[1]], Stroke::new(1.4_f32, base));
            painter.line_segment([top[1], bot[2]], Stroke::new(1.4_f32, base));
            painter.line_segment([bot[0], bot[1]], Stroke::new(1.4_f32, dim));
            painter.line_segment([bot[1], bot[2]], Stroke::new(1.4_f32, dim));
        }
        ToolIconKind::Revolve => {
            painter.circle_stroke(
                c + Vec2::new(0.0, r * 0.1),
                r * 0.72,
                Stroke::new(1.6_f32, accent),
            );
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.95), c + Vec2::new(0.0, r * 0.95)],
                Stroke::new(1.4_f32, Color32::from_rgb(245, 158, 11)),
            );
        }
        ToolIconKind::Fillet => {
            let p0 = c + Vec2::new(-r * 0.75, r * 0.75);
            let p1 = c + Vec2::new(-r * 0.75, -r * 0.2);
            let p2 = c + Vec2::new(-r * 0.2, -r * 0.75);
            let p3 = c + Vec2::new(r * 0.75, -r * 0.75);
            let p4 = c + Vec2::new(r * 0.75, r * 0.75);
            painter.line_segment([p0, p1], Stroke::new(1.5_f32, base));
            painter.line_segment([p1, p2], Stroke::new(2.4_f32, accent));
            painter.line_segment([p2, p3], Stroke::new(1.5_f32, base));
            painter.line_segment([p3, p4], Stroke::new(1.5_f32, dim));
            painter.line_segment([p4, p0], Stroke::new(1.5_f32, dim));
        }
        ToolIconKind::Plane => {
            let pts = vec![
                c + Vec2::new(-r * 0.85, r * 0.45),
                c + Vec2::new(-r * 0.2, -r * 0.75),
                c + Vec2::new(r * 0.85, -r * 0.45),
                c + Vec2::new(r * 0.2, r * 0.75),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts,
                Color32::from_rgba_unmultiplied(245, 158, 11, 55),
                Stroke::new(1.5_f32, Color32::from_rgb(245, 158, 11)),
            ));
        }
        ToolIconKind::SliceAm => {
            for offset in [-r * 0.5, 0.0, r * 0.5] {
                let col = if offset < 0.0 {
                    Color32::from_rgb(52, 211, 153)
                } else {
                    accent
                };
                painter.line_segment(
                    [
                        c + Vec2::new(-r * 0.85, offset),
                        c + Vec2::new(r * 0.85, offset),
                    ],
                    Stroke::new(2.0_f32, col),
                );
            }
        }
    }
}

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
