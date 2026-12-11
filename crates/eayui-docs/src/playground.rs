//! Live Interactive Props Playground panel (`DetailTab::Playground`) available on
//! every `/docs/components/<slug>` page with real-time theme/prop tuning and
//! auto-generated Rust Builder code.

use crate::catalog::{ComponentId, find_by_id};
use crate::previews::build_preview;
use crate::{DocsApp, copy_to_clipboard};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ControlSize, ControlState, IconKind,
    Separator,
};
use eayui_core::{
    ActionId, ColorRole, EayTheme, NodeId, RadiusScale, UiArena, div, text, text_medium,
    text_semibold,
};

/// Base action ID for Playground `ControlSize` buttons (`Sm`, `Md`, `Lg`).
pub const ACT_PG_SIZE_BASE: ActionId = 7260;
/// Base action ID for Playground `ControlState` buttons (`Default`, `Focused`, `Disabled`, `Invalid`).
pub const ACT_PG_STATE_BASE: ActionId = 7263;
/// Base action ID for Playground corner radius presets (`0`, `4`, `8`, `12`, `Full`).
pub const ACT_PG_RADIUS_BASE: ActionId = 7267;
/// Base action ID for Playground accent override presets (`Theme`, `Blue`, `Emerald`, `Rose`, `Amber`).
pub const ACT_PG_ACCENT_BASE: ActionId = 7272;
/// Base action ID for Playground stage surface presets (`Canvas`, `Elevated`, `Bordered`).
pub const ACT_PG_SURFACE_BASE: ActionId = 7277;
/// Copy live generated Rust Playground snippet.
pub const ACT_PG_COPY: ActionId = 7280;
/// Reset all Playground overrides back to defaults.
pub const ACT_PG_RESET: ActionId = 7281;

const PG_RADIUS_OPTIONS: [(&str, f32); 5] = [
    ("0px", 0.0),
    ("4px", 4.0),
    ("8px", 8.0),
    ("12px", 12.0),
    ("Full", 20.0),
];

const PG_ACCENT_OPTIONS: [(&str, Option<(&str, &str)>); 5] = [
    ("Theme", None),
    ("Blue", Some(("#3B82F6", "#FFFFFF"))),
    ("Emerald", Some(("#10B981", "#052E16"))),
    ("Rose", Some(("#F43F5E", "#FFFFFF"))),
    ("Amber", Some(("#F59E0B", "#18181B"))),
];

const PG_SURFACE_OPTIONS: [&str; 3] = ["Canvas", "Elevated", "Bordered"];

/// Persistent live configuration for the component Detail Playground tab.
#[derive(Debug, Clone)]
pub(crate) struct PlaygroundState {
    pub radius_idx: usize,
    pub accent_idx: usize,
    pub surface_idx: usize,
    pub copied: bool,
}

impl Default for PlaygroundState {
    fn default() -> Self {
        Self {
            radius_idx: 2,
            accent_idx: 0,
            surface_idx: 0,
            copied: false,
        }
    }
}

