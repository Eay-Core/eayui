//! Scroll IDs, global navigation action IDs, and Right Sidebar TOC anchors.

mod toc;

use eayui_core::{ActionId, ScrollId};

pub(crate) const SCROLL_SIDEBAR: ScrollId = 1;
pub(crate) const SCROLL_MAIN: ScrollId = 2;
/// Page of the block with index 0; each block page keeps its own place.
pub(crate) const SCROLL_BLOCK: ScrollId = 0xB10C_0000;
pub(crate) const SCROLL_HOME: ScrollId = 3;
pub(crate) const SCROLL_COMMAND_PALETTE: ScrollId = 4;
pub(crate) const SCROLL_BLOCKS_SIDEBAR: ScrollId = 5;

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
pub(crate) const ACT_DETAIL_TAB_PLAYGROUND: ActionId = 27;
pub(crate) const ACT_NAV_BENCHMARKS: ActionId = 28;
pub(crate) const ACT_CODE_SYNTAX_UI: ActionId = 29;
pub(crate) const ACT_CODE_SYNTAX_BUILDER: ActionId = 30;
pub(crate) const ACT_COPY_AGENT_SKILL: ActionId = 31;
pub(crate) const ACT_OPEN_GITHUB: ActionId = 32;
pub(crate) const ACT_NAV_MOTION: ActionId = 33;
pub(crate) const ACT_NAV_AI: ActionId = 34;
pub(crate) const ACT_NAV_ICONS: ActionId = 35;
pub(crate) const ACT_NAV_CHANGELOG: ActionId = 36;
pub(crate) const ACT_OPEN_CRATES_IO: ActionId = 37;
pub(crate) const ACT_OPEN_DOCS_RS: ActionId = 38;
pub(crate) const ACT_COPY_CARGO_ADD: ActionId = 39;
pub(crate) const ACT_SIDEBAR_SECTION_BASE: ActionId = 40;
pub(crate) const ACT_NAV_SKILLS: ActionId = 53;
pub(crate) const ACT_LIVE_STATS_REFRESH: ActionId = 54;
pub(crate) const ACT_NAV_STARTER: ActionId = 55;
pub(crate) const ACT_SIDEBAR_CLEAR_SEARCH: ActionId = 58;
pub(crate) const ACT_TOGGLE_DOCS_SIDEBAR: ActionId = 59;
pub(crate) const ACT_TOGGLE_SIDEBAR_SWITCHER: ActionId = 60;
pub(crate) const ACT_COMP_INSTALL_TAB_BASE: ActionId = 61;
pub(crate) const ACT_COMP_INSTALL_COPY: ActionId = 64;
pub(crate) const ACT_COMP_FAQ_BASE: ActionId = 65;
pub(crate) const ACT_COPY_CLI_INSTALL: ActionId = 69;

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
pub(crate) const ANCHOR_COMP_FAQ: u64 = 0xA100_0006;
pub(crate) const ANCHOR_COMP_RELATED: u64 = 0xA100_0007;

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

pub(crate) const ANCHOR_DESCRIPTION_LAYOUT: u64 = 0xA220_0001;
pub(crate) const ANCHOR_DESCRIPTION_SPAN: u64 = 0xA220_0002;
pub(crate) const ANCHOR_DESCRIPTION_BESIDE: u64 = 0xA220_0003;

pub(crate) const ANCHOR_DT_STICKY: u64 = 0xA160_0001;
pub(crate) const ANCHOR_DT_REORDER: u64 = 0xA160_0002;
pub(crate) const ANCHOR_DT_VISIBILITY: u64 = 0xA160_0003;
pub(crate) const ANCHOR_DT_FORMATTING: u64 = 0xA160_0004;
pub(crate) const ANCHOR_DT_RTL: u64 = 0xA160_0005;
pub(crate) const ANCHOR_DT_PAGINATION: u64 = 0xA160_0006;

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

