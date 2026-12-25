use eayui_core::ActionId;

/// Active category tab on `/charts` (`0..7`).
pub const ACT_CHARTS_TAB_BASE: ActionId = 3000;
/// Range filter on Area Chart - Interactive (`0=3m, 1=30d, 2=7d`).
pub const ACT_CHARTS_AREA_RANGE_BASE: ActionId = 3010;
/// KPI series toggle on Bar Chart - Interactive (`0=Desktop, 1=Mobile`).
pub const ACT_CHARTS_BAR_KPI_BASE: ActionId = 3014;
/// KPI series toggle on Line Chart - Interactive (`0=Desktop, 1=Mobile`).
pub const ACT_CHARTS_LINE_KPI_BASE: ActionId = 3016;
/// Active slice/month selector on Pie Chart - Interactive (`0..5`: Jan..May).
pub const ACT_CHARTS_PIE_MONTH_BASE: ActionId = 3020;
/// Active bar click selection on `Bar Chart - Active` (`0..5`).
pub const ACT_CHARTS_ACTIVE_BAR_BASE: ActionId = 3026;
/// Toggle inline Rust code snippet on any `/charts` showcase card (`3040..3110`).
pub const ACT_CHARTS_CODE_TOGGLE_BASE: ActionId = 3040;
/// Navigate from `/charts` header CTA directly to `/docs/components/chart`.
pub const ACT_CHARTS_OPEN_DOCS: ActionId = 3115;
/// Navigate from `/docs/components/chart` directly to the `/charts` library gallery.
pub const ACT_CHARTS_OPEN_LIBRARY: ActionId = 3116;
/// Toggle tooltip indicator style on `/docs/components/chart` Tooltip showcase (`0..4`).
pub const ACT_CHART_DOC_TOOLTIP_IND_BASE: ActionId = 3120;
/// Toggle `hideLabel` on `/docs/components/chart` Tooltip showcase.
pub const ACT_CHART_DOC_TOOLTIP_HIDE_LBL: ActionId = 3124;
/// Toggle `hideIndicator` on `/docs/components/chart` Tooltip showcase.
pub const ACT_CHART_DOC_TOOLTIP_HIDE_IND: ActionId = 3125;
/// Toggle step progression in "Your First Chart" (`0..5`: Base, Grid, Axis, Tooltip, Legend).
pub const ACT_CHART_DOC_STEP_BASE: ActionId = 3130;
/// Select bar index in `/docs/components/chart` interactive preview (`0..6`).
pub const ACT_CHART_DOC_BAR_SEL_BASE: ActionId = 3140;
/// Toggle Desktop/Mobile legend series in `/docs/components/chart` preview (`0..2`).
pub const ACT_CHART_DOC_SERIES_BASE: ActionId = 3150;
/// Toggle LTR vs RTL on `/docs/components/chart` RTL example.
pub const ACT_CHART_DOC_RTL_TOGGLE: ActionId = 3155;
/// Global ON/OFF switch for interactive spring hover tooltips across all charts.
pub const ACT_CHARTS_TOGGLE_TOOLTIPS: ActionId = 3156;
/// Gallery category filter on `/charts` (`0` = all types, `1..=7` = category).
pub const ACT_CHARTS_GALLERY_FILTER_BASE: ActionId = 3260;
/// Previous gallery page on `/charts`.
pub const ACT_CHARTS_GALLERY_PREV: ActionId = 3270;
/// Next gallery page on `/charts`.
pub const ACT_CHARTS_GALLERY_NEXT: ActionId = 3271;
/// Open a gallery entry's detail view on `/charts` (`3280..3344`, entry index).
pub const ACT_CHARTS_GALLERY_OPEN_BASE: ActionId = 3280;
/// Close the gallery detail view on `/charts`.
pub const ACT_CHARTS_GALLERY_CLOSE: ActionId = 3350;
/// Pick a variant in the gallery detail view (`3360..3376`, variant index).
pub const ACT_CHARTS_GALLERY_VARIANT_BASE: ActionId = 3360;
/// Toggle a live prop in the gallery detail view (`3380..3385`: grid, labels, tooltip, legend, animate).
pub const ACT_CHARTS_GALLERY_FLAG_BASE: ActionId = 3380;
/// Replay the entrance animation in the gallery detail view.
pub const ACT_CHARTS_GALLERY_REPLAY: ActionId = 3390;
/// Toggle a legend series in the gallery detail view (`3392..3394`: Desktop, Mobile).
pub const ACT_CHARTS_GALLERY_SERIES_BASE: ActionId = 3392;
/// Click-select a data point in the gallery detail view (`3400..3432`, point index).
pub const ACT_CHARTS_GALLERY_SELECT_BASE: ActionId = 3400;
/// Bring an example into the playground at the top of the page (`3440..3455`, variant index).
pub const ACT_CHARTS_GALLERY_TRY_BASE: ActionId = 3440;
/// Focus the gallery search field.
pub const ACT_CHARTS_GALLERY_SEARCH_FOCUS: ActionId = 3456;
/// Copy the code of an example (`3460..3476`, variant index; 15 is the playground).
pub const ACT_CHARTS_GALLERY_COPY_BASE: ActionId = 3460;

