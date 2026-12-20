//! `Attach` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Attach` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttachMsg {
    /// Formerly `ACT_ATTACH_GROUP_NEXT`.
    GroupNext,
    /// Formerly `ACT_ATTACH_GROUP_PREV`.
    GroupPrev,
    /// Formerly `ACT_ATTACH_GROUP_REMOVE_BASE`.
    GroupRemove(usize),
    /// Formerly `ACT_ATTACH_GROUP_RESET`.
    GroupReset,
    /// Formerly `ACT_ATTACH_ORIENT_TOGGLE`.
    OrientToggle,
    /// Formerly `ACT_ATTACH_REMOVE_HERO`.
    RemoveHero,
    /// Formerly `ACT_ATTACH_RESTORE_HERO`.
    RestoreHero,
    /// Formerly `ACT_ATTACH_SIZE_BASE`.
    Size(usize),
    /// Formerly `ACT_ATTACH_STATE_BASE`.
    State(usize),
    /// Formerly `ACT_ATTACH_TRIGGER_CLOSE`.
    TriggerClose,
    /// Formerly `ACT_ATTACH_TRIGGER_DOWNLOAD`.
    TriggerDownload,
    /// Formerly `ACT_ATTACH_TRIGGER_OPEN`.
    TriggerOpen,
    /// Formerly `ACT_ATTACH_TRIGGER_REMOVE`.
    TriggerRemove,
}

impl AttachMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::GroupNext => ACT_ATTACH_GROUP_NEXT,
            Self::GroupPrev => ACT_ATTACH_GROUP_PREV,
            Self::GroupRemove(i) => ACT_ATTACH_GROUP_REMOVE_BASE + i as ActionId,
            Self::GroupReset => ACT_ATTACH_GROUP_RESET,
            Self::OrientToggle => ACT_ATTACH_ORIENT_TOGGLE,
            Self::RemoveHero => ACT_ATTACH_REMOVE_HERO,
            Self::RestoreHero => ACT_ATTACH_RESTORE_HERO,
            Self::Size(i) => ACT_ATTACH_SIZE_BASE + i as ActionId,
            Self::State(i) => ACT_ATTACH_STATE_BASE + i as ActionId,
            Self::TriggerClose => ACT_ATTACH_TRIGGER_CLOSE,
            Self::TriggerDownload => ACT_ATTACH_TRIGGER_DOWNLOAD,
            Self::TriggerOpen => ACT_ATTACH_TRIGGER_OPEN,
            Self::TriggerRemove => ACT_ATTACH_TRIGGER_REMOVE,
        }
    }
}
