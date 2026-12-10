//! Action and keyboard handlers for `/docs/components/checkbox` and `/docs/components/combobox`.

use crate::previews::{
    ACT_CB_BASIC, ACT_CB_CONTROLLED, ACT_CB_DEMO_CARD, ACT_CB_DEMO_DESC, ACT_CB_DEMO_TERMS,
    ACT_CB_DESC, ACT_CB_GROUP_BASE, ACT_CB_INVALID, ACT_CB_RTL_BASE, ACT_CB_TABLE_ALL,
    ACT_CB_TABLE_ROW_BASE, ACT_COMBO_AUTOHI_PRESET_BASE, ACT_COMBO_BASE, ACT_LABEL_DEMO_TERMS,
    ACT_LABEL_FIELD_MONTH_NEXT, ACT_LABEL_FIELD_RESET, ACT_LABEL_FIELD_SAME_ADDR,
    ACT_LABEL_FIELD_SUBMIT, ACT_LABEL_FIELD_YEAR_NEXT, ACT_LABEL_FOCUS_BASE, ACT_LABEL_RTL_TERMS,
    ACT_SW_CARD_BASE, ACT_SW_DESC, ACT_SW_INVALID, ACT_SW_RTL_BASE, ACT_SW_SIZE_BASE,
    COMBO_SLOT_AUTOHI, COMBO_SLOT_CUSTOM, COMBO_SLOT_GROUPS, COMBO_SLOT_INPUT_GROUP,
    COMBO_SLOT_MULTI, COMBO_SLOT_POPUP, COMBO_SLOT_STRIDE,
};
use crate::{DocsApp, FocusedField};
use eayui_core::ActionId;

/// Returns the option labels used to resolve keyboard Enter/Arrow filtering for `slot`.
fn slot_labels(slot: u8) -> &'static [&'static str] {
    match slot {
        COMBO_SLOT_GROUPS => &[
            "America/New_York",
            "America/Chicago",
            "America/Los_Angeles",
            "Europe/London",
            "Europe/Berlin",
            "Europe/Paris",
            "Asia/Tokyo",
            "Asia/Singapore",
            "Asia/Jakarta",
        ],
        COMBO_SLOT_CUSTOM => &[
            "United States Dollar",
            "Euro",
            "Japanese Yen",
            "British Pound",
            "Indonesian Rupiah",
        ],
        COMBO_SLOT_POPUP => &[
            "United States",
            "United Kingdom",
            "Germany",
            "Japan",
            "Singapore",
            "Indonesia",
        ],
        COMBO_SLOT_INPUT_GROUP => &[
            "UTC-08:00 Pacific",
            "UTC-05:00 Eastern",
            "UTC+00:00 London",
            "UTC+07:00 Jakarta",
            "UTC+09:00 Tokyo",
        ],
        _ => &["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"],
    }
}

fn filtered_indices(slot: u8, query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    slot_labels(slot)
        .iter()
        .enumerate()
        .filter(|(_, lbl)| q.is_empty() || lbl.to_ascii_lowercase().contains(&q))
        .map(|(idx, _)| idx)
        .collect()
}

impl DocsApp {
    /// Closes every combobox dropdown cleanly (used on Escape and route navigation).
    pub(crate) fn close_all_comboboxes(&mut self) {
        self.preview.combobox_open = false;
        for inst in &mut self.preview.forms_demo.combos {
            inst.open = false;
        }
    }

