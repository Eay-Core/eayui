//! Interactive state, action IDs, and event handlers for the 4-column Home showcase.

use crate::{DocsApp, FocusedField};
use eayui_components::slider_value_from_ratio;
use eayui_core::ActionId;

// ---------------------------------------------------------------------------
// Home Action IDs (4000..4199 — isolated from preview & palette ranges)
// ---------------------------------------------------------------------------

pub(crate) const ACT_HOME_REPLAY_MOTION: ActionId = 4000;
pub(crate) const ACT_HOME_HERO_ACCENT_BASE: ActionId = 4002; // 4002..4008 (6 accents)

// Col 1: Controls Kit, Ambient Focus Player, Workspace Nav
pub(crate) const ACT_HOME_CTRL_TAB_BASE: ActionId = 4010; // 4010..4013
pub(crate) const ACT_HOME_CTRL_SPIN_TOGGLE: ActionId = 4014;
pub(crate) const ACT_HOME_CTRL_SLIDER: ActionId = 4015;
pub(crate) const ACT_HOME_PLAYER_TOGGLE: ActionId = 4016;
pub(crate) const ACT_HOME_PLAYER_TRACK_BASE: ActionId = 4017; // 4017..4020
pub(crate) const ACT_HOME_NAV_ITEM_BASE: ActionId = 4021; // 4021..4025
pub(crate) const ACT_HOME_RATING_BASE: ActionId = 4026; // 4026..4031

// Col 2: Live GPU Charts (Area, Donut, Bar)
pub(crate) const ACT_HOME_CHART_PREV: ActionId = 4110;
pub(crate) const ACT_HOME_CHART_NEXT: ActionId = 4111;
pub(crate) const ACT_HOME_CHART_SCRUB: ActionId = 4112;
pub(crate) const ACT_HOME_BAR_SELECT_BASE: ActionId = 4041; // 4041..4048

// Col 3: Daily Focus Tasks, BoxDecoration Lab, Team Presence
pub(crate) const ACT_HOME_TASK_TOGGLE_BASE: ActionId = 4050; // 4050..4058
pub(crate) const ACT_HOME_GOAL_NAME_FOCUS: ActionId = 4060;
pub(crate) const ACT_HOME_GOAL_CREATE: ActionId = 4063;
pub(crate) const ACT_HOME_SURFACE_PRESET_BASE: ActionId = 4065; // 4065..4069
pub(crate) const ACT_HOME_SURFACE_GLOW_TOGGLE: ActionId = 4070;
pub(crate) const ACT_HOME_TEAM_PING_BASE: ActionId = 4072; // 4072..4076

// Col 4: Rich Object Orders, Quick Guide Scratchpad, Preferences
pub(crate) const ACT_HOME_ORDER_VIEW_BASE: ActionId = 4078; // 4078..4081
pub(crate) const ACT_HOME_CHAT_RESET: ActionId = 4082;
pub(crate) const ACT_HOME_CHAT_INPUT_FOCUS: ActionId = 4083;
pub(crate) const ACT_HOME_CHAT_SEND: ActionId = 4084;
pub(crate) const ACT_HOME_CHAT_PROMPT_BASE: ActionId = 4085; // 4085..4088
pub(crate) const ACT_HOME_PREF_TOGGLE_BASE: ActionId = 4090; // 4090..4094
pub(crate) const ACT_HOME_PREF_SAVE: ActionId = 4095;

// Row 4: Motion Lab, Notifications, Pricing
pub(crate) const ACT_HOME_NOTIF_DISMISS_BASE: ActionId = 4100; // 4100..4103
pub(crate) const ACT_HOME_NOTIF_RESTORE: ActionId = 4104;
pub(crate) const ACT_HOME_BILLING_BASE: ActionId = 4105; // 4105..4107

/// Ambient lo-fi focus tracks rendered in the Studio Player card.
pub(crate) const AMBIENT_TRACKS: [(&str, &str, &str, f32); 3] = [
    (
        "Midnight Rain",
        "Lo-Fi Studio · 84 BPM",
        "02:14 / 03:45",
        0.62,
    ),
    (
        "Kyoto Espresso",
        "Warm Tape · 92 BPM",
        "01:38 / 04:10",
        0.41,
    ),
    (
        "Twilight Shaders",
        "Ambient Synth · 76 BPM",
        "03:05 / 04:50",
        0.74,
    ),
];

/// Quick prompts for the interactive Studio Guide card.
pub(crate) const QUICK_CHAT_PROMPTS: [&str; 3] = ["ui! macro", "BoxDecoration", "Rich DataTable"];

