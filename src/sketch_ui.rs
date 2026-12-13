//! Interactive 2D Sketch Workspace (`F37-F40`): plane alignment, tools + snaps, semantic glyphs, and live dimensions.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};

use crate::camera::OrbitCamera;
use crate::theme::ThemeTokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchPlane {
    Xy,
    Xz,
    Yz,
}

impl SketchPlane {
    pub fn label(self) -> &'static str {
        match self {
            Self::Xy => "XY (Top)",
            Self::Xz => "XZ (Front)",
            Self::Yz => "YZ (Right)",
        }
    }

    pub fn align_camera(self, camera: &mut OrbitCamera) {
        match self {
            Self::Xy => camera.set_top(),
            Self::Xz => camera.set_front(),
            Self::Yz => camera.set_right(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchTool {
    Select,
    Line,
    Rectangle,
    Circle,
    Arc,
}

impl SketchTool {
    pub const ALL: [Self; 5] = [
        Self::Select,
        Self::Line,
        Self::Rectangle,
        Self::Circle,
        Self::Arc,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Line => "Line",
            Self::Rectangle => "Rect",
            Self::Circle => "Circle",
            Self::Arc => "Arc",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintGlyph {
    Horizontal,
    Vertical,
    Dimension,
}

impl ConstraintGlyph {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Horizontal => "H",
            Self::Vertical => "V",
            Self::Dimension => "D",
        }
    }
}

#[derive(Debug, Clone)]
pub enum SketchShape {
    Line {
        a: [f64; 2],
        b: [f64; 2],
        glyphs: Vec<ConstraintGlyph>,
        has_dim: bool,
    },
    Circle {
        center: [f64; 2],
        radius: f64,
        has_dim: bool,
    },
    Arc {
        center: [f64; 2],
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        has_dim: bool,
    },
}

impl SketchShape {
    pub fn is_constrained(&self) -> bool {
        match self {
            Self::Line {
                glyphs, has_dim, ..
            } => !glyphs.is_empty() || *has_dim,
            Self::Circle { has_dim, .. } | Self::Arc { has_dim, .. } => *has_dim,
        }
    }
}

pub struct SketchState {
    pub plane: SketchPlane,
    pub tool: SketchTool,
    pub grid_snap: bool,
    pub px_per_mm: f32,
    pub shapes: Vec<SketchShape>,
    pub pending_pts: Vec<[f64; 2]>,
    pub selected: Option<usize>,
    pub dim_input: String,
    pub conflict: bool,
}

impl Default for SketchState {
    fn default() -> Self {
        Self {
            plane: SketchPlane::Xy,
            tool: SketchTool::Line,
            grid_snap: true,
            px_per_mm: 8.0,
            shapes: vec![
                SketchShape::Line {
                    a: [-10.0, -5.0],
                    b: [10.0, -5.0],
                    glyphs: vec![ConstraintGlyph::Horizontal, ConstraintGlyph::Dimension],
                    has_dim: true,
                },
                SketchShape::Circle {
                    center: [0.0, 6.0],
                    radius: 4.0,
                    has_dim: false,
                },
            ],
            pending_pts: Vec::new(),
            selected: Some(0),
            dim_input: "20.0".to_string(),
            conflict: false,
        }
    }
}

impl SketchState {
    fn snap_point(&self, raw: [f64; 2]) -> ([f64; 2], Option<ConstraintGlyph>) {
        // 1. Origin snap
        if (raw[0] * raw[0] + raw[1] * raw[1]).sqrt() <= 1.5 {
            return ([0.0, 0.0], None);
        }

        // 2. Endpoint / center snap
        for shape in &self.shapes {
            let candidates: Vec<[f64; 2]> = match shape {
                SketchShape::Line { a, b, .. } => vec![*a, *b],
                SketchShape::Circle { center, .. } | SketchShape::Arc { center, .. } => {
                    vec![*center]
                }
            };
            for pt in candidates {
                let dx = raw[0] - pt[0];
                let dy = raw[1] - pt[1];
                if (dx * dx + dy * dy).sqrt() <= 1.2 {
                    return (pt, None);
                }
            }
        }

        let mut p = if self.grid_snap {
            [raw[0].round(), raw[1].round()]
        } else {
            raw
        };

        // 3. H/V inference when drawing a line
        let mut hv = None;
        if self.tool == SketchTool::Line {
            if let Some(&start) = self.pending_pts.last() {
                if (p[1] - start[1]).abs() <= 0.8 {
                    p[1] = start[1];
                    hv = Some(ConstraintGlyph::Horizontal);
                } else if (p[0] - start[0]).abs() <= 0.8 {
                    p[0] = start[0];
                    hv = Some(ConstraintGlyph::Vertical);
                }
            }
        }

        (p, hv)
    }

    fn apply_live_dimension(&mut self, value: f64) {
        let Some(idx) = self.selected else {
            return;
        };
        let Some(shape) = self.shapes.get_mut(idx) else {
            return;
        };
        if !value.is_finite() || value <= 0.01 {
            self.conflict = true;
            return;
        }
        self.conflict = false;
        match shape {
            SketchShape::Line {
                a,
                b,
                glyphs,
                has_dim,
            } => {
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let len = (dx * dx + dy * dy).sqrt().max(1e-9);
                b[0] = a[0] + (dx / len) * value;
                b[1] = a[1] + (dy / len) * value;
                *has_dim = true;
                if !glyphs.contains(&ConstraintGlyph::Dimension) {
                    glyphs.push(ConstraintGlyph::Dimension);
                }
            }
            SketchShape::Circle {
                radius, has_dim, ..
            }
            | SketchShape::Arc {
                radius, has_dim, ..
            } => {
                *radius = value;
                *has_dim = true;
            }
        }
    }
}

pub fn draw_sketch_hud_and_canvas(
    ctx: &egui::Context,
    rect: Rect,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
) -> bool {
    let mut finish_sketch = false;

    // Top-left Sketch Toolbar inside viewport (F37, F38, F40)
    egui::Area::new(egui::Id::new("sketch_workspace_hud"))
        .fixed_pos(Pos2::new(rect.left() + 74.0, rect.top() + 10.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(tokens.bg_panel.gamma_multiply(0.95))
                .stroke(Stroke::new(1.0_f32, tokens.accent))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("2D Sketch")
                                .strong()
                                .color(tokens.accent_bright),
                        );
                        ui.separator();
                        for plane in [SketchPlane::Xy, SketchPlane::Xz, SketchPlane::Yz] {
                            if ui
                                .selectable_label(sketch.plane == plane, plane.label())
                                .clicked()
                            {
                                sketch.plane = plane;
                                plane.align_camera(camera);
                            }
                        }
                        ui.separator();
                        for tool in SketchTool::ALL {
                            if ui
                                .selectable_label(sketch.tool == tool, tool.label())
                                .clicked()
                            {
                                sketch.tool = tool;
                                sketch.pending_pts.clear();
                            }
                        }
                        ui.checkbox(&mut sketch.grid_snap, "Snap");
                        ui.separator();
                        ui.label(RichText::new("Dim:").small().color(tokens.text_dim));
                        let dim_edit = ui.add(
                            egui::TextEdit::singleline(&mut sketch.dim_input)
                                .desired_width(58.0)
                                .hint_text("mm"),
                        );
                        if dim_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            || ui.small_button("Set").clicked()
                        {
                            let normalized = sketch.dim_input.trim().replace(',', ".");
                            if let Ok(v) = normalized.parse::<f64>() {
                                sketch.apply_live_dimension(v);
                            } else {
                                sketch.conflict = true;
                            }
                        }
                        if ui.small_button("Clear").clicked() {
                            sketch.shapes.clear();
                            sketch.pending_pts.clear();
                            sketch.selected = None;
                        }
                        if ui.button("Finish Sketch").clicked() {
                            finish_sketch = true;
                        }
                    });
                });
        });

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("sketch_2d_canvas"),
    ));
    let origin = rect.center();
    let scale = sketch.px_per_mm;

    let to_screen = |p: [f64; 2]| -> Pos2 {
        Pos2::new(
            origin.x + (p[0] as f32) * scale,
            origin.y - (p[1] as f32) * scale,
        )
    };
    let to_sketch = |pos: Pos2| -> [f64; 2] {
        [
            ((pos.x - origin.x) / scale) as f64,
            ((origin.y - pos.y) / scale) as f64,
        ]
    };

    // Origin marker
    painter.circle_stroke(origin, 5.0_f32, Stroke::new(1.5_f32, tokens.accent_bright));

    // Handle clicks in canvas (outside HUD)
    if let Some(pointer) = ctx.pointer_hover_pos() {
        let in_canvas = rect.contains(pointer) && pointer.y > rect.top() + 52.0;
        if in_canvas {
            let (snapped, hv_hint) = sketch.snap_point(to_sketch(pointer));
            let snap_pos = to_screen(snapped);
            painter.circle_stroke(
                snap_pos,
                4.0_f32,
                Stroke::new(1.2_f32, Color32::from_rgb(250, 204, 21)),
            );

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
                painter.circle_stroke(pc, (*radius as f32) * scale, stroke);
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
