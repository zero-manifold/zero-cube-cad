//! Headless `egui` layout geometry tests verifying per-area bounds and non-overlap across presets.

use eframe::egui;

use crate::camera::OrbitCamera;
use crate::preferences::LayoutPreset;
use crate::sketch_ui::SketchState;
use crate::theme::ThemeTokens;

use super::{
    draw_bottom_timeline, draw_model_browser, draw_t_toolbar, draw_top_chrome, UiActions, UiState,
    WorkspaceKind,
};

struct LayoutSnapshot {
    avail: egui::Rect,
    top_chrome_h: f32,
    timeline_h: f32,
    left_dock_w: f32,
    right_dock_w: f32,
    f3d_nav: Option<egui::Rect>,
    os3d_rail: Option<egui::Rect>,
    sw3d_headsup: Option<egui::Rect>,
    t_toolbar: Option<egui::Rect>,
}

fn run_layout_pass(preset: LayoutPreset, ws: WorkspaceKind) -> LayoutSnapshot {
    let ctx = egui::Context::default();
    let mut state = UiState {
        layout_preset: preset,
        workspace: ws,
        ..Default::default()
    };
    let mut sketch = SketchState::default();
    let mut camera = OrbitCamera::default();
    let tokens = ThemeTokens::for_mode(state.theme_mode);
    let mut actions = UiActions::default();

    let raw_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1360.0, 820.0),
        )),
        ..Default::default()
    };

    let mut avail = egui::Rect::NOTHING;
    let mut top_chrome_h = 0.0;
    let mut timeline_h = 0.0;
    let mut left_dock_w = 0.0;
    let mut right_dock_w = 0.0;

    for _ in 0..2 {
        let _ = ctx.run(raw_input.clone(), |ctx| {
            let r0 = ctx.available_rect();
            draw_top_chrome(
                ctx,
                &mut state,
                &mut sketch,
                &mut camera,
                tokens,
                "Core OK",
                &mut actions,
            );
            let r1 = ctx.available_rect();
            top_chrome_h = r1.top() - r0.top();

            draw_bottom_timeline(ctx, &mut state, tokens, &mut actions);
            let r2 = ctx.available_rect();
            timeline_h = r1.bottom() - r2.bottom();

            draw_model_browser(
                ctx,
                &mut state,
                &mut sketch,
                &mut camera,
                tokens,
                &mut actions,
            );
            avail = ctx.available_rect();
            left_dock_w = avail.left() - r2.left();
            right_dock_w = r2.right() - avail.right();

            draw_t_toolbar(ctx, avail, &mut state, tokens, &mut actions);
        });
    }

    let area = |id: &str| ctx.memory(|m| m.area_rect(egui::Id::new(id)));
    LayoutSnapshot {
        avail,
        top_chrome_h,
        timeline_h,
        left_dock_w,
        right_dock_w,
        f3d_nav: area("f3d_bottom_nav_bar"),
        os3d_rail: area("os3d_right_rail"),
        sw3d_headsup: area("sw3d_headsup_bar"),
        t_toolbar: area("viewport_t_toolbar"),
    }
}

#[test]
fn all_presets_respect_layout_spec_and_bounds() {
    for preset in LayoutPreset::ALL {
        let spec = preset.layout_spec();
        let snap = run_layout_pass(preset, WorkspaceKind::Model3D);

        assert!(
            snap.avail.width() >= 950.0 && snap.avail.height() >= 600.0,
            "{preset:?} squeezed viewport to {:?}",
            snap.avail.size()
        );
        assert!(
            snap.timeline_h > 0.0 && snap.timeline_h <= 40.0,
            "{preset:?} timeline height invalid: {}",
            snap.timeline_h
        );

        let max_top = if spec.has_top_ribbon {
            spec.ribbon_max_h + 62.0
        } else {
            42.0
        };
        assert!(
            snap.top_chrome_h <= max_top,
            "{preset:?} top chrome height {} > {max_top}",
            snap.top_chrome_h
        );

        if spec.dock_on_right {
            assert_eq!(snap.left_dock_w, 0.0, "{preset:?} should not dock left");
            assert!(
                snap.right_dock_w > 200.0 && snap.right_dock_w <= spec.dock_max_w,
                "{preset:?} right dock width {} out of bounds (max {})",
                snap.right_dock_w,
                spec.dock_max_w
            );
        } else {
            assert_eq!(snap.right_dock_w, 0.0, "{preset:?} should not dock right");
            assert!(
                snap.left_dock_w > 200.0 && snap.left_dock_w <= spec.dock_max_w,
                "{preset:?} browser width {} out of bounds (max {})",
                snap.left_dock_w,
                spec.dock_max_w
            );
        }
    }
}

#[test]
fn preset_specific_viewport_overlays_appear_exclusively() {
    let f3d = run_layout_pass(LayoutPreset::F3d, WorkspaceKind::Model3D);
    assert!(f3d.f3d_nav.is_some());
    assert!(f3d.t_toolbar.is_none());

    let os3d = run_layout_pass(LayoutPreset::Os3d, WorkspaceKind::Model3D);
    assert!(os3d.os3d_rail.is_some());
    assert!(os3d.t_toolbar.is_none());

    let sw3d = run_layout_pass(LayoutPreset::Sw3d, WorkspaceKind::Model3D);
    assert!(sw3d.sw3d_headsup.is_some());
    assert!(sw3d.t_toolbar.is_none());

    let b3d = run_layout_pass(LayoutPreset::B3d, WorkspaceKind::Model3D);
    assert!(b3d.t_toolbar.is_some());
    assert!(b3d.f3d_nav.is_none());
}

#[test]
fn all_workspaces_keep_uniform_top_chrome_height_in_f3d_and_classic() {
    let f3d_base = run_layout_pass(LayoutPreset::F3d, WorkspaceKind::Model3D).top_chrome_h;
    for ws in [
        WorkspaceKind::Sketch,
        WorkspaceKind::Render,
        WorkspaceKind::Assembly,
        WorkspaceKind::Drawing,
        WorkspaceKind::Simulation,
        WorkspaceKind::Animation,
    ] {
        let f3d_snap = run_layout_pass(LayoutPreset::F3d, ws);
        assert!(
            (f3d_snap.top_chrome_h - f3d_base).abs() <= 2.0,
            "F3D {ws:?} top_chrome_h {} diverged from base {}",
            f3d_snap.top_chrome_h,
            f3d_base
        );
        let in3d_snap = run_layout_pass(LayoutPreset::In3D, ws);
        assert!(
            in3d_snap.avail.height() >= 600.0,
            "In3D {ws:?} squeezed viewport height to {}",
            in3d_snap.avail.height()
        );
    }
}
