//! Blocks explorer mobile bar and its extra actions.

use crate::DocsApp;
use crate::blocks::catalog::BlockCategory;
use crate::blocks::state::{ACT_BLOCKS_SHOW_CAT_BASE, ACT_BLOCKS_TOGGLE_SWITCHER};
use crate::fields::FIELD_BLOCKS_SEARCH;
use eayui_components::{Icon, IconKind};
use eayui_core::{ActionId, CursorStyle, NodeId, UiArena, div, text_medium, text_no_wrap};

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
        let search = render_sidebar_search_pill(
            arena,
            t,
            FIELD_BLOCKS_SEARCH,
            &self.blocks.sidebar_query,
            "Filter blocks",
            crate::Msg::Block(crate::BlockMsg::Explorer(
                crate::block_msg::ExplorerBlockMsg::BlocksClearSearch,
            )),
        );
        let all_lbl = text_medium(arena, "All blocks", c.text, 12.0);
        let all_btn = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(5.0)
            .px(10.0)
            .py(6.5)
            .rounded(t.radius.full)
            .bg(c.surface)
            .border(1.0, c.border)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksShowAll,
            ))
            .children([
                Icon::new(IconKind::LayoutGrid)
                    .size(12.5)
                    .color(c.text_muted)
                    .build(arena, t),
                text_no_wrap(arena, all_lbl),
            ])
            .build(arena);
        let nav_btn = |arena: &mut UiArena, ic: IconKind, act: crate::Msg| {
            div()
                .row()
                .w(28.0)
                .h(28.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(t.radius.full)
                .bg(c.surface)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(act)
                .child(Icon::new(ic).size(13.5).color(c.text).build(arena, t))
                .build(arena)
        };
        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(8.0)
            .pb(12.0)
            .children([
                div()
                    .row()
                    .grow(1.0)
                    .min_w(160.0)
                    .child(search)
                    .build(arena),
                all_btn,
                nav_btn(
                    arena,
                    IconKind::ChevronLeft,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksPrev,
                    )),
                ),
                nav_btn(
                    arena,
                    IconKind::ChevronRight,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksNext,
                    )),
                ),
            ])
            .build(arena)
    }
}
