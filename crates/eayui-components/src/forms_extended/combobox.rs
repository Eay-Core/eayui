//! Searchable autocomplete [`Combobox`] with smooth GPU spring animations,
//! multi-select chips, groups, custom item metadata, clear button, auto-highlight,
//! popup mode, input-group addons, invalid/disabled states, and RTL support.

use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena};

use crate::IconKind;

use super::combobox_render::render_combobox;

/// Reading and layout direction for [`Combobox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComboboxDirection {
    /// Left-to-right layout.
    #[default]
    Ltr,
    /// Right-to-left mirrored layout.
    Rtl,
}

/// A single filterable option in a [`Combobox`].
#[derive(Debug, Clone)]
pub struct ComboboxOption<'a> {
    /// Display label.
    pub label: Cow<'a, str>,
    /// Optional secondary description line (for rich/custom items).
    pub description: Option<Cow<'a, str>>,
    /// Optional group heading (`ComboboxGroup` / `ComboboxLabel`).
    pub group: Option<Cow<'a, str>>,
    /// Optional right-aligned metadata tag/badge (e.g. code, continent, shortcut).
    pub badge: Option<Cow<'a, str>>,
    /// Whether this option is non-interactive.
    pub disabled: bool,
    /// Action dispatched when selected.
    pub on_select: ActionId,
}

impl<'a> ComboboxOption<'a> {
    /// Creates a new [`ComboboxOption`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            description: None,
            group: None,
            badge: None,
            disabled: false,
            on_select: on_select.into().id(),
        }
    }

    /// Attaches a secondary description line rendered beneath the label.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Assigns this option to a named group (renders `ComboboxLabel` + `ComboboxSeparator`).
    #[must_use]
    pub fn group(mut self, group: impl Into<Cow<'a, str>>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Attaches a compact trailing badge/meta string (e.g. `"UTC-5"`, `"TS"`).
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks this individual option as disabled.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Filters `options` by case-insensitive substring match against `query`
/// (matching `label`, `description`, or `group`).
#[must_use]
pub fn filter_combobox_options<'a>(
    options: &'a [ComboboxOption<'a>],
    query: &str,
) -> Vec<(usize, &'a ComboboxOption<'a>)> {
    let q = query.trim().to_ascii_lowercase();
    options
        .iter()
        .enumerate()
        .filter(|(_, opt)| {
            if q.is_empty() {
                return true;
            }
            opt.label.to_ascii_lowercase().contains(&q)
                || opt
                    .description
                    .as_ref()
                    .is_some_and(|d| d.to_ascii_lowercase().contains(&q))
                || opt
                    .group
                    .as_ref()
                    .is_some_and(|g| g.to_ascii_lowercase().contains(&q))
        })
        .collect()
}

/// Per-instance style overrides for [`Combobox`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ComboboxStyle {
    /// Override trigger/menu background colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Combobox`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedComboboxStyle {
    /// Surface fill colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Combobox`].
#[must_use]
pub fn resolve_combobox_style(
    theme: &EayTheme,
    open: bool,
    overrides: ComboboxStyle,
) -> ResolvedComboboxStyle {
    let c = &theme.colors;
    ResolvedComboboxStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        border: overrides
            .border
            .unwrap_or(if open { c.focus_ring } else { c.border }),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Searchable autocomplete dropdown with smooth spring open/close animations,
/// multi-select chips, groups, custom items, clear button, auto-highlight,
/// popup trigger mode, input-group addons, invalid/disabled states, and RTL.
#[derive(Debug, Clone)]
pub struct Combobox<'a> {
    pub(super) options: Vec<ComboboxOption<'a>>,
    pub(super) selected: Option<usize>,
    pub(super) selected_indices: Vec<usize>,
    pub(super) multiple: bool,
    pub(super) query: Cow<'a, str>,
    pub(super) placeholder: Cow<'a, str>,
    pub(super) empty_message: Cow<'a, str>,
    pub(super) trigger_label: Option<Cow<'a, str>>,
    pub(super) open: bool,
    pub(super) focused: bool,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) error: Option<Cow<'a, str>>,
    pub(super) show_clear: bool,
    pub(super) auto_highlight: bool,
    pub(super) highlighted: Option<usize>,
    pub(super) popup: bool,
    pub(super) leading_icon: Option<IconKind>,
    pub(super) leading_addon: Option<Cow<'a, str>>,
    pub(super) direction: ComboboxDirection,
    pub(super) width: f32,
    pub(super) max_height: f32,
    pub(super) anim_id: Option<u64>,
    pub(super) on_toggle: Option<ActionId>,
    pub(super) on_input_click: Option<ActionId>,
    pub(super) field_id: Option<u64>,
    pub(super) auto_key: Option<u64>,
    pub(super) on_clear: Option<ActionId>,
    pub(super) on_remove_chip_base: Option<ActionId>,
    pub(super) on_dismiss: Option<ActionId>,
    pub(super) style: ComboboxStyle,
}

