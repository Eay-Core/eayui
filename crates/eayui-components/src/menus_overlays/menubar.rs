use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, UiArena, div,
};

use super::menus::{MenuItem, build_menu_panel};
use crate::{BORDER_W, Button, ButtonVariant, ControlSize, SELECT_Z_INDEX};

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
        on_toggle: impl Into<Action>,
        items: impl IntoIterator<Item = MenuItem<'a>>,
    ) -> Self {
        Self {
            label: label.into(),
            on_toggle: on_toggle.into().id(),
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
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        crate::auto::menubar(arena, &mut self.menus, &mut self.active_menu);
        let c = &theme.colors;
        let mut triggers = Vec::with_capacity(self.menus.len());
        let mut active_items = None;
        let mut active_label = None;
        let mut active_toggle = None;

        for (idx, menu) in self.menus.into_iter().enumerate() {
            let is_active = self.active_menu == Some(idx);
            let label_str = menu.label.to_string();
            let btn = Button::new(menu.label)
                .variant(if is_active {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ControlSize::Sm)
                .on_click(Action::from_id(menu.on_toggle))
                .build(arena, theme);
            arena.set_accessible(
                btn,
                Accessible::new(AccessRole::MenuItem, label_str.as_str()).expanded(is_active),
            );
            triggers.push(btn);
            if is_active {
                active_items = Some(menu.items);
                active_label = Some(label_str);
                active_toggle = Some(menu.on_toggle);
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
            .focus_nav(FocusNav::Horizontal)
            .accessible(Accessible::new(AccessRole::MenuBar, "Menu bar"))
            .children(triggers)
            .build(arena);

        if let Some(items) = active_items {
            let panel = build_menu_panel(
                arena,
                theme,
                items,
                200.0,
                SELECT_Z_INDEX + 1,
                active_label.as_deref().unwrap_or("Menu"),
            );
            if let Some(toggle) = active_toggle {
                arena.set_modal_dismiss(Action::from_id(toggle));
            }
            return div()
                .col()
                .gap(theme.space.xs)
                .children([bar, panel])
                .build(arena);
        }
        bar
    }
}
