//! `Sa` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Sa` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SaMsg {
    /// Formerly `ACT_SA_CURR_CODE_BASE`.
    CurrCode(usize),
    /// Formerly `ACT_SA_CURR_FOCUS`.
    CurrFocus,
    /// Formerly `ACT_SA_CURR_QUICK_BASE`.
    CurrQuick(usize),
    /// Formerly `ACT_SA_EMOJI_CAT_BASE`.
    EmojiCat(usize),
    /// Formerly `ACT_SA_EMOJI_PICK_BASE`.
    EmojiPick(usize),
    /// Formerly `ACT_SA_EMOJI_SEARCH`.
    EmojiSearch,
    /// Formerly `ACT_SA_EMOJI_TONE_BASE`.
    EmojiTone(usize),
    /// Formerly `ACT_SA_FLOW_ADD`.
    FlowAdd,
    /// Formerly `ACT_SA_FLOW_DRAG`.
    FlowDrag,
    /// Formerly `ACT_SA_FLOW_NODE_BASE`.
    FlowNode(usize),
    /// Formerly `ACT_SA_FLOW_NODE_DRAG_BASE`.
    FlowNodeDrag(usize),
    /// Formerly `ACT_SA_FLOW_RESET`.
    FlowReset,
    /// Formerly `ACT_SA_FLOW_ZOOM_IN`.
    FlowZoomIn,
    /// Formerly `ACT_SA_FLOW_ZOOM_OUT`.
    FlowZoomOut,
    /// Formerly `ACT_SA_GANTT_ADVANCE`.
    GanttAdvance,
    /// Formerly `ACT_SA_GANTT_DRAG_BASE`.
    GanttDrag(usize),
    /// Formerly `ACT_SA_GANTT_SELECT_BASE`.
    GanttSelect(usize),
    /// Formerly `ACT_SA_GANTT_ZOOM_BASE`.
    GanttZoom(usize),
    /// Formerly `ACT_SA_MENTION_AT`.
    MentionAt,
    /// Formerly `ACT_SA_MENTION_CLEAR`.
    MentionClear,
    /// Formerly `ACT_SA_MENTION_FOCUS`.
    MentionFocus,
    /// Formerly `ACT_SA_MENTION_HASH`.
    MentionHash,
    /// Formerly `ACT_SA_MENTION_PICK_BASE`.
    MentionPick(usize),
    /// Formerly `ACT_SA_PHONE_CLEAR`.
    PhoneClear,
    /// Formerly `ACT_SA_PHONE_COUNTRY_BASE`.
    PhoneCountry(usize),
    /// Formerly `ACT_SA_PHONE_DROPDOWN`.
    PhoneDropdown,
    /// Formerly `ACT_SA_PHONE_FOCUS`.
    PhoneFocus,
    /// Formerly `ACT_SA_PW_FOCUS`.
    PwFocus,
    /// Formerly `ACT_SA_PW_GEN`.
    PwGen,
    /// Formerly `ACT_SA_PW_REVEAL`.
    PwReveal,
    /// Formerly `ACT_SA_RICH_ADD`.
    RichAdd,
    /// Formerly `ACT_SA_RICH_BLK_BASE`.
    RichBlk(usize),
    /// Formerly `ACT_SA_RICH_BOLD`.
    RichBold,
    /// Formerly `ACT_SA_RICH_CHK_BASE`.
    RichChk(usize),
    /// Formerly `ACT_SA_RICH_FMT_BASE`.
    RichFmt(usize),
    /// Formerly `ACT_SA_RICH_SLASH`.
    RichSlash,
    /// Formerly `ACT_SA_SHEET_CELL_BASE`.
    SheetCell(usize),
    /// Formerly `ACT_SA_SHEET_FX_FOCUS`.
    SheetFxFocus,
    /// Formerly `ACT_SA_SHEET_PRESET_BASE`.
    SheetPreset(usize),
    /// Formerly `ACT_SA_SIG_CLEAR`.
    SigClear,
    /// Formerly `ACT_SA_SIG_COLOR_BASE`.
    SigColor(usize),
    /// Formerly `ACT_SA_SIG_DRAG`.
    SigDrag,
    /// Formerly `ACT_SA_SIG_SAMPLE`.
    SigSample,
    /// Formerly `ACT_SA_SIG_UNDO`.
    SigUndo,
    /// Formerly `ACT_SA_SIG_WIDTH_BASE`.
    SigWidth(usize),
}