/// Persistent interactive state for all 12 showcase cards on the Home page.
#[derive(Debug, Clone)]
pub(crate) struct HomeState {
    pub(crate) anim_generation: u64,
    pub(crate) goal_name: String,
    pub(crate) chat_input: String,
    // Col 1
    pub(crate) ctrl_tab: usize,
    pub(crate) ctrl_spinning: bool,
    pub(crate) ctrl_slider: f32,
    pub(crate) player_playing: bool,
    pub(crate) player_track: usize,
    pub(crate) nav_selected: usize,
    pub(crate) studio_rating: usize,
    // Col 2
    pub(crate) chart_slide: usize,
    /// Set by any manual carousel interaction; stops autoplay so slides don't jump.
    pub(crate) chart_paused: bool,
    /// Slide index on screen last frame (autoplay included), written during `view()`.
    pub(crate) chart_shown: std::cell::Cell<usize>,
    pub(crate) bar_selected: usize,
    // Col 3
    pub(crate) tasks: Vec<(String, &'static str, bool)>,
    pub(crate) surface_preset: usize,
    pub(crate) surface_glow: bool,
    pub(crate) team_pinged: Option<usize>,
    // Col 4
    pub(crate) order_active: Option<usize>,
    pub(crate) chat_messages: Vec<(bool, String)>,
    /// Total messages ever pushed; gives each visible message a stable animation key.
    pub(crate) chat_seq: u64,
    pub(crate) prefs: [bool; 4],
    pub(crate) prefs_saved: bool,
    // Row 4
    pub(crate) notif_visible: [bool; 3],
    pub(crate) billing_yearly: bool,
}

impl Default for HomeState {
    fn default() -> Self {
        Self {
            anim_generation: 0,
            goal_name: String::new(),
            chat_input: String::new(),
            ctrl_tab: 0,
            ctrl_spinning: true,
            ctrl_slider: 68.0,
            player_playing: true,
            player_track: 0,
            nav_selected: 0,
            studio_rating: 5,
            chart_slide: 0,
            chart_paused: false,
            chart_shown: std::cell::Cell::new(0),
            bar_selected: 4,
            tasks: vec![
                ("Ship rich TableCell::node rows".into(), "UI", true),
                ("Ship single-row top navbar".into(), "UX", true),
                ("Tune SDF soft shadow blur".into(), "GPU", false),
                ("Brew afternoon pour-over".into(), "Break", false),
            ],
            surface_preset: 0,
            surface_glow: true,
            team_pinged: None,
            order_active: Some(0),
            chat_messages: Vec::new(),
            chat_seq: 0,
            prefs: [true, true, false, true],
            prefs_saved: false,
            notif_visible: [true; 3],
            billing_yearly: false,
        }
    }
}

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
            id if (ACT_HOME_HERO_ACCENT_BASE..ACT_HOME_HERO_ACCENT_BASE + 7).contains(&id) => {
                let slot = (id - ACT_HOME_HERO_ACCENT_BASE) as usize;
                let preset_idx = super::HERO_ACCENT_MAP
                    .get(slot)
                    .map(|&(_, idx, _)| idx)
                    .unwrap_or(0);
                self.accent_idx = preset_idx;
                self.theme_studio.accent_idx = preset_idx;
                self.rebuild_theme();
            }
            id if (ACT_HOME_CTRL_TAB_BASE..ACT_HOME_CTRL_TAB_BASE + 3).contains(&id) => {
                self.home.ctrl_tab = (id - ACT_HOME_CTRL_TAB_BASE) as usize;
            }
            ACT_HOME_CTRL_SPIN_TOGGLE => {
                self.home.ctrl_spinning = !self.home.ctrl_spinning;
            }
            ACT_HOME_CTRL_SLIDER => {
                self.home.ctrl_slider = if self.home.ctrl_slider >= 90.0 {
                    20.0
                } else {
                    (self.home.ctrl_slider + 16.0).min(100.0)
                };
            }
            ACT_HOME_PLAYER_TOGGLE => {
                self.home.player_playing = !self.home.player_playing;
            }
            id if (ACT_HOME_PLAYER_TRACK_BASE..ACT_HOME_PLAYER_TRACK_BASE + 3).contains(&id) => {
                self.home.player_track = (id - ACT_HOME_PLAYER_TRACK_BASE) as usize;
                self.home.player_playing = true;
            }
            id if (ACT_HOME_NAV_ITEM_BASE..ACT_HOME_NAV_ITEM_BASE + 4).contains(&id) => {
                self.home.nav_selected = (id - ACT_HOME_NAV_ITEM_BASE) as usize;
            }
            id if (ACT_HOME_RATING_BASE..ACT_HOME_RATING_BASE + 5).contains(&id) => {
                self.home.studio_rating = (id - ACT_HOME_RATING_BASE) as usize + 1;
            }
            // Manual nav continues from what is on screen, then pauses autoplay.
            ACT_HOME_CHART_PREV => {
                let n = super::CHART_SLIDES;
                self.home.chart_slide = (self.home.chart_shown.get() + n - 1) % n;
                self.home.chart_paused = true;
            }
            ACT_HOME_CHART_NEXT => {
                self.home.chart_slide = (self.home.chart_shown.get() + 1) % super::CHART_SLIDES;
                self.home.chart_paused = true;
            }
            id if (ACT_HOME_BAR_SELECT_BASE..ACT_HOME_BAR_SELECT_BASE + 7).contains(&id) => {
                self.home.bar_selected = (id - ACT_HOME_BAR_SELECT_BASE) as usize;
            }
            id if (ACT_HOME_TASK_TOGGLE_BASE..ACT_HOME_TASK_TOGGLE_BASE + 8).contains(&id) => {
                let idx = (id - ACT_HOME_TASK_TOGGLE_BASE) as usize;
                if let Some(item) = self.home.tasks.get_mut(idx) {
                    item.2 = !item.2;
                }
            }
            ACT_HOME_GOAL_NAME_FOCUS => {
                self.toggle_home_focus(FocusedField::HomeGoalName);
            }
            ACT_HOME_GOAL_CREATE => {
                let draft = self.home.goal_name.trim().to_string();
                let label = if draft.is_empty() {
                    "Review GPU frame budget".to_string()
                } else {
                    draft
                };
                if self.home.tasks.len() >= 5 {
                    self.home.tasks.remove(0);
                }
                self.home.tasks.push((label, "New", false));
                self.home.goal_name.clear();
                self.focused_field = None;
            }
            id if (ACT_HOME_SURFACE_PRESET_BASE..ACT_HOME_SURFACE_PRESET_BASE + 4)
                .contains(&id) =>
            {
                self.home.surface_preset = (id - ACT_HOME_SURFACE_PRESET_BASE) as usize;
            }
            ACT_HOME_SURFACE_GLOW_TOGGLE => {
                self.home.surface_glow = !self.home.surface_glow;
            }
            id if (ACT_HOME_TEAM_PING_BASE..ACT_HOME_TEAM_PING_BASE + 3).contains(&id) => {
                let idx = (id - ACT_HOME_TEAM_PING_BASE) as usize;
                self.home.team_pinged = if self.home.team_pinged == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
            id if (ACT_HOME_ORDER_VIEW_BASE..ACT_HOME_ORDER_VIEW_BASE + 3).contains(&id) => {
                let idx = (id - ACT_HOME_ORDER_VIEW_BASE) as usize;
                self.home.order_active = if self.home.order_active == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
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
            id if (ACT_HOME_PREF_TOGGLE_BASE..ACT_HOME_PREF_TOGGLE_BASE + 4).contains(&id) => {
                let idx = (id - ACT_HOME_PREF_TOGGLE_BASE) as usize;
                self.home.prefs[idx] = !self.home.prefs[idx];
                self.home.prefs_saved = false;
            }
            ACT_HOME_PREF_SAVE => {
                self.home.prefs_saved = true;
            }
            id if (ACT_HOME_NOTIF_DISMISS_BASE..ACT_HOME_NOTIF_DISMISS_BASE + 3).contains(&id) => {
                self.home.notif_visible[(id - ACT_HOME_NOTIF_DISMISS_BASE) as usize] = false;
            }
            ACT_HOME_NOTIF_RESTORE => {
                self.home.notif_visible = [true; 3];
            }
            id if (ACT_HOME_BILLING_BASE..ACT_HOME_BILLING_BASE + 2).contains(&id) => {
                self.home.billing_yearly = id == ACT_HOME_BILLING_BASE + 1;
            }
            _ => return false,
        }
        true
    }

