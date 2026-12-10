//! Interactive state, action IDs, and event handlers for the Home landing showcase.

use crate::{DocsApp, FocusedField};
use eayui_components::slider_value_from_ratio;
use eayui_core::ActionId;

// ---------------------------------------------------------------------------
// Home Action IDs (4000..4199 — isolated from preview & palette ranges)
// ---------------------------------------------------------------------------

pub(crate) const ACT_HOME_REPLAY_MOTION: ActionId = 4000;
pub(crate) const ACT_HOME_HERO_ACCENT_BASE: ActionId = 4002; // 4002..4008 (6 accents)

// Col 1: Controls, Menus, Savings
pub(crate) const ACT_HOME_CTRL_BTN_BASE: ActionId = 4010; // 4010..4013
pub(crate) const ACT_HOME_CTRL_NAME_FOCUS: ActionId = 4014;
pub(crate) const ACT_HOME_CTRL_MSG_FOCUS: ActionId = 4015;
pub(crate) const ACT_HOME_CTRL_BADGE_BASE: ActionId = 4016; // 4016..4019
pub(crate) const ACT_HOME_CTRL_SPINNER_TOGGLE: ActionId = 4019;
pub(crate) const ACT_HOME_NAV_PLAN_BASE: ActionId = 4020; // 4020..4025
pub(crate) const ACT_HOME_NAV_ACCT_BASE: ActionId = 4025; // 4025..4030
pub(crate) const ACT_HOME_SAVINGS_RET_INC: ActionId = 4030;
pub(crate) const ACT_HOME_SAVINGS_RET_DEC: ActionId = 4031;
pub(crate) const ACT_HOME_SAVINGS_REAL_INC: ActionId = 4032;
pub(crate) const ACT_HOME_SAVINGS_REAL_DEC: ActionId = 4033;

// Col 2: Contribution History, Claimable Balance, Q2 Dividend Income
pub(crate) const ACT_HOME_CONTRIB_BAR_BASE: ActionId = 4040; // 4040..4046
pub(crate) const ACT_HOME_CONTRIB_RANGE_TOGGLE: ActionId = 4047;
pub(crate) const ACT_HOME_CONTRIB_REPORT_TOGGLE: ActionId = 4048;
pub(crate) const ACT_HOME_CLAIM_TOGGLE: ActionId = 4050;
pub(crate) const ACT_HOME_DIVIDEND_SEL_BASE: ActionId = 4052; // 4052..4056

// Col 3: Milestone, Payout Threshold, Account Access
pub(crate) const ACT_HOME_GOAL_NAME_FOCUS: ActionId = 4060;
pub(crate) const ACT_HOME_GOAL_AMT_CYCLE: ActionId = 4061;
pub(crate) const ACT_HOME_GOAL_DATE_CYCLE: ActionId = 4062;
pub(crate) const ACT_HOME_GOAL_CREATE: ActionId = 4063;
pub(crate) const ACT_HOME_GOAL_CANCEL: ActionId = 4064;
pub(crate) const ACT_HOME_PAYOUT_CURR_TOGGLE: ActionId = 4065;
pub(crate) const ACT_HOME_PAYOUT_CURR_OPT_BASE: ActionId = 4066; // 4066..4070
pub(crate) const ACT_HOME_PAYOUT_SLIDER: ActionId = 4070;
pub(crate) const ACT_HOME_PAYOUT_NOTES_FOCUS: ActionId = 4071;
pub(crate) const ACT_HOME_PAYOUT_SAVE: ActionId = 4072;
pub(crate) const ACT_HOME_ACCT_PW_TOGGLE: ActionId = 4073;
pub(crate) const ACT_HOME_ACCT_UPDATE: ActionId = 4074;
pub(crate) const ACT_HOME_ACCT_DANGER_TOGGLE: ActionId = 4075;

