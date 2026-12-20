//! `Combo` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Combo` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ComboMsg {
    /// Formerly `ACT_COMBO_AUTOHI_PRESET_BASE`.
    AutohiPreset(usize),
    /// Formerly `ACT_COMBO_BASE`.
    ComboBase(usize),
}

impl ComboMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::AutohiPreset(i) => ACT_COMBO_AUTOHI_PRESET_BASE + i as ActionId,
            Self::ComboBase(i) => ACT_COMBO_BASE + i as ActionId,
        }
    }
}
