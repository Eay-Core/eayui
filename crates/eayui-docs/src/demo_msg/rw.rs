//! `Rw` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Rw` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RwMsg {
    /// Formerly `ACT_RW_DIFF_COPY`.
    DiffCopy,
    /// Formerly `ACT_RW_DIFF_NUMS`.
    DiffNums,
    /// Formerly `ACT_RW_DIFF_SPLIT`.
    DiffSplit,
    /// Formerly `ACT_RW_DIFF_UNIFIED`.
    DiffUnified,
    /// Formerly `ACT_RW_FILTER_ADD`.
    FilterAdd,
    /// Formerly `ACT_RW_FILTER_CLEAR`.
    FilterClear,
    /// Formerly `ACT_RW_FILTER_PRESET_BASE`.
    FilterPreset(usize),
    /// Formerly `ACT_RW_FILTER_REMOVE_BASE`.
    FilterRemove(usize),
    /// Formerly `ACT_RW_FILTER_TOGGLE_BASE`.
    FilterToggle(usize),
    /// Formerly `ACT_RW_JSON_COLLAPSE`.
    JsonCollapse,
    /// Formerly `ACT_RW_JSON_COPY`.
    JsonCopy,
    /// Formerly `ACT_RW_JSON_EXPAND`.
    JsonExpand,
    /// Formerly `ACT_RW_JSON_TOGGLE_BASE`.
    JsonToggle(usize),
    /// Formerly `ACT_RW_KNOB_FREQ_CLICK`.
    KnobFreqClick,
    /// Formerly `ACT_RW_KNOB_FREQ_DRAG`.
    KnobFreqDrag,
    /// Formerly `ACT_RW_KNOB_GAIN_CLICK`.
    KnobGainClick,
    /// Formerly `ACT_RW_KNOB_GAIN_DRAG`.
    KnobGainDrag,
    /// Formerly `ACT_RW_KNOB_MIX_CLICK`.
    KnobMixClick,
    /// Formerly `ACT_RW_KNOB_MIX_DRAG`.
    KnobMixDrag,
    /// Formerly `ACT_RW_KNOB_RESET`.
    KnobReset,
    /// Formerly `ACT_RW_QB_ADD`.
    QbAdd,
    /// Formerly `ACT_RW_QB_CLEAR`.
    QbClear,
    /// Formerly `ACT_RW_QB_COPY_SQL`.
    QbCopySql,
    /// Formerly `ACT_RW_QB_CYCLE_OP_BASE`.
    QbCycleOp(usize),
    /// Formerly `ACT_RW_QB_REMOVE_BASE`.
    QbRemove(usize),
    /// Formerly `ACT_RW_QB_TOGGLE_BASE`.
    QbToggle(usize),
    /// Formerly `ACT_RW_QB_TOGGLE_COMB`.
    QbToggleComb,
    /// Formerly `ACT_RW_SHORTCUT_CLEAR`.
    ShortcutClear,
    /// Formerly `ACT_RW_SHORTCUT_PRESET_BASE`.
    ShortcutPreset(usize),
    /// Formerly `ACT_RW_SHORTCUT_RECORD`.
    ShortcutRecord,
    /// Formerly `ACT_RW_SHORTCUT_RESET`.
    ShortcutReset,
    /// Formerly `ACT_RW_SPARK_BASELINE`.
    SparkBaseline,
    /// Formerly `ACT_RW_SPARK_MINMAX`.
    SparkMinmax,
    /// Formerly `ACT_RW_SPARK_POINT_BASE`.
    SparkPoint(usize),
    /// Formerly `ACT_RW_SPARK_TONE_BASE`.
    SparkTone(usize),
    /// Formerly `ACT_RW_SPARK_VARIANT_BASE`.
    SparkVariant(usize),
    /// Formerly `ACT_RW_TOUR_NEXT`.
    TourNext,
    /// Formerly `ACT_RW_TOUR_PREV`.
    TourPrev,
    /// Formerly `ACT_RW_TOUR_RESTART`.
    TourRestart,
    /// Formerly `ACT_RW_TOUR_SKIP`.
    TourSkip,
    /// Formerly `ACT_RW_TOUR_STEP_BASE`.
    TourStep(usize),
    /// Formerly `ACT_RW_TRANSFER_ALL_DST`.
    TransferAllDst,
    /// Formerly `ACT_RW_TRANSFER_ALL_LEFT`.
    TransferAllLeft,
    /// Formerly `ACT_RW_TRANSFER_ALL_RIGHT`.
    TransferAllRight,
    /// Formerly `ACT_RW_TRANSFER_ALL_SRC`.
    TransferAllSrc,
    /// Formerly `ACT_RW_TRANSFER_LEFT`.
    TransferLeft,
    /// Formerly `ACT_RW_TRANSFER_RESET`.
    TransferReset,
    /// Formerly `ACT_RW_TRANSFER_RIGHT`.
    TransferRight,
    /// Formerly `ACT_RW_TRANSFER_TOGGLE_BASE`.
    TransferToggle(usize),
}

