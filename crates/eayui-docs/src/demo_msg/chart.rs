//! `Chart` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Chart` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChartMsg {
    /// Formerly `ACT_CHART_DOC_BAR_SEL_BASE`.
    DocBarSel(usize),
    /// Formerly `ACT_CHART_DOC_RTL_TOGGLE`.
    DocRtlToggle,
    /// Formerly `ACT_CHART_DOC_SERIES_BASE`.
    DocSeries(usize),
    /// Formerly `ACT_CHART_DOC_STEP_BASE`.
    DocStep(usize),
    /// Formerly `ACT_CHART_DOC_TOOLTIP_HIDE_IND`.
    DocTooltipHideInd,
    /// Formerly `ACT_CHART_DOC_TOOLTIP_HIDE_LBL`.
    DocTooltipHideLbl,
    /// Formerly `ACT_CHART_DOC_TOOLTIP_IND_BASE`.
    DocTooltipInd(usize),
}

impl ChartMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::DocBarSel(i) => ACT_CHART_DOC_BAR_SEL_BASE + i as ActionId,
            Self::DocRtlToggle => ACT_CHART_DOC_RTL_TOGGLE,
            Self::DocSeries(i) => ACT_CHART_DOC_SERIES_BASE + i as ActionId,
            Self::DocStep(i) => ACT_CHART_DOC_STEP_BASE + i as ActionId,
            Self::DocTooltipHideInd => ACT_CHART_DOC_TOOLTIP_HIDE_IND,
            Self::DocTooltipHideLbl => ACT_CHART_DOC_TOOLTIP_HIDE_LBL,
            Self::DocTooltipInd(i) => ACT_CHART_DOC_TOOLTIP_IND_BASE + i as ActionId,
        }
    }
}
