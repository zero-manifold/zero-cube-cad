//! Dedicated 2D Sketch Ribbon groups (`Plano`, `Crear`, `Modificar`, `Patrón`, `Restringir`, `Salir`).

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Stroke, Vec2};

use crate::camera::OrbitCamera;
use crate::sketch_ui::{ConstraintGlyph, SketchPlane, SketchState, SketchTool};
use crate::theme::ThemeTokens;

use super::ribbon::ribbon_group;
use super::{UiActions, UiState, WorkspaceKind};

#[derive(Clone, Copy)]
enum MiniGlyph {
    Select,
    Line,
    Rect,
    Circle,
    Arc,
    Ellipse,
    Slot,
    Polygon,
}

impl From<SketchTool> for MiniGlyph {
    fn from(t: SketchTool) -> Self {
        match t {
            SketchTool::Select => Self::Select,
            SketchTool::Line => Self::Line,
            SketchTool::Rectangle => Self::Rect,
            SketchTool::Circle => Self::Circle,
            SketchTool::Arc => Self::Arc,
            SketchTool::Ellipse => Self::Ellipse,
            SketchTool::Slot => Self::Slot,
            SketchTool::Polygon => Self::Polygon,
        }
    }
}

pub(super) fn draw_sketch_ribbon(
    ui: &mut egui::Ui,
    state: &mut UiState,
    sketch: &mut SketchState,
    camera: &mut OrbitCamera,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    // 1. Plano
    ribbon_group(ui, "Plano", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for plane in [SketchPlane::Xy, SketchPlane::Xz, SketchPlane::Yz] {
                    if ui
                        .selectable_label(sketch.plane == plane, plane.label())
                        .clicked()
                    {
                        sketch.plane = plane;
                        plane.align_camera(camera);
                    }
                }
            });
            ui.label(
                RichText::new(format!("Entidades: {}", sketch.shapes.len()))
                    .small()
                    .color(tokens.text_dim),
            );
        });
    });

    // 2. Crear (entidades activas + desplegable de pendientes en gris)
    ribbon_group(ui, "Crear", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for tool in SketchTool::ALL {
                    if sketch_tool_btn(
                        ui,
                        tool.label(),
                        MiniGlyph::from(tool),
                        sketch.tool == tool,
                        tokens,
                    ) {
                        sketch.tool = tool;
                        sketch.pending_pts.clear();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut sketch.grid_snap, "Snap");
                ui.checkbox(&mut sketch.construction_mode, "Constructiva");
                ui.menu_button(
                    RichText::new("Más ▾").small().color(tokens.text_dim),
                    |ui| {
                        for (name, tip) in [
                            ("Spline", "Spline por puntos de ajuste (pendiente en core)"),
                            ("Conic", "Curva cónica racional (pendiente en core)"),
                            ("Point", "Punto libre 2D (pendiente en UI)"),
                            ("Infinite Line", "Línea infinita de referencia (pendiente)"),
                            ("Centerline", "Eje de simetría/centro (pendiente)"),
                            ("Text", "Texto vectorizado 2D (pendiente en core)"),
                        ] {
                            dimmed_menu_item(ui, name, tip, tokens);
                        }
                    },
                );
            });
        });
    });

    // 3. Modificar
    ribbon_group(ui, "Modificar", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if ui
                    .small_button("Mirror")
                    .on_hover_text("Simetría respecto al eje Y")
                    .clicked()
                {
                    sketch.mirror_all_x();
                }
                if ui
                    .small_button("Trim")
                    .on_hover_text("Recortar segmento seleccionado al cruce más cercano")
                    .clicked()
                {
                    sketch.trim_selected();
                }
                if ui
                    .small_button("Offset")
                    .on_hover_text("Equidistancia +2.0 mm sobre entidad seleccionada")
                    .clicked()
                {
                    sketch.offset_selected(2.0);
                }
            });
            ui.horizontal(|ui| {
                ui.menu_button(
                    RichText::new("Modificar ▾").small().color(tokens.text),
                    |ui| {
                        if ui
                            .button("Extend (50 mm)")
                            .on_hover_text("Extender línea seleccionada hasta intersección")
                            .clicked()
                        {
                            sketch.extend_selected(50.0);
                            ui.close_menu();
                        }
                        if ui
                            .button("Fillet 2D (R2)")
                            .on_hover_text("Redondeo de esquina 2D sobre línea seleccionada")
                            .clicked()
                        {
                            sketch.fillet_selected_corner(2.0);
                            ui.close_menu();
                        }
                        if ui
                            .button("Chamfer 2D (2 mm)")
                            .on_hover_text("Chaflán de esquina 2D sobre línea seleccionada")
                            .clicked()
                        {
                            sketch.chamfer_selected_corner(2.0);
                            ui.close_menu();
                        }
                    },
                );
                if ui.small_button("Clear").clicked() {
                    sketch.shapes.clear();
                    sketch.pending_pts.clear();
                    sketch.selected = None;
                }
            });
        });
    });

    // 4. Patrón
    ribbon_group(ui, "Patrón", tokens, |ui| {
        ui.vertical(|ui| {
            if ui
                .small_button("LinPat ×3")
                .on_hover_text("Patrón lineal +15 mm (×3)")
                .clicked()
            {
                sketch.linear_pattern_selected(15.0, 3);
            }
            if ui
                .small_button("CircPat ×4")
                .on_hover_text("Patrón circular 360° (×4) alrededor del origen")
                .clicked()
            {
                sketch.circular_pattern_selected(4);
            }
        });
    });

    // 5. Restringir & Cota
    ribbon_group(ui, "Restringir", tokens, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Dim:").small().color(tokens.text_dim));
                let dim_edit = ui.add(
                    egui::TextEdit::singleline(&mut sketch.dim_input)
                        .desired_width(58.0)
                        .hint_text(state.unit_system.length_unit()),
                );
                if (dim_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || ui.small_button("Set").clicked()
                {
                    let normalized = sketch.dim_input.trim().replace(',', ".");
                    if let Ok(v) = normalized.parse::<f64>() {
                        sketch.apply_live_dimension(v);
                    } else {
                        sketch.conflict = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.small_button("H").on_hover_text("Horizontal").clicked() {
                    sketch.apply_constraint_glyph(ConstraintGlyph::Horizontal);
                }
                if ui.small_button("V").on_hover_text("Vertical").clicked() {
                    sketch.apply_constraint_glyph(ConstraintGlyph::Vertical);
                }
                ui.menu_button(
                    RichText::new("Relaciones ▾").small().color(tokens.text_dim),
                    |ui| {
                        for (name, tip) in [
                            (
                                "Coincident",
                                "Coincidente (listo en core, pendiente picking)",
                            ),
                            (
                                "Parallel (||)",
                                "Paralela (listo en core, pendiente picking)",
                            ),
                            (
                                "Perpendicular (⊥)",
                                "Perpendicular (listo en core, pendiente)",
                            ),
                            ("Equal (=)", "Igual longitud (listo en core, pendiente)"),
                            ("Tangent", "Tangente línea-círculo (listo en core)"),
                            ("Symmetric", "Simetría de puntos (listo en core)"),
                            ("Angle / Radius", "Cota angular y radial (listo en core)"),
                        ] {
                            dimmed_menu_item(ui, name, tip, tokens);
                        }
                    },
                );
            });
        });
    });

    // 6. Salir
    ribbon_group(ui, "Salir", tokens, |ui| {
        ui.vertical(|ui| {
            if ui
                .button(
                    RichText::new("Finish Sketch")
                        .strong()
                        .color(tokens.accent_bright),
                )
                .clicked()
            {
                actions.finish_sketch = true;
            }
            if ui.small_button("Cancelar").clicked() {
                sketch.pending_pts.clear();
                state.workspace = WorkspaceKind::Model3D;
            }
        });
    });
}

