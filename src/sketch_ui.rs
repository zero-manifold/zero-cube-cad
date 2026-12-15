//! Interactive 2D Sketch Workspace (`F37-F40`): plane alignment, tools + snaps, semantic glyphs, and live dimensions.

use crate::camera::OrbitCamera;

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
    pub(crate) fn snap_point(&self, raw: [f64; 2]) -> ([f64; 2], Option<ConstraintGlyph>) {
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
}

pub use crate::sketch_canvas::draw_sketch_hud_and_canvas;
pub use crate::sketch_planes::draw_reference_planes_3d;

pub(crate) fn line_intersection_2d(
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
