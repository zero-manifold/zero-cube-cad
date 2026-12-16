//! Extended procedural vector isometric tool icons for primitives, construct, inspect, export, and CAM/AM.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

use crate::icons::{draw_iso_prism, ToolIconKind};

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_extra_icon(
    painter: &egui::Painter,
    rect: Rect,
    kind: ToolIconKind,
    base: Color32,
    dim: Color32,
    accent: Color32,
    outline: Color32,
    sw: f32,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.36;
    let s = Stroke::new(sw, outline);

    match kind {
        ToolIconKind::BoxPrim => {
            draw_iso_prism(
                painter,
                c,
                [r * 0.85, r * 0.45, r * 0.65],
                [base, dim, accent.gamma_multiply(0.85)],
                s,
            );
        }
        ToolIconKind::CylinderPrim => {
            let body = Rect::from_min_max(
                c + Vec2::new(-r * 0.65, -r * 0.45),
                c + Vec2::new(r * 0.65, r * 0.65),
            );
            painter.rect_filled(body, CornerRadius::same(2), dim);
            painter.rect_stroke(body, CornerRadius::same(2), s, egui::StrokeKind::Inside);
            painter.circle_filled(c + Vec2::new(0.0, -r * 0.45), r * 0.65 * 0.68, base);
            painter.circle_stroke(c + Vec2::new(0.0, -r * 0.45), r * 0.65 * 0.68, s);
            painter.circle_filled(
                c + Vec2::new(0.0, r * 0.62),
                r * 0.48,
                accent.gamma_multiply(0.45),
            );
        }
        ToolIconKind::SpherePrim => {
            painter.circle_filled(c, r * 0.85, dim);
            painter.circle_filled(c + Vec2::new(-r * 0.16, -r * 0.18), r * 0.56, base);
            painter.circle_filled(
                c + Vec2::new(-r * 0.28, -r * 0.30),
                r * 0.22,
                accent.gamma_multiply(0.9),
            );
            painter.circle_stroke(c, r * 0.85, s);
        }
        ToolIconKind::ConePrim => {
            let apex = c + Vec2::new(0.0, -r * 0.88);
            let bl = c + Vec2::new(-r * 0.78, r * 0.62);
            let br = c + Vec2::new(r * 0.78, r * 0.62);
            let bm = c + Vec2::new(0.0, r * 0.82);
            painter.add(egui::Shape::convex_polygon(vec![apex, bl, bm], base, s));
            painter.add(egui::Shape::convex_polygon(
                vec![apex, bm, br],
                accent.gamma_multiply(0.75),
                s,
            ));
        }
        ToolIconKind::TorusPrim => {
            painter.circle_stroke(c, r * 0.68, Stroke::new(r * 0.38, dim));
            painter.circle_stroke(c, r * 0.68, Stroke::new(r * 0.22, base));
            painter.circle_stroke(c, r * 0.86, s);
            painter.circle_stroke(c, r * 0.48, s);
        }
        ToolIconKind::Axis => {
            let p0 = c + Vec2::new(-r * 0.85, r * 0.72);
            let p1 = c + Vec2::new(r * 0.85, -r * 0.72);
            painter.line_segment([p0, p1], Stroke::new(sw * 1.4, accent));
            painter.circle_filled(p0, 2.1, base);
            painter.circle_filled(p1, 2.1, base);
        }
        ToolIconKind::Point => {
            painter.circle_stroke(c, r * 0.55, Stroke::new(sw, dim));
            painter.circle_filled(c, 3.0, accent);
        }
        ToolIconKind::Ucs => {
            let o = c + Vec2::new(-r * 0.28, r * 0.35);
            painter.line_segment(
                [o, o + Vec2::new(r * 0.95, 0.0)],
                Stroke::new(sw * 1.3, Color32::from_rgb(239, 68, 68)),
            );
            painter.line_segment(
                [o, o + Vec2::new(0.0, -r * 0.95)],
                Stroke::new(sw * 1.3, Color32::from_rgb(59, 130, 246)),
            );
            painter.line_segment(
                [o, o + Vec2::new(-r * 0.55, r * 0.42)],
                Stroke::new(sw * 1.3, Color32::from_rgb(34, 197, 94)),
            );
            painter.circle_filled(o, 2.4, base);
        }
        ToolIconKind::Measure => {
            let ruler = Rect::from_center_size(c, Vec2::new(r * 1.65, r * 0.68));
            painter.rect_filled(ruler, CornerRadius::same(1), base);
            painter.rect_stroke(ruler, CornerRadius::same(1), s, egui::StrokeKind::Inside);
            for i in -2..=2 {
                let x = c.x + i as f32 * r * 0.28;
                let h = if i == 0 { r * 0.34 } else { r * 0.22 };
                painter.line_segment(
                    [Pos2::new(x, ruler.top()), Pos2::new(x, ruler.top() + h)],
                    Stroke::new(1.2_f32, accent),
                );
            }
        }
        ToolIconKind::DraftAnalysis => {
            let pts = vec![
                c + Vec2::new(-r * 0.55, -r * 0.72),
                c + Vec2::new(r * 0.55, -r * 0.72),
                c + Vec2::new(r * 0.85, r * 0.68),
                c + Vec2::new(-r * 0.85, r * 0.68),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts,
                accent.gamma_multiply(0.8),
                s,
            ));
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.9), c + Vec2::new(0.0, r * 0.9)],
                Stroke::new(1.2_f32, base),
            );
        }
        ToolIconKind::Hlr2d => {
            let front = Rect::from_center_size(c + Vec2::new(-r * 0.16, r * 0.16), Vec2::splat(r));
            let back = Rect::from_center_size(c + Vec2::new(r * 0.22, -r * 0.22), Vec2::splat(r));
            painter.rect_stroke(
                back,
                CornerRadius::same(1),
                Stroke::new(1.1_f32, dim),
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(front, CornerRadius::same(1), base.gamma_multiply(0.2));
            painter.rect_stroke(
                front,
                CornerRadius::same(1),
                Stroke::new(sw * 1.2, accent),
                egui::StrokeKind::Inside,
            );
        }
        ToolIconKind::DfmCheck => {
            let box_r = Rect::from_center_size(c, Vec2::splat(r * 1.45));
            painter.rect_filled(box_r, CornerRadius::same(2), dim.gamma_multiply(0.35));
            painter.rect_stroke(box_r, CornerRadius::same(2), s, egui::StrokeKind::Inside);
            let p1 = c + Vec2::new(-r * 0.42, 0.0);
            let p2 = c + Vec2::new(-r * 0.10, r * 0.34);
            let p3 = c + Vec2::new(r * 0.48, -r * 0.36);
            painter.line_segment(
                [p1, p2],
                Stroke::new(2.1_f32, Color32::from_rgb(34, 197, 94)),
            );
            painter.line_segment(
                [p2, p3],
                Stroke::new(2.1_f32, Color32::from_rgb(34, 197, 94)),
            );
        }
        ToolIconKind::FieldLattice => {
            for gx in [-1, 0, 1] {
                for gy in [-1, 0, 1] {
                    let p = c + Vec2::new(gx as f32 * r * 0.52, gy as f32 * r * 0.52);
                    painter.circle_filled(p, 2.1, if (gx + gy) % 2 == 0 { accent } else { base });
                }
            }
            painter.line_segment(
                [
                    c + Vec2::new(-r * 0.52, -r * 0.52),
                    c + Vec2::new(r * 0.52, r * 0.52),
                ],
                Stroke::new(1.1_f32, dim),
            );
            painter.line_segment(
                [
                    c + Vec2::new(r * 0.52, -r * 0.52),
                    c + Vec2::new(-r * 0.52, r * 0.52),
                ],
                Stroke::new(1.1_f32, dim),
            );
        }
        ToolIconKind::ExportStep
        | ToolIconKind::ImportStep
        | ToolIconKind::ExportStl
        | ToolIconKind::Export3mf
        | ToolIconKind::ExportDxf => {
            let doc = Rect::from_center_size(
                c + Vec2::new(-r * 0.12, 0.0),
                Vec2::new(r * 1.15, r * 1.45),
            );
            painter.rect_filled(doc, CornerRadius::same(2), base.gamma_multiply(0.9));
            painter.rect_stroke(doc, CornerRadius::same(2), s, egui::StrokeKind::Inside);
            let is_in = matches!(kind, ToolIconKind::ImportStep);
            let dir = if is_in { -1.0_f32 } else { 1.0_f32 };
            let ax = c + Vec2::new(r * 0.32, 0.0);
            let tip = ax + Vec2::new(dir * r * 0.52, 0.0);
            painter.line_segment(
                [ax - Vec2::new(dir * r * 0.25, 0.0), tip],
                Stroke::new(2.0_f32, accent),
            );
            painter.circle_filled(tip, 2.2, accent);
        }
        ToolIconKind::BSplinePatch => {
            let p0 = c + Vec2::new(-r * 0.8, r * 0.45);
            let p1 = c + Vec2::new(-r * 0.2, -r * 0.75);
            let p2 = c + Vec2::new(r * 0.35, r * 0.55);
            let p3 = c + Vec2::new(r * 0.85, -r * 0.45);
            painter.line_segment([p0, p1], Stroke::new(1.1_f32, dim));
            painter.line_segment([p1, p2], Stroke::new(1.1_f32, dim));
            painter.line_segment([p2, p3], Stroke::new(1.1_f32, dim));
            painter.add(egui::Shape::line(
                vec![p0, c + Vec2::new(0.0, -r * 0.15), p3],
                Stroke::new(2.0_f32, accent),
            ));
            for p in [p0, p1, p2, p3] {
                painter.circle_filled(p, 2.0, base);
            }
        }
        ToolIconKind::SsiCheck => {
            painter.circle_stroke(
                c + Vec2::new(-r * 0.25, 0.0),
                r * 0.58,
                Stroke::new(sw, base),
            );
            painter.circle_stroke(c + Vec2::new(r * 0.25, 0.0), r * 0.58, Stroke::new(sw, dim));
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.45), c + Vec2::new(0.0, r * 0.45)],
                Stroke::new(2.0_f32, accent),
            );
        }
        ToolIconKind::GCode => {
            let plate = Rect::from_center_size(c, Vec2::splat(r * 1.45));
            painter.rect_filled(plate, CornerRadius::same(2), dim.gamma_multiply(0.25));
            painter.rect_stroke(plate, CornerRadius::same(2), s, egui::StrokeKind::Inside);
            painter.add(egui::Shape::line(
                vec![
                    c + Vec2::new(-r * 0.48, r * 0.35),
                    c + Vec2::new(r * 0.48, r * 0.35),
                    c + Vec2::new(-r * 0.48, 0.0),
                    c + Vec2::new(r * 0.48, -r * 0.35),
                ],
                Stroke::new(1.7_f32, accent),
            ));
        }
        _ => {}
    }
}