fn dimmed_menu_item(ui: &mut egui::Ui, label: &str, tip: &str, tokens: ThemeTokens) {
    let color = tokens.text_dim.gamma_multiply(0.55);
    let _ = ui
        .button(
            RichText::new(format!("{label}  (pendiente)"))
                .small()
                .color(color),
        )
        .on_hover_text(tip);
}

fn sketch_tool_btn(
    ui: &mut egui::Ui,
    label: &str,
    glyph: MiniGlyph,
    active: bool,
    tokens: ThemeTokens,
) -> bool {
    let size = Vec2::new(48.0, 38.0);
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
            CornerRadius::same(2),
            fill,
            border,
            egui::StrokeKind::Inside,
        );
        let c = Pos2::new(rect.center().x, rect.top() + 13.0);
        let stroke = Stroke::new(1.5_f32, tokens.accent_bright);
        draw_mini_glyph(ui.painter(), c, glyph, stroke);
        ui.painter().text(
            Pos2::new(rect.center().x, rect.bottom() - 7.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(9.5),
            tokens.text,
        );
    }
    response.clicked()
}

fn draw_mini_glyph(painter: &egui::Painter, c: Pos2, glyph: MiniGlyph, stroke: Stroke) {
    match glyph {
        MiniGlyph::Select => {
            painter.line_segment([c + Vec2::new(-4.0, -5.0), c + Vec2::new(4.0, 4.0)], stroke);
            painter.circle_filled(c + Vec2::new(-4.0, -5.0), 2.0, stroke.color);
        }
        MiniGlyph::Line => {
            painter.line_segment([c + Vec2::new(-7.0, 4.0), c + Vec2::new(7.0, -4.0)], stroke);
        }
        MiniGlyph::Rect => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::new(14.0, 10.0)),
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        MiniGlyph::Circle => {
            painter.circle_stroke(c, 6.0, stroke);
        }
        MiniGlyph::Arc => {
            let pts: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = -0.3 + (i as f32 / 8.0) * 2.1;
                    Pos2::new(c.x + 6.5 * a.cos(), c.y + 3.0 - 6.5 * a.sin())
                })
                .collect();
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
        }
        MiniGlyph::Ellipse => {
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = (i as f32 / 16.0) * std::f32::consts::TAU;
                    Pos2::new(c.x + 8.0 * a.cos(), c.y + 4.5 * a.sin())
                })
                .collect();
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
        }
        MiniGlyph::Slot => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::new(15.0, 8.0)),
                CornerRadius::same(4),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        MiniGlyph::Polygon => {
            let pts: Vec<Pos2> = (0..=6)
                .map(|i| {
                    let a = (i as f32 / 6.0) * std::f32::consts::TAU;
                    Pos2::new(c.x + 6.5 * a.cos(), c.y + 6.5 * a.sin())
                })
                .collect();
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], stroke);
            }
        }
    }
}
