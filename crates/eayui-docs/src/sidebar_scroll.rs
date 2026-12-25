//! Keeps the row of the open page in view in the long lists of the sidebars.

use eayui_core::{ScrollId, UiArena};

/// Tracked bounds of the one active row. Only one sidebar is on screen at a time.
pub(crate) const ACTIVE_ROW: u64 = 0xB10C_5C80_0000_1000;
/// The page of the last frame, and the page whose row was brought into view last.
const PAGE: u64 = 0x5C80_0001;
const SHOWN: u64 = 0x5C80_0002;
/// Room for the section header that sticks to the top.
const TOP: f32 = 40.0;
/// The lists have at least this much space below their last row.
const BOTTOM: f32 = 8.0;

/// Scrolls the list to the active row after `page` changed. Its section may still be opening,
/// so this goes on until the row is inside, and then leaves the list to the reader.
pub(crate) fn follow_active(arena: &mut UiArena, scroll: ScrollId, list: u64, page: u32) {
    let page = i64::from(page);
    if arena.auto_int(PAGE, -1, -1, i64::MAX) != page {
        // The tracked row is still the one of the page before.
        arena.set_auto_int(PAGE, page);
        arena.wants_continuous_frame = true;
        return;
    }
    if arena.auto_int(SHOWN, -1, -1, i64::MAX) == page {
        return;
    }
    let (Some(list), Some(row)) = (arena.tracked_bounds(list), arena.tracked_bounds(ACTIVE_ROW))
    else {
        return;
    };
    let top = row.y - list.y + arena.visual_scroll_offset(scroll);
    let offset = arena.scroll_offset(scroll);
    let above = top - offset;
    if (above >= TOP || offset <= 0.0) && above + row.height + BOTTOM <= list.height {
        arena.set_auto_int(SHOWN, page);
    } else {
        arena.set_scroll_offset(scroll, top - list.height / 3.0);
        arena.wants_continuous_frame = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::catalog::BlockCategory;
    use crate::catalog::{COMPONENTS, ComponentId};
    use crate::{DocsApp, Msg, Route, SCROLL_BLOCKS_SIDEBAR, SCROLL_SIDEBAR};
    use eayui_core::TestHarness;

    fn settle(h: &mut TestHarness<DocsApp>) {
        for _ in 0..150 {
            h.advance(1.0 / 60.0);
        }
    }

    fn in_view(h: &TestHarness<DocsApp>, list: u64) -> bool {
        let list = h.arena().tracked_bounds(list).unwrap();
        let row = h.arena().tracked_bounds(ACTIVE_ROW).unwrap();
        row.y >= list.y && row.y + row.height <= list.y + list.height
    }

    #[test]
    fn the_blocks_list_follows_and_then_lets_go() {
        let list = crate::blocks::explorer_sidebar::BLOCKS_LIST;
        let mut app = DocsApp::new(Route::Blocks);
        app.apply_url_state("#/blocks/web3-swap");
        let mut h = TestHarness::new(app);
        settle(&mut h);
        assert!(in_view(&h, list));
        let before = h.arena().scroll_offset(SCROLL_BLOCKS_SIDEBAR);
        let b = h.arena().tracked_bounds(list).unwrap();
        assert!(before > b.height);
        h.scroll(b.x + 20.0, b.y + 50.0, 0.0, -600.0);
        h.scroll(b.x + 20.0, b.y + 50.0, 0.0, 600.0);
        h.scroll(b.x + 20.0, b.y + 50.0, 0.0, 600.0);
        settle(&mut h);
        assert!(h.arena().scroll_offset(SCROLL_BLOCKS_SIDEBAR) < before);

        // The page of a whole category opens it and shows its row.
        let cat = BlockCategory::Music;
        h.app_mut().blocks.cats_open[cat.index()] = false;
        let msg = crate::block_msg::ExplorerBlockMsg::BlocksShowCatBase(cat.index());
        h.app_mut().apply(Msg::from(msg));
        settle(&mut h);
        assert!(h.app().blocks.cats_open[cat.index()]);
        assert!(in_view(&h, list));
    }

    #[test]
    fn the_components_list_follows_into_a_closed_section() {
        let list = crate::chrome_sidebar::LIST;
        let mut h = TestHarness::with_size(DocsApp::new(Route::Docs), 1440.0, 900.0);
        settle(&mut h);
        assert_eq!(h.arena().scroll_offset(SCROLL_SIDEBAR), 0.0);
        h.app_mut().sidebar_sections_open = [false; crate::catalog::Category::ALL.len() + 2];
        settle(&mut h);
        for id in [
            ComponentId::VinylRecord,
            ComponentId::Button,
            COMPONENTS[90].id,
        ] {
            h.app_mut().navigate_to(Route::ComponentDetail(id));
            settle(&mut h);
            assert!(in_view(&h, list), "{id:?}");
        }
    }
}