impl<'a> Combobox<'a> {
    /// Creates a new [`Combobox`] with `options`, `selected` index, and live `query`.
    #[must_use]
    pub fn new(
        options: impl IntoIterator<Item = ComboboxOption<'a>>,
        selected: Option<usize>,
        query: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            options: options.into_iter().collect(),
            selected,
            selected_indices: Vec::new(),
            multiple: false,
            query: query.into(),
            placeholder: Cow::Borrowed("Select a framework..."),
            empty_message: Cow::Borrowed("No items found."),
            trigger_label: None,
            open: false,
            focused: false,
            disabled: false,
            invalid: false,
            error: None,
            show_clear: false,
            auto_highlight: false,
            highlighted: None,
            popup: false,
            leading_icon: None,
            leading_addon: None,
            direction: ComboboxDirection::Ltr,
            width: 260.0,
            max_height: 260.0,
            anim_id: None,
            on_toggle: None,
            on_input_click: None,
            field_id: None,
            auto_key: None,
            on_clear: None,
            on_remove_chip_base: None,
            on_dismiss: None,
            style: ComboboxStyle::default(),
        }
    }

    /// Enables multi-select chips mode (`ComboboxChips` + `ComboboxChip`).
    #[must_use]
    pub const fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Sets the selected option indices for multi-select chips mode.
    #[must_use]
    pub fn selected_indices(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.selected_indices = indices.into_iter().collect();
        self.multiple = true;
        self
    }

    /// Sets the base action ID dispatched when removing a chip (`base + option_index`).
    #[must_use]
    pub fn on_remove_chip<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_remove_chip_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets placeholder text.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the empty state text shown when no options match (`ComboboxEmpty`).
    #[must_use]
    pub fn empty_message(mut self, msg: impl Into<Cow<'a, str>>) -> Self {
        self.empty_message = msg.into();
        self
    }

    /// Sets an explicit label for the button trigger in popup mode.
    #[must_use]
    pub fn trigger_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.trigger_label = Some(label.into());
        self
    }

    /// Sets the dropdown list maximum height in logical pixels (defaults to `260.0`).
    #[must_use]
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height.max(64.0);
        self
    }

    /// Sets whether the searchable menu is open.
    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Marks the search input as keyboard-focused (renders smooth caret + focus ring).
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Marks the combobox as disabled (muted, closed, and non-interactive).
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the combobox as invalid (`aria-invalid` destructive border and ring).
    #[must_use]
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Attaches an error message below the combobox and activates invalid styling.
    #[must_use]
    pub fn error(mut self, error: impl Into<Cow<'a, str>>) -> Self {
        self.error = Some(error.into());
        self.invalid = true;
        self
    }

    /// Displays an inline clear (`X`) button whenever a value or query is present.
    #[must_use]
    pub const fn show_clear(mut self, show_clear: bool) -> Self {
        self.show_clear = show_clear;
        self
    }

    /// Sets the action dispatched when clicking the clear button.
    #[must_use]
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.on_clear = Some(action.into().id());
        self.show_clear = true;
        self
    }

    /// Automatically highlights the first matching option while filtering.
    #[must_use]
    pub const fn auto_highlight(mut self, auto_highlight: bool) -> Self {
        self.auto_highlight = auto_highlight;
        self
    }

    /// Sets the explicitly highlighted filtered-row index (for keyboard arrows).
    #[must_use]
    pub const fn highlighted(mut self, idx: Option<usize>) -> Self {
        self.highlighted = idx;
        self
    }

    /// Enables popup mode: a button trigger opens a floating panel with embedded search input.
    #[must_use]
    pub const fn popup(mut self, popup: bool) -> Self {
        self.popup = popup;
        self
    }

    /// Renders a leading GPU icon addon inside the combobox input (`InputGroupAddon`).
    #[must_use]
    pub const fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Renders a leading text addon inside the combobox input (`InputGroupAddon`).
    #[must_use]
    pub fn leading_addon(mut self, text: impl Into<Cow<'a, str>>) -> Self {
        self.leading_addon = Some(text.into());
        self
    }

    /// Sets reading and layout direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: ComboboxDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    /// Sets an explicit animation key for GPU spring interpolation.
    #[must_use]
    pub const fn anim_id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
        self
    }

    /// Sets trigger toggle action.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Sets action dispatched when clicking directly into the search input field.
    #[must_use]
    pub fn on_input_click(mut self, action: impl Into<Action>) -> Self {
        self.on_input_click = Some(action.into().id());
        self
    }

    /// Makes the search input a built-in controlled text field (`UiArena::text_field`):
    /// the arena edits the query and reports edits via `EayApp::on_field_change`.
    /// The [`on_input_click`](Self::on_input_click) action still runs on focus.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Sets backdrop scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub const fn style(mut self, style: ComboboxStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the smoothly spring-animated combobox into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if self.field_id.is_some() && !self.disabled {
            self.auto_key = crate::text_input::field_text(
                arena,
                self.field_id,
                &mut self.on_input_click,
                &mut self.query,
                &mut self.focused,
                [None, None],
                Some(|c: char| c != '\n'),
            );
        }
        let a11y = eayui_core::Accessible::new(
            eayui_core::AccessRole::ComboBox,
            self.placeholder.as_ref(),
        )
        .value(self.query.as_ref())
        .expanded(self.open)
        .disabled(self.disabled);
        // Escape closes an open popup without app key handling (#191).
        if self.open
            && !self.disabled
            && let Some(dismiss) = self.on_dismiss.or(self.on_toggle)
        {
            arena.set_modal_dismiss(Action::from_id(dismiss));
        }
        let node = render_combobox(self, arena, theme);
        arena.set_accessible(node, a11y);
        node
    }
}
