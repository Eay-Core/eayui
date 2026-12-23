//! Modern app action & filter primitives inspired by `rust-ui/ui`:
//! [`ButtonGroup`], [`Chips`], [`Status`], [`Toolbar`], [`MultiSelect`], and [`Dropzone`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, Align, EayTheme, NodeId, UiArena, div, text_medium,
    text_no_wrap,
};

pub use crate::button_group::ButtonGroup;
use crate::{BORDER_W, Icon, IconKind};

// ---------------------------------------------------------------------------
// Chips
// ---------------------------------------------------------------------------

/// A single selectable/removable chip tag inside [`Chips`].
#[derive(Debug, Clone)]
pub struct ChipItem<'a> {
    /// Chip label (e.g. `"Rust"`, `"wgpu"`).
    pub label: Cow<'a, str>,
    /// Whether this chip is currently active/selected.
    pub active: bool,
    /// Optional click action ID.
    pub on_click: Option<ActionId>,
    /// Optional trailing remove (`X`) action ID.
    pub on_remove: Option<ActionId>,
}

impl<'a> ChipItem<'a> {
    /// Creates a new [`ChipItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, active: bool) -> Self {
        Self {
            label: label.into(),
            active,
            on_click: None,
            on_remove: None,
        }
    }

    /// Attaches a click action ID.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Attaches a trailing remove (`X`) action ID.
    #[must_use]
    pub fn on_remove(mut self, action: impl Into<Action>) -> Self {
        self.on_remove = Some(action.into().id());
        self
    }
}

/// Horizontal row of selectable/removable filter [`ChipItem`] pills.
#[derive(Debug, Clone)]
pub struct Chips<'a> {
    items: Vec<ChipItem<'a>>,
    align_self: Option<Align>,
}

impl<'a> Chips<'a> {
    /// Creates a new [`Chips`] row from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = ChipItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            align_self: None,
        }
    }

    /// Overrides cross-axis self-alignment (chips default to content width in columns).
    #[must_use]
    pub const fn align_self(mut self, align: Align) -> Self {
        self.align_self = Some(align);
        self
    }
    /// When `true`, stretches the chips row across its parent's cross axis (`Align::Stretch`).
    #[must_use]
    pub const fn stretch(mut self, stretch: bool) -> Self {
        self.align_self = if stretch { Some(Align::Stretch) } else { None };
        self
    }

    /// Emits the chips row into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        crate::auto::chips(arena, &mut self.items);
        let c = &theme.colors;
        let nodes: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|item| {
                let bg = if item.active {
                    c.accent.with_alpha(0.16)
                } else {
                    c.elevated
                };
                let border = if item.active { c.accent } else { c.border };
                let fg = if item.active {
                    c.text
                } else {
                    c.text_secondary
                };
                let chip_label = item.label.into_owned();
                let lbl = text_medium(arena, &chip_label, fg, theme.type_scale.caption);
                let mut parts = vec![text_no_wrap(arena, lbl)];
                if let Some(rm) = item.on_remove {
                    let x = Icon::new(IconKind::Close)
                        .size(10.0)
                        .color(fg)
                        .build(arena, theme);
                    parts.push(
                        div()
                            .row()
                            .p(2.0)
                            .rounded(theme.radius.full)
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(rm))
                            .accessible(Accessible::new(
                                AccessRole::Button,
                                format!("Remove {chip_label}"),
                            ))
                            .child(x)
                            .build(arena),
                    );
                }
                let mut pill = div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(5.0)
                    .px(theme.space.sm)
                    .py(4.0)
                    .bg(bg)
                    .hover_bg(c.hover)
                    .border(BORDER_W, border)
                    .rounded(theme.radius.full)
                    .accessible(
                        Accessible::new(AccessRole::Button, chip_label).selected(item.active),
                    )
                    .children(parts);
                if let Some(act) = item.on_click {
                    pill = pill.on_click(Action::from_id(act));
                }
                pill.build(arena)
            })
            .collect();

        let mut root = div()
            .row()
            .wrap()
            .no_implicit_stretch()
            .items_center()
            .gap(theme.space.xs)
            .accessible(Accessible::new(AccessRole::Group, "Chips"))
            .children(nodes);
        if let Some(align) = self.align_self {
            root = root.align_self(align);
        }
        root.build(arena)
    }
}