pub(crate) const ANCHOR_CB_CHECKED: u64 = 0xA1F4_0001;
pub(crate) const ANCHOR_CB_INVALID: u64 = 0xA1F4_0002;
pub(crate) const ANCHOR_CB_BASIC: u64 = 0xA1F4_0003;
pub(crate) const ANCHOR_CB_DESCRIPTION: u64 = 0xA1F4_0004;
pub(crate) const ANCHOR_CB_DISABLED: u64 = 0xA1F4_0005;
pub(crate) const ANCHOR_CB_GROUP: u64 = 0xA1F4_0006;
pub(crate) const ANCHOR_CB_TABLE: u64 = 0xA1F4_0007;
pub(crate) const ANCHOR_CB_RTL: u64 = 0xA1F4_0008;

pub(crate) const ANCHOR_COMBO_COMPOSITION: u64 = 0xA1F8_0001;
pub(crate) const ANCHOR_COMBO_BASIC: u64 = 0xA1F8_0002;
pub(crate) const ANCHOR_COMBO_MULTIPLE: u64 = 0xA1F8_0003;
pub(crate) const ANCHOR_COMBO_CLEAR: u64 = 0xA1F8_0004;
pub(crate) const ANCHOR_COMBO_GROUPS: u64 = 0xA1F8_0005;
pub(crate) const ANCHOR_COMBO_CUSTOM: u64 = 0xA1F8_0006;
pub(crate) const ANCHOR_COMBO_INVALID: u64 = 0xA1F8_0007;
pub(crate) const ANCHOR_COMBO_DISABLED: u64 = 0xA1F8_0008;
pub(crate) const ANCHOR_COMBO_AUTO_HI: u64 = 0xA1F8_0009;
pub(crate) const ANCHOR_COMBO_POPUP: u64 = 0xA1F8_000A;
pub(crate) const ANCHOR_COMBO_INPUT_GRP: u64 = 0xA1F8_000B;
pub(crate) const ANCHOR_COMBO_RTL: u64 = 0xA1F8_000C;

pub(crate) const ANCHOR_CTX_COMPOSITION: u64 = 0xA1FC_0001;
pub(crate) const ANCHOR_CTX_BASIC: u64 = 0xA1FC_0002;
pub(crate) const ANCHOR_CTX_SUBMENU: u64 = 0xA1FC_0003;
pub(crate) const ANCHOR_CTX_SHORTCUTS: u64 = 0xA1FC_0004;
pub(crate) const ANCHOR_CTX_GROUPS: u64 = 0xA1FC_0005;
pub(crate) const ANCHOR_CTX_ICONS: u64 = 0xA1FC_0006;
pub(crate) const ANCHOR_CTX_CHECKBOXES: u64 = 0xA1FC_0007;
pub(crate) const ANCHOR_CTX_RADIO: u64 = 0xA1FC_0008;
pub(crate) const ANCHOR_CTX_DESTRUCTIVE: u64 = 0xA1FC_0009;
pub(crate) const ANCHOR_CTX_SIDES: u64 = 0xA1FC_000A;
pub(crate) const ANCHOR_CTX_RTL: u64 = 0xA1FC_000B;

pub(crate) const ANCHOR_LABEL_CALLOUT: u64 = 0xA1FD_0001;
pub(crate) const ANCHOR_LABEL_FIELD: u64 = 0xA1FD_0002;
pub(crate) const ANCHOR_LABEL_STATES: u64 = 0xA1FD_0003;
pub(crate) const ANCHOR_LABEL_RTL: u64 = 0xA1FD_0004;

pub(crate) const ANCHOR_SW_DESCRIPTION: u64 = 0xA1FE_0001;
pub(crate) const ANCHOR_SW_CHOICE_CARD: u64 = 0xA1FE_0002;
pub(crate) const ANCHOR_SW_DISABLED: u64 = 0xA1FE_0003;
pub(crate) const ANCHOR_SW_INVALID: u64 = 0xA1FE_0004;
pub(crate) const ANCHOR_SW_SIZE: u64 = 0xA1FE_0005;
pub(crate) const ANCHOR_SW_RTL: u64 = 0xA1FE_0006;