    /// Handles live slider dragging on the Home landing page.
    pub(crate) fn handle_home_drag(&mut self, action_id: ActionId, ratio_x: f32) -> bool {
        if action_id == ACT_HOME_CTRL_SLIDER {
            self.home.ctrl_slider = slider_value_from_ratio(ratio_x, 0.0, 100.0, Some(1.0));
            return true;
        }
        if action_id == ACT_HOME_CHART_SCRUB {
            let last = (super::CHART_SLIDES - 1) as f32;
            self.home.chart_slide = (ratio_x.clamp(0.0, 1.0) * last).round() as usize;
            self.home.chart_paused = true;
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

    /// Appends the typed quick-guide draft and a concise eayui tip.
    pub(crate) fn submit_home_chat_message(&mut self) {
        let draft = self.home.chat_input.trim().to_string();
        let prompt = if draft.is_empty() {
            "How does eayui render at 120 FPS?".to_string()
        } else {
            draft
        };
        self.home.chat_input.clear();
        self.push_home_chat_exchange(&prompt);
    }

    fn push_home_chat_exchange(&mut self, prompt: &str) {
        let lower = prompt.to_lowercase();
        let reply = if lower.contains("macro") || lower.contains("ui!") {
            "Use ui!(arena, t => Column(gap: 12.0, children: [...])) with native for/if/match."
        } else if lower.contains("decoration") || lower.contains("gradient") {
            "Decorate any widget via BoxDecoration::new().gradient(...).shadow(...) — zero CSS."
        } else if lower.contains("table") {
            "Pass TableCell::node(widget, sort_key) for rich object cells + .action_node(...) inline."
        } else {
            "Every primitive compiles to instanced wgpu SDF quads + cosmic-text across native & WASM."
        };
        self.home.chat_messages.push((true, prompt.to_string()));
        self.home.chat_messages.push((false, reply.to_string()));
        self.home.chat_seq += 2;
        if self.home.chat_messages.len() > 4 {
            let excess = self.home.chat_messages.len() - 4;
            self.home.chat_messages.drain(0..excess);
        }
    }
}
