//! Keeps the selected block in view in the long list of the sidebar.

use crate::SCROLL_BLOCKS_SIDEBAR;
use eayui_core::UiArena;

/// Tracked bounds of the list, of the selected row, and the block brought into view last.
pub(super) const LIST_KEY: u64 = 0xB10C_5C80_0000_0000;
pub(super) const ROW_KEY: u64 = LIST_KEY + 0x1000;
const SHOWN_KEY: u64 = LIST_KEY + 1;

/// Scrolls the list to a newly selected block. Its category may still be opening, so this
/// goes on until the row is inside, and then leaves the list to the reader.
pub(super) fn bring_into_view(arena: &mut UiArena, block: usize) {
    if arena.auto_int(SHOWN_KEY, -1, -1, i64::MAX) == block as i64 {
        return;
    }
    let (Some(list), Some(row)) = (
        arena.tracked_bounds(LIST_KEY),
        arena.tracked_bounds(ROW_KEY + block as u64),
    ) else {
        return;
    };
    let top = row.y - list.y + arena.visual_scroll_offset(SCROLL_BLOCKS_SIDEBAR);
    let above = top - arena.scroll_offset(SCROLL_BLOCKS_SIDEBAR);
    if above >= 0.0 && above + row.height <= list.height {
        arena.set_auto_int(SHOWN_KEY, block as i64);
    } else {
        arena.set_scroll_offset(SCROLL_BLOCKS_SIDEBAR, top - list.height / 3.0);
        arena.wants_continuous_frame = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DocsApp, Route};
    use eayui_core::TestHarness;

    #[test]
    fn the_list_scrolls_to_a_block_far_down_and_then_lets_go() {
        let mut app = DocsApp::new(Route::Blocks);
        app.apply_url_state("#/blocks/web3-swap");
        let sel = app.blocks.selected_block.unwrap();
        let mut h = TestHarness::new(app);
        for _ in 0..120 {
            h.advance(1.0 / 60.0);
        }
        let list = h.arena().tracked_bounds(LIST_KEY).unwrap();
        let row = h.arena().tracked_bounds(ROW_KEY + sel as u64).unwrap();
        assert!(row.y >= list.y && row.y + row.height <= list.y + list.height);
        let before = h.arena().scroll_offset(SCROLL_BLOCKS_SIDEBAR);
        assert!(before > list.height);

        h.scroll(list.x + 20.0, list.y + 50.0, 0.0, -600.0);
        h.scroll(list.x + 20.0, list.y + 50.0, 0.0, 600.0);
        h.scroll(list.x + 20.0, list.y + 50.0, 0.0, 600.0);
        for _ in 0..60 {
            h.advance(1.0 / 60.0);
        }
        assert!(h.arena().scroll_offset(SCROLL_BLOCKS_SIDEBAR) < before);
    }
}
