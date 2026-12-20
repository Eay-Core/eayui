//! Typed messages for the `home` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum HomePageMsg {
    HomeBarSelectBase(usize),
    HomeBillingBase(usize),
    HomeChartNext,
    HomeChartPrev,
    HomeChartScrub,
    HomeChatPromptBase(usize),
    HomeChatReset,
    HomeChatSend,
    HomeCtrlSlider,
    HomeCtrlSpinToggle,
    HomeCtrlTabBase(usize),
    HomeGoalCreate,
    HomeGoalNameFocus,
    HomeHeroAccentBase(usize),
    HomeNavItemBase(usize),
    HomeNotifDismissBase(usize),
    HomeNotifRestore,
    HomeOrderViewBase(usize),
    HomePlayerToggle,
    HomePlayerTrackBase(usize),
    HomePrefToggleBase(usize),
    HomeRatingBase(usize),
    HomeReplayMotion,
    HomeSurfaceGlowToggle,
    HomeSurfacePresetBase(usize),
    HomeTaskToggleBase(usize),
    HomeTeamPingBase(usize),
}

impl HomePageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::HomeBarSelectBase(i) => crate::home::state::ACT_HOME_BAR_SELECT_BASE + i as u64,
            Self::HomeBillingBase(i) => crate::home::state::ACT_HOME_BILLING_BASE + i as u64,
            Self::HomeChartNext => crate::home::state::ACT_HOME_CHART_NEXT,
            Self::HomeChartPrev => crate::home::state::ACT_HOME_CHART_PREV,
            Self::HomeChartScrub => crate::home::state::ACT_HOME_CHART_SCRUB,
            Self::HomeChatPromptBase(i) => crate::home::state::ACT_HOME_CHAT_PROMPT_BASE + i as u64,
            Self::HomeChatReset => crate::home::state::ACT_HOME_CHAT_RESET,
            Self::HomeChatSend => crate::home::state::ACT_HOME_CHAT_SEND,
            Self::HomeCtrlSlider => crate::home::state::ACT_HOME_CTRL_SLIDER,
            Self::HomeCtrlSpinToggle => crate::home::state::ACT_HOME_CTRL_SPIN_TOGGLE,
            Self::HomeCtrlTabBase(i) => crate::home::state::ACT_HOME_CTRL_TAB_BASE + i as u64,
            Self::HomeGoalCreate => crate::home::state::ACT_HOME_GOAL_CREATE,
            Self::HomeGoalNameFocus => crate::home::state::ACT_HOME_GOAL_NAME_FOCUS,
            Self::HomeHeroAccentBase(i) => crate::home::state::ACT_HOME_HERO_ACCENT_BASE + i as u64,
            Self::HomeNavItemBase(i) => crate::home::state::ACT_HOME_NAV_ITEM_BASE + i as u64,
            Self::HomeNotifDismissBase(i) => {
                crate::home::state::ACT_HOME_NOTIF_DISMISS_BASE + i as u64
            }
            Self::HomeNotifRestore => crate::home::state::ACT_HOME_NOTIF_RESTORE,
            Self::HomeOrderViewBase(i) => crate::home::state::ACT_HOME_ORDER_VIEW_BASE + i as u64,
            Self::HomePlayerToggle => crate::home::state::ACT_HOME_PLAYER_TOGGLE,
            Self::HomePlayerTrackBase(i) => {
                crate::home::state::ACT_HOME_PLAYER_TRACK_BASE + i as u64
            }
            Self::HomePrefToggleBase(i) => crate::home::state::ACT_HOME_PREF_TOGGLE_BASE + i as u64,
            Self::HomeRatingBase(i) => crate::home::state::ACT_HOME_RATING_BASE + i as u64,
            Self::HomeReplayMotion => crate::home::state::ACT_HOME_REPLAY_MOTION,
            Self::HomeSurfaceGlowToggle => crate::home::state::ACT_HOME_SURFACE_GLOW_TOGGLE,
            Self::HomeSurfacePresetBase(i) => {
                crate::home::state::ACT_HOME_SURFACE_PRESET_BASE + i as u64
            }
            Self::HomeTaskToggleBase(i) => crate::home::state::ACT_HOME_TASK_TOGGLE_BASE + i as u64,
            Self::HomeTeamPingBase(i) => crate::home::state::ACT_HOME_TEAM_PING_BASE + i as u64,
        }
    }
}
