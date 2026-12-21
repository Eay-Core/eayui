//! Desktop chrome: [`StatusBar`], [`SplitButton`], [`PropertyInspector`], [`CopyButton`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_medium,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, IconKind};

/// Style overrides for [`StatusBar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StatusBarStyle {
    /// Override bar background.
    pub bg: Option<Rgba>,
    /// Override label colour.
    pub fg: Option<Rgba>,
}

/// Resolved [`StatusBar`] colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStatusBarStyle {
    /// Bar background.
    pub bg: Rgba,
    /// Label colour.
    pub fg: Rgba,
}

/// Resolves [`StatusBar`] colours.
#[must_use]
pub fn resolve_status_bar_style(
    theme: &EayTheme,
    overrides: StatusBarStyle,
) -> ResolvedStatusBarStyle {
    ResolvedStatusBarStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        fg: overrides.fg.unwrap_or(theme.colors.text_secondary),
    }
}

/// Thin footer bar (branch, FPS, sync). Leading items sit left; trailing items sit right.
#[derive(Debug, Clone)]
pub struct StatusBar<'a> {
    leading: Vec<(Cow<'a, str>, Option<ActionId>)>,
    trailing: Vec<(Cow<'a, str>, Option<ActionId>)>,
    style: StatusBarStyle,
}

impl<'a> StatusBar<'a> {
    /// Creates an empty bar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            leading: Vec::new(),
            trailing: Vec::new(),
            style: StatusBarStyle::default(),
        }
    }

    /// Adds a left-side label. `action` makes it clickable.
    #[must_use]
    pub fn item(
        mut self,
        label: impl Into<Cow<'a, str>>,
        action: Option<impl Into<Action>>,
    ) -> Self {
        self.leading
            .push((label.into(), action.map(|a| a.into().id())));
        self
    }

    /// Adds a right-side label.
    #[must_use]
    pub fn trailing(
        mut self,
        label: impl Into<Cow<'a, str>>,
        action: Option<impl Into<Action>>,
    ) -> Self {
        self.trailing
            .push((label.into(), action.map(|a| a.into().id())));
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: StatusBarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the bar.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_status_bar_style(theme, self.style);
        let left = item_row(arena, theme, s.fg, self.leading);
        let right = item_row(arena, theme, s.fg, self.trailing);
        div()
            .row()
            .w_full()
            .h(28.0)
            .items_center()
            .justify_between()
            .px(theme.space.sm)
            .bg(s.bg)
            .border(BORDER_W, theme.colors.border)
            .accessible(Accessible::new(AccessRole::Toolbar, "Status bar"))
            .children([left, right])
            .build(arena)
    }
}

impl Default for StatusBar<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn item_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    fg: Rgba,
    items: Vec<(Cow<'_, str>, Option<ActionId>)>,
) -> NodeId {
    let kids: Vec<NodeId> = items
        .into_iter()
        .map(|(label, act)| {
            let mut n = div().row().items_center().px(theme.space.xs).child(text(
                arena,
                label.as_ref(),
                fg,
                theme.type_scale.caption,
            ));
            if let Some(a) = act {
                n = n
                    .on_click(Action::from_id(a))
                    .accessible(Accessible::new(AccessRole::Button, label.as_ref()));
            } else {
                n = n.accessible(Accessible::new(AccessRole::Status, label.as_ref()));
            }
            n.build(arena)
        })
        .collect();
    div()
        .row()
        .items_center()
        .gap(theme.space.xs)
        .children(kids)
        .build(arena)
}

/// One menu row under a [`SplitButton`].
#[derive(Debug, Clone)]
pub struct SplitItem<'a> {
    /// Menu label.
    pub label: Cow<'a, str>,
    /// Click action.
    pub on_click: ActionId,
}

impl<'a> SplitItem<'a> {
    /// Creates a menu row.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            on_click: on_click.into().id(),
        }
    }
}

/// Style overrides for [`SplitButton`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SplitButtonStyle {
    /// Unused slot kept so callers can pass a style object.
    pub bg: Option<Rgba>,
}

/// Resolved [`SplitButton`] colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSplitButtonStyle {
    /// Menu surface.
    pub bg: Rgba,
}

/// Resolves [`SplitButton`] menu colours.
#[must_use]
pub fn resolve_split_button_style(
    theme: &EayTheme,
    overrides: SplitButtonStyle,
) -> ResolvedSplitButtonStyle {
    ResolvedSplitButtonStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
    }
}

/// Primary action plus a chevron that opens a menu (`[Deploy ▾]`).
#[derive(Debug, Clone)]
pub struct SplitButton<'a> {
    label: Cow<'a, str>,
    on_primary: ActionId,
    on_toggle: Option<ActionId>,
    open: bool,
    items: Vec<SplitItem<'a>>,
    style: SplitButtonStyle,
}

