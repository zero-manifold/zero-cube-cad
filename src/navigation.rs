//! 3D viewport navigation schemes (FreeCAD/CAD/Blender presets) and unit systems.

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::camera::OrbitCamera;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NavigationScheme {
    #[default]
    Cad,
    Blender,
    SolidWorks,
    SiemensNx,
    Gesture,
    Touchpad,
    OpenInventor,
}

impl NavigationScheme {
    pub const ALL: [Self; 7] = [
        Self::Cad,
        Self::Blender,
        Self::SolidWorks,
        Self::SiemensNx,
        Self::Gesture,
        Self::Touchpad,
        Self::OpenInventor,
    ];

    pub fn short_name(self) -> &'static str {
        match self {
            Self::Cad => "CAD",
            Self::Blender => "Blender",
            Self::SolidWorks => "SolidWorks",
            Self::SiemensNx => "Siemens NX",
            Self::Gesture => "Gesture",
            Self::Touchpad => "Touchpad",
            Self::OpenInventor => "OpenInventor",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cad => "CAD (MMB+RMB Orbit / MMB Pan)",
            Self::Blender => "Blender (MMB Orbit / Shift+MMB Pan / Ctrl+MMB Zoom)",
            Self::SolidWorks => "SolidWorks (MMB Orbit / Ctrl+MMB Pan / Shift+MMB Zoom)",
            Self::SiemensNx => "Siemens NX (MMB Orbit / MMB+RMB Pan / LMB+MMB Zoom)",
            Self::Gesture => "Gesture (LMB Orbit / RMB Pan)",
            Self::Touchpad => "Touchpad (Shift+LMB Orbit / Alt+LMB Pan)",
            Self::OpenInventor => "OpenInventor (LMB Orbit / MMB Pan)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UnitSystem {
    #[default]
    Mmgs,
    Mks,
    Cgs,
    Ips,
    FemMmNs,
}

impl UnitSystem {
    pub const ALL: [Self; 5] = [Self::Mmgs, Self::Mks, Self::Cgs, Self::Ips, Self::FemMmNs];

    pub fn code(self) -> &'static str {
        match self {
            Self::Mmgs => "MMGS",
            Self::Mks => "MKS",
            Self::Cgs => "CGS",
            Self::Ips => "IPS",
            Self::FemMmNs => "FEM",
        }
    }

    pub fn length_unit(self) -> &'static str {
        match self {
            Self::Mmgs | Self::FemMmNs => "mm",
            Self::Mks => "m",
            Self::Cgs => "cm",
            Self::Ips => "in",
        }
    }

    pub fn scale_from_mm(self) -> f64 {
        match self {
            Self::Mmgs | Self::FemMmNs => 1.0,
            Self::Mks => 0.001,
            Self::Cgs => 0.1,
            Self::Ips => 1.0 / 25.4,
        }
    }

    pub fn format_length(self, mm: f64) -> String {
        let val = mm * self.scale_from_mm();
        let prec = if self == Self::Ips { 3 } else { 2 };
        format!("{val:.prec$} {}", self.length_unit())
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mmgs => "MMGS (mm, g, s)",
            Self::Mks => "MKS (m, kg, s)",
            Self::Cgs => "CGS (cm, g, s)",
            Self::Ips => "IPS (in, lb, s)",
            Self::FemMmNs => "FEM (mm, N, s)",
        }
    }
}

/// Applies the active [`NavigationScheme`] to `camera` from viewport pointer & scroll input.
pub fn apply_viewport_navigation(
    ui: &egui::Ui,
    response: &egui::Response,
    camera: &mut OrbitCamera,
    scheme: NavigationScheme,
    invert_zoom: bool,
) {
    let (lmb, mmb, rmb, mods) = ui.input(|i| {
        (
            i.pointer.button_down(egui::PointerButton::Primary),
            i.pointer.button_down(egui::PointerButton::Middle),
            i.pointer.button_down(egui::PointerButton::Secondary),
            i.modifiers,
        )
    });

    let delta = response.drag_delta();
    if delta.length_sq() > 0.0 && (response.dragged() || response.hovered()) {
        let mut orbit = false;
        let mut pan = false;
        let mut drag_zoom = false;

        match scheme {
            NavigationScheme::Cad => {
                if mmb && (rmb || lmb) {
                    orbit = true;
                } else if mmb {
                    if mods.shift {
                        orbit = true;
                    } else {
                        pan = true;
                    }
                } else if lmb && mods.alt {
                    orbit = true;
                } else if rmb && mods.shift {
                    pan = true;
                }
            }
            NavigationScheme::Blender => {
                if mmb {
                    if mods.shift {
                        pan = true;
                    } else if mods.ctrl {
                        drag_zoom = true;
                    } else {
                        orbit = true;
                    }
                }
            }
            NavigationScheme::SolidWorks => {
                if mmb {
                    if mods.ctrl {
                        pan = true;
                    } else if mods.shift {
                        drag_zoom = true;
                    } else {
                        orbit = true;
                    }
                }
            }
            NavigationScheme::SiemensNx => {
                if mmb && rmb {
                    pan = true;
                } else if mmb && lmb {
                    drag_zoom = true;
                } else if mmb {
                    orbit = true;
                }
            }
            NavigationScheme::Gesture => {
                if lmb {
                    orbit = true;
                } else if rmb {
                    pan = true;
                }
            }
            NavigationScheme::Touchpad => {
                if lmb && mods.alt {
                    pan = true;
                } else if lmb && mods.shift {
                    orbit = true;
                } else if lmb && mods.ctrl {
                    drag_zoom = true;
                }
            }
            NavigationScheme::OpenInventor => {
                if lmb && !mods.ctrl {
                    orbit = true;
                } else if mmb || (lmb && mods.ctrl) {
                    pan = true;
                }
            }
        }

        if orbit {
            camera.orbit(-delta.x * 0.008, delta.y * 0.008);
        } else if pan {
            camera.pan(delta.x, delta.y);
        } else if drag_zoom {
            let sign = if invert_zoom { -1.0 } else { 1.0 };
            camera.zoom(1.0 + (delta.y * 0.006 * sign).clamp(-0.3, 0.3));
        }
    }

    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
    if scroll.abs() > 0.0 && response.hovered() {
        let sign = if invert_zoom { -1.0 } else { 1.0 };
        camera.zoom(1.0 - (scroll * 0.0015 * sign).clamp(-0.3, 0.3));
    }
}