impl SaMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::CurrCode(i) => ACT_SA_CURR_CODE_BASE + i as ActionId,
            Self::CurrFocus => ACT_SA_CURR_FOCUS,
            Self::CurrQuick(i) => ACT_SA_CURR_QUICK_BASE + i as ActionId,
            Self::EmojiCat(i) => ACT_SA_EMOJI_CAT_BASE + i as ActionId,
            Self::EmojiPick(i) => ACT_SA_EMOJI_PICK_BASE + i as ActionId,
            Self::EmojiSearch => ACT_SA_EMOJI_SEARCH,
            Self::EmojiTone(i) => ACT_SA_EMOJI_TONE_BASE + i as ActionId,
            Self::FlowAdd => ACT_SA_FLOW_ADD,
            Self::FlowDrag => ACT_SA_FLOW_DRAG,
            Self::FlowNode(i) => ACT_SA_FLOW_NODE_BASE + i as ActionId,
            Self::FlowNodeDrag(i) => ACT_SA_FLOW_NODE_DRAG_BASE + i as ActionId,
            Self::FlowReset => ACT_SA_FLOW_RESET,
            Self::FlowZoomIn => ACT_SA_FLOW_ZOOM_IN,
            Self::FlowZoomOut => ACT_SA_FLOW_ZOOM_OUT,
            Self::GanttAdvance => ACT_SA_GANTT_ADVANCE,
            Self::GanttDrag(i) => ACT_SA_GANTT_DRAG_BASE + i as ActionId,
            Self::GanttSelect(i) => ACT_SA_GANTT_SELECT_BASE + i as ActionId,
            Self::GanttZoom(i) => ACT_SA_GANTT_ZOOM_BASE + i as ActionId,
            Self::MentionAt => ACT_SA_MENTION_AT,
            Self::MentionClear => ACT_SA_MENTION_CLEAR,
            Self::MentionFocus => ACT_SA_MENTION_FOCUS,
            Self::MentionHash => ACT_SA_MENTION_HASH,
            Self::MentionPick(i) => ACT_SA_MENTION_PICK_BASE + i as ActionId,
            Self::PhoneClear => ACT_SA_PHONE_CLEAR,
            Self::PhoneCountry(i) => ACT_SA_PHONE_COUNTRY_BASE + i as ActionId,
            Self::PhoneDropdown => ACT_SA_PHONE_DROPDOWN,
            Self::PhoneFocus => ACT_SA_PHONE_FOCUS,
            Self::PwFocus => ACT_SA_PW_FOCUS,
            Self::PwGen => ACT_SA_PW_GEN,
            Self::PwReveal => ACT_SA_PW_REVEAL,
            Self::RichAdd => ACT_SA_RICH_ADD,
            Self::RichBlk(i) => ACT_SA_RICH_BLK_BASE + i as ActionId,
            Self::RichBold => ACT_SA_RICH_BOLD,
            Self::RichChk(i) => ACT_SA_RICH_CHK_BASE + i as ActionId,
            Self::RichFmt(i) => ACT_SA_RICH_FMT_BASE + i as ActionId,
            Self::RichSlash => ACT_SA_RICH_SLASH,
            Self::SheetCell(i) => ACT_SA_SHEET_CELL_BASE + i as ActionId,
            Self::SheetFxFocus => ACT_SA_SHEET_FX_FOCUS,
            Self::SheetPreset(i) => ACT_SA_SHEET_PRESET_BASE + i as ActionId,
            Self::SigClear => ACT_SA_SIG_CLEAR,
            Self::SigColor(i) => ACT_SA_SIG_COLOR_BASE + i as ActionId,
            Self::SigDrag => ACT_SA_SIG_DRAG,
            Self::SigSample => ACT_SA_SIG_SAMPLE,
            Self::SigUndo => ACT_SA_SIG_UNDO,
            Self::SigWidth(i) => ACT_SA_SIG_WIDTH_BASE + i as ActionId,
        }
    }
}
