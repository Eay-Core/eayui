//! `Color` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Color` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorMsg {
    /// Formerly `ACT_COLOR_FIELD_BASE`.
    Field(usize),
}

impl ColorMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Field(i) => ACT_COLOR_FIELD_BASE + i as ActionId,
        }
    }
}
