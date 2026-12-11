//! Action and text-input handlers for the `InputGroup` and `Item` showcase pages.

use crate::previews::*;
use crate::{DocsApp, FocusedField};
use eayui_core::ActionId;

impl DocsApp {
    pub(crate) fn handle_ig_item_actions(&mut self, action_id: ActionId) -> bool {
        let s = &mut self.preview.ig_item;
        match action_id {
            id if (ACT_IG_FOCUS_BASE..ACT_IG_FOCUS_BASE + 6).contains(&id) => {
                let slot = (id - ACT_IG_FOCUS_BASE) as u8;
                s.ig_focused_slot = Some(slot);
                self.focused_field = Some(FocusedField::InputGroupField(slot));
            }
            ACT_IG_MODE_TOGGLE => {
                s.ig_mode_open = !s.ig_mode_open;
            }
            id if (ACT_IG_MODE_OPT_BASE..ACT_IG_MODE_OPT_BASE + 3).contains(&id) => {
                s.ig_mode_idx = (id - ACT_IG_MODE_OPT_BASE) as usize;
                s.ig_mode_open = false;
            }
            ACT_IG_SEND_PROMPT => {
                s.ig_send_count = s.ig_send_count.saturating_add(1);
                s.ig_prompt.clear();
            }
            ACT_IG_COPY_TOGGLE => {
                s.ig_copied = !s.ig_copied;
            }
            ACT_IG_STAR_TOGGLE => {
                s.ig_starred = !s.ig_starred;
            }
            ACT_IG_DD_TOGGLE => {
                s.ig_dropdown_open = !s.ig_dropdown_open;
            }
            id if (ACT_IG_DD_OPT_BASE..ACT_IG_DD_OPT_BASE + 3).contains(&id) => {
                let choices = ["Documentation", "Blog Posts", "Changelog"];
                let idx = (id - ACT_IG_DD_OPT_BASE) as usize;
                s.ig_dropdown_choice = choices[idx.min(choices.len() - 1)];
                s.ig_dropdown_open = false;
            }
            ACT_IG_CODE_RUN => {
                s.ig_code_ran = !s.ig_code_ran;
            }
            ACT_IG_CODE_COPY => {
                s.ig_code_copied = !s.ig_code_copied;
            }
            ACT_IG_CUSTOM_EXPAND => {
                s.ig_custom_expanded = !s.ig_custom_expanded;
            }
            ACT_ITEM_BASIC_ACTION => {
                s.item_basic_clicks = s.item_basic_clicks.saturating_add(1);
            }
            ACT_ITEM_VERIFIED_CLICK => {
                s.item_verified_clicked = !s.item_verified_clicked;
            }
            ACT_ITEM_SECURITY_TOGGLE => {
                s.item_security_enabled = !s.item_security_enabled;
            }
            id if (ACT_ITEM_INVITE_BASE..ACT_ITEM_INVITE_BASE + 3).contains(&id) => {
                let idx = (id - ACT_ITEM_INVITE_BASE) as usize;
                s.item_avatar_invited[idx] = !s.item_avatar_invited[idx];
            }
            id if (ACT_ITEM_TRACK_BASE..ACT_ITEM_TRACK_BASE + 3).contains(&id) => {
                s.item_active_track = (id - ACT_ITEM_TRACK_BASE) as usize;
            }
            id if (ACT_ITEM_LINK_BASE..ACT_ITEM_LINK_BASE + 3).contains(&id) => {
                let titles = [
                    "Visit our documentation",
                    "External resource",
                    "Security & Privacy Guide",
                ];
                let idx = (id - ACT_ITEM_LINK_BASE) as usize;
                s.item_last_link = titles[idx.min(titles.len() - 1)];
            }
            ACT_ITEM_DD_TOGGLE => {
                s.item_dropdown_open = !s.item_dropdown_open;
            }
            id if (ACT_ITEM_DD_OPT_BASE..ACT_ITEM_DD_OPT_BASE + 3).contains(&id) => {
                s.item_dropdown_selected = (id - ACT_ITEM_DD_OPT_BASE) as usize;
                s.item_dropdown_open = false;
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn handle_ig_text_input(&mut self, slot: u8, text_str: &str) {
        let s = &mut self.preview.ig_item;
        match slot {
            0 => s.ig_search.push_str(text_str),
            1 => s.ig_url.push_str(text_str),
            2 => s.ig_prompt.push_str(text_str),
            3 => {
                s.ig_code_text.push_str(text_str);
                s.ig_code_ran = false;
            }
            4 => s.ig_custom_note.push_str(text_str),
            _ => s.ig_rtl_query.push_str(text_str),
        }
    }

    pub(crate) fn handle_ig_backspace(&mut self, slot: u8) {
        let s = &mut self.preview.ig_item;
        match slot {
            0 => {
                s.ig_search.pop();
            }
            1 => {
                s.ig_url.pop();
            }
            2 => {
                s.ig_prompt.pop();
            }
            3 => {
                s.ig_code_text.pop();
            }
            4 => {
                s.ig_custom_note.pop();
            }
            _ => {
                s.ig_rtl_query.pop();
            }
        }
    }
}
