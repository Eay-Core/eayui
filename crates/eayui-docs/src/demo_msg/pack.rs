//! `Pack` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Pack` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PackMsg {
    /// Formerly `ACT_PACK_COPY`.
    Copy,
    /// Formerly `ACT_PACK_HOUR_DN`.
    HourDn,
    /// Formerly `ACT_PACK_HOUR_UP`.
    HourUp,
    /// Formerly `ACT_PACK_IMAGE`.
    Image,
    /// Formerly `ACT_PACK_LOG`.
    Log,
    /// Formerly `ACT_PACK_MIN_DN`.
    MinDn,
    /// Formerly `ACT_PACK_MIN_UP`.
    MinUp,
    /// Formerly `ACT_PACK_NOTICE`.
    Notice,
    /// Formerly `ACT_PACK_NUM_DEC`.
    NumDec,
    /// Formerly `ACT_PACK_NUM_INC`.
    NumInc,
    /// Formerly `ACT_PACK_PERIOD`.
    Period,
    /// Formerly `ACT_PACK_PROG_DEC`.
    ProgDec,
    /// Formerly `ACT_PACK_PROG_INC`.
    ProgInc,
    /// Formerly `ACT_PACK_RANGE`.
    Range,
    /// Formerly `ACT_PACK_RANGE_STEP`.
    RangeStep,
    /// Formerly `ACT_PACK_SPLIT`.
    Split,
    /// Formerly `ACT_PACK_SPLIT_ITEM`.
    SplitItem(usize),
    /// Formerly `ACT_PACK_STATUS`.
    Status,
}

impl PackMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Copy => ACT_PACK_COPY,
            Self::HourDn => ACT_PACK_HOUR_DN,
            Self::HourUp => ACT_PACK_HOUR_UP,
            Self::Image => ACT_PACK_IMAGE,
            Self::Log => ACT_PACK_LOG,
            Self::MinDn => ACT_PACK_MIN_DN,
            Self::MinUp => ACT_PACK_MIN_UP,
            Self::Notice => ACT_PACK_NOTICE,
            Self::NumDec => ACT_PACK_NUM_DEC,
            Self::NumInc => ACT_PACK_NUM_INC,
            Self::Period => ACT_PACK_PERIOD,
            Self::ProgDec => ACT_PACK_PROG_DEC,
            Self::ProgInc => ACT_PACK_PROG_INC,
            Self::Range => ACT_PACK_RANGE,
            Self::RangeStep => ACT_PACK_RANGE_STEP,
            Self::Split => ACT_PACK_SPLIT,
            Self::SplitItem(i) => ACT_PACK_SPLIT_ITEM + i as ActionId,
            Self::Status => ACT_PACK_STATUS,
        }
    }
}
