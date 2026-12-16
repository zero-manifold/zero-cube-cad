//! Procedural vector isometric tool icons (`F20`).

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

pub use crate::icon_styles::IconStyle;
pub use crate::viewcube::draw_viewcube;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolIconKind {
    Sketch2D,
    Extrude,
    ExtrudeCut,
    Revolve,
    RevolveCut,
    Sweep,
    Loft,
    Hole,
    Fillet,
    Chamfer,
    Shell,
    Pattern,
    Plane,
    SliceAm,
    BoxPrim,
    CylinderPrim,
    SpherePrim,
    ConePrim,
    TorusPrim,
    Axis,
    Point,
    Ucs,
    Measure,
    DraftAnalysis,
    Hlr2d,
    DfmCheck,
    FieldLattice,
    ExportStep,
    ImportStep,
    ExportStl,
    Export3mf,
    ExportDxf,
    BSplinePatch,
    SsiCheck,
    GCode,
}

/// Draws a crisp two-tone isometric vector CAD icon inside `rect`.
pub fn draw_tool_icon(painter: &egui::Painter, rect: Rect, kind: ToolIconKind, accent: Color32) {
    draw_tool_icon_styled(painter, rect, kind, accent, IconStyle::ZeroCube);
}

/// Draws a filled, shaded 3D isometric prism centered around `c`.
pub(crate) fn draw_iso_prism(
    painter: &egui::Painter,
    c: Pos2,
    size: [f32; 3],
    fills: [Color32; 3],
    stroke: Stroke,
) {
    let [dx, dy, h] = size;
    let [top_fill, left_fill, right_fill] = fills;
    let top = [
        c + Vec2::new(0.0, -h - dy),
        c + Vec2::new(dx, -h),
        c + Vec2::new(0.0, -h + dy),
        c + Vec2::new(-dx, -h),
    ];
    let left = [
        top[3],
        top[2],
        c + Vec2::new(0.0, h * 0.4 + dy),
        c + Vec2::new(-dx, h * 0.4),
    ];
    let right = [
        top[2],
        top[1],
        c + Vec2::new(dx, h * 0.4),
        c + Vec2::new(0.0, h * 0.4 + dy),
    ];
    painter.add(egui::Shape::convex_polygon(top.to_vec(), top_fill, stroke));
    painter.add(egui::Shape::convex_polygon(
        left.to_vec(),
        left_fill,
        stroke,
    ));
    painter.add(egui::Shape::convex_polygon(
        right.to_vec(),
        right_fill,
        stroke,
    ));
}

