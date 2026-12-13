//! Parametric CAD UI chrome for `zero-cube-cad` (F11-F20).

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::camera::OrbitCamera;
use crate::commands::AppCommand;
use crate::icons::{draw_tool_icon, draw_viewcube, ToolIconKind};
use crate::preferences::{LayoutPreset, NavigationScheme, PreferencesTab};
use crate::theme::{ThemeMode, ThemeTokens};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceKind {
    Agentic,
    Sketch,
    Model3D,
    Surfaces,
    SheetMetal,
    StructuresWeld,
    Mesh,
    Am,
    Cam,
    Electrical,
    Drawing,
    Render,
}

impl WorkspaceKind {
    pub const ALL: [Self; 12] = [
        Self::Agentic,
        Self::Sketch,
        Self::Model3D,
        Self::Surfaces,
        Self::SheetMetal,
        Self::StructuresWeld,
        Self::Mesh,
        Self::Am,
        Self::Cam,
        Self::Electrical,
        Self::Drawing,
        Self::Render,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Agentic => "Agentic",
            Self::Sketch => "Croquis",
            Self::Model3D => "Operaciones",
            Self::Surfaces => "Superficies",
            Self::SheetMetal => "Chapa",
            Self::StructuresWeld => "Estructuras",
            Self::Mesh => "Mesh",
            Self::Am => "AM (3D Print)",
            Self::Cam => "CAM",
            Self::Electrical => "Electrical",
            Self::Drawing => "Drawing",
            Self::Render => "Render",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialKind {
    Aluminum6061,
    PlaMatte,
    Steel1045,
}

impl MaterialKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Aluminum6061 => "Aluminum 6061",
            Self::PlaMatte => "PLA Matte (AM)",
            Self::Steel1045 => "Steel 1045",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrimitiveKind {
    Box,
    Cylinder,
    Sphere,
    Cone,
}

impl PrimitiveKind {
    pub const ALL: [Self; 4] = [Self::Box, Self::Cylinder, Self::Sphere, Self::Cone];

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Box => "Box",
            Self::Cylinder => "Cylinder",
            Self::Sphere => "Sphere",
            Self::Cone => "Cone",
        }
    }

    pub fn node_name(self) -> &'static str {
        match self {
            Self::Box => "Box1",
            Self::Cylinder => "Cylinder1",
            Self::Sphere => "Sphere1",
            Self::Cone => "Cone1",
        }
    }
}

pub struct UiState {
    pub workspace: WorkspaceKind,
    pub material: MaterialKind,
    pub theme_mode: ThemeMode,
    pub zen_mode: bool,
    pub show_properties: bool,
    pub tree_filter: String,
    pub primitive: PrimitiveKind,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub radius: f64,
    pub top_radius: f64,
    pub segments: u32,
    pub rings: u32,
    pub project_path: String,
    pub can_undo: bool,
    pub can_redo: bool,
    pub layout_preset: LayoutPreset,
    pub show_preferences: bool,
    pub prefs_tab: PreferencesTab,
    pub prefs_search: String,
    pub show_t_toolbar: bool,
    pub show_viewcube: bool,
    pub show_timeline: bool,
    pub language: String,
    pub units: String,
    pub navigation_scheme: NavigationScheme,
    pub invert_zoom: bool,
    pub agentic_auto_validate_am: bool,
    pub autosave_enabled: bool,
    pub active_entity_id: Option<u64>,
    pub feature_op_open: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            workspace: WorkspaceKind::Model3D,
            material: MaterialKind::Aluminum6061,
            theme_mode: ThemeMode::Dark,
            zen_mode: false,
            show_properties: true,
            tree_filter: String::new(),
            primitive: PrimitiveKind::Box,
            width: 20.0,
            height: 15.0,
            depth: 10.0,
            radius: 10.0,
            top_radius: 4.0,
            segments: 32,
            rings: 16,
            project_path: "Part1.zcc".to_string(),
            can_undo: false,
            can_redo: false,
            layout_preset: LayoutPreset::In3D,
            show_preferences: false,
            prefs_tab: PreferencesTab::Layout,
            prefs_search: String::new(),
            show_t_toolbar: true,
            show_viewcube: true,
            show_timeline: true,
            language: "Español".to_string(),
            units: "mm".to_string(),
            navigation_scheme: NavigationScheme::ClassicCad,
            invert_zoom: false,
            agentic_auto_validate_am: true,
            autosave_enabled: false,
            active_entity_id: Some(1),
            feature_op_open: false,
        }
    }
}