// Status
/// Operational health state for [`Status`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusKind {
    /// Healthy / online (`success`, steady).
    #[default]
    Online,
    /// In-progress / building (`warning`, animated pulse).
    Building,
    /// Degraded / error (`danger`).
    Degraded,
    /// Offline / idle (`text_muted`).
    Offline,
}

/// Live operational status pill with optional animated pulsing indicator dot.
#[derive(Debug, Clone)]
pub struct Status<'a> {
    label: Cow<'a, str>,
    kind: StatusKind,
    pulse: bool,
    align_self: Option<Align>,
}

impl<'a> Status<'a> {
    /// Creates a new [`Status`] indicator pill.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, kind: StatusKind) -> Self {
        Self {
            label: label.into(),
            kind,
            pulse: kind == StatusKind::Building,
            align_self: None,
        }
    }

    /// Turns the pulsing dot on or off (default: on for [`StatusKind::Building`] only).
    ///
    /// A pulsing dot redraws the window all the time. It stays still under
    /// [`UiArena::reduced_motion`].
    #[must_use]
    pub fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    /// Overrides cross-axis self-alignment (status pills default to content width in columns).
    #[must_use]
    pub const fn align_self(mut self, align: Align) -> Self {
        self.align_self = Some(align);
        self
    }
    /// When `true`, stretches the status pill across its parent's cross axis (`Align::Stretch`).
    #[must_use]
    pub const fn stretch(mut self, stretch: bool) -> Self {
        self.align_self = if stretch { Some(Align::Stretch) } else { None };
        self
    }

    /// Emits the status pill into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let dot_col = match self.kind {
            StatusKind::Online => c.success,
            StatusKind::Building => c.warning,
            StatusKind::Degraded => c.danger,
            StatusKind::Offline => c.text_muted,
        };
        let alpha = if self.pulse && !arena.reduced_motion {
            arena.wants_continuous_frame = true;
            0.45 + 0.55 * ((arena.elapsed_secs * 3.2).sin() * 0.5 + 0.5)
        } else {
            1.0
        };
        let dot = div().w(8.0).h(8.0).bg(dot_col.with_alpha(alpha));
        let dot = dot.rounded(theme.radius.full).build(arena);
        let raw_lbl = text_medium(arena, self.label.as_ref(), c.text, theme.type_scale.caption);
        let lbl = text_no_wrap(arena, raw_lbl);
        let mut root = div()
            .row()
            .no_implicit_stretch()
            .items_center()
            .shrink_0()
            .gap(6.0)
            .px(theme.space.sm)
            .py(4.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.full)
            .accessible(Accessible::new(AccessRole::Status, self.label).live(true))
            .children([dot, lbl]);
        if let Some(align) = self.align_self {
            root = root.align_self(align);
        }
        root.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Toolbar
// ---------------------------------------------------------------------------

/// Horizontal action toolbar container with subtle elevation and uniform spacing.
#[derive(Debug, Clone)]
pub struct Toolbar {
    items: Vec<NodeId>,
}

impl Toolbar {
    /// Creates a new [`Toolbar`] containing `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }

    /// Emits the toolbar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        div()
            .row()
            .wrap()
            .items_center()
            .gap(theme.space.xs)
            .px(theme.space.sm)
            .py(theme.space.xs)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .accessible(Accessible::new(AccessRole::Toolbar, "Toolbar"))
            .children(self.items)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// MultiSelect
// ---------------------------------------------------------------------------

#[path = "action_multi_select.rs"]
mod multi_select;
pub use multi_select::{MultiSelect, MultiSelectOption};

// ---------------------------------------------------------------------------
// Dropzone
// ---------------------------------------------------------------------------

/// File upload drop target card with icon emblem, hint text, and browse CTA button.
#[path = "action_dropzone.rs"]
mod dropzone;
pub use dropzone::{Dropzone, DropzoneFile, DropzoneLimits};

#[cfg(test)]
#[path = "action_primitives_tests.rs"]
mod tests;