pub(crate) const ANCHOR_IG_COMPOSITION: u64 = 0xA1FF_0001;
pub(crate) const ANCHOR_IG_ALIGN: u64 = 0xA1FF_0002;
pub(crate) const ANCHOR_IG_ICON: u64 = 0xA1FF_0003;
pub(crate) const ANCHOR_IG_TEXT: u64 = 0xA1FF_0004;
pub(crate) const ANCHOR_IG_BUTTON: u64 = 0xA1FF_0005;
pub(crate) const ANCHOR_IG_KBD: u64 = 0xA1FF_0006;
pub(crate) const ANCHOR_IG_DROPDOWN: u64 = 0xA1FF_0007;
pub(crate) const ANCHOR_IG_SPINNER: u64 = 0xA1FF_0008;
pub(crate) const ANCHOR_IG_TEXTAREA: u64 = 0xA1FF_0009;
pub(crate) const ANCHOR_IG_CUSTOM: u64 = 0xA1FF_000A;
pub(crate) const ANCHOR_IG_RTL: u64 = 0xA1FF_000B;

pub(crate) const ANCHOR_ITEM_COMPOSITION: u64 = 0xA201_0001;
pub(crate) const ANCHOR_ITEM_VS_FIELD: u64 = 0xA201_0002;
pub(crate) const ANCHOR_ITEM_VARIANT: u64 = 0xA201_0003;
pub(crate) const ANCHOR_ITEM_SIZE: u64 = 0xA201_0004;
pub(crate) const ANCHOR_ITEM_ICON: u64 = 0xA201_0005;
pub(crate) const ANCHOR_ITEM_AVATAR: u64 = 0xA201_0006;
pub(crate) const ANCHOR_ITEM_IMAGE: u64 = 0xA201_0007;
pub(crate) const ANCHOR_ITEM_GROUP: u64 = 0xA201_0008;
pub(crate) const ANCHOR_ITEM_HEADER: u64 = 0xA201_0009;
pub(crate) const ANCHOR_ITEM_LINK: u64 = 0xA201_000A;
pub(crate) const ANCHOR_ITEM_DROPDOWN: u64 = 0xA201_000B;
pub(crate) const ANCHOR_ITEM_RTL: u64 = 0xA201_000C;

pub(crate) const ANCHOR_POP_COMPOSITION: u64 = 0xA202_0001;
pub(crate) const ANCHOR_POP_BASIC: u64 = 0xA202_0002;
pub(crate) const ANCHOR_POP_ALIGN: u64 = 0xA202_0003;
pub(crate) const ANCHOR_POP_FORM: u64 = 0xA202_0004;
pub(crate) const ANCHOR_POP_RTL: u64 = 0xA202_0005;

pub(crate) const ANCHOR_NAVM_COMPOSITION: u64 = 0xA203_0001;
pub(crate) const ANCHOR_NAVM_LINK: u64 = 0xA203_0002;
pub(crate) const ANCHOR_NAVM_RTL: u64 = 0xA203_0003;

pub(crate) const ANCHOR_Q_COMPOSITION: u64 = 0xA204_0001;
pub(crate) const ANCHOR_Q_MULTIPLE: u64 = 0xA204_0002;
pub(crate) const ANCHOR_Q_FREEFORM: u64 = 0xA204_0003;
pub(crate) const ANCHOR_Q_SKIP: u64 = 0xA204_0004;
pub(crate) const ANCHOR_Q_SHORTCUTS: u64 = 0xA204_0005;
pub(crate) const ANCHOR_Q_VALIDATION: u64 = 0xA204_0006;
pub(crate) const ANCHOR_Q_CONTROLLED: u64 = 0xA204_0007;
pub(crate) const ANCHOR_Q_RESUME: u64 = 0xA204_0008;
pub(crate) const ANCHOR_Q_CONDITIONAL: u64 = 0xA204_0009;
pub(crate) const ANCHOR_Q_NAV_STATE: u64 = 0xA204_000A;
pub(crate) const ANCHOR_Q_CUSTOM_PROGRESS: u64 = 0xA204_000B;
pub(crate) const ANCHOR_Q_ANIMATED: u64 = 0xA204_000C;
pub(crate) const ANCHOR_Q_CARD: u64 = 0xA204_000D;
pub(crate) const ANCHOR_Q_DIALOG: u64 = 0xA204_000E;
pub(crate) const ANCHOR_Q_ACCESSIBILITY: u64 = 0xA204_000F;