pub struct UiActions {
    pub rebuild_active: bool,
    pub theme_changed: bool,
    pub undo_requested: bool,
    pub redo_requested: bool,
    pub save_requested: bool,
    pub load_requested: bool,
    pub open_extrude: bool,
    pub open_revolve: bool,
    pub delete_entity: bool,
}

pub fn draw_top_chrome(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    core_status: &str,
    actions: &mut UiActions,
) {
    // 0. Classic Menu Bar (Logo + File, Edit, View, Insert, Tools, Window, Help)
    egui::TopBottomPanel::top("classic_menu_bar")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_title)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.label(
                    RichText::new(" Z ")
                        .strong()
                        .color(Color32::WHITE)
                        .background_color(tokens.accent),
                );
                ui.strong("ZeroCubeCAD");
                ui.separator();

                ui.menu_button("File", |ui| {
                    if ui.button("Save .zcc  (Ctrl+S)").clicked() {
                        actions.save_requested = true;
                        ui.close_menu();
                    }
                    if ui.button("Open .zcc  (Ctrl+O)").clicked() {
                        actions.load_requested = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Reset Part").clicked() {
                        state.primitive = PrimitiveKind::Box;
                        state.width = 20.0;
                        state.height = 15.0;
                        state.depth = 10.0;
                        actions.rebuild_active = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(state.can_undo, egui::Button::new("Undo  (Ctrl+Z)"))
                        .clicked()
                    {
                        actions.undo_requested = true;
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(state.can_redo, egui::Button::new("Redo  (Ctrl+Y)"))
                        .clicked()
                    {
                        actions.redo_requested = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Rebuild Active  (F5)").clicked() {
                        actions.rebuild_active = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Preferences...  (Ctrl+,)").clicked() {
                        state.show_preferences = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui
                        .checkbox(&mut state.show_t_toolbar, "Toolbar (T)")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(&mut state.show_properties, "Properties (N)")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(&mut state.show_viewcube, "ViewCube 3D")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui.checkbox(&mut state.show_timeline, "Timeline").clicked() {
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Zen Mode  (F12)").clicked() {
                        state.zen_mode = !state.zen_mode;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Insert", |ui| {
                    for kind in PrimitiveKind::ALL {
                        if ui.button(kind.short_label()).clicked() {
                            state.primitive = kind;
                            state.show_properties = true;
                            actions.rebuild_active = true;
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Tools", |ui| {
                    if ui.button("Measure").clicked() {
                        state.show_t_toolbar = true;
                        ui.close_menu();
                    }
                    if ui.button("Annotations / MBD").clicked() {
                        state.show_t_toolbar = true;
                        ui.close_menu();
                    }
                    if ui.button("Section View").clicked() {
                        state.show_t_toolbar = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Window", |ui| {
                    ui.label(
                        RichText::new("Layout Presets")
                            .small()
                            .color(tokens.text_dim),
                    );
                    for preset in LayoutPreset::ALL {
                        if ui
                            .radio(state.layout_preset == preset, preset.label())
                            .clicked()
                        {
                            state.layout_preset = preset;
                            if preset == LayoutPreset::B3d {
                                state.show_t_toolbar = true;
                            }
                            ui.close_menu();
                        }
                    }
                });

                ui.menu_button("Help", |ui| {
                    ui.label("ZeroCubeCAD 0.1.x (GPL-3.0)");
                    ui.label("Ctrl+K: Command Palette | Q: Pie Menu");
                    ui.label("T: Toolbar | N: Properties | Ctrl+,: Preferences");
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(format!("UI: {}", state.layout_preset.code()))
                        .on_hover_text("Cambiar perfil de interfaz (Edit -> Preferences)")
                        .clicked()
                    {
                        state.prefs_tab = PreferencesTab::Layout;
                        state.show_preferences = true;
                    }
                });
            });
        });

    // 1. Quick Access & Engineering Bar
    egui::TopBottomPanel::top("quick_access_bar")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_title)
                .inner_margin(egui::Margin::symmetric(10, 4))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(state.can_undo, egui::Button::new("Undo"))
                    .on_hover_text("Ctrl+Z")
                    .clicked()
                {
                    actions.undo_requested = true;
                }
                if ui
                    .add_enabled(state.can_redo, egui::Button::new("Redo"))
                    .on_hover_text("Ctrl+Y")
                    .clicked()
                {
                    actions.redo_requested = true;
                }
                ui.separator();

                ui.add(
                    egui::TextEdit::singleline(&mut state.project_path)
                        .desired_width(92.0)
                        .hint_text("Part1.zcc"),
                );
                if ui.button("Save").on_hover_text("Ctrl+S (.zcc)").clicked() {
                    actions.save_requested = true;
                }
                if ui.button("Open").on_hover_text("Ctrl+O (.zcc)").clicked() {
                    actions.load_requested = true;
                }
                ui.separator();

                egui::ComboBox::from_id_salt("material_combo")
                    .selected_text(state.material.label())
                    .width(125.0)
                    .show_ui(ui, |ui| {
                        for mat in [
                            MaterialKind::Aluminum6061,
                            MaterialKind::PlaMatte,
                            MaterialKind::Steel1045,
                        ] {
                            ui.selectable_value(&mut state.material, mat, mat.label());
                        }
                    });

                let _ = ui.button(
                    RichText::new("fx")
                        .italics()
                        .strong()
                        .color(tokens.accent_bright),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Zen (F12)").clicked() {
                        state.zen_mode = true;
                    }
                    let theme_lbl = match state.theme_mode {
                        ThemeMode::Dark => "Light",
                        ThemeMode::Light => "Dark",
                    };
                    if ui.button(theme_lbl).clicked() {
                        state.theme_mode = match state.theme_mode {
                            ThemeMode::Dark => ThemeMode::Light,
                            ThemeMode::Light => ThemeMode::Dark,
                        };
                        actions.theme_changed = true;
                    }
                    ui.label(
                        RichText::new(core_status)
                            .small()
                            .color(Color32::from_rgb(52, 211, 153)),
                    );
                });
            });
        });

    if state.layout_preset == LayoutPreset::Sw3d {
        draw_ribbon_bar(ctx, state, tokens, actions);
        draw_workspace_tabs(ctx, state, tokens);
    } else if matches!(state.layout_preset, LayoutPreset::B3d | LayoutPreset::Os3d) {
        draw_workspace_tabs(ctx, state, tokens);
    } else {
        draw_workspace_tabs(ctx, state, tokens);
        draw_ribbon_bar(ctx, state, tokens, actions);
    }
}

