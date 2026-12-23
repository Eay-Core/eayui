//! Viewport-windowed virtual list capable of rendering 1,000,000+ rows at 120 FPS.

use crate::BORDER_W;
use eayui_core::{
    AccessRole, Accessible, Action, CursorStyle, EayTheme, NodeId, ScrollId, UiArena, div, text,
};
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

/// Scrolls `scroll_id` just enough to bring row `index` of a [`VirtualList`]
/// fully into view (e.g. after keyboard selection).
///
/// `viewport_height` is the room for rows here: the height of the list without its padding and
/// border, `height - 2.0 * theme.space.sm - 2.0`.
pub fn virtual_reveal(
    arena: &mut UiArena,
    scroll_id: ScrollId,
    index: usize,
    row_height: f32,
    row_gap: f32,
    viewport_height: f32,
) {
    let stride = (row_height.max(1.0) + row_gap.max(0.0)).max(1.0);
    let (top, bottom) = (index as f32 * stride, index as f32 * stride + row_height);
    let cur = arena.scroll_offset(scroll_id);
    if top < cur {
        arena.set_scroll_offset(scroll_id, top);
    } else if bottom > cur + viewport_height {
        arena.set_scroll_offset(scroll_id, bottom - viewport_height);
    }
}

/// Viewport-windowed list builder that only allocates UI nodes for visible rows.
///
/// Every row sits in a slot of exactly `row_height + row_gap`, so rows never drift
/// from the computed window whatever the row builder returns.
pub struct VirtualList<F> {
    total_items: usize,
    row_height: f32,
    row_gap: f32,
    viewport_height: f32,
    shrink_to_fit: bool,
    overscan: usize,
    scroll_id: ScrollId,
    render_row: F,
    selected: Option<usize>,
    on_row_click: Option<Box<dyn Fn(usize) -> Action>>,
    empty_text: String,
}

