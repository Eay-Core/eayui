//! Modern app action & filter primitives inspired by `rust-ui/ui`:
//! [`ButtonGroup`], [`Chips`], [`Status`], [`Toolbar`], [`MultiSelect`], and [`Dropzone`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium,
    text_no_wrap, text_semibold,
};

pub use crate::button_group::ButtonGroup;
use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind, SELECT_Z_INDEX};

// ---------------------------------------------------------------------------
// Chips
// ---------------------------------------------------------------------------

/// A single selectable/removable chip tag inside [`Chips`].
#[derive(Debug, Clone)]
pub struct ChipItem<'a> {
    /// Chip label (e.g. `"Rust"`, `"wgpu"`).
    pub label: Cow<'a, str>,
    /// Whether this chip is currently active/selected.
    pub active: bool,
    /// Optional click action ID.
    pub on_click: Option<ActionId>,
    /// Optional trailing remove (`X`) action ID.
    pub on_remove: Option<ActionId>,
}

impl<'a> ChipItem<'a> {
    /// Creates a new [`ChipItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, active: bool) -> Self {
        Self {
            label: label.into(),
            active,
            on_click: None,
            on_remove: None,
        }
    }

    /// Attaches a click action ID.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Attaches a trailing remove (`X`) action ID.
    #[must_use]
    pub fn on_remove(mut self, action: impl Into<Action>) -> Self {
        self.on_remove = Some(action.into().id());
        self
    }
}

/// Horizontal row of selectable/removable filter [`ChipItem`] pills.
#[derive(Debug, Clone)]
pub struct Chips<'a> {
    items: Vec<ChipItem<'a>>,
}

impl<'a> Chips<'a> {
    /// Creates a new [`Chips`] row from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = ChipItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }

    /// Emits the chips row into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        crate::auto::chips(arena, &mut self.items);
        let c = &theme.colors;
        let nodes: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|item| {
                let bg = if item.active {
                    c.accent.with_alpha(0.16)
                } else {
                    c.elevated
                };
                let border = if item.active { c.accent } else { c.border };
                let fg = if item.active {
                    c.text
                } else {
                    c.text_secondary
                };
                let chip_label = item.label.into_owned();
                let lbl = text_medium(arena, &chip_label, fg, theme.type_scale.caption);
                let mut parts = vec![text_no_wrap(arena, lbl)];
                if let Some(rm) = item.on_remove {
                    let x = Icon::new(IconKind::Close)
                        .size(10.0)
                        .color(fg)
                        .build(arena, theme);
                    parts.push(
                        div()
                            .row()
                            .p(2.0)
                            .rounded(theme.radius.full)
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(rm))
                            .accessible(Accessible::new(
                                AccessRole::Button,
                                format!("Remove {chip_label}"),
                            ))
                            .child(x)
                            .build(arena),
                    );
                }
                let mut pill = div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(5.0)
                    .px(theme.space.sm)
                    .py(4.0)
                    .bg(bg)
                    .hover_bg(c.hover)
                    .border(BORDER_W, border)
                    .rounded(theme.radius.full)
                    .accessible(
                        Accessible::new(AccessRole::Button, chip_label).selected(item.active),
                    )
                    .children(parts);
                if let Some(act) = item.on_click {
                    pill = pill.on_click(Action::from_id(act));
                }
                pill.build(arena)
            })
            .collect();

        div()
            .row()
            .wrap()
            .items_center()
            .gap(theme.space.xs)
            .accessible(Accessible::new(AccessRole::Group, "Chips"))
            .children(nodes)
            .build(arena)
    }
}

// Status
/// Operational health state for [`Status`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusKind {
    /// Healthy / online (`success`, subtle pulse).
    #[default]
    Online,
    /// In-progress / building (`warning`, animated pulse).
    Building,
    /// Degraded / error (`danger`).
    Degraded,
    /// Offline / idle (`text_muted`).
    Offline,
}

/// Live operational status pill with optional animated pulsing indicator dot.
#[derive(Debug, Clone)]
pub struct Status<'a> {
    label: Cow<'a, str>,
    kind: StatusKind,
    pulse: bool,
}

impl<'a> Status<'a> {
    /// Creates a new [`Status`] indicator pill.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, kind: StatusKind) -> Self {
        Self {
            label: label.into(),
            kind,
            pulse: matches!(kind, StatusKind::Online | StatusKind::Building),
        }
    }

    /// Enables or disables the live pulsing dot animation.
    #[must_use]
    pub fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    /// Emits the status pill into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let dot_col = match self.kind {
            StatusKind::Online => c.success,
            StatusKind::Building => c.warning,
            StatusKind::Degraded => c.danger,
            StatusKind::Offline => c.text_muted,
        };
        let alpha = if self.pulse {
            arena.wants_continuous_frame = true;
            0.45 + 0.55 * ((arena.elapsed_secs * 3.2).sin() * 0.5 + 0.5)
        } else {
            1.0
        };
        let dot = div().w(8.0).h(8.0).bg(dot_col.with_alpha(alpha));
        let dot = dot.rounded(theme.radius.full).build(arena);
        let raw_lbl = text_medium(arena, self.label.as_ref(), c.text, theme.type_scale.caption);
        let lbl = text_no_wrap(arena, raw_lbl);
        div()
            .row()
            .items_center()
            .shrink_0()
            .gap(6.0)
            .px(theme.space.sm)
            .py(4.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.full)
            .accessible(Accessible::new(AccessRole::Status, self.label).live(true))
            .children([dot, lbl])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Toolbar
