use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, UiArena, div,
};

use super::context_menu::ContextMenuDirection;
use super::context_menu_render::build_context_panel;
use super::menus::MenuEntry;
use crate::{BORDER_W, Button, ButtonVariant, ControlSize, SELECT_Z_INDEX};

/// A top-level menu inside a [`Menubar`].
#[derive(Debug, Clone)]
pub struct MenubarMenu<'a> {
    /// Top-level trigger label (e.g. `"File"`, `"Edit"`).
    pub label: Cow<'a, str>,
    /// Action dispatched to toggle this menu.
    pub on_toggle: ActionId,
    /// Items rendered when this menu is active (shared [`MenuEntry`] / `ContextMenuEntry`).
    pub items: Vec<MenuEntry<'a>>,
}

impl<'a> MenubarMenu<'a> {
    /// Creates a new [`MenubarMenu`]; accepts [`MenuEntry`] (`ContextMenuEntry`) or [`super::MenuItem`].
    #[must_use]
    pub fn new<E: Into<MenuEntry<'a>>>(
        label: impl Into<Cow<'a, str>>,
        on_toggle: impl Into<Action>,
        items: impl IntoIterator<Item = E>,
    ) -> Self {
        Self {
            label: label.into(),
            on_toggle: on_toggle.into().id(),
            items: items.into_iter().map(Into::into).collect(),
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

        for (idx, menu) in self.menus.into_iter().enumerate() {
            let is_active = self.active_menu == Some(idx);
            let label_str = menu.label.to_string();
            let toggle = menu.on_toggle;
            let btn = Button::new(menu.label)
                .variant(if is_active {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ControlSize::Sm)
                .on_click(Action::from_id(toggle))
                .build(arena, theme);
            arena.set_accessible(
                btn,
                Accessible::new(AccessRole::MenuItem, label_str.as_str()).expanded(is_active),
            );

            let item_count = menu.items.len();
            let panel_opt = if is_active {
                let panel = build_context_panel(
                    arena,
                    theme,
                    &menu.items,
                    label_str.as_str(),
                    200.0,
                    SELECT_Z_INDEX + 1,
                    ContextMenuDirection::Ltr,
                    toggle ^ (idx as u64),
                    false,
                );
                arena.set_focus_trap(panel);
                arena.set_modal_dismiss(Action::from_id(toggle));
                Some(panel)
            } else {
                None
            };
            let anchor_key =
                crate::overlays::overlay_anchor_key(0x4D4E_4252_0000_0000, toggle ^ (idx as u64));
            let est_h = ((item_count as f32) * 32.0 + 12.0).min(280.0);
            let anchored = crate::overlays::wrap_anchored_overlay(
                arena,
                btn,
                panel_opt,
                crate::overlays::AnchoredOverlay {
                    anchor_key,
                    placement: crate::overlays::AnchorPlacement::BottomStart,
                    est_panel_size: (200.0, est_h),
                    gap: theme.space.xs,
                    fallback_trigger_h: 30.0,
                    z_index: SELECT_Z_INDEX,
                    on_dismiss: if is_active { Some(toggle) } else { None },
                },
            );
            triggers.push(anchored);
        }

        div()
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
            .build(arena)
    }
}
