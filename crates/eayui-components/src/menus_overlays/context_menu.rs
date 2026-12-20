//! Full-featured Base-Nova [`ContextMenu`] API: entries, groups, labels, separators,
//! icons, shortcuts, checkboxes, radio items, submenus, placement sides, and RTL.

use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, UiArena};

use crate::IconKind;

use super::context_menu_render::render_context_menu;
use super::menus::MenuItem;

/// Text and logical layout direction for [`ContextMenu`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContextMenuDirection {
    /// Left-to-right layout (default).
    #[default]
    Ltr,
    /// Right-to-left layout (mirrored indicators, chevrons, shortcuts, and logical sides).
    Rtl,
}

/// Placement side of a [`ContextMenu`] popup or submenu relative to its trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContextMenuSide {
    /// Below the trigger surface (default).
    #[default]
    Bottom,
    /// Above the trigger surface.
    Top,
    /// To the physical right of the trigger.
    Right,
    /// To the physical left of the trigger.
    Left,
    /// Logical inline-end (`Right` in LTR, `Left` in RTL).
    InlineEnd,
    /// Logical inline-start (`Left` in LTR, `Right` in RTL).
    InlineStart,
}

impl ContextMenuSide {
    /// Resolves logical inline sides into physical [`ContextMenuSide`] for `direction`.
    #[must_use]
    pub const fn resolve(self, direction: ContextMenuDirection) -> Self {
        match (self, direction) {
            (Self::InlineEnd, ContextMenuDirection::Ltr) => Self::Right,
            (Self::InlineEnd, ContextMenuDirection::Rtl) => Self::Left,
            (Self::InlineStart, ContextMenuDirection::Ltr) => Self::Left,
            (Self::InlineStart, ContextMenuDirection::Rtl) => Self::Right,
            (other, _) => other,
        }
    }
}

/// Cross-axis alignment of a [`ContextMenu`] popup or submenu relative to its trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContextMenuAlign {
    /// Align to the logical start edge (default).
    #[default]
    Start,
    /// Center along the cross axis.
    Center,
    /// Align to the logical end edge.
    End,
}

/// Rich actionable row inside a [`ContextMenu`].
#[derive(Debug, Clone)]
pub struct ContextMenuItem<'a> {
    /// Visible label.
    pub label: Cow<'a, str>,
    /// Optional leading icon glyph.
    pub icon: Option<IconKind>,
    /// Optional trailing keyboard shortcut hint (e.g. `"⌘S"`).
    pub shortcut: Option<Cow<'a, str>>,
    /// Action dispatched on click.
    pub on_click: ActionId,
    /// Highlights the item in `theme.colors.danger` (`variant="destructive"`).
    pub destructive: bool,
    /// Marks the item as non-interactive.
    pub disabled: bool,
    /// Adds leading gutter space so labels align with checkbox/radio/icon rows.
    pub inset: bool,
}

impl<'a> From<MenuItem<'a>> for ContextMenuItem<'a> {
    fn from(m: MenuItem<'a>) -> Self {
        Self {
            label: m.label,
            icon: None,
            shortcut: m.shortcut,
            on_click: m.on_click,
            destructive: m.destructive,
            disabled: m.disabled,
            inset: false,
        }
    }
}

