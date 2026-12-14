//! Interactive 2D Sketch Workspace (`F37-F40`): plane alignment, tools + snaps, semantic glyphs, and live dimensions.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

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
    Ellipse,
    Slot,
    Polygon,
}

impl SketchTool {
    pub const ALL: [Self; 8] = [
        Self::Select,
        Self::Line,
        Self::Rectangle,
        Self::Circle,
        Self::Arc,
        Self::Ellipse,
        Self::Slot,
        Self::Polygon,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Line => "Line",
            Self::Rectangle => "Rect",
            Self::Circle => "Circle",
            Self::Arc => "Arc",
            Self::Ellipse => "Ellipse",
            Self::Slot => "Slot",
            Self::Polygon => "Polygon",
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
    pub awaiting_plane: bool,
    pub tool: SketchTool,
    pub grid_snap: bool,
    pub construction_mode: bool,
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
            awaiting_plane: true,
            tool: SketchTool::Line,
            grid_snap: true,
            construction_mode: false,
            shapes: Vec::new(),
            pending_pts: Vec::new(),
            selected: None,
            dim_input: String::new(),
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

    pub fn mirror_all_x(&mut self) {
        let new_shapes: Vec<SketchShape> = self
            .shapes
            .iter()
            .map(|s| match s {
                SketchShape::Line { a, b, has_dim, .. } => SketchShape::Line {
                    a: [-a[0], a[1]],
                    b: [-b[0], b[1]],
                    glyphs: Vec::new(),
                    has_dim: *has_dim,
                },
                SketchShape::Circle {
                    center,
                    radius,
                    has_dim,
                } => SketchShape::Circle {
                    center: [-center[0], center[1]],
                    radius: *radius,
                    has_dim: *has_dim,
                },
                SketchShape::Arc {
                    center,
                    radius,
                    start_angle,
                    end_angle,
                    has_dim,
                } => SketchShape::Arc {
                    center: [-center[0], center[1]],
                    radius: *radius,
                    start_angle: std::f64::consts::PI - *end_angle,
                    end_angle: std::f64::consts::PI - *start_angle,
                    has_dim: *has_dim,
                },
            })
            .collect();
        self.shapes.extend(new_shapes);
    }

    pub fn linear_pattern_selected(&mut self, dx: f64, count: usize) {
        let Some(idx) = self.selected else {
            return;
        };
        let Some(src) = self.shapes.get(idx).cloned() else {
            return;
        };
        for k in 1..count.clamp(2, 12) {
            let ox = (k as f64) * dx;
            let copy = match &src {
                SketchShape::Line { a, b, .. } => SketchShape::Line {
                    a: [a[0] + ox, a[1]],
                    b: [b[0] + ox, b[1]],
                    glyphs: Vec::new(),
                    has_dim: false,
                },
                SketchShape::Circle { center, radius, .. } => SketchShape::Circle {
                    center: [center[0] + ox, center[1]],
                    radius: *radius,
                    has_dim: false,
                },
                SketchShape::Arc {
                    center,
                    radius,
                    start_angle,
                    end_angle,
                    ..
                } => SketchShape::Arc {
                    center: [center[0] + ox, center[1]],
                    radius: *radius,
                    start_angle: *start_angle,
                    end_angle: *end_angle,
                    has_dim: false,
                },
            };
            self.shapes.push(copy);
        }
    }

    pub fn circular_pattern_selected(&mut self, count: usize) {
        let Some(idx) = self.selected else {
            return;
        };
        let Some(src) = self.shapes.get(idx).cloned() else {
            return;
        };
        let c = count.clamp(2, 24);
        let step = std::f64::consts::TAU / (c as f64);
        for k in 1..c {
            let ang = (k as f64) * step;
            let (s, co) = ang.sin_cos();
            let rot = |p: [f64; 2]| [p[0] * co - p[1] * s, p[0] * s + p[1] * co];
            let copy = match &src {
                SketchShape::Line { a, b, .. } => SketchShape::Line {
                    a: rot(*a),
                    b: rot(*b),
                    glyphs: Vec::new(),
                    has_dim: false,
                },
                SketchShape::Circle { center, radius, .. } => SketchShape::Circle {
                    center: rot(*center),
                    radius: *radius,
                    has_dim: false,
                },
                SketchShape::Arc {
                    center,
                    radius,
                    start_angle,
                    end_angle,
                    ..
                } => SketchShape::Arc {
                    center: rot(*center),
                    radius: *radius,
                    start_angle: *start_angle + ang,
                    end_angle: *end_angle + ang,
                    has_dim: false,
                },
            };
            self.shapes.push(copy);
        }
    }

    pub fn offset_selected(&mut self, distance: f64) {
        let Some(idx) = self.selected else {
            return;
        };
        let Some(src) = self.shapes.get(idx).cloned() else {
            return;
        };
        let created = match src {
            SketchShape::Line { a, b, .. } => {
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let len = dx.hypot(dy);
                if len <= 1e-6 {
                    return;
                }
                let nx = -dy / len * distance;
                let ny = dx / len * distance;
                SketchShape::Line {
                    a: [a[0] + nx, a[1] + ny],
                    b: [b[0] + nx, b[1] + ny],
                    glyphs: Vec::new(),
                    has_dim: false,
                }
            }
            SketchShape::Circle { center, radius, .. } => SketchShape::Circle {
                center,
                radius: (radius + distance).max(0.5),
                has_dim: false,
            },
            SketchShape::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } => SketchShape::Arc {
                center,
                radius: (radius + distance).max(0.5),
                start_angle,
                end_angle,
                has_dim: false,
            },
        };
        self.shapes.push(created);
        self.selected = Some(self.shapes.len() - 1);
    }

