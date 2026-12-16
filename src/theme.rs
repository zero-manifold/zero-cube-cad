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
    ObsidianCyanAmber,
    GrafitoProfundo,
    AceroNeutro,
    AmbarCalido,
    PizarraCobalto,
    NegroPuroOled,
    HieloArtico,
    AmatistaNocturno,
    AbismoEsmeralda,
    PapelClaro,
    AlabastroSuave,
}

impl ThemeMode {
    pub const ALL: [Self; 16] = [
        Self::Dark,
        Self::Light,
        Self::GruvboxDark,
        Self::ProDark,
        Self::Midnight,
        Self::ObsidianCyanAmber,
        Self::GrafitoProfundo,
        Self::AceroNeutro,
        Self::AmbarCalido,
        Self::PizarraCobalto,
        Self::NegroPuroOled,
        Self::HieloArtico,
        Self::AmatistaNocturno,
        Self::AbismoEsmeralda,
        Self::PapelClaro,
        Self::AlabastroSuave,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Slate Dark",
            Self::Light => "Industrial Light",
            Self::GruvboxDark => "Gruvbox Dark",
            Self::ProDark => "ProDark",
            Self::Midnight => "Azul Medianoche",
            Self::ObsidianCyanAmber => "Obsidian Cyan-Amber",
            Self::GrafitoProfundo => "Grafito Profundo",
            Self::AceroNeutro => "Acero Neutro",
            Self::AmbarCalido => "Ámbar Cálido",
            Self::PizarraCobalto => "Pizarra Cobalto",
            Self::NegroPuroOled => "Negro Puro (OLED)",
            Self::HieloArtico => "Hielo Ártico",
            Self::AmatistaNocturno => "Amatista Nocturno",
            Self::AbismoEsmeralda => "Abismo Esmeralda",
            Self::PapelClaro => "Papel Claro (Día)",
            Self::AlabastroSuave => "Alabastro Suave (Claro)",
        }
    }

    pub fn is_dark(self) -> bool {
        !matches!(self, Self::Light | Self::PapelClaro | Self::AlabastroSuave)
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
                bg_title: Color32::from_rgb(226, 232, 240),
                bg_ribbon: Color32::from_rgb(248, 250, 252),
                bg_panel: Color32::from_rgb(241, 245, 249),
                bg_prop: Color32::from_rgb(248, 250, 252),
                bg_input: Color32::from_rgb(255, 255, 255),
                bg_viewport: Color32::from_rgb(203, 213, 225),
                border: Color32::from_rgb(192, 203, 218),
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
                accent: Color32::from_rgb(215, 153, 33),
                accent_bright: Color32::from_rgb(250, 189, 47),
            },
            ThemeMode::ProDark => Self {
                bg_title: Color32::from_rgb(20, 20, 23),
                bg_ribbon: Color32::from_rgb(36, 36, 40),
                bg_panel: Color32::from_rgb(28, 28, 32),
                bg_prop: Color32::from_rgb(40, 40, 45),
                bg_input: Color32::from_rgb(18, 18, 21),
                bg_viewport: Color32::from_rgb(24, 24, 27),
                border: Color32::from_rgb(63, 63, 70),
                text: Color32::from_rgb(244, 244, 245),
                text_dim: Color32::from_rgb(161, 161, 170),
                accent: Color32::from_rgb(59, 130, 246),
                accent_bright: Color32::from_rgb(96, 165, 250),
            },
            ThemeMode::Midnight => Self {
                bg_title: Color32::from_rgb(12, 20, 38),
                bg_ribbon: Color32::from_rgb(24, 37, 62),
                bg_panel: Color32::from_rgb(18, 28, 48),
                bg_prop: Color32::from_rgb(30, 45, 74),
                bg_input: Color32::from_rgb(11, 17, 32),
                bg_viewport: Color32::from_rgb(14, 22, 40),
                border: Color32::from_rgb(46, 64, 96),
                text: Color32::from_rgb(226, 232, 240),
                text_dim: Color32::from_rgb(148, 163, 184),
                accent: Color32::from_rgb(14, 165, 233),
                accent_bright: Color32::from_rgb(56, 189, 248),
            },
            ThemeMode::ObsidianCyanAmber => Self {
                bg_title: Color32::from_rgb(11, 15, 20),
                bg_ribbon: Color32::from_rgb(18, 24, 32),
                bg_panel: Color32::from_rgb(15, 20, 27),
                bg_prop: Color32::from_rgb(24, 32, 42),
                bg_input: Color32::from_rgb(9, 13, 18),
                bg_viewport: Color32::from_rgb(11, 15, 20),
                border: Color32::from_rgb(38, 52, 66),
                text: Color32::from_rgb(230, 242, 248),
                text_dim: Color32::from_rgb(148, 168, 184),
                accent: Color32::from_rgb(6, 182, 212),
                accent_bright: Color32::from_rgb(245, 158, 11),
            },
            ThemeMode::GrafitoProfundo => Self {
                bg_title: Color32::from_rgb(24, 26, 31),
                bg_ribbon: Color32::from_rgb(36, 39, 46),
                bg_panel: Color32::from_rgb(30, 33, 39),
                bg_prop: Color32::from_rgb(44, 48, 56),
                bg_input: Color32::from_rgb(20, 22, 26),
                bg_viewport: Color32::from_rgb(25, 27, 32),
                border: Color32::from_rgb(58, 63, 74),
                text: Color32::from_rgb(229, 231, 235),
                text_dim: Color32::from_rgb(156, 163, 175),
                accent: Color32::from_rgb(79, 127, 232),
                accent_bright: Color32::from_rgb(120, 160, 250),
            },
            ThemeMode::AceroNeutro => Self {
                bg_title: Color32::from_rgb(30, 34, 42),
                bg_ribbon: Color32::from_rgb(45, 51, 62),
                bg_panel: Color32::from_rgb(38, 43, 53),
                bg_prop: Color32::from_rgb(52, 59, 71),
                bg_input: Color32::from_rgb(26, 30, 37),
                bg_viewport: Color32::from_rgb(33, 38, 47),
                border: Color32::from_rgb(72, 81, 96),
                text: Color32::from_rgb(226, 232, 240),
                text_dim: Color32::from_rgb(156, 168, 184),
                accent: Color32::from_rgb(96, 165, 250),
                accent_bright: Color32::from_rgb(147, 197, 253),
            },
            ThemeMode::AmbarCalido => Self {
                bg_title: Color32::from_rgb(23, 20, 18),
                bg_ribbon: Color32::from_rgb(38, 33, 29),
                bg_panel: Color32::from_rgb(31, 27, 24),
                bg_prop: Color32::from_rgb(46, 40, 35),
                bg_input: Color32::from_rgb(20, 17, 15),
                bg_viewport: Color32::from_rgb(26, 22, 19),
                border: Color32::from_rgb(74, 62, 52),
                text: Color32::from_rgb(245, 235, 220),
                text_dim: Color32::from_rgb(184, 166, 146),
                accent: Color32::from_rgb(245, 158, 11),
                accent_bright: Color32::from_rgb(251, 191, 36),
            },
            ThemeMode::PizarraCobalto => Self {
                bg_title: Color32::from_rgb(20, 27, 38),
                bg_ribbon: Color32::from_rgb(31, 42, 58),
                bg_panel: Color32::from_rgb(25, 34, 48),
                bg_prop: Color32::from_rgb(38, 52, 72),
                bg_input: Color32::from_rgb(16, 22, 32),
                bg_viewport: Color32::from_rgb(21, 29, 42),
                border: Color32::from_rgb(52, 72, 98),
                text: Color32::from_rgb(224, 236, 248),
                text_dim: Color32::from_rgb(144, 168, 194),
                accent: Color32::from_rgb(56, 189, 248),
                accent_bright: Color32::from_rgb(125, 211, 252),
            },
            ThemeMode::NegroPuroOled => Self {
                bg_title: Color32::from_rgb(0, 0, 0),
                bg_ribbon: Color32::from_rgb(14, 14, 18),
                bg_panel: Color32::from_rgb(9, 9, 12),
                bg_prop: Color32::from_rgb(20, 20, 25),
                bg_input: Color32::from_rgb(4, 4, 6),
                bg_viewport: Color32::from_rgb(0, 0, 0),
                border: Color32::from_rgb(40, 42, 50),
                text: Color32::from_rgb(240, 244, 248),
                text_dim: Color32::from_rgb(148, 156, 168),
                accent: Color32::from_rgb(6, 182, 212),
                accent_bright: Color32::from_rgb(34, 211, 238),
            },
            ThemeMode::HieloArtico => Self {
                bg_title: Color32::from_rgb(16, 25, 35),
                bg_ribbon: Color32::from_rgb(26, 40, 54),
                bg_panel: Color32::from_rgb(21, 33, 45),
                bg_prop: Color32::from_rgb(33, 50, 68),
                bg_input: Color32::from_rgb(13, 21, 30),
                bg_viewport: Color32::from_rgb(18, 29, 41),
                border: Color32::from_rgb(52, 82, 108),
                text: Color32::from_rgb(228, 244, 252),
                text_dim: Color32::from_rgb(146, 182, 204),
                accent: Color32::from_rgb(103, 232, 249),
                accent_bright: Color32::from_rgb(165, 243, 252),
            },
            ThemeMode::AmatistaNocturno => Self {
                bg_title: Color32::from_rgb(20, 16, 29),
                bg_ribbon: Color32::from_rgb(33, 26, 48),
                bg_panel: Color32::from_rgb(26, 21, 38),
                bg_prop: Color32::from_rgb(42, 33, 60),
                bg_input: Color32::from_rgb(16, 13, 24),
                bg_viewport: Color32::from_rgb(22, 17, 33),
                border: Color32::from_rgb(72, 56, 98),
                text: Color32::from_rgb(238, 232, 248),
                text_dim: Color32::from_rgb(172, 156, 198),
                accent: Color32::from_rgb(168, 85, 247),
                accent_bright: Color32::from_rgb(192, 132, 252),
            },
            ThemeMode::AbismoEsmeralda => Self {
                bg_title: Color32::from_rgb(12, 23, 20),
                bg_ribbon: Color32::from_rgb(20, 38, 33),
                bg_panel: Color32::from_rgb(16, 30, 26),
                bg_prop: Color32::from_rgb(26, 48, 41),
                bg_input: Color32::from_rgb(10, 19, 16),
                bg_viewport: Color32::from_rgb(13, 26, 22),
                border: Color32::from_rgb(40, 78, 66),
                text: Color32::from_rgb(224, 245, 238),
                text_dim: Color32::from_rgb(142, 184, 168),
                accent: Color32::from_rgb(16, 185, 129),
                accent_bright: Color32::from_rgb(52, 211, 153),
            },
            ThemeMode::PapelClaro => Self {
                bg_title: Color32::from_rgb(241, 245, 249),
                bg_ribbon: Color32::from_rgb(255, 255, 255),
                bg_panel: Color32::from_rgb(248, 250, 252),
                bg_prop: Color32::from_rgb(241, 245, 249),
                bg_input: Color32::from_rgb(255, 255, 255),
                bg_viewport: Color32::from_rgb(226, 232, 240),
                border: Color32::from_rgb(203, 213, 225),
                text: Color32::from_rgb(15, 23, 42),
                text_dim: Color32::from_rgb(71, 85, 105),
                accent: Color32::from_rgb(2, 132, 199),
                accent_bright: Color32::from_rgb(14, 165, 233),
            },
            ThemeMode::AlabastroSuave => Self {
                bg_title: Color32::from_rgb(245, 239, 228),
                bg_ribbon: Color32::from_rgb(253, 250, 244),
                bg_panel: Color32::from_rgb(250, 246, 239),
                bg_prop: Color32::from_rgb(244, 238, 226),
                bg_input: Color32::from_rgb(255, 253, 249),
                bg_viewport: Color32::from_rgb(235, 226, 210),
                border: Color32::from_rgb(218, 206, 188),
                text: Color32::from_rgb(41, 34, 26),
                text_dim: Color32::from_rgb(108, 94, 78),
                accent: Color32::from_rgb(234, 88, 12),
                accent_bright: Color32::from_rgb(249, 115, 22),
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
