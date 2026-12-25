//! Blocks explorer mobile bar and its extra actions.

use crate::DocsApp;
use crate::blocks::catalog::BlockCategory;
use crate::blocks::state::{ACT_BLOCKS_SHOW_CAT_BASE, ACT_BLOCKS_TOGGLE_SWITCHER};
use crate::fields::FIELD_BLOCKS_SEARCH;
use eayui_components::{Icon, IconKind, ui};
use eayui_core::{ActionId, CursorStyle, NodeId, UiArena};

use super::sidebar::render_sidebar_search_pill;

impl DocsApp {
    /// Handles `/blocks` switcher toggle, subgroup expand/collapse, and "All <category> blocks" filters.
    pub(crate) fn handle_blocks_explorer_extra(&mut self, action_id: ActionId) -> bool {
        match action_id {
            ACT_BLOCKS_TOGGLE_SWITCHER => {
                self.blocks.switcher_open = !self.blocks.switcher_open;
                true
            }
            id if (ACT_BLOCKS_SHOW_CAT_BASE..ACT_BLOCKS_SHOW_CAT_BASE + 64).contains(&id) => {
                let cat_idx = (id - ACT_BLOCKS_SHOW_CAT_BASE) as usize;
                self.blocks.selected_block = None;
                self.blocks.filter_category = BlockCategory::ALL.get(cat_idx).copied();
                if let Some(open) = self.blocks.cats_open.get_mut(cat_idx) {
                    *open = true;
                }
                self.blocks.fullscreen_preview = false;
                self.blocks.switcher_open = false;
                self.sync_browser_hash();
                true
            }
            _ => false,
        }
    }

    /// Compact search + quick-jump bar rendered above `/blocks` content on narrow viewports (`< 820px`).
    pub(crate) fn render_blocks_mobile_bar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let all_btn = ui!(arena, t =>
            Row(
                shrink_0,
                items_center,
                gap: 5.0,
                px: 10.0,
                py: 6.5,
                rounded: t.radius.full,
                bg: c.surface,
                border: (1.0, c.border),
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksShowAll),
                children: [
                    Icon(IconKind::LayoutGrid, size: 12.5, color: c.text_muted),
                    Text("All blocks", color: c.text, size: 12.0, weight: Medium, no_wrap),
                ],
            )
        );
        let nav_btn = |arena: &mut UiArena, ic: IconKind, act: crate::Msg| {
            ui!(arena, t =>
                Row(
                    w: 28.0,
                    h: 28.0,
                    shrink_0,
                    items_center,
                    justify_center,
                    rounded: t.radius.full,
                    bg: c.surface,
                    border: (1.0, c.border),
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: act,
                    child: Icon(ic, size: 13.5, color: c.text),
                )
            )
        };
        let mut kids = vec![ui!(arena, t =>
            Row(
                grow: 1.0,
                min_w: 160.0,
                child: render_sidebar_search_pill(
                    arena,
                    t,
                    FIELD_BLOCKS_SEARCH,
                    &self.blocks.sidebar_query,
                    "Filter blocks",
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksClearSearch,
                    )),
                ),
            )
        )];
        if self.blocks.selected_block.is_some() {
            use crate::block_msg::ExplorerBlockMsg::{BlocksNext, BlocksPrev};
            kids.extend([
                all_btn,
                nav_btn(arena, IconKind::ChevronLeft, crate::Msg::from(BlocksPrev)),
                nav_btn(arena, IconKind::ChevronRight, crate::Msg::from(BlocksNext)),
            ]);
        }
        ui!(arena, t => Row(wrap, w_full, items_center, gap: 8.0, pb: 12.0, children: [..kids]))
    }
}
