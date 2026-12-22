use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::BORDER_W;

/// Largest supported column count for [`DescriptionList`].
pub const DESCRIPTION_MAX_COLUMNS: usize = 4;

/// Width reserved for labels when they sit beside their value.
const LABEL_BESIDE_W: f32 = 120.0;

/// Per-instance style overrides for [`DescriptionList`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DescriptionListStyle {
    /// Override the label colour (default `text_muted`).
    pub label: Option<Rgba>,
    /// Override the value colour (default `text`).
    pub value: Option<Rgba>,
    /// Override the row and outline border colour (default `border`).
    pub border: Option<Rgba>,
    /// Override the outline corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`DescriptionList`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedDescriptionListStyle {
    /// Label colour.
    pub label: Rgba,
    /// Value colour.
    pub value: Rgba,
    /// Border colour for the outline and row separators.
    pub border: Rgba,
    /// Outline corner radius in logical pixels.
    pub radius: f32,
    /// Label font size.
    pub label_size: f32,
    /// Value font size.
    pub value_size: f32,
    /// Padding inside each cell.
    pub cell_pad: f32,
    /// Gap between rows when the list is not bordered.
    pub row_gap: f32,
}

/// Pure style resolution for [`DescriptionList`]. `compact` selects the smaller type and padding.
#[must_use]
pub fn resolve_description_list_style(
    theme: &EayTheme,
    compact: bool,
    overrides: DescriptionListStyle,
) -> ResolvedDescriptionListStyle {
    let c = &theme.colors;
    ResolvedDescriptionListStyle {
        label: overrides.label.unwrap_or(c.text_muted),
        value: overrides.value.unwrap_or(c.text),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        label_size: if compact {
            theme.type_scale.caption
        } else {
            theme.type_scale.small
        },
        value_size: if compact {
            theme.type_scale.small
        } else {
            theme.type_scale.body
        },
        cell_pad: if compact {
            theme.space.sm
        } else {
            theme.space.md
        },
        row_gap: if compact {
            theme.space.sm
        } else {
            theme.space.md
        },
    }
}

/// The value half of a [`DescriptionItem`].
#[derive(Debug, Clone)]
pub enum DescriptionValue<'a> {
    /// Plain text.
    Text(Cow<'a, str>),
    /// Any node already built in the same arena (badges, links, buttons).
    Node(NodeId),
    /// No value; the list shows its placeholder instead.
    Missing,
}

/// One label and value pair in a [`DescriptionList`].
#[derive(Debug, Clone)]
pub struct DescriptionItem<'a> {
    label: Cow<'a, str>,
    value: DescriptionValue<'a>,
    span: usize,
}

impl<'a> DescriptionItem<'a> {
    /// Creates an item whose value is text.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            value: DescriptionValue::Text(value.into()),
            span: 1,
        }
    }

    /// Creates an item with no value; the list's placeholder is shown instead.
    #[must_use]
    pub fn missing(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            value: DescriptionValue::Missing,
            span: 1,
        }
    }

    /// Creates an item whose value is an existing node.
    #[must_use]
    pub fn node(label: impl Into<Cow<'a, str>>, node: NodeId) -> Self {
        Self {
            label: label.into(),
            value: DescriptionValue::Node(node),
            span: 1,
        }
    }

    /// Makes the item span `columns` grid columns (clamped to `1..=4`).
    #[must_use]
    pub fn span(mut self, columns: usize) -> Self {
        self.span = columns.clamp(1, DESCRIPTION_MAX_COLUMNS);
        self
    }
}

/// Read-only label and value pairs for detail pages (orders, profiles, specs).
///
/// Items flow into up to four columns and an item can span several. On a compact window
/// (`arena.is_compact()`) the list drops to one column. Labels sit above values by default;
/// use [`Self::labels_beside`] for a fixed-width label column.
#[derive(Debug, Clone)]
pub struct DescriptionList<'a> {
    items: Vec<DescriptionItem<'a>>,
    columns: usize,
    placeholder: Cow<'a, str>,
    labels_beside: bool,
    bordered: bool,
    compact: bool,
    style: DescriptionListStyle,
}

impl<'a> DescriptionList<'a> {
    /// Creates a list from `items`, with two columns and labels above values.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = DescriptionItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            columns: 2,
            placeholder: Cow::Borrowed("—"),
            labels_beside: false,
            bordered: false,
            compact: false,
            style: DescriptionListStyle::default(),
        }
    }

    /// Sets the number of columns (clamped to `1..=4`).
    #[must_use]
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.clamp(1, DESCRIPTION_MAX_COLUMNS);
        self
    }

    /// Sets the text shown for items with no value (default `"—"`).
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Puts each label beside its value in a fixed-width column instead of above it.
    #[must_use]
    pub fn labels_beside(mut self, beside: bool) -> Self {
        self.labels_beside = beside;
        self
    }

    /// Draws an outline and separators between rows.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Uses smaller type and tighter padding.
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: DescriptionListStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the list into `arena` and returns its root node.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_description_list_style(theme, self.compact, self.style);
        let cols = if arena.is_compact() { 1 } else { self.columns };

        let mut rows: Vec<Vec<NodeId>> = Vec::new();
        let mut current: Vec<NodeId> = Vec::new();
        let mut used = 0;
        for item in self.items {
            let span = item.span.min(cols);
            if used + span > cols && !current.is_empty() {
                rows.push(std::mem::take(&mut current));
                used = 0;
            }
            used += span;
            current.push(build_cell(
                arena,
                theme,
                &s,
                &self.placeholder,
                self.labels_beside,
                item,
                span,
            ));
        }
        if !current.is_empty() {
            rows.push(current);
        }

        let row_nodes: Vec<NodeId> = rows
            .into_iter()
            .enumerate()
            .map(|(i, cells)| {
                let mut row = div().row().w_full().gap(theme.space.md);
                if self.bordered && i > 0 {
                    row = row.border_top(BORDER_W, s.border);
                }
                row.children(cells).build(arena)
            })
            .collect();

        let gap = if self.bordered { 0.0 } else { s.row_gap };
        let mut root = div().col().w_full().min_w(0.0).gap(gap).children(row_nodes);
        if self.bordered {
            root = root.border(BORDER_W, s.border).rounded(s.radius);
        }
        root.build(arena)
    }
}

fn build_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedDescriptionListStyle,
    placeholder: &str,
    beside: bool,
    item: DescriptionItem<'_>,
    span: usize,
) -> NodeId {
    let label = text(arena, item.label.to_string(), s.label, s.label_size);
    let value = match item.value {
        DescriptionValue::Text(t) => text(arena, t.to_string(), s.value, s.value_size),
        DescriptionValue::Node(node) => node,
        DescriptionValue::Missing => text(
            arena,
            placeholder.to_string(),
            theme.colors.text_muted,
            s.value_size,
        ),
    };
    let value_wrap = div().col().grow(1.0).min_w(0.0).child(value).build(arena);

    let cell = if beside {
        let label_wrap = div().w(LABEL_BESIDE_W).shrink_0().child(label).build(arena);
        div()
            .row()
            .items_start()
            .gap(theme.space.md)
            .children([label_wrap, value_wrap])
    } else {
        div().col().gap(2.0).children([label, value_wrap])
    };
    cell.grow(span as f32)
        .basis_0()
        .min_w(0.0)
        .p(s.cell_pad)
        .build(arena)
}