    /// Handles all Checkbox and Combobox doc showcase actions.
    pub(crate) fn handle_forms_demo_actions(&mut self, action_id: ActionId) -> bool {
        let fd = &mut self.preview.forms_demo;
        match action_id {
            ACT_CB_DEMO_TERMS => fd.cb_demo_terms = !fd.cb_demo_terms,
            ACT_CB_DEMO_DESC => fd.cb_demo_desc = !fd.cb_demo_desc,
            ACT_CB_DEMO_CARD => fd.cb_demo_card = !fd.cb_demo_card,
            ACT_CB_CONTROLLED => fd.cb_controlled = !fd.cb_controlled,
            ACT_CB_INVALID => fd.cb_invalid_accepted = !fd.cb_invalid_accepted,
            ACT_CB_BASIC => fd.cb_basic = !fd.cb_basic,
            ACT_CB_DESC => fd.cb_desc = !fd.cb_desc,
            id if (ACT_CB_GROUP_BASE..ACT_CB_GROUP_BASE + 4).contains(&id) => {
                let idx = (id - ACT_CB_GROUP_BASE) as usize;
                fd.cb_group[idx] = !fd.cb_group[idx];
            }
            ACT_CB_TABLE_ALL => {
                let all_checked = fd.cb_table_rows.iter().all(|&v| v);
                fd.cb_table_rows = [!all_checked; 4];
            }
            id if (ACT_CB_TABLE_ROW_BASE..ACT_CB_TABLE_ROW_BASE + 4).contains(&id) => {
                let idx = (id - ACT_CB_TABLE_ROW_BASE) as usize;
                fd.cb_table_rows[idx] = !fd.cb_table_rows[idx];
            }
            id if (ACT_CB_RTL_BASE..ACT_CB_RTL_BASE + 3).contains(&id) => {
                let idx = (id - ACT_CB_RTL_BASE) as usize;
                fd.cb_rtl[idx] = !fd.cb_rtl[idx];
            }
            id if (ACT_COMBO_AUTOHI_PRESET_BASE..ACT_COMBO_AUTOHI_PRESET_BASE + 4)
                .contains(&id) =>
            {
                let presets = ["", "N", "Kit", "Ast"];
                let q = presets[(id - ACT_COMBO_AUTOHI_PRESET_BASE) as usize];
                let slot = COMBO_SLOT_AUTOHI as usize;
                fd.combos[slot].query = q.to_string();
                fd.combos[slot].open = true;
                fd.combos[slot].highlighted = Some(0);
                self.focused_field = Some(FocusedField::Combobox(COMBO_SLOT_AUTOHI));
            }
            id if (ACT_COMBO_BASE..ACT_COMBO_BASE + 11 * COMBO_SLOT_STRIDE).contains(&id) => {
                let rel = id - ACT_COMBO_BASE;
                let slot = (rel / COMBO_SLOT_STRIDE) as u8;
                let offset = rel % COMBO_SLOT_STRIDE;
                self.handle_combo_slot_action(slot, offset);
            }
            ACT_LABEL_DEMO_TERMS => fd.label_demo_terms = !fd.label_demo_terms,
            ACT_LABEL_RTL_TERMS => fd.label_rtl_terms = !fd.label_rtl_terms,
            ACT_LABEL_FIELD_MONTH_NEXT => fd.label_field_month = (fd.label_field_month + 1) % 12,
            ACT_LABEL_FIELD_YEAR_NEXT => fd.label_field_year = (fd.label_field_year + 1) % 5,
            ACT_LABEL_FIELD_SAME_ADDR => fd.label_field_same_addr = !fd.label_field_same_addr,
            ACT_LABEL_FIELD_SUBMIT => fd.label_field_submitted = true,
            ACT_LABEL_FIELD_RESET => {
                fd.label_inputs[1] = "Evil Rabbit".to_string();
                fd.label_inputs[2] = "1234 5678 9012 3456".to_string();
                fd.label_inputs[3] = "123".to_string();
                fd.label_inputs[4].clear();
                fd.label_field_month = 5;
                fd.label_field_year = 2;
                fd.label_field_same_addr = true;
                fd.label_field_submitted = false;
                self.focused_field = None;
            }
            id if (ACT_LABEL_FOCUS_BASE..ACT_LABEL_FOCUS_BASE + 6).contains(&id) => {
                let slot = (id - ACT_LABEL_FOCUS_BASE) as u8;
                fd.label_email_focused = slot == 0;
                self.focused_field = Some(FocusedField::LabelField(slot));
            }
            ACT_SW_DESC => fd.sw_desc = !fd.sw_desc,
            id if (ACT_SW_CARD_BASE..ACT_SW_CARD_BASE + 3).contains(&id) => {
                let idx = (id - ACT_SW_CARD_BASE) as usize;
                fd.sw_cards[idx] = !fd.sw_cards[idx];
            }
            ACT_SW_INVALID => fd.sw_invalid_accepted = !fd.sw_invalid_accepted,
            id if (ACT_SW_SIZE_BASE..ACT_SW_SIZE_BASE + 3).contains(&id) => {
                let idx = (id - ACT_SW_SIZE_BASE) as usize;
                fd.sw_sizes[idx] = !fd.sw_sizes[idx];
            }
            id if (ACT_SW_RTL_BASE..ACT_SW_RTL_BASE + 3).contains(&id) => {
                let idx = (id - ACT_SW_RTL_BASE) as usize;
                fd.sw_rtl[idx] = !fd.sw_rtl[idx];
            }
            _ => return false,
        }
        true
    }

