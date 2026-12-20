//! Controlled built-in text fields (`.field_id(..)`): the arena edits them (caret,
//! selection, newline, undo, clipboard, scrolling) and reports edits here, so the docs
//! state keeps owning each value.

use crate::DocsApp;
use crate::ai::state::ACT_AI_PROMPT_SEND;
use crate::home::state::ACT_HOME_CHAT_SEND;
use crate::previews::ACT_IG_SEND_PROMPT;
use eayui_core::{EayApp, UiArena};

/// Input Group page fields (`+ slot`, `0..6`).
pub(crate) const FIELD_IG_BASE: u64 = 0x00E1_F000;
/// AI page "Prompt Input" composer.
pub(crate) const FIELD_AI_PROMPT: u64 = 0x00E1_F100;
/// Home page chat input.
pub(crate) const FIELD_HOME_CHAT: u64 = 0x00E1_F101;
/// Pro Widgets `MarkdownEditor` live source pane.
pub(crate) const FIELD_MD_EDITOR: u64 = 0x00E1_F102;
/// Command palette (`Cmd+K`) search.
pub(crate) const FIELD_PALETTE: u64 = 0x00E1_F103;
/// Top-of-sidebar live search on `/blocks`.
pub(crate) const FIELD_BLOCKS_SEARCH: u64 = 0x00E1_F104;
/// Top-of-sidebar live search on `/components` and docs pages.
pub(crate) const FIELD_SIDEBAR_SEARCH: u64 = 0x00E1_F105;

/// Whether built-in field `id` holds keyboard focus.
pub(crate) fn field_focused(arena: &UiArena, id: u64) -> bool {
    arena.focused_auto_field() == Some(id)
}

impl DocsApp {
    /// Stores an edit of a controlled field into the docs state.
    pub(crate) fn handle_field_change(&mut self, field: u64, text: &str) {
        let ig = &mut self.preview.ig_item;
        let slot = field.wrapping_sub(FIELD_IG_BASE);
        let target = match field {
            FIELD_PALETTE => {
                self.palette_selected = 0;
                self.palette_scroll_sync.set(true);
                &mut self.palette_query
            }
            FIELD_BLOCKS_SEARCH => &mut self.blocks.sidebar_query,
            FIELD_SIDEBAR_SEARCH => &mut self.sidebar_query,
            FIELD_AI_PROMPT => &mut self.ai_demo.prompt_text,
            FIELD_HOME_CHAT => &mut self.home.chat_input,
            FIELD_MD_EDITOR => {
                self.preview.pro.md_copied = false;
                &mut self.preview.pro.md_source
            }
            _ if slot < 6 => match slot {
                0 => &mut ig.ig_search,
                1 => &mut ig.ig_url,
                2 => &mut ig.ig_prompt,
                3 => {
                    ig.ig_code_ran = false;
                    &mut ig.ig_code_text
                }
                4 => &mut ig.ig_custom_note,
                _ => &mut ig.ig_rtl_query,
            },
            _ => {
                self.bridge_field_change(field, text);
                return;
            }
        };
        text.clone_into(target);
    }

    /// Enter on a controlled field: runs its send action, if it has one.
    pub(crate) fn handle_field_submit(&mut self, field: u64) {
        let action = match field {
            FIELD_AI_PROMPT => ACT_AI_PROMPT_SEND,
            FIELD_HOME_CHAT => ACT_HOME_CHAT_SEND,
            f if f == FIELD_IG_BASE + 2 => ACT_IG_SEND_PROMPT,
            FIELD_BLOCKS_SEARCH => {
                let q = self.blocks.sidebar_query.trim();
                if let Some(entry) = crate::blocks::catalog::BLOCKS
                    .iter()
                    .find(|b| crate::blocks::catalog::block_matches_query(b, q))
                {
                    self.blocks.selected_block = Some(entry.index);
                    self.blocks.cats_open[entry.category.index()] = true;
                    self.sync_browser_hash();
                }
                return;
            }
            FIELD_SIDEBAR_SEARCH => {
                let q = self.sidebar_query.trim();
                if let Some(doc) = crate::catalog::COMPONENTS
                    .iter()
                    .find(|d| crate::pages_components::component_matches_query(d, q))
                {
                    self.navigate_to(crate::Route::ComponentDetail(doc.id));
                }
                return;
            }
            // Enter runs the highlighted command (legacy palette key handling).
            FIELD_PALETTE => {
                use winit::keyboard::{ModifiersState, NamedKey};
                return self.on_key_named(NamedKey::Enter, ModifiersState::empty());
            }
            _ => return self.bridge_field_submit(field),
        };
        self.handle_action(action);
    }
}
