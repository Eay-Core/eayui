//! Viewport-windowed virtual list capable of rendering 1,000,000+ rows at 120 FPS.

use crate::BORDER_W;
use eayui_core::{EayTheme, NodeId, ScrollId, UiArena, div};
use std::ops::Range;

/// Default overscan rows rendered above and below the visible viewport.
pub const DEFAULT_OVERSCAN: usize = 3;

/// Computed slice of items to materialize for the current scroll position.
#[derive(Debug, Clone, PartialEq)]
pub struct VirtualWindow {
    /// Range of item indices (`start..end`) to render into the arena.
    pub visible_range: Range<usize>,
    /// Spacer height above the rendered rows in logical pixels.
    pub top_spacer_h: f32,
    /// Spacer height below the rendered rows in logical pixels.
    pub bottom_spacer_h: f32,
    /// Total virtual content height (`total_items * row_stride`).
    pub total_height: f32,
}

/// Compute the visible item window and top/bottom spacer heights.
pub fn compute_virtual_window(
    total_items: usize,
    row_height: f32,
    row_gap: f32,
    viewport_height: f32,
    scroll_offset_y: f32,
    overscan: usize,
) -> VirtualWindow {
    let row_h = row_height.max(1.0);
    let stride = (row_h + row_gap.max(0.0)).max(1.0);
    let total_height = if total_items == 0 {
        0.0
    } else {
        (total_items as f32) * stride - row_gap.max(0.0)
    };

    if total_items == 0 || viewport_height <= 0.0 {
        return VirtualWindow {
            visible_range: 0..0,
            top_spacer_h: 0.0,
            bottom_spacer_h: 0.0,
            total_height,
        };
    }

    let max_scroll = (total_height - viewport_height).max(0.0);
    let clamped_scroll = scroll_offset_y.clamp(0.0, max_scroll);

    let first_visible = (clamped_scroll / stride).floor() as usize;
    let visible_count = (viewport_height / stride).ceil() as usize + 1;

    let start = first_visible.saturating_sub(overscan);
    let end = (first_visible + visible_count + overscan).min(total_items);

    let top_spacer_h = (start as f32) * stride;
    let remaining = total_items.saturating_sub(end);
    let bottom_spacer_h = (remaining as f32) * stride;

    VirtualWindow {
        visible_range: start..end,
        top_spacer_h,
        bottom_spacer_h,
        total_height,
    }
}

/// Viewport-windowed list builder that only allocates UI nodes for visible rows.
pub struct VirtualList<F> {
    total_items: usize,
    row_height: f32,
    row_gap: f32,
    viewport_height: f32,
    overscan: usize,
    scroll_id: ScrollId,
    render_row: F,
}

impl<F> VirtualList<F>
where
    F: FnMut(&mut UiArena, &EayTheme, usize) -> NodeId,
{
    /// Create a new virtualized list over `total_items` fixed-height rows.
    pub fn new(
        total_items: usize,
        row_height: f32,
        viewport_height: f32,
        scroll_id: ScrollId,
        render_row: F,
    ) -> Self {
        Self {
            total_items,
            row_height,
            row_gap: 4.0,
            viewport_height,
            overscan: DEFAULT_OVERSCAN,
            scroll_id,
            render_row,
        }
    }

    /// Set the vertical gap between rows in logical pixels.
    pub fn row_gap(mut self, gap: f32) -> Self {
        self.row_gap = gap.max(0.0);
        self
    }

    /// Set the overscan buffer in rows above and below the viewport.
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }

    /// Build the scrollable container with only the visible window of rows materialized.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let scroll_y = arena.scroll_offset(self.scroll_id);
        let window = compute_virtual_window(
            self.total_items,
            self.row_height,
            self.row_gap,
            self.viewport_height,
            scroll_y,
            self.overscan,
        );

        let mut children = Vec::with_capacity(window.visible_range.len() + 2);
        if window.top_spacer_h > 0.0 {
            children.push(div().h(window.top_spacer_h).build(arena));
        }

        for idx in window.visible_range {
            let row_node = (self.render_row)(arena, theme, idx);
            children.push(row_node);
        }

        if window.bottom_spacer_h > 0.0 {
            children.push(div().h(window.bottom_spacer_h).build(arena));
        }

        div()
            .col()
            .gap(self.row_gap)
            .p(theme.space.sm)
            .h(self.viewport_height)
            .bg(theme.colors.canvas)
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.md)
            .scroll_y(self.scroll_id)
            .children(children)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::text;

    #[test]
    fn compute_virtual_window_should_bound_nodes_for_one_million_rows() {
        let win = compute_virtual_window(1_000_000, 28.0, 4.0, 320.0, 0.0, 3);
        assert_eq!(win.visible_range, 0..14);
        assert_eq!(win.top_spacer_h, 0.0);
        assert!(win.bottom_spacer_h > 30_000_000.0);
    }

    #[test]
    fn compute_virtual_window_should_shift_range_when_scrolled() {
        let win = compute_virtual_window(1_000_000, 28.0, 4.0, 320.0, 16_000.0, 2);
        assert_eq!(win.visible_range.start, 498);
        assert_eq!(win.visible_range.end, 513);
        assert_eq!(win.top_spacer_h, 498.0 * 32.0);
    }

    #[test]
    fn virtual_list_should_only_allocate_visible_rows_in_arena() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        arena.set_scroll_offset(77, 32_000.0);

        let _list = VirtualList::new(1_000_000, 28.0, 200.0, 77, |a, t, idx| {
            text(a, format!("Row #{idx}"), t.colors.text, t.type_scale.small)
        })
        .build(&mut arena, &theme);

        // Even with 1,000,000 logical items, arena holds only ~15 visible nodes + spacers.
        assert!(arena.nodes.len() < 30);
    }
}
