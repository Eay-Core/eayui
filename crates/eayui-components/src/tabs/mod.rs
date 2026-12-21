//! Smooth 120 FPS GPU-animated [`Tabs`] suite matching shadcn Base-Nova:
//! [`Tabs`], [`TabsRoot`], [`TabsList`], [`TabsTrigger`], [`TabsContent`],
//! [`TabsVariant`], [`TabsOrientation`], and [`TabsDirection`].

mod trigger;

pub use trigger::{TabsList, TabsTrigger};

use std::borrow::Cow;

use eayui_core::{AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div};

use crate::ControlSize;

/// Visual style of a [`TabsList`] / [`Tabs`] strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsVariant {
    /// Pill-in-surface segmented control (default).
    #[default]
    Default,
    /// Clean hairline underline (or vertical rail) active indicator with transparent strip.
    Line,
}

/// Axis orientation of [`TabsRoot`], [`TabsList`], and [`Tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsOrientation {
    /// Tab strip on top, panel below (default).
    #[default]
    Horizontal,
    /// Vertical tab rail alongside the active panel.
    Vertical,
}

/// Reading direction for [`TabsRoot`], [`TabsList`], [`TabsTrigger`], and [`Tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsDirection {
    /// Left-to-right order (default).
    #[default]
    Ltr,
    /// Right-to-left mirrored tab strip, icon placement, and vertical rail order.
    Rtl,
}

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

/// Active tab panel container with optional smooth 120 FPS GPU entrance transition.
#[derive(Debug, Clone, Copy)]
pub struct TabsContent {
    child: NodeId,
    anim: Option<(u64, usize)>,
    orientation: TabsOrientation,
    direction: TabsDirection,
}

impl TabsContent {
    /// Creates a new [`TabsContent`] wrapping `child`.
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self {
            child,
            anim: None,
            orientation: TabsOrientation::Horizontal,
            direction: TabsDirection::Ltr,
        }
    }

    /// Enables smooth 120 FPS GPU fade & subtle slide keyed by `(anim_id, active_index)`.
    #[must_use]
    pub const fn anim_id(mut self, anim_id: u64, active_index: usize) -> Self {
        self.anim = Some((anim_id, active_index));
        self
    }

    /// Sets axis orientation so entrance motion follows the tab axis.
    #[must_use]
    pub const fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: TabsDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the tab content wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut wrap = div()
            .col()
            .w_full()
            .min_w(0.0)
            .grow(1.0)
            .accessible(Accessible::new(AccessRole::TabPanel, "Tab panel"))
            .child(self.child);
        if let Some((id, active_idx)) = self.anim {
            let key = 0x5441_4243_0000_0000 ^ (id.wrapping_mul(31)) ^ (active_idx as u64 + 1);
            let t = arena.animate_stagger(key, 0.0, 0.22);
            let rem = (1.0 - t).max(0.0);
            let (dx, dy) = match (self.orientation, self.direction) {
                (TabsOrientation::Horizontal, _) => (0.0, 6.0 * rem),
                (TabsOrientation::Vertical, TabsDirection::Ltr) => (8.0 * rem, 0.0),
                (TabsOrientation::Vertical, TabsDirection::Rtl) => (-8.0 * rem, 0.0),
            };
            wrap = wrap.opacity(t).translate(dx, dy);
        }
        wrap.build(arena)
    }
}

/// Top-level composable container pairing a [`TabsList`] with its [`TabsContent`].
#[derive(Debug, Clone, Copy)]
pub struct TabsRoot {
    list: NodeId,
    content: NodeId,
    orientation: TabsOrientation,
    direction: TabsDirection,
    gap: Option<f32>,
}

impl TabsRoot {
    /// Creates a new [`TabsRoot`] combining `list` and `content`.
    #[must_use]
    pub const fn new(list: NodeId, content: NodeId) -> Self {
        Self {
            list,
            content,
            orientation: TabsOrientation::Horizontal,
            direction: TabsDirection::Ltr,
            gap: None,
        }
    }

    /// Sets axis orientation (`Horizontal` stacks list above content; `Vertical` places them side-by-side).
    #[must_use]
    pub const fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: TabsDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Overrides the spacing between the list and the content panel.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Emits the root container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let gap = self.gap.unwrap_or(theme.space.md);
        match self.orientation {
            TabsOrientation::Horizontal => {
                let mut col = div()
                    .col()
                    .w_full()
                    .gap(gap)
                    .children([self.list, self.content]);
                if self.direction == TabsDirection::Rtl {
                    col = col.items_end();
                }
                col.build(arena)
            }
            TabsOrientation::Vertical => {
                let pair = if self.direction == TabsDirection::Rtl {
                    [self.content, self.list]
                } else {
                    [self.list, self.content]
                };
                div()
                    .row()
                    .w_full()
                    .items_start()
                    .gap(gap)
                    .children(pair)
                    .build(arena)
            }
        }
    }
}

