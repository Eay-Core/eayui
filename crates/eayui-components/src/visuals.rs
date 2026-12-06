//! Visual and data-chart components: [`Carousel`] and [`Chart`].

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};

// ---------------------------------------------------------------------------
// Carousel
// ---------------------------------------------------------------------------

/// Wraps a slide index delta (`-1` or `+1`) cleanly within `0..count`.
#[must_use]
pub fn wrap_slide_index(current: usize, delta: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let c = count as isize;
    ((current as isize + delta).rem_euclid(c)) as usize
}

/// Horizontal slide viewer with Previous/Next buttons and dot pagination indicators.
#[derive(Debug, Clone)]
pub struct Carousel {
    slides: Vec<NodeId>,
    active: usize,
    width: f32,
    height: f32,
    on_prev: ActionId,
    on_next: ActionId,
}

impl Carousel {
    /// Creates a new [`Carousel`] displaying `slides[active]`.
    #[must_use]
    pub fn new(
        slides: impl IntoIterator<Item = NodeId>,
        active: usize,
        on_prev: ActionId,
        on_next: ActionId,
    ) -> Self {
        Self {
            slides: slides.into_iter().collect(),
            active,
            width: 340.0,
            height: 150.0,
            on_prev,
            on_next,
        }
    }

    /// Sets viewport dimensions in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(120.0);
        self.height = height.max(80.0);
        self
    }

    /// Emits the carousel into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let count = self.slides.len();
        let active_idx = if count == 0 { 0 } else { self.active % count };

        let prev_btn = Button::new("<")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(self.on_prev)
            .build(arena, theme);
        let next_btn = Button::new(">")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(self.on_next)
            .build(arena, theme);

        let mut frame = div()
            .col()
            .w(self.width)
            .h(self.height)
            .items_center()
            .justify_center()
            .p(theme.space.lg)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg);
        if let Some(&slide) = self.slides.get(active_idx) {
            frame = frame.child(slide);
        }
        let stage = frame.build(arena);

        let main_row = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([prev_btn, stage, next_btn])
            .build(arena);

        let dots: Vec<NodeId> = (0..count)
            .map(|i| {
                div()
                    .w(if i == active_idx { 16.0 } else { 6.0 })
                    .h(6.0)
                    .bg(if i == active_idx {
                        c.accent
                    } else {
                        c.border_strong
                    })
                    .rounded(theme.radius.full)
                    .build(arena)
            })
            .collect();
        let dot_row = div()
            .row()
            .items_center()
            .justify_center()
            .gap(theme.space.xs)
            .children(dots)
            .build(arena);

        div()
            .col()
            .items_center()
            .gap(theme.space.sm)
            .children([main_row, dot_row])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Chart
// ---------------------------------------------------------------------------

/// Visual style of a [`Chart`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartKind {
    /// Vertical rounded bars aligned to the baseline.
    #[default]
    Bar,
    /// Dot-capped lollipop/sparkline stems.
    Sparkline,
    /// Connected line-trend dots with subtle shaded area wash.
    Line,
}

/// A single labeled numeric data point for [`Chart`].
#[derive(Debug, Clone)]
pub struct ChartPoint<'a> {
    /// X-axis category label (e.g. `"Jan"`).
    pub label: Cow<'a, str>,
    /// Numeric value (`>= 0.0`).
    pub value: f32,
}

impl<'a> ChartPoint<'a> {
    /// Creates a new [`ChartPoint`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: value.max(0.0),
        }
    }
}

/// Normalizes `points` values into bar pixel heights within `[4.0, max_height]`.
#[must_use]
pub fn normalize_chart_heights(points: &[ChartPoint<'_>], max_height: f32) -> Vec<f32> {
    let peak = points
        .iter()
        .map(|p| p.value)
        .fold(0.0_f32, f32::max);
    let h = max_height.max(8.0);
    if peak <= f32::EPSILON {
        return vec![4.0; points.len()];
    }
    points
        .iter()
        .map(|p| ((p.value / peak) * h).max(4.0))
        .collect()
}

/// Pure-GPU bar or sparkline [`Chart`] rendered with SDF rectangles.
#[derive(Debug, Clone)]
pub struct Chart<'a> {
    points: Vec<ChartPoint<'a>>,
    kind: ChartKind,
    width: f32,
    height: f32,
    bar_color: Option<Rgba>,
    title: Option<Cow<'a, str>>,
}

