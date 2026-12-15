//! Sketch modification, pattern, and constraint helpers on `SketchState`.

use crate::sketch_ui::{line_intersection_2d, ConstraintGlyph, SketchShape, SketchState};

impl SketchState {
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
