//! Multi-window example: opens a secondary Settings window from the Main window,
//! each with independent size constraints, shared live typing across windows (#180),
//! and closes it without exiting the app.

use eayui_components::{Button, ButtonVariant, Card, TextInput, ui};
use eayui_core::{
    AppHandle, EayApp, EayTheme, FontWeight, Message, NodeId, Result, UiArena, WindowConfig,
    WindowKey, run_app,
};

const NOTE_FIELD: u64 = 1;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    Increment,
    OpenSettings,
    CloseSettings,
    ToggleTheme,
}

impl Message for Msg {}

struct MultiWindowApp {
    handle: Option<AppHandle>,
    settings_window: Option<WindowKey>,
    count: i32,
    note: String,
    dark: bool,
    theme: EayTheme,
}

impl Default for MultiWindowApp {
    fn default() -> Self {
        Self {
            handle: None,
            settings_window: None,
            count: 0,
            note: "Hello across both windows".to_string(),
            dark: true,
            theme: EayTheme::dark(),
        }
    }
}

impl MultiWindowApp {
    fn main_view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let settings_open = self.settings_window.is_some();
        let status = if settings_open {
            "Settings window is open — type in either window to sync live."
        } else {
            "Click Open Settings to launch a second native window."
        };
        let count_label = format!("Count: {}", self.count);
        ui!(arena, theme =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                p: theme.space.lg,
                bg: theme.colors.canvas,
                children: [
                    Container(
                        w: 440.0,
                        child: Card(
                            "Main Window",
                            child: Column(
                                gap: theme.space.md,
                                children: [
                                    Text(status, size: theme.type_scale.small, color: theme.colors.text_muted),
                                    Text(
                                        count_label,
                                        size: theme.type_scale.heading,
                                        weight: FontWeight::SemiBold,
                                        color: theme.colors.accent,
                                    ),
                                    TextInput(
                                        self.note.as_str(),
                                        label: "Shared Note",
                                        placeholder: "Type here to update Settings window live…",
                                        field_id: NOTE_FIELD,
                                    ),
                                    Row(
                                        gap: theme.space.sm,
                                        children: [
                                            Button("Increment", variant: ButtonVariant::Secondary, on_click: Msg::Increment),
                                            if settings_open {
                                                Button("Close Settings", variant: ButtonVariant::Outline, on_click: Msg::CloseSettings)
                                            } else {
                                                Button("Open Settings", variant: ButtonVariant::Primary, on_click: Msg::OpenSettings)
                                            },
                                        ],
                                    ),
                                ],
                            ),
                        ),
                    ),
                ],
            )
        )
    }

    fn settings_view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mode_label = if self.dark {
            "Switch to Light Theme"
        } else {
            "Switch to Dark Theme"
        };
        let note_preview = format!("Shared note: {}", self.note);
        ui!(arena, theme =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                p: theme.space.md,
                bg: theme.colors.canvas,
                children: [
                    Container(
                        w: 360.0,
                        child: Card(
                            "Settings",
                            child: Column(
                                gap: theme.space.md,
                                children: [
                                    Text(
                                        note_preview,
                                        size: theme.type_scale.body,
                                        weight: FontWeight::Medium,
                                        color: theme.colors.text,
                                    ),
                                    TextInput(
                                        self.note.as_str(),
                                        label: "Edit Shared Note",
                                        placeholder: "Updates Main window live…",
                                        field_id: NOTE_FIELD,
                                    ),
                                    Row(
                                        gap: theme.space.sm,
                                        children: [
                                            Button(mode_label, variant: ButtonVariant::Primary, on_click: Msg::ToggleTheme),
                                            Button("Close", variant: ButtonVariant::Outline, on_click: Msg::CloseSettings),
                                        ],
                                    ),
                                ],
                            ),
                        ),
                    ),
                ],
            )
        )
    }
}

impl EayApp for MultiWindowApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — Multi-Window"
    }

    fn window(&self) -> WindowConfig {
        WindowConfig::new()
            .title("eayui — Main Window")
            .size(640.0, 460.0)
            .min_size(480.0, 360.0)
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_start(&mut self, handle: AppHandle) {
        self.handle = Some(handle);
    }

    fn on_field_change(&mut self, field: u64, text: &str) {
        if field == NOTE_FIELD {
            self.note = text.to_string();
        }
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Increment => self.count += 1,
            Msg::OpenSettings => {
                if self.settings_window.is_some() {
                    return;
                }
                if let Some(handle) = &self.handle {
                    let config = WindowConfig::new()
                        .title("Settings")
                        .size(440.0, 340.0)
                        .min_size(380.0, 300.0)
                        .max_size(600.0, 480.0);
                    if let Ok(key) = handle.open_window(config) {
                        self.settings_window = Some(key);
                    }
                }
            }
            Msg::CloseSettings => {
                if let (Some(handle), Some(key)) = (&self.handle, self.settings_window.take()) {
                    handle.close_window(key);
                }
            }
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
        }
    }

    fn on_window_closed(&mut self, window: WindowKey) {
        if self.settings_window == Some(window) {
            self.settings_window = None;
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.main_view(arena, theme)
    }

    fn view_for_window(&self, window: WindowKey, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if self.settings_window == Some(window) {
            self.settings_view(arena, theme)
        } else {
            self.main_view(arena, theme)
        }
    }
}

fn main() -> Result<()> {
    run_app(MultiWindowApp::default())
}