fn draw_workspace_tabs(ctx: &egui::Context, state: &mut UiState, tokens: ThemeTokens) {
    egui::TopBottomPanel::top("workspace_tabs")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::symmetric(8, 3))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for ws in WorkspaceKind::ALL {
                    let selected = state.workspace == ws;
                    if ui.selectable_label(selected, ws.label()).clicked() {
                        state.workspace = ws;
                    }
                }
            });
        });
}

fn draw_ribbon_bar(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    // 3. Hierarchical Ribbon (Big Buttons + Compact Stacks)
    egui::TopBottomPanel::top("ribbon_bar")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_ribbon)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                // Group: Sketch
                ribbon_group(ui, "Sketch", tokens, |ui| {
                    if icon_ribbon_btn(
                        ui,
                        "2D Sketch",
                        ToolIconKind::Sketch2D,
                        state.workspace == WorkspaceKind::Sketch,
                        tokens,
                    ) {
                        state.workspace = WorkspaceKind::Sketch;
                    }
                });

                // Group: Create
                ribbon_group(ui, "Create", tokens, |ui| {
                    if icon_ribbon_btn(
                        ui,
                        "Extrude",
                        ToolIconKind::Extrude,
                        state.feature_op_open,
                        tokens,
                    ) {
                        actions.open_extrude = true;
                    }
                    ui.vertical(|ui| {
                        for kind in PrimitiveKind::ALL {
                            let selected =
                                state.primitive == kind && state.active_entity_id.is_some();
                            if ui.selectable_label(selected, kind.short_label()).clicked() {
                                state.primitive = kind;
                                state.active_entity_id = Some(1);
                                state.show_properties = true;
                                actions.rebuild_active = true;
                            }
                        }
                    });
                    if icon_ribbon_btn(
                        ui,
                        "Revolve",
                        ToolIconKind::Revolve,
                        state.feature_op_open,
                        tokens,
                    ) {
                        actions.open_revolve = true;
                    }
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Sweep");
                        let _ = ui.small_button("Loft");
                        let _ = ui.small_button("Coil");
                    });
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Hole");
                        let _ = ui.small_button("Slot");
                        let _ = ui.small_button("Rib");
                    });
                });

                // Group: Modify
                ribbon_group(ui, "Modify", tokens, |ui| {
                    let _ = icon_ribbon_btn(ui, "Fillet", ToolIconKind::Fillet, false, tokens);
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Chamfer");
                        let _ = ui.small_button("Shell");
                        let _ = ui.small_button("Boolean");
                    });
                });

                // Group: Work Features
                ribbon_group(ui, "Work Features", tokens, |ui| {
                    let _ = icon_ribbon_btn(ui, "Plane", ToolIconKind::Plane, false, tokens);
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Axis");
                        let _ = ui.small_button("Point");
                        let _ = ui.small_button("UCS");
                    });
                });

                // Group: Additive (AM)
                ribbon_group(ui, "Additive (AM)", tokens, |ui| {
                    let _ = icon_ribbon_btn(
                        ui,
                        "Slice B-Rep",
                        ToolIconKind::SliceAm,
                        state.workspace == WorkspaceKind::Am,
                        tokens,
                    );
                    ui.vertical(|ui| {
                        let _ = ui.small_button("Gyroid Infill");
                        let _ = ui.small_button("Supports");
                        let _ = ui.small_button("G-Code");
                    });
                });
            });
        });
}

