//! Interactive 3D feature gizmos, floating numeric HUD (`F45`), and contextual Property Panel with live ghost preview (`F46`).

use std::sync::Arc;

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2 as EguiVec2};
use glam::Vec3;

use crate::camera::OrbitCamera;
use crate::protocol::MeshData;
use crate::sketch_ui::{SketchShape, SketchState};
use crate::theme::ThemeTokens;
use crate::viewport::GhostMeshData;

const HEAD_ON: EguiVec2 = EguiVec2::new(
    -std::f32::consts::FRAC_1_SQRT_2,
    -std::f32::consts::FRAC_1_SQRT_2,
);
const EXTRUDE_STEPS: [f64; 10] = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
const PX_PER_STEP: f32 = 44.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureOpKind {
    Extrude,
    Revolve,
}

impl FeatureOpKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Extrude => "Extrude",
            Self::Revolve => "Revolve",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtrudeDir {
    Positive,
    Negative,
    Symmetric,
}

impl ExtrudeDir {
    pub fn label(self) -> &'static str {
        match self {
            Self::Positive => "Positive",
            Self::Negative => "Negative",
            Self::Symmetric => "Symmetric",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanMode {
    NewSolid,
    Join,
    Cut,
}

impl BooleanMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::NewSolid => "New Solid",
            Self::Join => "Join",
            Self::Cut => "Cut",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeaturePanelAction {
    None,
    Confirm,
    Cancel,
}

#[derive(Debug, Clone)]
pub struct ActiveFeatureOp {
    pub kind: FeatureOpKind,
    pub target_entity_id: u64,
    pub target_name: String,
    pub origin: Vec3,
    pub normal: Vec3,
    pub axis_origin: Vec3,
    pub axis_dir: Vec3,
    pub profile_2d: Vec<[f32; 2]>,
    pub distance: f64,
    pub angle_deg: f64,
    pub direction: ExtrudeDir,
    pub operation: BooleanMode,
    pub dragging: bool,
    pub drag_start_px: Pos2,
    pub drag_start_val: f64,
    pub step_idx: usize,
    pub active_step: f64,
    pub numeric_buffer: String,
}

#[derive(Default)]
pub struct FeatureOpState {
    pub active: Option<ActiveFeatureOp>,
    pub ghost_version: u64,
    pub ghost_mesh: Option<Arc<GhostMeshData>>,
}

impl FeatureOpState {
    pub fn is_open(&self) -> bool {
        self.active.is_some()
    }

    pub fn open_extrude(
        &mut self,
        target_entity_id: u64,
        target_name: impl Into<String>,
        sketch: &SketchState,
    ) {
        let profile_2d = extract_profile_2d(sketch);
        self.active = Some(ActiveFeatureOp {
            kind: FeatureOpKind::Extrude,
            target_entity_id,
            target_name: target_name.into(),
            origin: Vec3::ZERO,
            normal: Vec3::Z,
            axis_origin: Vec3::ZERO,
            axis_dir: Vec3::Y,
            profile_2d,
            distance: 20.0,
            angle_deg: 360.0,
            direction: ExtrudeDir::Positive,
            operation: BooleanMode::NewSolid,
            dragging: false,
            drag_start_px: Pos2::ZERO,
            drag_start_val: 20.0,
            step_idx: 3,
            active_step: EXTRUDE_STEPS[3],
            numeric_buffer: String::new(),
        });
        self.rebuild_ghost();
    }

    pub fn open_revolve(
        &mut self,
        target_entity_id: u64,
        target_name: impl Into<String>,
        sketch: &SketchState,
    ) {
        let profile_2d = extract_revolve_profile_2d(sketch);
        self.active = Some(ActiveFeatureOp {
            kind: FeatureOpKind::Revolve,
            target_entity_id,
            target_name: target_name.into(),
            origin: Vec3::new(10.0, 0.0, 0.0),
            normal: Vec3::Z,
            axis_origin: Vec3::ZERO,
            axis_dir: Vec3::Y,
            profile_2d,
            distance: 20.0,
            angle_deg: 270.0,
            direction: ExtrudeDir::Positive,
            operation: BooleanMode::NewSolid,
            dragging: false,
            drag_start_px: Pos2::ZERO,
            drag_start_val: 270.0,
            step_idx: 3,
            active_step: 5.0,
            numeric_buffer: String::new(),
        });
        self.rebuild_ghost();
    }

    pub fn close(&mut self) {
        self.active = None;
        self.ghost_mesh = None;
    }

    /// Autocloses the contextual Property Panel and clears ghost preview if the target entity was deleted (`F46`).
    pub fn sync_entity_alive(&mut self, active_entity_id: Option<u64>) {
        let Some(op) = &self.active else {
            return;
        };
        if active_entity_id != Some(op.target_entity_id) {
            self.close();
        }
    }

    pub fn rebuild_ghost(&mut self) {
        let Some(op) = &self.active else {
            self.ghost_mesh = None;
            return;
        };
        let mesh = match op.kind {
            FeatureOpKind::Extrude => {
                build_extrude_ghost(&op.profile_2d, op.distance, op.direction)
            }
            FeatureOpKind::Revolve => build_revolve_ghost(&op.profile_2d, op.angle_deg),
        };
        let (color, edge_color) = match op.operation {
            BooleanMode::Cut => ([0.95, 0.30, 0.25, 0.38], [1.0, 0.45, 0.38]),
            BooleanMode::NewSolid | BooleanMode::Join => {
                ([0.20, 0.72, 0.98, 0.34], [0.42, 0.86, 1.0])
            }
        };
        self.ghost_version = self.ghost_version.wrapping_add(1).max(1);
        self.ghost_mesh = Some(Arc::new(GhostMeshData {
            mesh,
            color,
            edge_color,
        }));
    }
}

/// Draws the 3D interactive gizmo + floating cursor HUD (`F45`). Returns `true` if pointer is interacting with the gizmo.
pub fn draw_feature_gizmo(
    ui: &egui::Ui,
    rect: Rect,
    camera: &OrbitCamera,
    state: &mut FeatureOpState,
    tokens: ThemeTokens,
) -> bool {
    let ctx = ui.ctx();
    let Some(op) = state.active.as_mut() else {
        return false;
    };

    let mut changed = false;
    let mut confirm = false;
    let mut cancel = false;

    if !ctx.wants_keyboard_input() {
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Text(txt) = ev {
                    for ch in txt.chars() {
                        if ch.is_ascii_digit() || matches!(ch, '.' | ',' | '-') {
                            op.numeric_buffer.push(ch);
                        }
                    }
                }
            }
            if i.key_pressed(egui::Key::Backspace) {
                op.numeric_buffer.pop();
            }
            if i.key_pressed(egui::Key::Enter) {
                if let Some(val) = parse_decimal(&op.numeric_buffer) {
                    match op.kind {
                        FeatureOpKind::Extrude => op.distance = val.clamp(-500.0, 500.0),
                        FeatureOpKind::Revolve => op.angle_deg = val.clamp(1.0, 360.0),
                    }
                    op.numeric_buffer.clear();
                    changed = true;
                } else {
                    confirm = true;
                }
            }
            if i.key_pressed(egui::Key::Escape) {
                cancel = true;
            }
        });
    }

    if cancel {
        state.close();
        return false;
    }

    let op = state.active.as_mut().expect("active op");
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("feature_gizmo_layer"),
    ));

    let (handle_pos, axis_screen_dir, label_text) = match op.kind {
        FeatureOpKind::Extrude => {
            let signed_d = match op.direction {
                ExtrudeDir::Negative => -op.distance.abs(),
                _ => op.distance,
            } as f32;
            let tip_world = op.origin + op.normal * signed_d;
            let base_px = camera.project_world(op.origin, rect);
            let tip_px = camera.project_world(tip_world, rect);
            let (p0, p1) = match (base_px, tip_px) {
                (Some(a), Some(b)) => {
                    let diff = b - a;
                    if diff.length() < 14.0 {
                        (a, a + HEAD_ON * 48.0)
                    } else {
                        (a, b)
                    }
                }
                _ => (rect.center(), rect.center() + HEAD_ON * 48.0),
            };
            let dir = (p1 - p0).normalized();
            let dir = if dir.length_sq() < 0.01 { HEAD_ON } else { dir };

            let color = match op.operation {
                BooleanMode::Cut => Color32::from_rgb(248, 113, 113),
                _ => tokens.accent_bright,
            };
            painter.line_segment([p0, p1], Stroke::new(2.5_f32, color));
            let perp = EguiVec2::new(-dir.y, dir.x);
            let arrow_base = p1 - dir * 12.0;
            painter.add(egui::Shape::convex_polygon(
                vec![p1, arrow_base + perp * 5.0, arrow_base - perp * 5.0],
                color,
                Stroke::NONE,
            ));
            let lbl = if op.numeric_buffer.is_empty() {
                format!("{:+.1} mm", op.distance)
            } else {
                format!("{} mm", op.numeric_buffer)
            };
            (p1, dir, lbl)
        }
        FeatureOpKind::Revolve => {
            let rad = (op.angle_deg as f32).to_radians();
            let radius = 14.0_f32;
            let segments = 28;
            let mut pts = Vec::with_capacity(segments + 1);
            for i in 0..=segments {
                let t = rad * (i as f32 / segments as f32);
                let w = op.axis_origin + Vec3::new(radius * t.cos(), 0.0, radius * t.sin());
                if let Some(p) = camera.project_world(w, rect) {
                    pts.push(p);
                }
            }
            if pts.len() >= 2 {
                painter.add(egui::Shape::line(
                    pts.clone(),
                    Stroke::new(2.2_f32, tokens.accent_bright),
                ));
            }
            if let (Some(a0), Some(a1)) = (
                camera.project_world(op.axis_origin - op.axis_dir * 18.0, rect),
                camera.project_world(op.axis_origin + op.axis_dir * 18.0, rect),
            ) {
                painter.line_segment(
                    [a0, a1],
                    Stroke::new(1.5_f32, Color32::from_rgb(250, 204, 21)),
                );
            }
            let tip = pts
                .last()
                .copied()
                .unwrap_or_else(|| rect.center() + EguiVec2::new(40.0, -20.0));
            let prev = pts
                .get(pts.len().saturating_sub(2))
                .copied()
                .unwrap_or(tip - EguiVec2::new(1.0, 0.0));
            let dir = (tip - prev).normalized();
            let dir = if dir.length_sq() < 0.01 {
                EguiVec2::new(1.0, 0.0)
            } else {
                dir
            };
            let lbl = if op.numeric_buffer.is_empty() {
                format!("{:.1}°", op.angle_deg)
            } else {
                format!("{}°", op.numeric_buffer)
            };
            (tip, dir, lbl)
        }
    };

    let handle_rect = Rect::from_center_size(handle_pos, EguiVec2::splat(22.0));
    let id = egui::Id::new("feature_gizmo_handle");
    let resp = ui.interact(handle_rect, id, Sense::drag());

    let ring_color = if resp.hovered() || resp.dragged() || op.dragging {
        Color32::WHITE
    } else {
        tokens.accent_bright
    };
    painter.circle_filled(handle_pos, 6.5, tokens.bg_panel);
    painter.circle_stroke(handle_pos, 6.5, Stroke::new(2.2_f32, ring_color));

    if resp.drag_started() {
        op.dragging = true;
        op.drag_start_px = resp.interact_pointer_pos().unwrap_or(handle_pos);
        op.drag_start_val = match op.kind {
            FeatureOpKind::Extrude => op.distance,
            FeatureOpKind::Revolve => op.angle_deg,
        };
    }

    if op.dragging && resp.dragged() {
        let cur = ctx.pointer_latest_pos().unwrap_or(handle_pos);
        let delta = cur - op.drag_start_px;
        let free = ctx.input(|i| i.modifiers.alt || i.modifiers.ctrl);
        match op.kind {
            FeatureOpKind::Extrude => {
                let lateral = delta.x;
                let moved_steps = (lateral / PX_PER_STEP).round() as i64;
                let idx = (3_i64 + moved_steps).clamp(0, EXTRUDE_STEPS.len() as i64 - 1) as usize;
                op.step_idx = idx;
                op.active_step = EXTRUDE_STEPS[idx];
                let raw_mm = delta.dot(axis_screen_dir) as f64 * (camera.distance as f64 * 0.012);
                let raw_val = op.drag_start_val + raw_mm;
                let next = if free {
                    raw_val
                } else {
                    (raw_val / op.active_step).round() * op.active_step
                };
                if (next - op.distance).abs() > 1e-6 {
                    op.distance = next.clamp(-500.0, 500.0);
                    changed = true;
                }
            }
            FeatureOpKind::Revolve => {
                op.active_step = 5.0;
                let raw_deg = op.drag_start_val + delta.dot(axis_screen_dir) as f64 * 0.75;
                let next = if free {
                    raw_deg
                } else {
                    (raw_deg / 5.0).round() * 5.0
                };
                let next = next.clamp(1.0, 360.0);
                if (next - op.angle_deg).abs() > 1e-6 {
                    op.angle_deg = next;
                    changed = true;
                }
            }
        }
    }

    if resp.drag_stopped() {
        op.dragging = false;
    }

    // Floating numeric HUD beside cursor or gizmo tip (`F45`).
    let hud_anchor = if op.dragging {
        ctx.pointer_latest_pos().unwrap_or(handle_pos) + EguiVec2::new(16.0, -24.0)
    } else {
        handle_pos + EguiVec2::new(14.0, -22.0)
    };
    let step_note = match op.kind {
        FeatureOpKind::Extrude => format!("step {:.2} mm", op.active_step),
        FeatureOpKind::Revolve => "step 5°".to_string(),
    };
    let hud_text = format!("{}  ({step_note})", label_text);
    let galley = painter.layout_no_wrap(hud_text, egui::FontId::monospace(12.0), Color32::WHITE);
    let hud_rect = Rect::from_min_size(hud_anchor, galley.size() + EguiVec2::new(14.0, 8.0));
    painter.rect_filled(
        hud_rect,
        4.0,
        Color32::from_rgba_unmultiplied(18, 22, 28, 232),
    );
    painter.rect_stroke(
        hud_rect,
        4.0,
        Stroke::new(1.0_f32, tokens.accent_bright),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        hud_rect.min + EguiVec2::new(7.0, 4.0),
        galley,
        Color32::WHITE,
    );

    let interacting = resp.hovered() || resp.dragged() || op.dragging;
    if changed {
        state.rebuild_ghost();
    }
    if confirm {
        state.close();
    }
    interacting
}

