//! Decoupled core backend abstraction (`trait CoreBackend`) and Sidecar IPC client.

#[cfg(not(target_arch = "wasm32"))]
use std::io::{BufRead, BufReader, Write};
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::process::{Child, ChildStdin, ChildStdout, Command as ProcessCommand, Stdio};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

use thiserror::Error;

use crate::protocol::{Command, CoreError, CorePayload};
#[cfg(not(target_arch = "wasm32"))]
use crate::protocol::{Outcome, Request, Response};

#[derive(Debug, Error)]
pub enum BackendError {
    #[error("failed to locate or spawn zc-server: {0}")]
    Spawn(String),
    #[error("IPC I/O failure: {0}")]
    Io(#[from] std::io::Error),
    #[error("IPC serialization failure: {0}")]
    Json(#[from] serde_json::Error),
    #[error("core returned error: {0}")]
    Core(#[from] CoreError),
}

pub struct BackendReply {
    pub payload: CorePayload,
    pub roundtrip: Duration,
}

pub trait CoreBackend {
    fn execute(&mut self, cmd: Command) -> Result<BackendReply, BackendError>;
}

/// Sidecar process backend communicating with `zc-server` over newline-delimited JSON.
#[cfg(not(target_arch = "wasm32"))]
pub struct SidecarBackend {
    _child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

#[cfg(not(target_arch = "wasm32"))]
impl SidecarBackend {
    pub fn spawn(binary_path: &Path) -> Result<Self, BackendError> {
        let mut cmd = ProcessCommand::new(binary_path);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| BackendError::Spawn(format!("{}: {e}", binary_path.display())))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| BackendError::Spawn("missing child stdin".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| BackendError::Spawn("missing child stdout".to_string()))?;

        Ok(Self {
            _child: child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
        })
    }

    /// Searches common local locations for a prebuilt `zc-server` binary.
    pub fn discover_binary() -> Option<PathBuf> {
        if let Ok(env_path) = std::env::var("ZEROCUBE_CORE_BIN") {
            let p = PathBuf::from(env_path);
            if p.is_file() {
                return Some(std::path::absolute(&p).unwrap_or(p));
            }
        }

        let exe_name = if cfg!(windows) {
            "zc-server.exe"
        } else {
            "zc-server"
        };

        let mut candidates = vec![
            PathBuf::from("bin").join(exe_name),
            PathBuf::from("../zero-cube-core/target/release").join(exe_name),
            PathBuf::from("../zero-cube-core/target/debug").join(exe_name),
        ];

        if let Ok(current_exe) = std::env::current_exe() {
            if let Some(dir) = current_exe.parent() {
                candidates.insert(0, dir.join(exe_name));
            }
        }

        candidates
            .into_iter()
            .find(|p| p.is_file())
            .map(|p| std::path::absolute(&p).unwrap_or(p))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl CoreBackend for SidecarBackend {
    fn execute(&mut self, command: Command) -> Result<BackendReply, BackendError> {
        let id = self.next_id;
        self.next_id += 1;

        let req = Request { id, command };
        let line = serde_json::to_string(&req)?;

        let t0 = Instant::now();
        writeln!(self.stdin, "{line}")?;
        self.stdin.flush()?;

        let mut resp_line = String::new();
        let read = self.stdout.read_line(&mut resp_line)?;
        if read == 0 {
            return Err(BackendError::Spawn("zc-server closed stdout".to_string()));
        }
        let roundtrip = t0.elapsed();

        let resp: Response = serde_json::from_str(resp_line.trim())?;
        match resp.outcome {
            Outcome::Ok { payload } => Ok(BackendReply { payload, roundtrip }),
            Outcome::Err { error } => Err(BackendError::Core(error)),
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub struct SidecarBackend;

#[cfg(target_arch = "wasm32")]
impl SidecarBackend {
    pub fn discover_binary() -> Option<()> {
        Some(())
    }

    pub fn spawn(_: &()) -> Result<Self, BackendError> {
        Ok(Self)
    }
}

#[cfg(target_arch = "wasm32")]
impl CoreBackend for SidecarBackend {
    fn execute(&mut self, command: Command) -> Result<BackendReply, BackendError> {
        let payload = match command {
            Command::Ping => CorePayload::Pong {
                core_version: "0.2.0-web".to_string(),
                protocol_version: crate::protocol::PROTOCOL_VERSION.to_string(),
            },
            Command::CreateBox {
                width,
                height,
                depth,
            } => CorePayload::Mesh(crate::feature_ghost::build_extrude_ghost(
                &[
                    [-(width as f32) * 0.5, -(height as f32) * 0.5],
                    [(width as f32) * 0.5, -(height as f32) * 0.5],
                    [(width as f32) * 0.5, (height as f32) * 0.5],
                    [-(width as f32) * 0.5, (height as f32) * 0.5],
                ],
                depth,
                crate::feature_op::ExtrudeDir::Positive,
            )),
            Command::ExtrudeProfile {
                points,
                distance,
                symmetric,
                ..
            } => {
                let pts: Vec<[f32; 2]> =
                    points.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
                let dir = if symmetric {
                    crate::feature_op::ExtrudeDir::Symmetric
                } else {
                    crate::feature_op::ExtrudeDir::Positive
                };
                CorePayload::Mesh(crate::feature_ghost::build_extrude_ghost(
                    &pts, distance, dir,
                ))
            }
            Command::RevolveProfile {
                points,
                angle_radians,
                ..
            } => {
                let pts: Vec<[f32; 2]> =
                    points.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
                CorePayload::Mesh(crate::feature_ghost::build_revolve_ghost(
                    &pts,
                    angle_radians.to_degrees(),
                ))
            }
            _ => {
                return Err(BackendError::Spawn(
                    "Operación avanzada requiere servidor remoto o build nativa".to_string(),
                ));
            }
        };
        Ok(BackendReply {
            payload,
            roundtrip: Duration::from_millis(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::protocol::PROTOCOL_VERSION;

    #[test]
    fn protocol_version_constant_matches() {
        assert_eq!(PROTOCOL_VERSION, "0.2");
    }
}