impl<'a> SplitButton<'a> {
    /// Creates a split button. `on_primary` is the main click.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_primary: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            on_primary: on_primary.into().id(),
            on_toggle: None,
            open: false,
            items: Vec::new(),
            style: SplitButtonStyle::default(),
        }
    }

    /// Action that toggles `open` in app state.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Whether the menu is visible.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Appends a menu row.
    #[must_use]
    pub fn item(mut self, item: SplitItem<'a>) -> Self {
        self.items.push(item);
        self
    }

    /// Applies menu colour overrides.
    #[must_use]
    pub fn style(mut self, style: SplitButtonStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the control.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let seed = ("split-button", &*self.label);
        crate::auto::bool_opt(arena, &mut self.on_toggle, &mut self.open, seed);
        let s = resolve_split_button_style(theme, self.style);
        let label_str = self.label.to_string();
        let main = Button::new(self.label)
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_primary))
            .build(arena, theme);
        let mut chevron = Button::new("")
            .a11y_label(format!("More {label_str} options"))
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .leading_icon(IconKind::ChevronDown);
        if let Some(act) = self.on_toggle {
            chevron = chevron.on_click(Action::from_id(act));
        }
        let chevron_node = chevron.build(arena, theme);
        if let Some(acc) = arena.accessible(chevron_node).cloned() {
            arena.set_accessible(chevron_node, acc.expanded(self.open));
        }
        let bar = div()
            .row()
            .items_center()
            .gap(1.0)
            .children([main, chevron_node])
            .build(arena);
        if !self.open {
            return bar;
        }
        let rows: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|item| {
                div()
                    .row()
                    .w_full()
                    .px(theme.space.sm)
                    .py(theme.space.xs)
                    .hover_bg(theme.colors.hover)
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::MenuItem,
                        item.label.as_ref(),
                    ))
                    .on_click(Action::from_id(item.on_click))
                    .child(text(
                        arena,
                        item.label,
                        theme.colors.text,
                        theme.type_scale.small,
                    ))
                    .build(arena)
            })
            .collect();
        let menu = div()
            .col()
            .w(180.0)
            .bg(s.bg)
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.sm)
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Menu,
                format!("{label_str} options"),
            ))
            .children(rows)
            .build(arena);
        div()
            .col()
            .gap(theme.space.xs)
            .children([bar, menu])
            .build(arena)
    }
}

/// Style overrides for [`PropertyInspector`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PropertyInspectorStyle {
    /// Override row background.
    pub bg: Option<Rgba>,
}

/// Resolved [`PropertyInspector`] colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedPropertyInspectorStyle {
    /// Panel background.
    pub bg: Rgba,
    /// Label colour.
    pub fg: Rgba,
}

/// Resolves [`PropertyInspector`] colours.
#[must_use]
pub fn resolve_property_inspector_style(
    theme: &EayTheme,
    overrides: PropertyInspectorStyle,
) -> ResolvedPropertyInspectorStyle {
    ResolvedPropertyInspectorStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        fg: theme.colors.text_secondary,
    }
}

/// Label–control grid (inspector / settings).
#[derive(Debug, Clone)]
pub struct PropertyInspector<'a> {
    rows: Vec<(Cow<'a, str>, NodeId)>,
    width: f32,
    style: PropertyInspectorStyle,
}

impl<'a> PropertyInspector<'a> {
    /// Creates an empty inspector.
    #[must_use]
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            width: 280.0,
            style: PropertyInspectorStyle::default(),
        }
    }

    /// Adds a label and a pre-built control.
    #[must_use]
    pub fn row(mut self, label: impl Into<Cow<'a, str>>, control: NodeId) -> Self {
        self.rows.push((label.into(), control));
        self
    }

    /// Panel width.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: PropertyInspectorStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the grid.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_property_inspector_style(theme, self.style);
        let rows: Vec<NodeId> = self
            .rows
            .into_iter()
            .map(|(label, control)| {
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(theme.space.sm)
                    .py(theme.space.xs)
                    .child(text_medium(arena, label, s.fg, theme.type_scale.small))
                    .child(control)
                    .build(arena)
            })
            .collect();
        div()
            .col()
            .w(self.width)
            .p(theme.space.sm)
            .bg(s.bg)
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.md)
            .gap(theme.space.xs)
            .children(rows)
            .build(arena)
    }
}

impl Default for PropertyInspector<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Style overrides for [`CopyButton`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CopyButtonStyle {
    /// Reserved override slot.
    pub fg: Option<Rgba>,
}

/// Resolved [`CopyButton`] colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCopyButtonStyle {
    /// Label colour hint (button variant still paints the glyph).
    pub fg: Rgba,
}

/// Resolves [`CopyButton`] colours.
#[must_use]
pub fn resolve_copy_button_style(
    theme: &EayTheme,
    overrides: CopyButtonStyle,
) -> ResolvedCopyButtonStyle {
    ResolvedCopyButtonStyle {
        fg: overrides.fg.unwrap_or(theme.colors.text),
    }
}

/// Copy affordance that swaps to a check while `copied` is true.
///
/// The app sets `copied` for a short time after `on_click` (clipboard stays app-owned).
#[derive(Debug, Clone)]
pub struct CopyButton<'a> {
    label: Cow<'a, str>,
    copied: bool,
    on_click: ActionId,
    style: CopyButtonStyle,
}

impl<'a> CopyButton<'a> {
    /// Creates a copy button.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            copied: false,
            on_click: on_click.into().id(),
            style: CopyButtonStyle::default(),
        }
    }

    /// Shows the check state.
    #[must_use]
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: CopyButtonStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the button.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let _s = resolve_copy_button_style(theme, self.style);
        let (label, icon) = if self.copied {
            (Cow::Borrowed("Copied"), IconKind::Check)
        } else {
            (self.label, IconKind::Copy)
        };
        Button::new(label)
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .leading_icon(icon)
            .on_click(Action::from_id(self.on_click))
            .build(arena, theme)
    }
}
