//! In-memory Undo/Redo command history (`F24`) and `.zcc` ZIP project persistence (`F25`).

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::mesh_ws::MeshWorkspaceSnapshot;
use crate::protocol::PROTOCOL_VERSION;
use crate::ui::{MaterialKind, PrimitiveKind, UiState};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentSnapshot {
    pub primitive: PrimitiveKind,
    pub material: MaterialKind,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub radius: f64,
    pub top_radius: f64,
    pub segments: u32,
    pub rings: u32,
    #[serde(default)]
    pub mesh_workspace: Option<MeshWorkspaceSnapshot>,
}

impl DocumentSnapshot {
    pub fn from_ui(state: &UiState) -> Self {
        Self {
            primitive: state.primitive,
            material: state.material,
            width: state.width,
            height: state.height,
            depth: state.depth,
            radius: state.radius,
            top_radius: state.top_radius,
            segments: state.segments,
            rings: state.rings,
            mesh_workspace: state.mesh_ws.to_snapshot(),
        }
    }

    pub fn apply_to_ui(&self, state: &mut UiState) {
        state.primitive = self.primitive;
        state.material = self.material;
        state.width = self.width;
        state.height = self.height;
        state.depth = self.depth;
        state.radius = self.radius;
        state.top_radius = self.top_radius;
        state.segments = self.segments;
        state.rings = self.rings;
        state.mesh_ws.apply_snapshot(self.mesh_workspace.as_ref());
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub format_version: String,
    pub app_version: String,
    pub protocol_version: String,
    pub units: String,
}

impl Default for ProjectMetadata {
    fn default() -> Self {
        Self {
            format_version: "0.1".to_string(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            protocol_version: PROTOCOL_VERSION.to_string(),
            units: "mm".to_string(),
        }
    }
}

#[derive(Debug, Default)]
pub struct HistoryStack {
    undo_stack: Vec<DocumentSnapshot>,
    redo_stack: Vec<DocumentSnapshot>,
}

impl HistoryStack {
    pub fn record(&mut self, previous: DocumentSnapshot, current: &DocumentSnapshot) {
        if &previous == current {
            return;
        }
        self.undo_stack.push(previous);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: &DocumentSnapshot) -> Option<DocumentSnapshot> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(current.clone());
        Some(prev)
    }

    pub fn redo(&mut self, current: &DocumentSnapshot) -> Option<DocumentSnapshot> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current.clone());
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

pub fn save_zcc(path: &Path, snapshot: &DocumentSnapshot) -> Result<(), String> {
    let file =
        File::create(path).map_err(|e| format!("failed to create {}: {e}", path.display()))?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let doc_json =
        serde_json::to_string_pretty(snapshot).map_err(|e| format!("serialize doc error: {e}"))?;
    let meta_json = serde_json::to_string_pretty(&ProjectMetadata::default())
        .map_err(|e| format!("serialize metadata error: {e}"))?;

    writer
        .start_file("document.json", options)
        .map_err(|e| format!("zip entry error: {e}"))?;
    writer
        .write_all(doc_json.as_bytes())
        .map_err(|e| format!("zip write error: {e}"))?;

    writer
        .start_file("metadata.json", options)
        .map_err(|e| format!("zip entry error: {e}"))?;
    writer
        .write_all(meta_json.as_bytes())
        .map_err(|e| format!("zip write error: {e}"))?;

    writer
        .finish()
        .map_err(|e| format!("zip finalize error: {e}"))?;
    Ok(())
}

pub fn load_zcc(path: &Path) -> Result<(DocumentSnapshot, ProjectMetadata), String> {
    let file = File::open(path).map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("invalid .zcc archive: {e}"))?;

    let doc: DocumentSnapshot = {
        let mut entry = archive
            .by_name("document.json")
            .map_err(|e| format!("missing document.json: {e}"))?;
        let mut buf = String::new();
        entry
            .read_to_string(&mut buf)
            .map_err(|e| format!("read document.json error: {e}"))?;
        serde_json::from_str(&buf).map_err(|e| format!("invalid document.json: {e}"))?
    };

    let meta: ProjectMetadata = {
        let mut entry = archive
            .by_name("metadata.json")
            .map_err(|e| format!("missing metadata.json: {e}"))?;
        let mut buf = String::new();
        entry
            .read_to_string(&mut buf)
            .map_err(|e| format!("read metadata.json error: {e}"))?;
        serde_json::from_str(&buf).map_err(|e| format!("invalid metadata.json: {e}"))?
    };

    Ok((doc, meta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_redo_restores_snapshots_and_clears_redo_on_new_edit() {
        let mut ui = UiState::default();
        let mut history = HistoryStack::default();
        let s0 = DocumentSnapshot::from_ui(&ui);

        ui.primitive = PrimitiveKind::Cylinder;
        ui.radius = 12.0;
        let s1 = DocumentSnapshot::from_ui(&ui);
        history.record(s0.clone(), &s1);

        assert!(history.can_undo());
        assert!(!history.can_redo());

        let restored = history.undo(&s1).expect("undo should return s0");
        assert_eq!(restored, s0);
        assert!(history.can_redo());

        let redone = history.redo(&restored).expect("redo should return s1");
        assert_eq!(redone, s1);
    }

    #[test]
    fn zcc_save_and_load_roundtrip() {
        let ui = UiState {
            primitive: PrimitiveKind::Cone,
            radius: 15.0,
            top_radius: 5.0,
            ..Default::default()
        };
        let snap = DocumentSnapshot::from_ui(&ui);

        let path = std::env::temp_dir().join("zerocube_test_roundtrip.zcc");
        save_zcc(&path, &snap).expect("save_zcc should succeed");
        let (loaded, meta) = load_zcc(&path).expect("load_zcc should succeed");
        let _ = std::fs::remove_file(&path);

        assert_eq!(loaded, snap);
        assert_eq!(meta.format_version, "0.1");
        assert_eq!(meta.units, "mm");
    }

    #[test]
    fn zcc_roundtrip_preserves_mesh_workspace_payload() {
        use crate::mesh_ws::{MeshDatumPlane, MeshOpKind, MeshPayload};

        let mut ui = UiState::default();
        ui.mesh_ws
            .load_payload("sample.stl", MeshPayload::sample_box(12.0, 8.0, 4.0));
        ui.mesh_ws.add_op(MeshOpKind::Mirror {
            plane: MeshDatumPlane::XZ,
            keep_original: true,
        });
        let snap = DocumentSnapshot::from_ui(&ui);

        let path = std::env::temp_dir().join("zerocube_test_mesh_roundtrip.zcc");
        save_zcc(&path, &snap).expect("save_zcc with mesh should succeed");
        let (loaded, _) = load_zcc(&path).expect("load_zcc with mesh should succeed");
        let _ = std::fs::remove_file(&path);

        assert_eq!(loaded, snap);
        let ws = loaded
            .mesh_workspace
            .expect("mesh_workspace should be present");
        assert_eq!(ws.ops.len(), 2);
        assert_eq!(ws.source_mesh.expect("payload").triangle_count(), 12);
    }
}
