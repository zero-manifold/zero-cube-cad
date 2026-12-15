//! Decoupled semantic command catalog and `Ctrl+K` Command Palette (`F18`).

use eframe::egui::{self, RichText};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCommand {
    ViewIso,
    ViewTop,
    ViewFront,
    ViewRight,
    ViewBack,
    ViewLeft,
    ResetCamera,
    ToggleProperties,
    ToggleToolbar,
    ToggleTheme,
    ToggleZen,
    OpenPreferences,
    CreateBox,
    CreateCylinder,
    CreateSphere,
    CreateCone,
    RebuildActive,
    Undo,
    Redo,
    SaveProject,
    OpenProject,
    RollLeft15,
    RollRight15,
    SketchLine,
    SketchRect,
    SketchCircle,
    SketchArc,
    ExitSketch,
    BenchmarkBracketStep,
}

#[derive(Debug, Clone, Copy)]
pub struct CommandDef {
    pub id: AppCommand,
    pub title: &'static str,
    pub shortcut: &'static str,
    pub category: &'static str,
}

pub const COMMANDS: &[CommandDef] = &[
    CommandDef {
        id: AppCommand::RollLeft15,
        title: "Camera: Roll Left 15 deg",
        shortcut: "Alt+Left",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::RollRight15,
        title: "Camera: Roll Right 15 deg",
        shortcut: "Alt+Right",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ViewIso,
        title: "View: Isometric",
        shortcut: "1",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ViewTop,
        title: "View: Top",
        shortcut: "7",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ViewFront,
        title: "View: Front",
        shortcut: "1",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ViewRight,
        title: "View: Right",
        shortcut: "3",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ViewBack,
        title: "View: Back",
        shortcut: "",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ViewLeft,
        title: "View: Left",
        shortcut: "",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ResetCamera,
        title: "View: Reset Camera",
        shortcut: "Home",
        category: "Camera",
    },
    CommandDef {
        id: AppCommand::ToggleProperties,
        title: "Panel: Toggle Properties",
        shortcut: "N",
        category: "UI",
    },
    CommandDef {
        id: AppCommand::ToggleToolbar,
        title: "Panel: Toggle Viewport Toolbar",
        shortcut: "T",
        category: "UI",
    },
    CommandDef {
        id: AppCommand::ToggleTheme,
        title: "Theme: Toggle Dark / Light",
        shortcut: "",
        category: "UI",
    },
    CommandDef {
        id: AppCommand::ToggleZen,
        title: "View: Toggle Zen Mode",
        shortcut: "F12",
        category: "UI",
    },
    CommandDef {
        id: AppCommand::OpenPreferences,
        title: "Edit: Preferences",
        shortcut: "Ctrl+,",
        category: "Edit",
    },
    CommandDef {
        id: AppCommand::CreateBox,
        title: "Primitive: Box",
        shortcut: "",
        category: "Model",
    },
    CommandDef {
        id: AppCommand::CreateCylinder,
        title: "Primitive: Cylinder",
        shortcut: "",
        category: "Model",
    },
    CommandDef {
        id: AppCommand::CreateSphere,
        title: "Primitive: Sphere",
        shortcut: "",
        category: "Model",
    },
    CommandDef {
        id: AppCommand::CreateCone,
        title: "Primitive: Cone",
        shortcut: "",
        category: "Model",
    },
    CommandDef {
        id: AppCommand::RebuildActive,
        title: "Model: Rebuild Active",
        shortcut: "F5",
        category: "Model",
    },
    CommandDef {
        id: AppCommand::Undo,
        title: "Edit: Undo",
        shortcut: "Ctrl+Z",
        category: "Edit",
    },
    CommandDef {
        id: AppCommand::Redo,
        title: "Edit: Redo",
        shortcut: "Ctrl+Y",
        category: "Edit",
    },
    CommandDef {
        id: AppCommand::SaveProject,
        title: "File: Save .zcc",
        shortcut: "Ctrl+S",
        category: "File",
    },
    CommandDef {
        id: AppCommand::OpenProject,
        title: "File: Open .zcc",
        shortcut: "Ctrl+O",
        category: "File",
    },
    CommandDef {
        id: AppCommand::BenchmarkBracketStep,
        title: "Benchmark: Bracket 60x40x8 + STEP Export",
        shortcut: "",
        category: "Benchmark",
    },
];

#[derive(Default)]
pub struct CommandPaletteState {
    pub open: bool,
    pub query: String,
    pub focus_requested: bool,
}

impl CommandPaletteState {
    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.query.clear();
            self.focus_requested = true;
        }
    }

    pub fn draw(&mut self, ctx: &egui::Context) -> Option<AppCommand> {
        if !self.open {
            return None;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return None;
        }

        let mut triggered = None;
        let query_lower = self.query.trim().to_lowercase();
        let filtered: Vec<&CommandDef> = COMMANDS
            .iter()
            .filter(|c| {
                query_lower.is_empty()
                    || c.title.to_lowercase().contains(&query_lower)
                    || c.category.to_lowercase().contains(&query_lower)
            })
            .collect();

        egui::Window::new("Command Palette (Ctrl+K)")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0_f32, 92.0_f32])
            .fixed_size([380.0_f32, 260.0_f32])
            .show(ctx, |ui| {
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Type a command...")
                        .desired_width(f32::INFINITY),
                );
                if self.focus_requested {
                    edit.request_focus();
                    self.focus_requested = false;
                }

                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some(first) = filtered.first() {
                        triggered = Some(first.id);
                        self.open = false;
                    }
                }

                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(210.0)
                    .show(ui, |ui| {
                        for cmd in filtered {
                            ui.horizontal(|ui| {
                                if ui.selectable_label(false, cmd.title).clicked() {
                                    triggered = Some(cmd.id);
                                    self.open = false;
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if !cmd.shortcut.is_empty() {
                                            ui.label(
                                                RichText::new(cmd.shortcut).small().monospace(),
                                            );
                                        }
                                        ui.label(RichText::new(cmd.category).small().weak());
                                    },
                                );
                            });
                        }
                    });
            });

        triggered
    }
}