impl<F> VirtualList<F>
where
    F: FnMut(&mut UiArena, &EayTheme, usize) -> NodeId,
{
    /// Create a new virtualized list over `total_items` fixed-height rows.
    ///
    /// `viewport_height` is the outer height of the list. Besides the rows it holds a gap
    /// under each row ([`Self::row_gap`]), padding (`theme.space.sm`) and a border at the
    /// top and bottom, so `total_items * row_height` is too small to show every row. Use
    /// [`Self::shrink_to_fit`] for a list that is only as tall as its rows need.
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
            shrink_to_fit: false,
            overscan: DEFAULT_OVERSCAN,
            scroll_id,
            render_row,
            selected: None,
            on_row_click: None,
            empty_text: "No items".into(),
        }
    }

    /// Set the vertical gap between rows in logical pixels.
    pub fn row_gap(mut self, gap: f32) -> Self {
        self.row_gap = gap.max(0.0);
        self
    }

    /// Makes `viewport_height` the maximum: a list with fewer rows is only as tall as they
    /// need, and does not scroll.
    pub fn shrink_to_fit(mut self) -> Self {
        self.shrink_to_fit = true;
        self
    }

    /// Set the overscan buffer in rows above and below the viewport.
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }

    /// Highlights row `index` (accent tint + outline).
    pub fn selected(mut self, index: Option<usize>) -> Self {
        self.selected = index;
        self
    }

    /// Makes rows clickable (with hover feedback), emitting `make(index)` on click.
    pub fn on_row_click<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_row_click = Some(Box::new(move |idx| Action::from(make(idx))));
        self
    }

    /// Message shown when `total_items` is `0`.
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = text.into();
        self
    }

    /// Build the scrollable container with only the visible window of rows materialized.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let pad = theme.space.sm;
        let stride = (self.row_height.max(1.0) + self.row_gap).max(1.0);
        let frame = (pad + BORDER_W) * 2.0;
        if self.shrink_to_fit {
            // An empty list keeps one row for its message.
            let rows = self.total_items.max(1) as f32 * stride;
            self.viewport_height = self.viewport_height.min(rows + frame);
        }
        let inner_h = (self.viewport_height - frame).max(1.0);
        // Cover both the scroll target and the spring-animated visual offset, so a
        // fast fling never shows blank space before the window catches up.
        let (target, visual) = (
            arena.scroll_offset(self.scroll_id),
            arena.visual_scroll_offset(self.scroll_id),
        );
        let window_at = |y: f32| {
            compute_virtual_window(
                self.total_items,
                self.row_height,
                self.row_gap,
                inner_h,
                (y - pad).max(0.0),
                self.overscan,
            )
        };
        let (a, b) = (window_at(target.min(visual)), window_at(target.max(visual)));
        // Merge overlapping/adjacent windows for smooth short scrolls; keep them
        // separate with a middle spacer on long jumps so row count stays O(viewport).
        let (first_range, second_range) = if a.visible_range.end >= b.visible_range.start {
            (
                a.visible_range.start..b.visible_range.end.max(a.visible_range.end),
                None,
            )
        } else {
            (a.visible_range, Some(b.visible_range))
        };
        let total_rows = first_range.len() + second_range.as_ref().map_or(0, Range::len);
        let mut children = Vec::with_capacity(total_rows + 3);
        if self.total_items == 0 {
            let msg = text(
                arena,
                &self.empty_text,
                c.text_muted,
                theme.type_scale.small,
            );
            children.push(
                div()
                    .row()
                    .w_full()
                    .h(inner_h)
                    .items_center()
                    .justify_center()
                    .child(msg)
                    .build(arena),
            );
        }
        let mut push_rows = |arena: &mut UiArena, range: Range<usize>, out: &mut Vec<NodeId>| {
            for idx in range {
                let row = (self.render_row)(arena, theme, idx);
                let mut cell = div()
                    .row()
                    .w_full()
                    .h(self.row_height)
                    .shrink_0()
                    .clip()
                    .rounded(theme.radius.sm)
                    .child(row);
                if self.selected == Some(idx) {
                    cell = cell
                        .bg(c.accent.with_alpha(0.16))
                        .border(BORDER_W, c.accent.with_alpha(0.5));
                }
                if let Some(ref make) = self.on_row_click {
                    cell = cell
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .accessible(
                            Accessible::new(AccessRole::ListItem, format!("Row {}", idx + 1))
                                .selected(self.selected == Some(idx)),
                        )
                        .on_click(make(idx));
                }
                let cell = cell.build(arena);
                out.push(
                    div()
                        .col()
                        .w_full()
                        .h(stride)
                        .shrink_0()
                        .child(cell)
                        .build(arena),
                );
            }
        };
        if first_range.start > 0 {
            children.push(
                div()
                    .h(first_range.start as f32 * stride)
                    .shrink_0()
                    .build(arena),
            );
        }
        let last_end = if let Some(second) = second_range {
            let gap_rows = second.start.saturating_sub(first_range.end);
            push_rows(arena, first_range, &mut children);
            if gap_rows > 0 {
                children.push(div().h(gap_rows as f32 * stride).shrink_0().build(arena));
            }
            let end = second.end;
            push_rows(arena, second, &mut children);
            end
        } else {
            let end = first_range.end;
            push_rows(arena, first_range, &mut children);
            end
        };
        let rest = self.total_items.saturating_sub(last_end);
        if rest > 0 {
            children.push(div().h(rest as f32 * stride).shrink_0().build(arena));
        }

        div()
            .col()
            .p(pad)
            .h(self.viewport_height)
            .bg(c.canvas)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .scroll_y(self.scroll_id)
            .children(children)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

        // Even with 1,000,000 logical items, arena holds only the visible slots + spacers.
        assert!(arena.nodes.len() < 60);
    }

    #[test]
    fn shrink_to_fit_shows_every_row_without_scrolling() {
        let theme = EayTheme::default();
        // (frame height, bottom of the last row, inner bottom of the frame)
        let lay = |rows: usize, gap: f32| {
            let mut arena = UiArena::default();
            let list = VirtualList::new(rows, 28.0, 200.0, 77, |a, t, idx| {
                text(a, format!("Row #{idx}"), t.colors.text, t.type_scale.small)
            })
            .row_gap(gap)
            .shrink_to_fit()
            .build(&mut arena, &theme);
            let mut fonts = eayui_core::text::TextEngine::new();
            eayui_core::layout::compute_layout(&mut arena, list, 400.0, 600.0, &mut fonts)
                .expect("layout");
            let frame = arena.nodes[list].computed_bounds;
            let last = *arena.nodes[list].children.last().expect("row");
            let last = arena.nodes[last].computed_bounds;
            let inner = frame.y + frame.height - theme.space.sm - BORDER_W;
            (frame.height, last.y + last.height, inner)
        };
        for (rows, gap) in [(0, 4.0), (1, 4.0), (3, 4.0), (3, 0.0), (5, 7.5)] {
            let (height, last, inner) = lay(rows, gap);
            assert!(height < 200.0, "{rows} rows: {height}");
            assert!(last <= inner, "{rows} rows are cut: {last} vs {inner}");
            assert!(
                last > inner - 2.0,
                "{rows} rows leave a gap: {last} vs {inner}"
            );
        }
        assert_eq!(lay(50, 4.0).0, 200.0, "the height stays the maximum");
    }

    #[test]
    fn virtual_reveal_scrolls_minimally() {
        let mut arena = UiArena::default();
        virtual_reveal(&mut arena, 5, 20, 28.0, 4.0, 200.0);
        // Row 20 spans 640..668: scrolled so its bottom meets the viewport bottom.
        assert_eq!(arena.scroll_offset(5), 468.0);
        virtual_reveal(&mut arena, 5, 18, 28.0, 4.0, 200.0);
        assert_eq!(arena.scroll_offset(5), 468.0, "already visible: no jump");
        virtual_reveal(&mut arena, 5, 2, 28.0, 4.0, 200.0);
        assert_eq!(arena.scroll_offset(5), 64.0);
    }

    #[test]
    fn long_jump_across_one_million_rows_keeps_node_count_bounded() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        // Seed visual_scroll_offset at 0.0, then jump straight to row 200_000.
        arena.set_scroll_offset(77, 0.0);
        arena.step_animations(0.016);
        virtual_reveal(&mut arena, 77, 200_000, 28.0, 4.0, 200.0);
        assert_eq!(arena.visual_scroll_offset(77), 0.0);
        assert!(arena.scroll_offset(77) > 6_000_000.0);

        let mut built_indices = Vec::new();
        let _list = VirtualList::new(1_000_000, 28.0, 200.0, 77, |a, t, idx| {
            built_indices.push(idx);
            text(a, format!("Row #{idx}"), t.colors.text, t.type_scale.small)
        })
        .build(&mut arena, &theme);

        // Both the visual window (near 0) and the target window (near 200_000) are built,
        // with zero rows materialized in between.
        assert!(built_indices.contains(&0), "visual window must be present");
        assert!(
            built_indices.contains(&200_000),
            "target window must be present"
        );
        assert!(
            arena.nodes.len() < 120,
            "long jump must keep node count O(viewport), got {}",
            arena.nodes.len()
        );
    }

    #[test]
    fn on_row_click_handles_indices_past_20_bits() {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        struct PickRow(usize);
        impl eayui_core::Message for PickRow {}

        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let total = 2_000_000;
        let target_row = 1_500_000;
        virtual_reveal(&mut arena, 99, target_row, 28.0, 4.0, 200.0);

        let _list = VirtualList::new(total, 28.0, 200.0, 99, |a, t, idx| {
            text(a, format!("Row #{idx}"), t.colors.text, t.type_scale.small)
        })
        .on_row_click(PickRow)
        .build(&mut arena, &theme);

        let expected_id = Action::from(PickRow(target_row)).id();
        let wrapped_id = Action::from(PickRow(target_row - (1 << 20))).id();
        assert_ne!(expected_id, wrapped_id);
        let matched = arena.nodes.iter().any(|n| n.on_click == Some(expected_id));
        assert!(
            matched,
            "row click past 1_048_576 must resolve to exact row"
        );
    }
}