pub fn draw_model_browser(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    egui::SidePanel::left("model_browser")
        .default_width(235.0)
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_panel)
                .inner_margin(egui::Margin::same(8))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Model");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Props").clicked() {
                        state.show_properties = !state.show_properties;
                    }
                });
            });
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.tree_filter)
                    .hint_text("Search tree...")
                    .desired_width(f32::INFINITY),
            );
            ui.separator();

            let filter = state.tree_filter.to_lowercase();
            let matches = |name: &str| filter.is_empty() || name.to_lowercase().contains(&filter);

            egui::CollapsingHeader::new(RichText::new("Part1").strong())
                .default_open(true)
                .show(ui, |ui| {
                    if matches("Solid Bodies (1)") {
                        ui.label("Solid Bodies (1)");
                    }
                    if matches("Origin (XY, XZ, YZ)") {
                        ui.label(RichText::new("Origin (XY, XZ, YZ)").color(tokens.text_dim));
                    }
                    if let Some(_id) = state.active_entity_id {
                        let node_name = state.primitive.node_name();
                        if matches(node_name) {
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(
                                        state.show_properties,
                                        format!("{node_name} (B-Rep Solid)"),
                                    )
                                    .clicked()
                                {
                                    state.show_properties = true;
                                }
                                if ui
                                    .small_button("Del")
                                    .on_hover_text("Delete entity (autocloses contextual panel)")
                                    .clicked()
                                {
                                    actions.delete_entity = true;
                                }
                            });
                        }
                    } else if ui.small_button("+ Restore Solid").clicked() {
                        state.active_entity_id = Some(1);
                        actions.rebuild_active = true;
                    }
                    ui.label(
                        RichText::new("x End of Part").color(Color32::from_rgb(248, 113, 113)),
                    );
                });
        });
}

