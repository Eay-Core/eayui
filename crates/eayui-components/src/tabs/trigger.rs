//! Interactive [`TabsTrigger`] and [`TabsList`] primitives with GPU spring indicators.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, UiArena, div, text,
    text_medium, text_no_wrap,
};

use crate::{BORDER_W, ControlSize, Icon, IconKind};

use super::{TabsDirection, TabsOrientation, TabsStyle, TabsVariant, resolve_tabs_style};

/// Individual interactive trigger inside a [`TabsList`].
#[derive(Debug, Clone)]
pub struct TabsTrigger<'a> {
    label: Cow<'a, str>,
    active: bool,
    disabled: bool,
    icon: Option<IconKind>,
    variant: TabsVariant,
    orientation: TabsOrientation,
    direction: TabsDirection,
    size: ControlSize,
    on_click: ActionId,
    anim_id: Option<u64>,
    animated: bool,
    style: TabsStyle,
}

impl<'a> TabsTrigger<'a> {
    /// Creates a new [`TabsTrigger`] with `label`, `active` state, and click `on_click`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, active: bool, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            active,
            disabled: false,
            icon: None,
            variant: TabsVariant::Default,
            orientation: TabsOrientation::Horizontal,
            direction: TabsDirection::Ltr,
            size: ControlSize::Sm,
            on_click: on_click.into().id(),
            anim_id: None,
            animated: true,
            style: TabsStyle::default(),
        }
    }

    /// Attaches a GPU [`IconKind`] glyph to the trigger (mirrored in RTL).
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disables pointer activation and dims the trigger.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Selects the visual variant (`Default` pill vs `Line` underline).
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

    /// Sets the control size tier.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Enables smooth GPU spring indicator fade keyed by `anim_id`.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Enables or disables automatic GPU spring indicator transitions (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TabsStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the trigger node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_tabs_style(theme, self.size, self.style);
        let c = &theme.colors;
        let spring = if self.animated {
            let key = self.anim_id.unwrap_or(self.on_click);
            arena
                .animate_spring(
                    0x5441_4254_0000_0000 ^ key,
                    if self.active { 1.0 } else { 0.0 },
                )
                .clamp(0.0, 1.0)
        } else if self.active {
            1.0
        } else {
            0.0
        };

        let fg = if self.disabled {
            c.text_muted.with_alpha(0.45)
        } else if self.active {
            s.active_fg
        } else {
            s.inactive_fg
        };

        let raw_lbl = if self.active {
            text_medium(arena, self.label.as_ref(), fg, s.font_size)
        } else {
            text(arena, self.label.as_ref(), fg, s.font_size)
        };
        let lbl = text_no_wrap(arena, raw_lbl);

        let mut inner = Vec::with_capacity(2);
        if let Some(kind) = self.icon {
            inner.push(Icon::new(kind).size(14.0).color(fg).build(arena, theme));
        }
        inner.push(lbl);
        if self.direction == TabsDirection::Rtl {
            inner.reverse();
        }

        let mut content_row = div()
            .row()
            .items_center()
            .gap(6.0)
            .shrink_0()
            .children(inner);
        if self.orientation == TabsOrientation::Vertical {
            content_row = content_row.w_full();
            if self.direction == TabsDirection::Rtl {
                content_row = content_row.justify_end();
            }
        }
        let content_node = content_row.build(arena);

        let min_h = match self.size {
            ControlSize::Sm => 26.0,
            ControlSize::Md => 30.0,
            ControlSize::Lg => 36.0,
        };
        let list_pad = 3.0_f32;
        let inner_radius = (theme.radius.md - list_pad).max(2.0);

        let mut trigger = match self.variant {
            TabsVariant::Default => {
                let bg = if spring > 0.02 {
                    s.active_bg.with_alpha(spring)
                } else {
                    s.active_bg.with_alpha(0.0)
                };
                let mut b = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .min_h(min_h)
                    .px(s.pad_x)
                    .py(s.pad_y)
                    .bg(bg)
                    .rounded(inner_radius)
                    .child(content_node);
                if self.active {
                    b = b.border(BORDER_W, c.border.with_alpha(0.7 * spring));
                }
                b
            }
            TabsVariant::Line => {
                let ind_color = c.text.with_alpha(spring);
                if self.orientation == TabsOrientation::Vertical {
                    let rail = div()
                        .w(2.0)
                        .h((18.0 * spring).max(0.5))
                        .shrink_0()
                        .rounded(theme.radius.full)
                        .bg(ind_color)
                        .build(arena);
                    let row_parts = if self.direction == TabsDirection::Rtl {
                        [content_node, rail]
                    } else {
                        [rail, content_node]
                    };
                    div()
                        .row()
                        .items_center()
                        .min_h(min_h)
                        .gap(theme.space.xs)
                        .px(s.pad_x)
                        .py(s.pad_y)
                        .rounded(inner_radius)
                        .children(row_parts)
                } else {
                    let content_wrap = div()
                        .row()
                        .items_center()
                        .justify_center()
                        .min_h(min_h)
                        .px(s.pad_x)
                        .py(s.pad_y)
                        .child(content_node)
                        .build(arena);
                    let bar = div()
                        .w_full()
                        .h(2.0)
                        .rounded(theme.radius.full)
                        .bg(ind_color)
                        .translate(0.0, (1.0 - spring) * 2.5)
                        .build(arena);
                    div().col().items_center().children([content_wrap, bar])
                }
            }
        };

        if self.orientation == TabsOrientation::Vertical {
            trigger = trigger.w_full();
        } else {
            trigger = trigger.shrink_0();
        }

        if self.disabled {
            trigger = trigger.opacity(0.5);
        } else {
            trigger = trigger
                .hover_bg(c.hover.with_alpha(0.55))
                .on_click(Action::from_id(self.on_click));
        }

        trigger
            .accessible(
                Accessible::new(AccessRole::Tab, self.label.as_ref())
                    .selected(self.active)
                    .disabled(self.disabled),
            )
            .build(arena)
    }
}