// Col 4: QR Mobile Connect, Live Chat, Payments
pub(crate) const ACT_HOME_QR_SCAN_TOGGLE: ActionId = 4080;
pub(crate) const ACT_HOME_QR_REFRESH: ActionId = 4081;
pub(crate) const ACT_HOME_CHAT_RESET: ActionId = 4082;
pub(crate) const ACT_HOME_CHAT_INPUT_FOCUS: ActionId = 4083;
pub(crate) const ACT_HOME_CHAT_SEND: ActionId = 4084;
pub(crate) const ACT_HOME_CHAT_PROMPT_BASE: ActionId = 4085; // 4085..4088
pub(crate) const ACT_HOME_PAYMENT_TILE_BASE: ActionId = 4090; // 4090..4093

// Col 5: Distribute Track, Analytics Sparkline, Notifications, Power Usage
pub(crate) const ACT_HOME_RELEASE_START: ActionId = 4100;
pub(crate) const ACT_HOME_ANALYTICS_RANGE: ActionId = 4102;
pub(crate) const ACT_HOME_NOTIF_TOGGLE_BASE: ActionId = 4105; // 4105..4109
pub(crate) const ACT_HOME_NOTIF_SAVE: ActionId = 4109;
pub(crate) const ACT_HOME_POWER_BAR_BASE: ActionId = 4110; // 4110..4118

/// Persistent interactive state for all 15 bento cards on the Home page.
#[derive(Debug, Clone)]
pub(crate) struct HomeState {
    pub(crate) anim_generation: u64,
    // Col 1
    pub(crate) ctrl_active_btn: usize,
    pub(crate) ctrl_clicks: usize,
    pub(crate) ctrl_name: String,
    pub(crate) ctrl_message: String,
    pub(crate) ctrl_active_badge: usize,
    pub(crate) ctrl_spinning: bool,
    pub(crate) plan_selected: usize,
    pub(crate) acct_selected: usize,
    pub(crate) retirement_saved: f32,
    pub(crate) real_estate_saved: f32,
    // Col 2
    pub(crate) contrib_selected: usize,
    pub(crate) contrib_yearly: bool,
    pub(crate) contrib_report_open: bool,
    pub(crate) balance_claimed: bool,
    pub(crate) dividend_selected: usize,
    // Col 3
    pub(crate) goal_name: String,
    pub(crate) goal_amount_idx: usize,
    pub(crate) goal_date_idx: usize,
    pub(crate) goal_created_msg: Option<String>,
    pub(crate) payout_curr_open: bool,
    pub(crate) payout_curr_idx: usize,
    pub(crate) payout_threshold: f32,
    pub(crate) payout_notes: String,
    pub(crate) payout_saved: bool,
    pub(crate) acct_pw_visible: bool,
    pub(crate) acct_security_updated: bool,
    pub(crate) acct_danger_open: bool,
    // Col 4
    pub(crate) qr_state: u8, // 0 = ready, 1 = scanning, 2 = paired
    pub(crate) qr_seed: u32,
    pub(crate) chat_input: String,
    pub(crate) chat_messages: Vec<(bool, String)>, // (is_user, body)
    pub(crate) payment_expanded: Option<usize>,
    // Col 5
    pub(crate) release_stage: u8, // 0 = idle, 1 = uploading, 2 = queued
    pub(crate) analytics_range: usize, // 0 = 7D, 1 = 30D, 2 = 90D
    pub(crate) notifs: [bool; 4],
    pub(crate) notifs_saved: bool,
    pub(crate) power_selected: usize,
}

impl Default for HomeState {
    fn default() -> Self {
        Self {
            anim_generation: 0,
            ctrl_active_btn: 0,
            ctrl_clicks: 0,
            ctrl_name: String::new(),
            ctrl_message: String::new(),
            ctrl_active_badge: 0,
            ctrl_spinning: true,
            plan_selected: 0,
            acct_selected: 1,
            retirement_saved: 273_000.0,
            real_estate_saved: 27_200.0,
            contrib_selected: 1,
            contrib_yearly: false,
            contrib_report_open: false,
            balance_claimed: false,
            dividend_selected: 0,
            goal_name: String::new(),
            goal_amount_idx: 0,
            goal_date_idx: 0,
            goal_created_msg: None,
            payout_curr_open: false,
            payout_curr_idx: 0,
            payout_threshold: 2_500.0,
            payout_notes: String::new(),
            payout_saved: false,
            acct_pw_visible: false,
            acct_security_updated: false,
            acct_danger_open: false,
            qr_state: 0,
            qr_seed: 0x5EED_2026,
            chat_input: String::new(),
            chat_messages: Vec::new(),
            payment_expanded: Some(0),
            release_stage: 0,
            analytics_range: 1,
            notifs: [true, true, false, false],
            notifs_saved: false,
            power_selected: 5,
        }
    }
}