/// Interactive state for the `/charts` gallery and `/docs/components/chart` doc page.
#[derive(Debug, Clone)]
pub struct ChartsShowcaseState {
    /// Active `/charts` tab (`0=Gallery, 1=Area, 2=Bar, 3=Line, 4=Pie, 5=Radar, 6=Radial, 7=Tooltips`).
    pub active_tab: usize,
    /// Gallery category filter (`0` = all types).
    pub gallery_filter: usize,
    /// Case-insensitive substring filter on chart name / blurb.
    pub gallery_query: String,
    /// Zero-based gallery page.
    pub gallery_page: usize,
    /// Gallery entry shown in the detail view, if any.
    pub gallery_open: Option<usize>,
    /// Variant shown in the gallery detail view.
    pub gallery_variant: usize,
    /// Live props switched *off* in the detail view (bit per `ACT_CHARTS_GALLERY_FLAG_BASE` offset).
    pub gallery_flags_off: u8,
    /// Bumped to replay the detail view's entrance animations.
    pub gallery_replay: u64,
    /// Hidden legend series in the detail view (bit 0 = Desktop, bit 1 = Mobile).
    pub gallery_hidden: u8,
    /// Click-selected data point in the detail view.
    pub gallery_selected: Option<usize>,
    /// Example whose code was copied last (15 is the playground).
    pub gallery_copied: Option<usize>,
    /// Active range filter on `Area Chart - Interactive` (`0=Last 3 months, 1=Last 30 days, 2=Last 7 days`).
    pub area_range_idx: usize,
    /// Active KPI series on `Bar Chart - Interactive` (`0=Desktop, 1=Mobile`).
    pub bar_interactive_kpi: usize,
    /// Active KPI series on `Line Chart - Interactive` (`0=Desktop, 1=Mobile`).
    pub line_interactive_kpi: usize,
    /// Active month index (`0..5`: Jan..May) on `Pie Chart - Interactive`.
    pub pie_interactive_month: usize,
    /// Active highlighted bar index (`0..5`) on `Bar Chart - Active`.
    pub active_bar_idx: usize,
    /// Currently expanded `"View Code"` card ID on `/charts` (`None` if all collapsed).
    pub expanded_code_card: Option<usize>,
    /// Active indicator style on `/docs/components/chart` Tooltip section (`0=Dot, 1=Line, 2=Dashed, 3=None`).
    pub doc_tooltip_indicator: usize,
    /// Whether `hideLabel` is enabled in the `/docs/components/chart` Tooltip section.
    pub doc_tooltip_hide_label: bool,
    /// Whether `hideIndicator` is enabled in the `/docs/components/chart` Tooltip section.
    pub doc_tooltip_hide_indicator: bool,
    /// Active progression step (`0..5`) in "Your First Chart" interactive builder.
    pub doc_first_step: usize,
    /// Selected month index (`0..6`) in the `/docs/components/chart` main demo.
    pub doc_selected_bar: usize,
    /// Hidden flags `[Desktop, Mobile]` in the `/docs/components/chart` main demo.
    pub doc_series_hidden: [bool; 2],
    /// Whether the `/docs/components/chart` RTL demo is mirrored to RTL (`true` by default).
    pub doc_rtl_enabled: bool,
    /// Global toggle controlling whether interactive hover tooltips appear on charts (`true` by default).
    pub tooltips_enabled: bool,
}

impl Default for ChartsShowcaseState {
    fn default() -> Self {
        Self {
            active_tab: 0,
            gallery_filter: 0,
            gallery_query: String::new(),
            gallery_page: 0,
            gallery_open: None,
            gallery_variant: 0,
            gallery_flags_off: 0,
            gallery_replay: 0,
            gallery_hidden: 0,
            gallery_selected: None,
            gallery_copied: None,
            area_range_idx: 0,
            bar_interactive_kpi: 0,
            line_interactive_kpi: 0,
            pie_interactive_month: 0,
            active_bar_idx: 2, // Firefox highlighted like shadcn screenshot
            expanded_code_card: None,
            doc_tooltip_indicator: 0,
            doc_tooltip_hide_label: false,
            doc_tooltip_hide_indicator: false,
            doc_first_step: 4, // Full chart (Base + Grid + Axis + Tooltip + Legend)
            doc_selected_bar: 2,
            doc_series_hidden: [false, false],
            doc_rtl_enabled: true,
            tooltips_enabled: true,
        }
    }
}
