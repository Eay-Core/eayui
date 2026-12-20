//! `Pop` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Pop` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PopMsg {
    /// Formerly `ACT_POP_ALIGN_BASE`.
    Align(usize),
    /// Formerly `ACT_POP_ALIGN_DISMISS`.
    AlignDismiss,
    /// Formerly `ACT_POP_BASIC_DISMISS`.
    BasicDismiss,
    /// Formerly `ACT_POP_BASIC_TOGGLE`.
    BasicToggle,
    /// Formerly `ACT_POP_DIM_FOCUS_BASE`.
    DimFocus(usize),
    /// Formerly `ACT_POP_FORM_DISMISS`.
    FormDismiss,
    /// Formerly `ACT_POP_FORM_FOCUS_BASE`.
    FormFocus(usize),
    /// Formerly `ACT_POP_FORM_TOGGLE`.
    FormToggle,
    /// Formerly `ACT_POP_HERO_DISMISS`.
    HeroDismiss,
    /// Formerly `ACT_POP_HERO_TOGGLE`.
    HeroToggle,
    /// Formerly `ACT_POP_RTL_DISMISS`.
    RtlDismiss,
    /// Formerly `ACT_POP_RTL_TOGGLE`.
    RtlToggle,
}

impl PopMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Align(i) => ACT_POP_ALIGN_BASE + i as ActionId,
            Self::AlignDismiss => ACT_POP_ALIGN_DISMISS,
            Self::BasicDismiss => ACT_POP_BASIC_DISMISS,
            Self::BasicToggle => ACT_POP_BASIC_TOGGLE,
            Self::DimFocus(i) => ACT_POP_DIM_FOCUS_BASE + i as ActionId,
            Self::FormDismiss => ACT_POP_FORM_DISMISS,
            Self::FormFocus(i) => ACT_POP_FORM_FOCUS_BASE + i as ActionId,
            Self::FormToggle => ACT_POP_FORM_TOGGLE,
            Self::HeroDismiss => ACT_POP_HERO_DISMISS,
            Self::HeroToggle => ACT_POP_HERO_TOGGLE,
            Self::RtlDismiss => ACT_POP_RTL_DISMISS,
            Self::RtlToggle => ACT_POP_RTL_TOGGLE,
        }
    }
}
