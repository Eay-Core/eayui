//! `Select` demo messages for remaining component-page actions.

use crate::examples::select::*;
use eayui_core::ActionId;

/// Messages for the `Select` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SelectMsg {
    /// Formerly `ACT_SELECT_EX_ALIGN_TOGGLE`.
    ExAlignToggle,
    /// Formerly `ACT_SELECT_EX_DISMISS`.
    ExDismiss,
    /// Formerly `ACT_SELECT_EX_PICK_BASE`.
    ExPick(usize),
    /// Formerly `ACT_SELECT_EX_TOGGLE_BASE`.
    ExToggle(usize),
}

impl SelectMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::ExAlignToggle => ACT_SELECT_EX_ALIGN_TOGGLE,
            Self::ExDismiss => ACT_SELECT_EX_DISMISS,
            Self::ExPick(i) => ACT_SELECT_EX_PICK_BASE + i as ActionId,
            Self::ExToggle(i) => ACT_SELECT_EX_TOGGLE_BASE + i as ActionId,
        }
    }
}
