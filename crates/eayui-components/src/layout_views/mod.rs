//! Flutter-inspired layout & scrollable view primitives (`ListView`, `GridView`,
//! `Wrap`, `Stack`, `Positioned`, `PageView`, and `MasonryGrid`) rendered in
//! 100% Pure Rust GPU via Taffy Flexbox and `wgpu`.

mod dismissible;
mod grid_wrap;
mod page_masonry;
mod refresh_indicator;
mod reorderable;
mod sliver_app_bar;
mod stack;

pub use dismissible::{DismissAction, DismissDirection, Dismissible, evaluate_dismiss_swipe};
pub use grid_wrap::{
    GridDelegate, GridView, Wrap, WrapAlignment, WrapCrossAlignment, compute_grid_column_count,
};
pub use page_masonry::{
    MasonryGrid, MasonryItem, PageAxis, PageView, clamp_page_index, distribute_masonry_columns,
    step_page_index,
};
pub use refresh_indicator::{RefreshIndicator, RefreshState, compute_pull_progress};
pub use reorderable::{
    ReorderableItem, ReorderableListView, reorder_slice, target_index_from_ratio,
};
pub use sliver_app_bar::{SliverAppBar, SliverAppBarMode, compute_sliver_progress};
pub use stack::{Positioned, Stack, StackAlignment};

use crate::BORDER_W;
use crate::virtual_list::{DEFAULT_OVERSCAN, compute_virtual_window};
use eayui_core::{EayTheme, NodeId, Rgba, ScrollId, UiArena, div};

// ---------------------------------------------------------------------------
// ListView (Vertical / Horizontal / Separated / Builder)
// ---------------------------------------------------------------------------

/// Scroll and layout axis for [`ListView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListAxis {
    /// Stack items vertically top-to-bottom (default).
    #[default]
    Vertical,
    /// Arrange items horizontally left-to-right.
    Horizontal,
}

/// Flutter-inspired scrollable list container supporting standard, separated,
/// and reverse-ordered item layouts.
pub struct ListView {
    children: Vec<NodeId>,
    axis: ListAxis,
    gap: f32,
    padding: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
    scroll_id: Option<ScrollId>,
    separated: bool,
    separator_color: Option<Rgba>,
    bordered: bool,
    reverse: bool,
}

impl ListView {
    /// Creates a standard [`ListView`] over an iterator of child [`NodeId`]s.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            axis: ListAxis::Vertical,
            gap: 8.0,
            padding: None,
            width: None,
            height: None,
            scroll_id: None,
            separated: false,
            separator_color: None,
            bordered: true,
            reverse: false,
        }
    }

    /// Creates a [`ListView`] that automatically inserts 1px theme dividers between items
    /// (mirroring Flutter's `ListView.separated`).
    #[must_use]
    pub fn separated(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self::new(children).with_separators(true).gap(0.0)
    }

    /// Creates a viewport-windowed lazy [`ListViewBuilder`] for thousands of rows
    /// (mirroring Flutter's `ListView.builder`).
    #[must_use]
    pub fn builder<F>(
        item_count: usize,
        item_extent: f32,
        viewport_height: f32,
        scroll_id: ScrollId,
        render_item: F,
    ) -> ListViewBuilder<F>
    where
        F: FnMut(&mut UiArena, &EayTheme, usize) -> NodeId,
    {
        ListViewBuilder {
            item_count,
            item_extent: item_extent.max(1.0),
            viewport_height: viewport_height.max(40.0),
            width: None,
            gap: 4.0,
            padding: None,
            overscan: DEFAULT_OVERSCAN,
            scroll_id,
            separated: false,
            bordered: true,
            render_item,
        }
    }

    /// Sets the primary flow axis (`Vertical` or `Horizontal`).
    #[must_use]
    pub fn axis(mut self, axis: ListAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets the gap between consecutive list items in logical pixels.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Sets inner padding in logical pixels.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    /// Sets an explicit viewport height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(40.0));
        self
    }

    /// Enables persistent vertical scroll state keyed by `scroll_id`.
    #[must_use]
    pub fn scroll_id(mut self, scroll_id: ScrollId) -> Self {
        self.scroll_id = Some(scroll_id);
        self
    }

    /// Enables or disables automatic 1px hairline separators between adjacent items.
    #[must_use]
    pub fn with_separators(mut self, separated: bool) -> Self {
        self.separated = separated;
        self
    }

    /// Overrides the divider stroke colour when separators are enabled.
    #[must_use]
    pub fn separator_color(mut self, color: Rgba) -> Self {
        self.separator_color = Some(color);
        self
    }

    /// Enables or disables the outer container surface background and border.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Reverses the visual order of items (useful for chat feeds & activity logs).
    #[must_use]
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Builds the [`ListView`] node into `arena`.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if self.reverse {
            self.children.reverse();
        }
        let c = &theme.colors;
        let sep_col = self.separator_color.unwrap_or(c.border);
        let pad = self.padding.unwrap_or(theme.space.sm);

        let mut nodes = Vec::with_capacity(if self.separated {
            self.children.len().saturating_mul(2)
        } else {
            self.children.len()
        });

        for (i, child) in self.children.into_iter().enumerate() {
            if self.separated && i > 0 {
                let sep = match self.axis {
                    ListAxis::Vertical => div().w_full().h(BORDER_W).bg(sep_col).build(arena),
                    ListAxis::Horizontal => div().w(BORDER_W).h_full().bg(sep_col).build(arena),
                };
                nodes.push(sep);
            }
            nodes.push(child);
        }

        let mut box_node = match self.axis {
            ListAxis::Vertical => div().col(),
            ListAxis::Horizontal => div().row().items_center(),
        }
        .gap(self.gap)
        .p(pad);

        if let Some(w) = self.width {
            box_node = box_node.w(w);
        } else {
            box_node = box_node.w_full();
        }
        if let Some(h) = self.height {
            box_node = box_node.h(h);
        }
        if self.bordered {
            box_node = box_node
                .bg(c.canvas)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.md);
        }
        if let Some(sid) = self.scroll_id {
            box_node = box_node.scroll_y(sid);
        } else if self.axis == ListAxis::Horizontal {
            box_node = box_node.clip();
        }

        box_node.children(nodes).build(arena)
    }
}

