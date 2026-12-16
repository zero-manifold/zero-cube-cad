//! Wire protocol types matching `zero-cube-core`'s `zc-protocol`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const PROTOCOL_VERSION: &str = "0.2";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SketchConstraintSpec {
    FixedPoint { point: usize, x: f64, y: f64 },
    Horizontal { line: usize },
    Vertical { line: usize },
    Distance { p1: usize, p2: usize, value: f64 },
    EqualLength { l1: usize, l2: usize },
    Coincident { p1: usize, p2: usize },
    Parallel { l1: usize, l2: usize },
    Perpendicular { l1: usize, l2: usize },
    Angle { l1: usize, l2: usize, radians: f64 },
    DistanceX { p1: usize, p2: usize, value: f64 },
    DistanceY { p1: usize, p2: usize, value: f64 },
    PointOnLine { point: usize, line: usize },
    SymmetricPoints { p1: usize, p2: usize, center: usize },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BooleanOpKind {
    Union,
    Cut,
    Intersect,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct BoxOperand {
    pub origin: [f64; 3],
    pub size: [f64; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Request {
    pub id: u64,
    pub command: Command,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    Ping,
    CreateBox {
        width: f64,
        height: f64,
        depth: f64,
    },
    CreateCylinder {
        radius: f64,
        height: f64,
        segments: u32,
    },
    CreateSphere {
        radius: f64,
        rings: u32,
        sectors: u32,
    },
    CreateCone {
        bottom_radius: f64,
        top_radius: f64,
        height: f64,
        segments: u32,
    },
    ExtrudeProfile {
        points: Vec<[f64; 2]>,
        distance: f64,
        symmetric: bool,
        #[serde(default)]
        operation: Option<String>,
    },
    RevolveProfile {
        points: Vec<[f64; 2]>,
        axis: String,
        angle_radians: f64,
        segments: u32,
    },
    SolveSketch {
        points: Vec<[f64; 2]>,
        lines: Vec<[usize; 2]>,
        constraints: Vec<SketchConstraintSpec>,
        max_iters: u32,
        tol: f64,
    },
    BooleanBoxes {
        op: BooleanOpKind,
        a: BoxOperand,
        b: BoxOperand,
    },
    ChamferBox {
        width: f64,
        height: f64,
        depth: f64,
        edge_indices: Vec<usize>,
        distance: f64,
        angle_deg: f64,
    },
    FilletBox {
        width: f64,
        height: f64,
        depth: f64,
        edge_indices: Vec<usize>,
        radius: f64,
        segments: u32,
    },
    ShellBox {
        width: f64,
        height: f64,
        depth: f64,
        open_face_indices: Vec<usize>,
        thickness: f64,
    },
    PatternBox {
        width: f64,
        height: f64,
        depth: f64,
        circular: bool,
        count1: u32,
        spacing1: f64,
        count2: u32,
        spacing2: f64,
        total_angle_deg: f64,
    },
    ExportStep {
        name: String,
        width: f64,
        height: f64,
        depth: f64,
        material: Option<String>,
        density_kg_m3: Option<f64>,
        placement: [f64; 3],
    },
    ImportStep {
        step_text: String,
    },
    ExportMesh {
        name: String,
        width: f64,
        height: f64,
        depth: f64,
        format: String,
    },
    FieldPatternBox {
        width: f64,
        height: f64,
        depth: f64,
        counts: [u32; 3],
        spacing: [f64; 3],
        field_kind: String,
        min_scale: f64,
        max_scale: f64,
        threshold: f64,
    },
    ProjectHlrBox {
        width: f64,
        height: f64,
        depth: f64,
        view: String,
    },
    CheckPrintabilityBox {
        width: f64,
        height: f64,
        depth: f64,
        min_wall_mm: f64,
    },
    CreateTorus {
        major_radius: f64,
        minor_radius: f64,
        rings: u32,
        sectors: u32,
    },
    #[serde(rename = "create_bspline_patch")]
    CreateBSplinePatch {
        degree_u: usize,
        degree_v: usize,
        knots_u: Vec<f64>,
        knots_v: Vec<f64>,
        control_points: Vec<Vec<[f64; 3]>>,
        u_samples: u32,
        v_samples: u32,
    },
    RunCadScript {
        script_json: String,
    },
    IntersectSurfaces {
        radius_a: f64,
        radius_b: f64,
        z_offset: f64,
        step_size: f64,
    },
    ChamferActive {
        edge_indices: Vec<usize>,
        distance: f64,
        angle_deg: f64,
    },
    FilletActive {
        edge_indices: Vec<usize>,
        radius: f64,
        segments: u32,
    },
    ShellActive {
        open_face_indices: Vec<usize>,
        thickness: f64,
    },
    SketchOp2D {
        op: String,
        segments: Vec<[f64; 4]>,
        param: f64,
        vec_a: [f64; 2],
        vec_b: [f64; 2],
        count: usize,
    },
    MeasureSolid {
        density_g_cm3: f64,
    },
    DrillHole {
        diameter: f64,
        depth: f64,
        center_xy: [f64; 2],
        head_dia: Option<f64>,
        head_depth: Option<f64>,
    },
    SheetUnfold {
        leg_a: f64,
        leg_b: f64,
        thickness: f64,
        inner_radius: f64,
        bend_angle_deg: f64,
        k_factor: f64,
    },
    BuildFrame {
        section_kind: String,
        size: f64,
        wall: f64,
        length_mm: f64,
    },
    AnalyzeDraft {
        min_draft_deg: f64,
    },
    GenerateGcode {
        profile_points: Vec<[f64; 2]>,
        total_depth: f64,
        step_down: f64,
        feed_mm_min: f64,
    },
    ExportDxf {
        width: f64,
        height: f64,
        depth: f64,
        view: String,
    },
    SliceBrep {
        layer_height_mm: f64,
        nozzle_dia_mm: f64,
        wall_count: u8,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Response {
    pub id: u64,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Outcome {
    Ok { payload: CorePayload },
    Err { error: CoreError },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CorePayload {
    Pong {
        protocol_version: String,
        core_version: String,
    },
    Mesh(MeshData),
    SketchSolved {
        points: Vec<[f64; 2]>,
        dof: usize,
        converged: bool,
        max_residual: f64,
    },
    BooleanMesh {
        mesh: Option<MeshData>,
        contact_points: usize,
        contact_segments: usize,
    },
    StepText {
        step_text: String,
    },
    ExportedMesh {
        format: String,
        content: String,
        watertight: bool,
        slivers_removed: usize,
    },
    HlrProjection {
        view: String,
        visible: Vec<[f64; 4]>,
        hidden: Vec<[f64; 4]>,
    },
    Printability {
        printable: bool,
        watertight: bool,
        min_dim_mm: f64,
        overhang_faces: usize,
        warnings: Vec<String>,
    },
    CadReport {
        steps_executed: usize,
        volume_mm3: f64,
        mass_g: f64,
        construction_points: usize,
        step_bytes: usize,
        #[serde(default)]
        exported_files: Vec<String>,
    },
    SsiCurves {
        curves: Vec<Vec<[f64; 3]>>,
        max_residual: f64,
    },
    SketchSegments {
        segments: Vec<[f64; 4]>,
    },
    MassProps {
        volume_mm3: f64,
        surface_area_mm2: f64,
        mass_g: f64,
        centroid_mm: [f64; 3],
    },
    SheetUnfold {
        bend_allowance_mm: f64,
        bend_deduction_mm: f64,
        flat_length_mm: f64,
        mesh: Box<MeshData>,
    },
    DraftReport {
        positive_tris: usize,
        marginal_tris: usize,
        undercut_tris: usize,
    },
    TextOutput {
        format: String,
        content: String,
    },
    AmSliceSummary {
        total_layers: usize,
        total_arcs: usize,
        z_min: f64,
        z_max: f64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub edge_lines: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidRequest,
    InvalidGeometry,
    KernelError,
}

#[derive(Debug, Clone, Error, Serialize, Deserialize, PartialEq, Eq)]
#[error("{message}")]
pub struct CoreError {
    pub code: ErrorCode,
    pub message: String,
}
