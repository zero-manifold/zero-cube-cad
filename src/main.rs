#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! ZeroCubeCAD (`zero-cube-cad`) â€” Desktop application entry point (F18-F20).

mod app;
mod app_update;
mod app_viewport;
mod assembly;
mod backend;
mod camera;
mod commands;
mod document;
mod drawing;
mod feature_ghost;
mod feature_gizmo;
mod feature_op;
mod feature_panel;
#[cfg(not(target_arch = "wasm32"))]
mod headless;
mod icon_styles;
mod icons;
mod icons_cad;
mod ipc_dispatch;
mod navigation;
mod picking;
mod preferences;
mod presets;
mod protocol;
mod sketch_canvas;
mod sketch_ops_ui;
mod sketch_planes;
mod sketch_ui;
mod theme;
mod timeline;
mod ui;
mod viewcube;
mod viewport;
mod viewport_callback;

use crate::app::ZeroCubeApp;
use eframe::egui;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    if let Some(code) = headless::try_run_headless() {
        std::process::exit(code);
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ZeroCubeCAD")
            .with_inner_size([1360.0, 820.0])
            .with_maximized(true),
        depth_buffer: 32,
        ..Default::default()
    };
    eframe::run_native(
        "ZeroCubeCAD",
        options,
        Box::new(|cc| Ok(Box::new(ZeroCubeApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(canvas) = document
            .get_element_by_id("zerocube_canvas")
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        else {
            return;
        };
        let _ = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(ZeroCubeApp::new(cc)))),
            )
            .await;
    });
}
