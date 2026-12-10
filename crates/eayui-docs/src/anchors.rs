use crate::catalog::{self, ComponentId};
use crate::{DocsApp, Route};
use eayui_core::{ActionId, ScrollId};

pub(crate) const SCROLL_SIDEBAR: ScrollId = 1;
pub(crate) const SCROLL_MAIN: ScrollId = 2;
pub(crate) const SCROLL_HOME: ScrollId = 3;

pub(crate) const ACT_NAV_HOME: ActionId = 9;
pub(crate) const ACT_NAV_DOCS: ActionId = 10;
pub(crate) const ACT_NAV_COMPONENTS: ActionId = 11;
pub(crate) const ACT_NAV_THEMES: ActionId = 12;
pub(crate) const ACT_NAV_BLOCKS: ActionId = 22;
pub(crate) const ACT_NAV_CHARTS: ActionId = 23;
pub(crate) const ACT_OPEN_PALETTE: ActionId = 13;
pub(crate) const ACT_CLOSE_PALETTE: ActionId = 14;
pub(crate) const ACT_CYCLE_THEME: ActionId = 15;
pub(crate) const ACT_CLOSE_DRAWER: ActionId = 16;
pub(crate) const ACT_CLOSE_MODAL: ActionId = 17;
pub(crate) const ACT_DETAIL_TAB_PREVIEW: ActionId = 18;
pub(crate) const ACT_DETAIL_TAB_CODE: ActionId = 19;
pub(crate) const ACT_COPY_CODE: ActionId = 20;
pub(crate) const ACT_CLOSE_ALERT_DIALOG: ActionId = 21;
pub(crate) const ACT_CLOSE_SHEET: ActionId = 24;
pub(crate) const ACT_CLOSE_MODAL_DIALOG: ActionId = 25;
pub(crate) const ACT_NAV_TYPESET: ActionId = 26;
pub(crate) const ACT_SIDEBAR_SECTION_BASE: ActionId = 40;

pub(crate) const ACT_SELECT_COMPONENT_BASE: ActionId = 100;

pub(crate) const ACT_MATRIX_SIZE_SM: ActionId = 300;
pub(crate) const ACT_MATRIX_SIZE_MD: ActionId = 301;
pub(crate) const ACT_MATRIX_SIZE_LG: ActionId = 302;
pub(crate) const ACT_MATRIX_STATE_DEFAULT: ActionId = 303;
pub(crate) const ACT_MATRIX_STATE_FOCUSED: ActionId = 304;
pub(crate) const ACT_MATRIX_STATE_DISABLED: ActionId = 305;
pub(crate) const ACT_MATRIX_STATE_INVALID: ActionId = 306;

pub(crate) const ACT_THEME_MODE_DARK: ActionId = 640;
pub(crate) const ACT_THEME_MODE_LIGHT: ActionId = 641;
pub(crate) const ACT_THEME_ACCENT_BASE: ActionId = 642;
pub(crate) const ACT_THEME_RADIUS_BASE: ActionId = 648;
pub(crate) const ACT_COPY_THEME_CODE: ActionId = 655;

pub(crate) const ACT_TYPESET_TAB_DOCS: ActionId = 740;
pub(crate) const ACT_TYPESET_TAB_BUILDER: ActionId = 741;
pub(crate) const ACT_TYPESET_PRESET_BASE: ActionId = 742;
pub(crate) const ACT_TYPESET_CONTEXT_BASE: ActionId = 748;
pub(crate) const ACT_TYPESET_MEASURE_BASE: ActionId = 752;
pub(crate) const ACT_TYPESET_FONT_TOGGLE: ActionId = 756;
pub(crate) const ACT_TYPESET_SLIDER_SIZE: ActionId = 757;
pub(crate) const ACT_TYPESET_SLIDER_LEADING: ActionId = 758;
pub(crate) const ACT_TYPESET_SLIDER_FLOW: ActionId = 759;
pub(crate) const ACT_TYPESET_STREAM_NEXT: ActionId = 760;
pub(crate) const ACT_TYPESET_STREAM_RESET: ActionId = 761;
pub(crate) const ACT_TYPESET_COPY_CODE: ActionId = 762;
pub(crate) const ACT_TOC_SECTION_BASE: ActionId = 780;

