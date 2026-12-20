//! `Pro` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Pro` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ProMsg {
    /// Formerly `ACT_PRO_DOCK_BOTTOM`.
    DockBottom,
    /// Formerly `ACT_PRO_DOCK_FILE_BASE`.
    DockFile(usize),
    /// Formerly `ACT_PRO_DOCK_LEFT`.
    DockLeft,
    /// Formerly `ACT_PRO_DOCK_RIGHT`.
    DockRight,
    /// Formerly `ACT_PRO_DR_CLEAR`.
    DrClear,
    /// Formerly `ACT_PRO_DR_DAY_BASE`.
    DrDay(usize),
    /// Formerly `ACT_PRO_DR_NEXT`.
    DrNext,
    /// Formerly `ACT_PRO_DR_PRESET_BASE`.
    DrPreset(usize),
    /// Formerly `ACT_PRO_DR_PREV`.
    DrPrev,
    /// Formerly `ACT_PRO_KB_ADD`.
    KbAdd,
    /// Formerly `ACT_PRO_KB_COMPACT`.
    KbCompact,
    /// Formerly `ACT_PRO_KB_LEFT_BASE`.
    KbLeft(usize),
    /// Formerly `ACT_PRO_KB_RIGHT_BASE`.
    KbRight(usize),
    /// Formerly `ACT_PRO_MD_COMMENT_MODE_BASE`.
    MdCommentMode(usize),
    /// Formerly `ACT_PRO_MD_COPY`.
    MdCopy,
    /// Formerly `ACT_PRO_MD_FOCUS`.
    MdFocus,
    /// Formerly `ACT_PRO_MD_INSERT_BASE`.
    MdInsert(usize),
    /// Formerly `ACT_PRO_MD_MODE_BASE`.
    MdMode(usize),
    /// Formerly `ACT_PRO_MD_RESET`.
    MdReset,
    /// Formerly `ACT_PRO_MD_VARIANT_BASE`.
    MdVariant(usize),
    /// Formerly `ACT_PRO_SEG_BASE`.
    Seg(usize),
    /// Formerly `ACT_PRO_SEG_FULL_W`.
    SegFullW,
    /// Formerly `ACT_PRO_SEG_SIZE_BASE`.
    SegSize(usize),
}

impl ProMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::DockBottom => ACT_PRO_DOCK_BOTTOM,
            Self::DockFile(i) => ACT_PRO_DOCK_FILE_BASE + i as ActionId,
            Self::DockLeft => ACT_PRO_DOCK_LEFT,
            Self::DockRight => ACT_PRO_DOCK_RIGHT,
            Self::DrClear => ACT_PRO_DR_CLEAR,
            Self::DrDay(i) => ACT_PRO_DR_DAY_BASE + i as ActionId,
            Self::DrNext => ACT_PRO_DR_NEXT,
            Self::DrPreset(i) => ACT_PRO_DR_PRESET_BASE + i as ActionId,
            Self::DrPrev => ACT_PRO_DR_PREV,
            Self::KbAdd => ACT_PRO_KB_ADD,
            Self::KbCompact => ACT_PRO_KB_COMPACT,
            Self::KbLeft(i) => ACT_PRO_KB_LEFT_BASE + i as ActionId,
            Self::KbRight(i) => ACT_PRO_KB_RIGHT_BASE + i as ActionId,
            Self::MdCommentMode(i) => ACT_PRO_MD_COMMENT_MODE_BASE + i as ActionId,
            Self::MdCopy => ACT_PRO_MD_COPY,
            Self::MdFocus => ACT_PRO_MD_FOCUS,
            Self::MdInsert(i) => ACT_PRO_MD_INSERT_BASE + i as ActionId,
            Self::MdMode(i) => ACT_PRO_MD_MODE_BASE + i as ActionId,
            Self::MdReset => ACT_PRO_MD_RESET,
            Self::MdVariant(i) => ACT_PRO_MD_VARIANT_BASE + i as ActionId,
            Self::Seg(i) => ACT_PRO_SEG_BASE + i as ActionId,
            Self::SegFullW => ACT_PRO_SEG_FULL_W,
            Self::SegSize(i) => ACT_PRO_SEG_SIZE_BASE + i as ActionId,
        }
    }
}
