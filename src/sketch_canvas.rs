//! Interactive 2D sketch canvas rendering and pointer handling.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

use crate::camera::OrbitCamera;
use crate::sketch_planes::{plane_to_world, screen_to_plane};
use crate::sketch_ui::{ConstraintGlyph, SketchShape, SketchState, SketchTool};
use crate::theme::ThemeTokens;

pub fn draw_sketch_hud_and_canvas(
    ctx: &egui::Context,
    rect: Rect,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
) -> bool {
    if sketch.awaiting_plane {
        return false;
    }
    let finish_sketch = false;

    let painter = ctx
        .layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("sketch_2d_canvas"),
        ))
        .with_clip_rect(rect);
    let origin = rect.center();
    let plane = sketch.plane;

    let to_screen = |p: [f64; 2]| -> Pos2 {
        camera
            .project_world(plane_to_world(p, plane), rect)
            .unwrap_or(origin)
    };
    let to_sketch =
        |pos: Pos2| -> [f64; 2] { screen_to_plane(camera, rect, plane, pos).unwrap_or([0.0, 0.0]) };

    // Origin marker
    let origin_screen = to_screen([0.0, 0.0]);
    painter.circle_stroke(
        origin_screen,
        5.0_f32,
        Stroke::new(1.5_f32, tokens.accent_bright),
    );

    // Handle clicks in canvas
    if let Some(pointer) = ctx.pointer_hover_pos() {
        let in_canvas = rect.contains(pointer) && pointer.y > rect.top() + 4.0;
        if in_canvas {
            let (snapped, hv_hint) = sketch.snap_point(to_sketch(pointer));
            let snap_pos = to_screen(snapped);
            painter.circle_stroke(
                snap_pos,
                4.5_f32,
                Stroke::new(1.4_f32, Color32::from_rgb(250, 204, 21)),
            );

            // Live preview from first clicked point to current cursor
            if let Some(&p0) = sketch.pending_pts.first() {
                let s0 = to_screen(p0);
                let prev_stroke = Stroke::new(1.5_f32, Color32::from_rgb(96, 165, 250));
                match sketch.tool {
                    SketchTool::Line | SketchTool::Slot => {
                        painter.line_segment([s0, snap_pos], prev_stroke);
                    }
                    SketchTool::Rectangle => {
                        let p1 = snapped;
                        let corners = [
                            to_screen(p0),
                            to_screen([p1[0], p0[1]]),
                            to_screen(p1),
                            to_screen([p0[0], p1[1]]),
                            to_screen(p0),
                        ];
                        painter.add(egui::Shape::line(corners.to_vec(), prev_stroke));
                    }
                    SketchTool::Circle | SketchTool::Arc | SketchTool::Polygon => {
                        let r_mm = (snapped[0] - p0[0]).hypot(snapped[1] - p0[1]).max(0.5);
                        let pts: Vec<Pos2> = (0..=32)
                            .map(|i| {
                                let a = (i as f64 / 32.0) * std::f64::consts::TAU;
                                to_screen([p0[0] + r_mm * a.cos(), p0[1] + r_mm * a.sin()])
                            })
                            .collect();
                        painter.add(egui::Shape::line(pts, prev_stroke));
                    }
                    SketchTool::Ellipse => {
                        let rx = (snapped[0] - p0[0]).abs().max(2.0);
                        let ry = (snapped[1] - p0[1]).abs().max(1.0);
                        let pts: Vec<Pos2> = (0..=24)
                            .map(|i| {
                                let a = (i as f64 / 24.0) * std::f64::consts::TAU;
                                to_screen([p0[0] + rx * a.cos(), p0[1] + ry * a.sin()])
                            })
                            .collect();
                        painter.add(egui::Shape::line(pts, prev_stroke));
                    }
                    SketchTool::Select => {}
                }
            }

            if ctx.input(|i| i.pointer.primary_clicked()) {
                match sketch.tool {
                    SketchTool::Select => {
                        sketch.selected = pick_shape(&sketch.shapes, snapped);
                        if let Some(idx) = sketch.selected {
                            sketch.dim_input = format_dim(&sketch.shapes[idx]);
                        }
                    }
                    SketchTool::Line => {
                        sketch.pending_pts.push(snapped);
                        if sketch.pending_pts.len() >= 2 {
                            let a = sketch.pending_pts[0];
                            let b = sketch.pending_pts[1];
                            let mut glyphs = Vec::new();
                            if let Some(g) = hv_hint {
                                glyphs.push(g);
                            }
                            sketch.shapes.push(SketchShape::Line {
                                a,
                                b,
                                glyphs,
                                has_dim: false,
                            });
                            sketch.selected = Some(sketch.shapes.len() - 1);
                            sketch.dim_input = format_dim(&sketch.shapes[sketch.shapes.len() - 1]);
                            sketch.pending_pts.clear();
                        }
                    }
                    SketchTool::Rectangle => {
                        sketch.pending_pts.push(snapped);
                        if sketch.pending_pts.len() >= 2 {
                            let a = sketch.pending_pts[0];
                            let c = sketch.pending_pts[1];
                            let b = [c[0], a[1]];
                            let d = [a[0], c[1]];
                            sketch.shapes.push(SketchShape::Line {
                                a,
                                b,
                                glyphs: vec![ConstraintGlyph::Horizontal],
                                has_dim: false,
                            });
                            sketch.shapes.push(SketchShape::Line {
                                a: b,
                                b: c,
                                glyphs: vec![ConstraintGlyph::Vertical],
                                has_dim: false,
                            });
                            sketch.shapes.push(SketchShape::Line {
                                a: c,
                                b: d,
                                glyphs: vec![ConstraintGlyph::Horizontal],
                                has_dim: false,
                            });
                            sketch.shapes.push(SketchShape::Line {
                                a: d,
                                b: a,
                                glyphs: vec![ConstraintGlyph::Vertical],
                                has_dim: false,
                            });
                            sketch.pending_pts.clear();
                        }
                    }
                    SketchTool::Circle => {
                        sketch.pending_pts.push(snapped);
                        if sketch.pending_pts.len() >= 2 {
                            let c = sketch.pending_pts[0];
                            let r_pt = sketch.pending_pts[1];
                            let r = ((r_pt[0] - c[0]).hypot(r_pt[1] - c[1])).max(0.5);
                            sketch.shapes.push(SketchShape::Circle {
                                center: c,
                                radius: r,
                                has_dim: false,
                            });
                            sketch.selected = Some(sketch.shapes.len() - 1);
                            sketch.dim_input = format!("{r:.2}");
                            sketch.pending_pts.clear();
                        }
                    }
                    SketchTool::Arc => {
                        sketch.pending_pts.push(snapped);
                        if sketch.pending_pts.len() >= 2 {
                            let c = sketch.pending_pts[0];
                            let p = sketch.pending_pts[1];
                            let r = (p[0] - c[0]).hypot(p[1] - c[1]).max(0.5);
                            let start_a = (p[1] - c[1]).atan2(p[0] - c[0]);
                            sketch.shapes.push(SketchShape::Arc {
                                center: c,
                                radius: r,
                                start_angle: start_a,
                                end_angle: start_a + std::f64::consts::FRAC_PI_2,
                                has_dim: false,
                            });
                            sketch.selected = Some(sketch.shapes.len() - 1);
                            sketch.dim_input = format!("{r:.2}");
                            sketch.pending_pts.clear();
                        }
                    }
                    SketchTool::Ellipse => {
                        sketch.pending_pts.push(snapped);
                        if sketch.pending_pts.len() >= 2 {
                            let c = sketch.pending_pts[0];
                            let p = sketch.pending_pts[1];
                            let rx = (p[0] - c[0]).abs().max(2.0);
                            let ry = (p[1] - c[1]).abs().max(1.0);
                            let n = 24_usize;
                            for i in 0..n {
                                let a0 = (i as f64 / n as f64) * std::f64::consts::TAU;
                                let a1 = ((i + 1) as f64 / n as f64) * std::f64::consts::TAU;
                                sketch.shapes.push(SketchShape::Line {
                                    a: [c[0] + rx * a0.cos(), c[1] + ry * a0.sin()],
                                    b: [c[0] + rx * a1.cos(), c[1] + ry * a1.sin()],
                                    glyphs: Vec::new(),
                                    has_dim: false,
                                });
                            }
                            sketch.pending_pts.clear();
                        }
                    }
                    SketchTool::Slot => {
                        sketch.pending_pts.push(snapped);
                        if sketch.pending_pts.len() >= 2 {
                            let c1 = sketch.pending_pts[0];
                            let c2 = sketch.pending_pts[1];
                            let dx = c2[0] - c1[0];
                            let dy = c2[1] - c1[1];
                            let len = dx.hypot(dy).max(1.0);
                            let r = (len * 0.2).clamp(1.5, 6.0);
                            let nx = -dy / len * r;
                            let ny = dx / len * r;
                            let a0 = ny.atan2(nx);
                            sketch.shapes.push(SketchShape::Line {
                                a: [c1[0] + nx, c1[1] + ny],
                                b: [c2[0] + nx, c2[1] + ny],
                                glyphs: Vec::new(),
                                has_dim: false,
                            });
                            sketch.shapes.push(SketchShape::Line {
                                a: [c2[0] - nx, c2[1] - ny],
                                b: [c1[0] - nx, c1[1] - ny],
                                glyphs: Vec::new(),
                                has_dim: false,
                            });
                            sketch.shapes.push(SketchShape::Arc {
                                center: c2,
                                radius: r,
                                start_angle: a0 - std::f64::consts::PI,
                                end_angle: a0,
                                has_dim: false,
                            });
                            sketch.shapes.push(SketchShape::Arc {
                                center: c1,
                                radius: r,
                                start_angle: a0,
                                end_angle: a0 + std::f64::consts::PI,
                                has_dim: false,
                            });
                            sketch.pending_pts.clear();
                        }
                    }
                    SketchTool::Polygon => {
                        sketch.pending_pts.push(snapped);
                        if sketch.pending_pts.len() >= 2 {
                            let c = sketch.pending_pts[0];
                            let p = sketch.pending_pts[1];
                            let r = (p[0] - c[0]).hypot(p[1] - c[1]).max(1.0);
                            let base_a = (p[1] - c[1]).atan2(p[0] - c[0]);
                            let sides = 6_usize;
                            for i in 0..sides {
                                let a0 = base_a + (i as f64 / sides as f64) * std::f64::consts::TAU;
                                let a1 = base_a
                                    + ((i + 1) as f64 / sides as f64) * std::f64::consts::TAU;
                                sketch.shapes.push(SketchShape::Line {
                                    a: [c[0] + r * a0.cos(), c[1] + r * a0.sin()],
                                    b: [c[0] + r * a1.cos(), c[1] + r * a1.sin()],
                                    glyphs: Vec::new(),
                                    has_dim: false,
                                });
                            }
                            sketch.pending_pts.clear();
                        }
                    }
                }
            }
        }
    }

    // Draw shapes with semantic colors & constraint glyphs (F39)
    let color_free = Color32::from_rgb(56, 189, 248);
    let color_constrained = Color32::from_rgb(74, 222, 128);
    let color_conflict = Color32::from_rgb(248, 113, 113);

    for (idx, shape) in sketch.shapes.iter().enumerate() {
        let selected = sketch.selected == Some(idx);
        let color = if sketch.conflict && selected {
            color_conflict
        } else if shape.is_constrained() {
            color_constrained
        } else {
            color_free
        };
        let stroke = Stroke::new(if selected { 2.6_f32 } else { 1.8_f32 }, color);

        match shape {
            SketchShape::Line { a, b, glyphs, .. } => {
                let pa = to_screen(*a);
                let pb = to_screen(*b);
                painter.line_segment([pa, pb], stroke);
                painter.circle_filled(pa, 3.0_f32, color);
                painter.circle_filled(pb, 3.0_f32, color);
                let mid = Pos2::new((pa.x + pb.x) * 0.5, (pa.y + pb.y) * 0.5 - 10.0);
                let tags: Vec<&str> = glyphs.iter().map(|g| g.tag()).collect();
                if !tags.is_empty() {
                    painter.text(
                        mid,
                        egui::Align2::CENTER_CENTER,
                        tags.join(" "),
                        egui::FontId::monospace(10.0),
                        color,
                    );
                }
            }
            SketchShape::Circle {
                center,
                radius,
                has_dim,
            } => {
                let pc = to_screen(*center);
                let pts: Vec<Pos2> = (0..=32)
                    .map(|i| {
                        let a = (i as f64 / 32.0) * std::f64::consts::TAU;
                        to_screen([center[0] + radius * a.cos(), center[1] + radius * a.sin()])
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, stroke));
                painter.circle_filled(pc, 3.0_f32, color);
                let label = if *has_dim {
                    format!("R{radius:.1}")
                } else {
                    "Free".to_string()
                };
                painter.text(
                    Pos2::new(pc.x + 12.0, pc.y - 10.0),
                    egui::Align2::LEFT_CENTER,
                    label,
                    egui::FontId::monospace(10.0),
                    color,
                );
            }
            SketchShape::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } => {
                let mut pts = Vec::with_capacity(25);
                for s in 0..=24 {
                    let t = s as f64 / 24.0;
                    let ang = start_angle + t * (end_angle - start_angle);
                    pts.push(to_screen([
                        center[0] + radius * ang.cos(),
                        center[1] + radius * ang.sin(),
                    ]));
                }
                painter.add(egui::Shape::line(pts, stroke));
            }
        }
    }

    finish_sketch
}

fn pick_shape(shapes: &[SketchShape], pt: [f64; 2]) -> Option<usize> {
    shapes.iter().position(|s| match s {
        SketchShape::Line { a, b, .. } => {
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            (pt[0] - mid[0]).hypot(pt[1] - mid[1]) <= 3.0
        }
        SketchShape::Circle { center, radius, .. } | SketchShape::Arc { center, radius, .. } => {
            ((pt[0] - center[0]).hypot(pt[1] - center[1]) - radius).abs() <= 2.5
        }
    })
}

fn format_dim(shape: &SketchShape) -> String {
    match shape {
        SketchShape::Line { a, b, .. } => format!("{:.2}", (b[0] - a[0]).hypot(b[1] - a[1])),
        SketchShape::Circle { radius, .. } | SketchShape::Arc { radius, .. } => {
            format!("{radius:.2}")
        }
    }
}
