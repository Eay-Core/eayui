use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text, text_medium};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, POPOVER_Z_INDEX, SELECT_Z_INDEX};
use super::menus::{MenuItem, build_menu_panel};


/// A top-level menu inside a [`Menubar`].
#[derive(Debug, Clone)]
pub struct MenubarMenu<'a> {
    /// Top-level trigger label (e.g. `"File"`, `"Edit"`).
    pub label: Cow<'a, str>,
    /// Action dispatched to toggle this menu.
    pub on_toggle: ActionId,
    /// Items rendered when this menu is active.
    pub items: Vec<MenuItem<'a>>,
}

impl<'a> MenubarMenu<'a> {
    /// Creates a new [`MenubarMenu`].
    #[must_use]
    pub fn new(
        label: impl Into<Cow<'a, str>>,
        on_toggle: ActionId,
        items: impl IntoIterator<Item = MenuItem<'a>>,
    ) -> Self {
        Self {
            label: label.into(),
            on_toggle,
            items: items.into_iter().collect(),
        }
    }
}

/// Horizontal desktop-style menu bar with active dropdown panel.
#[derive(Debug, Clone)]
pub struct Menubar<'a> {
    menus: Vec<MenubarMenu<'a>>,
    active_menu: Option<usize>,
}

impl<'a> Menubar<'a> {
    /// Creates a new [`Menubar`] with `menus` and an optional `active_menu` index.
    #[must_use]
    pub fn new(
        menus: impl IntoIterator<Item = MenubarMenu<'a>>,
        active_menu: Option<usize>,
    ) -> Self {
        Self {
            menus: menus.into_iter().collect(),
            active_menu,
        }
    }

    /// Emits the menubar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut triggers = Vec::with_capacity(self.menus.len());
        let mut active_items = None;

        for (idx, menu) in self.menus.into_iter().enumerate() {
            let is_active = self.active_menu == Some(idx);
            let btn = Button::new(menu.label)
                .variant(if is_active {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ControlSize::Sm)
                .on_click(menu.on_toggle)
                .build(arena, theme);
            triggers.push(btn);
            if is_active {
                active_items = Some(menu.items);
            }
        }

        let bar = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .p(theme.space.xs)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .children(triggers)
            .build(arena);

        if let Some(items) = active_items {
            let panel = build_menu_panel(arena, theme, items, 200.0, SELECT_Z_INDEX + 1);
            return div()
                .col()
                .gap(theme.space.xs)
                .children([bar, panel])
                .build(arena);
        }
        bar
    }
}

/// An entry in a [`NavigationMenu`].
#[derive(Debug, Clone)]
pub struct NavMenuItem<'a> {
    /// Navigation link label.
    pub label: Cow<'a, str>,
    /// Action dispatched on click.
    pub on_click: ActionId,
}

impl<'a> NavMenuItem<'a> {
    /// Creates a new [`NavMenuItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_click: ActionId) -> Self {
        Self {
            label: label.into(),
            on_click,
        }
    }
}

/// Top-level horizontal navigation menu with active highlight and optional detail panel.
#[derive(Debug, Clone)]
pub struct NavigationMenu<'a> {
    items: Vec<NavMenuItem<'a>>,
    active: Option<usize>,
    panel: Option<NodeId>,
}

impl<'a> NavigationMenu<'a> {
    /// Creates a new [`NavigationMenu`].
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NavMenuItem<'a>>, active: Option<usize>) -> Self {
        Self {
            items: items.into_iter().collect(),
            active,
            panel: None,
        }
    }

    /// Attaches an optional dropdown content panel shown beneath the nav bar.
    #[must_use]
    pub fn panel(mut self, panel: NodeId) -> Self {
        self.panel = Some(panel);
        self
    }

    /// Emits the navigation menu into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut nodes = Vec::with_capacity(self.items.len());
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_active = self.active == Some(idx);
            let lbl = if is_active {
                text_medium(arena, item.label, c.text, theme.type_scale.small)
            } else {
                text(arena, item.label, c.text_muted, theme.type_scale.small)
            };
            let mut pill = div()
                .row()
                .items_center()
                .px(theme.space.md)
                .py(theme.space.xs)
                .hover_bg(c.elevated)
                .rounded(theme.radius.sm)
                .on_click(item.on_click)
                .child(lbl);
            if is_active {
                pill = pill.bg(c.elevated);
            }
            nodes.push(pill.build(arena));
        }
        let bar = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(nodes)
            .build(arena);

        if let Some(panel_id) = self.panel {
            let pop = div()
                .col()
                .p(theme.space.md)
                .bg(c.elevated)
                .border(BORDER_W, c.border_strong)
                .rounded(theme.radius.lg)
                .z_index(POPOVER_Z_INDEX)
                .child(panel_id)
                .build(arena);
            return div()
                .col()
                .gap(theme.space.xs)
                .children([bar, pop])
                .build(arena);
        }
        bar
    }
}

