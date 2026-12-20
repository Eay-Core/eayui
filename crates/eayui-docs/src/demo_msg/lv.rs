//! `Lv` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Lv` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LvMsg {
    /// Formerly `ACT_LV_GRID_COLS_BASE`.
    GridCols(usize),
    /// Formerly `ACT_LV_GRID_DELEGATE`.
    GridDelegate,
    /// Formerly `ACT_LV_LIST_MODE_BASE`.
    ListMode(usize),
    /// Formerly `ACT_LV_LIST_REVERSE`.
    ListReverse,
    /// Formerly `ACT_LV_MASONRY_COLS_BASE`.
    MasonryCols(usize),
    /// Formerly `ACT_LV_PAGE_AXIS_TOGGLE`.
    PageAxisToggle,
    /// Formerly `ACT_LV_PAGE_DOT_BASE`.
    PageDot(usize),
    /// Formerly `ACT_LV_PAGE_NEXT`.
    PageNext,
    /// Formerly `ACT_LV_PAGE_PEEK_TOGGLE`.
    PagePeekToggle,
    /// Formerly `ACT_LV_PAGE_PREV`.
    PagePrev,
    /// Formerly `ACT_LV_PAGE_VERT_NEXT`.
    PageVertNext,
    /// Formerly `ACT_LV_PAGE_VERT_PREV`.
    PageVertPrev,
    /// Formerly `ACT_LV_STACK_POS_BASE`.
    StackPos(usize),
    /// Formerly `ACT_LV_WRAP_ALIGN_BASE`.
    WrapAlign(usize),
}

impl LvMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::GridCols(i) => ACT_LV_GRID_COLS_BASE + i as ActionId,
            Self::GridDelegate => ACT_LV_GRID_DELEGATE,
            Self::ListMode(i) => ACT_LV_LIST_MODE_BASE + i as ActionId,
            Self::ListReverse => ACT_LV_LIST_REVERSE,
            Self::MasonryCols(i) => ACT_LV_MASONRY_COLS_BASE + i as ActionId,
            Self::PageAxisToggle => ACT_LV_PAGE_AXIS_TOGGLE,
            Self::PageDot(i) => ACT_LV_PAGE_DOT_BASE + i as ActionId,
            Self::PageNext => ACT_LV_PAGE_NEXT,
            Self::PagePeekToggle => ACT_LV_PAGE_PEEK_TOGGLE,
            Self::PagePrev => ACT_LV_PAGE_PREV,
            Self::PageVertNext => ACT_LV_PAGE_VERT_NEXT,
            Self::PageVertPrev => ACT_LV_PAGE_VERT_PREV,
            Self::StackPos(i) => ACT_LV_STACK_POS_BASE + i as ActionId,
            Self::WrapAlign(i) => ACT_LV_WRAP_ALIGN_BASE + i as ActionId,
        }
    }
}
