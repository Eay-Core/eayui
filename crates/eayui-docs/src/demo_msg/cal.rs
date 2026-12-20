//! `Cal` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Cal` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CalMsg {
    /// Formerly `ACT_CAL_BASIC_DAY_BASE`.
    BasicDay(usize),
    /// Formerly `ACT_CAL_BASIC_NEXT`.
    BasicNext,
    /// Formerly `ACT_CAL_BASIC_PREV`.
    BasicPrev,
    /// Formerly `ACT_CAL_BOOKED_DAY_BASE`.
    BookedDay(usize),
    /// Formerly `ACT_CAL_BOOKED_NEXT`.
    BookedNext,
    /// Formerly `ACT_CAL_BOOKED_PREV`.
    BookedPrev,
    /// Formerly `ACT_CAL_CAP_DAY_BASE`.
    CapDay(usize),
    /// Formerly `ACT_CAL_CAP_NEXT_M`.
    CapNextM,
    /// Formerly `ACT_CAL_CAP_NEXT_Y`.
    CapNextY,
    /// Formerly `ACT_CAL_CAP_PREV_M`.
    CapPrevM,
    /// Formerly `ACT_CAL_CAP_PREV_Y`.
    CapPrevY,
    /// Formerly `ACT_CAL_PERSIAN_DAY_BASE`.
    PersianDay(usize),
    /// Formerly `ACT_CAL_PERSIAN_NEXT`.
    PersianNext,
    /// Formerly `ACT_CAL_PERSIAN_PREV`.
    PersianPrev,
    /// Formerly `ACT_CAL_PRESET_BTN_BASE`.
    PresetBtn(usize),
    /// Formerly `ACT_CAL_PRESET_DAY_BASE`.
    PresetDay(usize),
    /// Formerly `ACT_CAL_PRESET_NEXT`.
    PresetNext,
    /// Formerly `ACT_CAL_PRESET_PREV`.
    PresetPrev,
    /// Formerly `ACT_CAL_RANGE_DAY_BASE`.
    RangeDay(usize),
    /// Formerly `ACT_CAL_RANGE_NEXT`.
    RangeNext,
    /// Formerly `ACT_CAL_RANGE_PREV`.
    RangePrev,
    /// Formerly `ACT_CAL_RTL_DAY_BASE`.
    RtlDay(usize),
    /// Formerly `ACT_CAL_RTL_NEXT`.
    RtlNext,
    /// Formerly `ACT_CAL_RTL_PREV`.
    RtlPrev,
    /// Formerly `ACT_CAL_SIZE_BASE`.
    Size(usize),
    /// Formerly `ACT_CAL_SIZE_DAY_BASE`.
    SizeDay(usize),
    /// Formerly `ACT_CAL_SIZE_NEXT`.
    SizeNext,
    /// Formerly `ACT_CAL_SIZE_PREV`.
    SizePrev,
    /// Formerly `ACT_CAL_TIME_DAY_BASE`.
    TimeDay(usize),
    /// Formerly `ACT_CAL_TIME_END_DEC`.
    TimeEndDec,
    /// Formerly `ACT_CAL_TIME_END_INC`.
    TimeEndInc,
    /// Formerly `ACT_CAL_TIME_NEXT`.
    TimeNext,
    /// Formerly `ACT_CAL_TIME_PREV`.
    TimePrev,
    /// Formerly `ACT_CAL_TIME_START_DEC`.
    TimeStartDec,
    /// Formerly `ACT_CAL_TIME_START_INC`.
    TimeStartInc,
    /// Formerly `ACT_CAL_TZ_BASE`.
    Tz(usize),
    /// Formerly `ACT_CAL_TZ_DAY_BASE`.
    TzDay(usize),
    /// Formerly `ACT_CAL_TZ_NEXT`.
    TzNext,
    /// Formerly `ACT_CAL_TZ_PREV`.
    TzPrev,
    /// Formerly `ACT_CAL_WEEK_DAY_BASE`.
    WeekDay(usize),
    /// Formerly `ACT_CAL_WEEK_NEXT`.
    WeekNext,
    /// Formerly `ACT_CAL_WEEK_PREV`.
    WeekPrev,
}

impl CalMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::BasicDay(i) => ACT_CAL_BASIC_DAY_BASE + i as ActionId,
            Self::BasicNext => ACT_CAL_BASIC_NEXT,
            Self::BasicPrev => ACT_CAL_BASIC_PREV,
            Self::BookedDay(i) => ACT_CAL_BOOKED_DAY_BASE + i as ActionId,
            Self::BookedNext => ACT_CAL_BOOKED_NEXT,
            Self::BookedPrev => ACT_CAL_BOOKED_PREV,
            Self::CapDay(i) => ACT_CAL_CAP_DAY_BASE + i as ActionId,
            Self::CapNextM => ACT_CAL_CAP_NEXT_M,
            Self::CapNextY => ACT_CAL_CAP_NEXT_Y,
            Self::CapPrevM => ACT_CAL_CAP_PREV_M,
            Self::CapPrevY => ACT_CAL_CAP_PREV_Y,
            Self::PersianDay(i) => ACT_CAL_PERSIAN_DAY_BASE + i as ActionId,
            Self::PersianNext => ACT_CAL_PERSIAN_NEXT,
            Self::PersianPrev => ACT_CAL_PERSIAN_PREV,
            Self::PresetBtn(i) => ACT_CAL_PRESET_BTN_BASE + i as ActionId,
            Self::PresetDay(i) => ACT_CAL_PRESET_DAY_BASE + i as ActionId,
            Self::PresetNext => ACT_CAL_PRESET_NEXT,
            Self::PresetPrev => ACT_CAL_PRESET_PREV,
            Self::RangeDay(i) => ACT_CAL_RANGE_DAY_BASE + i as ActionId,
            Self::RangeNext => ACT_CAL_RANGE_NEXT,
            Self::RangePrev => ACT_CAL_RANGE_PREV,
            Self::RtlDay(i) => ACT_CAL_RTL_DAY_BASE + i as ActionId,
            Self::RtlNext => ACT_CAL_RTL_NEXT,
            Self::RtlPrev => ACT_CAL_RTL_PREV,
            Self::Size(i) => ACT_CAL_SIZE_BASE + i as ActionId,
            Self::SizeDay(i) => ACT_CAL_SIZE_DAY_BASE + i as ActionId,
            Self::SizeNext => ACT_CAL_SIZE_NEXT,
            Self::SizePrev => ACT_CAL_SIZE_PREV,
            Self::TimeDay(i) => ACT_CAL_TIME_DAY_BASE + i as ActionId,
            Self::TimeEndDec => ACT_CAL_TIME_END_DEC,
            Self::TimeEndInc => ACT_CAL_TIME_END_INC,
            Self::TimeNext => ACT_CAL_TIME_NEXT,
            Self::TimePrev => ACT_CAL_TIME_PREV,
            Self::TimeStartDec => ACT_CAL_TIME_START_DEC,
            Self::TimeStartInc => ACT_CAL_TIME_START_INC,
            Self::Tz(i) => ACT_CAL_TZ_BASE + i as ActionId,
            Self::TzDay(i) => ACT_CAL_TZ_DAY_BASE + i as ActionId,
            Self::TzNext => ACT_CAL_TZ_NEXT,
            Self::TzPrev => ACT_CAL_TZ_PREV,
            Self::WeekDay(i) => ACT_CAL_WEEK_DAY_BASE + i as ActionId,
            Self::WeekNext => ACT_CAL_WEEK_NEXT,
            Self::WeekPrev => ACT_CAL_WEEK_PREV,
        }
    }
}