pub(crate) const GOAL_AMOUNTS: [(&str, f32); 4] = [
    ("$15,000", 15_000.0),
    ("$25,000", 25_000.0),
    ("$50,000", 50_000.0),
    ("$100,000", 100_000.0),
];

pub(crate) const GOAL_DATES: [&str; 4] = ["Dec 2026", "Jun 2027", "Dec 2027", "Jun 2028"];

pub(crate) const PAYOUT_CURRENCIES: [(&str, &str); 4] = [
    ("USD — United States Dollar", "$"),
    ("EUR — Euro", "EUR "),
    ("GBP — British Pound", "GBP "),
    ("JPY — Japanese Yen", "JPY "),
];

pub(crate) const QUICK_CHAT_PROMPTS: [&str; 3] = [
    "Build a GPU chart",
    "Tune spring physics",
    "Customize theme tokens",
];

impl DocsApp {
    /// Handles all interactive actions dispatched from the Home landing bento grid.
    pub(crate) fn handle_home_actions(&mut self, action_id: ActionId) -> bool {
        if !(4000..4200).contains(&action_id) {
            return false;
        }
        match action_id {
            ACT_HOME_REPLAY_MOTION => {
                self.home.anim_generation = self.home.anim_generation.wrapping_add(1);
            }
            id if (ACT_HOME_HERO_ACCENT_BASE..ACT_HOME_HERO_ACCENT_BASE + 6).contains(&id) => {
                self.accent_idx = (id - ACT_HOME_HERO_ACCENT_BASE) as usize;
                self.rebuild_theme();
            }
            id if (ACT_HOME_CTRL_BTN_BASE..ACT_HOME_CTRL_BTN_BASE + 3).contains(&id) => {
                self.home.ctrl_active_btn = (id - ACT_HOME_CTRL_BTN_BASE) as usize;
                self.home.ctrl_clicks += 1;
            }
            ACT_HOME_CTRL_NAME_FOCUS => {
                self.toggle_home_focus(FocusedField::HomeCtrlName);
            }
            ACT_HOME_CTRL_MSG_FOCUS => {
                self.toggle_home_focus(FocusedField::HomeCtrlMsg);
            }
            id if (ACT_HOME_CTRL_BADGE_BASE..ACT_HOME_CTRL_BADGE_BASE + 3).contains(&id) => {
                self.home.ctrl_active_badge = (id - ACT_HOME_CTRL_BADGE_BASE) as usize;
            }
            ACT_HOME_CTRL_SPINNER_TOGGLE => {
                self.home.ctrl_spinning = !self.home.ctrl_spinning;
            }
            id if (ACT_HOME_NAV_PLAN_BASE..ACT_HOME_NAV_PLAN_BASE + 5).contains(&id) => {
                self.home.plan_selected = (id - ACT_HOME_NAV_PLAN_BASE) as usize;
            }
            id if (ACT_HOME_NAV_ACCT_BASE..ACT_HOME_NAV_ACCT_BASE + 5).contains(&id) => {
                self.home.acct_selected = (id - ACT_HOME_NAV_ACCT_BASE) as usize;
            }
            ACT_HOME_SAVINGS_RET_INC => {
                self.home.retirement_saved = (self.home.retirement_saved + 21_000.0).min(420_000.0);
            }
            ACT_HOME_SAVINGS_RET_DEC => {
                self.home.retirement_saved = (self.home.retirement_saved - 21_000.0).max(42_000.0);
            }
            ACT_HOME_SAVINGS_REAL_INC => {
                self.home.real_estate_saved = (self.home.real_estate_saved + 8_500.0).min(85_000.0);
            }
            ACT_HOME_SAVINGS_REAL_DEC => {
                self.home.real_estate_saved = (self.home.real_estate_saved - 8_500.0).max(8_500.0);
            }
            id if (ACT_HOME_CONTRIB_BAR_BASE..ACT_HOME_CONTRIB_BAR_BASE + 5).contains(&id) => {
                self.home.contrib_selected = (id - ACT_HOME_CONTRIB_BAR_BASE) as usize;
            }
            ACT_HOME_CONTRIB_RANGE_TOGGLE => {
                self.home.contrib_yearly = !self.home.contrib_yearly;
            }
            ACT_HOME_CONTRIB_REPORT_TOGGLE => {
                self.home.contrib_report_open = !self.home.contrib_report_open;
            }
            ACT_HOME_CLAIM_TOGGLE => {
                self.home.balance_claimed = !self.home.balance_claimed;
            }
            id if (ACT_HOME_DIVIDEND_SEL_BASE..ACT_HOME_DIVIDEND_SEL_BASE + 4).contains(&id) => {
                self.home.dividend_selected = (id - ACT_HOME_DIVIDEND_SEL_BASE) as usize;
            }
            ACT_HOME_GOAL_NAME_FOCUS => {
                self.toggle_home_focus(FocusedField::HomeGoalName);
            }
            ACT_HOME_GOAL_AMT_CYCLE => {
                self.home.goal_amount_idx = (self.home.goal_amount_idx + 1) % GOAL_AMOUNTS.len();
                self.home.goal_created_msg = None;
            }
            ACT_HOME_GOAL_DATE_CYCLE => {
                self.home.goal_date_idx = (self.home.goal_date_idx + 1) % GOAL_DATES.len();
                self.home.goal_created_msg = None;
            }
            ACT_HOME_GOAL_CREATE => {
                let title = if self.home.goal_name.trim().is_empty() {
                    "New Milestone"
                } else {
                    self.home.goal_name.trim()
                };
                let amt = GOAL_AMOUNTS[self.home.goal_amount_idx].0;
                let dt = GOAL_DATES[self.home.goal_date_idx];
                self.home.goal_created_msg = Some(format!("Saved \"{title}\" ({amt} by {dt})"));
                self.focused_field = None;
            }
            ACT_HOME_GOAL_CANCEL => {
                self.home.goal_name.clear();
                self.home.goal_created_msg = None;
                self.focused_field = None;
            }
            ACT_HOME_PAYOUT_CURR_TOGGLE => {
                self.home.payout_curr_open = !self.home.payout_curr_open;
            }
            id if (ACT_HOME_PAYOUT_CURR_OPT_BASE..ACT_HOME_PAYOUT_CURR_OPT_BASE + 4)
                .contains(&id) =>
            {
                self.home.payout_curr_idx = (id - ACT_HOME_PAYOUT_CURR_OPT_BASE) as usize;
                self.home.payout_curr_open = false;
                self.home.payout_saved = false;
            }
            ACT_HOME_PAYOUT_SLIDER => {
                self.home.payout_threshold = if self.home.payout_threshold >= 9_500.0 {
                    500.0
                } else {
                    (self.home.payout_threshold + 750.0).min(10_000.0)
                };
                self.home.payout_saved = false;
            }
            ACT_HOME_PAYOUT_NOTES_FOCUS => {
                self.toggle_home_focus(FocusedField::HomePayoutNotes);
            }
            ACT_HOME_PAYOUT_SAVE => {
                self.home.payout_saved = true;
                self.focused_field = None;
            }
            ACT_HOME_ACCT_PW_TOGGLE => {
                self.home.acct_pw_visible = !self.home.acct_pw_visible;
            }
            ACT_HOME_ACCT_UPDATE => {
                self.home.acct_security_updated = !self.home.acct_security_updated;
            }
            ACT_HOME_ACCT_DANGER_TOGGLE => {
                self.home.acct_danger_open = !self.home.acct_danger_open;
            }
            ACT_HOME_QR_SCAN_TOGGLE => {
                self.home.qr_state = (self.home.qr_state + 1) % 3;
            }
            ACT_HOME_QR_REFRESH => {
                self.home.qr_seed = self
                    .home
                    .qr_seed
                    .wrapping_mul(1664525)
                    .wrapping_add(1013904223);
                self.home.qr_state = 0;
            }
            ACT_HOME_CHAT_RESET => {
                self.home.chat_messages.clear();
                self.home.chat_input.clear();
            }
            ACT_HOME_CHAT_INPUT_FOCUS => {
                self.toggle_home_focus(FocusedField::HomeChatInput);
            }
            ACT_HOME_CHAT_SEND => {
                self.submit_home_chat_message();
            }
            id if (ACT_HOME_CHAT_PROMPT_BASE..ACT_HOME_CHAT_PROMPT_BASE + 3).contains(&id) => {
                let idx = (id - ACT_HOME_CHAT_PROMPT_BASE) as usize;
                self.push_home_chat_exchange(QUICK_CHAT_PROMPTS[idx]);
            }
            id if (ACT_HOME_PAYMENT_TILE_BASE..ACT_HOME_PAYMENT_TILE_BASE + 3).contains(&id) => {
                let idx = (id - ACT_HOME_PAYMENT_TILE_BASE) as usize;
                self.home.payment_expanded = if self.home.payment_expanded == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
            ACT_HOME_RELEASE_START => {
                self.home.release_stage = (self.home.release_stage + 1) % 3;
            }
            ACT_HOME_ANALYTICS_RANGE => {
                self.home.analytics_range = (self.home.analytics_range + 1) % 3;
            }
            id if (ACT_HOME_NOTIF_TOGGLE_BASE..ACT_HOME_NOTIF_TOGGLE_BASE + 4).contains(&id) => {
                let idx = (id - ACT_HOME_NOTIF_TOGGLE_BASE) as usize;
                self.home.notifs[idx] = !self.home.notifs[idx];
                self.home.notifs_saved = false;
            }
            ACT_HOME_NOTIF_SAVE => {
                self.home.notifs_saved = true;
            }
            id if (ACT_HOME_POWER_BAR_BASE..ACT_HOME_POWER_BAR_BASE + 8).contains(&id) => {
                self.home.power_selected = (id - ACT_HOME_POWER_BAR_BASE) as usize;
            }
            _ => return false,
        }
        true
    }

    /// Handles live slider dragging on the Home landing page.
    pub(crate) fn handle_home_drag(&mut self, action_id: ActionId, ratio_x: f32) -> bool {
        if action_id == ACT_HOME_PAYOUT_SLIDER {
            self.home.payout_threshold =
                slider_value_from_ratio(ratio_x, 50.0, 10_000.0, Some(50.0));
            self.home.payout_saved = false;
            return true;
        }
        false
    }

    fn toggle_home_focus(&mut self, field: FocusedField) {
        self.focused_field = if self.focused_field == Some(field) {
            None
        } else {
            Some(field)
        };
    }

    /// Appends the typed chat draft (or a default sample) and a crisp GPU reply.
    pub(crate) fn submit_home_chat_message(&mut self) {
        let draft = self.home.chat_input.trim().to_string();
        let prompt = if draft.is_empty() {
            "I'm building a chat for our app with smooth scroll.".to_string()
        } else {
            draft
        };
        self.home.chat_input.clear();
        self.push_home_chat_exchange(&prompt);
    }

    fn push_home_chat_exchange(&mut self, prompt: &str) {
        let reply = if prompt.contains("chart") {
            "Use Chart::bar() or AreaTrap with arena.animate_spring for 120 FPS morphing."
        } else if prompt.contains("spring") {
            "arena.animate_spring(key, target) uses critically-damped physics automatically."
        } else if prompt.contains("theme") {
            "Switch accents live with EayTheme::to_builder().accent_hex(...) — zero CSS."
        } else {
            "Got it — wired with inertial scroll_y and spring-animated message bubbles."
        };
        self.home.chat_messages.push((true, prompt.to_string()));
        self.home.chat_messages.push((false, reply.to_string()));
        if self.home.chat_messages.len() > 6 {
            let excess = self.home.chat_messages.len() - 6;
            self.home.chat_messages.drain(0..excess);
        }
    }
}