// ---------------------------------------------------------------------------

/// Horizontal action toolbar container with subtle elevation and uniform spacing.
#[derive(Debug, Clone)]
pub struct Toolbar {
    items: Vec<NodeId>,
}

impl Toolbar {
    /// Creates a new [`Toolbar`] containing `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }

    /// Emits the toolbar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        div()
            .row()
            .wrap()
            .items_center()
            .gap(theme.space.xs)
            .px(theme.space.sm)
            .py(theme.space.xs)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .accessible(Accessible::new(AccessRole::Toolbar, "Toolbar"))
            .children(self.items)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// MultiSelect
// ---------------------------------------------------------------------------

/// A selectable option inside a [`MultiSelect`].
#[derive(Debug, Clone)]
pub struct MultiSelectOption<'a> {
    /// Display label.
    pub label: Cow<'a, str>,
    /// Whether this option is currently selected.
    pub selected: bool,
    /// Action dispatched when toggled.
    pub on_toggle: ActionId,
}

impl<'a> MultiSelectOption<'a> {
    /// Creates a new [`MultiSelectOption`].
    #[must_use]
    pub fn new(
        label: impl Into<Cow<'a, str>>,
        selected: bool,
        on_toggle: impl Into<Action>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            on_toggle: on_toggle.into().id(),
        }
    }
}

/// Multi-choice dropdown selector displaying selected chips in its trigger.
#[derive(Debug, Clone)]
pub struct MultiSelect<'a> {
    options: Vec<MultiSelectOption<'a>>,
    placeholder: Cow<'a, str>,
    open: bool,
    on_toggle_open: ActionId,
    width: f32,
}

impl<'a> MultiSelect<'a> {
    /// Creates a new [`MultiSelect`] with `options`.
    #[must_use]
    pub fn new(
        options: impl IntoIterator<Item = MultiSelectOption<'a>>,
        open: bool,
        on_toggle_open: impl Into<Action>,
    ) -> Self {
        Self {
            options: options.into_iter().collect(),
            placeholder: Cow::Borrowed("Select frameworks..."),
            open,
            on_toggle_open: on_toggle_open.into().id(),
            width: 300.0,
        }
    }

    /// Sets placeholder text when no options are selected.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets outer width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    /// Emits the multi-select into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        crate::auto::multi_select(
            arena,
            &mut self.options,
            &mut self.open,
            &mut self.on_toggle_open,
        );
        let a11y_label = self.placeholder.to_string();
        let c = &theme.colors;
        let selected_chips: Vec<NodeId> = self
            .options
            .iter()
            .filter(|o| o.selected)
            .map(|o| {
                div()
                    .row()
                    .px(6.0)
                    .py(2.0)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.sm)
                    .child(text_medium(arena, o.label.as_ref(), c.text, 11.0))
                    .build(arena)
            })
            .collect();

        let trigger_left = if selected_chips.is_empty() {
            text(
                arena,
                self.placeholder,
                c.text_muted,
                theme.type_scale.small,
            )
        } else {
            div()
                .row()
                .items_center()
                .gap(4.0)
                .children(selected_chips)
                .build(arena)
        };
        let chev = Icon::new(IconKind::ChevronDown)
            .size(12.0)
            .color(c.text_muted)
            .build(arena, theme);
        let trigger = div()
            .row()
            .w(self.width)
            .items_center()
            .justify_between()
            .px(theme.space.sm)
            .py(6.0)
            .bg(c.surface)
            .hover_bg(c.hover)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.md)
            .on_click(Action::from_id(self.on_toggle_open))
            .accessible(
                Accessible::new(AccessRole::ComboBox, a11y_label.clone()).expanded(self.open),
            )
            .children([trigger_left, chev])
            .build(arena);

        if !self.open {
            return trigger;
        }

        let menu_items: Vec<NodeId> = self
            .options
            .into_iter()
            .map(|o| {
                let mark = if o.selected {
                    Icon::new(IconKind::Check)
                        .size(12.0)
                        .color(c.accent)
                        .build(arena, theme)
                } else {
                    div().w(12.0).h(12.0).build(arena)
                };
                let opt_label = o.label.into_owned();
                let lbl = text(arena, &opt_label, c.text, theme.type_scale.small);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(theme.space.sm)
                    .px(theme.space.sm)
                    .py(6.0)
                    .hover_bg(c.hover)
                    .rounded(theme.radius.sm)
                    .on_click(Action::from_id(o.on_toggle))
                    .accessible(
                        Accessible::new(AccessRole::ListBoxOption, opt_label).selected(o.selected),
                    )
                    .children([mark, lbl])
                    .build(arena)
            })
            .collect();

        let dropdown = div()
            .col()
            .w(self.width)
            .gap(2.0)
            .p(4.0)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.md)
            .box_shadow(theme.shadow.md)
            .z_index(SELECT_Z_INDEX)
            .children(menu_items)
            .build(arena);

        div()
            .col()
            .gap(4.0)
            .accessible(Accessible::new(AccessRole::ComboBox, a11y_label).expanded(self.open))
            .children([trigger, dropdown])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Dropzone
