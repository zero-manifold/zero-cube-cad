//! Parametric Timeline & Historical Rollback (`F51–F52`).

use serde::{Deserialize, Serialize};

use crate::ui::PrimitiveKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureStatus {
    Active,
    Suppressed,
    RolledBack,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TimelineFeatureKind {
    Sketch {
        plane: String,
        width: f64,
        height: f64,
    },
    Primitive {
        primitive: PrimitiveKind,
        width: f64,
        height: f64,
        depth: f64,
        radius: f64,
        top_radius: f64,
        segments: u32,
        rings: u32,
    },
    Extrude {
        distance: f64,
        symmetric: bool,
    },
    Revolve {
        angle_deg: f64,
    },
}

impl TimelineFeatureKind {
    pub fn short_tag(&self) -> &'static str {
        match self {
            Self::Sketch { .. } => "Sketch",
            Self::Primitive { primitive, .. } => primitive.short_label(),
            Self::Extrude { .. } => "Extrude",
            Self::Revolve { .. } => "Revolve",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineFeature {
    pub id: u64,
    pub name: String,
    pub suppressed: bool,
    pub kind: TimelineFeatureKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveBuildParams {
    pub primitive: PrimitiveKind,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub radius: f64,
    pub top_radius: f64,
    pub segments: u32,
    pub rings: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineSnapshot {
    pub features: Vec<TimelineFeature>,
    pub rollback_index: usize,
    pub selected_id: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct TimelineState {
    pub features: Vec<TimelineFeature>,
    pub rollback_index: usize,
    pub selected_id: Option<u64>,
    pub next_id: u64,
}

impl Default for TimelineState {
    fn default() -> Self {
        let features = vec![
            TimelineFeature {
                id: 1,
                name: "Sketch1".to_string(),
                suppressed: false,
                kind: TimelineFeatureKind::Sketch {
                    plane: "XY".to_string(),
                    width: 20.0,
                    height: 15.0,
                },
            },
            TimelineFeature {
                id: 2,
                name: "Extrude1".to_string(),
                suppressed: false,
                kind: TimelineFeatureKind::Extrude {
                    distance: 10.0,
                    symmetric: false,
                },
            },
        ];
        Self {
            rollback_index: features.len(),
            selected_id: Some(2),
            next_id: 3,
            features,
        }
    }
}

impl TimelineState {
    pub fn to_snapshot(&self) -> TimelineSnapshot {
        TimelineSnapshot {
            features: self.features.clone(),
            rollback_index: self.rollback_index,
            selected_id: self.selected_id,
        }
    }

    pub fn apply_snapshot(&mut self, snap: Option<&TimelineSnapshot>) {
        if let Some(s) = snap {
            self.features = s.features.clone();
            self.rollback_index = s.rollback_index.min(self.features.len());
            self.selected_id = s.selected_id;
            self.next_id = self.features.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        }
    }

    pub fn status_of(&self, index: usize) -> FeatureStatus {
        if index >= self.rollback_index {
            FeatureStatus::RolledBack
        } else if self
            .features
            .get(index)
            .is_some_and(|feature| feature.suppressed)
        {
            FeatureStatus::Suppressed
        } else {
            FeatureStatus::Active
        }
    }

    pub fn set_rollback(&mut self, index: usize) {
        self.rollback_index = index.min(self.features.len());
    }

    pub fn step_back(&mut self) {
        self.rollback_index = self.rollback_index.saturating_sub(1);
    }

    pub fn step_forward(&mut self) {
        if self.rollback_index < self.features.len() {
            self.rollback_index += 1;
        }
    }

    pub fn roll_to_end(&mut self) {
        self.rollback_index = self.features.len();
    }

    pub fn toggle_suppress(&mut self, id: u64) {
        if let Some(f) = self.features.iter_mut().find(|f| f.id == id) {
            f.suppressed = !f.suppressed;
        }
    }

    pub fn add_feature(&mut self, name: impl Into<String>, kind: TimelineFeatureKind) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let insert_at = self.rollback_index.min(self.features.len());
        self.features.insert(
            insert_at,
            TimelineFeature {
                id,
                name: name.into(),
                suppressed: false,
                kind,
            },
        );
        self.rollback_index = insert_at + 1;
        self.selected_id = Some(id);
        id
    }

    /// Evaluates active features up to `rollback_index` (skipping suppressed ones)
    /// into effective build parameters for the B-Rep sidecar.
    pub fn evaluate_active_params(&self) -> Option<ActiveBuildParams> {
        let mut params = ActiveBuildParams {
            primitive: PrimitiveKind::Box,
            width: 20.0,
            height: 15.0,
            depth: 10.0,
            radius: 10.0,
            top_radius: 4.0,
            segments: 32,
            rings: 16,
        };
        let mut any_active = false;
        let limit = self.rollback_index.min(self.features.len());
        for feature in &self.features[..limit] {
            if feature.suppressed {
                continue;
            }
            any_active = true;
            match &feature.kind {
                TimelineFeatureKind::Sketch { width, height, .. } => {
                    params.width = width.max(0.1);
                    params.height = height.max(0.1);
                }
                TimelineFeatureKind::Primitive {
                    primitive,
                    width,
                    height,
                    depth,
                    radius,
                    top_radius,
                    segments,
                    rings,
                } => {
                    params.primitive = *primitive;
                    params.width = *width;
                    params.height = *height;
                    params.depth = *depth;
                    params.radius = *radius;
                    params.top_radius = *top_radius;
                    params.segments = *segments;
                    params.rings = *rings;
                }
                TimelineFeatureKind::Extrude { distance, .. } => {
                    params.primitive = PrimitiveKind::Box;
                    params.depth = distance.abs().max(0.1);
                }
                TimelineFeatureKind::Revolve { .. } => {
                    params.primitive = PrimitiveKind::Cylinder;
                }
            }
        }
        any_active.then_some(params)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_distinguishes_suppressed_from_rolled_back() {
        let mut tl = TimelineState::default();
        tl.add_feature(
            "Revolve2",
            TimelineFeatureKind::Revolve { angle_deg: 180.0 },
        );
        tl.toggle_suppress(1);
        tl.set_rollback(2);

        assert_eq!(tl.status_of(0), FeatureStatus::Suppressed);
        assert_eq!(tl.status_of(1), FeatureStatus::Active);
        assert_eq!(tl.status_of(2), FeatureStatus::RolledBack);
    }

    #[test]
    fn historical_edit_rebuilds_active_params_at_rollback() {
        let mut tl = TimelineState::default();
        tl.add_feature(
            "Revolve2",
            TimelineFeatureKind::Revolve { angle_deg: 360.0 },
        );
        // Roll back before Revolve2 and edit Sketch1 width
        tl.set_rollback(2);
        if let TimelineFeatureKind::Sketch { width, .. } = &mut tl.features[0].kind {
            *width = 42.0;
        }
        let params = tl.evaluate_active_params().expect("active params");
        assert_eq!(params.primitive, PrimitiveKind::Box);
        assert!((params.width - 42.0).abs() < 1e-9);

        // Roll forward to end: Revolve2 becomes active again
        tl.roll_to_end();
        let params_end = tl.evaluate_active_params().expect("active params");
        assert_eq!(params_end.primitive, PrimitiveKind::Cylinder);
        assert!((params_end.width - 42.0).abs() < 1e-9);
    }
}