impl DocsApp {
    /// Handles clicks originating from the component detail Playground tab.
    pub(crate) fn handle_playground_actions(&mut self, action_id: ActionId) -> bool {
        match action_id {
            id if (ACT_PG_SIZE_BASE..ACT_PG_SIZE_BASE + 3).contains(&id) => {
                self.preview.size = match id - ACT_PG_SIZE_BASE {
                    0 => ControlSize::Sm,
                    2 => ControlSize::Lg,
                    _ => ControlSize::Md,
                };
                self.playground.copied = false;
            }
            id if (ACT_PG_STATE_BASE..ACT_PG_STATE_BASE + 4).contains(&id) => {
                match id - ACT_PG_STATE_BASE {
                    0 => {
                        self.preview.control_state = ControlState::default();
                        self.preview.input_invalid = false;
                    }
                    1 => {
                        self.preview.control_state = ControlState {
                            focused: true,
                            disabled: false,
                        };
                    }
                    2 => {
                        self.preview.control_state = ControlState {
                            focused: false,
                            disabled: true,
                        };
                    }
                    _ => {
                        self.preview.input_invalid = !self.preview.input_invalid;
                    }
                }
                self.playground.copied = false;
            }
            id if (ACT_PG_RADIUS_BASE..ACT_PG_RADIUS_BASE + 5).contains(&id) => {
                self.playground.radius_idx = (id - ACT_PG_RADIUS_BASE) as usize;
                self.playground.copied = false;
            }
            id if (ACT_PG_ACCENT_BASE..ACT_PG_ACCENT_BASE + 5).contains(&id) => {
                self.playground.accent_idx = (id - ACT_PG_ACCENT_BASE) as usize;
                self.playground.copied = false;
            }
            id if (ACT_PG_SURFACE_BASE..ACT_PG_SURFACE_BASE + 3).contains(&id) => {
                self.playground.surface_idx = (id - ACT_PG_SURFACE_BASE) as usize;
                self.playground.copied = false;
            }
            ACT_PG_COPY => {
                if let crate::Route::ComponentDetail(id) = self.route {
                    let snippet = self.playground_rust_snippet(id);
                    copy_to_clipboard(&snippet);
                    self.playground.copied = true;
                }
            }
            ACT_PG_RESET => {
                self.playground = PlaygroundState::default();
                self.preview.size = ControlSize::Md;
                self.preview.control_state = ControlState::default();
                self.preview.input_invalid = false;
            }
            _ => return false,
        }
        true
    }

    fn build_playground_theme(&self) -> EayTheme {
        let (_, base_px) = PG_RADIUS_OPTIONS[self.playground.radius_idx.min(4)];
        let (_, accent_ov) = PG_ACCENT_OPTIONS[self.playground.accent_idx.min(4)];
        let mut builder = self
            .theme
            .to_builder()
            .radius(RadiusScale::from_base(base_px));
        if let Some((acc, on_acc)) = accent_ov {
            builder = builder
                .accent_hex(acc)
                .color_hex(ColorRole::OnAccent, on_acc)
                .color_hex(ColorRole::FocusRing, acc);
        }
        builder.build().unwrap_or(self.theme)
    }

    /// Generates a live Rust Builder snippet reflecting current Playground controls.
    pub(crate) fn playground_rust_snippet(&self, id: ComponentId) -> String {
        let doc = find_by_id(id);
        let (rad_lbl, base_px) = PG_RADIUS_OPTIONS[self.playground.radius_idx.min(4)];
        let (acc_lbl, accent_ov) = PG_ACCENT_OPTIONS[self.playground.accent_idx.min(4)];
        let size_expr = match self.preview.size {
            ControlSize::Sm => "ControlSize::Sm",
            ControlSize::Md => "ControlSize::Md",
            ControlSize::Lg => "ControlSize::Lg",
        };
        let state_comment = if self.preview.control_state.disabled {
            "disabled = true"
        } else if self.preview.control_state.focused {
            "focused = true"
        } else if self.preview.input_invalid {
            "invalid = true"
        } else {
            "default interactive state"
        };

        let mut theme_lines = format!(
            "let theme = EayTheme::{}().to_builder()\n    .radius(RadiusScale::from_base({base_px:.1})) // {rad_lbl}",
            if self.theme_studio.mode.is_dark() { "dark" } else { "light" },
        );
        if let Some((acc, on_acc)) = accent_ov {
            theme_lines.push_str(&format!(
                "\n    .accent_hex(\"{acc}\") // {acc_lbl}\n    .color_hex(ColorRole::OnAccent, \"{on_acc}\")\n    .color_hex(ColorRole::FocusRing, \"{acc}\")"
            ));
        }
        theme_lines.push_str("\n    .build()?;");

        format!(
            "{}\nuse eayui_core::{{ColorRole, EayTheme, RadiusScale}};\n\n// Live Playground config: size = {size_expr}, {state_comment}\n{theme_lines}\n\n{}",
            doc.import_path, doc.code_example
        )
    }