/// A segmented tab strip pairing each label with the [`ActionId`] it fires.
#[derive(Debug, Clone)]
pub struct Tabs<'a> {
    items: Vec<(Cow<'a, str>, ActionId)>,
    active_index: usize,
    size: ControlSize,
    variant: TabsVariant,
    orientation: TabsOrientation,
    direction: TabsDirection,
    anim_id: Option<u64>,
    style: TabsStyle,
}

impl<'a> Tabs<'a> {
    /// Creates a new [`Tabs`] strip with `items` (a label and what selecting
    /// it dispatches: a message or a plain action id) and an `active_index`.
    #[must_use]
    pub fn new<I, S, A>(items: I, active_index: usize) -> Self
    where
        I: IntoIterator<Item = (S, A)>,
        S: Into<Cow<'a, str>>,
        A: Into<Action>,
    {
        Self {
            items: items
                .into_iter()
                .map(|(label, action)| (label.into(), action.into().id()))
                .collect(),
            active_index,
            size: ControlSize::Md,
            variant: TabsVariant::Default,
            orientation: TabsOrientation::Horizontal,
            direction: TabsDirection::Ltr,
            anim_id: None,
            style: TabsStyle::default(),
        }
    }

    /// Sets the control size tier.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Selects the visual variant (`Default` or `Line`).
    #[must_use]
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets axis orientation (`Horizontal` or `Vertical`).
    #[must_use]
    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: TabsDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Enables smooth 120 FPS GPU spring indicator animation keyed by `anim_id`.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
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
        let mut triggers = Vec::with_capacity(self.items.len());
        for (idx, (label, action_id)) in self.items.into_iter().enumerate() {
            let mut tr =
                TabsTrigger::new(label, idx == self.active_index, Action::from_id(action_id))
                    .variant(self.variant)
                    .orientation(self.orientation)
                    .direction(self.direction)
                    .size(self.size)
                    .style(self.style);
            if let Some(base) = self.anim_id {
                tr = tr.anim_id(base.wrapping_mul(37) ^ (idx as u64 + 1));
            }
            triggers.push(tr.build(arena, theme));
        }

        TabsList::new(triggers)
            .variant(self.variant)
            .orientation(self.orientation)
            .direction(self.direction)
            .style(self.style)
            .build(arena, theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IconKind;

    #[test]
    fn tabs_should_resolve_size_tiers_and_active_colors() {
        let t = EayTheme::light();
        let s = resolve_tabs_style(&t, ControlSize::Sm, TabsStyle::default());
        assert_eq!(s.font_size, t.type_scale.small);
        assert_eq!(s.active_bg, t.colors.elevated);
        assert_eq!(s.inactive_fg, t.colors.text_muted);
    }

    #[test]
    fn composable_tabs_variants_vertical_disabled_and_animation_should_build_cleanly() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();

        let tr0 = TabsTrigger::new("Overview", true, Action::from_id(10))
            .icon(IconKind::Grid)
            .variant(TabsVariant::Line)
            .orientation(TabsOrientation::Vertical)
            .anim_id(901)
            .build(&mut arena, &t);
        let tr1 = TabsTrigger::new("Billing", false, Action::from_id(11))
            .disabled(true)
            .variant(TabsVariant::Line)
            .orientation(TabsOrientation::Vertical)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[tr0].on_click, Some(10));
        assert_eq!(arena.nodes[tr1].on_click, None);

        let list = TabsList::new([tr0, tr1])
            .variant(TabsVariant::Line)
            .orientation(TabsOrientation::Vertical)
            .build(&mut arena, &t);
        let body = div().h(40.0).build(&mut arena);
        let content = TabsContent::new(body)
            .orientation(TabsOrientation::Vertical)
            .anim_id(901, 0)
            .build(&mut arena);
        let root = TabsRoot::new(list, content)
            .orientation(TabsOrientation::Vertical)
            .direction(TabsDirection::Rtl)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[root].children, vec![content, list]);
        assert!(arena.wants_continuous_frame);
    }
}
