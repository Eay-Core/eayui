//! Typed messages for the `motion` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum MotionPageMsg {
    MotionBump,
    MotionEasingBase(usize),
    MotionKeyframes,
    MotionLoopsToggle,
    MotionPresenceToggle,
    MotionPresetBase(usize),
    MotionReduced,
    MotionReplay,
    MotionShuffle,
    MotionSpringToggle,
    MotionSwitcherNext,
    MotionSwitcherPrev,
    MotionTweenToggle,
}

impl MotionPageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::MotionBump => crate::motion_page::ACT_MOTION_BUMP,
            Self::MotionEasingBase(i) => crate::motion_page::ACT_MOTION_EASING_BASE + i as u64,
            Self::MotionKeyframes => crate::motion_page::ACT_MOTION_KEYFRAMES,
            Self::MotionLoopsToggle => crate::motion_page::ACT_MOTION_LOOPS_TOGGLE,
            Self::MotionPresenceToggle => crate::motion_page::ACT_MOTION_PRESENCE_TOGGLE,
            Self::MotionPresetBase(i) => crate::motion_page::ACT_MOTION_PRESET_BASE + i as u64,
            Self::MotionReduced => crate::motion_page::ACT_MOTION_REDUCED,
            Self::MotionReplay => crate::motion_page::ACT_MOTION_REPLAY,
            Self::MotionShuffle => crate::motion_page::ACT_MOTION_SHUFFLE,
            Self::MotionSpringToggle => crate::motion_page::ACT_MOTION_SPRING_TOGGLE,
            Self::MotionSwitcherNext => crate::motion_page::ACT_MOTION_SWITCHER_NEXT,
            Self::MotionSwitcherPrev => crate::motion_page::ACT_MOTION_SWITCHER_PREV,
            Self::MotionTweenToggle => crate::motion_page::ACT_MOTION_TWEEN_TOGGLE,
        }
    }
}
