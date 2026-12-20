//! `Sw` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Sw` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SwMsg {
    /// Formerly `ACT_SW_CARD_BASE`.
    Card(usize),
    /// Formerly `ACT_SW_DESC`.
    Desc,
    /// Formerly `ACT_SW_INVALID`.
    Invalid,
    /// Formerly `ACT_SW_RTL_BASE`.
    Rtl(usize),
    /// Formerly `ACT_SW_SIZE_BASE`.
    Size(usize),
}

impl SwMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Card(i) => ACT_SW_CARD_BASE + i as ActionId,
            Self::Desc => ACT_SW_DESC,
            Self::Invalid => ACT_SW_INVALID,
            Self::Rtl(i) => ACT_SW_RTL_BASE + i as ActionId,
            Self::Size(i) => ACT_SW_SIZE_BASE + i as ActionId,
        }
    }
}
