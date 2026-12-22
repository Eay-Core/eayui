use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NamedKey, NodeId, UiArena, div, text_medium,
};

use super::context_menu::{ContextMenuAlign, ContextMenuDirection, ContextMenuEntry};
use super::context_menu_render::build_context_panel;
use crate::{BORDER_W, Icon, IconKind, SELECT_Z_INDEX};
#[cfg(doc)]
use crate::{ContextMenu, Menubar};

/// Shared menu entry type used by [`DropdownMenu`], [`ContextMenu`], and [`Menubar`] (#215).
///
/// Alias for [`ContextMenuEntry`]; supports icons, shortcuts, separators, section labels,
/// checkboxes, radio items, and nested submenus. Existing [`MenuItem`] values convert via `Into`.
pub type MenuEntry<'a> = ContextMenuEntry<'a>;

/// A single actionable item in [`DropdownMenu`], [`ContextMenu`], or [`Menubar`].
///
/// Kept for backwards compatibility; converts into [`MenuEntry`] (`ContextMenuEntry`) via `From`.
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

/// Binds Right-arrow (open) and Left-arrow (close) focus keys for a submenu (#215).
pub(super) fn bind_submenu_keys(
    arena: &mut UiArena,
    toggle: ActionId,
    open: bool,
    items: &[ContextMenuEntry<'_>],
) {
    if open {
        arena.bind_focus_key(toggle, NamedKey::ArrowLeft, toggle);
        for entry in items {
            if let Some(act) = entry_action(entry) {
                arena.bind_focus_key(act, NamedKey::ArrowLeft, toggle);
            }
        }
    } else {
        arena.bind_focus_key(toggle, NamedKey::ArrowRight, toggle);
    }
}

fn entry_action(entry: &ContextMenuEntry<'_>) -> Option<ActionId> {
    match entry {
        ContextMenuEntry::Item(it) if !it.disabled => Some(it.on_click),
        ContextMenuEntry::Checkbox {
            disabled: false,
            on_click,
            ..
        }
        | ContextMenuEntry::Radio {
            disabled: false,
            on_click,
            ..
        } => Some(*on_click),
        ContextMenuEntry::Sub {
            disabled: false,
            on_toggle,
            ..
        } => Some(*on_toggle),
        _ => None,
    }
}

fn entry_action_mut<'a>(entry: &'a mut ContextMenuEntry<'_>) -> Option<&'a mut ActionId> {
    match entry {
        ContextMenuEntry::Item(it) => Some(&mut it.on_click),
        ContextMenuEntry::Checkbox { on_click, .. } | ContextMenuEntry::Radio { on_click, .. } => {
            Some(on_click)
        }
        _ => None,
    }
}

/// Trigger (default chevron button or any custom [`NodeId`]) + z-layered floating menu of
/// [`MenuEntry`] (`ContextMenuEntry`) items with icons, separators, groups, checkboxes,
/// radios, submenus, start/end alignment, typeahead, and scrim dismissal (#215).
#[derive(Debug, Clone)]
pub struct DropdownMenu<'a> {
    trigger_label: Cow<'a, str>,
    custom_trigger: Option<NodeId>,
    items: Vec<MenuEntry<'a>>,
    open: bool,
    width: f32,
    align: ContextMenuAlign,
    direction: ContextMenuDirection,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
}

impl<'a> DropdownMenu<'a> {
    /// Creates a new [`DropdownMenu`] with a default chevron trigger button.
    ///
    /// Accepts [`MenuEntry`] (`ContextMenuEntry`) or legacy [`MenuItem`] values.
    #[must_use]
    pub fn new<E: Into<MenuEntry<'a>>>(
        trigger_label: impl Into<Cow<'a, str>>,
        items: impl IntoIterator<Item = E>,
    ) -> Self {
        Self {
            trigger_label: trigger_label.into(),
            custom_trigger: None,
            items: items.into_iter().map(Into::into).collect(),
            open: false,
            width: 210.0,
            align: ContextMenuAlign::Start,
            direction: ContextMenuDirection::Ltr,
            on_toggle: None,
            on_dismiss: None,
        }
    }

    /// Creates a [`DropdownMenu`] using any pre-built [`NodeId`] as its trigger (#215).
    #[must_use]
    pub fn with_trigger<E: Into<MenuEntry<'a>>>(
        trigger: NodeId,
        menu_label: impl Into<Cow<'a, str>>,
        items: impl IntoIterator<Item = E>,
    ) -> Self {
        Self::new(menu_label, items).trigger(trigger)
    }

    /// Replaces the default chevron trigger button with any custom [`NodeId`] (#215).
    #[must_use]
    pub const fn trigger(mut self, node: NodeId) -> Self {
        self.custom_trigger = Some(node);
        self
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

    /// Aligns the popup to the start (`BottomStart`) or end (`BottomEnd`) of the trigger (#215).
    #[must_use]
    pub const fn align(mut self, align: ContextMenuAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets text and layout direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: ContextMenuDirection) -> Self {
        self.direction = direction;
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
                    .filter_map(entry_action)
                    .all(|a| crate::auto::is_auto(Some(a)));
            if all_items_auto {
                let mut sel = None;
                let item_actions: Vec<&mut ActionId> =
                    self.items.iter_mut().filter_map(entry_action_mut).collect();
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
        let trigger = if let Some(custom) = self.custom_trigger {
            custom
        } else {
            let c = &theme.colors;
            let chev = Icon::new(if self.open {
                IconKind::ChevronUp
            } else {
                IconKind::ChevronDown
            })
            .size(12.0)
            .color(c.text_muted)
            .build(arena, theme);
            let mut btn = div()
                .row()
                .h(30.0)
                .px(10.0)
                .items_center()
                .gap(6.0)
                .bg(c.elevated)
                .hover_bg(c.hover)
                .border(BORDER_W, c.border_strong)
                .rounded(theme.radius.md)
                .children([
                    text_medium(arena, self.trigger_label, c.text, theme.type_scale.small),
                    chev,
                ]);
            if let Some(a) = self.on_toggle {
                btn = btn.on_click(Action::from_id(a));
            }
            btn.build(arena)
        };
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
            let panel = build_context_panel(
                arena,
                theme,
                &self.items,
                &menu_label,
                self.width,
                SELECT_Z_INDEX + 1,
                self.direction,
                key,
                true,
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
                    .blocks_pointer()
                    .child(panel)
                    .build(arena),
            )
        } else {
            None
        };
        let placement = match self.align {
            ContextMenuAlign::End => crate::overlays::AnchorPlacement::BottomEnd,
            ContextMenuAlign::Start | ContextMenuAlign::Center => {
                crate::overlays::AnchorPlacement::BottomStart
            }
        };
        let est_h = ((item_count as f32) * 32.0 + 12.0).min(280.0);
        crate::overlays::wrap_anchored_overlay(
            arena,
            trigger,
            panel_opt,
            crate::overlays::AnchoredOverlay {
                anchor_key,
                placement,
                est_panel_size: (self.width, est_h),
                gap: theme.space.xs,
                fallback_trigger_h: 32.0,
                z_index: SELECT_Z_INDEX,
                on_dismiss: if self.open { self.on_dismiss } else { None },
            },
        )
    }
}