pub(crate) const ANCHOR_FIELD_COMPOSITION: u64 = 0xA205_0001;
pub(crate) const ANCHOR_FIELD_INPUT: u64 = 0xA205_0002;
pub(crate) const ANCHOR_FIELD_TEXTAREA: u64 = 0xA205_0003;
pub(crate) const ANCHOR_FIELD_SELECT: u64 = 0xA205_0004;
pub(crate) const ANCHOR_FIELD_SLIDER: u64 = 0xA205_0005;
pub(crate) const ANCHOR_FIELD_FIELDSET: u64 = 0xA205_0006;
pub(crate) const ANCHOR_FIELD_CHECKBOX: u64 = 0xA205_0007;
pub(crate) const ANCHOR_FIELD_RADIO: u64 = 0xA205_0008;
pub(crate) const ANCHOR_FIELD_SWITCH: u64 = 0xA205_0009;
pub(crate) const ANCHOR_FIELD_CHOICE_CARD: u64 = 0xA205_000A;
pub(crate) const ANCHOR_FIELD_GROUP: u64 = 0xA205_000B;
pub(crate) const ANCHOR_FIELD_RTL: u64 = 0xA205_000C;
pub(crate) const ANCHOR_FIELD_RESPONSIVE: u64 = 0xA205_000D;
pub(crate) const ANCHOR_FIELD_VALIDATION: u64 = 0xA205_000E;

pub(crate) const ANCHOR_TABS_COMPOSITION: u64 = 0xA206_0001;
pub(crate) const ANCHOR_TABS_LINE: u64 = 0xA206_0002;
pub(crate) const ANCHOR_TABS_VERTICAL: u64 = 0xA206_0003;
pub(crate) const ANCHOR_TABS_DISABLED: u64 = 0xA206_0004;
pub(crate) const ANCHOR_TABS_ICONS: u64 = 0xA206_0005;
pub(crate) const ANCHOR_TABS_RTL: u64 = 0xA206_0006;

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
pub(crate) const ANCHOR_THEMES_CONVENTION: u64 = 0xA400_0003;
pub(crate) const ANCHOR_THEMES_TOKENS: u64 = 0xA400_0004;
pub(crate) const ANCHOR_THEMES_RADIUS: u64 = 0xA400_0005;
pub(crate) const ANCHOR_THEMES_BASE_COLORS: u64 = 0xA400_0006;
pub(crate) const ANCHOR_THEMES_NEW_TOKENS: u64 = 0xA400_0007;
pub(crate) const ANCHOR_THEMES_SCAFFOLD: u64 = 0xA400_0008;

pub(crate) const ANCHOR_DOCS_OVERVIEW: u64 = 0xA500_0001;
pub(crate) const ANCHOR_DOCS_STARTER: u64 = 0xA500_0004;
pub(crate) const ANCHOR_DOCS_ENGINE: u64 = 0xA500_0002;
pub(crate) const ANCHOR_DOCS_AGENT_SKILL: u64 = 0xA500_0003;
pub(crate) const ANCHOR_DOCS_CLI: u64 = 0xA500_0005;