pub(crate) const ANCHOR_COMP_PREVIEW: u64 = 0xA100_0001;
pub(crate) const ANCHOR_COMP_INSTALL: u64 = 0xA100_0002;
pub(crate) const ANCHOR_COMP_USAGE: u64 = 0xA100_0003;
pub(crate) const ANCHOR_COMP_EXAMPLES: u64 = 0xA100_0004;
pub(crate) const ANCHOR_COMP_API: u64 = 0xA100_0005;

pub(crate) const ANCHOR_CARD_COMPOSITION: u64 = 0xA110_0001;
pub(crate) const ANCHOR_CARD_SIZE: u64 = 0xA110_0002;
pub(crate) const ANCHOR_CARD_SPACING: u64 = 0xA110_0003;
pub(crate) const ANCHOR_CARD_IMAGE: u64 = 0xA110_0004;
pub(crate) const ANCHOR_CARD_RTL: u64 = 0xA110_0005;

pub(crate) const ANCHOR_CAROUSEL_COMPOSITION: u64 = 0xA120_0001;
pub(crate) const ANCHOR_CAROUSEL_SIZES: u64 = 0xA120_0002;
pub(crate) const ANCHOR_CAROUSEL_SPACING: u64 = 0xA120_0003;
pub(crate) const ANCHOR_CAROUSEL_ORIENTATION: u64 = 0xA120_0004;
pub(crate) const ANCHOR_CAROUSEL_API: u64 = 0xA120_0005;
pub(crate) const ANCHOR_CAROUSEL_PLUGINS: u64 = 0xA120_0006;
pub(crate) const ANCHOR_CAROUSEL_RTL: u64 = 0xA120_0007;

pub(crate) const ANCHOR_AVATAR_COMPOSITION: u64 = 0xA130_0001;
pub(crate) const ANCHOR_AVATAR_BASIC: u64 = 0xA130_0002;
pub(crate) const ANCHOR_AVATAR_BADGE: u64 = 0xA130_0003;
pub(crate) const ANCHOR_AVATAR_BADGE_ICON: u64 = 0xA130_0004;
pub(crate) const ANCHOR_AVATAR_GROUP: u64 = 0xA130_0005;
pub(crate) const ANCHOR_AVATAR_GROUP_COUNT: u64 = 0xA130_0006;
pub(crate) const ANCHOR_AVATAR_GROUP_ICON: u64 = 0xA130_0007;
pub(crate) const ANCHOR_AVATAR_SIZES: u64 = 0xA130_0008;
pub(crate) const ANCHOR_AVATAR_DROPDOWN: u64 = 0xA130_0009;
pub(crate) const ANCHOR_AVATAR_RTL: u64 = 0xA130_000A;
pub(crate) const ANCHOR_AVATAR_POPUP: u64 = 0xA130_000B;

pub(crate) const ANCHOR_TOOLTIP_COMPOSITION: u64 = 0xA140_0001;
pub(crate) const ANCHOR_TOOLTIP_SIDE: u64 = 0xA140_0002;
pub(crate) const ANCHOR_TOOLTIP_KEYBOARD: u64 = 0xA140_0003;
pub(crate) const ANCHOR_TOOLTIP_DISABLED: u64 = 0xA140_0004;
pub(crate) const ANCHOR_TOOLTIP_RTL: u64 = 0xA140_0005;

pub(crate) const ANCHOR_SKELETON_AVATAR: u64 = 0xA150_0001;
pub(crate) const ANCHOR_SKELETON_CARD: u64 = 0xA150_0002;
pub(crate) const ANCHOR_SKELETON_TEXT: u64 = 0xA150_0003;
pub(crate) const ANCHOR_SKELETON_FORM: u64 = 0xA150_0004;
pub(crate) const ANCHOR_SKELETON_TABLE: u64 = 0xA150_0005;
pub(crate) const ANCHOR_SKELETON_RTL: u64 = 0xA150_0006;

