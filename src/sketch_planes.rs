//! 3D reference plane picker and screen-to-plane projection.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

use crate::camera::OrbitCamera;
use crate::sketch_ui::SketchPlane;
use crate::theme::ThemeTokens;

pub fn draw_reference_planes_3d(
    ctx: &egui::Context,
    rect: Rect,
    camera: &OrbitCamera,
    awaiting_plane: bool,
    active_plane: SketchPlane,
    tokens: ThemeTokens,
) -> Option<SketchPlane> {
    let mut picked = None;
    let painter = ctx
        .layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("ref_planes_3d"),
        ))
        .with_clip_rect(rect);
    let s = 18.0_f32;
    let specs = [
        (
            SketchPlane::Xy,
            "Planta (XY)",
            [
                glam::Vec3::new(-s, -s, 0.0),
                glam::Vec3::new(s, -s, 0.0),
                glam::Vec3::new(s, s, 0.0),
                glam::Vec3::new(-s, s, 0.0),
            ],
            Color32::from_rgb(56, 189, 248),
        ),
        (
            SketchPlane::Xz,
            "Alzado (XZ)",
            [
                glam::Vec3::new(-s, 0.0, -s),
                glam::Vec3::new(s, 0.0, -s),
                glam::Vec3::new(s, 0.0, s),
                glam::Vec3::new(-s, 0.0, s),
            ],
            Color32::from_rgb(251, 146, 60),
        ),
        (
            SketchPlane::Yz,
            "Vista lateral (YZ)",
            [
                glam::Vec3::new(0.0, -s, -s),
                glam::Vec3::new(0.0, s, -s),
                glam::Vec3::new(0.0, s, s),
                glam::Vec3::new(0.0, -s, s),
            ],
            Color32::from_rgb(129, 140, 248),
        ),
    ];

    let pointer = ctx.pointer_hover_pos();
    let clicked = ctx.input(|i| i.pointer.primary_clicked());

    for (pl, name, corners, col) in specs {
        let proj: Vec<Pos2> = corners
            .iter()
            .filter_map(|&c| camera.project_world(c, rect))
            .collect();
        if proj.len() != 4 {
            continue;
        }
        let label_pos = proj[3];
        let hovered = awaiting_plane
            && pointer.is_some_and(|p| {
                p.distance(label_pos) < 55.0
                    || point_in_quad(p, [proj[0], proj[1], proj[2], proj[3]])
            });
        let alpha_fill = if hovered {
            42
        } else if awaiting_plane {
            22
        } else if pl == active_plane {
            16
        } else {
            10
        };
        let fill = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha_fill);
        let stroke_w = if hovered { 2.0_f32 } else { 1.1_f32 };
        painter.add(egui::Shape::convex_polygon(
            proj.clone(),
            fill,
            Stroke::new(stroke_w, col),
        ));
        painter.text(
            label_pos + egui::vec2(6.0, -6.0),
            egui::Align2::LEFT_BOTTOM,
            name,
            egui::FontId::proportional(if awaiting_plane { 12.0 } else { 10.5 }),
            col,
        );
        if hovered && clicked && picked.is_none() {
            picked = Some(pl);
        }
    }

    if awaiting_plane {
        egui::Area::new(egui::Id::new("sketch_plane_prompt"))
            .fixed_pos(Pos2::new(rect.center().x - 220.0, rect.top() + 14.0))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(tokens.bg_panel)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .stroke(Stroke::new(1.5_f32, tokens.accent))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.strong("Elige un plano de croquis:");
                            for (lbl, pl) in [
                                ("Planta (XY)", SketchPlane::Xy),
                                ("Alzado (XZ)", SketchPlane::Xz),
                                ("Vista lateral (YZ)", SketchPlane::Yz),
                            ] {
                                if ui.button(lbl).clicked() {
                                    picked = Some(pl);
                                }
                            }
                        });
                    });
            });
    }
    picked
}

fn point_in_quad(p: Pos2, q: [Pos2; 4]) -> bool {
    let mut pos = 0;
    let mut neg = 0;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) % 4];
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cross > 0.0 {
            pos += 1;
        } else if cross < 0.0 {
            neg += 1;
        }
    }
    pos == 4 || neg == 4
}

pub(crate) fn plane_to_world(p: [f64; 2], plane: SketchPlane) -> glam::Vec3 {
    match plane {
        SketchPlane::Xy => glam::Vec3::new(p[0] as f32, p[1] as f32, 0.0),
        SketchPlane::Xz => glam::Vec3::new(p[0] as f32, 0.0, p[1] as f32),
        SketchPlane::Yz => glam::Vec3::new(0.0, p[0] as f32, p[1] as f32),
    }
}

pub(crate) fn screen_to_plane(
    camera: &OrbitCamera,
    rect: Rect,
    plane: SketchPlane,
    cursor: Pos2,
) -> Option<[f64; 2]> {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let nx = ((cursor.x - rect.left()) / w) * 2.0 - 1.0;
    let ny = 1.0 - ((cursor.y - rect.top()) / h) * 2.0;
    let inv_vp = camera.view_proj(w / h).inverse();
    let near_h = inv_vp * glam::Vec4::new(nx, ny, 0.0, 1.0);
    let far_h = inv_vp * glam::Vec4::new(nx, ny, 1.0, 1.0);
    if near_h.w.abs() < 1e-6 || far_h.w.abs() < 1e-6 {
        return None;
    }
    let near = near_h.truncate() / near_h.w;
    let far = far_h.truncate() / far_h.w;
    let dir = far - near;
    let t = match plane {
        SketchPlane::Xy => {
            if dir.z.abs() < 1e-6 {
                return None;
            }
            -near.z / dir.z
        }
        SketchPlane::Xz => {
            if dir.y.abs() < 1e-6 {
                return None;
            }
            -near.y / dir.y
        }
        SketchPlane::Yz => {
            if dir.x.abs() < 1e-6 {
                return None;
            }
            -near.x / dir.x
        }
    };
    if t < 0.0 {
        return None;
    }
    let hit = near + dir * t;
    Some(match plane {
        SketchPlane::Xy => [hit.x as f64, hit.y as f64],
        SketchPlane::Xz => [hit.x as f64, hit.z as f64],
        SketchPlane::Yz => [hit.y as f64, hit.z as f64],
    })
}
