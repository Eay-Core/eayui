//! Action, keyboard, and slider-drag handlers for `/docs/components/form-field`
//! (`Field`) and `/docs/components/tabs` (`Tabs`).

use crate::previews::ft_state::*;
use crate::{DocsApp, FocusedField};
use eayui_components::slider_value_from_ratio;
use eayui_core::ActionId;

impl DocsApp {
    pub(crate) fn close_ft_overlays(&mut self) {
        let ft = &mut self.preview.ft;
        ft.hero_month_open = false;
        ft.hero_year_open = false;
        ft.demo_dept_open = false;
        ft.focused_slot = None;
    }

    pub(crate) fn handle_ft_actions(&mut self, action_id: ActionId) -> bool {
        let ft = &mut self.preview.ft;
        match action_id {
            id if (ACT_FT_FOCUS_BASE..ACT_FT_FOCUS_BASE + u64::from(FT_FOCUS_COUNT))
                .contains(&id) =>
            {
                let slot = (id - ACT_FT_FOCUS_BASE) as u8;
                ft.focused_slot = Some(slot);
                ft.hero_status = None;
                ft.tabs_hero_saved = None;
                self.focused_field = Some(FocusedField::FtField(slot));
            }
            ACT_FT_HERO_MONTH_TOGGLE => {
                ft.hero_month_open = !ft.hero_month_open;
                ft.hero_year_open = false;
                ft.demo_dept_open = false;
            }
            id if (ACT_FT_HERO_MONTH_OPT_BASE..ACT_FT_HERO_MONTH_OPT_BASE + 6).contains(&id) => {
                ft.hero_month_idx = (id - ACT_FT_HERO_MONTH_OPT_BASE) as usize;
                ft.hero_month_open = false;
            }
            ACT_FT_HERO_YEAR_TOGGLE => {
                ft.hero_year_open = !ft.hero_year_open;
                ft.hero_month_open = false;
                ft.demo_dept_open = false;
            }
            id if (ACT_FT_HERO_YEAR_OPT_BASE..ACT_FT_HERO_YEAR_OPT_BASE + 5).contains(&id) => {
                ft.hero_year_idx = (id - ACT_FT_HERO_YEAR_OPT_BASE) as usize;
                ft.hero_year_open = false;
            }
            ACT_FT_HERO_BILLING_SAME => {
                ft.hero_billing_same = !ft.hero_billing_same;
            }
            ACT_FT_HERO_SUBMIT => {
                ft.hero_status = Some("Payment details saved securely.");
            }
            ACT_FT_HERO_CANCEL => {
                ft.hero_card_name = "Evil Rabbit".to_string();
                ft.hero_card_number = "1234 5678 9012 3411".to_string();
                ft.hero_cvv = "123".to_string();
                ft.hero_comments.clear();
                ft.hero_billing_same = true;
                ft.hero_status = Some("Form reset to defaults.");
            }
            ACT_FT_SELECT_TOGGLE => {
                ft.demo_dept_open = !ft.demo_dept_open;
                ft.hero_month_open = false;
                ft.hero_year_open = false;
            }
            id if (ACT_FT_SELECT_OPT_BASE..ACT_FT_SELECT_OPT_BASE + 5).contains(&id) => {
                ft.demo_dept_idx = Some((id - ACT_FT_SELECT_OPT_BASE) as usize);
                ft.demo_dept_open = false;
            }
            ACT_FT_SLIDER_DRAG => {
                ft.demo_budget = if ft.demo_budget >= 950.0 {
                    200.0
                } else {
                    (ft.demo_budget + 100.0).min(1000.0)
                };
            }
            id if (ACT_FT_CB_BASE..ACT_FT_CB_BASE + 3).contains(&id) => {
                let idx = (id - ACT_FT_CB_BASE) as usize;
                ft.demo_cbs[idx] = !ft.demo_cbs[idx];
            }
            id if (ACT_FT_RADIO_BASE..ACT_FT_RADIO_BASE + 3).contains(&id) => {
                ft.demo_radio = (id - ACT_FT_RADIO_BASE) as usize;
            }
            ACT_FT_SWITCH_2FA => {
                ft.demo_2fa = !ft.demo_2fa;
            }
            id if (ACT_FT_CHOICE_CARD_BASE..ACT_FT_CHOICE_CARD_BASE + 2).contains(&id) => {
                ft.demo_choice_card = (id - ACT_FT_CHOICE_CARD_BASE) as usize;
            }
            id if (ACT_FT_GROUP_CB_BASE..ACT_FT_GROUP_CB_BASE + 2).contains(&id) => {
                let idx = (id - ACT_FT_GROUP_CB_BASE) as usize;
                ft.demo_group_cbs[idx] = !ft.demo_group_cbs[idx];
            }
            ACT_FT_RTL_SWITCH => {
                ft.demo_rtl_notify = !ft.demo_rtl_notify;
            }
            id if (ACT_FT_RESP_ORIENT_BASE..ACT_FT_RESP_ORIENT_BASE + 3).contains(&id) => {
                ft.demo_resp_orient = (id - ACT_FT_RESP_ORIENT_BASE) as usize;
            }
            ACT_FT_RESP_WIDTH_TOGGLE => {
                ft.demo_resp_wide = !ft.demo_resp_wide;
            }
            ACT_FT_VAL_MODE_CYCLE => {
                ft.demo_val_mode = (ft.demo_val_mode + 1) % 3;
            }
            id if (ACT_FT_TABS_HERO_BASE..ACT_FT_TABS_HERO_BASE + 2).contains(&id) => {
                ft.tabs_hero_idx = (id - ACT_FT_TABS_HERO_BASE) as usize;
                ft.tabs_hero_saved = None;
            }
            ACT_FT_TABS_HERO_SAVE => {
                ft.tabs_hero_saved = Some(if ft.tabs_hero_idx == 0 {
                    "Account changes saved."
                } else {
                    "Password updated."
                });
            }
            id if (ACT_FT_TABS_LINE_BASE..ACT_FT_TABS_LINE_BASE + 3).contains(&id) => {
                ft.tabs_line_idx = (id - ACT_FT_TABS_LINE_BASE) as usize;
            }
            id if (ACT_FT_TABS_VERT_BASE..ACT_FT_TABS_VERT_BASE + 3).contains(&id) => {
                ft.tabs_vert_idx = (id - ACT_FT_TABS_VERT_BASE) as usize;
            }
            id if (ACT_FT_TABS_DIS_BASE..ACT_FT_TABS_DIS_BASE + 3).contains(&id) => {
                let idx = (id - ACT_FT_TABS_DIS_BASE) as usize;
                if idx != 2 {
                    ft.tabs_dis_idx = idx;
                }
            }
            id if (ACT_FT_TABS_ICON_BASE..ACT_FT_TABS_ICON_BASE + 3).contains(&id) => {
                ft.tabs_icon_idx = (id - ACT_FT_TABS_ICON_BASE) as usize;
            }
            id if (ACT_FT_TABS_RTL_BASE..ACT_FT_TABS_RTL_BASE + 3).contains(&id) => {
                ft.tabs_rtl_idx = (id - ACT_FT_TABS_RTL_BASE) as usize;
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn handle_ft_drag(&mut self, action_id: ActionId, ratio_x: f32) -> bool {
        if action_id == ACT_FT_SLIDER_DRAG {
            self.preview.ft.demo_budget =
                slider_value_from_ratio(ratio_x, 100.0, 1000.0, Some(25.0));
            return true;
        }
        false
    }

    pub(crate) fn ft_slot_mut(&mut self, slot: u8) -> Option<&mut String> {
        let ft = &mut self.preview.ft;
        Some(match slot {
            0 => &mut ft.hero_card_name,
            1 => &mut ft.hero_card_number,
            2 => &mut ft.hero_cvv,
            3 => &mut ft.hero_comments,
            4 => &mut ft.demo_username,
            5 => &mut ft.demo_feedback,
            6 => &mut ft.demo_street,
            7 => &mut ft.demo_city,
            8 => &mut ft.demo_zip,
            9 => &mut ft.demo_group_email,
            10 => &mut ft.demo_rtl_name,
            11 => &mut ft.demo_resp_name,
            12 => &mut ft.demo_val_email,
            13 => &mut ft.tabs_account_name,
            14 => &mut ft.tabs_account_user,
            15 => &mut ft.tabs_pw_current,
            16 => &mut ft.tabs_pw_new,
            _ => return None,
        })
    }

    pub(crate) fn handle_ft_text_input(&mut self, slot: u8, s: &str) {
        if let Some(buf) = self.ft_slot_mut(slot) {
            buf.push_str(s);
        }
    }

    pub(crate) fn handle_ft_backspace(&mut self, slot: u8) {
        if let Some(buf) = self.ft_slot_mut(slot) {
            buf.pop();
        }
    }
}
