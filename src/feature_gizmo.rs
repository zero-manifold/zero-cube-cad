//! Interactive 3D feature gizmo and floating numeric HUD.

use eframe::egui::{self, Color32, Rect, Sense, Stroke, Vec2 as EguiVec2};
use glam::Vec3;

use crate::camera::OrbitCamera;
use crate::feature_op::{BooleanMode, ExtrudeDir, FeatureOpKind, FeatureOpState};
use crate::theme::ThemeTokens;

const HEAD_ON: EguiVec2 = EguiVec2::new(
    -std::f32::consts::FRAC_1_SQRT_2,
    -std::f32::consts::FRAC_1_SQRT_2,
);
pub(crate) const EXTRUDE_STEPS: [f64; 10] = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
const PX_PER_STEP: f32 = 44.0;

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

pub(crate) fn parse_decimal(raw: &str) -> Option<f64> {
    let normalized = raw.trim().replace(',', ".");
    if normalized.is_empty() {
        return None;
    }
    normalized.parse::<f64>().ok().filter(|v| v.is_finite())
}
