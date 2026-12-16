#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Lightweight UI-only preview binary (`cargo run --bin ui_preview`) without `wgpu` 3D or `zc-server`.

use eframe::egui;
use zero_cube_cad::camera::OrbitCamera;
use zero_cube_cad::preferences::draw_preferences_window;
use zero_cube_cad::sketch_planes::draw_reference_planes_3d;
use zero_cube_cad::sketch_ui::SketchState;
use zero_cube_cad::theme::ThemeTokens;
use zero_cube_cad::ui::{
    draw_agentic_dock, draw_bottom_timeline, draw_model_browser, draw_t_toolbar, draw_top_chrome,
    draw_viewport_overlays, UiActions, UiState, WorkspaceKind,
};

#[derive(Default)]
struct UiPreviewApp {
    ui_state: UiState,
    sketch: SketchState,
    camera: OrbitCamera,
}

impl eframe::App for UiPreviewApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Comma)) {
            self.ui_state.show_preferences = !self.ui_state.show_preferences;
        }
        let tokens = ThemeTokens::for_mode(self.ui_state.theme_mode)
            .with_workspace_accent(self.ui_state.workspace, self.ui_state.accent_follows_tab);
        tokens.apply(ctx, self.ui_state.theme_mode);
        let mut actions = UiActions::default();

        draw_top_chrome(
            ctx,
            &mut self.ui_state,
            &mut self.sketch,
            &mut self.camera,
            tokens,
            "UI Preview",
            &mut actions,
        );
        draw_bottom_timeline(ctx, &mut self.ui_state, tokens, &mut actions);
        draw_agentic_dock(ctx, &mut self.ui_state, tokens, &mut actions);
        draw_model_browser(
            ctx,
            &mut self.ui_state,
            &mut self.sketch,
            &mut self.camera,
            tokens,
            &mut actions,
        );

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(tokens.bg_viewport))
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                draw_t_toolbar(ctx, rect, &mut self.ui_state, tokens, &mut actions);
                if self.ui_state.show_origin {
                    let vp_painter = ui.painter_at(rect);
                    let awaiting = self.ui_state.workspace == WorkspaceKind::Sketch
                        && self.sketch.awaiting_plane;
                    if let Some(pl) = draw_reference_planes_3d(
                        ctx,
                        &vp_painter,
                        rect,
                        &self.camera,
                        awaiting,
                        self.sketch.plane,
                        tokens,
                    ) {
                        self.sketch.plane = pl;
                        self.sketch.awaiting_plane = false;
                    }
                }
                let _ = draw_viewport_overlays(
                    ctx,
                    rect,
                    &mut self.camera,
                    self.ui_state.show_viewcube,
                    "UI Preview",
                    0.0,
                    0,
                );
            });

        draw_preferences_window(ctx, &mut self.ui_state, tokens, "UI Preview", &mut actions);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ZeroCubeCAD — UI Preview")
            .with_inner_size([1360.0, 820.0])
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native(
        "ZeroCubeCAD — UI Preview",
        options,
        Box::new(|cc| {
            let mut app = UiPreviewApp::default();
            ThemeTokens::for_mode(app.ui_state.theme_mode)
                .apply(&cc.egui_ctx, app.ui_state.theme_mode);
            app.ui_state.show_origin = true;
            Ok(Box::new(app))
        }),
    )
}