pub(crate) const ANCHOR_DT_STICKY: u64 = 0xA160_0001;
pub(crate) const ANCHOR_DT_REORDER: u64 = 0xA160_0002;
pub(crate) const ANCHOR_DT_VISIBILITY: u64 = 0xA160_0003;
pub(crate) const ANCHOR_DT_FORMATTING: u64 = 0xA160_0004;
pub(crate) const ANCHOR_DT_RTL: u64 = 0xA160_0005;

pub(crate) const ANCHOR_DIALOG_COMPOSITION: u64 = 0xA170_0001;
pub(crate) const ANCHOR_DIALOG_CUSTOM_CLOSE: u64 = 0xA170_0002;
pub(crate) const ANCHOR_DIALOG_NO_CLOSE: u64 = 0xA170_0003;
pub(crate) const ANCHOR_DIALOG_STICKY_FOOTER: u64 = 0xA170_0004;
pub(crate) const ANCHOR_DIALOG_SCROLLABLE: u64 = 0xA170_0005;
pub(crate) const ANCHOR_DIALOG_RTL: u64 = 0xA170_0006;

pub(crate) const ANCHOR_DRAWER_COMPOSITION: u64 = 0xA180_0001;
pub(crate) const ANCHOR_DRAWER_POSITION: u64 = 0xA180_0002;
pub(crate) const ANCHOR_DRAWER_HANDLE: u64 = 0xA180_0003;
pub(crate) const ANCHOR_DRAWER_NESTED: u64 = 0xA180_0004;
pub(crate) const ANCHOR_DRAWER_NON_MODAL: u64 = 0xA180_0005;
pub(crate) const ANCHOR_DRAWER_SNAP: u64 = 0xA180_0006;
pub(crate) const ANCHOR_DRAWER_RESPONSIVE: u64 = 0xA180_0007;

pub(crate) const ANCHOR_DATE_PICKER_COMPOSITION: u64 = 0xA190_0001;
pub(crate) const ANCHOR_DATE_PICKER_BASIC: u64 = 0xA190_0002;
pub(crate) const ANCHOR_DATE_PICKER_RANGE: u64 = 0xA190_0003;
pub(crate) const ANCHOR_DATE_PICKER_DOB: u64 = 0xA190_0004;
pub(crate) const ANCHOR_DATE_PICKER_INPUT: u64 = 0xA190_0005;
pub(crate) const ANCHOR_DATE_PICKER_TIME: u64 = 0xA190_0006;
pub(crate) const ANCHOR_DATE_PICKER_NATURAL: u64 = 0xA190_0007;
pub(crate) const ANCHOR_DATE_PICKER_RTL: u64 = 0xA190_0008;

pub(crate) const ANCHOR_AR_SQUARE: u64 = 0xA1A0_0001;
pub(crate) const ANCHOR_AR_PORTRAIT: u64 = 0xA1A0_0002;
pub(crate) const ANCHOR_AR_RTL: u64 = 0xA1A0_0003;

pub(crate) const ANCHOR_CAL_PERSIAN: u64 = 0xA1B0_0001;
pub(crate) const ANCHOR_CAL_TIMEZONE: u64 = 0xA1B0_0002;
pub(crate) const ANCHOR_CAL_BASIC: u64 = 0xA1B0_0003;
pub(crate) const ANCHOR_CAL_RANGE: u64 = 0xA1B0_0004;
pub(crate) const ANCHOR_CAL_CAPTION: u64 = 0xA1B0_0005;
pub(crate) const ANCHOR_CAL_PRESETS: u64 = 0xA1B0_0006;
pub(crate) const ANCHOR_CAL_TIME: u64 = 0xA1B0_0007;
pub(crate) const ANCHOR_CAL_BOOKED: u64 = 0xA1B0_0008;
pub(crate) const ANCHOR_CAL_CUSTOM_DAYS: u64 = 0xA1B0_0009;
pub(crate) const ANCHOR_CAL_WEEK_NUMBERS: u64 = 0xA1B0_000A;
pub(crate) const ANCHOR_CAL_RTL: u64 = 0xA1B0_000B;