/// Draws the contextual Property Panel for `Extrude` / `Revolve` with live ghost preview (`F46`).
pub fn draw_feature_property_panel(
    ctx: &egui::Context,
    state: &mut FeatureOpState,
    tokens: ThemeTokens,
) -> FeaturePanelAction {
    let Some(op) = state.active.as_mut() else {
        return FeaturePanelAction::None;
    };

    let mut changed = false;
    let mut action = FeaturePanelAction::None;
    let title = format!("{} — {}", op.kind.title(), op.target_name);

    egui::Window::new(title)
        .default_pos([255.0, 170.0])
        .default_width(260.0)
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!(
                    "Target: {} (ID #{})",
                    op.target_name, op.target_entity_id
                ))
                .small()
                .color(tokens.accent_bright),
            );
            ui.separator();

            egui::Grid::new("feature_op_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    match op.kind {
                        FeatureOpKind::Extrude => {
                            ui.label("Distance:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut op.distance)
                                        .range(-500.0..=500.0)
                                        .speed(0.25)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Direction:");
                            ui.horizontal(|ui| {
                                for dir in [
                                    ExtrudeDir::Positive,
                                    ExtrudeDir::Negative,
                                    ExtrudeDir::Symmetric,
                                ] {
                                    if ui
                                        .selectable_label(op.direction == dir, dir.label())
                                        .clicked()
                                    {
                                        op.direction = dir;
                                        changed = true;
                                    }
                                }
                            });
                            ui.end_row();
                        }
                        FeatureOpKind::Revolve => {
                            ui.label("Angle:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut op.angle_deg)
                                        .range(1.0..=360.0)
                                        .speed(1.0)
                                        .suffix("°"),
                                )
                                .changed();
                            ui.end_row();
                        }
                    }

                    ui.label("Operation:");
                    ui.horizontal(|ui| {
                        for mode in [BooleanMode::NewSolid, BooleanMode::Join, BooleanMode::Cut] {
                            if ui
                                .selectable_label(op.operation == mode, mode.label())
                                .clicked()
                            {
                                op.operation = mode;
                                changed = true;
                            }
                        }
                    });
                    ui.end_row();
                });

            ui.add_space(6.0);
            ui.label(
                RichText::new("Ghost preview active • Alt/Ctrl = free drag • Esc = cancel")
                    .small()
                    .color(tokens.text_dim),
            );
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    action = FeaturePanelAction::Confirm;
                }
                if ui.button("Cancel").clicked() {
                    action = FeaturePanelAction::Cancel;
                }
            });
        });

    if changed {
        state.rebuild_ghost();
    }
    action
}