impl RwMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::DiffCopy => ACT_RW_DIFF_COPY,
            Self::DiffNums => ACT_RW_DIFF_NUMS,
            Self::DiffSplit => ACT_RW_DIFF_SPLIT,
            Self::DiffUnified => ACT_RW_DIFF_UNIFIED,
            Self::FilterAdd => ACT_RW_FILTER_ADD,
            Self::FilterClear => ACT_RW_FILTER_CLEAR,
            Self::FilterPreset(i) => ACT_RW_FILTER_PRESET_BASE + i as ActionId,
            Self::FilterRemove(i) => ACT_RW_FILTER_REMOVE_BASE + i as ActionId,
            Self::FilterToggle(i) => ACT_RW_FILTER_TOGGLE_BASE + i as ActionId,
            Self::JsonCollapse => ACT_RW_JSON_COLLAPSE,
            Self::JsonCopy => ACT_RW_JSON_COPY,
            Self::JsonExpand => ACT_RW_JSON_EXPAND,
            Self::JsonToggle(i) => ACT_RW_JSON_TOGGLE_BASE + i as ActionId,
            Self::KnobFreqClick => ACT_RW_KNOB_FREQ_CLICK,
            Self::KnobFreqDrag => ACT_RW_KNOB_FREQ_DRAG,
            Self::KnobGainClick => ACT_RW_KNOB_GAIN_CLICK,
            Self::KnobGainDrag => ACT_RW_KNOB_GAIN_DRAG,
            Self::KnobMixClick => ACT_RW_KNOB_MIX_CLICK,
            Self::KnobMixDrag => ACT_RW_KNOB_MIX_DRAG,
            Self::KnobReset => ACT_RW_KNOB_RESET,
            Self::QbAdd => ACT_RW_QB_ADD,
            Self::QbClear => ACT_RW_QB_CLEAR,
            Self::QbCopySql => ACT_RW_QB_COPY_SQL,
            Self::QbCycleOp(i) => ACT_RW_QB_CYCLE_OP_BASE + i as ActionId,
            Self::QbRemove(i) => ACT_RW_QB_REMOVE_BASE + i as ActionId,
            Self::QbToggle(i) => ACT_RW_QB_TOGGLE_BASE + i as ActionId,
            Self::QbToggleComb => ACT_RW_QB_TOGGLE_COMB,
            Self::ShortcutClear => ACT_RW_SHORTCUT_CLEAR,
            Self::ShortcutPreset(i) => ACT_RW_SHORTCUT_PRESET_BASE + i as ActionId,
            Self::ShortcutRecord => ACT_RW_SHORTCUT_RECORD,
            Self::ShortcutReset => ACT_RW_SHORTCUT_RESET,
            Self::SparkBaseline => ACT_RW_SPARK_BASELINE,
            Self::SparkMinmax => ACT_RW_SPARK_MINMAX,
            Self::SparkPoint(i) => ACT_RW_SPARK_POINT_BASE + i as ActionId,
            Self::SparkTone(i) => ACT_RW_SPARK_TONE_BASE + i as ActionId,
            Self::SparkVariant(i) => ACT_RW_SPARK_VARIANT_BASE + i as ActionId,
            Self::TourNext => ACT_RW_TOUR_NEXT,
            Self::TourPrev => ACT_RW_TOUR_PREV,
            Self::TourRestart => ACT_RW_TOUR_RESTART,
            Self::TourSkip => ACT_RW_TOUR_SKIP,
            Self::TourStep(i) => ACT_RW_TOUR_STEP_BASE + i as ActionId,
            Self::TransferAllDst => ACT_RW_TRANSFER_ALL_DST,
            Self::TransferAllLeft => ACT_RW_TRANSFER_ALL_LEFT,
            Self::TransferAllRight => ACT_RW_TRANSFER_ALL_RIGHT,
            Self::TransferAllSrc => ACT_RW_TRANSFER_ALL_SRC,
            Self::TransferLeft => ACT_RW_TRANSFER_LEFT,
            Self::TransferReset => ACT_RW_TRANSFER_RESET,
            Self::TransferRight => ACT_RW_TRANSFER_RIGHT,
            Self::TransferToggle(i) => ACT_RW_TRANSFER_TOGGLE_BASE + i as ActionId,
        }
    }
}
