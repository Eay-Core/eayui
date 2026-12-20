//! `Charts` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Charts` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChartsMsg {
    /// Formerly `ACT_CHARTS_OPEN_LIBRARY`.
    OpenLibrary,
    /// Formerly `ACT_CHARTS_TOGGLE_TOOLTIPS`.
    ToggleTooltips,
}

impl ChartsMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::OpenLibrary => ACT_CHARTS_OPEN_LIBRARY,
            Self::ToggleTooltips => ACT_CHARTS_TOGGLE_TOOLTIPS,
        }
    }
}
