//! Smooth GPU spring-animated [`NavigationMenu`] and shadcn Base-Nova sub-parts:
//! [`NavigationMenuList`], [`NavigationMenuItem`], [`NavigationMenuTrigger`],
//! [`NavigationMenuContent`], [`NavigationMenuLink`], [`NavMenuItem`], and
//! [`navigation_menu_trigger_style`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, UiArena, div, text,
    text_medium, text_no_wrap,
};

use crate::{BORDER_W, Icon, IconKind, POPOVER_Z_INDEX};

/// Reading direction for [`NavigationMenu`] mirroring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavigationMenuDirection {
    /// Standard left-to-right navigation flow.
    #[default]
    Ltr,
    /// Mirrored right-to-left navigation flow.
    Rtl,
}

/// How a [`NavigationMenu`] dropdown opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavMenuOpen {
    /// Triggers dispatch their `on_click`; the app decides which panel is open.
    #[default]
    Click,
    /// Hovering a trigger opens it; resolve the open index with
    /// [`NavigationMenu::hovered`] before building the panel.
    Hover,
}

const fn trigger_track_key(anim_id: u64, i: usize) -> u64 {
    0x4E41_5654_0000_0000 ^ (anim_id << 8) ^ i as u64
}

const fn region_track_key(anim_id: u64) -> u64 {
    0x4E41_5652_0000_0000 ^ (anim_id << 8)
}

/// Per-instance style overrides for [`NavigationMenu`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NavigationMenuStyle {
    /// Override dropdown viewport background colour.
    pub panel_bg: Option<Rgba>,
    /// Override dropdown viewport border colour.
    pub panel_border: Option<Rgba>,
    /// Override dropdown viewport width in logical pixels.
    pub panel_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// An entry in a [`NavigationMenu`] (supports trigger with chevron or direct link).
#[derive(Debug, Clone)]
pub struct NavMenuItem<'a> {
    /// Navigation link or dropdown trigger label.
    pub label: Cow<'a, str>,
    /// Optional leading icon inside the trigger pill.
    pub icon: Option<IconKind>,
    /// Whether this entry opens a dropdown panel (renders an animated chevron).
    pub has_content: bool,
    /// Action dispatched on click.
    pub on_click: ActionId,
}

impl<'a> NavMenuItem<'a> {
    /// Creates a new [`NavMenuItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            has_content: false,
            on_click: on_click.into().id(),
        }
    }

    /// Marks this item as a dropdown trigger showing a chevron indicator.
    #[must_use]
    pub fn dropdown(mut self, has_content: bool) -> Self {
        self.has_content = has_content;
        self
    }

    /// Attaches an optional leading GPU [`IconKind`].
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Styled trigger button for an item inside [`NavigationMenuList`].
#[derive(Debug, Clone)]
pub struct NavigationMenuTrigger<'a> {
    label: Cow<'a, str>,
    active: bool,
    has_chevron: bool,
    icon: Option<IconKind>,
    rtl: bool,
    on_click: ActionId,
}

impl<'a> NavigationMenuTrigger<'a> {
    /// Creates a new [`NavigationMenuTrigger`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, active: bool, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            active,
            has_chevron: true,
            icon: None,
            rtl: false,
            on_click: on_click.into().id(),
        }
    }

    /// Toggles the trailing open/closed chevron indicator (default `true`).
    #[must_use]
    pub fn chevron(mut self, show: bool) -> Self {
        self.has_chevron = show;
        self
    }

    /// Attaches a leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Mirrors internal layout for RTL.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Emits the trigger pill into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fg = if self.active {
            c.text
        } else {
            c.text_secondary
        };
        let raw_lbl = if self.active {
            text_medium(arena, self.label.as_ref(), fg, theme.type_scale.small)
        } else {
            text(arena, self.label.as_ref(), fg, theme.type_scale.small)
        };
        let lbl = text_no_wrap(arena, raw_lbl);

        let mut parts = Vec::with_capacity(3);
        if let Some(ic) = self.icon {
            parts.push(Icon::new(ic).size(13.0).color(fg).build(arena, theme));
        }
        parts.push(lbl);
        if self.has_chevron {
            let chev = if self.active {
                IconKind::ChevronUp
            } else {
                IconKind::ChevronDown
            };
            parts.push(
                Icon::new(chev)
                    .size(12.0)
                    .color(if self.active { c.text } else { c.text_muted })
                    .build(arena, theme),
            );
        }
        if self.rtl {
            parts.reverse();
        }

        let acc = if self.has_chevron {
            Accessible::new(AccessRole::Button, self.label).expanded(self.active)
        } else {
            Accessible::new(AccessRole::Link, self.label).current(self.active)
        };
        let mut pill = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(5.0)
            .px(12.0)
            .py(7.0)
            .hover_bg(c.elevated)
            .rounded(theme.radius.md)
            .on_click(Action::from_id(self.on_click))
            .accessible(acc)
            .children(parts);
        if self.active {
            pill = pill.bg(c.elevated);
        }
        pill.build(arena)
    }
}

