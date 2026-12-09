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
