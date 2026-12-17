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
        // grow = span and basis = (span - 1) * gap keep a span-2 tile exactly as
        // wide as two span-1 tiles plus the gap between them.
        let cell = |arena: &mut UiArena, span: usize, node: Option<(NodeId, f32)>| {
            let b = div()
                .col()
                .grow(span as f32)
                .basis((span - 1) as f32 * gap)
                .min_w(0.0);
            match node {
                Some((n, h)) => b.h(h).child(n),
                None => b,
            }
            .build(arena)
        };

        let mut rows = Vec::new();
        let mut row: Vec<NodeId> = Vec::new();
        let mut used = 0;
        for it in self.items {
            let span = it.span.clamp(1, cols);
            if used + span > cols {
                if used < cols {
                    row.push(cell(arena, cols - used, None));
                }
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push(cell(arena, span, Some((it.node, it.height))));
            used += span;
        }
        if !row.is_empty() {
            if used < cols {
                row.push(cell(arena, cols - used, None));
            }
            rows.push(row);
        }
        let row_nodes: Vec<NodeId> = rows
            .into_iter()
            .map(|r| div().row().w_full().gap(gap).children(r).build(arena))
            .collect();
        div()
            .col()
            .w_full()
            .gap(gap)
            .children(row_nodes)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows_for(width: f32, spans: &[usize]) -> Vec<usize> {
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
        arena.nodes[grid]
            .children
            .iter()
            .map(|&r| arena.nodes[r].children.len())
            .collect()
    }

    #[test]
    fn tiles_should_pack_and_pad_rows_on_desktop() {
        // [2,1,1] fills row 1; [3] + 1-col spacer fills row 2.
        assert_eq!(rows_for(1300.0, &[2, 1, 1, 3]), vec![3, 2]);
    }

    #[test]
    fn spans_should_collapse_to_one_column_on_phones() {
        assert_eq!(rows_for(390.0, &[2, 1, 3]), vec![1, 1, 1]);
    }
}