    /// Renders the interactive Props Playground panel inside `DetailTab::Playground`.
    pub(crate) fn render_playground_panel(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pg = &self.playground;
        let pg_theme = self.build_playground_theme();

        let make_row = |arena: &mut UiArena, label: &str, buttons: Vec<NodeId>| {
            div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .gap(8.0)
                .children([
                    div()
                        .w(68.0)
                        .shrink_0()
                        .child(text_medium(arena, label, c.text_muted, t.type_scale.caption))
                        .build(arena),
                    div().row().wrap().gap(5.0).children(buttons).build(arena),
                ])
                .build(arena)
        };

        let size_btns: Vec<NodeId> = [("Sm", ControlSize::Sm), ("Md", ControlSize::Md), ("Lg", ControlSize::Lg)]
            .into_iter()
            .enumerate()
            .map(|(i, (lbl, sz))| {
                Button::new(lbl)
                    .variant(if self.preview.size == sz {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(ACT_PG_SIZE_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let is_default_st =
            !self.preview.control_state.focused && !self.preview.control_state.disabled && !self.preview.input_invalid;
        let state_btns: Vec<NodeId> = [
            ("Default", is_default_st),
            ("Focused", self.preview.control_state.focused),
            ("Disabled", self.preview.control_state.disabled),
            ("Invalid", self.preview.input_invalid),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (lbl, active))| {
            Button::new(lbl)
                .variant(if active {
                    if i == 3 { ButtonVariant::Danger } else { ButtonVariant::Secondary }
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(ACT_PG_STATE_BASE + i as u64)
                .build(arena, t)
        })
        .collect();

        let radius_btns: Vec<NodeId> = PG_RADIUS_OPTIONS
            .iter()
            .enumerate()
            .map(|(i, &(lbl, _))| {
                Button::new(lbl)
                    .variant(if pg.radius_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(ACT_PG_RADIUS_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let accent_btns: Vec<NodeId> = PG_ACCENT_OPTIONS
            .iter()
            .enumerate()
            .map(|(i, &(lbl, _))| {
                Button::new(lbl)
                    .variant(if pg.accent_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(ACT_PG_ACCENT_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let surface_btns: Vec<NodeId> = PG_SURFACE_OPTIONS
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if pg.surface_idx == i {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(ACT_PG_SURFACE_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Badge::new("Interactive Props Playground")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                        text(
                            arena,
                            "Live theme, radius, accent & state overrides",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
                div()
                    .row()
                    .gap(6.0)
                    .children([
                        Button::new("Reset")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .on_click(ACT_PG_RESET)
                            .build(arena, t),
                        Button::new(if pg.copied { "Copied!" } else { "Copy Snippet" })
                            .leading_icon(if pg.copied { IconKind::Check } else { IconKind::Copy })
                            .variant(if pg.copied {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            })
                            .size(ButtonSize::Xs)
                            .on_click(ACT_PG_COPY)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let controls_panel = div()
            .col()
            .w_full()
            .gap(8.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                header,
                Separator::horizontal().build(arena, t),
                make_row(arena, "Size", size_btns),
                make_row(arena, "State", state_btns),
                make_row(arena, "Radius", radius_btns),
                make_row(arena, "Accent", accent_btns),
                make_row(arena, "Surface", surface_btns),
            ])
            .build(arena);

        let preview_node = build_preview(arena, &pg_theme, id, &self.preview);
        let stage_bg = match pg.surface_idx {
            1 => pg_theme.colors.elevated,
            2 => pg_theme.colors.surface,
            _ => pg_theme.colors.canvas,
        };
        let stage_border = if pg.surface_idx == 2 {
            pg_theme.colors.accent
        } else {
            pg_theme.colors.border
        };

        let live_stage = div()
            .col()
            .w_full()
            .min_h(260.0)
            .items_center()
            .justify_center()
            .p(t.space.xl)
            .bg(stage_bg)
            .border(if pg.surface_idx == 2 { 1.5 } else { 1.0 }, stage_border)
            .rounded(pg_theme.radius.lg)
            .child(preview_node)
            .build(arena);

        let snippet = self.playground_rust_snippet(id);
        let code_hdr = text_semibold(
            arena,
            "Auto-Generated Rust Builder Snippet",
            c.text,
            t.type_scale.small,
        );
        let code_block = self.render_code_block(arena, "playground_live.rs", &snippet, true);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([controls_panel, live_stage, code_hdr, code_block])
            .build(arena)
    }
}
