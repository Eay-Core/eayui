//! A small surface that grows into a panel and back, like the Dynamic Island.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, BorderRadius, EayTheme, NodeId, Rgba, UiArena, div,
    motion::Spring,
};

use crate::BORDER_W;

/// Edge that an [`Island`] keeps its content against while it changes size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IslandAnchor {
    /// Grows down from the top edge of the window, with square top corners.
    #[default]
    Top,
    /// Grows up from the bottom edge of the window, with square bottom corners.
    Bottom,
    /// Floats free of any edge, with four round corners.
    Center,
}

/// Per-instance style overrides for [`Island`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct IslandStyle {
    /// Override surface colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius while closed. The default is a pill.
    pub compact_radius: Option<f32>,
    /// Override corner radius while open.
    pub open_radius: Option<f32>,
    /// Override the radius of the corners at the anchored edge, for a surface that does not
    /// touch the edge of the window.
    pub edge_radius: Option<f32>,
}

/// Fully resolved visual properties for [`Island`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedIslandStyle {
    /// Surface colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius while closed, at most half the height.
    pub compact_radius: f32,
    /// Corner radius while open.
    pub open_radius: f32,
    /// Radius of the corners at the anchored edge.
    pub edge_radius: f32,
}

/// Pure style-resolution function for [`Island`].
#[must_use]
pub fn resolve_island_style(theme: &EayTheme, overrides: IslandStyle) -> ResolvedIslandStyle {
    ResolvedIslandStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border),
        compact_radius: overrides.compact_radius.unwrap_or(theme.radius.full),
        open_radius: overrides.open_radius.unwrap_or(theme.radius.lg),
        edge_radius: overrides.edge_radius.unwrap_or(0.0),
    }
}

/// A surface that grows from a small pill into a panel and back.
///
/// Width, height and corner radius follow one spring, so opening and closing can be interrupted
/// at any moment. The open height follows the content up to [`Self::max_height`] and then
/// scrolls. The open content is always laid out at [`Self::width`], so it does not wrap again
/// while the surface moves.
///
/// The surface takes up its current size in the layout. Put it in an absolute container, or in
/// a window of its own, when it should not push other content away. Both children bring their
/// own padding.
#[derive(Debug, Clone)]
pub struct Island<'a> {
    compact: NodeId,
    expanded: NodeId,
    open: bool,
    width: f32,
    max_height: f32,
    anchor: IslandAnchor,
    spring: Spring,
    label: Cow<'a, str>,
    on_toggle: Option<ActionId>,
    id: u64,
    style: IslandStyle,
}

impl<'a> Island<'a> {
    /// Creates a closed [`Island`] that shows `compact`, and `expanded` when it is open.
    #[must_use]
    pub fn new(compact: NodeId, expanded: NodeId) -> Self {
        Self {
            compact,
            expanded,
            open: false,
            width: 360.0,
            max_height: 420.0,
            anchor: IslandAnchor::default(),
            // Lands with a small overshoot (damping ratio 0.8).
            spring: Spring::new(260.0, 26.0),
            label: Cow::Borrowed("Details"),
            on_toggle: None,
            id: 0,
            style: IslandStyle::default(),
        }
    }

