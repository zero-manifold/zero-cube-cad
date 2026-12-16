//! IPC dispatch helpers for Ribbon modify, export, HLR, and DFM actions.

use std::sync::Arc;

use crate::backend::{CoreBackend, SidecarBackend};
use crate::protocol::{Command, CorePayload, MeshData};
use crate::ui::{UiActions, UiState};

#[derive(Default)]
pub(crate) struct IpcOutcome {
    pub last_ipc_ms: Option<f64>,
    pub new_mesh: Option<Arc<MeshData>>,
    pub last_error: Option<String>,
    pub clear_error: bool,
}

pub(crate) fn dispatch_ribbon_ipc(
    backend: &mut Option<SidecarBackend>,
    ui_state: &mut UiState,
    actions: &UiActions,
) -> IpcOutcome {
    let mut out = IpcOutcome::default();
    let modify_cmd = if actions.apply_chamfer {
        let edge_idx = ui_state.selected_edge_index.unwrap_or(0);
        if ui_state.active_entity_id.is_some() {
            Some(Command::ChamferActive {
                edge_indices: vec![edge_idx],
                distance: ui_state.chamfer_distance,
                angle_deg: ui_state.chamfer_angle,
            })
        } else {
            Some(Command::ChamferBox {
                width: ui_state.width,
                height: ui_state.height,
                depth: ui_state.depth,
                edge_indices: vec![edge_idx % 12],
                distance: ui_state.chamfer_distance,
                angle_deg: ui_state.chamfer_angle,
            })
        }
    } else if actions.apply_fillet {
        let edge_idx = ui_state.selected_edge_index.unwrap_or(0);
        if ui_state.active_entity_id.is_some() {
            Some(Command::FilletActive {
                edge_indices: vec![edge_idx],
                radius: ui_state.fillet_radius,
                segments: 8,
            })
        } else {
            Some(Command::FilletBox {
                width: ui_state.width,
                height: ui_state.height,
                depth: ui_state.depth,
                edge_indices: vec![edge_idx % 12],
                radius: ui_state.fillet_radius,
                segments: 8,
            })
        }
    } else if actions.apply_shell {
        if ui_state.active_entity_id.is_some() {
            Some(Command::ShellActive {
                open_face_indices: vec![1],
                thickness: ui_state.shell_thickness,
            })
        } else {
            Some(Command::ShellBox {
                width: ui_state.width,
                height: ui_state.height,
                depth: ui_state.depth,
                open_face_indices: vec![1],
                thickness: ui_state.shell_thickness,
            })
        }
    } else if actions.apply_pattern {
        Some(Command::PatternBox {
            width: ui_state.width,
            height: ui_state.height,
            depth: ui_state.depth,
            circular: ui_state.pattern_circular,
            count1: ui_state.pattern_count,
            spacing1: ui_state.pattern_spacing,
            count2: 1,
            spacing2: ui_state.pattern_spacing,
            total_angle_deg: 360.0,
        })
    } else if actions.export_step {
        Some(Command::ExportStep {
            name: ui_state.primitive.node_name().to_string(),
            width: ui_state.width,
            height: ui_state.height,
            depth: ui_state.depth,
            material: Some(ui_state.material.label().to_string()),
            density_kg_m3: Some(2700.0),
            placement: [0.0, 0.0, 0.0],
        })
    } else if actions.import_step {
        match std::fs::read_to_string("export.step") {
            Ok(step_text) => Some(Command::ImportStep { step_text }),
            Err(err) => {
                out.last_error = Some(format!("read export.step failed: {err}"));
                None
            }
        }
    } else if actions.export_stl || actions.export_3mf {
        let fmt = if actions.export_3mf { "3mf" } else { "stl" };
        Some(Command::ExportMesh {
            name: ui_state.primitive.node_name().to_string(),
            width: ui_state.width,
            height: ui_state.height,
            depth: ui_state.depth,
            format: fmt.to_string(),
        })
    } else if actions.apply_field_lattice {
        let n = ui_state.pattern_count.clamp(2, 6);
        let sp = ui_state.pattern_spacing.max(ui_state.width + 2.0);
        Some(Command::FieldPatternBox {
            width: (ui_state.width * 0.4).max(2.0),
            height: (ui_state.height * 0.4).max(2.0),
            depth: (ui_state.depth * 0.4).max(2.0),
            counts: [n, n, 1],
            spacing: [sp, sp, sp],
            field_kind: if ui_state.pattern_circular {
                "gyroid".to_string()
            } else {
                "radial".to_string()
            },
            min_scale: 0.3,
            max_scale: 1.0,
            threshold: 0.1,
        })
    } else if actions.project_hlr {
        Some(Command::ProjectHlrBox {
            width: ui_state.width,
            height: ui_state.height,
            depth: ui_state.depth,
            view: "iso".to_string(),
        })
    } else if actions.check_printability {
        Some(Command::CheckPrintabilityBox {
            width: ui_state.width,
            height: ui_state.height,
            depth: ui_state.depth,
            min_wall_mm: 0.8,
        })
    } else if actions.create_torus {
        let major_r = ui_state.radius.max(4.0);
        let minor_r = (major_r * 0.35).max(1.0);
        Some(Command::CreateTorus {
            major_radius: major_r,
            minor_radius: minor_r,
            rings: ui_state.rings.max(16),
            sectors: ui_state.segments.max(24),
        })
    } else if actions.create_bspline_patch {
        let s = ui_state.width.max(10.0) * 0.5;
        let h = ui_state.depth.max(4.0) * 0.4;
        let cps = (0..4)
            .map(|i| {
                (0..4)
                    .map(|j| {
                        let u = (i as f64 / 3.0) * 2.0 - 1.0;
                        let v = (j as f64 / 3.0) * 2.0 - 1.0;
                        [u * s, v * s, h * (1.0 - 0.6 * (u * u + v * v))]
                    })
                    .collect()
            })
            .collect();
        let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        Some(Command::CreateBSplinePatch {
            degree_u: 3,
            degree_v: 3,
            knots_u: knots.clone(),
            knots_v: knots,
            control_points: cps,
            u_samples: 20,
            v_samples: 20,
        })
    } else if actions.run_ssi {
        let ra = ui_state.radius.max(3.0);
        Some(Command::IntersectSurfaces {
            radius_a: ra,
            radius_b: ra * 1.4,
            z_offset: 0.0,
            step_size: 0.5,
        })
    } else if actions.drill_hole {
        Some(Command::DrillHole {
            diameter: 6.0,
            depth: ui_state.depth.max(10.0),
            center_xy: [15.0, 15.0],
            head_dia: Some(11.0),
            head_depth: Some(3.0),
        })
    } else if actions.measure_solid {
        Some(Command::MeasureSolid { density_g_cm3: 2.7 })
    } else if actions.sheet_unfold {
        Some(Command::SheetUnfold {
            leg_a: 30.0,
            leg_b: 20.0,
            thickness: 2.0,
            inner_radius: 2.0,
            bend_angle_deg: 90.0,
            k_factor: 0.44,
        })
    } else if actions.build_frame {
        Some(Command::BuildFrame {
            section_kind: "square_tube".to_string(),
            size: 40.0,
            wall: 3.0,
            length_mm: 120.0,
        })
    } else if actions.analyze_draft {
        Some(Command::AnalyzeDraft { min_draft_deg: 2.0 })
    } else if actions.generate_gcode {
        Some(Command::GenerateGcode {
            profile_points: vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]],
            total_depth: 6.0,
            step_down: 2.0,
            feed_mm_min: 600.0,
        })
    } else if actions.export_dxf {
        Some(Command::ExportDxf {
            width: ui_state.width,
            height: ui_state.height,
            depth: ui_state.depth,
            view: "front".to_string(),
        })
    } else if actions.slice_brep {
        Some(Command::SliceBrep {
            layer_height_mm: 0.2,
            nozzle_dia_mm: 0.4,
            wall_count: 2,
        })
    } else {
        None
    };

    if let Some(cmd) = modify_cmd {
        if let Some(ref mut b) = backend {
            match b.execute(cmd) {
                Ok(reply) => {
                    out.last_ipc_ms = Some(reply.roundtrip.as_secs_f64() * 1000.0);
                    match reply.payload {
                        CorePayload::Mesh(m) => {
                            out.new_mesh = Some(Arc::new(m));
                            out.clear_error = true;
                        }
                        CorePayload::StepText { step_text } => {
                            if let Err(err) = std::fs::write("export.step", step_text) {
                                out.last_error = Some(format!("write export.step failed: {err}"));
                            } else {
                                out.clear_error = true;
                            }
                        }
                        CorePayload::ExportedMesh {
                            format, content, ..
                        } => {
                            let path = if format == "3mf" {
                                "export.3mf"
                            } else {
                                "export.stl"
                            };
                            if let Err(err) = std::fs::write(path, content) {
                                out.last_error = Some(format!("write {path} failed: {err}"));
                            } else {
                                out.clear_error = true;
                            }
                        }
                        CorePayload::HlrProjection {
                            view,
                            visible,
                            hidden,
                        } => {
                            ui_state.picked_label = Some(format!(
                                "HLR({view}): {} vis / {} hid",
                                visible.len(),
                                hidden.len()
                            ));
                            out.clear_error = true;
                        }
                        CorePayload::Printability {
                            printable,
                            min_dim_mm,
                            warnings,
                            ..
                        } => {
                            ui_state.picked_label = Some(if printable {
                                format!("DFM: OK ({min_dim_mm:.1} mm)")
                            } else {
                                format!(
                                    "DFM: {}",
                                    warnings.first().map(String::as_str).unwrap_or("Warn")
                                )
                            });
                            out.clear_error = true;
                        }
                        CorePayload::SsiCurves {
                            curves,
                            max_residual,
                        } => {
                            ui_state.picked_label = Some(format!(
                                "SSI: {} curves (res {:.2e})",
                                curves.len(),
                                max_residual
                            ));
                            out.clear_error = true;
                        }
                        CorePayload::MassProps {
                            volume_mm3,
                            surface_area_mm2,
                            mass_g,
                            ..
                        } => {
                            ui_state.picked_label = Some(format!(
                                "Vol: {volume_mm3:.1} mm³ | Área: {surface_area_mm2:.1} mm² | {mass_g:.2} g"
                            ));
                            out.clear_error = true;
                        }
                        CorePayload::SheetUnfold {
                            bend_allowance_mm,
                            flat_length_mm,
                            mesh,
                            ..
                        } => {
                            ui_state.picked_label = Some(format!(
                                "Chapa BA: {bend_allowance_mm:.2} mm | Flat: {flat_length_mm:.2} mm"
                            ));
                            out.new_mesh = Some(Arc::new(*mesh));
                            out.clear_error = true;
                        }
                        CorePayload::DraftReport {
                            positive_tris,
                            marginal_tris,
                            undercut_tris,
                        } => {
                            ui_state.picked_label = Some(format!(
                                "Draft OK: {positive_tris} | Vert: {marginal_tris} | Undercut: {undercut_tris}"
                            ));
                            out.clear_error = true;
                        }
                        CorePayload::TextOutput { format, content } => {
                            let path = if format == "gcode" {
                                "export.gcode"
                            } else if format == "dxf" {
                                "export.dxf"
                            } else {
                                "export.txt"
                            };
                            if let Err(err) = std::fs::write(path, &content) {
                                out.last_error = Some(format!("write {path} failed: {err}"));
                            } else {
                                ui_state.picked_label =
                                    Some(format!("Exportado {path} ({} B)", content.len()));
                                out.clear_error = true;
                            }
                        }
                        CorePayload::AmSliceSummary {
                            total_layers,
                            total_arcs,
                            z_min,
                            z_max,
                        } => {
                            ui_state.picked_label = Some(format!(
                                "AM Slice: {total_layers} capas | {total_arcs} arcos G2/G3 | Z [{z_min:.1}..{z_max:.1}]"
                            ));
                            out.clear_error = true;
                        }
                        _ => {}
                    }
                }
                Err(err) => out.last_error = Some(err.to_string()),
            }
        }
    }
    out
}
