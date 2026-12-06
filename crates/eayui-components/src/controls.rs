//! Interactive controls: [`Switch`] and [`Tabs`] (alongside [`crate::Button`]
//! and [`crate::TextInput`]).

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{
    BORDER_W, ControlSize, ControlState, FOCUS_RING_W, SWITCH_INSET, SWITCH_KNOB, SWITCH_ON_OFFSET,
    SWITCH_TRACK_H, SWITCH_TRACK_W,
};

// ---------------------------------------------------------------------------
// Switch
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Switch`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SwitchStyle {
    /// Override track background colour.
    pub track_bg: Option<Rgba>,
    /// Override knob colour.
    pub knob_bg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring width in logical pixels.
    pub border_width: Option<f32>,
    /// Override label colour.
    pub fg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Resolved visual properties for [`Switch`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSwitchStyle {
    /// Track background colour.
    pub track_bg: Rgba,
    /// Knob colour.
    pub knob_bg: Rgba,
    /// Border or focus ring colour.
    pub border: Rgba,
    /// Border or focus ring width in logical pixels.
    pub border_width: f32,
    /// Label text colour.
    pub fg: Rgba,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Resolves a [`Switch`]'s visual properties from `theme`, `enabled`, `size`,
/// `state`, and `overrides`.
#[must_use]
pub fn resolve_switch_style(
    theme: &EayTheme,
    enabled: bool,
    size: ControlSize,
    state: ControlState,
    overrides: SwitchStyle,
) -> ResolvedSwitchStyle {
    let c = &theme.colors;
    let (default_track, default_knob, default_fg) = if state.disabled {
        (c.surface, c.text_muted, c.text_muted)
    } else if enabled {
        (c.accent, c.on_accent, c.text)
    } else {
        (c.elevated, c.text_muted, c.text)
    };

    let (default_border, default_border_w) = if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.border, BORDER_W)
    };

    let default_font = match size {
        ControlSize::Sm => theme.type_scale.small,
        ControlSize::Md => theme.type_scale.body,
        ControlSize::Lg => theme.type_scale.label,
    };

    ResolvedSwitchStyle {
        track_bg: overrides.track_bg.unwrap_or(default_track),
        knob_bg: overrides.knob_bg.unwrap_or(default_knob),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// A labelled on/off switch that dispatches `on_click` when toggled.
#[derive(Debug, Clone)]
pub struct Switch<'a> {
    label: Cow<'a, str>,
    enabled: bool,
    size: ControlSize,
    state: ControlState,
    on_click: Option<ActionId>,
    style: SwitchStyle,
}

impl<'a> Switch<'a> {
    /// Creates a new [`Switch`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, enabled: bool) -> Self {
        Self {
            label: label.into(),
            enabled,
            size: ControlSize::Md,
            state: ControlState::default(),
            on_click: None,
            style: SwitchStyle::default(),
        }
    }

    /// Sets the control size tier.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`] (`focused` / `disabled`).
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Marks the switch as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the switch as disabled (muted and non-interactive).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Attaches the action fired when clicked (ignored when disabled).
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SwitchStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the switch into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_switch_style(theme, self.enabled, self.size, self.state, self.style);
        let target_offset = if self.enabled {
            SWITCH_ON_OFFSET
        } else {
            SWITCH_INSET
        };
        let knob_offset = if let Some(act) = self.on_click {
            arena.animate_value(0x5717_0000_0000_0000 | act, target_offset)
        } else {
            target_offset
        };

        let knob = div()
            .w(SWITCH_KNOB)
            .h(SWITCH_KNOB)
            .bg(s.knob_bg)
            .rounded(theme.radius.full)
            .build(arena);

        let track = div()
            .row()
            .w(SWITCH_TRACK_W)
            .h(SWITCH_TRACK_H)
            .px(knob_offset)
            .py(SWITCH_INSET)
            .bg(s.track_bg)
            .border(s.border_width, s.border)
            .rounded(theme.radius.full)
            .child(knob)
            .build(arena);

        let txt = text(arena, self.label, s.fg, s.font_size);

        let mut root = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .py(theme.space.xs)
            .child(track)
            .child(txt);

        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            root = root.on_click(action);
        }

        root.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Tabs
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TabsStyle {
    /// Override outer strip background colour.
    pub strip_bg: Option<Rgba>,
    /// Override outer strip border colour.
    pub strip_border: Option<Rgba>,
    /// Override active tab background colour.
    pub active_bg: Option<Rgba>,
    /// Override active tab label colour.
    pub active_fg: Option<Rgba>,
    /// Override inactive tab background colour.
    pub inactive_bg: Option<Rgba>,
    /// Override inactive tab label colour.
    pub inactive_fg: Option<Rgba>,
    /// Override tab horizontal padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override tab vertical padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override tab label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Resolved visual properties for [`Tabs`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTabsStyle {
    /// Outer strip background colour.
    pub strip_bg: Rgba,
    /// Outer strip border colour.
    pub strip_border: Rgba,
    /// Active tab background colour.
    pub active_bg: Rgba,
    /// Active tab label colour.
    pub active_fg: Rgba,
    /// Inactive tab background colour.
    pub inactive_bg: Rgba,
    /// Inactive tab label colour.
    pub inactive_fg: Rgba,
    /// Tab horizontal padding in logical pixels.
    pub pad_x: f32,
    /// Tab vertical padding in logical pixels.
    pub pad_y: f32,
    /// Tab label font size in logical pixels.
    pub font_size: f32,
}

