//! Typed messages for the `charts` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum ChartsPageMsg {
    ChartsActiveBarBase(usize),
    ChartsAreaRangeBase(usize),
    ChartsBarKpiBase(usize),
    ChartsCodeToggleBase(usize),
    ChartsGalleryClose,
    ChartsGalleryCopyBase(usize),
    ChartsGalleryFilterBase(usize),
    ChartsGalleryFlagBase(usize),
    ChartsGalleryNext,
    ChartsGalleryOpenBase(usize),
    ChartsGalleryPrev,
    ChartsGalleryReplay,
    ChartsGallerySearchFocus,
    ChartsGallerySelectBase(usize),
    ChartsGallerySeriesBase(usize),
    ChartsGalleryTryBase(usize),
    ChartsGalleryVariantBase(usize),
    ChartsLineKpiBase(usize),
    ChartsOpenDocs,
    ChartsPieMonthBase(usize),
    ChartsTabBase(usize),
    ChartsToggleTooltips,
}

impl ChartsPageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::ChartsActiveBarBase(i) => crate::previews::ACT_CHARTS_ACTIVE_BAR_BASE + i as u64,
            Self::ChartsAreaRangeBase(i) => crate::previews::ACT_CHARTS_AREA_RANGE_BASE + i as u64,
            Self::ChartsBarKpiBase(i) => crate::previews::ACT_CHARTS_BAR_KPI_BASE + i as u64,
            Self::ChartsCodeToggleBase(i) => {
                crate::previews::ACT_CHARTS_CODE_TOGGLE_BASE + i as u64
            }
            Self::ChartsGalleryClose => crate::previews::ACT_CHARTS_GALLERY_CLOSE,
            Self::ChartsGalleryFilterBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_FILTER_BASE + i as u64
            }
            Self::ChartsGalleryFlagBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_FLAG_BASE + i as u64
            }
            Self::ChartsGalleryNext => crate::previews::ACT_CHARTS_GALLERY_NEXT,
            Self::ChartsGalleryOpenBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_OPEN_BASE + i as u64
            }
            Self::ChartsGalleryPrev => crate::previews::ACT_CHARTS_GALLERY_PREV,
            Self::ChartsGalleryReplay => crate::previews::ACT_CHARTS_GALLERY_REPLAY,
            Self::ChartsGallerySearchFocus => crate::previews::ACT_CHARTS_GALLERY_SEARCH_FOCUS,
            Self::ChartsGallerySelectBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_SELECT_BASE + i as u64
            }
            Self::ChartsGallerySeriesBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_SERIES_BASE + i as u64
            }
            Self::ChartsGalleryTryBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_TRY_BASE + i as u64
            }
            Self::ChartsGalleryCopyBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_COPY_BASE + i as u64
            }
            Self::ChartsGalleryVariantBase(i) => {
                crate::previews::ACT_CHARTS_GALLERY_VARIANT_BASE + i as u64
            }
            Self::ChartsLineKpiBase(i) => crate::previews::ACT_CHARTS_LINE_KPI_BASE + i as u64,
            Self::ChartsOpenDocs => crate::previews::ACT_CHARTS_OPEN_DOCS,
            Self::ChartsPieMonthBase(i) => crate::previews::ACT_CHARTS_PIE_MONTH_BASE + i as u64,
            Self::ChartsTabBase(i) => crate::previews::ACT_CHARTS_TAB_BASE + i as u64,
            Self::ChartsToggleTooltips => crate::previews::ACT_CHARTS_TOGGLE_TOOLTIPS,
        }
    }
}