/// A structured entry inside a [`ContextMenu`] or nested submenu.
#[derive(Debug, Clone)]
pub enum ContextMenuEntry<'a> {
    /// Standard clickable menu item (with optional icon, shortcut, destructive/disabled state).
    Item(ContextMenuItem<'a>),
    /// Horizontal hairline divider between groups.
    Separator,
    /// Muted section heading (`ContextMenuLabel`) for a group of items.
    Label {
        /// Heading text.
        text: Cow<'a, str>,
        /// Aligns the heading with checkbox/radio/icon gutters.
        inset: bool,
    },
    /// Toggleable checkbox menu row (`ContextMenuCheckboxItem`).
    Checkbox {
        /// Visible label.
        label: Cow<'a, str>,
        /// Current checked state.
        checked: bool,
        /// Optional shortcut hint.
        shortcut: Option<Cow<'a, str>>,
        /// Marks the row non-interactive.
        disabled: bool,
        /// Action dispatched when toggled.
        on_click: ActionId,
    },
    /// Mutually exclusive radio menu row (`ContextMenuRadioItem`).
    Radio {
        /// Visible label.
        label: Cow<'a, str>,
        /// Whether this radio option is selected.
        selected: bool,
        /// Optional shortcut hint.
        shortcut: Option<Cow<'a, str>>,
        /// Marks the row non-interactive.
        disabled: bool,
        /// Action dispatched when selected.
        on_click: ActionId,
    },
    /// Nested submenu trigger + spring-animated floating submenu (`ContextMenuSub`).
    Sub {
        /// Trigger row label.
        label: Cow<'a, str>,
        /// Optional leading icon glyph.
        icon: Option<IconKind>,
        /// Whether the nested submenu is currently expanded.
        open: bool,
        /// Marks the submenu trigger non-interactive.
        disabled: bool,
        /// Action dispatched to toggle submenu visibility.
        on_toggle: ActionId,
        /// Side where the submenu opens relative to the trigger row.
        side: ContextMenuSide,
        /// Cross-axis alignment of the submenu panel.
        align: ContextMenuAlign,
        /// Child entries rendered inside the nested submenu panel.
        items: Vec<ContextMenuEntry<'a>>,
    },
}

impl<'a> From<MenuItem<'a>> for ContextMenuEntry<'a> {
    fn from(m: MenuItem<'a>) -> Self {
        Self::Item(m.into())
    }
}

impl<'a> ContextMenuEntry<'a> {
    /// Creates a standard clickable [`ContextMenuEntry::Item`].
    #[must_use]
    pub fn item(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self::Item(ContextMenuItem {
            label: label.into(),
            icon: None,
            shortcut: None,
            on_click: on_click.into().id(),
            destructive: false,
            disabled: false,
            inset: false,
        })
    }

    /// Creates a clickable item with a leading GPU SDF [`IconKind`].
    #[must_use]
    pub fn item_with_icon(
        label: impl Into<Cow<'a, str>>,
        icon: IconKind,
        on_click: impl Into<Action>,
    ) -> Self {
        let on_click = on_click.into().id();
        Self::item(label, Action::from_id(on_click)).icon(icon)
    }

    /// Creates a destructive (`variant="destructive"`) clickable item.
    #[must_use]
    pub fn destructive(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        let on_click = on_click.into().id();
        Self::item(label, Action::from_id(on_click)).destructive_style(true)
    }

    /// Creates a horizontal group divider (`ContextMenuSeparator`).
    #[must_use]
    pub const fn separator() -> Self {
        Self::Separator
    }

    /// Creates a muted group label (`ContextMenuLabel`).
    #[must_use]
    pub fn label(text: impl Into<Cow<'a, str>>) -> Self {
        Self::Label {
            text: text.into(),
            inset: false,
        }
    }

    /// Creates an inset group label aligned with checkbox/radio/icon indicators.
    #[must_use]
    pub fn label_inset(text: impl Into<Cow<'a, str>>) -> Self {
        Self::Label {
            text: text.into(),
            inset: true,
        }
    }

