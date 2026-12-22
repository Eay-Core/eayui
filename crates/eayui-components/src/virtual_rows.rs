//! Shared fixed-row-height windowing for long lists and trees (#213, #217).
//!
//! Rows outside the scroll window are never built; [`spacer`] blocks stand in for them so the
//! scroll height and scroll position stay exact.

use eayui_core::{NodeId, UiArena, div};

/// Extra rows built above and below the viewport so fast scrolling does not show gaps.
pub(crate) const OVERSCAN_ROWS: usize = 6;

/// Visible scroll range of a fixed-height body. `offset` and `viewport` are logical pixels,
/// measured from the first row, and every row is exactly `row_h` tall.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RowWindow {
    /// Scroll offset of the body's top edge.
    pub(crate) offset: f32,
    /// Height of the visible part of the body.
    pub(crate) viewport: f32,
    /// Fixed row height, including any spacing between rows.
    pub(crate) row_h: f32,
}

/// Half-open row range `(start, end)` inside `total` rows that covers the window plus overscan.
#[must_use]
pub(crate) fn window_range(win: RowWindow, total: usize) -> (usize, usize) {
    if total == 0 {
        return (0, 0);
    }
    let row_h = win.row_h.max(1.0);
    let first = (win.offset.max(0.0) / row_h).floor() as usize;
    let visible = (win.viewport.max(0.0) / row_h).ceil() as usize + 1;
    let start = first.saturating_sub(OVERSCAN_ROWS).min(total);
    let end = (first + visible + OVERSCAN_ROWS).min(total);
    (start, end.max(start))
}

/// Empty block that stands in for rows outside the window, keeping the scroll height exact.
pub(crate) fn spacer(arena: &mut UiArena, height: f32) -> NodeId {
    div().w_full().h(height).build(arena)
}

#[cfg(test)]
mod tests {
    use super::{RowWindow, window_range};

    #[test]
    fn window_covers_viewport_with_overscan() {
        let win = RowWindow {
            offset: 1000.0,
            viewport: 200.0,
            row_h: 20.0,
        };
        let (start, end) = window_range(win, 100_000);
        // First visible row is 50; viewport shows 10 rows; overscan 6 each side.
        assert_eq!(start, 44);
        assert_eq!(end, 50 + 11 + 6);
    }

    #[test]
    fn window_clamps_to_total() {
        let win = RowWindow {
            offset: 0.0,
            viewport: 1000.0,
            row_h: 20.0,
        };
        assert_eq!(window_range(win, 3), (0, 3));
        assert_eq!(window_range(win, 0), (0, 0));
    }
}