// ---------------------------------------------------------------------------

/// File upload drop target card with icon emblem, hint text, and browse CTA button.
#[derive(Debug, Clone)]
pub struct Dropzone<'a> {
    title: Cow<'a, str>,
    subtitle: Cow<'a, str>,
    on_browse: ActionId,
}

impl<'a> Dropzone<'a> {
    /// Creates a new [`Dropzone`] card.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_browse: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            subtitle: Cow::Borrowed("PNG, JPG, WGSL, or JSON up to 25 MB"),
            on_browse: on_browse.into().id(),
        }
    }

    /// Sets the supported-formats hint below `title`.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// Emits the dropzone card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let emblem = div()
            .row()
            .w(40.0)
            .h(40.0)
            .items_center()
            .justify_center()
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.full)
            .child(
                Icon::new(IconKind::Plus)
                    .size(16.0)
                    .color(c.text_secondary)
                    .build(arena, theme),
            )
            .build(arena);
        let btn = Button::new("Browse Files")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_browse))
            .build(arena, theme);

        // Highlight while files dragged from the OS hover over the window.
        let (bg, border) = if arena.files_hovering {
            (c.accent.with_alpha(0.08), c.accent)
        } else {
            (c.surface, c.border_strong)
        };
        div()
            .col()
            .w_full()
            .items_center()
            .justify_center()
            .gap(theme.space.xs)
            .p(theme.space.xl)
            .bg(bg)
            .hover_bg(c.elevated)
            .border(BORDER_W, border)
            .rounded(theme.radius.lg)
            .on_click(Action::from_id(self.on_browse))
            .accessible(Accessible::new(AccessRole::Region, self.title.as_ref()))
            .children([
                emblem,
                text_semibold(arena, self.title, c.text, theme.type_scale.small),
                text(arena, self.subtitle, c.text_muted, theme.type_scale.caption),
                btn,
            ])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_primitives_should_build_cleanly() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let b1 = Button::new("Left").build(&mut arena, &t);
        let b2 = Button::new("Right").build(&mut arena, &t);
        let bg = ButtonGroup::new([b1, b2]).build(&mut arena, &t);
        assert_eq!(arena.nodes[bg].children.len(), 3);

        let chips = Chips::new([
            ChipItem::new("Rust", true)
                .on_click(Action::from_id(1))
                .on_remove(Action::from_id(2)),
            ChipItem::new("WGPU", false).on_click(Action::from_id(3)),
        ])
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[chips].children.len(), 2);

        let st = Status::new("All systems operational", StatusKind::Online).build(&mut arena, &t);
        assert!(arena.wants_continuous_frame);
        assert_eq!(arena.nodes[st].children.len(), 2);

        let tb = Toolbar::new([st]).build(&mut arena, &t);
        assert_eq!(arena.nodes[tb].children.len(), 1);

        let ms = MultiSelect::new(
            [
                MultiSelectOption::new("Metal", true, Action::from_id(4)),
                MultiSelectOption::new("Vulkan", false, Action::from_id(5)),
            ],
            true,
            Action::from_id(6),
        )
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[ms].children.len(), 2);

        let dz = Dropzone::new("Drop assets here", Action::from_id(7)).build(&mut arena, &t);
        assert_eq!(arena.nodes[dz].children.len(), 4);
    }

    #[test]
    fn dropzone_highlights_while_files_hover() {
        let t = EayTheme::dark();
        let mut idle = UiArena::default();
        let idle_dz = Dropzone::new("Drop here", Action::from_id(7)).build(&mut idle, &t);

        let mut hovering = UiArena::default();
        hovering.files_hovering = true;
        let hover_dz = Dropzone::new("Drop here", Action::from_id(7)).build(&mut hovering, &t);

        assert_ne!(
            idle.nodes[idle_dz].style.bg,
            hovering.nodes[hover_dz].style.bg
        );
    }
}
