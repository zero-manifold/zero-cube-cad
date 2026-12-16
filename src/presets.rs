//! UI layout presets and master theme preset definitions.

use serde::{Deserialize, Serialize};

use crate::icon_styles::IconStyle;
use crate::theme::ThemeMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpPanelSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutPreset {
    In3D,
    Sw3d,
    F3d,
    Os3d,
    Nx3d,
    B3d,
}

impl LayoutPreset {
    pub const ALL: [Self; 6] = [
        Self::In3D,
        Self::Sw3d,
        Self::F3d,
        Self::Os3d,
        Self::Nx3d,
        Self::B3d,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::In3D => "In3D",
            Self::Sw3d => "SW3D",
            Self::F3d => "F3D",
            Self::Os3d => "OS3D",
            Self::Nx3d => "NX3D",
            Self::B3d => "B3D",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::In3D => "In3D — Classic Ribbon",
            Self::Sw3d => "SW3D — CommandManager",
            Self::F3d => "F3D — Timeline Studio",
            Self::Os3d => "OS3D — Web Compact",
            Self::Nx3d => "NX3D — Resource Bar",
            Self::B3d => "B3D — Viewport-First",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::In3D => "Ribbon superior con pestañas arriba, Model Browser izquierdo y Properties flotante.",
            Self::Sw3d => "Menú clásico + pestañas debajo del Ribbon + barra Heads-up centrada en viewport.",
            Self::F3d => "Toolbar compacta, Properties ligero y Timeline paramétrico inferior destacado.",
            Self::Os3d => "Toolbar única plana de 1 fila, árbol dividido y barra de herramientas derecha.",
            Self::Nx3d => "Resource Bar vertical estrecha a la izquierda y filtros rápidos de selección.",
            Self::B3d => "Sin Ribbon grueso: barra lateral T en viewport, panel N y Outliner a la derecha.",
        }
    }

    pub fn op_panel_side(self) -> OpPanelSide {
        match self {
            Self::F3d | Self::B3d => OpPanelSide::Right,
            Self::In3D | Self::Sw3d | Self::Os3d | Self::Nx3d => OpPanelSide::Left,
        }
    }

    /// Unified solid operations (`F3D`, `OS3D`) group New/Join/Cut in one button;
    /// separated layouts (`In3D`, `SW3D`, `NX3D`, `B3D`) expose independent Additive and Cut buttons.
    pub fn uses_unified_solid_ops(self) -> bool {
        matches!(self, Self::F3d | Self::Os3d)
    }

    /// Structural layout bounds enforced by UI and headless layout tests.
    #[allow(dead_code)]
    pub const fn layout_spec(self) -> LayoutSpec {
        match self {
            Self::Os3d => LayoutSpec {
                has_top_ribbon: true,
                ribbon_max_h: 56.0,
                dock_max_w: 300.0,
                dock_on_right: false,
            },
            Self::B3d => LayoutSpec {
                has_top_ribbon: false,
                ribbon_max_h: 0.0,
                dock_max_w: 345.0,
                dock_on_right: true,
            },
            Self::In3D | Self::Sw3d | Self::F3d | Self::Nx3d => LayoutSpec {
                has_top_ribbon: true,
                ribbon_max_h: 112.0,
                dock_max_w: 300.0,
                dock_on_right: false,
            },
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct LayoutSpec {
    pub has_top_ribbon: bool,
    pub ribbon_max_h: f32,
    pub dock_max_w: f32,
    pub dock_on_right: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemePreset {
    #[default]
    ZeroCube,
    In3D,
    Sw3d,
    F3d,
    Os3d,
    Nx3d,
    B3d,
    Custom,
}

impl ThemePreset {
    pub const PRESETS: [Self; 7] = [
        Self::ZeroCube,
        Self::In3D,
        Self::Sw3d,
        Self::F3d,
        Self::Os3d,
        Self::Nx3d,
        Self::B3d,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ZeroCube => "ZeroCube",
            Self::In3D => "In3D",
            Self::Sw3d => "SW3D",
            Self::F3d => "F3D",
            Self::Os3d => "OS3D",
            Self::Nx3d => "NX3D",
            Self::B3d => "B3D",
            Self::Custom => "Personalizado",
        }
    }

    pub fn components(self) -> Option<(ThemeMode, LayoutPreset, IconStyle)> {
        match self {
            Self::ZeroCube => Some((ThemeMode::Dark, LayoutPreset::In3D, IconStyle::ZeroCube)),
            Self::In3D => Some((ThemeMode::Light, LayoutPreset::In3D, IconStyle::In3d)),
            Self::Sw3d => Some((ThemeMode::Light, LayoutPreset::Sw3d, IconStyle::Sw3d)),
            Self::F3d => Some((ThemeMode::Light, LayoutPreset::F3d, IconStyle::F3d)),
            Self::Os3d => Some((ThemeMode::Light, LayoutPreset::Os3d, IconStyle::Os3d)),
            Self::Nx3d => Some((ThemeMode::Midnight, LayoutPreset::Nx3d, IconStyle::Nx3d)),
            Self::B3d => Some((ThemeMode::Dark, LayoutPreset::B3d, IconStyle::B3d)),
            Self::Custom => None,
        }
    }

    pub fn detect(theme: ThemeMode, layout: LayoutPreset, icons: IconStyle) -> Self {
        for preset in Self::PRESETS {
            if preset.components() == Some((theme, layout, icons)) {
                return preset;
            }
        }
        Self::Custom
    }
}