fn parse_decimal(raw: &str) -> Option<f64> {
    let normalized = raw.trim().replace(',', ".");
    if normalized.is_empty() {
        return None;
    }
    normalized.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn extract_profile_2d(sketch: &SketchState) -> Vec<[f32; 2]> {
    for shape in &sketch.shapes {
        if let SketchShape::Circle { center, radius, .. } = shape {
            let n = 24;
            return (0..n)
                .map(|i| {
                    let a = std::f32::consts::TAU * (i as f32 / n as f32);
                    [
                        center[0] as f32 + (*radius as f32) * a.cos(),
                        center[1] as f32 + (*radius as f32) * a.sin(),
                    ]
                })
                .collect();
        }
    }
    vec![[-10.0, -7.5], [10.0, -7.5], [10.0, 7.5], [-10.0, 7.5]]
}

fn extract_revolve_profile_2d(sketch: &SketchState) -> Vec<[f32; 2]> {
    for shape in &sketch.shapes {
        if let SketchShape::Circle { center, radius, .. } = shape {
            let n = 16;
            let cx = (center[0].abs().max(radius + 4.0)) as f32;
            let cy = center[1] as f32;
            let r = (*radius as f32).max(1.0);
            return (0..n)
                .map(|i| {
                    let a = std::f32::consts::TAU * (i as f32 / n as f32);
                    [cx + r * a.cos(), cy + r * a.sin()]
                })
                .collect();
        }
    }
    vec![[8.0, -6.0], [16.0, -6.0], [16.0, 6.0], [8.0, 6.0]]
}

fn build_extrude_ghost(profile: &[[f32; 2]], distance: f64, dir: ExtrudeDir) -> MeshData {
    let n = profile.len();
    if n < 3 {
        return MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            edge_lines: Vec::new(),
        };
    }

    let d = distance as f32;
    let (z0, z1) = match dir {
        ExtrudeDir::Positive => {
            if d >= 0.0 {
                (0.0, d.max(0.05))
            } else {
                (d.min(-0.05), 0.0)
            }
        }
        ExtrudeDir::Negative => {
            let abs_d = d.abs().max(0.05);
            (-abs_d, 0.0)
        }
        ExtrudeDir::Symmetric => {
            let half = (d.abs() * 0.5).max(0.05);
            (-half, half)
        }
    };

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut edge_lines = Vec::new();

    // Bottom cap
    let bot_center = positions.len() as u32;
    let cx: f32 = profile.iter().map(|p| p[0]).sum::<f32>() / n as f32;
    let cy: f32 = profile.iter().map(|p| p[1]).sum::<f32>() / n as f32;
    positions.push([cx, cy, z0]);
    normals.push([0.0, 0.0, -1.0]);
    for p in profile {
        positions.push([p[0], p[1], z0]);
        normals.push([0.0, 0.0, -1.0]);
    }
    for i in 0..n {
        let next = (i + 1) % n;
        indices.extend_from_slice(&[
            bot_center,
            bot_center + 1 + next as u32,
            bot_center + 1 + i as u32,
        ]);
    }

    // Top cap
    let top_center = positions.len() as u32;
    positions.push([cx, cy, z1]);
    normals.push([0.0, 0.0, 1.0]);
    for p in profile {
        positions.push([p[0], p[1], z1]);
        normals.push([0.0, 0.0, 1.0]);
    }
    for i in 0..n {
        let next = (i + 1) % n;
        indices.extend_from_slice(&[
            top_center,
            top_center + 1 + i as u32,
            top_center + 1 + next as u32,
        ]);
    }

    // Side walls + crisp edges
    for i in 0..n {
        let a = profile[i];
        let b = profile[(i + 1) % n];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dx * dx + dy * dy).sqrt().max(1e-5);
        let nx = dy / len;
        let ny = -dx / len;
        let base = positions.len() as u32;
        positions.extend_from_slice(&[
            [a[0], a[1], z0],
            [b[0], b[1], z0],
            [b[0], b[1], z1],
            [a[0], a[1], z1],
        ]);
        normals.extend_from_slice(&[[nx, ny, 0.0]; 4]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);

        edge_lines.extend_from_slice(&[
            [a[0], a[1], z0],
            [b[0], b[1], z0],
            [a[0], a[1], z1],
            [b[0], b[1], z1],
            [a[0], a[1], z0],
            [a[0], a[1], z1],
        ]);
    }

    MeshData {
        positions,
        normals,
        indices,
        edge_lines,
    }
}

