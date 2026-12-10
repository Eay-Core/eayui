use crate::catalog::ComponentId;
use crate::previews::{
    ACT_CHART_DOC_BAR_SEL_BASE, ACT_CHART_DOC_RTL_TOGGLE, ACT_CHART_DOC_SERIES_BASE,
    ACT_CHART_DOC_STEP_BASE, ACT_CHART_DOC_TOOLTIP_HIDE_IND, ACT_CHART_DOC_TOOLTIP_HIDE_LBL,
    ACT_CHART_DOC_TOOLTIP_IND_BASE, ACT_CHARTS_ACTIVE_BAR_BASE, ACT_CHARTS_AREA_RANGE_BASE,
    ACT_CHARTS_BAR_KPI_BASE, ACT_CHARTS_CODE_TOGGLE_BASE, ACT_CHARTS_LINE_KPI_BASE,
    ACT_CHARTS_OPEN_DOCS, ACT_CHARTS_OPEN_LIBRARY, ACT_CHARTS_PIE_MONTH_BASE, ACT_CHARTS_TAB_BASE,
    ACT_CHARTS_TOGGLE_TOOLTIPS,
};
use crate::{DocsApp, Route};
use eayui_core::ActionId;

impl DocsApp {
    pub(crate) fn handle_charts_actions(&mut self, action_id: ActionId) -> bool {
        let cs = &mut self.preview.charts;
        match action_id {
            id if (ACT_CHARTS_TAB_BASE..ACT_CHARTS_TAB_BASE + 7).contains(&id) => {
                cs.active_tab = (id - ACT_CHARTS_TAB_BASE) as usize;
                cs.expanded_code_card = None;
            }
            id if (ACT_CHARTS_AREA_RANGE_BASE..ACT_CHARTS_AREA_RANGE_BASE + 3).contains(&id) => {
                cs.area_range_idx = (id - ACT_CHARTS_AREA_RANGE_BASE) as usize;
            }
            id if (ACT_CHARTS_BAR_KPI_BASE..ACT_CHARTS_BAR_KPI_BASE + 2).contains(&id) => {
                cs.bar_interactive_kpi = (id - ACT_CHARTS_BAR_KPI_BASE) as usize;
            }
            id if (ACT_CHARTS_LINE_KPI_BASE..ACT_CHARTS_LINE_KPI_BASE + 2).contains(&id) => {
                cs.line_interactive_kpi = (id - ACT_CHARTS_LINE_KPI_BASE) as usize;
            }
            id if (ACT_CHARTS_PIE_MONTH_BASE..ACT_CHARTS_PIE_MONTH_BASE + 5).contains(&id) => {
                cs.pie_interactive_month = (id - ACT_CHARTS_PIE_MONTH_BASE) as usize;
            }
            id if (ACT_CHARTS_ACTIVE_BAR_BASE..ACT_CHARTS_ACTIVE_BAR_BASE + 5).contains(&id) => {
                cs.active_bar_idx = (id - ACT_CHARTS_ACTIVE_BAR_BASE) as usize;
            }
            id if (ACT_CHARTS_CODE_TOGGLE_BASE..ACT_CHARTS_CODE_TOGGLE_BASE + 70).contains(&id) => {
                let card_id = (id - ACT_CHARTS_CODE_TOGGLE_BASE) as usize;
                cs.expanded_code_card = if cs.expanded_code_card == Some(card_id) {
                    None
                } else {
                    Some(card_id)
                };
            }
            ACT_CHARTS_OPEN_DOCS => {
                self.navigate_to(Route::ComponentDetail(ComponentId::Chart));
            }
            ACT_CHARTS_OPEN_LIBRARY => {
                self.navigate_to(Route::Charts);
            }
            id if (ACT_CHART_DOC_TOOLTIP_IND_BASE..ACT_CHART_DOC_TOOLTIP_IND_BASE + 4)
                .contains(&id) =>
            {
                cs.doc_tooltip_indicator = (id - ACT_CHART_DOC_TOOLTIP_IND_BASE) as usize;
            }
            ACT_CHART_DOC_TOOLTIP_HIDE_LBL => {
                cs.doc_tooltip_hide_label = !cs.doc_tooltip_hide_label;
            }
            ACT_CHART_DOC_TOOLTIP_HIDE_IND => {
                cs.doc_tooltip_hide_indicator = !cs.doc_tooltip_hide_indicator;
            }
            id if (ACT_CHART_DOC_STEP_BASE..ACT_CHART_DOC_STEP_BASE + 5).contains(&id) => {
                cs.doc_first_step = (id - ACT_CHART_DOC_STEP_BASE) as usize;
            }
            id if (ACT_CHART_DOC_BAR_SEL_BASE..ACT_CHART_DOC_BAR_SEL_BASE + 6).contains(&id) => {
                cs.doc_selected_bar = (id - ACT_CHART_DOC_BAR_SEL_BASE) as usize;
            }
            id if (ACT_CHART_DOC_SERIES_BASE..ACT_CHART_DOC_SERIES_BASE + 2).contains(&id) => {
                let idx = (id - ACT_CHART_DOC_SERIES_BASE) as usize;
                cs.doc_series_hidden[idx] = !cs.doc_series_hidden[idx];
            }
            ACT_CHART_DOC_RTL_TOGGLE => {
                cs.doc_rtl_enabled = !cs.doc_rtl_enabled;
            }
            ACT_CHARTS_TOGGLE_TOOLTIPS => {
                cs.tooltips_enabled = !cs.tooltips_enabled;
            }
            _ => return false,
        }
        true
    }
}