pub fn draw_properties_panel(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    last_error: Option<&str>,
    actions: &mut UiActions,
) {
    if !state.show_properties {
        return;
    }

    let node_name = state.primitive.node_name();
    egui::Window::new(format!("Properties — {node_name}"))
        .default_pos([250.0, 158.0])
        .default_width(255.0)
        .resizable(false)
        .collapsible(true)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!("{node_name} > Feature F1"))
                    .small()
                    .color(tokens.accent_bright),
            );
            ui.separator();

            let mut changed = false;
            match state.primitive {
                PrimitiveKind::Box => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("20x15x10").clicked() {
                            state.width = 20.0;
                            state.height = 15.0;
                            state.depth = 10.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("10 Cube").clicked() {
                            state.width = 10.0;
                            state.height = 10.0;
                            state.depth = 10.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Plate").clicked() {
                            state.width = 40.0;
                            state.height = 30.0;
                            state.depth = 5.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("box_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Width (X):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.width)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Height (Y):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.height)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Depth (Z):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.depth)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();
                        });
                }
                PrimitiveKind::Cylinder => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("R10 H20").clicked() {
                            state.radius = 10.0;
                            state.height = 20.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Pin").clicked() {
                            state.radius = 3.0;
                            state.height = 18.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Disk").clicked() {
                            state.radius = 15.0;
                            state.height = 4.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("cyl_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Radius:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.radius)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Height (Z):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.height)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Segments:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.segments).range(6..=128))
                                .changed();
                            ui.end_row();
                        });
                }
                PrimitiveKind::Sphere => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("R10").clicked() {
                            state.radius = 10.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("R5").clicked() {
                            state.radius = 5.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("R20").clicked() {
                            state.radius = 20.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("sphere_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Radius:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.radius)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Rings:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.rings).range(4..=64))
                                .changed();
                            ui.end_row();

                            ui.label("Sectors:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.segments).range(6..=128))
                                .changed();
                            ui.end_row();
                        });
                }
                PrimitiveKind::Cone => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Presets:").small().color(tokens.text_dim));
                        if ui.small_button("Cone").clicked() {
                            state.radius = 10.0;
                            state.top_radius = 0.0;
                            state.height = 20.0;
                            actions.rebuild_active = true;
                        }
                        if ui.small_button("Frustum").clicked() {
                            state.radius = 10.0;
                            state.top_radius = 4.0;
                            state.height = 16.0;
                            actions.rebuild_active = true;
                        }
                    });
                    ui.add_space(6.0);

                    egui::Grid::new("cone_props_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Bottom R:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.radius)
                                        .range(0.0..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Top R:");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.top_radius)
                                        .range(0.0..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Height (Z):");
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut state.height)
                                        .range(0.1..=500.0)
                                        .speed(0.2)
                                        .suffix(" mm"),
                                )
                                .changed();
                            ui.end_row();

                            ui.label("Segments:");
                            changed |= ui
                                .add(egui::DragValue::new(&mut state.segments).range(6..=128))
                                .changed();
                            ui.end_row();
                        });
                }
            }

            if changed {
                actions.rebuild_active = true;
            }

            if let Some(err) = last_error {
                ui.add_space(4.0);
                ui.colored_label(Color32::LIGHT_RED, err);
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    actions.rebuild_active = true;
                    state.show_properties = false;
                }
                if ui.button("Rebuild").clicked() {
                    actions.rebuild_active = true;
                }
            });
        });
}

pub fn draw_bottom_timeline(ctx: &egui::Context, state: &UiState, tokens: ThemeTokens) {
    if !state.show_timeline {
        return;
    }
    egui::TopBottomPanel::bottom("bottom_timeline")
        .frame(
            egui::Frame::NONE
                .fill(tokens.bg_title)
                .inner_margin(egui::Margin::symmetric(10, 4))
                .stroke(Stroke::new(1.0_f32, tokens.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Home").color(tokens.text_dim));
                ui.separator();
                ui.strong("Part1.zcc");
                ui.separator();
                ui.label(RichText::new("Timeline:").small().color(tokens.text_dim));
                let _ = ui.small_button("Origin");
                let _ = ui.small_button(format!("F1: {}", state.primitive.node_name()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} | GPL-3.0 | Local-First",
                            state.workspace.label()
                        ))
                        .small()
                        .color(tokens.text_dim),
                    );
                });
            });
        });
}