fn build_revolve_ghost(profile: &[[f32; 2]], angle_deg: f64) -> MeshData {
    let n = profile.len();
    if n < 3 {
        return MeshData {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            edge_lines: Vec::new(),
        };
    }

    let angle_rad = (angle_deg.clamp(1.0, 360.0) as f32).to_radians();
    let steps = ((angle_deg / 10.0).ceil() as usize).clamp(6, 48);

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut edge_lines = Vec::new();

    for s in 0..=steps {
        let t = angle_rad * (s as f32 / steps as f32);
        let ct = t.cos();
        let st = t.sin();
        for p in profile {
            let r = p[0];
            let y = p[1];
            let pos = [r * ct, y, r * st];
            let nrm = Vec3::new(ct, 0.0, st).normalize_or_zero();
            positions.push(pos);
            normals.push([nrm.x, nrm.y, nrm.z]);
        }
    }

    for s in 0..steps {
        let row0 = (s * n) as u32;
        let row1 = ((s + 1) * n) as u32;
        for i in 0..n {
            let next = ((i + 1) % n) as u32;
            let a = row0 + i as u32;
            let b = row0 + next;
            let c = row1 + next;
            let d = row1 + i as u32;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
            edge_lines.extend_from_slice(&[positions[a as usize], positions[d as usize]]);
            if s == 0 || s + 1 == steps {
                edge_lines.extend_from_slice(&[positions[a as usize], positions[b as usize]]);
            }
        }
    }

    MeshData {
        positions,
        normals,
        indices,
        edge_lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autoclose_when_target_entity_deleted() {
        let sketch = SketchState::default();
        let mut state = FeatureOpState::default();
        state.open_extrude(42, "Box1", &sketch);
        assert!(state.is_open());
        assert!(state.ghost_mesh.is_some());

        state.sync_entity_alive(Some(42));
        assert!(state.is_open());

        state.sync_entity_alive(None);
        assert!(!state.is_open());
        assert!(state.ghost_mesh.is_none());
    }

    #[test]
    fn extrude_and_revolve_ghost_meshes_have_geometry() {
        let profile = vec![[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]];
        let ext = build_extrude_ghost(&profile, 15.0, ExtrudeDir::Symmetric);
        assert!(!ext.positions.is_empty());
        assert!(!ext.indices.is_empty());
        assert!(!ext.edge_lines.is_empty());

        let rev_profile = vec![[8.0, -4.0], [14.0, -4.0], [14.0, 4.0], [8.0, 4.0]];
        let rev = build_revolve_ghost(&rev_profile, 180.0);
        assert!(!rev.positions.is_empty());
        assert!(!rev.indices.is_empty());
        assert!(!rev.edge_lines.is_empty());
    }

    #[test]
    fn parse_decimal_supports_comma_and_dot() {
        assert_eq!(parse_decimal("12,5"), Some(12.5));
        assert_eq!(parse_decimal("-3.25"), Some(-3.25));
        assert_eq!(parse_decimal(""), None);
    }
}
