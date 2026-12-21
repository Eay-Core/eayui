//! CSS Grid track sizing and item placement primitives for [`DivBuilder`] and `ui!`.

use super::DivBuilder;

/// Sizing function for a single CSS Grid column or row track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridTrack {
    /// Fixed logical-pixel track size (e.g. `GridTrack::px(240.0)`).
    Px(f32),
    /// Fractional share of remaining space (e.g. `GridTrack::fr(1.0)`).
    Fr(f32),
    /// Content-sized automatic track (`auto`).
    Auto,
}

impl GridTrack {
    /// Fixed logical-pixel track.
    #[must_use]
    pub const fn px(px: f32) -> Self {
        Self::Px(px)
    }

    /// Fractional (`fr`) track.
    #[must_use]
    pub const fn fr(weight: f32) -> Self {
        Self::Fr(weight)
    }

    /// Automatic content-sized track.
    #[must_use]
    pub const fn auto() -> Self {
        Self::Auto
    }

    /// Returns `count` equal `1fr` tracks.
    #[must_use]
    pub fn repeat_fr(count: usize) -> Vec<Self> {
        vec![Self::Fr(1.0); count]
    }
}

/// Placement of a grid item along one axis (columns or rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GridPlacement {
    /// Optional 1-based CSS grid line index (negative counts from the end).
    pub start: Option<i16>,
    /// Optional number of tracks to span (e.g. `Some(2)` for `span 2`).
    pub span: Option<u16>,
}

impl GridPlacement {
    /// Automatic placement (default).
    #[must_use]
    pub const fn auto() -> Self {
        Self {
            start: None,
            span: None,
        }
    }

    /// Explicit 1-based start line.
    #[must_use]
    pub const fn line(start: i16) -> Self {
        Self {
            start: Some(start),
            span: None,
        }
    }

    /// Span `count` tracks starting from auto-placed position.
    #[must_use]
    pub const fn span(count: u16) -> Self {
        Self {
            start: None,
            span: Some(count),
        }
    }

    /// Explicit 1-based start line spanning `count` tracks.
    #[must_use]
    pub const fn line_span(start: i16, count: u16) -> Self {
        Self {
            start: Some(start),
            span: Some(count),
        }
    }
}

impl DivBuilder {
    /// Enables CSS Grid layout with explicit column tracks.
    #[must_use]
    pub fn grid_columns(mut self, tracks: impl IntoIterator<Item = GridTrack>) -> Self {
        self.style.grid_template_columns = tracks.into_iter().collect();
        self
    }

    /// Enables CSS Grid layout with `count` equal `1fr` columns.
    #[must_use]
    pub fn grid_cols(mut self, count: usize) -> Self {
        self.style.grid_template_columns = GridTrack::repeat_fr(count.max(1));
        self
    }

    /// Sets explicit CSS Grid row tracks (enables CSS Grid layout if not already set).
    #[must_use]
    pub fn grid_rows(mut self, tracks: impl IntoIterator<Item = GridTrack>) -> Self {
        self.style.grid_template_rows = tracks.into_iter().collect();
        self
    }

    /// Sets the horizontal gap between grid/flex columns (overrides `gap` on the X axis).
    #[must_use]
    pub fn column_gap(mut self, gap: f32) -> Self {
        self.style.grid_column_gap = Some(gap);
        self
    }

    /// Sets the vertical gap between grid/flex rows (overrides `gap` on the Y axis).
    #[must_use]
    pub fn row_gap(mut self, gap: f32) -> Self {
        self.style.grid_row_gap = Some(gap);
        self
    }

    /// Spans `span` columns inside a CSS Grid parent.
    #[must_use]
    pub fn col_span(mut self, span: u16) -> Self {
        self.style.grid_column.span = Some(span.max(1));
        self
    }

    /// Spans `span` rows inside a CSS Grid parent.
    #[must_use]
    pub fn row_span(mut self, span: u16) -> Self {
        self.style.grid_row.span = Some(span.max(1));
        self
    }

    /// Sets explicit column placement (`start` line and/or `span`) inside a CSS Grid parent.
    #[must_use]
    pub fn grid_column(mut self, placement: GridPlacement) -> Self {
        self.style.grid_column = placement;
        self
    }

    /// Sets explicit row placement (`start` line and/or `span`) inside a CSS Grid parent.
    #[must_use]
    pub fn grid_row(mut self, placement: GridPlacement) -> Self {
        self.style.grid_row = placement;
        self
    }
}
