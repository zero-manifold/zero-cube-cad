//! 2D Drawing workspace (`Ciclo 3 #8`): orthographic views, locked projection orientation,
//! basic dimensions, and printed-sheet SVG/PDF export.

use std::fmt::Write as _;

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2 as EguiVec2};

use crate::theme::ThemeTokens;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingViewKind {
    Front,
    Top,
    Right,
    Iso,
}

impl DrawingViewKind {
    pub fn ipc_name(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Top => "top",
            Self::Right => "right",
            Self::Iso => "iso",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Front => "Alzado (Front)",
            Self::Top => "Planta (Top)",
            Self::Right => "Perfil (Right)",
            Self::Iso => "Isométrica",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetSize {
    A4,
    A3,
}

impl SheetSize {
    pub fn dims_mm(self) -> (f64, f64) {
        match self {
            Self::A4 => (297.0, 210.0),
            Self::A3 => (420.0, 297.0),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::A4 => "A4 (297×210 mm)",
            Self::A3 => "A3 (420×297 mm)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DrawingView {
    pub kind: DrawingViewKind,
    pub paper_center: [f64; 2],
    pub orientation_locked: bool,
    pub visible: Vec<[f64; 4]>,
    pub hidden: Vec<[f64; 4]>,
}

#[derive(Debug, Clone)]
pub struct DrawingDimension {
    pub label: String,
    pub start: [f64; 2],
    pub end: [f64; 2],
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DrawingActions {
    pub refresh_hlr: bool,
    pub export_svg: bool,
    pub export_pdf: bool,
}

pub struct DrawingState {
    pub sheet: SheetSize,
    pub scale: f64,
    pub show_hidden: bool,
    pub show_dims: bool,
    pub views: Vec<DrawingView>,
    pub dims: Vec<DrawingDimension>,
    pub status_note: Option<String>,
}

impl Default for DrawingState {
    fn default() -> Self {
        Self {
            sheet: SheetSize::A3,
            scale: 2.0,
            show_hidden: true,
            show_dims: true,
            views: vec![
                DrawingView {
                    kind: DrawingViewKind::Front,
                    paper_center: [120.0, 185.0],
                    orientation_locked: false,
                    visible: Vec::new(),
                    hidden: Vec::new(),
                },
                DrawingView {
                    kind: DrawingViewKind::Top,
                    paper_center: [120.0, 85.0],
                    orientation_locked: true,
                    visible: Vec::new(),
                    hidden: Vec::new(),
                },
                DrawingView {
                    kind: DrawingViewKind::Right,
                    paper_center: [265.0, 185.0],
                    orientation_locked: true,
                    visible: Vec::new(),
                    hidden: Vec::new(),
                },
                DrawingView {
                    kind: DrawingViewKind::Iso,
                    paper_center: [330.0, 85.0],
                    orientation_locked: true,
                    visible: Vec::new(),
                    hidden: Vec::new(),
                },
            ],
            dims: Vec::new(),
            status_note: None,
        }
    }
}

impl DrawingState {
    pub fn rebuild_basic_dimensions(&mut self, width: f64, height: f64, depth: f64) {
        self.dims.clear();
        let s = self.scale;
        // Front view: width (X) & depth (Z)
        let fx = 120.0;
        let fy = 185.0;
        let hw = width * 0.5 * s;
        let hd = depth * 0.5 * s;
        self.dims.push(DrawingDimension {
            label: format!("{width:.1} mm"),
            start: [fx - hw, fy - hd - 10.0],
            end: [fx + hw, fy - hd - 10.0],
        });
        self.dims.push(DrawingDimension {
            label: format!("{depth:.1} mm"),
            start: [fx + hw + 10.0, fy - hd],
            end: [fx + hw + 10.0, fy + hd],
        });

        // Top view: height (Y)
        let tx = 120.0;
        let ty = 85.0;
        let hh = height * 0.5 * s;
        self.dims.push(DrawingDimension {
            label: format!("{height:.1} mm"),
            start: [tx + hw + 10.0, ty - hh],
            end: [tx + hw + 10.0, ty + hh],
        });
    }

    pub fn to_svg(&self) -> String {
        let (sw, sh) = self.sheet.dims_mm();
        let mut svg = String::with_capacity(4096);
        let _ = writeln!(
            svg,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{sw}mm\" height=\"{sh}mm\" viewBox=\"0 0 {sw} {sh}\">"
        );
        let _ = writeln!(
            svg,
            "  <rect x=\"0\" y=\"0\" width=\"{sw}\" height=\"{sh}\" fill=\"#ffffff\"/>"
        );
        let _ = writeln!(
            svg,
            "  <rect x=\"10\" y=\"10\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#111827\" stroke-width=\"0.5\"/>",
            sw - 20.0,
            sh - 20.0
        );

        let s = self.scale;
        for view in &self.views {
            let [cx, cy] = view.paper_center;
            if self.show_hidden {
                for &[x0, y0, x1, y1] in &view.hidden {
                    let _ = writeln!(
                        svg,
                        "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#64748b\" stroke-width=\"0.25\" stroke-dasharray=\"2.5,1.5\"/>",
                        cx + x0 * s,
                        sh - (cy + y0 * s),
                        cx + x1 * s,
                        sh - (cy + y1 * s),
                    );
                }
            }
            for &[x0, y0, x1, y1] in &view.visible {
                let _ = writeln!(
                    svg,
                    "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#0f172a\" stroke-width=\"0.45\"/>",
                    cx + x0 * s,
                    sh - (cy + y0 * s),
                    cx + x1 * s,
                    sh - (cy + y1 * s),
                );
            }
        }

        if self.show_dims {
            for d in &self.dims {
                let mx = 0.5 * (d.start[0] + d.end[0]);
                let my = sh - 0.5 * (d.start[1] + d.end[1]);
                let _ = writeln!(
                    svg,
                    "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#2563eb\" stroke-width=\"0.3\"/>",
                    d.start[0],
                    sh - d.start[1],
                    d.end[0],
                    sh - d.end[1],
                );
                let _ = writeln!(
                    svg,
                    "  <text x=\"{mx:.2}\" y=\"{:.2}\" font-family=\"sans-serif\" font-size=\"4\" fill=\"#1d4ed8\" text-anchor=\"middle\">{}</text>",
                    my - 1.5,
                    d.label
                );
            }
        }

        let _ = writeln!(svg, "</svg>");
        svg
    }

    pub fn to_pdf(&self) -> Vec<u8> {
        const MM_TO_PT: f64 = 72.0 / 25.4;
        let (sw, sh) = self.sheet.dims_mm();
        let pw = sw * MM_TO_PT;
        let ph = sh * MM_TO_PT;

        let mut stream = String::with_capacity(4096);
        let _ = writeln!(
            stream,
            "0.8 w 0.07 0.09 0.15 RG {:.2} {:.2} {:.2} {:.2} re S",
            10.0 * MM_TO_PT,
            10.0 * MM_TO_PT,
            (sw - 20.0) * MM_TO_PT,
            (sh - 20.0) * MM_TO_PT
        );

        let s = self.scale;
        for view in &self.views {
            let [cx, cy] = view.paper_center;
            if self.show_hidden && !view.hidden.is_empty() {
                let _ = writeln!(stream, "0.4 w [3 2] 0 d 0.40 0.45 0.55 RG");
                for &[x0, y0, x1, y1] in &view.hidden {
                    let _ = writeln!(
                        stream,
                        "{:.2} {:.2} m {:.2} {:.2} l S",
                        (cx + x0 * s) * MM_TO_PT,
                        (cy + y0 * s) * MM_TO_PT,
                        (cx + x1 * s) * MM_TO_PT,
                        (cy + y1 * s) * MM_TO_PT,
                    );
                }
            }
            if !view.visible.is_empty() {
                let _ = writeln!(stream, "0.7 w [] 0 d 0.05 0.08 0.14 RG");
                for &[x0, y0, x1, y1] in &view.visible {
                    let _ = writeln!(
                        stream,
                        "{:.2} {:.2} m {:.2} {:.2} l S",
                        (cx + x0 * s) * MM_TO_PT,
                        (cy + y0 * s) * MM_TO_PT,
                        (cx + x1 * s) * MM_TO_PT,
                        (cy + y1 * s) * MM_TO_PT,
                    );
                }
            }
        }

        if self.show_dims {
            let _ = writeln!(stream, "0.5 w [] 0 d 0.15 0.39 0.92 RG");
            for d in &self.dims {
                let _ = writeln!(
                    stream,
                    "{:.2} {:.2} m {:.2} {:.2} l S",
                    d.start[0] * MM_TO_PT,
                    d.start[1] * MM_TO_PT,
                    d.end[0] * MM_TO_PT,
                    d.end[1] * MM_TO_PT,
                );
                let mx = 0.5 * (d.start[0] + d.end[0]) * MM_TO_PT;
                let my = (0.5 * (d.start[1] + d.end[1]) + 1.5) * MM_TO_PT;
                let _ = writeln!(
                    stream,
                    "BT /F1 8 Tf 0.11 0.31 0.85 rg {:.2} {:.2} Td ({}) Tj ET",
                    mx, my, d.label
                );
            }
        }

        let mut pdf = Vec::new();
        pdf.extend_from_slice(b"%PDF-1.4\n");
        let mut offsets = vec![0_usize];

        let push_obj = |buf: &mut Vec<u8>, offs: &mut Vec<usize>, body: &str| {
            offs.push(buf.len());
            buf.extend_from_slice(body.as_bytes());
        };

        push_obj(
            &mut pdf,
            &mut offsets,
            "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        );
        push_obj(
            &mut pdf,
            &mut offsets,
            "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n",
        );
        push_obj(
            &mut pdf,
            &mut offsets,
            &format!(
                "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.2} {ph:.2}] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n"
            ),
        );
        push_obj(
            &mut pdf,
            &mut offsets,
            "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
        );
        push_obj(
            &mut pdf,
            &mut offsets,
            &format!(
                "5 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
                stream.len(),
                stream
            ),
        );

        let xref_pos = pdf.len();
        let _ = writeln!(
            String::new(), // placeholder not used
        );
        let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len());
        for &off in offsets.iter().skip(1) {
            let _ = writeln!(xref, "{off:010} 00000 n ");
        }
        let _ = writeln!(
            xref,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF",
            offsets.len()
        );
        pdf.extend_from_slice(xref.as_bytes());
        pdf
    }
}

pub fn draw_drawing_workspace(
    ctx: &egui::Context,
    state: &mut DrawingState,
    tokens: &ThemeTokens,
) -> DrawingActions {
    let mut actions = DrawingActions::default();

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(tokens.bg_viewport))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Actualizar HLR").clicked() {
                    actions.refresh_hlr = true;
                }
                if ui.button(state.sheet.label()).clicked() {
                    state.sheet = match state.sheet {
                        SheetSize::A3 => SheetSize::A4,
                        SheetSize::A4 => SheetSize::A3,
                    };
                }
                ui.checkbox(&mut state.show_hidden, "Ocultas");
                ui.checkbox(&mut state.show_dims, "Cotas");
                if ui.button("Export SVG").clicked() {
                    actions.export_svg = true;
                }
                if ui.button("Export PDF").clicked() {
                    actions.export_pdf = true;
                }
                if let Some(note) = &state.status_note {
                    ui.label(egui::RichText::new(note).color(tokens.accent_bright));
                }
            });

            let avail = ui.available_rect_before_wrap();
            let (sw, sh) = state.sheet.dims_mm();
            let pad = 20.0_f32;
            let sx = ((avail.width() - pad * 2.0) / sw as f32).max(0.5);
            let sy = ((avail.height() - pad * 2.0) / sh as f32).max(0.5);
            let px_per_mm = sx.min(sy);
            let sheet_w = sw as f32 * px_per_mm;
            let sheet_h = sh as f32 * px_per_mm;
            let origin = Pos2::new(
                avail.center().x - sheet_w * 0.5,
                avail.center().y - sheet_h * 0.5,
            );
            let sheet_rect = Rect::from_min_size(origin, EguiVec2::new(sheet_w, sheet_h));

            let painter = ui.painter_at(avail);
            painter.rect_filled(sheet_rect, 2.0, Color32::WHITE);
            painter.rect_stroke(
                sheet_rect.shrink(10.0 * px_per_mm),
                0.0,
                Stroke::new(1.0_f32, Color32::from_rgb(30, 41, 59)),
                egui::StrokeKind::Inside,
            );

            let to_screen = |x_mm: f64, y_mm: f64| -> Pos2 {
                Pos2::new(
                    origin.x + x_mm as f32 * px_per_mm,
                    origin.y + (sh - y_mm) as f32 * px_per_mm,
                )
            };

            let s = state.scale;
            for view in &state.views {
                let [cx, cy] = view.paper_center;
                let lock = if view.orientation_locked {
                    " [LOCK]"
                } else {
                    ""
                };
                painter.text(
                    to_screen(cx, cy + 36.0),
                    egui::Align2::CENTER_BOTTOM,
                    format!("{}{lock}", view.kind.title()),
                    egui::FontId::proportional(11.0),
                    Color32::from_rgb(51, 65, 85),
                );
                if state.show_hidden {
                    for &[x0, y0, x1, y1] in &view.hidden {
                        painter.line_segment(
                            [
                                to_screen(cx + x0 * s, cy + y0 * s),
                                to_screen(cx + x1 * s, cy + y1 * s),
                            ],
                            Stroke::new(1.0_f32, Color32::from_rgb(148, 163, 184)),
                        );
                    }
                }
                for &[x0, y0, x1, y1] in &view.visible {
                    painter.line_segment(
                        [
                            to_screen(cx + x0 * s, cy + y0 * s),
                            to_screen(cx + x1 * s, cy + y1 * s),
                        ],
                        Stroke::new(1.6_f32, Color32::from_rgb(15, 23, 42)),
                    );
                }
            }

            if state.show_dims {
                for d in &state.dims {
                    let p0 = to_screen(d.start[0], d.start[1]);
                    let p1 = to_screen(d.end[0], d.end[1]);
                    painter.line_segment(
                        [p0, p1],
                        Stroke::new(1.1_f32, Color32::from_rgb(37, 99, 235)),
                    );
                    painter.text(
                        Pos2::new((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5 - 8.0),
                        egui::Align2::CENTER_BOTTOM,
                        &d.label,
                        egui::FontId::proportional(11.0),
                        Color32::from_rgb(29, 78, 216),
                    );
                }
            }
        });

    actions
}
