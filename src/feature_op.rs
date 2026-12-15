//! Interactive 3D feature gizmos, floating numeric HUD (`F45`), and contextual Property Panel with live ghost preview (`F46`).

use std::sync::Arc;

use eframe::egui::Pos2;
use glam::Vec3;

use crate::feature_gizmo::EXTRUDE_STEPS;
use crate::sketch_ui::SketchState;
use crate::viewport::GhostMeshData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureOpKind {
    Extrude,
    Revolve,
}

impl FeatureOpKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Extrude => "Extrude",
            Self::Revolve => "Revolve",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtrudeDir {
    Positive,
    Negative,
    Symmetric,
}

impl ExtrudeDir {
    pub fn label(self) -> &'static str {
        match self {
            Self::Positive => "Positive",
            Self::Negative => "Negative",
            Self::Symmetric => "Symmetric",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanMode {
    NewSolid,
    Join,
    Cut,
}

impl BooleanMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::NewSolid => "New Solid",
            Self::Join => "Join",
            Self::Cut => "Cut",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeaturePanelAction {
    None,
    Confirm,
    Cancel,
}

#[derive(Debug, Clone)]
pub struct ActiveFeatureOp {
    pub kind: FeatureOpKind,
    pub target_entity_id: u64,
    pub target_name: String,
    pub origin: Vec3,
    pub normal: Vec3,
    pub axis_origin: Vec3,
    pub axis_dir: Vec3,
    pub profile_2d: Vec<[f32; 2]>,
    pub distance: f64,
    pub angle_deg: f64,
    pub direction: ExtrudeDir,
    pub operation: BooleanMode,
    pub dragging: bool,
    pub drag_start_px: Pos2,
    pub drag_start_val: f64,
    pub step_idx: usize,
    pub active_step: f64,
    pub numeric_buffer: String,
}

#[derive(Default)]
pub struct FeatureOpState {
    pub active: Option<ActiveFeatureOp>,
    pub ghost_version: u64,
    pub ghost_mesh: Option<Arc<GhostMeshData>>,
}

impl FeatureOpState {
    pub fn is_open(&self) -> bool {
        self.active.is_some()
    }

    pub fn open_extrude(
        &mut self,
        target_entity_id: u64,
        target_name: impl Into<String>,
        sketch: &SketchState,
    ) {
        self.open_extrude_with_mode(target_entity_id, target_name, sketch, BooleanMode::NewSolid);
    }

    pub fn open_extrude_with_mode(
        &mut self,
        target_entity_id: u64,
        target_name: impl Into<String>,
        sketch: &SketchState,
        operation: BooleanMode,
    ) {
        let profile_2d = extract_profile_2d(sketch);
        self.active = Some(ActiveFeatureOp {
            kind: FeatureOpKind::Extrude,
            target_entity_id,
            target_name: target_name.into(),
            origin: Vec3::ZERO,
            normal: Vec3::Z,
            axis_origin: Vec3::ZERO,
            axis_dir: Vec3::Y,
            profile_2d,
            distance: 20.0,
            angle_deg: 360.0,
            direction: ExtrudeDir::Positive,
            operation,
            dragging: false,
            drag_start_px: Pos2::ZERO,
            drag_start_val: 20.0,
            step_idx: 3,
            active_step: EXTRUDE_STEPS[3],
            numeric_buffer: String::new(),
        });
        self.rebuild_ghost();
    }

    pub fn open_revolve(
        &mut self,
        target_entity_id: u64,
        target_name: impl Into<String>,
        sketch: &SketchState,
    ) {
        self.open_revolve_with_mode(target_entity_id, target_name, sketch, BooleanMode::NewSolid);
    }

    pub fn open_revolve_with_mode(
        &mut self,
        target_entity_id: u64,
        target_name: impl Into<String>,
        sketch: &SketchState,
        operation: BooleanMode,
    ) {
        let profile_2d = extract_revolve_profile_2d(sketch);
        self.active = Some(ActiveFeatureOp {
            kind: FeatureOpKind::Revolve,
            target_entity_id,
            target_name: target_name.into(),
            origin: Vec3::new(10.0, 0.0, 0.0),
            normal: Vec3::Z,
            axis_origin: Vec3::ZERO,
            axis_dir: Vec3::Y,
            profile_2d,
            distance: 20.0,
            angle_deg: 270.0,
            direction: ExtrudeDir::Positive,
            operation,
            dragging: false,
            drag_start_px: Pos2::ZERO,
            drag_start_val: 270.0,
            step_idx: 3,
            active_step: 5.0,
            numeric_buffer: String::new(),
        });
        self.rebuild_ghost();
    }

    pub fn close(&mut self) {
        self.active = None;
        self.ghost_mesh = None;
    }

    /// Autocloses the contextual Property Panel and clears ghost preview if the target entity was deleted (`F46`).
    pub fn sync_entity_alive(&mut self, active_entity_id: Option<u64>) {
        let Some(op) = &self.active else {
            return;
        };
        if active_entity_id != Some(op.target_entity_id) {
            self.close();
        }
    }

    pub fn rebuild_ghost(&mut self) {
        let Some(op) = &self.active else {
            self.ghost_mesh = None;
            return;
        };
        let mesh = match op.kind {
            FeatureOpKind::Extrude => {
                build_extrude_ghost(&op.profile_2d, op.distance, op.direction)
            }
            FeatureOpKind::Revolve => build_revolve_ghost(&op.profile_2d, op.angle_deg),
        };
        let (color, edge_color) = match op.operation {
            BooleanMode::Cut => ([0.95, 0.30, 0.25, 0.38], [1.0, 0.45, 0.38]),
            BooleanMode::NewSolid | BooleanMode::Join => {
                ([0.20, 0.72, 0.98, 0.34], [0.42, 0.86, 1.0])
            }
        };
        self.ghost_version = self.ghost_version.wrapping_add(1).max(1);
        self.ghost_mesh = Some(Arc::new(GhostMeshData {
            mesh,
            color,
            edge_color,
        }));
    }
}

/// Draws the 3D interactive gizmo + floating cursor HUD (`F45`). Returns `true` if pointer is interacting with the gizmo.
pub use crate::feature_gizmo::draw_feature_gizmo;
pub use crate::feature_panel::draw_feature_property_panel;

use crate::feature_ghost::{
    build_extrude_ghost, build_revolve_ghost, extract_profile_2d, extract_revolve_profile_2d,
};
#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature_gizmo::parse_decimal;

    #[test]
    fn autoclose_when_target_entity_deleted() {
        let sketch = SketchState::default();
        let mut state = FeatureOpState::default();
        state.open_extrude(42, "Box1", &sketch);
        assert!(state.is_open());
        assert!(state.ghost_mesh.is_some());

        state.sync_entity_alive(Some(42));
        assert!(state.is_open());

        state.sync_entity_alive(None);
        assert!(!state.is_open());
        assert!(state.ghost_mesh.is_none());
    }

    #[test]
    fn extrude_and_revolve_ghost_meshes_have_geometry() {
        let profile = vec![[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]];
        let ext = build_extrude_ghost(&profile, 15.0, ExtrudeDir::Symmetric);
        assert!(!ext.positions.is_empty());
        assert!(!ext.indices.is_empty());
        assert!(!ext.edge_lines.is_empty());

        let rev_profile = vec![[8.0, -4.0], [14.0, -4.0], [14.0, 4.0], [8.0, 4.0]];
        let rev = build_revolve_ghost(&rev_profile, 180.0);
        assert!(!rev.positions.is_empty());
        assert!(!rev.indices.is_empty());
        assert!(!rev.edge_lines.is_empty());
    }

    #[test]
    fn parse_decimal_supports_comma_and_dot() {
        assert_eq!(parse_decimal("12,5"), Some(12.5));
        assert_eq!(parse_decimal("-3.25"), Some(-3.25));
        assert_eq!(parse_decimal(""), None);
    }
}
