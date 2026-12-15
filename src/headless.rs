//! Headless CLI script runner (`zero-cube-cad --headless <script.json>`).

use crate::backend::{CoreBackend, SidecarBackend};
use crate::protocol::{Command, CorePayload};

pub(crate) fn try_run_headless() -> Option<i32> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--headless" {
            let Some(path) = args.next() else {
                eprintln!("error: --headless requires a JSON script path");
                return Some(1);
            };
            return Some(execute_script_file(&path));
        }
    }
    None
}

fn execute_script_file(path: &str) -> i32 {
    let script_json = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("error: failed to read {path}: {err}");
            return 1;
        }
    };
    let Some(binary_path) = SidecarBackend::discover_binary() else {
        eprintln!("error: zc-server binary not found");
        return 1;
    };
    let mut backend = match SidecarBackend::spawn(&binary_path) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("error: failed to start zc-server: {err}");
            return 1;
        }
    };
    match backend.execute(Command::RunCadScript { script_json }) {
        Ok(reply) => match reply.payload {
            CorePayload::CadReport {
                steps_executed,
                volume_mm3,
                mass_g,
                construction_points,
                step_bytes,
                exported_files,
            } => {
                println!(
                    "{{\"ok\":true,\"steps_executed\":{steps_executed},\"volume_mm3\":{volume_mm3:.4},\"mass_g\":{mass_g:.4},\"construction_points\":{construction_points},\"step_bytes\":{step_bytes},\"exported_files\":{}}}",
                    serde_json::to_string(&exported_files).unwrap_or_else(|_| "[]".to_string())
                );
                0
            }
            other => {
                eprintln!("error: unexpected payload: {other:?}");
                1
            }
        },
        Err(err) => {
            eprintln!("error: {err}");
            1
        }
    }
}
