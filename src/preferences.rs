//! Preferences window (`F57a`).

use eframe::egui::{self, Color32, RichText, Stroke};

use crate::icons::IconStyle;
use crate::navigation::{NavigationScheme, UnitSystem};
pub use crate::presets::{LayoutPreset, OpPanelSide, ThemePreset};
use crate::theme::{ThemeMode, ThemeTokens};
use crate::ui::{UiActions, UiState};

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
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(tokens.bg_panel)
                .stroke(egui::Stroke::new(1.0_f32, tokens.border)),
        )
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