/// Draws a styled isometric vector CAD icon inside `rect`.
pub fn draw_tool_icon_styled(
    painter: &egui::Painter,
    rect: Rect,
    kind: ToolIconKind,
    accent: Color32,
    style: IconStyle,
) {
    let (base, dim, accent, stroke_scale) = style.colors(accent);
    let outline = Color32::from_rgb(38, 46, 58);
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.36;
    let sw = 1.25_f32 * stroke_scale;

    match kind {
        ToolIconKind::Sketch2D => {
            let box_rect =
                Rect::from_center_size(c + Vec2::new(-r * 0.12, r * 0.12), Vec2::splat(r * 1.32));
            painter.rect_filled(box_rect, CornerRadius::same(1), dim.gamma_multiply(0.16));
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(1),
                Stroke::new(1.3_f32 * stroke_scale, dim),
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    c + Vec2::new(-r * 0.25, r * 0.25),
                    c + Vec2::new(r * 0.85, -r * 0.85),
                ],
                Stroke::new(2.0_f32 * stroke_scale, accent),
            );
            painter.circle_filled(c + Vec2::new(-r * 0.25, r * 0.25), 2.3_f32, accent);
            painter.circle_filled(c + Vec2::new(r * 0.85, -r * 0.85), 2.0_f32, base);
        }
        ToolIconKind::Extrude => match style {
            IconStyle::Os3d => {
                for (i, fill) in [
                    base.gamma_multiply(0.9),
                    base.gamma_multiply(0.75),
                    dim.gamma_multiply(0.95),
                ]
                .into_iter()
                .enumerate()
                {
                    let off = (i as f32 - 1.0) * r * 0.34;
                    let sq = Rect::from_center_size(c + Vec2::splat(off), Vec2::splat(r * 0.95));
                    painter.rect_filled(sq, CornerRadius::same(1), fill);
                    painter.rect_stroke(
                        sq,
                        CornerRadius::same(1),
                        Stroke::new(sw, outline),
                        egui::StrokeKind::Inside,
                    );
                }
            }
            IconStyle::Sw3d => {
                draw_iso_prism(
                    painter,
                    c + Vec2::new(r * 0.26, -r * 0.08),
                    [r * 0.56, r * 0.28, r * 0.45],
                    [base, base.gamma_multiply(0.84), dim],
                    Stroke::new(sw, outline),
                );
                draw_iso_prism(
                    painter,
                    c + Vec2::new(-r * 0.24, r * 0.22),
                    [r * 0.50, r * 0.24, r * 0.22],
                    [
                        accent.gamma_multiply(1.15),
                        accent,
                        accent.gamma_multiply(0.72),
                    ],
                    Stroke::new(sw, outline),
                );
            }
            IconStyle::B3d => {
                draw_iso_prism(
                    painter,
                    c,
                    [r * 0.82, r * 0.34, r * 0.48],
                    [
                        base.gamma_multiply(0.22),
                        base.gamma_multiply(0.12),
                        dim.gamma_multiply(0.18),
                    ],
                    Stroke::new(1.5_f32 * stroke_scale, base),
                );
            }
            _ => {
                draw_iso_prism(
                    painter,
                    c + Vec2::new(-r * 0.08, r * 0.12),
                    [r * 0.72, r * 0.32, r * 0.42],
                    [
                        accent.gamma_multiply(1.15),
                        accent.gamma_multiply(0.85),
                        accent.gamma_multiply(0.62),
                    ],
                    Stroke::new(sw, outline),
                );
                // Upward extrusion direction arrow for F3d / In3d / ZeroCube
                let ax = c.x + r * 0.85;
                let y0 = c.y + r * 0.55;
                let y1 = c.y - r * 0.72;
                painter.line_segment(
                    [Pos2::new(ax, y0), Pos2::new(ax, y1)],
                    Stroke::new(1.6_f32, base),
                );
                painter.line_segment(
                    [Pos2::new(ax - 2.6, y1 + 3.2), Pos2::new(ax, y1)],
                    Stroke::new(1.5_f32, base),
                );
                painter.line_segment(
                    [Pos2::new(ax + 2.6, y1 + 3.2), Pos2::new(ax, y1)],
                    Stroke::new(1.5_f32, base),
                );
            }
        },
        ToolIconKind::Revolve => {
            let center = c + Vec2::new(0.0, r * 0.08);
            let rad = r * 0.70;
            let pts: Vec<Pos2> = (0..=18)
                .map(|i| {
                    let ang = std::f32::consts::FRAC_PI_4
                        + (i as f32 / 18.0) * std::f32::consts::PI * 1.45;
                    center + Vec2::new(ang.cos() * rad, ang.sin() * rad)
                })
                .collect();
            for pair in pts.windows(2) {
                painter.line_segment(
                    [pair[0], pair[1]],
                    Stroke::new(3.0_f32 * stroke_scale, accent),
                );
            }
            let (a0, a1) = if style == IconStyle::Sw3d {
                (
                    c + Vec2::new(-r * 0.8, -r * 0.5),
                    c + Vec2::new(r * 0.6, r * 0.7),
                )
            } else {
                (c + Vec2::new(0.0, -r * 0.92), c + Vec2::new(0.0, r * 0.92))
            };
            painter.line_segment([a0, a1], Stroke::new(1.5_f32 * stroke_scale, base));
        }
        ToolIconKind::Fillet => match style {
            IconStyle::B3d => {
                let p0 = c + Vec2::new(-r * 0.75, r * 0.75);
                let p1 = c + Vec2::new(-r * 0.75, -r * 0.15);
                let p2 = c + Vec2::new(-r * 0.15, -r * 0.75);
                let p3 = c + Vec2::new(r * 0.75, -r * 0.75);
                let p4 = c + Vec2::new(r * 0.75, r * 0.75);
                let corner = c + Vec2::new(-r * 0.75, -r * 0.75);
                painter.line_segment([p1, corner], Stroke::new(1.2_f32, dim));
                painter.line_segment([corner, p2], Stroke::new(1.2_f32, dim));
                painter.line_segment([p0, p1], Stroke::new(1.8_f32, base));
                painter.line_segment([p1, p2], Stroke::new(2.2_f32, accent));
                painter.line_segment([p2, p3], Stroke::new(1.8_f32, base));
                painter.line_segment([p3, p4], Stroke::new(1.8_f32, base));
                painter.line_segment([p4, p0], Stroke::new(1.8_f32, base));
            }
            IconStyle::Os3d => {
                let mut pts = vec![c + Vec2::new(-r * 0.72, r * 0.72)];
                for i in 0..=8 {
                    let ang = std::f32::consts::PI + (i as f32 / 8.0) * std::f32::consts::FRAC_PI_2;
                    pts.push(
                        c + Vec2::new(
                            -r * 0.05 + ang.cos() * r * 0.67,
                            -r * 0.05 + ang.sin() * r * 0.67,
                        ),
                    );
                }
                pts.push(c + Vec2::new(r * 0.72, -r * 0.72));
                pts.push(c + Vec2::new(r * 0.72, r * 0.72));
                painter.add(egui::Shape::convex_polygon(
                    pts,
                    base.gamma_multiply(0.88),
                    Stroke::new(1.7_f32, dim),
                ));
            }
            _ => {
                // Shaded 3D block with smooth colored fillet surface
                let tl = c + Vec2::new(-r * 0.75, -r * 0.25);
                let tt = c + Vec2::new(-r * 0.15, -r * 0.80);
                let tr = c + Vec2::new(r * 0.30, -r * 0.64);
                let tf = c + Vec2::new(-r * 0.28, -r * 0.10);
                let bl = c + Vec2::new(-r * 0.75, r * 0.65);
                let bf = c + Vec2::new(r * 0.25, r * 0.88);
                let br = c + Vec2::new(r * 0.78, r * 0.35);
                let mr = c + Vec2::new(r * 0.78, -r * 0.12);
                let mf = c + Vec2::new(r * 0.25, r * 0.38);

                let stroke = Stroke::new(sw, outline);
                painter.add(egui::Shape::convex_polygon(
                    vec![tl, tt, tr, tf],
                    base,
                    stroke,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![tf, tr, mr, mf],
                    accent,
                    stroke,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![tl, tf, mf, bf, bl],
                    base.gamma_multiply(0.86),
                    stroke,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![mf, mr, br, bf],
                    dim,
                    stroke,
                ));
            }
        },
        ToolIconKind::Plane => {
            let pts = vec![
                c + Vec2::new(-r * 0.85, r * 0.45),
                c + Vec2::new(-r * 0.2, -r * 0.75),
                c + Vec2::new(r * 0.85, -r * 0.45),
                c + Vec2::new(r * 0.2, r * 0.75),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts,
                Color32::from_rgba_unmultiplied(245, 158, 11, 65),
                Stroke::new(1.5_f32 * stroke_scale, Color32::from_rgb(245, 158, 11)),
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
                    Stroke::new(2.0_f32 * stroke_scale, col),
                );
            }
        }
        ToolIconKind::ExtrudeCut => {
            let cut = Color32::from_rgb(239, 68, 68);
            draw_iso_prism(
                painter,
                c + Vec2::new(0.0, r * 0.08),
                [r * 0.78, r * 0.34, r * 0.44],
                [base, base.gamma_multiply(0.84), dim],
                Stroke::new(sw, outline),
            );
            draw_iso_prism(
                painter,
                c + Vec2::new(0.0, -r * 0.06),
                [r * 0.40, r * 0.18, r * 0.24],
                [cut.gamma_multiply(0.75), cut, cut.gamma_multiply(0.68)],
                Stroke::new(sw, outline),
            );
        }
        ToolIconKind::RevolveCut => {
            let cut = Color32::from_rgb(239, 68, 68);
            let center = c + Vec2::new(0.0, r * 0.08);
            let rad = r * 0.68;
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let ang = std::f32::consts::FRAC_PI_4
                        + (i as f32 / 16.0) * std::f32::consts::PI * 1.45;
                    center + Vec2::new(ang.cos() * rad, ang.sin() * rad)
                })
                .collect();
            for pair in pts.windows(2) {
                painter.line_segment([pair[0], pair[1]], Stroke::new(2.8_f32 * stroke_scale, cut));
            }
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.90), c + Vec2::new(0.0, r * 0.90)],
                Stroke::new(1.4_f32 * stroke_scale, base),
            );
        }
        ToolIconKind::Sweep => {
            let pts = [
                c + Vec2::new(-r * 0.65, r * 0.60),
                c + Vec2::new(-r * 0.15, r * 0.10),
                c + Vec2::new(r * 0.25, -r * 0.10),
                c + Vec2::new(r * 0.65, -r * 0.60),
            ];
            for pair in pts.windows(2) {
                painter.line_segment(
                    [pair[0], pair[1]],
                    Stroke::new(3.2_f32 * stroke_scale, accent),
                );
            }
            painter.circle_stroke(pts[0], r * 0.24, Stroke::new(1.4_f32, base));
            painter.circle_filled(pts[3], r * 0.22, accent.gamma_multiply(1.15));
        }
        ToolIconKind::Loft => {
            let s = Stroke::new(sw, outline);
            let top = vec![
                c + Vec2::new(-r * 0.45, -r * 0.72),
                c + Vec2::new(r * 0.45, -r * 0.72),
                c + Vec2::new(r * 0.75, r * 0.65),
                c + Vec2::new(-r * 0.75, r * 0.65),
            ];
            painter.add(egui::Shape::convex_polygon(
                top,
                accent.gamma_multiply(0.75),
                s,
            ));
            painter.line_segment(
                [
                    c + Vec2::new(-r * 0.45, -r * 0.72),
                    c + Vec2::new(r * 0.45, -r * 0.72),
                ],
                Stroke::new(2.0_f32, base),
            );
        }
        ToolIconKind::Hole => {
            draw_iso_prism(
                painter,
                c + Vec2::new(0.0, r * 0.14),
                [r * 0.80, r * 0.34, r * 0.30],
                [base, base.gamma_multiply(0.85), dim],
                Stroke::new(sw, outline),
            );
            painter.circle_filled(c + Vec2::new(0.0, -r * 0.16), r * 0.26, accent);
            painter.circle_stroke(
                c + Vec2::new(0.0, -r * 0.16),
                r * 0.26,
                Stroke::new(1.2_f32, outline),
            );
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.85), c + Vec2::new(0.0, r * 0.55)],
                Stroke::new(1.2_f32, dim),
            );
        }
        ToolIconKind::Chamfer => {
            let s = Stroke::new(sw, outline);
            let tl = c + Vec2::new(-r * 0.75, -r * 0.25);
            let tt = c + Vec2::new(-r * 0.15, -r * 0.80);
            let tr = c + Vec2::new(r * 0.30, -r * 0.64);
            let tf = c + Vec2::new(-r * 0.28, -r * 0.10);
            let bl = c + Vec2::new(-r * 0.75, r * 0.65);
            let bf = c + Vec2::new(r * 0.25, r * 0.88);
            let br = c + Vec2::new(r * 0.78, r * 0.35);
            let mr = c + Vec2::new(r * 0.78, -r * 0.12);
            let mf = c + Vec2::new(r * 0.25, r * 0.38);
            painter.add(egui::Shape::convex_polygon(vec![tl, tt, tr, tf], base, s));
            painter.add(egui::Shape::convex_polygon(vec![tf, tr, mr, mf], accent, s));
            painter.add(egui::Shape::convex_polygon(
                vec![tl, tf, mf, bf, bl],
                base.gamma_multiply(0.86),
                s,
            ));
            painter.add(egui::Shape::convex_polygon(vec![mf, mr, br, bf], dim, s));
        }
        ToolIconKind::Shell => {
            let outer = Rect::from_center_size(c, Vec2::splat(r * 1.48));
            let inner = Rect::from_center_size(c, Vec2::splat(r * 0.82));
            painter.rect_filled(outer, CornerRadius::same(1), base);
            painter.rect_stroke(
                outer,
                CornerRadius::same(1),
                Stroke::new(sw, outline),
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(inner, CornerRadius::same(1), accent.gamma_multiply(0.72));
            painter.rect_stroke(
                inner,
                CornerRadius::same(1),
                Stroke::new(sw, outline),
                egui::StrokeKind::Inside,
            );
        }
        ToolIconKind::Pattern => {
            for (dx, dy, col) in [
                (-r * 0.42, -r * 0.42, accent),
                (r * 0.42, -r * 0.42, base),
                (-r * 0.42, r * 0.42, base),
                (r * 0.42, r * 0.42, dim),
            ] {
                let sq = Rect::from_center_size(c + Vec2::new(dx, dy), Vec2::splat(r * 0.56));
                painter.rect_filled(sq, CornerRadius::same(1), col);
                painter.rect_stroke(
                    sq,
                    CornerRadius::same(1),
                    Stroke::new(1.1_f32, outline),
                    egui::StrokeKind::Inside,
                );
            }
        }
        other => {
            crate::icons_cad::draw_extra_icon(painter, rect, other, base, dim, accent, outline, sw);
        }
    }
}
