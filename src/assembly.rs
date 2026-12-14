//! Multi-body Assembly workspace (`Ciclo 3 #9`): insert parts, move with gizmo, and simple mates.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};

use crate::camera::OrbitCamera;
use crate::protocol::MeshData;
use crate::theme::ThemeTokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MateKind {
    CoincidentZ,
    ConcentricXY,
    DistanceX,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssemblyMate {
    pub a: usize,
    pub b: usize,
    pub kind: MateKind,
    pub offset: f32,
}

#[derive(Debug, Clone)]
pub struct AssemblyPart {
    pub name: String,
    pub local_mesh: MeshData,
    pub translation: [f32; 3],
    pub yaw_deg: f32,
    pub grounded: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AssemblyActions {
    pub insert_active: bool,
    pub changed: bool,
}

pub struct AssemblyState {
    pub parts: Vec<AssemblyPart>,
    pub selected: Option<usize>,
    pub mates: Vec<AssemblyMate>,
    pub mate_offset: f32,
}

impl Default for AssemblyState {
    fn default() -> Self {
        Self {
            parts: Vec::new(),
            selected: None,
            mates: Vec::new(),
            mate_offset: 25.0,
        }
    }
}

impl AssemblyState {
    pub fn insert_part(&mut self, base_name: &str, mesh: &MeshData) {
        let idx = self.parts.len();
        let grounded = idx == 0;
        let tx = if grounded { 0.0 } else { (idx as f32) * 30.0 };
        self.parts.push(AssemblyPart {
            name: format!("{base_name}_{}", idx + 1),
            local_mesh: mesh.clone(),
            translation: [tx, 0.0, 0.0],
            yaw_deg: 0.0,
            grounded,
        });
        self.selected = Some(idx);
    }

    pub fn apply_mate(&mut self, a: usize, b: usize, kind: MateKind, offset: f32) -> bool {
        if a == b || a >= self.parts.len() || b >= self.parts.len() || self.parts[b].grounded {
            return false;
        }
        let pa = self.parts[a].translation;
        match kind {
            MateKind::CoincidentZ => self.parts[b].translation[2] = pa[2] + offset,
            MateKind::ConcentricXY => {
                self.parts[b].translation[0] = pa[0];
                self.parts[b].translation[1] = pa[1];
            }
            MateKind::DistanceX => self.parts[b].translation[0] = pa[0] + offset,
        }
        self.mates.push(AssemblyMate { a, b, kind, offset });
        true
    }

    pub fn compose_mesh(&self) -> Option<MeshData> {
        if self.parts.is_empty() {
            return None;
        }
        let mut out = MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            edge_lines: Vec::new(),
        };
        for part in &self.parts {
            let (s, c) = part.yaw_deg.to_radians().sin_cos();
            let [tx, ty, tz] = part.translation;
            let rot_pt = |p: [f32; 3]| -> [f32; 3] {
                [
                    p[0] * c - p[1] * s + tx,
                    p[0] * s + p[1] * c + ty,
                    p[2] + tz,
                ]
            };
            let rot_n =
                |n: [f32; 3]| -> [f32; 3] { [n[0] * c - n[1] * s, n[0] * s + n[1] * c, n[2]] };

            let base_v = out.positions.len() as u32;
            for &p in &part.local_mesh.positions {
                out.positions.push(rot_pt(p));
            }
            for &n in &part.local_mesh.normals {
                out.normals.push(rot_n(n));
            }
            for &idx in &part.local_mesh.indices {
                out.indices.push(base_v + idx);
            }
            for &lv in &part.local_mesh.edge_lines {
                out.edge_lines.push(rot_pt(lv));
            }
        }
        Some(out)
    }
}

pub fn draw_assembly_gizmo(
    ui: &egui::Ui,
    rect: Rect,
    camera: &OrbitCamera,
    state: &mut AssemblyState,
) -> bool {
    let Some(sel) = state.selected else {
        return false;
    };
    let Some(part) = state.parts.get_mut(sel) else {
        return false;
    };
    if part.grounded {
        return false;
    }

    let center_3d = glam::Vec3::from_array(part.translation);
    let Some(origin) = camera.project_world(center_3d, rect) else {
        return false;
    };
    let painter = ui.painter_at(rect);
    let mut changed = false;

    let axes = [
        ("X", glam::Vec3::X, Color32::from_rgb(239, 68, 68), 0usize),
        ("Y", glam::Vec3::Y, Color32::from_rgb(34, 197, 94), 1usize),
        ("Z", glam::Vec3::Z, Color32::from_rgb(59, 130, 246), 2usize),
    ];

    for (label, axis, color, comp) in axes {
        let Some(tip) = camera.project_world(center_3d + axis * 12.0, rect) else {
            continue;
        };
        painter.line_segment([origin, tip], Stroke::new(2.2_f32, color));
        let handle_rect = Rect::from_center_size(tip, egui::Vec2::splat(16.0));
        let resp = ui.interact(
            handle_rect,
            ui.id().with(("asm_gizmo", comp)),
            egui::Sense::drag(),
        );
        if resp.dragged() {
            let delta = resp.drag_delta();
            let dir_2d = (tip - origin).normalized();
            let proj = delta.dot(dir_2d);
            part.translation[comp] += proj * 0.25;
            changed = true;
        }
        painter.circle_filled(tip, 5.0, color);
        painter.text(
            Pos2::new(tip.x + 8.0, tip.y - 6.0),
            egui::Align2::LEFT_BOTTOM,
            label,
            egui::FontId::proportional(11.0),
            color,
        );
    }
    changed
}

pub fn draw_assembly_panel(
    ctx: &egui::Context,
    state: &mut AssemblyState,
    tokens: &ThemeTokens,
) -> AssemblyActions {
    let mut actions = AssemblyActions::default();

    egui::SidePanel::right("assembly_panel")
        .default_width(265.0)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_viewport)
                .inner_margin(egui::Margin::same(6)),
        )
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(8))
                .stroke(Stroke::new(1.0_f32, tokens.border))
                .show(ui, |ui| {
                    ui.strong("Ensamblaje — Mates");
                    ui.add_space(4.0);
                    if ui.button("+ Insertar Parte Activa").clicked() {
                        actions.insert_active = true;
                    }
                    ui.separator();

                    for idx in 0..state.parts.len() {
                        let is_sel = state.selected == Some(idx);
                        let tag = if state.parts[idx].grounded {
                            " [Fija]"
                        } else {
                            ""
                        };
                        if ui
                            .selectable_label(is_sel, format!("{}{tag}", state.parts[idx].name))
                            .clicked()
                        {
                            state.selected = Some(idx);
                        }
                    }

                    if let Some(sel) = state.selected {
                        if let Some(part) = state.parts.get_mut(sel) {
                            ui.separator();
                            ui.label(RichText::new(format!("Transform: {}", part.name)).strong());
                            ui.horizontal(|ui| {
                                for (lbl, c) in [("X:", 0), ("Y:", 1), ("Z:", 2)] {
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut part.translation[c])
                                                .prefix(lbl)
                                                .speed(0.5),
                                        )
                                        .changed()
                                    {
                                        actions.changed = true;
                                    }
                                }
                            });
                            if ui
                                .add(
                                    egui::DragValue::new(&mut part.yaw_deg)
                                        .prefix("Yaw°:")
                                        .speed(1.0),
                                )
                                .changed()
                            {
                                actions.changed = true;
                            }

                            if sel > 0 && !part.grounded {
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.label("Mate con Parte 1:");
                                    ui.add(
                                        egui::DragValue::new(&mut state.mate_offset)
                                            .prefix("off:")
                                            .speed(0.5),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    if ui.small_button("Coincident Z").clicked()
                                        && state.apply_mate(0, sel, MateKind::CoincidentZ, 0.0)
                                    {
                                        actions.changed = true;
                                    }
                                    if ui.small_button("Concentric XY").clicked()
                                        && state.apply_mate(0, sel, MateKind::ConcentricXY, 0.0)
                                    {
                                        actions.changed = true;
                                    }
                                    if ui.small_button("Dist X").clicked()
                                        && state.apply_mate(
                                            0,
                                            sel,
                                            MateKind::DistanceX,
                                            state.mate_offset,
                                        )
                                    {
                                        actions.changed = true;
                                    }
                                });
                            }
                        }
                    }
                });
        });

    actions
}
