//! Searchable autocomplete [`Combobox`].

use crate::{BORDER_W, FOCUS_RING_W, SELECT_Z_INDEX};
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};
use std::borrow::Cow;

// ---------------------------------------------------------------------------
// Combobox
// ---------------------------------------------------------------------------

/// A single filterable option in a [`Combobox`].
#[derive(Debug, Clone)]
pub struct ComboboxOption<'a> {
    /// Display label.
    pub label: Cow<'a, str>,
    /// Action dispatched when selected.
    pub on_select: ActionId,
}

impl<'a> ComboboxOption<'a> {
    /// Creates a new [`ComboboxOption`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: ActionId) -> Self {
        Self {
            label: label.into(),
            on_select,
        }
    }
}

/// Filters `options` by case-insensitive substring match against `query`.
#[must_use]
pub fn filter_combobox_options<'a>(
    options: &'a [ComboboxOption<'a>],
    query: &str,
) -> Vec<(usize, &'a ComboboxOption<'a>)> {
    let q = query.trim().to_ascii_lowercase();
    options
        .iter()
        .enumerate()
        .filter(|(_, opt)| q.is_empty() || opt.label.to_ascii_lowercase().contains(&q))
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

/// Searchable autocomplete dropdown combining filter query display + z-layered option menu.
#[derive(Debug, Clone)]
pub struct Combobox<'a> {
    options: Vec<ComboboxOption<'a>>,
    selected: Option<usize>,
    query: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    open: bool,
    width: f32,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
    style: ComboboxStyle,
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
            query: query.into(),
            placeholder: Cow::Borrowed("Search framework..."),
            open: false,
            width: 240.0,
            on_toggle: None,
            on_dismiss: None,
            style: ComboboxStyle::default(),
        }
    }

    /// Sets placeholder text.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets whether the searchable menu is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(140.0);
        self
    }

    /// Sets trigger toggle action.
    #[must_use]
    pub fn on_toggle(mut self, action: ActionId) -> Self {
        self.on_toggle = Some(action);
        self
    }

    /// Sets backdrop scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ComboboxStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the combobox into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_combobox_style(theme, self.open, self.style);
        let c = &theme.colors;
        let trigger_label = self
            .selected
            .and_then(|i| self.options.get(i))
            .map(|o| o.label.as_ref())
            .unwrap_or(self.placeholder.as_ref());
        let trigger_fg = if self.selected.is_some() {
            c.text
        } else {
            c.text_muted
        };

        let mut trigger = div()
            .row()
            .w(self.width)
            .items_center()
            .justify_between()
            .px(theme.space.md)
            .py(theme.space.sm)
            .bg(s.bg)
            .hover_bg(c.hover)
            .border(if self.open { FOCUS_RING_W } else { BORDER_W }, s.border)
            .rounded(s.radius)
            .children([
                text(arena, trigger_label, trigger_fg, theme.type_scale.body),
                text(
                    arena,
                    if self.open { "^" } else { "v" },
                    c.text_muted,
                    theme.type_scale.caption,
                ),
            ]);
        if let Some(act) = self.on_toggle {
            trigger = trigger.on_click(act);
        }
        let trigger_node = trigger.build(arena);

        let mut children = vec![trigger_node];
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
            let filtered = filter_combobox_options(&self.options, self.query.as_ref());
            let mut rows = Vec::with_capacity(filtered.len() + 2);
            let search_bar = div()
                .row()
                .w_full()
                .px(theme.space.sm)
                .py(theme.space.xs)
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .child(text(
                    arena,
                    if self.query.is_empty() {
                        self.placeholder.as_ref()
                    } else {
                        self.query.as_ref()
                    },
                    if self.query.is_empty() {
                        c.text_muted
                    } else {
                        c.text
                    },
                    theme.type_scale.small,
                ))
                .build(arena);
            rows.push(search_bar);

            if filtered.is_empty() {
                rows.push(
                    div()
                        .p(theme.space.sm)
                        .child(text(
                            arena,
                            "No results found.",
                            c.text_muted,
                            theme.type_scale.small,
                        ))
                        .build(arena),
                );
            } else {
                for (orig_idx, opt) in filtered {
                    let is_sel = self.selected == Some(orig_idx);
                    let row = div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(theme.space.xs)
                        .px(theme.space.sm)
                        .py(theme.space.xs)
                        .bg(if is_sel { c.hover } else { s.bg })
                        .hover_bg(c.hover)
                        .rounded(theme.radius.sm)
                        .on_click(opt.on_select)
                        .children([
                            text(
                                arena,
                                if is_sel { "*" } else { " " },
                                c.accent,
                                theme.type_scale.small,
                            ),
                            text(arena, opt.label.as_ref(), c.text, theme.type_scale.small),
                        ])
                        .build(arena);
                    rows.push(row);
                }
            }

            let menu = div()
                .col()
                .w(self.width)
                .gap(2.0)
                .p(theme.space.xs)
                .bg(s.bg)
                .border(BORDER_W, c.border_strong)
                .rounded(s.radius)
                .z_index(SELECT_Z_INDEX + 1)
                .children(rows)
                .build(arena);
            children.push(menu);
        }

        div()
            .col()
            .gap(theme.space.xs)
            .children(children)
            .build(arena)
    }
}
