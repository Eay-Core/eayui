//! `Ig` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Ig` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IgMsg {
    /// Formerly `ACT_IG_CODE_COPY`.
    CodeCopy,
    /// Formerly `ACT_IG_CODE_RUN`.
    CodeRun,
    /// Formerly `ACT_IG_COPY_TOGGLE`.
    CopyToggle,
    /// Formerly `ACT_IG_CUSTOM_EXPAND`.
    CustomExpand,
    /// Formerly `ACT_IG_DD_OPT_BASE`.
    DdOpt(usize),
    /// Formerly `ACT_IG_DD_TOGGLE`.
    DdToggle,
    /// Formerly `ACT_IG_FOCUS_BASE`.
    Focus(usize),
    /// Formerly `ACT_IG_MODE_OPT_BASE`.
    ModeOpt(usize),
    /// Formerly `ACT_IG_MODE_TOGGLE`.
    ModeToggle,
    /// Formerly `ACT_IG_SEND_PROMPT`.
    SendPrompt,
    /// Formerly `ACT_IG_STAR_TOGGLE`.
    StarToggle,
}

impl IgMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::CodeCopy => ACT_IG_CODE_COPY,
            Self::CodeRun => ACT_IG_CODE_RUN,
            Self::CopyToggle => ACT_IG_COPY_TOGGLE,
            Self::CustomExpand => ACT_IG_CUSTOM_EXPAND,
            Self::DdOpt(i) => ACT_IG_DD_OPT_BASE + i as ActionId,
            Self::DdToggle => ACT_IG_DD_TOGGLE,
            Self::Focus(i) => ACT_IG_FOCUS_BASE + i as ActionId,
            Self::ModeOpt(i) => ACT_IG_MODE_OPT_BASE + i as ActionId,
            Self::ModeToggle => ACT_IG_MODE_TOGGLE,
            Self::SendPrompt => ACT_IG_SEND_PROMPT,
            Self::StarToggle => ACT_IG_STAR_TOGGLE,
        }
    }
}