/// Lazy viewport-windowed list builder created via [`ListView::builder`].
pub struct ListViewBuilder<F> {
    item_count: usize,
    item_extent: f32,
    viewport_height: f32,
    width: Option<f32>,
    gap: f32,
    padding: Option<f32>,
    overscan: usize,
    scroll_id: ScrollId,
    separated: bool,
    bordered: bool,
    render_item: F,
}

impl<F> ListViewBuilder<F>
where
    F: FnMut(&mut UiArena, &EayTheme, usize) -> NodeId,
{
    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    /// Sets vertical gap between consecutive virtualized rows.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Sets inner container padding in logical pixels.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Sets overscan row count rendered above and below the viewport.
    #[must_use]
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }

    /// Enables 1px dividers between materialized items.
    #[must_use]
    pub fn separated(mut self, separated: bool) -> Self {
        self.separated = separated;
        self
    }

    /// Enables or disables container background and border chrome.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Builds only the visible item slice into `arena`.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let scroll_y = arena.scroll_offset(self.scroll_id);
        let eff_gap = if self.separated {
            self.gap.max(BORDER_W)
        } else {
            self.gap
        };
        let win = compute_virtual_window(
            self.item_count,
            self.item_extent,
            eff_gap,
            self.viewport_height,
            scroll_y,
            self.overscan,
        );

        let mut children = Vec::with_capacity(win.visible_range.len() * 2 + 2);
        if win.top_spacer_h > 0.0 {
            children.push(div().h(win.top_spacer_h).build(arena));
        }
        for (offset, idx) in win.visible_range.enumerate() {
            if self.separated && offset > 0 {
                children.push(
                    div()
                        .w_full()
                        .h(BORDER_W)
                        .bg(theme.colors.border)
                        .build(arena),
                );
            }
            children.push((self.render_item)(arena, theme, idx));
        }
        if win.bottom_spacer_h > 0.0 {
            children.push(div().h(win.bottom_spacer_h).build(arena));
        }

        let mut container = div()
            .col()
            .gap(if self.separated { 0.0 } else { self.gap })
            .p(self.padding.unwrap_or(theme.space.sm))
            .h(self.viewport_height)
            .scroll_y(self.scroll_id);
        if let Some(w) = self.width {
            container = container.w(w);
        } else {
            container = container.w_full();
        }
        if self.bordered {
            container = container
                .bg(theme.colors.canvas)
                .border(BORDER_W, theme.colors.border)
                .rounded(theme.radius.md);
        }
        container.children(children).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_extent_computes_responsive_columns() {
        assert_eq!(
            compute_grid_column_count(420.0, GridDelegate::MaxCrossAxisExtent(150.0), 10.0),
            3
        );
        assert_eq!(
            compute_grid_column_count(420.0, GridDelegate::FixedCount(4), 10.0),
            4
        );
    }

    #[test]
    fn masonry_distributes_into_shortest_columns() {
        let cols = distribute_masonry_columns(&[120.0, 60.0, 70.0, 90.0], 2);
        assert_eq!(cols[0], vec![0, 3]);
        assert_eq!(cols[1], vec![1, 2]);
    }

    #[test]
    fn reorder_slice_moves_forward_and_backward() {
        let mut v = [0, 1, 2, 3];
        reorder_slice(&mut v, 0, 2);
        assert_eq!(v, [1, 2, 0, 3]);
        reorder_slice(&mut v, 3, 1);
        assert_eq!(v, [1, 3, 2, 0]);
    }

    #[test]
    fn sliver_and_dismiss_helpers_clamp_cleanly() {
        assert!((compute_sliver_progress(44.0, 136.0, 48.0) - 0.5).abs() < 0.01);
        assert_eq!(
            evaluate_dismiss_swipe(-0.5, 0.35, DismissDirection::Horizontal),
            Some(DismissDirection::EndToStart)
        );
        assert_eq!(
            evaluate_dismiss_swipe(0.5, 0.35, DismissDirection::EndToStart),
            None
        );
        assert!((compute_pull_progress(0.3, 0.6) - 0.5).abs() < 0.01);
    }
}