pub(crate) const ANCHOR_RESIZABLE_COMPOSITION: u64 = 0xA1C0_0001;
pub(crate) const ANCHOR_RESIZABLE_VERTICAL: u64 = 0xA1C0_0002;
pub(crate) const ANCHOR_RESIZABLE_HANDLE: u64 = 0xA1C0_0003;
pub(crate) const ANCHOR_RESIZABLE_RTL: u64 = 0xA1C0_0004;

pub(crate) const ANCHOR_CHART_COMPONENT: u64 = 0xA1D0_0001;
pub(crate) const ANCHOR_CHART_FIRST: u64 = 0xA1D0_0002;
pub(crate) const ANCHOR_CHART_CONFIG: u64 = 0xA1D0_0003;
pub(crate) const ANCHOR_CHART_THEMING: u64 = 0xA1D0_0004;
pub(crate) const ANCHOR_CHART_TOOLTIP: u64 = 0xA1D0_0005;
pub(crate) const ANCHOR_CHART_LEGEND: u64 = 0xA1D0_0006;
pub(crate) const ANCHOR_CHART_A11Y: u64 = 0xA1D0_0007;
pub(crate) const ANCHOR_CHART_RTL: u64 = 0xA1D0_0008;

pub(crate) const ANCHOR_BUTTON_CURSOR: u64 = 0xA1E0_0001;
pub(crate) const ANCHOR_BUTTON_SIZE: u64 = 0xA1E0_0002;
pub(crate) const ANCHOR_BUTTON_DEFAULT: u64 = 0xA1E0_0003;
pub(crate) const ANCHOR_BUTTON_OUTLINE: u64 = 0xA1E0_0004;
pub(crate) const ANCHOR_BUTTON_SECONDARY: u64 = 0xA1E0_0005;
pub(crate) const ANCHOR_BUTTON_GHOST: u64 = 0xA1E0_0006;
pub(crate) const ANCHOR_BUTTON_DESTRUCTIVE: u64 = 0xA1E0_0007;
pub(crate) const ANCHOR_BUTTON_LINK: u64 = 0xA1E0_0008;
pub(crate) const ANCHOR_BUTTON_ICON: u64 = 0xA1E0_0009;
pub(crate) const ANCHOR_BUTTON_WITH_ICON: u64 = 0xA1E0_000A;
pub(crate) const ANCHOR_BUTTON_ROUNDED: u64 = 0xA1E0_000B;
pub(crate) const ANCHOR_BUTTON_SPINNER: u64 = 0xA1E0_000C;
pub(crate) const ANCHOR_BUTTON_GROUP: u64 = 0xA1E0_000D;
pub(crate) const ANCHOR_BUTTON_AS_LINK: u64 = 0xA1E0_000E;
pub(crate) const ANCHOR_BUTTON_RTL: u64 = 0xA1E0_000F;

pub(crate) const ANCHOR_BG_COMPOSITION: u64 = 0xA1F0_0001;
pub(crate) const ANCHOR_BG_ACCESSIBILITY: u64 = 0xA1F0_0002;
pub(crate) const ANCHOR_BG_VS_TOGGLE: u64 = 0xA1F0_0003;
pub(crate) const ANCHOR_BG_ORIENTATION: u64 = 0xA1F0_0004;
pub(crate) const ANCHOR_BG_SIZE: u64 = 0xA1F0_0005;
pub(crate) const ANCHOR_BG_NESTED: u64 = 0xA1F0_0006;
pub(crate) const ANCHOR_BG_SEPARATOR: u64 = 0xA1F0_0007;
pub(crate) const ANCHOR_BG_SPLIT: u64 = 0xA1F0_0008;
pub(crate) const ANCHOR_BG_INPUT: u64 = 0xA1F0_0009;
pub(crate) const ANCHOR_BG_INPUT_GROUP: u64 = 0xA1F0_000A;
pub(crate) const ANCHOR_BG_DROPDOWN: u64 = 0xA1F0_000B;
pub(crate) const ANCHOR_BG_SELECT: u64 = 0xA1F0_000C;
pub(crate) const ANCHOR_BG_POPOVER: u64 = 0xA1F0_000D;
pub(crate) const ANCHOR_BG_RTL: u64 = 0xA1F0_000E;