/// Resolves a [`Tabs`] strip's visual properties from `theme`, `size`, and `overrides`.
#[must_use]
pub fn resolve_tabs_style(
    theme: &EayTheme,
    size: ControlSize,
    overrides: TabsStyle,
) -> ResolvedTabsStyle {
    let c = &theme.colors;
    let (default_px, default_py, default_font) = match size {
        ControlSize::Sm => (theme.space.sm, theme.space.xs, theme.type_scale.small),
        ControlSize::Md => (theme.space.md, theme.space.sm, theme.type_scale.body),
        ControlSize::Lg => (theme.space.lg, theme.space.md, theme.type_scale.label),
    };

    ResolvedTabsStyle {
        strip_bg: overrides.strip_bg.unwrap_or(c.surface),
        strip_border: overrides.strip_border.unwrap_or(c.border),
        active_bg: overrides.active_bg.unwrap_or(c.elevated),
        active_fg: overrides.active_fg.unwrap_or(c.text),
        inactive_bg: overrides.inactive_bg.unwrap_or(c.surface),
        inactive_fg: overrides.inactive_fg.unwrap_or(c.text_muted),
        pad_x: overrides.pad_x.unwrap_or(default_px),
        pad_y: overrides.pad_y.unwrap_or(default_py),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// A segmented tab strip pairing each label with the [`ActionId`] it fires.
#[derive(Debug, Clone)]
pub struct Tabs<'a> {
    items: Vec<(Cow<'a, str>, ActionId)>,
    active_index: usize,
    size: ControlSize,
    style: TabsStyle,
}

impl<'a> Tabs<'a> {
    /// Creates a new [`Tabs`] strip with `items` and an `active_index`.
    #[must_use]
    pub fn new<I, S>(items: I, active_index: usize) -> Self
    where
        I: IntoIterator<Item = (S, ActionId)>,
        S: Into<Cow<'a, str>>,
    {
        Self {
            items: items
                .into_iter()
                .map(|(label, action)| (label.into(), action))
                .collect(),
            active_index,
            size: ControlSize::Md,
            style: TabsStyle::default(),
        }
    }

    /// Sets the control size tier.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TabsStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the tab strip into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_tabs_style(theme, self.size, self.style);
        let c = &theme.colors;
        let mut tab_nodes = Vec::with_capacity(self.items.len());

        for (idx, (label, action_id)) in self.items.into_iter().enumerate() {
            let (fg, bg) = if idx == self.active_index {
                (s.active_fg, s.active_bg)
            } else {
                (s.inactive_fg, s.inactive_bg)
            };

            let lbl = text(arena, label, fg, s.font_size);
            let tab = div()
                .row()
                .px(s.pad_x)
                .py(s.pad_y)
                .bg(bg)
                .hover_bg(c.hover)
                .rounded(theme.radius.sm)
                .on_click(action_id)
                .child(lbl)
                .build(arena);
            tab_nodes.push(tab);
        }

        div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .p(theme.space.xs)
            .bg(s.strip_bg)
            .border(BORDER_W, s.strip_border)
            .rounded(theme.radius.md)
            .children(tab_nodes)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_focused_should_use_focus_ring_and_disabled_should_drop_click() {
        let t = EayTheme::dark();
        let focused = resolve_switch_style(
            &t,
            true,
            ControlSize::Md,
            ControlState {
                focused: true,
                disabled: false,
            },
            SwitchStyle::default(),
        );
        assert_eq!(focused.border, t.colors.focus_ring);
        assert_eq!(focused.border_width, FOCUS_RING_W);

        let mut arena = UiArena::default();
        let id = Switch::new("Demo", true)
            .disabled(true)
            .on_click(99)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].on_click, None);
    }

    #[test]
    fn tabs_should_resolve_size_tiers_and_active_colors() {
        let t = EayTheme::light();
        let s = resolve_tabs_style(&t, ControlSize::Sm, TabsStyle::default());
        assert_eq!(s.font_size, t.type_scale.small);
        assert_eq!(s.active_bg, t.colors.elevated);
        assert_eq!(s.inactive_fg, t.colors.text_muted);
    }
}
