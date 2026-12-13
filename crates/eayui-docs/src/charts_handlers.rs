use crate::catalog::ComponentId;
use crate::previews::{
    ACT_CHART_DOC_BAR_SEL_BASE, ACT_CHART_DOC_RTL_TOGGLE, ACT_CHART_DOC_SERIES_BASE,
    ACT_CHART_DOC_STEP_BASE, ACT_CHART_DOC_TOOLTIP_HIDE_IND, ACT_CHART_DOC_TOOLTIP_HIDE_LBL,
    ACT_CHART_DOC_TOOLTIP_IND_BASE, ACT_CHARTS_ACTIVE_BAR_BASE, ACT_CHARTS_AREA_RANGE_BASE,
    ACT_CHARTS_BAR_KPI_BASE, ACT_CHARTS_CODE_TOGGLE_BASE, ACT_CHARTS_GALLERY_CLOSE,
    ACT_CHARTS_GALLERY_FILTER_BASE, ACT_CHARTS_GALLERY_FLAG_BASE, ACT_CHARTS_GALLERY_NEXT,
    ACT_CHARTS_GALLERY_OPEN_BASE, ACT_CHARTS_GALLERY_PREV, ACT_CHARTS_GALLERY_REPLAY,
    ACT_CHARTS_GALLERY_SEARCH_FOCUS, ACT_CHARTS_GALLERY_SELECT_BASE,
    ACT_CHARTS_GALLERY_SERIES_BASE, ACT_CHARTS_GALLERY_TOC_BASE, ACT_CHARTS_GALLERY_VARIANT_BASE,
    ACT_CHARTS_LINE_KPI_BASE, ACT_CHARTS_OPEN_DOCS, ACT_CHARTS_OPEN_LIBRARY,
    ACT_CHARTS_PIE_MONTH_BASE, ACT_CHARTS_TAB_BASE, ACT_CHARTS_TOGGLE_TOOLTIPS,
};
use crate::{DocsApp, FocusedField, Route};
use eayui_core::ActionId;

impl DocsApp {
    pub(crate) fn handle_charts_actions(&mut self, action_id: ActionId) -> bool {
        if action_id == ACT_CHARTS_GALLERY_SEARCH_FOCUS {
            self.focused_field = if self.focused_field == Some(FocusedField::ChartsGallerySearch) {
                None
            } else {
                Some(FocusedField::ChartsGallerySearch)
            };
            return true;
        }
        let cs = &mut self.preview.charts;
        match action_id {
            id if (ACT_CHARTS_TAB_BASE..ACT_CHARTS_TAB_BASE + 8).contains(&id) => {
                // Section tabs retired; every chart type is in the gallery.
                let _ = id;
                cs.active_tab = 0;
                cs.expanded_code_card = None;
            }
            id if (ACT_CHARTS_GALLERY_FILTER_BASE..ACT_CHARTS_GALLERY_FILTER_BASE + 8)
                .contains(&id) =>
            {
                cs.gallery_filter = (id - ACT_CHARTS_GALLERY_FILTER_BASE) as usize;
                cs.gallery_page = 0;
                cs.gallery_open = None;
            }
            ACT_CHARTS_GALLERY_PREV => {
                cs.gallery_page = cs.gallery_page.saturating_sub(1);
                cs.gallery_open = None;
            }
            ACT_CHARTS_GALLERY_NEXT => {
                let last =
                    crate::charts::gallery_page_count(cs.gallery_filter, &cs.gallery_query) - 1;
                cs.gallery_page = (cs.gallery_page + 1).min(last);
                cs.gallery_open = None;
            }
            id if (ACT_CHARTS_GALLERY_OPEN_BASE..ACT_CHARTS_GALLERY_OPEN_BASE + 64)
                .contains(&id) =>
            {
                cs.gallery_open = Some((id - ACT_CHARTS_GALLERY_OPEN_BASE) as usize);
                cs.gallery_variant = 0;
                cs.gallery_flags_off = 0;
                cs.gallery_hidden = 0;
                cs.gallery_selected = None;
                cs.gallery_replay += 1;
            }
            ACT_CHARTS_GALLERY_CLOSE => {
                cs.gallery_open = None;
            }
            id if (ACT_CHARTS_GALLERY_TOC_BASE..ACT_CHARTS_GALLERY_TOC_BASE + 16).contains(&id) => {
                let slot = id - ACT_CHARTS_GALLERY_TOC_BASE;
                // Same scroll id as `render_charts_page`.
                self.pending_toc_anchor.set(Some((
                    crate::SCROLL_MAIN + 103,
                    crate::charts::gallery_section_anchor(slot),
                )));
            }
            id if (ACT_CHARTS_GALLERY_VARIANT_BASE..ACT_CHARTS_GALLERY_VARIANT_BASE + 16)
                .contains(&id) =>
            {
                cs.gallery_variant = (id - ACT_CHARTS_GALLERY_VARIANT_BASE) as usize;
                cs.gallery_hidden = 0;
                cs.gallery_selected = None;
                cs.gallery_replay += 1;
            }
            id if (ACT_CHARTS_GALLERY_FLAG_BASE..ACT_CHARTS_GALLERY_FLAG_BASE + 5)
                .contains(&id) =>
            {
                let bit = (id - ACT_CHARTS_GALLERY_FLAG_BASE) as u8;
                cs.gallery_flags_off ^= 1 << bit;
                // Toggling "Animate" replays so the change is visible.
                if bit == 4 {
                    cs.gallery_replay += 1;
                }
            }
            ACT_CHARTS_GALLERY_REPLAY => cs.gallery_replay += 1,
            id if (ACT_CHARTS_GALLERY_SERIES_BASE..ACT_CHARTS_GALLERY_SERIES_BASE + 2)
                .contains(&id) =>
            {
                cs.gallery_hidden ^= 1 << (id - ACT_CHARTS_GALLERY_SERIES_BASE);
            }
            id if (ACT_CHARTS_GALLERY_SELECT_BASE..ACT_CHARTS_GALLERY_SELECT_BASE + 32)
                .contains(&id) =>
            {
                let i = (id - ACT_CHARTS_GALLERY_SELECT_BASE) as usize;
                cs.gallery_selected = (cs.gallery_selected != Some(i)).then_some(i);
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