pub(crate) const ANCHOR_CAT_BASE: u64 = 0xA200_0000;

pub(crate) const ANCHOR_TYPESET_INTRO: u64 = 0xA300_0001;
pub(crate) const ANCHOR_TYPESET_PRINCIPLES: u64 = 0xA300_0002;
pub(crate) const ANCHOR_TYPESET_OPT_OUT: u64 = 0xA300_0003;
pub(crate) const ANCHOR_TYPESET_STREAMING: u64 = 0xA300_0004;

pub(crate) const ANCHOR_TYPESET_BUILDER_CONTROLS: u64 = 0xA310_0001;
pub(crate) const ANCHOR_TYPESET_BUILDER_PREVIEW: u64 = 0xA310_0002;
pub(crate) const ANCHOR_TYPESET_BUILDER_CODE: u64 = 0xA310_0003;

pub(crate) const ANCHOR_THEMES_CUSTOMIZE: u64 = 0xA400_0001;
pub(crate) const ANCHOR_THEMES_PREVIEW: u64 = 0xA400_0002;
pub(crate) const ANCHOR_THEMES_CODE: u64 = 0xA400_0003;
pub(crate) const ANCHOR_THEMES_TOKENS: u64 = 0xA400_0004;

pub(crate) const ANCHOR_DOCS_OVERVIEW: u64 = 0xA500_0001;
pub(crate) const ANCHOR_DOCS_ENGINE: u64 = 0xA500_0002;

pub(crate) const ACT_PALETTE_ITEM_BASE: ActionId = 1000;


