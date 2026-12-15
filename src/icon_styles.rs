//! Visual icon style palettes for CAD toolbar rendering.

use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IconStyle {
    #[default]
    ZeroCube,
    In3d,
    Sw3d,
    F3d,
    Os3d,
    Nx3d,
    B3d,
}

impl IconStyle {
    pub const ALL: [Self; 7] = [
        Self::ZeroCube,
        Self::In3d,
        Self::Sw3d,
        Self::F3d,
        Self::Os3d,
        Self::Nx3d,
        Self::B3d,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::ZeroCube => "ZeroCube",
            Self::In3d => "In3D",
            Self::Sw3d => "SW3D",
            Self::F3d => "F3D",
            Self::Os3d => "OS3D",
            Self::Nx3d => "NX3D",
            Self::B3d => "B3D",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ZeroCube => "ZeroCube — Isometric",
            Self::In3d => "In3D — Ribbon",
            Self::Sw3d => "SW3D — Classic",
            Self::F3d => "F3D — Minimal",
            Self::Os3d => "OS3D — Monochrome",
            Self::Nx3d => "NX3D — Technical",
            Self::B3d => "B3D — Flat",
        }
    }

    pub fn colors(self, default_accent: Color32) -> (Color32, Color32, Color32, f32) {
        match self {
            Self::ZeroCube => (
                Color32::from_rgb(205, 214, 226),
                Color32::from_rgb(130, 145, 165),
                default_accent,
                1.0,
            ),
            Self::In3d => (
                Color32::from_rgb(220, 230, 245),
                Color32::from_rgb(107, 143, 212),
                Color32::from_rgb(74, 127, 212),
                1.0,
            ),
            Self::Sw3d => (
                Color32::from_rgb(241, 245, 249),
                Color32::from_rgb(148, 163, 184),
                Color32::from_rgb(91, 164, 229),
                1.05,
            ),
            Self::F3d => (
                Color32::from_rgb(226, 232, 240),
                Color32::from_rgb(148, 163, 184),
                Color32::from_rgb(74, 144, 217),
                0.95,
            ),
            Self::Os3d => (
                Color32::from_rgb(229, 231, 235),
                Color32::from_rgb(107, 114, 128),
                Color32::from_rgb(156, 163, 175),
                1.1,
            ),
            Self::Nx3d => (
                Color32::from_rgb(226, 232, 240),
                Color32::from_rgb(100, 116, 139),
                Color32::from_rgb(249, 115, 22),
                0.95,
            ),
            Self::B3d => (
                Color32::from_rgb(243, 244, 246),
                Color32::from_rgb(156, 163, 175),
                Color32::from_rgb(249, 115, 22),
                1.15,
            ),
        }
    }
}
