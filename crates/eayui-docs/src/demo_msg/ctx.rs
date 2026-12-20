//! `Ctx` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Ctx` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CtxMsg {
    /// Formerly `ACT_CTX_ALIGN_BASE`.
    Align(usize),
    /// Formerly `ACT_CTX_CHECK_BASE`.
    Check(usize),
    /// Formerly `ACT_CTX_DEMO_CHECK_BOOKMARKS`.
    DemoCheckBookmarks,
    /// Formerly `ACT_CTX_DEMO_CHECK_URLS`.
    DemoCheckUrls,
    /// Formerly `ACT_CTX_DEMO_RADIO_BASE`.
    DemoRadio(usize),
    /// Formerly `ACT_CTX_DISMISS_BASE`.
    Dismiss(usize),
    /// Formerly `ACT_CTX_ITEM_BASE`.
    Item(usize),
    /// Formerly `ACT_CTX_RADIO_BASE`.
    Radio(usize),
    /// Formerly `ACT_CTX_SIDE_BASE`.
    Side(usize),
    /// Formerly `ACT_CTX_SUB_SIDE_BASE`.
    SubSide(usize),
    /// Formerly `ACT_CTX_SUB_TOGGLE_BASE`.
    SubToggle(usize),
    /// Formerly `ACT_CTX_TOGGLE_BASE`.
    Toggle(usize),
}

impl CtxMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Align(i) => ACT_CTX_ALIGN_BASE + i as ActionId,
            Self::Check(i) => ACT_CTX_CHECK_BASE + i as ActionId,
            Self::DemoCheckBookmarks => ACT_CTX_DEMO_CHECK_BOOKMARKS,
            Self::DemoCheckUrls => ACT_CTX_DEMO_CHECK_URLS,
            Self::DemoRadio(i) => ACT_CTX_DEMO_RADIO_BASE + i as ActionId,
            Self::Dismiss(i) => ACT_CTX_DISMISS_BASE + i as ActionId,
            Self::Item(i) => ACT_CTX_ITEM_BASE + i as ActionId,
            Self::Radio(i) => ACT_CTX_RADIO_BASE + i as ActionId,
            Self::Side(i) => ACT_CTX_SIDE_BASE + i as ActionId,
            Self::SubSide(i) => ACT_CTX_SUB_SIDE_BASE + i as ActionId,
            Self::SubToggle(i) => ACT_CTX_SUB_TOGGLE_BASE + i as ActionId,
            Self::Toggle(i) => ACT_CTX_TOGGLE_BASE + i as ActionId,
        }
    }
}
