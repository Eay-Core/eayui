//! `Sg` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Sg` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SgMsg {
    /// Formerly `ACT_SG_DISMISS_ARCHIVE_BASE`.
    DismissArchive(usize),
    /// Formerly `ACT_SG_DISMISS_DELETE_BASE`.
    DismissDelete(usize),
    /// Formerly `ACT_SG_DISMISS_DIR_BASE`.
    DismissDir(usize),
    /// Formerly `ACT_SG_DISMISS_DRAG_BASE`.
    DismissDrag(usize),
    /// Formerly `ACT_SG_DISMISS_RESTORE`.
    DismissRestore,
    /// Formerly `ACT_SG_REFRESH_FINISH`.
    RefreshFinish,
    /// Formerly `ACT_SG_REFRESH_IDLE`.
    RefreshIdle,
    /// Formerly `ACT_SG_REFRESH_PULL_DRAG`.
    RefreshPullDrag,
    /// Formerly `ACT_SG_REFRESH_RESET`.
    RefreshReset,
    /// Formerly `ACT_SG_REFRESH_TRIGGER`.
    RefreshTrigger,
    /// Formerly `ACT_SG_REORDER_DOWN_BASE`.
    ReorderDown(usize),
    /// Formerly `ACT_SG_REORDER_DRAG`.
    ReorderDrag,
    /// Formerly `ACT_SG_REORDER_HANDLES`.
    ReorderHandles,
    /// Formerly `ACT_SG_REORDER_RESET`.
    ReorderReset,
    /// Formerly `ACT_SG_REORDER_UP_BASE`.
    ReorderUp(usize),
    /// Formerly `ACT_SG_SLIVER_BANNER`.
    SliverBanner,
    /// Formerly `ACT_SG_SLIVER_MODE_BASE`.
    SliverMode(usize),
    /// Formerly `ACT_SG_SLIVER_SNAP_BASE`.
    SliverSnap(usize),
    /// Formerly `ACT_SG_VIRTUAL_CLEAR`.
    VirtualClear,
    /// Formerly `ACT_SG_VIRTUAL_JUMP_BASE`.
    VirtualJump(usize),
    /// Formerly `ACT_SG_VIRTUAL_ROW_BASE`.
    VirtualRow(usize),
}

impl SgMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::DismissArchive(i) => ACT_SG_DISMISS_ARCHIVE_BASE + i as ActionId,
            Self::DismissDelete(i) => ACT_SG_DISMISS_DELETE_BASE + i as ActionId,
            Self::DismissDir(i) => ACT_SG_DISMISS_DIR_BASE + i as ActionId,
            Self::DismissDrag(i) => ACT_SG_DISMISS_DRAG_BASE + i as ActionId,
            Self::DismissRestore => ACT_SG_DISMISS_RESTORE,
            Self::RefreshFinish => ACT_SG_REFRESH_FINISH,
            Self::RefreshIdle => ACT_SG_REFRESH_IDLE,
            Self::RefreshPullDrag => ACT_SG_REFRESH_PULL_DRAG,
            Self::RefreshReset => ACT_SG_REFRESH_RESET,
            Self::RefreshTrigger => ACT_SG_REFRESH_TRIGGER,
            Self::ReorderDown(i) => ACT_SG_REORDER_DOWN_BASE + i as ActionId,
            Self::ReorderDrag => ACT_SG_REORDER_DRAG,
            Self::ReorderHandles => ACT_SG_REORDER_HANDLES,
            Self::ReorderReset => ACT_SG_REORDER_RESET,
            Self::ReorderUp(i) => ACT_SG_REORDER_UP_BASE + i as ActionId,
            Self::SliverBanner => ACT_SG_SLIVER_BANNER,
            Self::SliverMode(i) => ACT_SG_SLIVER_MODE_BASE + i as ActionId,
            Self::SliverSnap(i) => ACT_SG_SLIVER_SNAP_BASE + i as ActionId,
            Self::VirtualClear => ACT_SG_VIRTUAL_CLEAR,
            Self::VirtualJump(i) => ACT_SG_VIRTUAL_JUMP_BASE + i as ActionId,
            Self::VirtualRow(i) => ACT_SG_VIRTUAL_ROW_BASE + i as ActionId,
        }
    }
}
