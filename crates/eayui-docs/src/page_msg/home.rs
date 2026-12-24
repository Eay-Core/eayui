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
    HomeGoalCreate,
    HomeGoalNameFocus,
    HomeHeroAccentBase(usize),
    HomeNotifDismissBase(usize),
    HomeNotifRestore,
    HomeOrderViewBase(usize),
    HomeReplayMotion,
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
            Self::HomeGoalCreate => crate::home::state::ACT_HOME_GOAL_CREATE,
            Self::HomeGoalNameFocus => crate::home::state::ACT_HOME_GOAL_NAME_FOCUS,
            Self::HomeHeroAccentBase(i) => crate::home::state::ACT_HOME_HERO_ACCENT_BASE + i as u64,
            Self::HomeNotifDismissBase(i) => {
                crate::home::state::ACT_HOME_NOTIF_DISMISS_BASE + i as u64
            }
            Self::HomeNotifRestore => crate::home::state::ACT_HOME_NOTIF_RESTORE,
            Self::HomeOrderViewBase(i) => crate::home::state::ACT_HOME_ORDER_VIEW_BASE + i as u64,
            Self::HomeReplayMotion => crate::home::state::ACT_HOME_REPLAY_MOTION,
            Self::HomeTaskToggleBase(i) => crate::home::state::ACT_HOME_TASK_TOGGLE_BASE + i as u64,
            Self::HomeTeamPingBase(i) => crate::home::state::ACT_HOME_TEAM_PING_BASE + i as u64,
        }
    }
}
