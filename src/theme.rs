//! Slate Dark and Industrial Light theme tokens for `zero-cube-cad`.

use eframe::egui::{self, Color32, Stroke};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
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
        }
    }

    pub fn apply(self, ctx: &egui::Context, mode: ThemeMode) {
        let egui_theme = match mode {
            ThemeMode::Dark => egui::Theme::Dark,
            ThemeMode::Light => egui::Theme::Light,
        };
        ctx.set_theme(egui_theme);

        let mut visuals = match mode {
            ThemeMode::Dark => egui::Visuals::dark(),
            ThemeMode::Light => egui::Visuals::light(),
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