/// Helper matching shadcn's `navigationMenuTriggerStyle()` for direct link items
/// placed directly inside [`NavigationMenuList`] without a dropdown chevron.
pub fn navigation_menu_trigger_style<'a>(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: impl Into<Cow<'a, str>>,
    active: bool,
    on_click: impl Into<Action>,
) -> NodeId {
    let on_click = on_click.into().id();
    NavigationMenuTrigger::new(label, active, Action::from_id(on_click))
        .chevron(false)
        .build(arena, theme)
}

/// Interactive link item designed for use inside [`NavigationMenuContent`] panels
/// (rich title + optional description + optional leading icon).
#[derive(Debug, Clone)]
pub struct NavigationMenuLink<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    icon: Option<IconKind>,
    active: bool,
    rtl: bool,
    on_click: ActionId,
}

impl<'a> NavigationMenuLink<'a> {
    /// Creates a [`NavigationMenuLink`] with `title` and click `on_click`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            active: false,
            rtl: false,
            on_click: on_click.into().id(),
        }
    }

    /// Adds a muted supporting description below the link title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a leading GPU [`IconKind`].
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Highlights this link as active.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Mirrors content alignment for RTL.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Emits the link tile into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let title_node = text_medium(arena, self.title.as_ref(), c.text, theme.type_scale.small);
        let mut title_row_parts = Vec::with_capacity(2);
        if let Some(ic) = self.icon {
            title_row_parts.push(
                Icon::new(ic)
                    .size(13.0)
                    .color(c.text_secondary)
                    .build(arena, theme),
            );
        }
        title_row_parts.push(title_node);
        if self.rtl {
            title_row_parts.reverse();
        }
        let mut head = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(title_row_parts);
        if self.rtl {
            head = head.justify_end();
        }

        let mut lines = vec![head.build(arena)];
        if let Some(desc) = self.description {
            lines.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
        }

        let mut tile = div()
            .col()
            .w_full()
            .gap(3.0)
            .px(10.0)
            .py(8.0)
            .hover_bg(c.hover)
            .rounded(theme.radius.md)
            .on_click(Action::from_id(self.on_click))
            .accessible(Accessible::new(AccessRole::Link, self.title).current(self.active))
            .children(lines);
        if self.rtl {
            tile = tile.items_end();
        }
        if self.active {
            tile = tile.bg(c.hover);
        }
        tile.build(arena)
    }
}

/// Composable dropdown panel content wrapper for [`NavigationMenu`].
#[derive(Debug, Clone)]
pub struct NavigationMenuContent {
    children: Vec<NodeId>,
    width: Option<f32>,
}

impl NavigationMenuContent {
    /// Creates a [`NavigationMenuContent`] wrapping `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            width: None,
        }
    }

    /// Sets an explicit dropdown content width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(180.0));
        self
    }

    /// Emits the content layout column into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut col = div().col().gap(6.0).children(self.children);
        if let Some(w) = self.width {
            col = col.w(w);
        } else {
            col = col.w_full();
        }
        col.build(arena)
    }
}

/// Composable item pairing a trigger/link node inside [`NavigationMenuList`].
#[derive(Debug, Clone, Copy)]
pub struct NavigationMenuItem {
    child: NodeId,
}

impl NavigationMenuItem {
    /// Wraps a trigger or link `NodeId`.
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self { child }
    }

    /// Returns the wrapped node.
    #[must_use]
    pub const fn build(self) -> NodeId {
        self.child
    }
}

/// Horizontal row list of [`NavigationMenuItem`] triggers and links.
#[derive(Debug, Clone)]
pub struct NavigationMenuList {
    items: Vec<NodeId>,
    direction: NavigationMenuDirection,
}

impl NavigationMenuList {
    /// Creates a [`NavigationMenuList`] from pre-built item nodes.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            items: items.into_iter().collect(),
            direction: NavigationMenuDirection::Ltr,
        }
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: NavigationMenuDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the navigation list row into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut kids = self.items;
        if self.direction == NavigationMenuDirection::Rtl {
            kids.reverse();
        }
        div()
            .row()
            .wrap()
            .items_center()
            .gap(theme.space.xs)
            .focus_nav(FocusNav::Horizontal)
            .accessible(Accessible::new(AccessRole::Navigation, "Navigation"))
            .children(kids)
            .build(arena)
    }
}

/// Top-level horizontal navigation menu with smooth 120 FPS GPU spring dropdown
/// viewport animation, animated chevron indicators, and RTL mirroring.
#[derive(Debug, Clone)]
pub struct NavigationMenu<'a> {
    items: Vec<NavMenuItem<'a>>,
    active: Option<usize>,
    panel: Option<NodeId>,
    direction: NavigationMenuDirection,
    anim_id: Option<u64>,
    style: NavigationMenuStyle,
    open_on: NavMenuOpen,
}