impl DocsApp {
    pub(crate) fn current_toc_entries(&self) -> Vec<(&'static str, u64)> {
        match self.route {
            Route::ComponentsIndex => catalog::Category::ALL
                .into_iter()
                .enumerate()
                .map(|(i, cat)| (cat.label(), ANCHOR_CAT_BASE + i as u64))
                .collect(),
            Route::ComponentDetail(ComponentId::Card) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_CARD_COMPOSITION),
                ("Size", ANCHOR_CARD_SIZE),
                ("Spacing", ANCHOR_CARD_SPACING),
                ("Image", ANCHOR_CARD_IMAGE),
                ("RTL", ANCHOR_CARD_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Carousel) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_CAROUSEL_COMPOSITION),
                ("Sizes", ANCHOR_CAROUSEL_SIZES),
                ("Spacing", ANCHOR_CAROUSEL_SPACING),
                ("Orientation", ANCHOR_CAROUSEL_ORIENTATION),
                ("API", ANCHOR_CAROUSEL_API),
                ("Plugins", ANCHOR_CAROUSEL_PLUGINS),
                ("RTL", ANCHOR_CAROUSEL_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Avatar) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_AVATAR_COMPOSITION),
                ("Basic", ANCHOR_AVATAR_BASIC),
                ("Badge", ANCHOR_AVATAR_BADGE),
                ("Badge with Icon", ANCHOR_AVATAR_BADGE_ICON),
                ("Avatar Group", ANCHOR_AVATAR_GROUP),
                ("Group Count", ANCHOR_AVATAR_GROUP_COUNT),
                ("Group with Icon", ANCHOR_AVATAR_GROUP_ICON),
                ("Sizes", ANCHOR_AVATAR_SIZES),
                ("Dropdown", ANCHOR_AVATAR_DROPDOWN),
                ("RTL", ANCHOR_AVATAR_RTL),
                ("Detail Popup", ANCHOR_AVATAR_POPUP),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Tooltip) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_TOOLTIP_COMPOSITION),
                ("Side", ANCHOR_TOOLTIP_SIDE),
                ("With Keyboard Shortcut", ANCHOR_TOOLTIP_KEYBOARD),
                ("Disabled Button", ANCHOR_TOOLTIP_DISABLED),
                ("RTL", ANCHOR_TOOLTIP_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Skeleton) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Avatar", ANCHOR_SKELETON_AVATAR),
                ("Card", ANCHOR_SKELETON_CARD),
                ("Text", ANCHOR_SKELETON_TEXT),
                ("Form", ANCHOR_SKELETON_FORM),
                ("Table", ANCHOR_SKELETON_TABLE),
                ("RTL", ANCHOR_SKELETON_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::DataTable) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Sticky Header & Scroll", ANCHOR_DT_STICKY),
                ("Drag & Drop Reordering", ANCHOR_DT_REORDER),
                ("Visibility & Row Actions", ANCHOR_DT_VISIBILITY),
                ("Formatting & Empty State", ANCHOR_DT_FORMATTING),
                ("RTL Support", ANCHOR_DT_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Modal | ComponentId::ModalDialog) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_DIALOG_COMPOSITION),
                ("Custom Close Button", ANCHOR_DIALOG_CUSTOM_CLOSE),
                ("No Close Button", ANCHOR_DIALOG_NO_CLOSE),
                ("Sticky Footer", ANCHOR_DIALOG_STICKY_FOOTER),
                ("Scrollable Content", ANCHOR_DIALOG_SCROLLABLE),
                ("RTL", ANCHOR_DIALOG_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Drawer) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_DRAWER_COMPOSITION),
                ("Position", ANCHOR_DRAWER_POSITION),
                ("Swipe Handle", ANCHOR_DRAWER_HANDLE),
                ("Nested", ANCHOR_DRAWER_NESTED),
                ("Non Modal", ANCHOR_DRAWER_NON_MODAL),
                ("Snap Points", ANCHOR_DRAWER_SNAP),
                ("Responsive", ANCHOR_DRAWER_RESPONSIVE),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::DatePicker) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_DATE_PICKER_COMPOSITION),
                ("Basic", ANCHOR_DATE_PICKER_BASIC),
                ("Range Picker", ANCHOR_DATE_PICKER_RANGE),
                ("Date of Birth", ANCHOR_DATE_PICKER_DOB),
                ("Input", ANCHOR_DATE_PICKER_INPUT),
                ("Time Picker", ANCHOR_DATE_PICKER_TIME),
                ("Natural Language", ANCHOR_DATE_PICKER_NATURAL),
                ("RTL", ANCHOR_DATE_PICKER_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::AspectRatio) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Square", ANCHOR_AR_SQUARE),
                ("Portrait", ANCHOR_AR_PORTRAIT),
                ("RTL", ANCHOR_AR_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Calendar) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Persian / Jalali", ANCHOR_CAL_PERSIAN),
                ("TimeZone", ANCHOR_CAL_TIMEZONE),
                ("Basic", ANCHOR_CAL_BASIC),
                ("Range Calendar", ANCHOR_CAL_RANGE),
                ("Month & Year", ANCHOR_CAL_CAPTION),
                ("Presets", ANCHOR_CAL_PRESETS),
                ("Date & Time", ANCHOR_CAL_TIME),
                ("Booked Dates", ANCHOR_CAL_BOOKED),
                ("Custom Cell Size", ANCHOR_CAL_CUSTOM_DAYS),
                ("Week Numbers", ANCHOR_CAL_WEEK_NUMBERS),
                ("RTL", ANCHOR_CAL_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Resizable) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_RESIZABLE_COMPOSITION),
                ("Vertical", ANCHOR_RESIZABLE_VERTICAL),
                ("Handle", ANCHOR_RESIZABLE_HANDLE),
                ("RTL", ANCHOR_RESIZABLE_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Chart) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Component", ANCHOR_CHART_COMPONENT),
                ("Your First Chart", ANCHOR_CHART_FIRST),
                ("Chart Config", ANCHOR_CHART_CONFIG),
                ("Theming", ANCHOR_CHART_THEMING),
                ("Tooltip", ANCHOR_CHART_TOOLTIP),
                ("Legend", ANCHOR_CHART_LEGEND),
                ("Accessibility", ANCHOR_CHART_A11Y),
                ("RTL", ANCHOR_CHART_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::Button) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Cursor", ANCHOR_BUTTON_CURSOR),
                ("Size", ANCHOR_BUTTON_SIZE),
                ("Default", ANCHOR_BUTTON_DEFAULT),
                ("Outline", ANCHOR_BUTTON_OUTLINE),
                ("Secondary", ANCHOR_BUTTON_SECONDARY),
                ("Ghost", ANCHOR_BUTTON_GHOST),
                ("Destructive", ANCHOR_BUTTON_DESTRUCTIVE),
                ("Link", ANCHOR_BUTTON_LINK),
                ("Icon", ANCHOR_BUTTON_ICON),
                ("With Icon", ANCHOR_BUTTON_WITH_ICON),
                ("Rounded", ANCHOR_BUTTON_ROUNDED),
                ("Spinner", ANCHOR_BUTTON_SPINNER),
                ("Button Group", ANCHOR_BUTTON_GROUP),
                ("As Link", ANCHOR_BUTTON_AS_LINK),
                ("RTL", ANCHOR_BUTTON_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(ComponentId::ButtonGroup) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Composition", ANCHOR_BG_COMPOSITION),
                ("Accessibility", ANCHOR_BG_ACCESSIBILITY),
                ("vs ToggleGroup", ANCHOR_BG_VS_TOGGLE),
                ("Orientation", ANCHOR_BG_ORIENTATION),
                ("Size", ANCHOR_BG_SIZE),
                ("Nested", ANCHOR_BG_NESTED),
                ("Separator", ANCHOR_BG_SEPARATOR),
                ("Split", ANCHOR_BG_SPLIT),
                ("Input", ANCHOR_BG_INPUT),
                ("Input Group", ANCHOR_BG_INPUT_GROUP),
                ("Dropdown Menu", ANCHOR_BG_DROPDOWN),
                ("Select", ANCHOR_BG_SELECT),
                ("Popover", ANCHOR_BG_POPOVER),
                ("RTL", ANCHOR_BG_RTL),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::ComponentDetail(_) => vec![
                ("Preview", ANCHOR_COMP_PREVIEW),
                ("Installation", ANCHOR_COMP_INSTALL),
                ("Usage", ANCHOR_COMP_USAGE),
                ("Examples & Variants", ANCHOR_COMP_EXAMPLES),
                ("API Reference", ANCHOR_COMP_API),
            ],
            Route::Typeset => {
                if self.typeset_builder_mode {
                    vec![
                        ("Presets & Rhythm", ANCHOR_TYPESET_BUILDER_CONTROLS),
                        ("Live Preview", ANCHOR_TYPESET_BUILDER_PREVIEW),
                        ("Pure Rust Preset", ANCHOR_TYPESET_BUILDER_CODE),
                    ]
                } else {
                    vec![
                        ("Overview", ANCHOR_TYPESET_INTRO),
                        ("Principles & Features", ANCHOR_TYPESET_PRINCIPLES),
                        ("Opting Out", ANCHOR_TYPESET_OPT_OUT),
                        ("Streaming & Prior Art", ANCHOR_TYPESET_STREAMING),
                    ]
                }
            }
            Route::Themes => vec![
                ("Customize Tokens", ANCHOR_THEMES_CUSTOMIZE),
                ("Live Preview", ANCHOR_THEMES_PREVIEW),
                ("Generated Code", ANCHOR_THEMES_CODE),
                ("Semantic Tokens", ANCHOR_THEMES_TOKENS),
            ],
            Route::Docs | Route::Home | Route::Blocks | Route::Charts => vec![
                ("Overview", ANCHOR_DOCS_OVERVIEW),
                ("Native Rust Engine", ANCHOR_DOCS_ENGINE),
            ],
        }
    }
}
