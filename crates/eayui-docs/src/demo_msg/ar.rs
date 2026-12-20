//! `Ar` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Ar` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ArMsg {
    /// Formerly `ACT_AR_RATIO_BASE`.
    Ratio(usize),
}

impl ArMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Ratio(i) => ACT_AR_RATIO_BASE + i as ActionId,
        }
    }
}
