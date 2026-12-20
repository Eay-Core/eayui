//! `Dp` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Dp` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DpMsg {
    /// Formerly `ACT_DP_BASIC_DAY_BASE`.
    BasicDay(usize),
    /// Formerly `ACT_DP_BASIC_NEXT`.
    BasicNext,
    /// Formerly `ACT_DP_BASIC_PREV`.
    BasicPrev,
    /// Formerly `ACT_DP_BASIC_TOGGLE`.
    BasicToggle,
    /// Formerly `ACT_DP_DOB_DAY_BASE`.
    DobDay(usize),
    /// Formerly `ACT_DP_DOB_NEXT_MONTH`.
    DobNextMonth,
    /// Formerly `ACT_DP_DOB_NEXT_YEAR`.
    DobNextYear,
    /// Formerly `ACT_DP_DOB_PREV_MONTH`.
    DobPrevMonth,
    /// Formerly `ACT_DP_DOB_PREV_YEAR`.
    DobPrevYear,
    /// Formerly `ACT_DP_DOB_TOGGLE`.
    DobToggle,
    /// Formerly `ACT_DP_INPUT_DAY_BASE`.
    InputDay(usize),
    /// Formerly `ACT_DP_INPUT_FOCUS`.
    InputFocus,
    /// Formerly `ACT_DP_INPUT_NEXT`.
    InputNext,
    /// Formerly `ACT_DP_INPUT_PREV`.
    InputPrev,
    /// Formerly `ACT_DP_INPUT_TOGGLE`.
    InputToggle,
    /// Formerly `ACT_DP_NAT_CHIP_BASE`.
    NatChip(usize),
    /// Formerly `ACT_DP_NAT_DAY_BASE`.
    NatDay(usize),
    /// Formerly `ACT_DP_NAT_FOCUS`.
    NatFocus,
    /// Formerly `ACT_DP_NAT_NEXT`.
    NatNext,
    /// Formerly `ACT_DP_NAT_PREV`.
    NatPrev,
    /// Formerly `ACT_DP_NAT_TOGGLE`.
    NatToggle,
    /// Formerly `ACT_DP_RANGE_DAY_BASE`.
    RangeDay(usize),
    /// Formerly `ACT_DP_RANGE_NEXT`.
    RangeNext,
    /// Formerly `ACT_DP_RANGE_PRESET_BASE`.
    RangePreset(usize),
    /// Formerly `ACT_DP_RANGE_PREV`.
    RangePrev,
    /// Formerly `ACT_DP_RANGE_TOGGLE`.
    RangeToggle,
    /// Formerly `ACT_DP_RTL_DAY_BASE`.
    RtlDay(usize),
    /// Formerly `ACT_DP_RTL_NEXT`.
    RtlNext,
    /// Formerly `ACT_DP_RTL_PREV`.
    RtlPrev,
    /// Formerly `ACT_DP_RTL_TOGGLE`.
    RtlToggle,
    /// Formerly `ACT_DP_TIME_DAY_BASE`.
    TimeDay(usize),
    /// Formerly `ACT_DP_TIME_DEC`.
    TimeDec,
    /// Formerly `ACT_DP_TIME_FOCUS`.
    TimeFocus,
    /// Formerly `ACT_DP_TIME_INC`.
    TimeInc,
    /// Formerly `ACT_DP_TIME_NEXT`.
    TimeNext,
    /// Formerly `ACT_DP_TIME_PREV`.
    TimePrev,
    /// Formerly `ACT_DP_TIME_TOGGLE`.
    TimeToggle,
}

impl DpMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::BasicDay(i) => ACT_DP_BASIC_DAY_BASE + i as ActionId,
            Self::BasicNext => ACT_DP_BASIC_NEXT,
            Self::BasicPrev => ACT_DP_BASIC_PREV,
            Self::BasicToggle => ACT_DP_BASIC_TOGGLE,
            Self::DobDay(i) => ACT_DP_DOB_DAY_BASE + i as ActionId,
            Self::DobNextMonth => ACT_DP_DOB_NEXT_MONTH,
            Self::DobNextYear => ACT_DP_DOB_NEXT_YEAR,
            Self::DobPrevMonth => ACT_DP_DOB_PREV_MONTH,
            Self::DobPrevYear => ACT_DP_DOB_PREV_YEAR,
            Self::DobToggle => ACT_DP_DOB_TOGGLE,
            Self::InputDay(i) => ACT_DP_INPUT_DAY_BASE + i as ActionId,
            Self::InputFocus => ACT_DP_INPUT_FOCUS,
            Self::InputNext => ACT_DP_INPUT_NEXT,
            Self::InputPrev => ACT_DP_INPUT_PREV,
            Self::InputToggle => ACT_DP_INPUT_TOGGLE,
            Self::NatChip(i) => ACT_DP_NAT_CHIP_BASE + i as ActionId,
            Self::NatDay(i) => ACT_DP_NAT_DAY_BASE + i as ActionId,
            Self::NatFocus => ACT_DP_NAT_FOCUS,
            Self::NatNext => ACT_DP_NAT_NEXT,
            Self::NatPrev => ACT_DP_NAT_PREV,
            Self::NatToggle => ACT_DP_NAT_TOGGLE,
            Self::RangeDay(i) => ACT_DP_RANGE_DAY_BASE + i as ActionId,
            Self::RangeNext => ACT_DP_RANGE_NEXT,
            Self::RangePreset(i) => ACT_DP_RANGE_PRESET_BASE + i as ActionId,
            Self::RangePrev => ACT_DP_RANGE_PREV,
            Self::RangeToggle => ACT_DP_RANGE_TOGGLE,
            Self::RtlDay(i) => ACT_DP_RTL_DAY_BASE + i as ActionId,
            Self::RtlNext => ACT_DP_RTL_NEXT,
            Self::RtlPrev => ACT_DP_RTL_PREV,
            Self::RtlToggle => ACT_DP_RTL_TOGGLE,
            Self::TimeDay(i) => ACT_DP_TIME_DAY_BASE + i as ActionId,
            Self::TimeDec => ACT_DP_TIME_DEC,
            Self::TimeFocus => ACT_DP_TIME_FOCUS,
            Self::TimeInc => ACT_DP_TIME_INC,
            Self::TimeNext => ACT_DP_TIME_NEXT,
            Self::TimePrev => ACT_DP_TIME_PREV,
            Self::TimeToggle => ACT_DP_TIME_TOGGLE,
        }
    }
}