    pub fn trim_selected(&mut self) {
        let Some(idx) = self.selected else {
            return;
        };
        let Some(SketchShape::Line { a, b, .. }) = self.shapes.get(idx).cloned() else {
            return;
        };
        let d1 = [b[0] - a[0], b[1] - a[1]];
        let mut best_t: Option<f64> = None;
        for (i, other) in self.shapes.iter().enumerate() {
            if i == idx {
                continue;
            }
            if let SketchShape::Line { a: oa, b: ob, .. } = other {
                let d2 = [ob[0] - oa[0], ob[1] - oa[1]];
                if let Some((t, u)) = line_intersection_2d(a, d1, *oa, d2) {
                    if t > 1e-4 && t < 1.0 - 1e-4 && (-1e-4..=1.0 + 1e-4).contains(&u) {
                        best_t = Some(match best_t {
                            Some(prev) => prev.max(t),
                            None => t,
                        });
                    }
                }
            }
        }
        if let Some(t) = best_t {
            if let Some(SketchShape::Line { b: end, .. }) = self.shapes.get_mut(idx) {
                *end = [a[0] + t * d1[0], a[1] + t * d1[1]];
            }
        }
    }

    pub fn extend_selected(&mut self, max_reach: f64) {
        let Some(idx) = self.selected else {
            return;
        };
        let Some(SketchShape::Line { a, b, .. }) = self.shapes.get(idx).cloned() else {
            return;
        };
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy);
        if len <= 1e-6 {
            return;
        }
        let dir = [dx / len, dy / len];
        let mut best_end: Option<(bool, f64, [f64; 2])> = None;
        for (from_end, origin, ray) in [(true, b, dir), (false, a, [-dir[0], -dir[1]])] {
            for (i, other) in self.shapes.iter().enumerate() {
                if i == idx {
                    continue;
                }
                if let SketchShape::Line { a: oa, b: ob, .. } = other {
                    let d2 = [ob[0] - oa[0], ob[1] - oa[1]];
                    if let Some((s, u)) = line_intersection_2d(origin, ray, *oa, d2) {
                        if s > 1e-4 && s <= max_reach && (-1e-4..=1.0 + 1e-4).contains(&u) {
                            let hit = [origin[0] + s * ray[0], origin[1] + s * ray[1]];
                            let replace = match best_end {
                                Some((_, prev_s, _)) => s < prev_s,
                                None => true,
                            };
                            if replace {
                                best_end = Some((from_end, s, hit));
                            }
                        }
                    }
                }
            }
        }
        if let Some((from_end, _, hit)) = best_end {
            if let Some(SketchShape::Line { a: sa, b: sb, .. }) = self.shapes.get_mut(idx) {
                if from_end {
                    *sb = hit;
                } else {
                    *sa = hit;
                }
            }
        }
    }

    fn find_adjacent_line(&self, idx: usize) -> Option<(usize, [f64; 2])> {
        let SketchShape::Line { a, b, .. } = self.shapes.get(idx)? else {
            return None;
        };
        let d1 = [b[0] - a[0], b[1] - a[1]];
        for (i, other) in self.shapes.iter().enumerate() {
            if i == idx {
                continue;
            }
            if let SketchShape::Line { a: oa, b: ob, .. } = other {
                for p1 in [*a, *b] {
                    for p2 in [*oa, *ob] {
                        if (p1[0] - p2[0]).hypot(p1[1] - p2[1]) <= 1e-3 {
                            return Some((i, p1));
                        }
                    }
                }
                let d2 = [ob[0] - oa[0], ob[1] - oa[1]];
                if let Some((t, u)) = line_intersection_2d(*a, d1, *oa, d2) {
                    if (-1e-4..=1.0 + 1e-4).contains(&t) && (-1e-4..=1.0 + 1e-4).contains(&u) {
                        return Some((i, [a[0] + t * d1[0], a[1] + t * d1[1]]));
                    }
                }
            }
        }
        None
    }

    pub fn chamfer_selected_corner(&mut self, distance: f64) {
        let Some(idx_a) = self.selected else {
            return;
        };
        let Some((idx_b, corner)) = self.find_adjacent_line(idx_a) else {
            return;
        };
        let (
            Some(SketchShape::Line { a: a0, b: a1, .. }),
            Some(SketchShape::Line { a: b0, b: b1, .. }),
        ) = (
            self.shapes.get(idx_a).cloned(),
            self.shapes.get(idx_b).cloned(),
        )
        else {
            return;
        };
        let dist = |p: [f64; 2]| (p[0] - corner[0]).hypot(p[1] - corner[1]);
        let (far_a, a_end_is_corner) = if dist(a0) >= dist(a1) {
            (a0, true)
        } else {
            (a1, false)
        };
        let (far_b, b_end_is_corner) = if dist(b0) >= dist(b1) {
            (b0, true)
        } else {
            (b1, false)
        };
        let la = dist(far_a);
        let lb = dist(far_b);
        if distance <= 1e-4 || distance >= la - 1e-3 || distance >= lb - 1e-3 {
            return;
        }
        let ca = [
            corner[0] + (far_a[0] - corner[0]) / la * distance,
            corner[1] + (far_a[1] - corner[1]) / la * distance,
        ];
        let cb = [
            corner[0] + (far_b[0] - corner[0]) / lb * distance,
            corner[1] + (far_b[1] - corner[1]) / lb * distance,
        ];
        if let Some(SketchShape::Line { a, b, .. }) = self.shapes.get_mut(idx_a) {
            if a_end_is_corner {
                *b = ca;
            } else {
                *a = ca;
            }
        }
        if let Some(SketchShape::Line { a, b, .. }) = self.shapes.get_mut(idx_b) {
            if b_end_is_corner {
                *b = cb;
            } else {
                *a = cb;
            }
        }
        self.shapes.push(SketchShape::Line {
            a: ca,
            b: cb,
            glyphs: Vec::new(),
            has_dim: false,
        });
    }

    pub fn fillet_selected_corner(&mut self, radius: f64) {
        let Some(idx_a) = self.selected else {
            return;
        };
        let Some((idx_b, corner)) = self.find_adjacent_line(idx_a) else {
            return;
        };
        let (
            Some(SketchShape::Line { a: a0, b: a1, .. }),
            Some(SketchShape::Line { a: b0, b: b1, .. }),
        ) = (
            self.shapes.get(idx_a).cloned(),
            self.shapes.get(idx_b).cloned(),
        )
        else {
            return;
        };
        let dist = |p: [f64; 2]| (p[0] - corner[0]).hypot(p[1] - corner[1]);
        let (far_a, a_end_is_corner) = if dist(a0) >= dist(a1) {
            (a0, true)
        } else {
            (a1, false)
        };
        let (far_b, b_end_is_corner) = if dist(b0) >= dist(b1) {
            (b0, true)
        } else {
            (b1, false)
        };
        let la = dist(far_a);
        let lb = dist(far_b);
        if la <= 1e-4 || lb <= 1e-4 || radius <= 1e-4 {
            return;
        }
        let ua = [(far_a[0] - corner[0]) / la, (far_a[1] - corner[1]) / la];
        let ub = [(far_b[0] - corner[0]) / lb, (far_b[1] - corner[1]) / lb];
        let half = (ua[0] * ub[0] + ua[1] * ub[1]).clamp(-1.0, 1.0).acos() * 0.5;
        let sin_h = half.sin();
        let tan_h = half.tan();
        if sin_h <= 1e-4 || tan_h <= 1e-4 {
            return;
        }
        let trim_d = radius / tan_h;
        if trim_d >= la - 1e-3 || trim_d >= lb - 1e-3 {
            return;
        }
        let ta = [corner[0] + trim_d * ua[0], corner[1] + trim_d * ua[1]];
        let tb = [corner[0] + trim_d * ub[0], corner[1] + trim_d * ub[1]];
        let bis = [ua[0] + ub[0], ua[1] + ub[1]];
        let bis_l = bis[0].hypot(bis[1]);
        if bis_l <= 1e-6 {
            return;
        }
        let center = [
            corner[0] + (radius / sin_h) * (bis[0] / bis_l),
            corner[1] + (radius / sin_h) * (bis[1] / bis_l),
        ];
        let ang_a = (ta[1] - center[1]).atan2(ta[0] - center[0]);
        let ang_b = (tb[1] - center[1]).atan2(tb[0] - center[0]);
        let mut delta = ang_b - ang_a;
        while delta > std::f64::consts::PI {
            delta -= std::f64::consts::TAU;
        }
        while delta < -std::f64::consts::PI {
            delta += std::f64::consts::TAU;
        }
        if let Some(SketchShape::Line { a, b, .. }) = self.shapes.get_mut(idx_a) {
            if a_end_is_corner {
                *b = ta;
            } else {
                *a = ta;
            }
        }
        if let Some(SketchShape::Line { a, b, .. }) = self.shapes.get_mut(idx_b) {
            if b_end_is_corner {
                *b = tb;
            } else {
                *a = tb;
            }
        }
        self.shapes.push(SketchShape::Arc {
            center,
            radius,
            start_angle: ang_a,
            end_angle: ang_a + delta,
            has_dim: true,
        });
    }

    pub fn apply_constraint_glyph(&mut self, glyph: ConstraintGlyph) {
        let Some(idx) = self.selected else {
            return;
        };
        if let Some(SketchShape::Line { a, b, glyphs, .. }) = self.shapes.get_mut(idx) {
            match glyph {
                ConstraintGlyph::Horizontal => {
                    b[1] = a[1];
                }
                ConstraintGlyph::Vertical => {
                    b[0] = a[0];
                }
                ConstraintGlyph::Dimension => {}
            }
            if !glyphs.contains(&glyph) {
                glyphs.push(glyph);
            }
        }
    }

    pub fn apply_live_dimension(&mut self, value: f64) {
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

fn plane_to_world(p: [f64; 2], plane: SketchPlane) -> glam::Vec3 {
    match plane {
        SketchPlane::Xy => glam::Vec3::new(p[0] as f32, p[1] as f32, 0.0),
        SketchPlane::Xz => glam::Vec3::new(p[0] as f32, 0.0, p[1] as f32),
        SketchPlane::Yz => glam::Vec3::new(0.0, p[0] as f32, p[1] as f32),
    }
}

fn screen_to_plane(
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

fn line_intersection_2d(
    p1: [f64; 2],
    d1: [f64; 2],
    p2: [f64; 2],
    d2: [f64; 2],
) -> Option<(f64, f64)> {
    let denom = d1[0] * d2[1] - d1[1] * d2[0];
    if denom.abs() <= 1e-9 {
        return None;
    }
    let rx = p2[0] - p1[0];
    let ry = p2[1] - p1[1];
    Some((
        (rx * d2[1] - ry * d2[0]) / denom,
        (rx * d1[1] - ry * d1[0]) / denom,
    ))
}

fn format_dim(shape: &SketchShape) -> String {
    match shape {
        SketchShape::Line { a, b, .. } => format!("{:.2}", (b[0] - a[0]).hypot(b[1] - a[1])),
        SketchShape::Circle { radius, .. } | SketchShape::Arc { radius, .. } => {
            format!("{radius:.2}")
        }
    }
}
