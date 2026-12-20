//! `Cb` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Cb` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CbMsg {
    /// Formerly `ACT_CB_BASIC`.
    Basic,
    /// Formerly `ACT_CB_CONTROLLED`.
    Controlled,
    /// Formerly `ACT_CB_DEMO_CARD`.
    DemoCard,
    /// Formerly `ACT_CB_DEMO_DESC`.
    DemoDesc,
    /// Formerly `ACT_CB_DEMO_TERMS`.
    DemoTerms,
    /// Formerly `ACT_CB_DESC`.
    Desc,
    /// Formerly `ACT_CB_GROUP_BASE`.
    Group(usize),
    /// Formerly `ACT_CB_INVALID`.
    Invalid,
    /// Formerly `ACT_CB_RTL_BASE`.
    Rtl(usize),
    /// Formerly `ACT_CB_TABLE_ALL`.
    TableAll,
    /// Formerly `ACT_CB_TABLE_ROW_BASE`.
    TableRow(usize),
}

impl CbMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Basic => ACT_CB_BASIC,
            Self::Controlled => ACT_CB_CONTROLLED,
            Self::DemoCard => ACT_CB_DEMO_CARD,
            Self::DemoDesc => ACT_CB_DEMO_DESC,
            Self::DemoTerms => ACT_CB_DEMO_TERMS,
            Self::Desc => ACT_CB_DESC,
            Self::Group(i) => ACT_CB_GROUP_BASE + i as ActionId,
            Self::Invalid => ACT_CB_INVALID,
            Self::Rtl(i) => ACT_CB_RTL_BASE + i as ActionId,
            Self::TableAll => ACT_CB_TABLE_ALL,
            Self::TableRow(i) => ACT_CB_TABLE_ROW_BASE + i as ActionId,
        }
    }
}
