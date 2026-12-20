//! `Item` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Item` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ItemMsg {
    /// Formerly `ACT_ITEM_BASIC_ACTION`.
    BasicAction,
    /// Formerly `ACT_ITEM_DD_OPT_BASE`.
    DdOpt(usize),
    /// Formerly `ACT_ITEM_DD_TOGGLE`.
    DdToggle,
    /// Formerly `ACT_ITEM_INVITE_BASE`.
    Invite(usize),
    /// Formerly `ACT_ITEM_LINK_BASE`.
    Link(usize),
    /// Formerly `ACT_ITEM_SECURITY_TOGGLE`.
    SecurityToggle,
    /// Formerly `ACT_ITEM_TRACK_BASE`.
    Track(usize),
    /// Formerly `ACT_ITEM_VERIFIED_CLICK`.
    VerifiedClick,
}

impl ItemMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::BasicAction => ACT_ITEM_BASIC_ACTION,
            Self::DdOpt(i) => ACT_ITEM_DD_OPT_BASE + i as ActionId,
            Self::DdToggle => ACT_ITEM_DD_TOGGLE,
            Self::Invite(i) => ACT_ITEM_INVITE_BASE + i as ActionId,
            Self::Link(i) => ACT_ITEM_LINK_BASE + i as ActionId,
            Self::SecurityToggle => ACT_ITEM_SECURITY_TOGGLE,
            Self::Track(i) => ACT_ITEM_TRACK_BASE + i as ActionId,
            Self::VerifiedClick => ACT_ITEM_VERIFIED_CLICK,
        }
    }
}