pub fn draw_t_toolbar(
    ctx: &egui::Context,
    rect: egui::Rect,
    state: &mut UiState,
    tokens: ThemeTokens,
    actions: &mut UiActions,
) {
    if !state.show_t_toolbar || state.zen_mode {
        return;
    }

    egui::Area::new(egui::Id::new("viewport_t_toolbar"))
        .fixed_pos(Pos2::new(rect.left() + 10.0, rect.top() + 12.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(tokens.bg_panel.gamma_multiply(0.92))
                .stroke(Stroke::new(1.0_f32, tokens.border))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::same(5))
                .show(ui, |ui| {
                    ui.set_max_width(48.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Tools").size(9.5).color(tokens.text_dim));
                        ui.separator();
                        let _ = ui.small_button("Sel").on_hover_text("Select Filter");
                        let _ = ui
                            .small_button("Meas")
                            .on_hover_text("Measure Distance/Area");
                        let _ = ui.small_button("MBD").on_hover_text("3D Annotations");
                        let _ = ui.small_button("Sect").on_hover_text("Section View");
                        let _ = ui.small_button("Snap").on_hover_text("Snap Settings");
                        ui.separator();
                        for kind in PrimitiveKind::ALL {
                            let short = &kind.short_label()[..3];
                            let selected = state.primitive == kind;
                            if ui
                                .selectable_label(selected, short)
                                .on_hover_text(kind.short_label())
                                .clicked()
                            {
                                state.primitive = kind;
                                state.show_properties = true;
                                actions.rebuild_active = true;
                            }
                        }
                    });
                });
        });

    // Heads-up View Bar centered at top of viewport when SW3D preset is active
    if state.layout_preset == LayoutPreset::Sw3d {
        egui::Area::new(egui::Id::new("sw3d_headsup_bar"))
            .fixed_pos(Pos2::new(
                (rect.center().x - 110.0).max(rect.left() + 70.0),
                rect.top() + 10.0,
            ))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(tokens.bg_panel.gamma_multiply(0.92))
                    .stroke(Stroke::new(1.0_f32, tokens.border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let _ = ui.small_button("Fit");
                            let _ = ui.small_button("Section");
                            let _ = ui.small_button("Shaded");
                            if ui.small_button("Props").clicked() {
                                state.show_properties = !state.show_properties;
                            }
                        });
                    });
            });
    }
}

pub fn draw_viewport_overlays(
    ctx: &egui::Context,
    rect: egui::Rect,
    camera: &mut OrbitCamera,
    show_viewcube: bool,
    core_status: &str,
    last_ipc_ms: f64,
    tri_count: usize,
) -> Option<AppCommand> {
    let mut triggered = None;

    // 1. Interactive 3D ViewCube + Mini Navigation Bar (top-right)
    if show_viewcube {
        let cube_rect = Rect::from_min_size(
            Pos2::new(rect.right() - 96.0, rect.top() + 12.0),
            egui::vec2(82.0, 82.0),
        );
        egui::Area::new(egui::Id::new("viewcube_3d"))
            .fixed_pos(cube_rect.min)
            .show(ctx, |ui| {
                let (allocated, _) = ui.allocate_exact_size(cube_rect.size(), egui::Sense::hover());
                if let Some(cmd) = draw_viewcube(ui, allocated, camera) {
                    triggered = Some(cmd);
                }
            });
    }

    egui::Area::new(egui::Id::new("viewport_nav_bar"))
        .fixed_pos(Pos2::new(rect.right() - 42.0, rect.top() + 102.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    if ui.small_button("ISO").on_hover_text("Isometric").clicked() {
                        triggered = Some(AppCommand::ViewIso);
                    }
                    if ui
                        .small_button("RST")
                        .on_hover_text("Reset Camera")
                        .clicked()
                    {
                        triggered = Some(AppCommand::ResetCamera);
                    }
                    if ui
                        .small_button("ZEN")
                        .on_hover_text("Toggle Zen (F12)")
                        .clicked()
                    {
                        triggered = Some(AppCommand::ToggleZen);
                    }
                });
            });
        });

    // 2. Dynamic XYZ Triad (bottom-left)
    let origin = egui::pos2(rect.left() + 42.0, rect.bottom() - 56.0);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("xyz_triad"),
    ));
    let len = 24.0_f32;
    for (axis, color, label) in [
        (Vec3::X, Color32::from_rgb(235, 75, 75), "X"),
        (Vec3::Y, Color32::from_rgb(65, 215, 95), "Y"),
        (Vec3::Z, Color32::from_rgb(70, 145, 245), "Z"),
    ] {
        let [dx, dy] = camera.project_axis_2d(axis);
        let tip = egui::pos2(origin.x + dx * len, origin.y + dy * len);
        painter.line_segment([origin, tip], Stroke::new(2.0_f32, color));
        painter.text(
            egui::pos2(tip.x + dx * 8.0, tip.y + dy * 8.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::monospace(10.0),
            color,
        );
    }

    // 3. Live Telemetry HUD (bottom-right)
    egui::Area::new(egui::Id::new("telemetry_hud"))
        .fixed_pos(egui::pos2(rect.right() - 295.0, rect.bottom() - 26.0))
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!(
                    "{core_status}  |  IPC: {last_ipc_ms:.2} ms  |  Tris: {tri_count}"
                ))
                .small()
                .monospace()
                .color(Color32::from_rgb(180, 190, 205)),
            );
        });

    triggered
}

