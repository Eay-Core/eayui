//! `Ac` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Ac` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AcMsg {
    /// Formerly `ACT_AC_BNAV_LABELS`.
    BnavLabels,
    /// Formerly `ACT_AC_BNAV_SELECT_BASE`.
    BnavSelect(usize),
    /// Formerly `ACT_AC_BNAV_STYLE_BASE`.
    BnavStyle(usize),
    /// Formerly `ACT_AC_EXP_COLLAPSE_ALL`.
    ExpCollapseAll,
    /// Formerly `ACT_AC_EXP_EXPAND_ALL`.
    ExpExpandAll,
    /// Formerly `ACT_AC_EXP_TOGGLE_BASE`.
    ExpToggle(usize),
    /// Formerly `ACT_AC_FAB_CLICK`.
    FabClick,
    /// Formerly `ACT_AC_FAB_DIAL_BASE`.
    FabDial(usize),
    /// Formerly `ACT_AC_FAB_SIZE_BASE`.
    FabSize(usize),
    /// Formerly `ACT_AC_FAB_TONE_BASE`.
    FabTone(usize),
    /// Formerly `ACT_AC_RAIL_EXTENDED`.
    RailExtended,
    /// Formerly `ACT_AC_RAIL_SELECT_BASE`.
    RailSelect(usize),
    /// Formerly `ACT_AC_TAG_FOCUS`.
    TagFocus,
    /// Formerly `ACT_AC_TAG_REMOVE_BASE`.
    TagRemove(usize),
    /// Formerly `ACT_AC_TAG_RESET`.
    TagReset,
    /// Formerly `ACT_AC_TAG_SUG_BASE`.
    TagSug(usize),
}

impl AcMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::BnavLabels => ACT_AC_BNAV_LABELS,
            Self::BnavSelect(i) => ACT_AC_BNAV_SELECT_BASE + i as ActionId,
            Self::BnavStyle(i) => ACT_AC_BNAV_STYLE_BASE + i as ActionId,
            Self::ExpCollapseAll => ACT_AC_EXP_COLLAPSE_ALL,
            Self::ExpExpandAll => ACT_AC_EXP_EXPAND_ALL,
            Self::ExpToggle(i) => ACT_AC_EXP_TOGGLE_BASE + i as ActionId,
            Self::FabClick => ACT_AC_FAB_CLICK,
            Self::FabDial(i) => ACT_AC_FAB_DIAL_BASE + i as ActionId,
            Self::FabSize(i) => ACT_AC_FAB_SIZE_BASE + i as ActionId,
            Self::FabTone(i) => ACT_AC_FAB_TONE_BASE + i as ActionId,
            Self::RailExtended => ACT_AC_RAIL_EXTENDED,
            Self::RailSelect(i) => ACT_AC_RAIL_SELECT_BASE + i as ActionId,
            Self::TagFocus => ACT_AC_TAG_FOCUS,
            Self::TagRemove(i) => ACT_AC_TAG_REMOVE_BASE + i as ActionId,
            Self::TagReset => ACT_AC_TAG_RESET,
            Self::TagSug(i) => ACT_AC_TAG_SUG_BASE + i as ActionId,
        }
    }
}
