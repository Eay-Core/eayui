use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

use crate::BORDER_W;

/// Visual indicator style inside [`ChartTooltip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartTooltipIndicator {
    /// Square/circle coloured dot indicator (default).
    #[default]
    Dot,
    /// Tall vertical 2px solid coloured line indicator.
    Line,
    /// Tall vertical dashed coloured bar indicator.
    Dashed,
    /// No coloured indicator swatch.
    None,
}

/// A single row displayed inside a [`ChartTooltip`].
#[derive(Debug, Clone)]
pub struct ChartTooltipEntry<'a> {
    /// Series or metric label (e.g. `"Desktop"`, `"Running"`).
    pub label: Cow<'a, str>,
    /// Formatted numeric string (e.g. `"450"`, `"186 kcal"`).
    pub value: Cow<'a, str>,
    /// Indicator swatch colour.
    pub color: Rgba,
}

impl<'a> ChartTooltipEntry<'a> {
    /// Creates a new [`ChartTooltipEntry`].
    #[must_use]
    pub fn new(
        label: impl Into<Cow<'a, str>>,
        value: impl Into<Cow<'a, str>>,
        color: Rgba,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            color,
        }
    }
}

/// Composable shadcn-style floating [`ChartTooltip`] supporting `Dot`, `Line`,
/// `Dashed`, and `None` indicators, optional header label, and summary total row.
#[derive(Debug, Clone)]
pub struct ChartTooltip<'a> {
    heading: Option<Cow<'a, str>>,
    entries: Vec<ChartTooltipEntry<'a>>,
    indicator: ChartTooltipIndicator,
    hide_label: bool,
    hide_indicator: bool,
    total: Option<(Cow<'a, str>, Cow<'a, str>)>,
    width: f32,
}

impl<'a> ChartTooltip<'a> {
    /// Creates a new [`ChartTooltip`] with the given `entries`.
    #[must_use]
    pub fn new(entries: impl IntoIterator<Item = ChartTooltipEntry<'a>>) -> Self {
        Self {
            heading: None,
            entries: entries.into_iter().collect(),
            indicator: ChartTooltipIndicator::Dot,
            hide_label: false,
            hide_indicator: false,
            total: None,
            width: 172.0,
        }
    }

    /// Sets the top category/date heading label.
    #[must_use]
    pub fn heading(mut self, heading: impl Into<Cow<'a, str>>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    /// Sets the indicator visual style (`Dot`, `Line`, `Dashed`, `None`).
    #[must_use]
    pub fn indicator(mut self, indicator: ChartTooltipIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Hides the top heading label (`hideLabel`).
    #[must_use]
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    /// Hides the coloured series indicator (`hideIndicator`).
    #[must_use]
    pub fn hide_indicator(mut self, hide: bool) -> Self {
        self.hide_indicator = hide;
        self
    }

    /// Appends a separated summary total row at the bottom of the tooltip.
    #[must_use]
    pub fn total(mut self, label: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        self.total = Some((label.into(), value.into()));
        self
    }

    /// Sets minimum tooltip width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Emits the styled [`ChartTooltip`] card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut children = Vec::new();
        if !self.hide_label
            && let Some(ref h) = self.heading
        {
            children.push(text_medium(arena, h.as_ref(), c.text, 11.5));
        }

        let show_ind = !self.hide_indicator && self.indicator != ChartTooltipIndicator::None;
        for entry in &self.entries {
            let mut left_parts = Vec::new();
            if show_ind {
                let ind = match self.indicator {
                    ChartTooltipIndicator::Dot => div()
                        .w(8.0)
                        .h(8.0)
                        .bg(entry.color)
                        .rounded(2.0)
                        .shrink_0()
                        .build(arena),
                    ChartTooltipIndicator::Line => div()
                        .w(3.0)
                        .h(12.0)
                        .bg(entry.color)
                        .rounded(1.5)
                        .shrink_0()
                        .build(arena),
                    ChartTooltipIndicator::Dashed => div()
                        .col()
                        .w(3.0)
                        .h(12.0)
                        .justify_between()
                        .shrink_0()
                        .children([
                            div()
                                .w(3.0)
                                .h(4.5)
                                .bg(entry.color)
                                .rounded(1.0)
                                .build(arena),
                            div()
                                .w(3.0)
                                .h(4.5)
                                .bg(entry.color)
                                .rounded(1.0)
                                .build(arena),
                        ])
                        .build(arena),
                    ChartTooltipIndicator::None => div().build(arena),
                };
                left_parts.push(ind);
            }
            left_parts.push(text(arena, entry.label.as_ref(), c.text_muted, 11.0));
            let left = div()
                .row()
                .items_center()
                .gap(6.0)
                .children(left_parts)
                .build(arena);
            let val = text_mono(arena, entry.value.as_ref(), c.text, 11.0);
            children.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .children([left, val])
                    .build(arena),
            );
        }

        if let Some((t_lbl, t_val)) = self.total {
            children.push(div().w_full().h(1.0).bg(c.border).build(arena));
            children.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .children([
                        text_medium(arena, t_lbl.as_ref(), c.text, 11.0),
                        text_mono(arena, t_val.as_ref(), c.text, 11.0),
                    ])
                    .build(arena),
            );
        }

        div()
            .col()
            .min_w(self.width)
            .gap(5.0)
            .px(10.0)
            .py(8.0)
            .bg(c.elevated)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.md)
            .box_shadow(theme.shadow.md)
            .children(children)
            .build(arena)
    }
}
