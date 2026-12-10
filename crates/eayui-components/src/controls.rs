//! Interactive controls: [`Switch`] and [`Tabs`] (alongside [`crate::Button`]
//! and [`crate::TextInput`]).

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_no_wrap};

use crate::{BORDER_W, ControlSize};

pub use crate::switch::{
    ResolvedSwitchStyle, Switch, SwitchDirection, SwitchStyle, resolve_switch_style,
    resolve_switch_style_ex,
};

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

            let raw_lbl = text(arena, label, fg, s.font_size);
            let lbl = text_no_wrap(arena, raw_lbl);
            let tab = div()
                .row()
                .shrink_0()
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
            .wrap()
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
    fn tabs_should_resolve_size_tiers_and_active_colors() {
        let t = EayTheme::light();
        let s = resolve_tabs_style(&t, ControlSize::Sm, TabsStyle::default());
        assert_eq!(s.font_size, t.type_scale.small);
        assert_eq!(s.active_bg, t.colors.elevated);
        assert_eq!(s.inactive_fg, t.colors.text_muted);
    }
}
