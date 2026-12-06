//! Menus and floating overlay components: [`AlertDialog`], [`DropdownMenu`],
//! [`ContextMenu`], [`Popover`], [`HoverCard`], [`Menubar`], and [`NavigationMenu`].

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, MODAL_Z_INDEX, SELECT_Z_INDEX};

/// Default z-index for [`Popover`] and [`HoverCard`] floating surfaces.
pub const POPOVER_Z_INDEX: i32 = 160;

// ---------------------------------------------------------------------------
// Shared MenuItem
// ---------------------------------------------------------------------------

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
    pub fn new(label: impl Into<Cow<'a, str>>, on_click: ActionId) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            on_click,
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

fn build_menu_panel(
    arena: &mut UiArena,
    theme: &EayTheme,
    items: Vec<MenuItem<'_>>,
    width: f32,
    z_index: i32,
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
        let mut row_children = vec![text(arena, item.label, fg, theme.type_scale.small)];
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
            .children(row_children);
        if !item.disabled {
            row = row.hover_bg(c.hover).on_click(item.on_click);
        }
        rows.push(row.build(arena));
    }

    div()
        .col()
        .w(width)
        .gap(2.0)
        .p(theme.space.xs)
        .bg(c.elevated)
        .border(BORDER_W, c.border_strong)
        .rounded(theme.radius.md)
        .shadow_md()
        .z_index(z_index)
        .children(rows)
        .build(arena)
}

// ---------------------------------------------------------------------------
// AlertDialog
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`AlertDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AlertDialogStyle {
    /// Override dialog surface background.
    pub bg: Option<Rgba>,
    /// Override dialog border colour.
    pub border: Option<Rgba>,
    /// Override dialog width in logical pixels.
    pub width: Option<f32>,
}

/// Fully resolved visual properties for [`AlertDialog`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAlertDialogStyle {
    /// Dialog background colour.
    pub bg: Rgba,
    /// Dialog border colour.
    pub border: Rgba,
    /// Dialog width in logical pixels.
    pub width: f32,
}

/// Pure style-resolution function for [`AlertDialog`].
#[must_use]
pub fn resolve_alert_dialog_style(
    theme: &EayTheme,
    overrides: AlertDialogStyle,
) -> ResolvedAlertDialogStyle {
    ResolvedAlertDialogStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border_strong),
        width: overrides.width.unwrap_or(440.0).max(260.0),
    }
}

/// High-emphasis confirmation dialog requiring an explicit Cancel or Confirm action.
#[derive(Debug, Clone)]
pub struct AlertDialog<'a> {
    title: Cow<'a, str>,
    description: Cow<'a, str>,
    cancel_label: Cow<'a, str>,
    confirm_label: Cow<'a, str>,
    destructive: bool,
    on_cancel: ActionId,
    on_confirm: ActionId,
    style: AlertDialogStyle,
}

impl<'a> AlertDialog<'a> {
    /// Creates a new [`AlertDialog`].
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        description: impl Into<Cow<'a, str>>,
        on_cancel: ActionId,
        on_confirm: ActionId,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            cancel_label: Cow::Borrowed("Cancel"),
            confirm_label: Cow::Borrowed("Continue"),
            destructive: true,
            on_cancel,
            on_confirm,
            style: AlertDialogStyle::default(),
        }
    }

    /// Sets custom labels for Cancel and Confirm buttons.
    #[must_use]
    pub fn labels(
        mut self,
        cancel: impl Into<Cow<'a, str>>,
        confirm: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.cancel_label = cancel.into();
        self.confirm_label = confirm.into();
        self
    }

    /// Uses `ButtonVariant::Danger` for the confirm button when `true`.
    #[must_use]
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AlertDialogStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the alert dialog overlay into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_alert_dialog_style(theme, self.style);
        let c = &theme.colors;
        let cancel_btn = Button::new(self.cancel_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(self.on_cancel)
            .build(arena, theme);
        let confirm_btn = Button::new(self.confirm_label)
            .variant(if self.destructive {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Primary
            })
            .size(ControlSize::Sm)
            .on_click(self.on_confirm)
            .build(arena, theme);

        let footer = div()
            .row()
            .w_full()
            .justify_end()
            .gap(theme.space.sm)
            .children([cancel_btn, confirm_btn])
            .build(arena);

        let dialog = div()
            .col()
            .w(s.width)
            .gap(theme.space.md)
            .p(theme.space.lg)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(theme.radius.lg)
            .shadow_lg()
            .z_index(MODAL_Z_INDEX + 1)
            .children([
                text_semibold(arena, self.title, c.text, theme.type_scale.heading),
                text(
                    arena,
                    self.description,
                    c.text_muted,
                    theme.type_scale.small,
                ),
                footer,
            ])
            .build(arena);

        let centered = div()
            .row()
            .absolute()
            .inset(Some(140.0), Some(0.0), None, Some(0.0))
            .justify_center()
            .z_index(MODAL_Z_INDEX + 1)
            .child(dialog)
            .build(arena);

        let scrim = div()
            .absolute()
            .inset_all(0.0)
            .bg(c.canvas.with_alpha(0.62))
            .z_index(MODAL_Z_INDEX)
            .build(arena);

        div()
            .absolute()
            .inset_all(0.0)
            .z_index(MODAL_Z_INDEX)
            .children([scrim, centered])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// DropdownMenu & ContextMenu
// ---------------------------------------------------------------------------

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
    pub fn on_toggle(mut self, action: ActionId) -> Self {
        self.on_toggle = Some(action);
        self
    }

    /// Attaches scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Emits the dropdown menu into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut btn = Button::new(self.trigger_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm);
        if let Some(a) = self.on_toggle {
            btn = btn.on_click(a);
        }
        let trigger = btn.build(arena, theme);
        let mut children = vec![trigger];
        if self.open {
            if let Some(dismiss) = self.on_dismiss {
                children.push(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .z_index(SELECT_Z_INDEX)
                        .on_click(dismiss)
                        .build(arena),
                );
            }
            children.push(build_menu_panel(
                arena,
                theme,
                self.items,
                self.width,
                SELECT_Z_INDEX + 1,
            ));
        }
        div()
            .col()
            .gap(theme.space.xs)
            .children(children)
            .build(arena)
    }
}

/// Contextual surface paired with a z-layered [`MenuItem`] popup.
#[derive(Debug, Clone)]
pub struct ContextMenu<'a> {
    surface: NodeId,
    items: Vec<MenuItem<'a>>,
    open: bool,
    width: f32,
    on_dismiss: Option<ActionId>,
}

impl<'a> ContextMenu<'a> {
    /// Creates a new [`ContextMenu`] wrapping `surface`.
    #[must_use]
    pub fn new(surface: NodeId, items: impl IntoIterator<Item = MenuItem<'a>>) -> Self {
        Self {
            surface,
            items: items.into_iter().collect(),
            open: false,
            width: 210.0,
            on_dismiss: None,
        }
    }

    /// Controls whether the context menu popup is visible.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Attaches scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Emits the context menu wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.open {
            return self.surface;
        }
        let mut children = vec![self.surface];
        if let Some(dismiss) = self.on_dismiss {
            children.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(SELECT_Z_INDEX)
                    .on_click(dismiss)
                    .build(arena),
            );
        }
        children.push(build_menu_panel(
            arena,
            theme,
            self.items,
            self.width,
            SELECT_Z_INDEX + 1,
        ));
        div()
            .col()
            .gap(theme.space.xs)
            .children(children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Popover & HoverCard
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Popover`] and [`HoverCard`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PopoverStyle {
    /// Override panel background colour.
    pub bg: Option<Rgba>,
    /// Override panel border colour.
    pub border: Option<Rgba>,
    /// Override panel width in logical pixels.
    pub width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Popover`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedPopoverStyle {
    /// Panel background colour.
    pub bg: Rgba,
    /// Panel border colour.
    pub border: Rgba,
    /// Panel width in logical pixels.
    pub width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Popover`].
#[must_use]
pub fn resolve_popover_style(theme: &EayTheme, overrides: PopoverStyle) -> ResolvedPopoverStyle {
    ResolvedPopoverStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border_strong),
        width: overrides.width.unwrap_or(280.0).max(160.0),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Z-layered floating content panel anchored below a `trigger` element.
#[derive(Debug, Clone)]
pub struct Popover {
    trigger: NodeId,
    content: NodeId,
    open: bool,
    on_dismiss: Option<ActionId>,
    style: PopoverStyle,
}

impl Popover {
    /// Creates a new [`Popover`] pairing `trigger` with floating `content`.
    #[must_use]
    pub fn new(trigger: NodeId, content: NodeId) -> Self {
        Self {
            trigger,
            content,
            open: false,
            on_dismiss: None,
            style: PopoverStyle::default(),
        }
    }

    /// Controls whether the floating panel is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Attaches backdrop scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: PopoverStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the popover into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.open {
            return self.trigger;
        }
        let s = resolve_popover_style(theme, self.style);
        let mut children = vec![self.trigger];
        if let Some(dismiss) = self.on_dismiss {
            children.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(POPOVER_Z_INDEX)
                    .on_click(dismiss)
                    .build(arena),
            );
        }
        let panel = div()
            .col()
            .w(s.width)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .shadow_md()
            .z_index(POPOVER_Z_INDEX + 1)
            .child(self.content)
            .build(arena);
        children.push(panel);
        div()
            .col()
            .gap(theme.space.xs)
            .children(children)
            .build(arena)
    }
}