/// Radial Pie Menu triggered by `Q` or right-click inside the viewport (`F19`).
pub fn draw_radial_pie_menu(
    ctx: &egui::Context,
    center: Pos2,
    tokens: ThemeTokens,
) -> (Option<AppCommand>, bool) {
    let items: [(&str, AppCommand); 6] = [
        ("TOP", AppCommand::ViewTop),
        ("ISO", AppCommand::ViewIso),
        ("Cylinder", AppCommand::CreateCylinder),
        ("Sphere", AppCommand::CreateSphere),
        ("Cone", AppCommand::CreateCone),
        ("Box", AppCommand::CreateBox),
    ];

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("radial_pie_menu"),
    ));
    let radius = 78.0_f32;
    painter.circle(
        center,
        18.0_f32,
        tokens.bg_prop,
        Stroke::new(1.5_f32, tokens.accent),
    );

    let pointer = ctx.pointer_hover_pos();
    let clicked = ctx.input(|i| i.pointer.primary_clicked());
    let mut selected = None;

    for (idx, (label, cmd)) in items.iter().enumerate() {
        let angle = (idx as f32) * (std::f32::consts::TAU / 6.0) - std::f32::consts::FRAC_PI_2;
        let item_pos = Pos2::new(
            center.x + angle.cos() * radius,
            center.y + angle.sin() * radius,
        );
        let pill_rect = Rect::from_center_size(item_pos, egui::vec2(74.0, 24.0));
        let hovered = pointer.is_some_and(|p| pill_rect.contains(p));
        let bg = if hovered {
            tokens.accent
        } else {
            tokens.bg_prop
        };
        let border = if hovered {
            tokens.accent_bright
        } else {
            tokens.border
        };
        painter.rect(
            pill_rect,
            egui::CornerRadius::same(3),
            bg,
            Stroke::new(1.2_f32, border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            item_pos,
            egui::Align2::CENTER_CENTER,
            *label,
            egui::FontId::proportional(11.0),
            if hovered { Color32::WHITE } else { tokens.text },
        );
        if hovered && clicked {
            selected = Some(*cmd);
        }
    }

    let close = selected.is_some()
        || ctx.input(|i| i.key_pressed(egui::Key::Escape) || (clicked && selected.is_none()));
    (selected, close)
}

fn ribbon_group(
    ui: &mut egui::Ui,
    title: &str,
    tokens: ThemeTokens,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    ui.vertical(|ui| {
        ui.horizontal(add_contents);
        ui.label(RichText::new(title).size(10.0).color(tokens.text_dim));
    });
    ui.separator();
}

fn icon_ribbon_btn(
    ui: &mut egui::Ui,
    label: &str,
    kind: ToolIconKind,
    active: bool,
    tokens: ThemeTokens,
) -> bool {
    let size = egui::vec2(66.0, 52.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            tokens.accent.gamma_multiply(0.28)
        } else if response.hovered() {
            tokens.bg_prop
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            Stroke::new(1.0_f32, tokens.accent)
        } else if response.hovered() {
            Stroke::new(1.0_f32, tokens.border)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(2),
            fill,
            border,
            egui::StrokeKind::Inside,
        );

        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 17.0),
            egui::vec2(26.0, 26.0),
        );
        draw_tool_icon(ui.painter(), icon_rect, kind, tokens.accent_bright);
        ui.painter().text(
            Pos2::new(rect.center().x, rect.bottom() - 10.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(10.5),
            tokens.text,
        );
    }
    response.clicked()
}
