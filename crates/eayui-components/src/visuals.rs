//! Visual and data-chart components: [`Carousel`] and [`Chart`].

use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};

pub use crate::chart::{
    Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChartStyle, ResolvedChartStyle,
    compute_y_ticks, format_chart_value, interpolate_wave_samples, normalize_chart_heights,
    resolve_chart_style,
};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_slide_index_should_wrap_both_directions() {
        assert_eq!(wrap_slide_index(0, -1, 3), 2);
        assert_eq!(wrap_slide_index(2, 1, 3), 0);
        assert_eq!(wrap_slide_index(1, 1, 3), 2);
    }
}
