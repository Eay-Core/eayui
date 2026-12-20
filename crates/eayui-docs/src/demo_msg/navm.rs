//! `Navm` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Navm` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavmMsg {
    /// Formerly `ACT_NAVM_HERO_BASE`.
    Hero(usize),
    /// Formerly `ACT_NAVM_LINK_BASE`.
    Link(usize),
    /// Formerly `ACT_NAVM_RTL_BASE`.
    Rtl(usize),
    /// Formerly `ACT_NAVM_RTL_LINK_BASE`.
    RtlLink(usize),
    /// Formerly `ACT_NAVM_STANDALONE_LINK`.
    StandaloneLink,
}

impl NavmMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Hero(i) => ACT_NAVM_HERO_BASE + i as ActionId,
            Self::Link(i) => ACT_NAVM_LINK_BASE + i as ActionId,
            Self::Rtl(i) => ACT_NAVM_RTL_BASE + i as ActionId,
            Self::RtlLink(i) => ACT_NAVM_RTL_LINK_BASE + i as ActionId,
            Self::StandaloneLink => ACT_NAVM_STANDALONE_LINK,
        }
    }
}
