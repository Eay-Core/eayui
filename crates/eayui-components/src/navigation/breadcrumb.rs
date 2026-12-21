use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_medium, text_no_wrap,
};

use crate::{Icon, IconKind};

/// A single navigation segment in a [`Breadcrumb`] trail.
#[derive(Debug, Clone)]
pub struct BreadcrumbItem<'a> {
    /// Segment label.
    pub label: Cow<'a, str>,
    /// Optional click action ID (typically `None` for the current/final segment).
    pub on_click: Option<ActionId>,
}

impl<'a> BreadcrumbItem<'a> {
    /// Creates a non-interactive (current page) [`BreadcrumbItem`].
    #[must_use]
    pub fn current(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    /// Creates a clickable ancestor [`BreadcrumbItem`].
    #[must_use]
    pub fn link(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        let on_click = on_click.into().id();
        Self {
            label: label.into(),
            on_click: Some(on_click),
        }
    }
}

/// Per-instance style overrides for [`Breadcrumb`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BreadcrumbStyle {
    /// Override clickable link text colour.
    pub link_fg: Option<Rgba>,
    /// Override current/last segment text colour.
    pub current_fg: Option<Rgba>,
    /// Override separator glyph colour.
    pub separator_fg: Option<Rgba>,
    /// Override hover background colour for clickable segments.
    pub hover_bg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override horizontal gap between items and separators.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Breadcrumb`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBreadcrumbStyle {
    /// Clickable ancestor link text colour.
    pub link_fg: Rgba,
    /// Current/final segment text colour.
    pub current_fg: Rgba,
    /// Separator text colour.
    pub separator_fg: Rgba,
    /// Hover background colour for clickable segments.
    pub hover_bg: Rgba,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Gap between segments and separators.
    pub gap: f32,
}

/// Pure style-resolution function for [`Breadcrumb`].
#[must_use]
pub fn resolve_breadcrumb_style(
    theme: &EayTheme,
    overrides: BreadcrumbStyle,
) -> ResolvedBreadcrumbStyle {
    let c = &theme.colors;
    ResolvedBreadcrumbStyle {
        link_fg: overrides.link_fg.unwrap_or(c.text_muted),
        current_fg: overrides.current_fg.unwrap_or(c.text),
        separator_fg: overrides.separator_fg.unwrap_or(c.border_strong),
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.small),
        gap: overrides.gap.unwrap_or(theme.space.xs),
    }
}

/// Horizontal navigation trail with clickable segments and customizable separator.
#[derive(Debug, Clone)]
pub struct Breadcrumb<'a> {
    items: Vec<BreadcrumbItem<'a>>,
    separator: Cow<'a, str>,
    style: BreadcrumbStyle,
}

impl<'a> Breadcrumb<'a> {
    /// Creates a new [`Breadcrumb`] trail from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = BreadcrumbItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            separator: Cow::Borrowed("/"),
            style: BreadcrumbStyle::default(),
        }
    }

    /// Sets the separator string placed between segments (default `"/"`).
    #[must_use]
    pub fn separator(mut self, separator: impl Into<Cow<'a, str>>) -> Self {
        self.separator = separator.into();
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: BreadcrumbStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the breadcrumb trail into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_breadcrumb_style(theme, self.style);
        let count = self.items.len();
        let mut nodes = Vec::with_capacity(count.saturating_mul(2));

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx + 1 == count;
            let color = if is_last { s.current_fg } else { s.link_fg };
            let lbl = if is_last {
                text_medium(arena, item.label.as_ref(), color, s.font_size)
            } else {
                text(arena, item.label.as_ref(), color, s.font_size)
            };
            let lbl = text_no_wrap(arena, lbl);
            let a11y = Accessible::new(AccessRole::Link, item.label.as_ref()).current(is_last);

            let seg = if let Some(action) = item.on_click {
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .px(6.0)
                    .py(3.0)
                    .hover_bg(s.hover_bg)
                    .rounded(theme.radius.sm)
                    .on_click(Action::from_id(action))
                    .accessible(a11y)
                    .child(lbl)
                    .build(arena)
            } else {
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .px(6.0)
                    .py(3.0)
                    .accessible(a11y)
                    .child(lbl)
                    .build(arena)
            };
            nodes.push(seg);

            if !is_last {
                let sep_node = if self.separator.as_ref() == "/" {
                    Icon::new(IconKind::ChevronRight)
                        .size(11.0)
                        .color(s.separator_fg)
                        .build(arena, theme)
                } else {
                    let sep_lbl = text(arena, self.separator.as_ref(), s.separator_fg, s.font_size);
                    text_no_wrap(arena, sep_lbl)
                };
                nodes.push(sep_node);
            }
        }

        div()
            .row()
            .wrap()
            .items_center()
            .gap(s.gap)
            .accessible(Accessible::new(AccessRole::Navigation, "Breadcrumb"))
            .children(nodes)
            .build(arena)
    }
}
