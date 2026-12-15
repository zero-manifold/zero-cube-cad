//! UI layout presets (`In3D`, `SW3D`, `F3D`, `OS3D`, `NX3D`, `B3D`) and Preferences window (`F57a`).

use eframe::egui::{self, Color32, RichText, Stroke};
use serde::{Deserialize, Serialize};

use crate::icons::IconStyle;
use crate::navigation::{NavigationScheme, UnitSystem};
use crate::theme::{ThemeMode, ThemeTokens};
use crate::ui::{UiActions, UiState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpPanelSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutPreset {
    In3D,
    Sw3d,
    F3d,
    Os3d,
    Nx3d,
    B3d,
}

impl LayoutPreset {
    pub const ALL: [Self; 6] = [
        Self::In3D,
        Self::Sw3d,
        Self::F3d,
        Self::Os3d,
        Self::Nx3d,
        Self::B3d,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::In3D => "In3D",
            Self::Sw3d => "SW3D",
            Self::F3d => "F3D",
            Self::Os3d => "OS3D",
            Self::Nx3d => "NX3D",
            Self::B3d => "B3D",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::In3D => "In3D — Classic Ribbon",
            Self::Sw3d => "SW3D — CommandManager",
            Self::F3d => "F3D — Timeline Studio",
            Self::Os3d => "OS3D — Web Compact",
            Self::Nx3d => "NX3D — Resource Bar",
            Self::B3d => "B3D — Viewport-First",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::In3D => "Ribbon superior con pestañas arriba, Model Browser izquierdo y Properties flotante.",
            Self::Sw3d => "Menú clásico + pestañas debajo del Ribbon + barra Heads-up centrada en viewport.",
            Self::F3d => "Toolbar compacta, Properties ligero y Timeline paramétrico inferior destacado.",
            Self::Os3d => "Toolbar única plana de 1 fila, árbol dividido y barra de herramientas derecha.",
            Self::Nx3d => "Resource Bar vertical estrecha a la izquierda y filtros rápidos de selección.",
            Self::B3d => "Sin Ribbon grueso: barra lateral T en viewport, panel N y Outliner a la derecha.",
        }
    }

    pub fn op_panel_side(self) -> OpPanelSide {
        match self {
            Self::F3d | Self::B3d => OpPanelSide::Right,
            Self::In3D | Self::Sw3d | Self::Os3d | Self::Nx3d => OpPanelSide::Left,
        }
    }

    /// Unified solid operations (`F3D`, `OS3D`) group New/Join/Cut in one button;
    /// separated layouts (`In3D`, `SW3D`, `NX3D`, `B3D`) expose independent Additive and Cut buttons.
    pub fn uses_unified_solid_ops(self) -> bool {
        matches!(self, Self::F3d | Self::Os3d)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemePreset {
    #[default]
    ZeroCube,
    In3D,
    Sw3d,
    F3d,
    Os3d,
    Nx3d,
    B3d,
    Custom,
}

impl ThemePreset {
    pub const PRESETS: [Self; 7] = [
        Self::ZeroCube,
        Self::In3D,
        Self::Sw3d,
        Self::F3d,
        Self::Os3d,
        Self::Nx3d,
        Self::B3d,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ZeroCube => "ZeroCube",
            Self::In3D => "In3D",
            Self::Sw3d => "SW3D",
            Self::F3d => "F3D",
            Self::Os3d => "OS3D",
            Self::Nx3d => "NX3D",
            Self::B3d => "B3D",
            Self::Custom => "Personalizado",
        }
    }

    pub fn components(self) -> Option<(ThemeMode, LayoutPreset, IconStyle)> {
        match self {
            Self::ZeroCube => Some((ThemeMode::Dark, LayoutPreset::In3D, IconStyle::ZeroCube)),
            Self::In3D => Some((ThemeMode::Light, LayoutPreset::In3D, IconStyle::In3d)),
            Self::Sw3d => Some((ThemeMode::Light, LayoutPreset::Sw3d, IconStyle::Sw3d)),
            Self::F3d => Some((ThemeMode::Light, LayoutPreset::F3d, IconStyle::F3d)),
            Self::Os3d => Some((ThemeMode::Light, LayoutPreset::Os3d, IconStyle::Os3d)),
            Self::Nx3d => Some((ThemeMode::Midnight, LayoutPreset::Nx3d, IconStyle::Nx3d)),
            Self::B3d => Some((ThemeMode::Dark, LayoutPreset::B3d, IconStyle::B3d)),
            Self::Custom => None,
        }
    }

    pub fn detect(theme: ThemeMode, layout: LayoutPreset, icons: IconStyle) -> Self {
        for preset in Self::PRESETS {
            if preset.components() == Some((theme, layout, icons)) {
                return preset;
            }
        }
        Self::Custom
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreferencesTab {
    General,
    Appearance,
    Layout,
    Navigation,
    Agentic,
    SaveLoad,
}

impl PreferencesTab {
    pub const ALL: [Self; 6] = [
        Self::General,
        Self::Appearance,
        Self::Layout,
        Self::Navigation,
        Self::Agentic,
        Self::SaveLoad,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Apariencia",
            Self::Layout => "Disposición (UI)",
            Self::Navigation => "Navegación",
            Self::Agentic => "Agentic / MCP",
            Self::SaveLoad => "Guardado (.zcc)",
        }
    }
}

pub fn draw_preferences_window(
    ctx: &egui::Context,
    state: &mut UiState,
    tokens: ThemeTokens,
    core_status: &str,
    actions: &mut UiActions,
) {
    if !state.show_preferences {
        return;
    }

    let mut open = state.show_preferences;
    egui::Window::new("Preferencias — ZeroCubeCAD")
        .open(&mut open)
        .default_size([640.0, 420.0])
        .resizable(true)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Buscar:").small().color(tokens.text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut state.prefs_search)
                        .desired_width(220.0)
                        .hint_text("Filtrar categoría o ajuste..."),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("Perfil activo: {}", state.layout_preset.code()))
                            .small()
                            .color(tokens.accent_bright),
                    );
                });
            });
            ui.separator();

            let q = state.prefs_search.trim().to_ascii_lowercase();
            ui.columns(2, |cols| {
                // Left sidebar categories (note: egui columns(2) splits 50/50 unless using SidePanel/horizontal; use Strip or manual left column)
                cols[0].set_max_width(175.0);
                cols[0].vertical(|ui| {
                    for tab in PreferencesTab::ALL {
                        let visible = q.is_empty() || tab.label().to_ascii_lowercase().contains(&q);
                        if !visible {
                            continue;
                        }
                        let selected = state.prefs_tab == tab;
                        if ui.selectable_label(selected, tab.label()).clicked() {
                            state.prefs_tab = tab;
                        }
                    }
                });

                cols[1].vertical(|ui| match state.prefs_tab {
                    PreferencesTab::General => {
                        ui.heading("General");
                        ui.separator();
                        egui::Grid::new("prefs_general_grid")
                            .num_columns(2)
                            .spacing([14.0, 8.0])
                            .show(ui, |ui| {
                                ui.label("Idioma de interfaz:");
                                egui::ComboBox::from_id_salt("prefs_lang")
                                    .selected_text(&state.language)
                                    .show_ui(ui, |ui| {
                                        for lang in ["Sistema", "Español", "English"] {
                                            ui.selectable_value(
                                                &mut state.language,
                                                lang.to_string(),
                                                lang,
                                            );
                                        }
                                    });
                                ui.end_row();

                                ui.label("Unidades del modelo:");
                                egui::ComboBox::from_id_salt("prefs_units")
                                    .selected_text(state.unit_system.label())
                                    .show_ui(ui, |ui| {
                                        for u in UnitSystem::ALL {
                                            if ui
                                                .selectable_value(
                                                    &mut state.unit_system,
                                                    u,
                                                    u.label(),
                                                )
                                                .clicked()
                                            {
                                                state.units = u.length_unit().to_string();
                                            }
                                        }
                                    });
                                ui.end_row();
                            });
                    }
                    PreferencesTab::Appearance => {
                        ui.heading("Apariencia e Interfaz");
                        ui.separator();

                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Tema (Maestro):").strong());
                            for preset in ThemePreset::PRESETS {
                                if ui
                                    .selectable_label(state.theme_preset == preset, preset.label())
                                    .clicked()
                                {
                                    state.theme_preset = preset;
                                    if let Some((mode, layout, icons)) = preset.components() {
                                        state.theme_mode = mode;
                                        state.layout_preset = layout;
                                        state.icon_style = icons;
                                        if layout == LayoutPreset::B3d {
                                            state.show_t_toolbar = true;
                                        }
                                        actions.theme_changed = true;
                                    }
                                }
                            }
                            if state.theme_preset == ThemePreset::Custom {
                                ui.label(
                                    RichText::new("(Personalizado)")
                                        .small()
                                        .color(tokens.accent_bright),
                                );
                            }
                        });
                        ui.add_space(6.0);
                        ui.separator();

                        ui.horizontal_wrapped(|ui| {
                            ui.label("Color:");
                            for mode in ThemeMode::ALL {
                                if ui
                                    .selectable_label(state.theme_mode == mode, mode.label())
                                    .clicked()
                                {
                                    state.theme_mode = mode;
                                    state.theme_preset = ThemePreset::detect(
                                        state.theme_mode,
                                        state.layout_preset,
                                        state.icon_style,
                                    );
                                    actions.theme_changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Iconos:");
                            for icon_style in IconStyle::ALL {
                                if ui
                                    .selectable_label(
                                        state.icon_style == icon_style,
                                        icon_style.code(),
                                    )
                                    .on_hover_text(icon_style.label())
                                    .clicked()
                                {
                                    state.icon_style = icon_style;
                                    state.theme_preset = ThemePreset::detect(
                                        state.theme_mode,
                                        state.layout_preset,
                                        state.icon_style,
                                    );
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Layout:");
                            for preset in LayoutPreset::ALL {
                                if ui
                                    .selectable_label(state.layout_preset == preset, preset.code())
                                    .on_hover_text(preset.label())
                                    .clicked()
                                {
                                    state.layout_preset = preset;
                                    if preset == LayoutPreset::B3d {
                                        state.show_t_toolbar = true;
                                    }
                                    state.theme_preset = ThemePreset::detect(
                                        state.theme_mode,
                                        state.layout_preset,
                                        state.icon_style,
                                    );
                                }
                            }
                        });
                        let op_mode_hint = if state.layout_preset.uses_unified_solid_ops() {
                            "Operaciones de sólido: Unificadas (Crear / Unir / Cortar en 1 botón)"
                        } else {
                            "Operaciones de sólido: Separadas (Aditivo + Corte independientes)"
                        };
                        ui.label(RichText::new(op_mode_hint).small().color(tokens.text_dim));
                        ui.add_space(6.0);
                        ui.checkbox(
                            &mut state.accent_follows_tab,
                            "Color de acento sigue la pestaña activa",
                        );
                        ui.horizontal(|ui| {
                            ui.label("Escala UI:");
                            ui.add(
                                egui::Slider::new(&mut state.ui_scale, 0.85..=1.35)
                                    .step_by(0.05)
                                    .suffix("x"),
                            );
                            if ui.small_button("100%").clicked() {
                                state.ui_scale = 1.0;
                            }
                        });
                        ui.add_space(6.0);
                        ui.checkbox(&mut state.show_viewcube, "Mostrar ViewCube 3D");
                        ui.checkbox(&mut state.show_timeline, "Mostrar Timeline inferior");
                    }
                    PreferencesTab::Layout => {
                        ui.heading("Disposición e Interfaces (Layout Presets)");
                        ui.label(
                            RichText::new(
                                "Elige el estilo de interfaz con el que te sientas más cómodo:",
                            )
                            .small()
                            .color(tokens.text_dim),
                        );
                        ui.add_space(6.0);
                        for preset in LayoutPreset::ALL {
                            let selected = state.layout_preset == preset;
                            let frame = egui::Frame::NONE
                                .fill(if selected {
                                    tokens.accent.gamma_multiply(0.22)
                                } else {
                                    tokens.bg_panel
                                })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if selected {
                                        tokens.accent
                                    } else {
                                        tokens.border
                                    },
                                ))
                                .inner_margin(egui::Margin::same(6));
                            frame.show(ui, |ui| {
                                if ui
                                    .radio(selected, RichText::new(preset.label()).strong())
                                    .clicked()
                                {
                                    state.layout_preset = preset;
                                    if preset == LayoutPreset::B3d {
                                        state.show_t_toolbar = true;
                                    }
                                    state.theme_preset = ThemePreset::detect(
                                        state.theme_mode,
                                        state.layout_preset,
                                        state.icon_style,
                                    );
                                }
                                ui.label(
                                    RichText::new(preset.summary())
                                        .small()
                                        .color(tokens.text_dim),
                                );
                            });
                            ui.add_space(4.0);
                        }
                        ui.checkbox(
                            &mut state.show_t_toolbar,
                            "Mostrar barra lateral de herramientas (T)",
                        );
                    }
                    PreferencesTab::Navigation => {
                        ui.heading("Navegación 3D");
                        ui.separator();
                        for scheme in NavigationScheme::ALL {
                            ui.radio_value(&mut state.navigation_scheme, scheme, scheme.label());
                        }
                        ui.add_space(6.0);
                        ui.checkbox(&mut state.invert_zoom, "Invertir dirección de zoom");
                    }
                    PreferencesTab::Agentic => {
                        ui.heading("Agentic / Puente MCP");
                        ui.separator();
                        ui.label(format!("Estado del núcleo: {core_status}"));
                        ui.checkbox(
                            &mut state.agentic_auto_validate_am,
                            "Validar imprimibilidad AM / espesores automáticamente",
                        );
                        ui.label(
                            RichText::new(
                                "zc-server soporta modo headless JSON/CLI para agentes externos.",
                            )
                            .small()
                            .color(tokens.text_dim),
                        );
                    }
                    PreferencesTab::SaveLoad => {
                        ui.heading("Guardado y Recuperación (.zcc)");
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("Archivo por defecto:");
                            ui.text_edit_singleline(&mut state.project_path);
                        });
                        ui.checkbox(
                            &mut state.autosave_enabled,
                            "Activar respaldo automático local (.zcc)",
                        );
                    }
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Restaurar valores").clicked() {
                    let keep_open = state.show_preferences;
                    *state = UiState::default();
                    state.show_preferences = keep_open;
                    actions.theme_changed = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(RichText::new("Aceptar").color(Color32::WHITE))
                        .clicked()
                    {
                        state.show_preferences = false;
                    }
                });
            });
        });
    state.show_preferences = open;
}
