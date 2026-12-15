//! Transversal Agentic dock panel (`Agentic` prompt, active tool showcase, and MCP/Kernel log).

use eframe::egui::{self, Color32, RichText, Stroke};

use crate::icons::{draw_tool_icon, ToolIconKind};
use crate::theme::ThemeTokens;

use super::{UiActions, UiState};

pub fn draw_agentic_dock(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    if !state.show_agentic {
        return;
    }
    egui::TopBottomPanel::bottom("agentic_dock")
        .exact_height(245.0)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_viewport)
                .inner_margin(egui::Margin::symmetric(6, 4)),
        )
        .show(ctx, |ui| {
            ui.columns(3, |cols| {
                // 1. Prompt
                egui::Frame::NONE
                    .fill(tokens.bg_panel)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(10))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .show(&mut cols[0], |ui| {
                        ui.horizontal(|ui| {
                            ui.strong(
                                RichText::new(format!("Agentic — {}", state.workspace.label()))
                                    .color(tokens.accent_bright),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("×").clicked() {
                                        state.show_agentic = false;
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::multiline(&mut state.agentic_prompt)
                                .desired_rows(5)
                                .desired_width(f32::INFINITY)
                                .hint_text("Instrucciones para construir o validar el modelo..."),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("Ejecutar con Agente").clicked() {
                                let cmd = if state.agentic_prompt.trim().is_empty() {
                                    "check_printability".to_string()
                                } else {
                                    state.agentic_prompt.trim().to_string()
                                };
                                state.agentic_logs.push(format!("> prompt \"{cmd}\""));
                                state
                                    .agentic_logs
                                    .push("< dispatched via zc-mcp (0.14 ms)".to_string());
                                state.agentic_prompt.clear();
                                actions.check_printability = true;
                            }
                        });
                    });

                // 2. Recuadro de Operaciones y Herramientas del Agente
                egui::Frame::NONE
                    .fill(tokens.bg_panel)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(12))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .show(&mut cols[1], |ui| {
                        let tools = [
                            (
                                "01",
                                "Sketch2D",
                                "Perfil cerrado en XY",
                                ToolIconKind::Sketch2D,
                            ),
                            (
                                "02",
                                "ExtrudeProfile",
                                "distance: 20.0 mm • op: NewSolid",
                                ToolIconKind::Extrude,
                            ),
                            (
                                "03",
                                "RevolveProfile",
                                "angle: 360° • axis: Y",
                                ToolIconKind::Revolve,
                            ),
                            (
                                "04",
                                "Chamfer / Fillet",
                                "r: 2.0 mm en aristas",
                                ToolIconKind::Fillet,
                            ),
                            (
                                "05",
                                "Export STEP / STL",
                                "ISO 10303-21 AP242 + STL watertight",
                                ToolIconKind::SliceAm,
                            ),
                        ];
                        let active = tools
                            .get(state.agentic_active_tool)
                            .copied()
                            .unwrap_or(tools[1]);
                        ui.horizontal(|ui| {
                            ui.strong("Operaciones y Herramientas del Agente");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new("En ejecución")
                                            .small()
                                            .color(Color32::from_rgb(52, 211, 153)),
                                    );
                                },
                            );
                        });
                        ui.add_space(6.0);
                        egui::ScrollArea::horizontal().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (idx, (num, label, _, _)) in tools.iter().enumerate() {
                                    let is_act = state.agentic_active_tool == idx;
                                    let txt = format!("{num} {label}");
                                    let rich = if is_act {
                                        RichText::new(txt).strong().color(tokens.accent_bright)
                                    } else {
                                        RichText::new(txt).color(tokens.text_dim)
                                    };
                                    if ui.selectable_label(is_act, rich).clicked() {
                                        state.agentic_active_tool = idx;
                                    }
                                }
                            });
                        });
                        ui.add_space(8.0);
                        egui::Frame::NONE
                            .fill(tokens.accent.gamma_multiply(0.12))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(14, 12))
                            .stroke(Stroke::new(1.5_f32, tokens.accent))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (ico_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(58.0, 58.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect(
                                        ico_rect,
                                        egui::CornerRadius::same(10),
                                        tokens.accent.gamma_multiply(0.14),
                                        Stroke::new(1.0_f32, tokens.accent),
                                        egui::StrokeKind::Inside,
                                    );
                                    draw_tool_icon(
                                        ui.painter(),
                                        ico_rect.shrink(9.0),
                                        active.3,
                                        tokens.accent_bright,
                                    );
                                    ui.add_space(10.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "HERRAMIENTA EN USO • PASO {}",
                                                active.0
                                            ))
                                            .small()
                                            .color(tokens.accent_bright),
                                        );
                                        ui.label(
                                            RichText::new(active.1)
                                                .size(18.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                        ui.label(
                                            RichText::new(active.2).small().color(tokens.text_dim),
                                        );
                                    });
                                });
                            });
                    });

                // 3. Consola MCP / Kernel
                egui::Frame::NONE
                    .fill(Color32::from_rgb(15, 18, 24))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(10))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .show(&mut cols[2], |ui| {
                        ui.strong("Consola MCP / Kernel (código)");
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                for line in &state.agentic_logs {
                                    let col = if line.starts_with('<') {
                                        Color32::from_rgb(52, 211, 153)
                                    } else {
                                        tokens.accent_bright
                                    };
                                    ui.label(RichText::new(line).monospace().small().color(col));
                                }
                            });
                    });
            });
        });
}