impl<'a> NavigationMenu<'a> {
    /// Hover mode: which of `count` triggers is open this frame.
    ///
    /// Opens the hovered trigger, keeps the current menu while the pointer is
    /// still over the bar or its panel, and closes once it leaves both. Pass the
    /// result to [`Self::new`] and build the matching [`Self::panel`].
    pub fn hovered(arena: &mut UiArena, anim_id: u64, count: usize) -> Option<usize> {
        let region = region_track_key(anim_id);
        let on_trigger =
            (0..count).find(|&i| arena.pointer_in(trigger_track_key(anim_id, i)).is_some());
        let inside = arena.pointer_in(region).is_some();
        let prev = arena.auto_f32(region ^ 1, 0.0) as usize;
        let open = match on_trigger {
            Some(i) => i + 1,
            None if inside => prev.min(count),
            None => 0,
        };
        arena.set_auto_f32(region ^ 1, open as f32);
        open.checked_sub(1)
    }

    /// Creates a new [`NavigationMenu`].
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NavMenuItem<'a>>, active: Option<usize>) -> Self {
        Self {
            items: items.into_iter().collect(),
            active,
            panel: None,
            direction: NavigationMenuDirection::Ltr,
            anim_id: None,
            style: NavigationMenuStyle::default(),
            open_on: NavMenuOpen::Click,
        }
    }

    /// Open panels on click (default) or hover. Hover needs [`Self::anim_id`].
    #[must_use]
    pub fn open_on(mut self, mode: NavMenuOpen) -> Self {
        self.open_on = mode;
        self
    }

    /// Attaches an optional dropdown content panel shown beneath the nav bar.
    #[must_use]
    pub fn panel(mut self, panel: NodeId) -> Self {
        self.panel = Some(panel);
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: NavigationMenuDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Enables smooth 120 FPS GPU spring entrance/exit & panel switch animation keyed by `anim_id`.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Sets the dropdown panel width in logical pixels.
    #[must_use]
    pub fn panel_width(mut self, width: f32) -> Self {
        self.style.panel_width = Some(width.max(200.0));
        self
    }

    /// Applies per-instance [`NavigationMenuStyle`] overrides.
    #[must_use]
    pub fn style(mut self, style: NavigationMenuStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the navigation menu into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let rtl = self.direction == NavigationMenuDirection::Rtl;
        let mut nodes = Vec::with_capacity(self.items.len());
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_active = self.active == Some(idx);
            let mut trig =
                NavigationMenuTrigger::new(item.label, is_active, Action::from_id(item.on_click))
                    .chevron(item.has_content)
                    .rtl(rtl);
            if let Some(ic) = item.icon {
                trig = trig.icon(ic);
            }
            let node = trig.build(arena, theme);
            nodes.push(match (self.open_on, self.anim_id) {
                (NavMenuOpen::Hover, Some(id)) => div()
                    .row()
                    .track_bounds(trigger_track_key(id, idx))
                    .child(node)
                    .build(arena),
                _ => node,
            });
        }
        let region = match (self.open_on, self.anim_id) {
            (NavMenuOpen::Hover, Some(id)) => Some(region_track_key(id)),
            _ => None,
        };

        let bar = NavigationMenuList::new(nodes)
            .direction(self.direction)
            .build(arena, theme);

        let has_panel = self.panel.is_some();
        let (open_t, slide_x) = if let Some(key) = self.anim_id {
            let open_t = arena.animate_spring(
                0x4E41_564D_0000_0000 ^ key,
                if has_panel { 1.0 } else { 0.0 },
            );
            let active_f = self.active.unwrap_or(0) as f32;
            let smooth_idx = arena.animate_spring(0x4E41_5658_0000_0000 ^ key, active_f);
            let delta = (active_f - smooth_idx).clamp(-1.0, 1.0);
            let dir_sign = if rtl { -1.0 } else { 1.0 };
            (open_t.clamp(0.0, 1.0), delta * 14.0 * dir_sign)
        } else if has_panel {
            (1.0, 0.0)
        } else {
            (0.0, 0.0)
        };

        let mut root = if let Some(panel_id) = self.panel
            && open_t > 0.015
        {
            let rem = 1.0 - open_t;
            let mut pop = div()
                .col()
                .p(theme.space.md)
                .bg(self.style.panel_bg.unwrap_or(c.elevated))
                .border(BORDER_W, self.style.panel_border.unwrap_or(c.border_strong))
                .rounded(self.style.radius.unwrap_or(theme.radius.lg))
                .box_shadow(theme.shadow.md)
                .opacity(open_t)
                .translate(slide_x, -6.0 * rem)
                .z_index(POPOVER_Z_INDEX)
                .accessible(Accessible::new(AccessRole::Region, "Navigation menu"))
                .child(panel_id);
            if let Some(w) = self.style.panel_width {
                pop = pop.w(w);
            }
            let pop_node = pop.build(arena);
            div().col().gap(theme.space.xs).children([bar, pop_node])
        } else {
            div().col().child(bar)
        };
        if rtl {
            root = root.items_end();
        }
        if let Some(k) = region {
            root = root.track_bounds(k);
        }
        root.build(arena)
    }
}
