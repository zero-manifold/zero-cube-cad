//! Shared Ribbon card tabs, group separators, and icon button widgets.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

use crate::icons::{draw_tool_icon_styled, IconStyle, ToolIconKind};
use crate::theme::ThemeTokens;

use super::{TopWorkspace, UiState};

pub(super) fn draw_f3d_card_tabs(ui: &mut egui::Ui, state: &mut UiState, tokens: ThemeTokens) {
    let active_top = TopWorkspace::from_workspace(state.workspace);
    let subs = active_top.sub_workspaces();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        for &ws in subs {
            let selected = state.workspace == ws;
            let lbl = ws.label().to_uppercase();
            let color = if selected {
                tokens.text
            } else {
                tokens.text_dim
            };
            let galley = ui
                .painter()
                .layout_no_wrap(lbl, egui::FontId::proportional(11.0), color);
            let w = galley.size().x + 6.0;
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 20.0), egui::Sense::click());
            if ui.is_rect_visible(rect) {
                let text_col = if selected || resp.hovered() {
                    tokens.text
                } else {
                    tokens.text_dim
                };
                ui.painter().galley(
                    Pos2::new(rect.left() + 3.0, rect.top() + 2.0),
                    ui.painter().layout_no_wrap(
                        ws.label().to_uppercase(),
                        egui::FontId::proportional(11.0),
                        text_col,
                    ),
                    text_col,
                );
                if selected {
                    let bar_col = if tokens.text.r() > 180 {
                        Color32::WHITE
                    } else {
                        tokens.accent
                    };
                    ui.painter().line_segment(
                        [
                            Pos2::new(rect.left(), rect.bottom() - 1.5),
                            Pos2::new(rect.right(), rect.bottom() - 1.5),
                        ],
                        Stroke::new(2.5_f32, bar_col),
                    );
                }
            }
            if resp.clicked() {
                state.workspace = ws;
            }
        }
    });
}

pub(super) fn ribbon_group(
    ui: &mut egui::Ui,
    title: &str,
    tokens: ThemeTokens,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let group_res = ui.vertical(|ui| {
        let row_res = ui.horizontal(add_contents);
        let title_galley = ui.painter().layout_no_wrap(
            title.to_string(),
            egui::FontId::proportional(10.0),
            tokens.text_dim,
        );
        let title_w = title_galley.size().x;
        let row_w = row_res.response.rect.width().max(title_w);
        let (title_rect, _) = ui.allocate_exact_size(egui::vec2(row_w, 13.0), egui::Sense::hover());
        if ui.is_rect_visible(title_rect) {
            ui.painter().galley(
                Pos2::new(
                    title_rect.center().x - title_w * 0.5,
                    title_rect.top() + 1.0,
                ),
                title_galley,
                tokens.text_dim,
            );
        }
    });
    let sep_h = group_res.response.rect.height().clamp(44.0, 74.0);
    let (sep_rect, _) = ui.allocate_exact_size(egui::vec2(6.0, sep_h), egui::Sense::hover());
    if ui.is_rect_visible(sep_rect) {
        ui.painter().vline(
            sep_rect.center().x,
            sep_rect.y_range(),
            Stroke::new(1.0_f32, tokens.border),
        );
    }
}

pub(super) fn icon_only_ribbon_btn(
    ui: &mut egui::Ui,
    tooltip: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
    icon_style: IconStyle,
) -> bool {
    let size = egui::vec2(38.0, 42.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            tokens.accent.gamma_multiply(0.28)
        } else if response.hovered() {
            tokens.bg_prop
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            Stroke::new(1.0_f32, tokens.accent)
        } else if response.hovered() {
            Stroke::new(1.0_f32, tokens.border)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(4),
            fill,
            border,
            egui::StrokeKind::Inside,
        );
        let icon_rect = Rect::from_center_size(rect.center(), egui::vec2(26.0, 26.0));
        let icon_color = if active || response.hovered() {
            tokens.accent_bright
        } else {
            tokens.text_dim
        };
        draw_tool_icon_styled(ui.painter(), icon_rect, kind, icon_color, icon_style);
    }
    response.on_hover_text(tooltip).clicked()
}

pub(super) fn icon_ribbon_btn_styled(
    ui: &mut egui::Ui,
    label: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
    icon_style: IconStyle,
) -> bool {
    let size = egui::vec2(58.0, 48.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            tokens.accent.gamma_multiply(0.28)
        } else if response.hovered() {
            tokens.bg_prop
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            Stroke::new(1.0_f32, tokens.accent)
        } else if response.hovered() {
            Stroke::new(1.0_f32, tokens.border)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(2),
            fill,
            border,
            egui::StrokeKind::Inside,
        );

        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 17.0),
            egui::vec2(26.0, 26.0),
        );
        let icon_color = if active || response.hovered() {
            tokens.accent_bright
        } else {
            tokens.text_dim
        };
        let label_color = if active || response.hovered() {
            tokens.text
        } else {
            tokens.text_dim
        };
        draw_tool_icon_styled(ui.painter(), icon_rect, kind, icon_color, icon_style);
        ui.painter().text(
            Pos2::new(rect.center().x, rect.bottom() - 10.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(10.5),
            label_color,
        );
    }
    response.clicked()
}
