//! `Ce` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Ce` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CeMsg {
    /// Formerly `ACT_CE_COPY`.
    Copy,
    /// Formerly `ACT_CE_DIAG_COPY`.
    DiagCopy,
    /// Formerly `ACT_CE_DIAG_LINE_BASE`.
    DiagLine(usize),
    /// Formerly `ACT_CE_FOCUS`.
    Focus,
    /// Formerly `ACT_CE_LINE_BASE`.
    Line(usize),
    /// Formerly `ACT_CE_RESET`.
    Reset,
    /// Formerly `ACT_CE_TAB_BASE`.
    Tab(usize),
    /// Formerly `ACT_CE_TOGGLE_LINES`.
    ToggleLines,
}

impl CeMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Copy => ACT_CE_COPY,
            Self::DiagCopy => ACT_CE_DIAG_COPY,
            Self::DiagLine(i) => ACT_CE_DIAG_LINE_BASE + i as ActionId,
            Self::Focus => ACT_CE_FOCUS,
            Self::Line(i) => ACT_CE_LINE_BASE + i as ActionId,
            Self::Reset => ACT_CE_RESET,
            Self::Tab(i) => ACT_CE_TAB_BASE + i as ActionId,
            Self::ToggleLines => ACT_CE_TOGGLE_LINES,
        }
    }
}