impl<'a> Chart<'a> {
    /// Creates a new bar [`Chart`] from `points`.
    #[must_use]
    pub fn new(points: impl IntoIterator<Item = ChartPoint<'a>>) -> Self {
        Self {
            points: points.into_iter().collect(),
            kind: ChartKind::Bar,
            width: 360.0,
            height: 120.0,
            bar_color: None,
            title: None,
        }
    }

    /// Sets the chart kind (`Bar` or `Sparkline`).
    #[must_use]
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets dimensions in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(120.0);
        self.height = height.max(48.0);
        self
    }

    /// Sets an optional title above the chart.
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Overrides the bar/accent colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.bar_color = Some(color);
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fill = self.bar_color.unwrap_or(c.accent);
        let heights = normalize_chart_heights(&self.points, self.height);

        let cols: Vec<NodeId> = self
            .points
            .iter()
            .zip(heights)
            .map(|(pt, h)| {
                let visual = match self.kind {
                    ChartKind::Bar => div()
                        .w_full()
                        .h(h)
                        .bg(fill)
                        .rounded(theme.radius.sm)
                        .build(arena),
                    ChartKind::Sparkline => {
                        let dot = div()
                            .w(7.0)
                            .h(7.0)
                            .bg(fill)
                            .rounded(theme.radius.full)
                            .build(arena);
                        let stem = div()
                            .w(2.0)
                            .h((h - 7.0).max(2.0))
                            .bg(c.border_strong)
                            .build(arena);
                        div()
                            .col()
                            .items_center()
                            .gap(2.0)
                            .children([dot, stem])
                            .build(arena)
                    }
                    ChartKind::Line => {
                        let cap = div()
                            .w_full()
                            .h(2.0)
                            .bg(fill)
                            .rounded(1.0)
                            .build(arena);
                        let dot = div()
                            .w(6.0)
                            .h(6.0)
                            .bg(fill)
                            .rounded(theme.radius.full)
                            .build(arena);
                        let area = div()
                            .w_full()
                            .h((h - 6.0).max(2.0))
                            .bg(fill.with_alpha(0.14))
                            .rounded(2.0)
                            .build(arena);
                        div()
                            .col()
                            .w_full()
                            .items_center()
                            .children([dot, cap, area])
                            .build(arena)
                    }
                };
                let lbl = text(arena, pt.label.as_ref(), c.text_muted, theme.type_scale.caption);
                div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .gap(theme.space.xs)
                    .children([visual, lbl])
                    .build(arena)
            })
            .collect();

        let plot = div()
            .row()
            .w(self.width)
            .items_end()
            .gap(theme.space.sm)
            .children(cols)
            .build(arena);

        let mut wrapper_children = Vec::new();
        if let Some(ttl) = self.title {
            wrapper_children.push(text_medium(arena, ttl, c.text, theme.type_scale.small));
        }
        wrapper_children.push(plot);

        div()
            .col()
            .gap(theme.space.sm)
            .p(theme.space.md)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg)
            .children(wrapper_children)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_slide_index_should_wrap_both_directions() {
        assert_eq!(wrap_slide_index(0, -1, 3), 2);
        assert_eq!(wrap_slide_index(2, 1, 3), 0);
        assert_eq!(wrap_slide_index(1, 1, 3), 2);
    }

    #[test]
    fn normalize_chart_heights_should_scale_relative_to_peak() {
        let pts = [ChartPoint::new("A", 50.0), ChartPoint::new("B", 100.0)];
        let h = normalize_chart_heights(&pts, 100.0);
        assert!((h[0] - 50.0).abs() < 1e-3);
        assert!((h[1] - 100.0).abs() < 1e-3);
    }
}