    /// Opens or closes the surface.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the width while open (default `360.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(1.0);
        self
    }

    /// Sets the height after which the open content scrolls (default `420.0`).
    #[must_use]
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height.max(1.0);
        self
    }

    /// Sets the edge the surface belongs to (default [`IslandAnchor::Top`]). Its place in the
    /// window is up to the parent.
    #[must_use]
    pub fn anchor(mut self, anchor: IslandAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Sets the spring that moves the surface.
    #[must_use]
    pub fn spring(mut self, spring: Spring) -> Self {
        self.spring = spring;
        self
    }

    /// Sets the name for screen readers (default "Details").
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Sent when the user clicks the closed surface, presses `Escape` while it is open, or
    /// opens or closes it with the keyboard or a screen reader.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Tells islands apart that are not always all built.
    #[must_use]
    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: IslandStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the surface into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_island_style(theme, self.style);
        let state = arena.auto_state_key(0x4953_4C41 ^ self.id.wrapping_mul(0x9E37_79B9));
        let key = |part: u64| ((0x4953_4C00 | part) << 32) | state;
        let (compact_key, open_key) = (key(0), key(1));

        let compact_size = arena.watched_size(compact_key);
        let open_size = arena.watched_size(open_key);
        let new = compact_size.is_none() && open_size.is_none();
        let measured = if self.open { open_size } else { compact_size }.is_some();
        // A side that was never laid out is laid out invisibly first, so its size is known.
        let to_open = if new || measured {
            self.open
        } else {
            !self.open
        };
        let progress =
            arena.animate_spring_with(key(2), if to_open { 1.0 } else { 0.0 }, self.spring);
        let t = progress.clamp(0.0, 1.0);

        let mut layers = Vec::with_capacity(2);
        // The side being shown is last, so it is on top and takes the clicks.
        for open in [!self.open, self.open] {
            let shown = if open { t } else { 1.0 - t };
            if open != self.open && shown <= 0.005 {
                continue;
            }
            let content = if open {
                let content = div().col().w(self.width).shrink_0().child(self.expanded);
                let content = content.build(arena);
                div()
                    .col()
                    .w(self.width)
                    .max_h(self.max_height)
                    .scroll_y(key(6))
                    .track_bounds(open_key)
                    .child(content)
            } else {
                div().track_bounds(compact_key).child(self.compact)
            };
            let content = content.shrink_0().build(arena);
            let mut layer = div()
                .row()
                .justify_center()
                // One side is gone before the other appears, so they never show through each other.
                .opacity(shown * 2.0 - 1.0)
                .child(content);
            layer = match self.anchor {
                IslandAnchor::Top => layer.items_start(),
                IslandAnchor::Bottom => layer.items_end(),
                IslandAnchor::Center => layer.items_center(),
            };
            if !new {
                layer = layer.absolute().inset_all(0.0);
            }
            if open == self.open {
                // Keeps clicks away from the side that is fading out.
                layer = match self.on_toggle {
                    Some(toggle) if !open && t > 0.0 => layer.on_click(Action::from_id(toggle)),
                    _ if open || self.on_toggle.is_none() => layer.blocks_pointer(),
                    _ => layer,
                };
            }
            layers.push(layer.build(arena));
        }

        let mut smooth = |part, value| arena.animate_spring_with(key(part), value, self.spring);
        let compact = compact_size.map(|(w, h)| (smooth(3, w), smooth(4, h)));
        let opened = open_size.map(|(w, h)| (w, smooth(5, h)));
        let mut surface = div();
        // On the first frame the surface takes the size of its content.
        let radius = if let Some(from) = compact.or(opened)
            && let Some(to) = opened.or(compact)
        {
            let mix = |a: f32, b: f32| (a + (b - a) * progress).max(0.0);
            let height = mix(from.1, to.1);
            surface = surface.w(mix(from.0, to.0)).h(height);
            mix(s.compact_radius.min(from.1 / 2.0), s.open_radius).min(height / 2.0)
        } else if self.open {
            s.open_radius
        } else {
            s.compact_radius
        };
        let (top, bottom) = match self.anchor {
            IslandAnchor::Top => (s.edge_radius.min(radius), radius),
            IslandAnchor::Bottom => (radius, s.edge_radius.min(radius)),
            IslandAnchor::Center => (radius, radius),
        };
        surface = surface
            .shrink_0()
            .clip()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded_corners(BorderRadius::only(top, top, bottom, bottom))
            .children(layers);
        let mut role = AccessRole::Group;
        if let Some(toggle) = self.on_toggle {
            // Stays focusable while open, so the keyboard focus is not lost.
            surface = surface.on_click(Action::from_id(toggle));
            if !self.open {
                role = AccessRole::Button;
            } else if arena.modal_dismiss_action.is_none() {
                // An open menu inside the content closes first.
                arena.set_modal_dismiss(Action::from_id(toggle));
            }
        }
        surface
            .accessible(Accessible::new(role, self.label).expanded(self.open))
            .build(arena)
    }
}

#[cfg(test)]
#[path = "island_tests.rs"]
mod tests;
