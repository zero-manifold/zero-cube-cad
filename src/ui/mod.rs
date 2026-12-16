//! Parametric CAD UI chrome for `zero-cube-cad` (`F11-F20`).

mod agentic_dock;
mod b3d_dock;
mod browser;
mod overlays;
mod properties;
mod ribbon;
mod ribbon_export;
mod ribbon_model3d;
mod ribbon_presets;
mod ribbon_sketch;
mod ribbon_sw3d;
mod ribbon_widgets;
mod top_chrome;

#[cfg(test)]
mod layout_tests;

pub use agentic_dock::draw_agentic_dock;
pub use browser::draw_model_browser;
pub use overlays::{
    draw_bottom_timeline, draw_radial_pie_menu, draw_t_toolbar, draw_viewport_overlays,
};
pub use properties::draw_properties_panel;
pub use top_chrome::draw_top_chrome;

use serde::{Deserialize, Serialize};

use crate::navigation::{NavigationScheme, UnitSystem};
use crate::preferences::{LayoutPreset, PreferencesTab};
use crate::theme::ThemeMode;
use crate::timeline::TimelineState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopWorkspace {
    Design,
    Assembly,
    Drawing,
    Render,
    Simulation,
    Animation,
    Manufacturing,
}

impl TopWorkspace {
    pub const ALL: [Self; 7] = [
        Self::Design,
        Self::Assembly,
        Self::Drawing,
        Self::Render,
        Self::Simulation,
        Self::Animation,
        Self::Manufacturing,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Design => "Diseño",
            Self::Assembly => "Ensamble",
            Self::Drawing => "Dibujo",
            Self::Render => "Render",
            Self::Simulation => "Simulación",
            Self::Animation => "Animación",
            Self::Manufacturing => "Fabricación",
        }
    }

    pub fn from_workspace(ws: WorkspaceKind) -> Self {
        match ws {
            WorkspaceKind::Assembly => Self::Assembly,
            WorkspaceKind::Drawing => Self::Drawing,
            WorkspaceKind::Render => Self::Render,
            WorkspaceKind::Simulation => Self::Simulation,
            WorkspaceKind::Animation => Self::Animation,
            WorkspaceKind::Am | WorkspaceKind::Cam | WorkspaceKind::Electrical => {
                Self::Manufacturing
            }
            WorkspaceKind::Sketch
            | WorkspaceKind::Model3D
            | WorkspaceKind::Surfaces
            | WorkspaceKind::SheetMetal
            | WorkspaceKind::StructuresWeld
            | WorkspaceKind::Mesh => Self::Design,
        }
    }

    pub fn sub_workspaces(self) -> &'static [WorkspaceKind] {
        match self {
            Self::Design => &[
                WorkspaceKind::Model3D,
                WorkspaceKind::Sketch,
                WorkspaceKind::Surfaces,
                WorkspaceKind::SheetMetal,
                WorkspaceKind::StructuresWeld,
                WorkspaceKind::Mesh,
            ],
            Self::Assembly => &[WorkspaceKind::Assembly],
            Self::Drawing => &[WorkspaceKind::Drawing],
            Self::Render => &[WorkspaceKind::Render],
            Self::Simulation => &[WorkspaceKind::Simulation],
            Self::Animation => &[WorkspaceKind::Animation],
            Self::Manufacturing => &[
                WorkspaceKind::Am,
                WorkspaceKind::Cam,
                WorkspaceKind::Electrical,
            ],
        }
    }

    pub fn default_workspace(self) -> WorkspaceKind {
        self.sub_workspaces()[0]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderEnvPreset {
    Studio,
    Outdoor,
    Darkroom,
    Warm,
}

impl RenderEnvPreset {
    pub const ALL: [Self; 4] = [Self::Studio, Self::Outdoor, Self::Darkroom, Self::Warm];

    pub fn label(self) -> &'static str {
        match self {
            Self::Studio => "Estudio",
            Self::Outdoor => "Exterior",
            Self::Darkroom => "Oscuro",
            Self::Warm => "Cálido",
        }
    }

    pub fn env_rgb(self) -> [f32; 3] {
        match self {
            Self::Studio => [0.88, 0.92, 0.98],
            Self::Outdoor => [0.72, 0.86, 1.00],
            Self::Darkroom => [0.38, 0.42, 0.52],
            Self::Warm => [1.00, 0.86, 0.70],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderSettings {
    pub exposure: f32,
    pub metallic: f32,
    pub roughness: f32,
    pub ao_strength: f32,
    pub rim_strength: f32,
    pub env_preset: RenderEnvPreset,
    pub show_edges: bool,
    pub show_grid: bool,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            exposure: 1.05,
            metallic: 0.35,
            roughness: 0.32,
            ao_strength: 0.35,
            rim_strength: 0.40,
            env_preset: RenderEnvPreset::Studio,
            show_edges: false,
            show_grid: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceKind {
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
    Simulation,
    Animation,
}

impl WorkspaceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sketch => "Croquis",
            Self::Model3D => "Sólido",
            Self::Assembly => "Ensamblaje",
            Self::Surfaces => "Superficies",
            Self::SheetMetal => "Chapa",
            Self::StructuresWeld => "Estructuras",
            Self::Mesh => "Malla",
            Self::Am => "AM (3D Print)",
            Self::Cam => "CAM",
            Self::Electrical => "Electrical",
            Self::Drawing => "Dibujo",
            Self::Render => "Render",
            Self::Simulation => "Simulación",
            Self::Animation => "Animación",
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
    pub theme_preset: crate::preferences::ThemePreset,
    pub icon_style: crate::icons::IconStyle,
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
    pub show_origin: bool,
    pub show_agentic: bool,
    pub agentic_prompt: String,
    pub agentic_active_tool: usize,
    pub agentic_logs: Vec<String>,
    pub render_settings: RenderSettings,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            workspace: WorkspaceKind::Model3D,
            material: MaterialKind::Aluminum6061,
            theme_mode: ThemeMode::Dark,
            theme_preset: crate::preferences::ThemePreset::ZeroCube,
            icon_style: crate::icons::IconStyle::ZeroCube,
            zen_mode: false,
            show_properties: false,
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
            active_entity_id: None,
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
            show_origin: true,
            show_agentic: false,
            agentic_prompt: String::new(),
            agentic_active_tool: 1,
            agentic_logs: vec![
                "> zc_mcp ready (proto 0.2)".to_string(),
                "< esperando instrucciones...".to_string(),
            ],
            render_settings: RenderSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UiActions {
    pub rebuild_active: bool,
    pub theme_changed: bool,
    pub undo_requested: bool,
    pub redo_requested: bool,
    pub save_requested: bool,
    pub load_requested: bool,
    pub open_extrude: bool,
    pub open_extrude_cut: bool,
    pub open_revolve: bool,
    pub open_revolve_cut: bool,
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
    pub assembly_insert: bool,
    pub drill_hole: bool,
    pub measure_solid: bool,
    pub sheet_unfold: bool,
    pub build_frame: bool,
    pub slice_brep: bool,
    pub analyze_draft: bool,
    pub generate_gcode: bool,
    pub export_dxf: bool,
}
