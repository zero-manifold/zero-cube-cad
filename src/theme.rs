//! Multi-theme palette tokens for `zero-cube-cad` (`Slate Dark`, `Light`, `Gruvbox Dark`, `ProDark`, `Midnight`).

use eframe::egui::{self, Color32, Stroke};
use serde::{Deserialize, Serialize};

use crate::ui::WorkspaceKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    GruvboxDark,
    ProDark,
    Midnight,
}

impl ThemeMode {
    pub const ALL: [Self; 5] = [
        Self::Dark,
        Self::Light,
        Self::GruvboxDark,
        Self::ProDark,
        Self::Midnight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Slate Dark",
            Self::Light => "Industrial Light",
            Self::GruvboxDark => "Gruvbox Dark",
            Self::ProDark => "ProDark",
            Self::Midnight => "Midnight Blue",
        }
    }

    pub fn is_dark(self) -> bool {
        !matches!(self, Self::Light)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub bg_title: Color32,
    pub bg_ribbon: Color32,
    pub bg_panel: Color32,
    pub bg_prop: Color32,
    pub bg_input: Color32,
    pub bg_viewport: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub accent_bright: Color32,
}

impl ThemeTokens {
    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                bg_title: Color32::from_rgb(34, 39, 48),
                bg_ribbon: Color32::from_rgb(47, 53, 65),
                bg_panel: Color32::from_rgb(43, 49, 60),
                bg_prop: Color32::from_rgb(50, 56, 69),
                bg_input: Color32::from_rgb(32, 36, 45),
                bg_viewport: Color32::from_rgb(35, 40, 49),
                border: Color32::from_rgb(64, 72, 87),
                text: Color32::from_rgb(230, 234, 240),
                text_dim: Color32::from_rgb(162, 173, 189),
                accent: Color32::from_rgb(0, 149, 232),
                accent_bright: Color32::from_rgb(56, 189, 248),
            },
            ThemeMode::Light => Self {
                bg_title: Color32::from_rgb(229, 232, 238),
                bg_ribbon: Color32::from_rgb(245, 247, 250),
                bg_panel: Color32::from_rgb(241, 243, 247),
                bg_prop: Color32::from_rgb(247, 249, 252),
                bg_input: Color32::from_rgb(255, 255, 255),
                bg_viewport: Color32::from_rgb(196, 209, 226),
                border: Color32::from_rgb(203, 211, 223),
                text: Color32::from_rgb(30, 36, 48),
                text_dim: Color32::from_rgb(85, 97, 117),
                accent: Color32::from_rgb(2, 132, 199),
                accent_bright: Color32::from_rgb(3, 105, 161),
            },
            ThemeMode::GruvboxDark => Self {
                bg_title: Color32::from_rgb(29, 32, 33),
                bg_ribbon: Color32::from_rgb(50, 48, 47),
                bg_panel: Color32::from_rgb(40, 40, 40),
                bg_prop: Color32::from_rgb(60, 56, 54),
                bg_input: Color32::from_rgb(29, 32, 33),
                bg_viewport: Color32::from_rgb(40, 40, 40),
                border: Color32::from_rgb(80, 73, 69),
                text: Color32::from_rgb(235, 219, 178),
                text_dim: Color32::from_rgb(189, 174, 147),
                accent: Color32::from_rgb(152, 151, 26),
                accent_bright: Color32::from_rgb(184, 187, 38),
            },
            ThemeMode::ProDark => Self {
                bg_title: Color32::from_rgb(24, 24, 27),
                bg_ribbon: Color32::from_rgb(39, 39, 42),
                bg_panel: Color32::from_rgb(32, 32, 35),
                bg_prop: Color32::from_rgb(44, 44, 48),
                bg_input: Color32::from_rgb(20, 20, 23),
                bg_viewport: Color32::from_rgb(28, 30, 34),
                border: Color32::from_rgb(63, 63, 70),
                text: Color32::from_rgb(244, 244, 245),
                text_dim: Color32::from_rgb(161, 161, 170),
                accent: Color32::from_rgb(37, 99, 235),
                accent_bright: Color32::from_rgb(96, 165, 250),
            },
            ThemeMode::Midnight => Self {
                bg_title: Color32::from_rgb(15, 23, 42),
                bg_ribbon: Color32::from_rgb(30, 41, 59),
                bg_panel: Color32::from_rgb(22, 31, 48),
                bg_prop: Color32::from_rgb(36, 49, 71),
                bg_input: Color32::from_rgb(15, 23, 42),
                bg_viewport: Color32::from_rgb(17, 25, 40),
                border: Color32::from_rgb(51, 65, 85),
                text: Color32::from_rgb(226, 232, 240),
                text_dim: Color32::from_rgb(148, 163, 184),
                accent: Color32::from_rgb(14, 165, 233),
                accent_bright: Color32::from_rgb(56, 189, 248),
            },
        }
    }

    pub const fn with_workspace_accent(mut self, ws: WorkspaceKind, enabled: bool) -> Self {
        if !enabled {
            return self;
        }
        let (accent, bright) = match ws {
            WorkspaceKind::Sketch => (
                Color32::from_rgb(22, 163, 74),
                Color32::from_rgb(74, 222, 128),
            ),
            WorkspaceKind::Surfaces => (
                Color32::from_rgb(217, 119, 6),
                Color32::from_rgb(251, 191, 36),
            ),
            WorkspaceKind::Mesh => (
                Color32::from_rgb(202, 138, 4),
                Color32::from_rgb(250, 204, 21),
            ),
            WorkspaceKind::SheetMetal => (
                Color32::from_rgb(8, 145, 178),
                Color32::from_rgb(34, 211, 238),
            ),
            WorkspaceKind::Am => (
                Color32::from_rgb(13, 148, 136),
                Color32::from_rgb(45, 212, 191),
            ),
            WorkspaceKind::Render => (
                Color32::from_rgb(190, 24, 93),
                Color32::from_rgb(244, 114, 182),
            ),
            _ => return self,
        };
        self.accent = accent;
        self.accent_bright = bright;
        self
    }

    pub fn apply(self, ctx: &egui::Context, mode: ThemeMode) {
        let egui_theme = if mode.is_dark() {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };
        ctx.set_theme(egui_theme);

        let mut visuals = if mode.is_dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.bg_panel;
        visuals.window_fill = self.bg_prop;
        visuals.extreme_bg_color = self.bg_input;
        visuals.faint_bg_color = self.bg_ribbon;
        visuals.override_text_color = Some(self.text);
        visuals.window_corner_radius = egui::CornerRadius::same(3);
        visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(2);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(2);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(2);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(2);
        visuals.window_stroke = Stroke::new(1.0_f32, self.border);
        visuals.selection.bg_fill = self.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent_bright);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border);
        ctx.set_visuals(visuals);
    }
}
