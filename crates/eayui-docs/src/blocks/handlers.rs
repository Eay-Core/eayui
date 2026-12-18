//! Core `/blocks` explorer action dispatch (selection, Prev/Next, viewport switching,
//! code copy, install tabs, FAQ accordion) delegating block-specific interactions to
//! category handlers (`sidebar/`, `legacy_handlers`, etc.).

use super::state::*;
use crate::{DocsApp, copy_to_clipboard};
use eayui_core::ActionId;

impl DocsApp {
    /// Handles all interactive actions originating from `/blocks`.
    pub(crate) fn handle_blocks_actions(&mut self, action_id: ActionId) -> bool {
        if self.handle_blocks_explorer_extra(action_id)
            || self.handle_sidebar_actions(action_id)
            || self.handle_showcase_actions(action_id)
            || self.handle_legacy_block_actions(action_id)
        {
            return true;
        }
        let b = &mut self.blocks;
        match action_id {
            id if (ACT_BLOCKS_CAT_BASE..ACT_BLOCKS_CAT_BASE + 11).contains(&id) => {
                b.active_category = (id - ACT_BLOCKS_CAT_BASE) as usize;
                b.copied_block = None;
            }
            ACT_BLOCKS_TOGGLE_SIDEBAR => {
                b.sidebar_open = !b.sidebar_open;
                b.switcher_open = false;
            }
            ACT_BLOCKS_SHOW_ALL => {
                b.selected_block = None;
                b.filter_category = None;
                b.switcher_open = false;
                b.fullscreen_preview = false;
                b.install_copied = false;
                self.sync_browser_hash();
            }
            ACT_BLOCKS_CLEAR_SEARCH => {
                b.sidebar_query.clear();
            }
            ACT_BLOCKS_PREV => {
                let len = super::catalog::BLOCKS.len();
                let pos = b
                    .selected_block
                    .map(super::catalog::block_order_pos)
                    .unwrap_or(0);
                let prev = super::catalog::BLOCKS[(pos + len - 1) % len];
                b.selected_block = Some(prev.index);
                b.cats_open[prev.category.index()] = true;
                b.install_copied = false;
                b.faq_open = 1;
                self.sync_browser_hash();
            }
            ACT_BLOCKS_NEXT => {
                let len = super::catalog::BLOCKS.len();
                let pos = b
                    .selected_block
                    .map(super::catalog::block_order_pos)
                    .unwrap_or(len - 1);
                let next = super::catalog::BLOCKS[(pos + 1) % len];
                b.selected_block = Some(next.index);
                b.cats_open[next.category.index()] = true;
                b.install_copied = false;
                b.faq_open = 1;
                self.sync_browser_hash();
            }
            ACT_BLOCKS_TOGGLE_FULLSCREEN => {
                b.fullscreen_preview = !b.fullscreen_preview;
            }
            ACT_BLOCKS_RESET_PREVIEW => {
                if let Some(idx) = b.selected_block {
                    b.reset_block_view(idx);
                }
            }
            ACT_BLOCKS_OPEN_PLAYGROUND => {
                let idx = b.selected_block.unwrap_or(22);
                b.fullscreen_preview = false;
                let primary_slug = super::catalog::find_block_by_index(idx)
                    .and_then(|e| e.widgets.first().copied())
                    .unwrap_or("sidebar");
                let target_id = crate::catalog::COMPONENTS
                    .iter()
                    .find(|d| d.slug.eq_ignore_ascii_case(primary_slug))
                    .map(|d| d.id)
                    .unwrap_or(crate::catalog::ComponentId::Sidebar);
                self.detail_tab = crate::DetailTab::Playground;
                self.navigate_to(crate::Route::ComponentDetail(target_id));
            }
            id if (ACT_BLOCKS_MOTION_MODE_BASE..ACT_BLOCKS_MOTION_MODE_BASE + 4).contains(&id) => {
                b.motion_mode = (id - ACT_BLOCKS_MOTION_MODE_BASE) as u8;
            }
            id if (ACT_BLOCKS_INSTALL_TAB_BASE..ACT_BLOCKS_INSTALL_TAB_BASE + 3).contains(&id) => {
                b.install_tab = (id - ACT_BLOCKS_INSTALL_TAB_BASE) as usize;
                b.install_copied = false;
            }
            ACT_BLOCKS_INSTALL_COPY => {
                let idx = b.selected_block.unwrap_or(21);
                let tab = b.install_tab;
                let text = super::explorer::install_copy_payload(idx, tab, self.code_syntax);
                copy_to_clipboard(&text);
                b.install_copied = true;
            }
            id if (ACT_BLOCKS_FAQ_BASE..ACT_BLOCKS_FAQ_BASE + 4).contains(&id) => {
                let bit = (id - ACT_BLOCKS_FAQ_BASE) as u8;
                b.faq_open ^= 1u8 << bit;
            }
            id if (ACT_BLOCKS_CAT_TOGGLE_BASE..ACT_BLOCKS_CAT_TOGGLE_BASE + 64).contains(&id) => {
                let cat = (id - ACT_BLOCKS_CAT_TOGGLE_BASE) as usize;
                if cat < b.cats_open.len() {
                    b.cats_open[cat] = !b.cats_open[cat];
                }
            }
            id if (ACT_BLOCKS_SELECT_BASE..ACT_BLOCKS_SELECT_BASE + MAX_BLOCK_SLOTS)
                .contains(&id) =>
            {
                let idx = (id - ACT_BLOCKS_SELECT_BASE) as usize;
                b.selected_block = Some(idx);
                b.filter_category = None;
                b.switcher_open = false;
                if let Some(entry) = super::catalog::find_block_by_index(idx) {
                    b.cats_open[entry.category.index()] = true;
                }
                b.install_copied = false;
                b.faq_open = 1;
                self.sync_browser_hash();
            }
            id if (ACT_BLOCKS_CODE_BASE..ACT_BLOCKS_CODE_BASE + MAX_BLOCK_SLOTS).contains(&id) => {
                let idx = (id - ACT_BLOCKS_CODE_BASE) as usize;
                b.toggle_show_code(idx);
            }
            id if (ACT_BLOCKS_VIEWPORT_BASE..ACT_BLOCKS_VIEWPORT_BASE + MAX_BLOCK_SLOTS * 3)
                .contains(&id) =>
            {
                let offset = (id - ACT_BLOCKS_VIEWPORT_BASE) as usize;
                let block_idx = offset / 3;
                let mode = (offset % 3) as u8;
                b.set_viewport_mode(block_idx, mode);
            }
            id if (ACT_BLOCKS_COPY_BASE..ACT_BLOCKS_COPY_BASE + MAX_BLOCK_SLOTS).contains(&id) => {
                let idx = (id - ACT_BLOCKS_COPY_BASE) as usize;
                b.copied_block = Some(idx);
                let snippet = super::snippets::block_snippet(idx, self.code_syntax);
                copy_to_clipboard(snippet);
            }
            _ => return false,
        }
        true
    }
}