pub(crate) const ANCHOR_MOTION_OVERVIEW: u64 = 0xA600_0001;
pub(crate) const ANCHOR_MOTION_EASING: u64 = 0xA600_0002;
pub(crate) const ANCHOR_MOTION_TWEENS: u64 = 0xA600_0003;
pub(crate) const ANCHOR_MOTION_SPRINGS: u64 = 0xA600_0004;
pub(crate) const ANCHOR_MOTION_ENTRANCE: u64 = 0xA600_0005;
pub(crate) const ANCHOR_MOTION_PRESENCE: u64 = 0xA600_0006;
pub(crate) const ANCHOR_MOTION_SWITCHER: u64 = 0xA600_0007;
pub(crate) const ANCHOR_MOTION_LOOPS: u64 = 0xA600_0008;
pub(crate) const ANCHOR_MOTION_GUIDE: u64 = 0xA600_0009;
pub(crate) const ANCHOR_MOTION_MICRO: u64 = 0xA600_000A;
pub(crate) const ANCHOR_MOTION_LAYOUT: u64 = 0xA600_000B;
/// Motion page: scroll reveal section.
pub(crate) const ANCHOR_MOTION_REVEAL: u64 = 0xA600_000C;
/// Motion page: motion components section.
pub(crate) const ANCHOR_MOTION_COMPONENTS: u64 = 0xA600_000D;
/// Motion page: keyframes section.
pub(crate) const ANCHOR_MOTION_KEYFRAMES: u64 = 0xA600_000E;

pub(crate) const ANCHOR_ATTACH_COMPOSITION: u64 = 0xA610_0001;
pub(crate) const ANCHOR_ATTACH_IMAGE: u64 = 0xA610_0002;
pub(crate) const ANCHOR_ATTACH_STATES: u64 = 0xA610_0003;
pub(crate) const ANCHOR_ATTACH_SIZES: u64 = 0xA610_0004;
pub(crate) const ANCHOR_ATTACH_GROUP: u64 = 0xA610_0005;
pub(crate) const ANCHOR_ATTACH_TRIGGER: u64 = 0xA610_0006;

pub(crate) const ANCHOR_IMAGE_SOURCES: u64 = 0xA620_0001;
pub(crate) const ANCHOR_IMAGE_CACHE: u64 = 0xA620_0002;
pub(crate) const ANCHOR_IMAGE_LOADING: u64 = 0xA620_0003;
pub(crate) const ANCHOR_IMAGE_ERRORS: u64 = 0xA620_0004;
pub(crate) const ANCHOR_IMAGE_FIT: u64 = 0xA620_0005;
pub(crate) const ANCHOR_IMAGE_OVERLAYS: u64 = 0xA620_0006;
pub(crate) const ANCHOR_IMAGE_LIGHTBOX: u64 = 0xA620_0007;

pub(crate) const ANCHOR_CL_LATEST: u64 = 0xA630_0001;
pub(crate) const ANCHOR_CL_CRATES: u64 = 0xA630_0002;
pub(crate) const ANCHOR_CL_HISTORY: u64 = 0xA630_0003;
pub(crate) const ANCHOR_CL_REL_BASE: u64 = 0xA630_0010;

pub(crate) const ANCHOR_SKILLS_INSTALL: u64 = 0xA640_0001;
pub(crate) const ANCHOR_SKILLS_PREVIEW: u64 = 0xA640_0002;
pub(crate) const ANCHOR_SKILLS_PROMPTS: u64 = 0xA640_0003;

pub(crate) const ANCHOR_BLK_PREVIEW: u64 = 0xA650_0001;
pub(crate) const ANCHOR_BLK_INSTALL: u64 = 0xA650_0002;
pub(crate) const ANCHOR_BLK_OVERVIEW: u64 = 0xA650_0003;
pub(crate) const ANCHOR_BLK_FAQ: u64 = 0xA650_0004;
pub(crate) const ANCHOR_BLK_RELATED: u64 = 0xA650_0005;

pub(crate) const ACT_PALETTE_ITEM_BASE: ActionId = 1000;
