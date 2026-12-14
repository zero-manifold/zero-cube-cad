//! Parametric CAD UI chrome for `zero-cube-cad` (`F11-F20`).

mod browser;
mod overlays;
mod properties;
mod ribbon;
mod ribbon_export;
mod ribbon_model3d;
mod ribbon_sketch;

pub use browser::draw_model_browser;
pub use overlays::{
    draw_bottom_timeline, draw_radial_pie_menu, draw_t_toolbar, draw_viewport_overlays,
};
pub use properties::draw_properties_panel;
pub use ribbon::draw_top_chrome;

use serde::{Deserialize, Serialize};

use crate::navigation::{NavigationScheme, UnitSystem};
use crate::preferences::{LayoutPreset, PreferencesTab};
use crate::theme::ThemeMode;
use crate::timeline::TimelineState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceKind {
    Agentic,
    Sketch,
    Model3D,
    Assembly,
    Surfaces,
    SheetMetal,
    StructuresWeld,
    Mesh,
    Am,
    Cam,
    Electrical,
    Drawing,
    Render,
}

impl WorkspaceKind {
    pub const ALL: [Self; 13] = [
        Self::Agentic,
        Self::Sketch,
        Self::Model3D,
        Self::Assembly,
        Self::Surfaces,
        Self::SheetMetal,
        Self::StructuresWeld,
        Self::Mesh,
        Self::Am,
        Self::Cam,
        Self::Electrical,
        Self::Drawing,
        Self::Render,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Agentic => "Agentic",
            Self::Sketch => "Croquis",
            Self::Model3D => "Operaciones",
            Self::Assembly => "Ensamblaje",
            Self::Surfaces => "Superficies",
            Self::SheetMetal => "Chapa",
            Self::StructuresWeld => "Estructuras",
            Self::Mesh => "Mesh",
            Self::Am => "AM (3D Print)",
            Self::Cam => "CAM",
            Self::Electrical => "Electrical",
            Self::Drawing => "Drawing",
            Self::Render => "Render",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialKind {
    Aluminum6061,
    PlaMatte,
    Steel1045,
}

impl MaterialKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Aluminum6061 => "Aluminum 6061",
            Self::PlaMatte => "PLA Matte (AM)",
            Self::Steel1045 => "Steel 1045",
        }
    }

    /// Viewport `[r, g, b, specular_strength]` material shading parameters (`F57`).
    pub fn viewport_color(self) -> [f32; 4] {
        match self {
            Self::Aluminum6061 => [0.76, 0.80, 0.85, 0.45],
            Self::PlaMatte => [0.22, 0.68, 0.92, 0.08],
            Self::Steel1045 => [0.50, 0.53, 0.58, 0.65],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrimitiveKind {
    Box,
    Cylinder,
    Sphere,
    Cone,
}

impl PrimitiveKind {
    pub const ALL: [Self; 4] = [Self::Box, Self::Cylinder, Self::Sphere, Self::Cone];

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Box => "Box",
            Self::Cylinder => "Cylinder",
            Self::Sphere => "Sphere",
            Self::Cone => "Cone",
        }
    }

    pub fn node_name(self) -> &'static str {
        match self {
            Self::Box => "Box1",
            Self::Cylinder => "Cylinder1",
            Self::Sphere => "Sphere1",
            Self::Cone => "Cone1",
        }
    }
}

pub struct UiState {
    pub workspace: WorkspaceKind,
    pub material: MaterialKind,
    pub theme_mode: ThemeMode,
    pub zen_mode: bool,
    pub show_properties: bool,
    pub tree_filter: String,
    pub primitive: PrimitiveKind,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub radius: f64,
    pub top_radius: f64,
    pub segments: u32,
    pub rings: u32,
    pub project_path: String,
    pub can_undo: bool,
    pub can_redo: bool,
    pub layout_preset: LayoutPreset,
    pub show_preferences: bool,
    pub prefs_tab: PreferencesTab,
    pub prefs_search: String,
    pub show_t_toolbar: bool,
    pub show_viewcube: bool,
    pub show_timeline: bool,
    pub language: String,
    pub units: String,
    pub unit_system: UnitSystem,
    pub navigation_scheme: NavigationScheme,
    pub invert_zoom: bool,
    pub ui_scale: f32,
    pub accent_follows_tab: bool,
    pub agentic_auto_validate_am: bool,
    pub autosave_enabled: bool,
    pub active_entity_id: Option<u64>,
    pub feature_op_open: bool,
    pub timeline: TimelineState,
    pub picked_label: Option<String>,
    pub selected_edge_index: Option<usize>,
    pub chamfer_distance: f64,
    pub chamfer_angle: f64,
    pub fillet_radius: f64,
    pub shell_thickness: f64,
    pub pattern_count: u32,
    pub pattern_spacing: f64,
    pub pattern_circular: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            workspace: WorkspaceKind::Model3D,
            material: MaterialKind::Aluminum6061,
            theme_mode: ThemeMode::Dark,
            zen_mode: false,
            show_properties: true,
            tree_filter: String::new(),
            primitive: PrimitiveKind::Box,
            width: 20.0,
            height: 15.0,
            depth: 10.0,
            radius: 10.0,
            top_radius: 4.0,
            segments: 32,
            rings: 16,
            project_path: "Part1.zcc".to_string(),
            can_undo: false,
            can_redo: false,
            layout_preset: LayoutPreset::In3D,
            show_preferences: false,
            prefs_tab: PreferencesTab::Layout,
            prefs_search: String::new(),
            show_t_toolbar: true,
            show_viewcube: true,
            show_timeline: true,
            language: "Español".to_string(),
            units: "mm".to_string(),
            unit_system: UnitSystem::Mmgs,
            navigation_scheme: NavigationScheme::Cad,
            invert_zoom: false,
            ui_scale: 1.0,
            accent_follows_tab: true,
            agentic_auto_validate_am: true,
            autosave_enabled: false,
            active_entity_id: Some(1),
            feature_op_open: false,
            timeline: TimelineState::default(),
            picked_label: None,
            selected_edge_index: None,
            chamfer_distance: 2.0,
            chamfer_angle: 45.0,
            fillet_radius: 2.0,
            shell_thickness: 1.5,
            pattern_count: 3,
            pattern_spacing: 25.0,
            pattern_circular: false,
        }
    }
}

pub struct UiActions {
    pub rebuild_active: bool,
    pub theme_changed: bool,
    pub undo_requested: bool,
    pub redo_requested: bool,
    pub save_requested: bool,
    pub load_requested: bool,
    pub open_extrude: bool,
    pub open_revolve: bool,
    pub delete_entity: bool,
    pub timeline_changed: bool,
    pub apply_chamfer: bool,
    pub apply_fillet: bool,
    pub apply_shell: bool,
    pub apply_pattern: bool,
    pub export_step: bool,
    pub import_step: bool,
    pub export_stl: bool,
    pub export_3mf: bool,
    pub apply_field_lattice: bool,
    pub project_hlr: bool,
    pub check_printability: bool,
    pub create_torus: bool,
    pub create_bspline_patch: bool,
    pub run_ssi: bool,
    pub finish_sketch: bool,
}