    /// Creates a toggleable checkbox row (`ContextMenuCheckboxItem`).
    #[must_use]
    pub fn checkbox(
        label: impl Into<Cow<'a, str>>,
        checked: bool,
        on_click: impl Into<Action>,
    ) -> Self {
        Self::Checkbox {
            label: label.into(),
            checked,
            shortcut: None,
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Creates an exclusive radio row (`ContextMenuRadioItem`).
    #[must_use]
    pub fn radio(
        label: impl Into<Cow<'a, str>>,
        selected: bool,
        on_click: impl Into<Action>,
    ) -> Self {
        Self::Radio {
            label: label.into(),
            selected,
            shortcut: None,
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Creates a nested submenu entry (`ContextMenuSub`).
    #[must_use]
    pub fn sub(
        label: impl Into<Cow<'a, str>>,
        open: bool,
        on_toggle: impl Into<Action>,
        items: impl IntoIterator<Item = ContextMenuEntry<'a>>,
    ) -> Self {
        Self::Sub {
            label: label.into(),
            icon: None,
            open,
            disabled: false,
            on_toggle: on_toggle.into().id(),
            side: ContextMenuSide::InlineEnd,
            align: ContextMenuAlign::Start,
            items: items.into_iter().collect(),
        }
    }

    /// Attaches a leading [`IconKind`] to an item or submenu trigger.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        match &mut self {
            Self::Item(it) => it.icon = Some(icon),
            Self::Sub { icon: ic, .. } => *ic = Some(icon),
            _ => {}
        }
        self
    }

    /// Attaches a trailing keyboard shortcut hint (`ContextMenuShortcut`).
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<Cow<'a, str>>) -> Self {
        let sc = Some(shortcut.into());
        match &mut self {
            Self::Item(it) => it.shortcut = sc,
            Self::Checkbox { shortcut: s, .. } | Self::Radio { shortcut: s, .. } => *s = sc,
            _ => {}
        }
        self
    }

    /// Marks the entry as destructive (`theme.colors.danger`).
    #[must_use]
    pub fn destructive_style(mut self, destructive: bool) -> Self {
        if let Self::Item(it) = &mut self {
            it.destructive = destructive;
        }
        self
    }

    /// Marks the entry as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        match &mut self {
            Self::Item(it) => it.disabled = disabled,
            Self::Checkbox { disabled: d, .. }
            | Self::Radio { disabled: d, .. }
            | Self::Sub { disabled: d, .. } => *d = disabled,
            _ => {}
        }
        self
    }

    /// Enables inset alignment matching checkbox/radio/icon leading gutters.
    #[must_use]
    pub fn inset(mut self, inset: bool) -> Self {
        match &mut self {
            Self::Item(it) => it.inset = inset,
            Self::Label { inset: i, .. } => *i = inset,
            _ => {}
        }
        self
    }

    /// Overrides the submenu opening side (`ContextMenuSubContent` `side`).
    #[must_use]
    pub fn sub_side(mut self, side: ContextMenuSide) -> Self {
        if let Self::Sub { side: s, .. } = &mut self {
            *s = side;
        }
        self
    }

    /// Overrides the submenu cross-axis alignment (`ContextMenuSubContent` `align`).
    #[must_use]
    pub fn sub_align(mut self, align: ContextMenuAlign) -> Self {
        if let Self::Sub { align: a, .. } = &mut self {
            *a = align;
        }
        self
    }
}

/// Contextual trigger surface paired with a spring-animated z-layered popup menu.
#[derive(Debug, Clone)]
pub struct ContextMenu<'a> {
    pub(super) surface: NodeId,
    pub(super) entries: Vec<ContextMenuEntry<'a>>,
    pub(super) open: bool,
    pub(super) width: f32,
    pub(super) side: ContextMenuSide,
    pub(super) align: ContextMenuAlign,
    pub(super) direction: ContextMenuDirection,
    pub(super) anim_id: Option<u64>,
    pub(super) on_dismiss: Option<ActionId>,
}

impl<'a> ContextMenu<'a> {
    /// Creates a [`ContextMenu`] wrapping `surface` with standard [`MenuItem`] rows.
    #[must_use]
    pub fn new(surface: NodeId, items: impl IntoIterator<Item = MenuItem<'a>>) -> Self {
        Self::rich(surface, items.into_iter().map(ContextMenuEntry::from))
    }

    /// Creates a [`ContextMenu`] wrapping `surface` with structured [`ContextMenuEntry`] rows
    /// (groups, labels, separators, icons, shortcuts, checkboxes, radios, and submenus).
    #[must_use]
    pub fn rich(surface: NodeId, entries: impl IntoIterator<Item = ContextMenuEntry<'a>>) -> Self {
        Self {
            surface,
            entries: entries.into_iter().collect(),
            open: false,
            width: 224.0,
            side: ContextMenuSide::Bottom,
            align: ContextMenuAlign::Start,
            direction: ContextMenuDirection::Ltr,
            anim_id: None,
            on_dismiss: None,
        }
    }

    /// Controls whether the context menu popup is visible.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the menu popup width in logical pixels (minimum `160px`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    /// Sets the side where the menu appears relative to the trigger surface.
    #[must_use]
    pub fn side(mut self, side: ContextMenuSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the cross-axis alignment of the menu relative to the trigger surface.
    #[must_use]
    pub fn align(mut self, align: ContextMenuAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the text/layout direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: ContextMenuDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Assigns a stable animation key for 120 FPS spring open/close & indicator transitions.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Attaches scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Emits the context menu wrapper into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        render_context_menu(self, arena, theme)
    }
}