/// Rich preview card floating near a trigger element when hovered/visible.
#[derive(Debug, Clone)]
pub struct HoverCard {
    trigger: NodeId,
    content: NodeId,
    visible: bool,
    style: PopoverStyle,
}

impl HoverCard {
    /// Creates a new [`HoverCard`].
    #[must_use]
    pub fn new(trigger: NodeId, content: NodeId) -> Self {
        Self {
            trigger,
            content,
            visible: false,
            style: PopoverStyle::default(),
        }
    }

    /// Controls whether the hover preview card is visible.
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: PopoverStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the hover card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        Popover::new(self.trigger, self.content)
            .open(self.visible)
            .style(self.style)
            .build(arena, theme)
    }
}

// ---------------------------------------------------------------------------
// Menubar & NavigationMenu
// ---------------------------------------------------------------------------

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_dialog_should_mount_scrim_and_centered_dialog() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let id = AlertDialog::new("Delete?", "Cannot be undone.", 1, 2).build(&mut arena, &t);
        assert_eq!(arena.nodes[id].style.z_index, MODAL_Z_INDEX);
        assert_eq!(arena.nodes[id].children.len(), 2);
    }

    #[test]
    fn popover_should_hide_panel_when_closed_and_show_with_z_index_when_open() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let trig = Button::new("Open").build(&mut arena, &t);
        let body = text(&mut arena, "Content", t.colors.text, t.type_scale.small);
        assert_eq!(
            Popover::new(trig, body).open(false).build(&mut arena, &t),
            trig
        );
        let open = Popover::new(trig, body).open(true).build(&mut arena, &t);
        assert_eq!(arena.nodes[open].children.len(), 2);
        let panel = arena.nodes[open].children[1];
        assert_eq!(arena.nodes[panel].style.z_index, POPOVER_Z_INDEX + 1);
    }
}
