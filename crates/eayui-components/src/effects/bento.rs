//! `BentoGrid`: responsive tile layout where items span several columns.

use eayui_core::{EayTheme, NodeId, Responsive, UiArena, div};

/// One tile inside a [`BentoGrid`].
#[derive(Debug, Clone, Copy)]
pub struct BentoItem {
    node: NodeId,
    span: usize,
    height: f32,
}

impl BentoItem {
    /// Wraps a pre-built `node` as a 1-column tile, 160px tall.
    #[must_use]
    pub const fn new(node: NodeId) -> Self {
        Self {
            node,
            span: 1,
            height: 160.0,
        }
    }

    /// Number of columns the tile covers (clamped to the grid's column count).
    #[must_use]
    pub const fn span(mut self, span: usize) -> Self {
        self.span = span;
        self
    }

    /// Tile height in logical pixels.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// Bento-box grid: tiles of different widths packed row by row. Column count
/// follows the viewport breakpoint, so a 4-column desktop bento collapses to
/// one column on phones and wide tiles shrink with it.
///
/// ```ignore
/// BentoGrid::new(Responsive::new(1).md(2).lg(4))
///     .item(BentoItem::new(hero).span(2).height(220.0))
///     .item(BentoItem::new(stat))
///     .build(arena, theme)
/// ```
#[derive(Debug, Clone)]
pub struct BentoGrid {
    columns: Responsive<usize>,
    items: Vec<BentoItem>,
    gap: Option<f32>,
}

impl BentoGrid {
    /// Creates an empty grid with per-breakpoint column counts.
    #[must_use]
    pub fn new(columns: impl Into<Responsive<usize>>) -> Self {
        Self {
            columns: columns.into(),
            items: Vec::new(),
            gap: None,
        }
    }

    /// Appends one tile.
    #[must_use]
    pub fn item(mut self, item: BentoItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends several tiles.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = BentoItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Gap between tiles (defaults to `theme.space.md`).
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Emits the grid into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let gap = self.gap.unwrap_or(theme.space.md);
        let cols = self.columns.get(arena).max(1);
        let cells: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|it| {
                let span = it.span.clamp(1, cols).min(u16::MAX as usize) as u16;
                div()
                    .col()
                    .col_span(span)
                    .h(it.height)
                    .min_w(0.0)
                    .child(it.node)
                    .build(arena)
            })
            .collect();
        div()
            .grid_cols(cols)
            .w_full()
            .gap(gap)
            .children(cells)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_spans_for(width: f32, spans: &[usize]) -> (usize, Vec<Option<u16>>) {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.viewport_width = width;
        let items: Vec<_> = spans
            .iter()
            .map(|&s| BentoItem::new(div().build(&mut arena)).span(s))
            .collect();
        let grid = BentoGrid::new(Responsive::new(1).lg(4))
            .items(items)
            .build(&mut arena, &theme);
        let cols = arena.nodes[grid].style.grid_template_columns.len();
        let item_spans = arena.nodes[grid]
            .children
            .iter()
            .map(|&c| arena.nodes[c].style.grid_column.span)
            .collect();
        (cols, item_spans)
    }

    #[test]
    fn tiles_should_use_grid_tracks_and_preserve_spans_on_desktop() {
        let (cols, spans) = grid_spans_for(1300.0, &[2, 1, 1, 3]);
        assert_eq!(cols, 4);
        assert_eq!(spans, vec![Some(2), Some(1), Some(1), Some(3)]);
    }

    #[test]
    fn spans_should_collapse_to_one_column_on_phones() {
        let (cols, spans) = grid_spans_for(390.0, &[2, 1, 3]);
        assert_eq!(cols, 1);
        assert_eq!(spans, vec![Some(1), Some(1), Some(1)]);
    }
}
