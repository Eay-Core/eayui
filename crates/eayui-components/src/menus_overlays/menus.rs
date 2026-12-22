use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, UiArena, div, text,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, SELECT_Z_INDEX};
#[cfg(doc)]
use crate::{ContextMenu, Menubar};

/// A single actionable item in [`DropdownMenu`], [`ContextMenu`], or [`Menubar`].
#[derive(Debug, Clone)]
pub struct MenuItem<'a> {
    /// Visible label.
    pub label: Cow<'a, str>,
    /// Optional trailing shortcut hint (e.g. `"Cmd+C"`).
    pub shortcut: Option<Cow<'a, str>>,
    /// Action dispatched on click.
    pub on_click: ActionId,
    /// Marks the item as destructive (`theme.colors.danger`).
    pub destructive: bool,
    /// Marks the item as non-interactive.
    pub disabled: bool,
}

impl<'a> MenuItem<'a> {
    /// Creates a standard enabled [`MenuItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            on_click: on_click.into().id(),
            destructive: false,
            disabled: false,
        }
    }

    /// Attaches a keyboard shortcut label on the right.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<Cow<'a, str>>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Highlights the menu item in `theme.colors.danger`.
    #[must_use]
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Marks the item as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub(super) fn build_menu_panel(
    arena: &mut UiArena,
    theme: &EayTheme,
    items: Vec<MenuItem<'_>>,
    width: f32,
    z_index: i32,
    label: &str,
) -> NodeId {
    let c = &theme.colors;
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let fg = if item.disabled {
            c.text_muted
        } else if item.destructive {
            c.danger
        } else {
            c.text
        };
        let mut row_children = vec![text(arena, item.label.as_ref(), fg, theme.type_scale.small)];
        if let Some(sc) = item.shortcut {
            row_children.push(div().grow(1.0).build(arena));
            row_children.push(text(arena, sc, c.text_muted, theme.type_scale.caption));
        }
        let mut row = div()
            .row()
            .w_full()
            .items_center()
            .px(theme.space.sm)
            .py(theme.space.xs)
            .rounded(theme.radius.sm)
            .accessible(Accessible::new(AccessRole::MenuItem, item.label).disabled(item.disabled))
            .children(row_children);
        if !item.disabled {
            row = row
                .hover_bg(c.hover)
                .on_click(Action::from_id(item.on_click));
        }
        rows.push(row.build(arena));
    }

    let scroll_id = 0x4D45_4E55_5343_0000 ^ (z_index as u64) ^ (rows.len() as u64).wrapping_mul(31);
    div()
        .col()
        .w(width)
        .max_h(280.0)
        .scroll_y(scroll_id)
        .gap(2.0)
        .p(theme.space.xs)
        .bg(c.elevated)
        .border(BORDER_W, c.border_strong)
        .rounded(theme.radius.md)
        .box_shadow(theme.shadow.md)
        .blocks_pointer()
        .focus_nav(FocusNav::Vertical)
        .accessible(Accessible::new(AccessRole::Menu, label))
        .children(rows)
        .build(arena)
}

/// Trigger button + z-layered floating menu of [`MenuItem`]s with scrim dismissal.
#[derive(Debug, Clone)]
pub struct DropdownMenu<'a> {
    trigger_label: Cow<'a, str>,
    items: Vec<MenuItem<'a>>,
    open: bool,
    width: f32,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
}

impl<'a> DropdownMenu<'a> {
    /// Creates a new [`DropdownMenu`].
    #[must_use]
    pub fn new(
        trigger_label: impl Into<Cow<'a, str>>,
        items: impl IntoIterator<Item = MenuItem<'a>>,
    ) -> Self {
        Self {
            trigger_label: trigger_label.into(),
            items: items.into_iter().collect(),
            open: false,
            width: 210.0,
            on_toggle: None,
            on_dismiss: None,
        }
    }

    /// Controls whether the menu is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets menu width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(140.0);
        self
    }

    /// Attaches trigger toggle action.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Attaches scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Emits the dropdown menu into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if crate::auto::is_auto(self.on_toggle) {
            let seed = ("dropdown", &*self.trigger_label);
            let all_items_auto = !self.items.is_empty()
                && self
                    .items
                    .iter()
                    .all(|it| crate::auto::is_auto(Some(it.on_click)));
            if all_items_auto {
                let mut sel = None;
                let item_actions = self.items.iter_mut().map(|it| &mut it.on_click).collect();
                crate::auto::select_popup(
                    arena,
                    &mut self.on_toggle,
                    &mut self.on_dismiss,
                    item_actions,
                    &mut self.open,
                    &mut sel,
                    seed,
                );
            } else {
                crate::auto::bool_opt(arena, &mut self.on_toggle, &mut self.open, seed);
                self.on_dismiss = self.on_toggle;
            }
        }
        let menu_label = self.trigger_label.to_string();
        let mut btn = Button::new(self.trigger_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm);
        if let Some(a) = self.on_toggle {
            btn = btn.on_click(Action::from_id(a));
        }
        let trigger = btn.build(arena, theme);
        let trigger_acc = arena
            .accessible(trigger)
            .cloned()
            .unwrap_or_else(|| Accessible::new(AccessRole::Button, menu_label.as_str()))
            .expanded(self.open);
        arena.set_accessible(trigger, trigger_acc);
        let key = 0x4452_4F50_0000_0000 ^ self.on_toggle.or(self.on_dismiss).unwrap_or(0);
        let anchor_key = crate::overlays::overlay_anchor_key(0x4452_4F41_0000_0000, key);
        let pop = arena.animate_spring(key, if self.open { 1.0 } else { 0.0 });
        let item_count = self.items.len();
        let panel_opt = if self.open || pop > 0.02 {
            let t = pop.clamp(0.0, 1.0);
            let panel = build_menu_panel(
                arena,
                theme,
                self.items,
                self.width,
                SELECT_Z_INDEX + 1,
                &menu_label,
            );
            if self.open {
                arena.set_focus_trap(panel);
                if let Some(dismiss) = self.on_dismiss {
                    arena.set_modal_dismiss(Action::from_id(dismiss));
                }
            }
            Some(
                div()
                    .col()
                    .opacity(t)
                    .scale(0.95 + 0.05 * t)
                    .translate(0.0, -6.0 * (1.0 - t))
                    .child(panel)
                    .build(arena),
            )
        } else {
            None
        };
        let est_h = ((item_count as f32) * 32.0 + 12.0).min(280.0);
        crate::overlays::wrap_anchored_overlay(
            arena,
            trigger,
            panel_opt,
            crate::overlays::AnchoredOverlay {
                anchor_key,
                placement: crate::overlays::AnchorPlacement::BottomStart,
                est_panel_size: (self.width, est_h),
                gap: theme.space.xs,
                fallback_trigger_h: 32.0,
                z_index: SELECT_Z_INDEX,
                on_dismiss: if self.open { self.on_dismiss } else { None },
            },
        )
    }
}