    fn handle_combo_slot_action(&mut self, slot: u8, offset: ActionId) {
        let s_idx = slot as usize;
        match offset {
            // Toggle open/close
            0 => {
                let next = !self.preview.forms_demo.combos[s_idx].open;
                self.close_all_comboboxes();
                self.preview.forms_demo.combos[s_idx].open = next;
                self.focused_field = if next {
                    Some(FocusedField::Combobox(slot))
                } else {
                    None
                };
            }
            // Input click: open & focus for typing
            1 => {
                let was_open = self.preview.forms_demo.combos[s_idx].open;
                self.close_all_comboboxes();
                self.preview.forms_demo.combos[s_idx].open = true;
                if !was_open {
                    self.preview.forms_demo.combos[s_idx].highlighted = Some(0);
                }
                self.focused_field = Some(FocusedField::Combobox(slot));
            }
            // Clear selection and query
            2 => {
                if slot == COMBO_SLOT_MULTI {
                    self.preview.forms_demo.combo_multi_selected.clear();
                } else {
                    self.preview.forms_demo.combos[s_idx].selected = None;
                }
                self.preview.forms_demo.combos[s_idx].query.clear();
                self.preview.forms_demo.combos[s_idx].highlighted = Some(0);
            }
            // Dismiss backdrop
            3 => {
                self.preview.forms_demo.combos[s_idx].open = false;
                if self.focused_field == Some(FocusedField::Combobox(slot)) {
                    self.focused_field = None;
                }
            }
            // Select option (`4..16`)
            4..=15 => {
                let opt_idx = (offset - 4) as usize;
                self.select_combo_option(slot, opt_idx);
            }
            // Remove chip (`16..26`)
            16..=25 => {
                let opt_idx = (offset - 16) as usize;
                if slot == COMBO_SLOT_MULTI {
                    self.preview
                        .forms_demo
                        .combo_multi_selected
                        .retain(|&i| i != opt_idx);
                }
            }
            _ => {}
        }
    }

    fn select_combo_option(&mut self, slot: u8, opt_idx: usize) {
        let s_idx = slot as usize;
        if slot == COMBO_SLOT_MULTI {
            let list = &mut self.preview.forms_demo.combo_multi_selected;
            if let Some(pos) = list.iter().position(|&i| i == opt_idx) {
                list.remove(pos);
            } else {
                list.push(opt_idx);
            }
            self.preview.forms_demo.combos[s_idx].query.clear();
        } else {
            self.preview.forms_demo.combos[s_idx].selected = Some(opt_idx);
            self.preview.forms_demo.combos[s_idx].query.clear();
            self.preview.forms_demo.combos[s_idx].open = false;
            if self.focused_field == Some(FocusedField::Combobox(slot)) {
                self.focused_field = None;
            }
        }
    }

    /// Appends typed text to the focused combobox query and opens its menu.
    pub(crate) fn handle_combo_text_input(&mut self, slot: u8, text_str: &str) {
        let s_idx = slot as usize;
        if let Some(inst) = self.preview.forms_demo.combos.get_mut(s_idx) {
            inst.query.push_str(text_str);
            inst.open = true;
            inst.highlighted = Some(0);
        }
    }

    /// Handles Backspace inside a focused combobox (deletes query char or pops last chip).
    pub(crate) fn handle_combo_backspace(&mut self, slot: u8) {
        let s_idx = slot as usize;
        if let Some(inst) = self.preview.forms_demo.combos.get_mut(s_idx) {
            if inst.query.pop().is_none() && slot == COMBO_SLOT_MULTI {
                self.preview.forms_demo.combo_multi_selected.pop();
            }
            inst.highlighted = Some(0);
        }
    }

    /// Moves the highlighted option up/down inside a focused combobox.
    pub(crate) fn handle_combo_arrow(&mut self, slot: u8, delta: isize) {
        let s_idx = slot as usize;
        let query = self.preview.forms_demo.combos[s_idx].query.clone();
        let count = filtered_indices(slot, &query).len();
        if count == 0 {
            return;
        }
        let inst = &mut self.preview.forms_demo.combos[s_idx];
        inst.open = true;
        let cur = inst.highlighted.unwrap_or(0) as isize;
        let next = (cur + delta).rem_euclid(count as isize) as usize;
        inst.highlighted = Some(next);
    }

    /// Selects the currently highlighted filtered option when pressing Enter.
    pub(crate) fn handle_combo_enter(&mut self, slot: u8) {
        let s_idx = slot as usize;
        let query = self.preview.forms_demo.combos[s_idx].query.clone();
        let matches = filtered_indices(slot, &query);
        if matches.is_empty() {
            return;
        }
        let hi = self.preview.forms_demo.combos[s_idx]
            .highlighted
            .unwrap_or(0)
            .min(matches.len() - 1);
        let orig_idx = matches[hi];
        self.select_combo_option(slot, orig_idx);
    }

    /// Appends typed text to a focused Label/Field demo input slot.
    pub(crate) fn handle_label_text_input(&mut self, slot: u8, text_str: &str) {
        if let Some(buf) = self.preview.forms_demo.label_inputs.get_mut(slot as usize) {
            buf.push_str(text_str);
            self.preview.forms_demo.label_field_submitted = false;
        }
    }

    /// Deletes the last character from a focused Label/Field demo input slot.
    pub(crate) fn handle_label_backspace(&mut self, slot: u8) {
        if let Some(buf) = self.preview.forms_demo.label_inputs.get_mut(slot as usize) {
            buf.pop();
            self.preview.forms_demo.label_field_submitted = false;
        }
    }
}