/// Container strip wrapping [`TabsTrigger`] nodes in either pill (`Default`) or `Line` style.
#[derive(Debug, Clone)]
pub struct TabsList {
    triggers: Vec<NodeId>,
    variant: TabsVariant,
    orientation: TabsOrientation,
    direction: TabsDirection,
    w_full: bool,
    style: TabsStyle,
}

impl TabsList {
    /// Creates a new [`TabsList`] from pre-built [`TabsTrigger`] nodes.
    #[must_use]
    pub fn new(triggers: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            triggers: triggers.into_iter().collect(),
            variant: TabsVariant::Default,
            orientation: TabsOrientation::Horizontal,
            direction: TabsDirection::Ltr,
            w_full: false,
            style: TabsStyle::default(),
        }
    }

    /// Selects the visual variant (`Default` pill surface vs `Line` border rail).
    #[must_use]
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets axis orientation (`Horizontal` row vs `Vertical` column).
    #[must_use]
    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: TabsDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Stretches the strip across `100%` of its container width.
    #[must_use]
    pub fn w_full(mut self, w_full: bool) -> Self {
        self.w_full = w_full;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TabsStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the tab list into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_tabs_style(theme, ControlSize::Md, self.style);
        let mut items = self.triggers;
        if self.orientation == TabsOrientation::Horizontal && self.direction == TabsDirection::Rtl {
            items.reverse();
        }

        let mut list = match self.orientation {
            TabsOrientation::Horizontal => div()
                .row()
                .wrap()
                .items_center()
                .gap(theme.space.xs)
                .focus_nav(FocusNav::Horizontal)
                .focus_nav_activate(true),
            TabsOrientation::Vertical => div()
                .col()
                .gap(theme.space.xs)
                .w(168.0)
                .shrink_0()
                .focus_nav(FocusNav::Vertical)
                .focus_nav_activate(true),
        };

        if self.w_full {
            list = list.w_full();
        }

        match self.variant {
            TabsVariant::Default => {
                list = list
                    .p(3.0)
                    .bg(s.strip_bg)
                    .border(BORDER_W, s.strip_border)
                    .rounded(theme.radius.md);
            }
            TabsVariant::Line => {
                if self.orientation == TabsOrientation::Vertical {
                    list = list.p(theme.space.xs);
                } else {
                    let row = list.children(items).build(arena);
                    let rule = div()
                        .w_full()
                        .h(BORDER_W)
                        .bg(theme.colors.border)
                        .build(arena);
                    let mut wrap = div()
                        .col()
                        .accessible(Accessible::new(AccessRole::TabList, "Tabs"))
                        .children([row, rule]);
                    if self.w_full {
                        wrap = wrap.w_full();
                    }
                    return wrap.build(arena);
                }
            }
        }

        list.accessible(Accessible::new(AccessRole::TabList, "Tabs"))
            .children(items)
            .build(arena)
    }
}
