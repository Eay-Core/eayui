//! Native Rust `eayui` documentation & interactive component showcase app.
//!
//! Renders a shadcn/ui-inspired Landing Page (`/`) with live bento component
//! previews, plus a centered symmetrical 3-column documentation portal
//! (`/docs`, `/docs/components`, `/docs/components/<slug>`, `/themes`) using
//! real `eayui-components` builders on native desktop and WebAssembly.

#![deny(missing_docs)]

pub mod catalog;
pub mod previews;

mod blocks;
mod charts;
mod chrome;
mod detail;
mod examples;
mod home;
mod pages;
mod typeset_page;

use catalog::{COMPONENTS, ComponentId, find_by_id, find_by_slug};
use eayui_components::{
    AlertDialog, Avatar, AvatarDetailPopup, AvatarFallback, AvatarImage, AvatarShape, AvatarSize,
    Button, ButtonVariant, CheckboxState, CommandPalette, ControlSize, ControlState, DialogSize,
    DialogTone, DrawerSide, IconKind, Kbd, Modal, ModalDialog, Sheet, SheetSide, SortDirection,
    SplitDrawer, TabVariant, TooltipPlacement, TypesetConfig, TypesetPreset, filter_commands,
    slider_value_from_ratio, step_slide_index, wrap_slide_index,
};
use eayui_core::{
    ActionId, ColorRole, EayApp, EayTheme, FontFamily, NodeId, Result, ScrollId, UiArena, div,
    run_app, text,
};
use previews::{
    ACT_PREVIEW_ACCORDION_BASE, ACT_PREVIEW_ANIMATE_PRESET_BASE, ACT_PREVIEW_ANIMATE_REPLAY,
    ACT_PREVIEW_AVATAR_BADGE_CYCLE, ACT_PREVIEW_AVATAR_CLOSE_POPUP,
    ACT_PREVIEW_AVATAR_DISABLED_TOGGLE, ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE,
    ACT_PREVIEW_AVATAR_DROPDOWN_TOGGLE, ACT_PREVIEW_AVATAR_IMAGE_TOGGLE,
    ACT_PREVIEW_AVATAR_OPEN_BASE, ACT_PREVIEW_AVATAR_POPUP_TOGGLE, ACT_PREVIEW_AVATAR_RING_TOGGLE,
    ACT_PREVIEW_AVATAR_SHAPE_TOGGLE, ACT_PREVIEW_AVATAR_SIZE_BASE, ACT_PREVIEW_AVATAR_TINT_CYCLE,
    ACT_PREVIEW_CAL_DAY_BASE, ACT_PREVIEW_CAL_NEXT, ACT_PREVIEW_CAL_PREV,
    ACT_PREVIEW_CAROUSEL_API_DOT_BASE, ACT_PREVIEW_CAROUSEL_API_NEXT,
    ACT_PREVIEW_CAROUSEL_API_PREV, ACT_PREVIEW_CAROUSEL_AUTO_NEXT, ACT_PREVIEW_CAROUSEL_AUTO_PREV,
    ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE, ACT_PREVIEW_CAROUSEL_DOT_BASE,
    ACT_PREVIEW_CAROUSEL_LOOP_TOGGLE, ACT_PREVIEW_CAROUSEL_NEXT, ACT_PREVIEW_CAROUSEL_PREV,
    ACT_PREVIEW_CAROUSEL_RTL_NEXT, ACT_PREVIEW_CAROUSEL_RTL_PREV, ACT_PREVIEW_CAROUSEL_SCRUB,
    ACT_PREVIEW_CAROUSEL_SIZE_NEXT, ACT_PREVIEW_CAROUSEL_SIZE_PREV,
    ACT_PREVIEW_CAROUSEL_SPACE_NEXT, ACT_PREVIEW_CAROUSEL_SPACE_PREV,
    ACT_PREVIEW_CAROUSEL_VERT_NEXT, ACT_PREVIEW_CAROUSEL_VERT_PREV, ACT_PREVIEW_CHART_HORIZ_BASE,
    ACT_PREVIEW_CHART_PATTERN_BASE, ACT_PREVIEW_CHART_PIE_BASE, ACT_PREVIEW_CHART_SELECT_BASE,
    ACT_PREVIEW_CHART_SERIES_BASE, ACT_PREVIEW_CHART_TOGGLE, ACT_PREVIEW_CHECKBOX,
    ACT_PREVIEW_CHIP_TOGGLE_BASE, ACT_PREVIEW_CODE_COPY, ACT_PREVIEW_COLLAPSIBLE_TOGGLE,
    ACT_PREVIEW_COLOR_BASE, ACT_PREVIEW_COMBO_OPT_BASE, ACT_PREVIEW_COMBO_TOGGLE,
    ACT_PREVIEW_CONTEXT_TOGGLE, ACT_PREVIEW_DATE_TOGGLE, ACT_PREVIEW_DROPDOWN_TOGGLE,
    ACT_PREVIEW_HOVERCARD_TOGGLE, ACT_PREVIEW_INPUT, ACT_PREVIEW_ITABS_CLOSE_BASE,
    ACT_PREVIEW_ITABS_RESET, ACT_PREVIEW_ITABS_SELECT_BASE, ACT_PREVIEW_ITABS_VARIANT_BASE,
    ACT_PREVIEW_MDIALOG_OPEN, ACT_PREVIEW_MDIALOG_SCRIM_TOGGLE, ACT_PREVIEW_MDIALOG_SIZE_BASE,
    ACT_PREVIEW_MDIALOG_TONE_BASE, ACT_PREVIEW_MENUBAR_BASE, ACT_PREVIEW_METER_SEGMENTS,
    ACT_PREVIEW_METER_STEP, ACT_PREVIEW_MULTISELECT_OPT_BASE, ACT_PREVIEW_NAVMENU_BASE,
    ACT_PREVIEW_OPEN_ALERT_DIALOG, ACT_PREVIEW_OPEN_DRAWER, ACT_PREVIEW_OPEN_MODAL,
    ACT_PREVIEW_OPEN_PALETTE, ACT_PREVIEW_OPEN_SHEET, ACT_PREVIEW_PAGE_BASE, ACT_PREVIEW_PAGE_NEXT,
    ACT_PREVIEW_PAGE_PREV, ACT_PREVIEW_POPOVER_TOGGLE, ACT_PREVIEW_PRIMARY, ACT_PREVIEW_RADIO_BASE,
    ACT_PREVIEW_RATING_BASE, ACT_PREVIEW_RESIZABLE_STEP, ACT_PREVIEW_SELECT_DISMISS,
    ACT_PREVIEW_SELECT_OPT_BASE, ACT_PREVIEW_SELECT_TOGGLE, ACT_PREVIEW_SHEET_SIDE_BASE,
    ACT_PREVIEW_SIDEBAR_COLLAPSE, ACT_PREVIEW_SIDEBAR_EXPAND_CHILD, ACT_PREVIEW_SIDEBAR_SUB_BASE,
    ACT_PREVIEW_SLIDER_OPACITY, ACT_PREVIEW_SLIDER_STEP, ACT_PREVIEW_SONNER_DISMISS_BASE,
    ACT_PREVIEW_SONNER_RESET, ACT_PREVIEW_STEPPER_DEC, ACT_PREVIEW_STEPPER_INC,
    ACT_PREVIEW_STEPS_BASE, ACT_PREVIEW_STEPS_ORIENT, ACT_PREVIEW_SWITCH,
    ACT_PREVIEW_TABLE_COMPACT, ACT_PREVIEW_TABLE_FILTER_BASE, ACT_PREVIEW_TABLE_PAGE_NEXT,
    ACT_PREVIEW_TABLE_PAGE_PREV, ACT_PREVIEW_TABLE_ROW_BASE, ACT_PREVIEW_TABLE_SORT_BASE,
    ACT_PREVIEW_TABLE_TOGGLE_ALL, ACT_PREVIEW_TABS_BASE, ACT_PREVIEW_TEXTAREA,
    ACT_PREVIEW_TOAST_TOGGLE, ACT_PREVIEW_TOOLTIP_ARROW_TOGGLE, ACT_PREVIEW_TOOLTIP_PIN_TOGGLE,
    ACT_PREVIEW_TOOLTIP_SIDE_BASE, ACT_PREVIEW_TOOLTIP_TOGGLE, ACT_PREVIEW_TREE_SELECT_BASE,
    ACT_PREVIEW_TREE_TOGGLE_BASE, ACT_PREVIEW_TREEMAP_BASE, ACT_PREVIEW_TYPESET_OPEN_BUILDER,
    ACT_PREVIEW_TYPESET_PRESET_BASE, AVATAR_PROFILES, PreviewState, avatar_badge_label,
    avatar_custom_badge, avatar_custom_tint, avatar_tint_label,
};
use std::cell::Cell;
use winit::keyboard::{ModifiersState, NamedKey};

const SCROLL_SIDEBAR: ScrollId = 1;
const SCROLL_MAIN: ScrollId = 2;
const SCROLL_HOME: ScrollId = 3;

const ACT_NAV_HOME: ActionId = 9;
const ACT_NAV_DOCS: ActionId = 10;
const ACT_NAV_COMPONENTS: ActionId = 11;
const ACT_NAV_THEMES: ActionId = 12;
const ACT_NAV_BLOCKS: ActionId = 22;
const ACT_NAV_CHARTS: ActionId = 23;
const ACT_OPEN_PALETTE: ActionId = 13;
const ACT_CLOSE_PALETTE: ActionId = 14;
const ACT_CYCLE_THEME: ActionId = 15;
const ACT_CLOSE_DRAWER: ActionId = 16;
const ACT_CLOSE_MODAL: ActionId = 17;
const ACT_DETAIL_TAB_PREVIEW: ActionId = 18;
const ACT_DETAIL_TAB_CODE: ActionId = 19;
const ACT_COPY_CODE: ActionId = 20;
const ACT_CLOSE_ALERT_DIALOG: ActionId = 21;
const ACT_CLOSE_SHEET: ActionId = 24;
const ACT_CLOSE_MODAL_DIALOG: ActionId = 25;
const ACT_NAV_TYPESET: ActionId = 26;
const ACT_SIDEBAR_SECTION_BASE: ActionId = 40;

const ACT_SELECT_COMPONENT_BASE: ActionId = 100;

const ACT_MATRIX_SIZE_SM: ActionId = 300;
const ACT_MATRIX_SIZE_MD: ActionId = 301;
const ACT_MATRIX_SIZE_LG: ActionId = 302;
const ACT_MATRIX_STATE_DEFAULT: ActionId = 303;
const ACT_MATRIX_STATE_FOCUSED: ActionId = 304;
const ACT_MATRIX_STATE_DISABLED: ActionId = 305;
const ACT_MATRIX_STATE_INVALID: ActionId = 306;

const ACT_THEME_MODE_DARK: ActionId = 640;
const ACT_THEME_MODE_LIGHT: ActionId = 641;
const ACT_THEME_ACCENT_BASE: ActionId = 642;
const ACT_THEME_RADIUS_BASE: ActionId = 648;
const ACT_COPY_THEME_CODE: ActionId = 655;

const ACT_TYPESET_TAB_DOCS: ActionId = 740;
const ACT_TYPESET_TAB_BUILDER: ActionId = 741;
const ACT_TYPESET_PRESET_BASE: ActionId = 742;
const ACT_TYPESET_CONTEXT_BASE: ActionId = 748;
const ACT_TYPESET_MEASURE_BASE: ActionId = 752;
const ACT_TYPESET_FONT_TOGGLE: ActionId = 756;
const ACT_TYPESET_SLIDER_SIZE: ActionId = 757;
const ACT_TYPESET_SLIDER_LEADING: ActionId = 758;
const ACT_TYPESET_SLIDER_FLOW: ActionId = 759;
const ACT_TYPESET_STREAM_NEXT: ActionId = 760;
const ACT_TYPESET_STREAM_RESET: ActionId = 761;
const ACT_TYPESET_COPY_CODE: ActionId = 762;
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

const ACT_PALETTE_ITEM_BASE: ActionId = 1000;

/// Active route inside `eayui-docs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `/` shadcn/ui-inspired Landing Page with live bento component previews.
    Home,
    /// `/docs` Getting Started overview.
    Docs,
    /// `/docs/components` 3-column shadcn/ui-style component directory.
    ComponentsIndex,
    /// `/docs/components/<slug>` dedicated interactive component page.
    ComponentDetail(ComponentId),
    /// `/blocks` composable UI blocks gallery.
    Blocks,
    /// `/charts` GPU data visualization gallery.
    Charts,
    /// `/typeset` pure Rust typographic rhythm documentation & interactive builder.
    Typeset,
    /// `/themes` monochrome preset & design token reference.
    Themes,
}

/// Active tab inside a component detail page (`Preview` or `Code`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum DetailTab {
    #[default]
    Preview,
    Code,
}

/// Which text input inside previews currently owns keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusedField {
    TextInput,
    TextArea,
}

/// Theme preset options cycled by the top-right theme switcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    /// Default monochrome dark preset.
    Dark,
    /// Monochrome light preset.
    Light,
    /// Cobalt accent dark preset.
    Cobalt,
}

impl ThemePreset {
    fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Cobalt,
            Self::Cobalt => Self::Dark,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Cobalt => "Cobalt",
        }
    }

    fn build_theme(self) -> EayTheme {
        match self {
            Self::Dark => EayTheme::dark(),
            Self::Light => EayTheme::light(),
            Self::Cobalt => EayTheme::dark()
                .to_builder()
                .accent_hex("#3E63DD")
                .color_hex(ColorRole::FocusRing, "#3E63DD")
                .build()
                .unwrap_or_else(|_| EayTheme::dark()),
        }
    }
}

/// Root `EayApp` state for `eayui-docs`.
pub struct DocsApp {
    route: Route,
    detail_tab: DetailTab,
    code_copied: bool,
    preset: ThemePreset,
    accent_idx: usize,
    radius_idx: usize,
    theme_copied: bool,
    prev_theme: EayTheme,
    theme: EayTheme,
    theme_transition: f32,
    palette_open: bool,
    palette_query: String,
    palette_selected: usize,
    focused_field: Option<FocusedField>,
    sidebar_sections_open: [bool; 5],
    typeset_builder_mode: bool,
    typeset_preset: Option<TypesetPreset>,
    typeset_config: TypesetConfig,
    typeset_context: usize,
    typeset_stream_count: usize,
    typeset_code_copied: bool,
    pending_toc_anchor: Cell<Option<(ScrollId, u64)>>,
    preview: PreviewState,
}

impl Default for DocsApp {
    fn default() -> Self {
        Self::new(Route::Home)
    }
}

impl DocsApp {
    /// Creates a new [`DocsApp`] starting at `initial_route`.
    #[must_use]
    pub fn new(initial_route: Route) -> Self {
        let preset = ThemePreset::Dark;
        let built = preset.build_theme();
        Self {
            route: initial_route,
            detail_tab: DetailTab::Preview,
            code_copied: false,
            preset,
            accent_idx: 0,
            radius_idx: 2,
            theme_copied: false,
            prev_theme: built,
            theme: built,
            theme_transition: 1.0,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            focused_field: None,
            sidebar_sections_open: [true; 5],
            typeset_builder_mode: false,
            typeset_preset: Some(TypesetPreset::Docs),
            typeset_config: TypesetConfig::docs(),
            typeset_context: 0,
            typeset_stream_count: 2,
            typeset_code_copied: false,
            pending_toc_anchor: Cell::new(None),
            preview: PreviewState::default(),
        }
    }

    pub(crate) fn current_main_scroll_id(&self) -> ScrollId {
        match self.route {
            Route::Docs => SCROLL_MAIN,
            Route::ComponentsIndex => SCROLL_MAIN + 100,
            Route::Themes => SCROLL_MAIN + 101,
            Route::Typeset => SCROLL_MAIN + 102,
            Route::ComponentDetail(id) => SCROLL_MAIN + 200 + id as ScrollId,
            _ => SCROLL_MAIN,
        }
    }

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

    /// Rebuilds the active `EayTheme` from the selected base mode, accent preset, and radius scale.
    fn rebuild_theme(&mut self) {
        self.prev_theme = self.theme;
        let base = if self.preset == ThemePreset::Light {
            EayTheme::light()
        } else {
            EayTheme::dark()
        };
        let accent_hex = match self.accent_idx {
            1 => Some(("#3B82F6", "#FFFFFF")),
            2 => Some(("#8B5CF6", "#FFFFFF")),
            3 => Some(("#10B981", "#09090B")),
            4 => Some(("#F43F5E", "#FFFFFF")),
            5 => Some(("#F59E0B", "#09090B")),
            _ => None,
        };
        let mut next = if let Some((acc, on_acc)) = accent_hex {
            base.to_builder()
                .accent_hex(acc)
                .color_hex(ColorRole::OnAccent, on_acc)
                .color_hex(ColorRole::FocusRing, acc)
                .build()
                .unwrap_or(base)
        } else {
            base
        };
        let (r_sm, r_md, r_lg) = match self.radius_idx {
            0 => (0.0, 0.0, 0.0),
            1 => (2.0, 4.0, 6.0),
            3 => (6.0, 10.0, 14.0),
            4 => (10.0, 14.0, 20.0),
            _ => (4.0, 6.0, 10.0),
        };
        next.radius.sm = r_sm;
        next.radius.md = r_md;
        next.radius.lg = r_lg;
        self.theme = next;
        self.theme_transition = 0.0;
        self.theme_copied = false;
    }

    /// Generates copy-ready Rust code reproducing the active customized [`EayTheme`].
    pub(crate) fn theme_code_snippet(&self) -> String {
        let base_fn = if self.preset == ThemePreset::Light {
            "EayTheme::light()"
        } else {
            "EayTheme::dark()"
        };
        let accent_line = match self.accent_idx {
            1 => {
                "\n    .accent_hex(\"#3B82F6\")\n    .color_hex(ColorRole::FocusRing, \"#3B82F6\")"
            }
            2 => {
                "\n    .accent_hex(\"#8B5CF6\")\n    .color_hex(ColorRole::FocusRing, \"#8B5CF6\")"
            }
            3 => {
                "\n    .accent_hex(\"#10B981\")\n    .color_hex(ColorRole::FocusRing, \"#10B981\")"
            }
            4 => {
                "\n    .accent_hex(\"#F43F5E\")\n    .color_hex(ColorRole::FocusRing, \"#F43F5E\")"
            }
            5 => {
                "\n    .accent_hex(\"#F59E0B\")\n    .color_hex(ColorRole::FocusRing, \"#F59E0B\")"
            }
            _ => "",
        };
        format!(
            "let mut theme = {base_fn}\n    .to_builder(){accent_line}\n    .build()?;\ntheme.radius.sm = {:.1};\ntheme.radius.md = {:.1};\ntheme.radius.lg = {:.1};",
            self.theme.radius.sm, self.theme.radius.md, self.theme.radius.lg
        )
    }

    /// Parses a hash fragment like `#/docs/components/button` into a [`Route`].
    #[must_use]
    pub fn parse_hash(hash: &str) -> Route {
        let trimmed = hash.trim_start_matches('#').trim_matches('/');
        if trimmed.is_empty() {
            return Route::Home;
        }
        if trimmed == "docs" {
            return Route::Docs;
        }
        if trimmed == "docs/components" {
            return Route::ComponentsIndex;
        }
        if trimmed == "blocks" {
            return Route::Blocks;
        }
        if trimmed == "charts" {
            return Route::Charts;
        }
        if trimmed == "typeset" || trimmed == "docs/typeset" {
            return Route::Typeset;
        }
        if trimmed == "themes" {
            return Route::Themes;
        }
        if let Some(slug) = trimmed.strip_prefix("docs/components/")
            && let Some(doc) = find_by_slug(slug)
        {
            return Route::ComponentDetail(doc.id);
        }
        Route::Home
    }

    /// Formats the current route as a URL hash fragment.
    #[must_use]
    pub fn route_hash(&self) -> String {
        match self.route {
            Route::Home => "#/".to_string(),
            Route::Docs => "#/docs".to_string(),
            Route::ComponentsIndex => "#/docs/components".to_string(),
            Route::ComponentDetail(id) => format!("#/docs/components/{}", find_by_id(id).slug),
            Route::Blocks => "#/blocks".to_string(),
            Route::Charts => "#/charts".to_string(),
            Route::Typeset => "#/typeset".to_string(),
            Route::Themes => "#/themes".to_string(),
        }
    }

    fn sync_browser_hash(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(win) = web_sys::window() {
            let _ = win.location().set_hash(&self.route_hash());
        }
    }

    fn navigate_to(&mut self, route: Route) {
        self.route = route;
        self.detail_tab = DetailTab::Preview;
        self.code_copied = false;
        self.focused_field = None;
        self.preview.select_open = false;
        self.preview.avatar_popup_open = false;
        self.preview.avatar_dropdown_open = false;
        self.sync_browser_hash();
    }
}

impl EayApp for DocsApp {
    fn title(&self) -> &str {
        "eayui — Rust Component Documentation"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        let comp_count = COMPONENTS.len() as u64;
        match action_id {
            ACT_NAV_HOME => self.navigate_to(Route::Home),
            ACT_NAV_DOCS => self.navigate_to(Route::Docs),
            ACT_NAV_COMPONENTS => self.navigate_to(Route::ComponentsIndex),
            ACT_NAV_BLOCKS => self.navigate_to(Route::Blocks),
            ACT_NAV_CHARTS => self.navigate_to(Route::Charts),
            ACT_NAV_THEMES => self.navigate_to(Route::Themes),
            ACT_DETAIL_TAB_PREVIEW => {
                self.detail_tab = DetailTab::Preview;
                self.code_copied = false;
            }
            ACT_DETAIL_TAB_CODE => {
                self.detail_tab = DetailTab::Code;
                self.code_copied = false;
            }
            ACT_COPY_CODE => {
                self.code_copied = true;
                if let Route::ComponentDetail(id) = self.route {
                    let doc = find_by_id(id);
                    let snippet = format!("{}\n\n{}", doc.import_path, doc.code_example);
                    copy_to_clipboard(&snippet);
                }
            }
            ACT_CYCLE_THEME => {
                self.prev_theme = self.theme;
                self.preset = self.preset.next();
                self.theme = self.preset.build_theme();
                self.theme_transition = 0.0;
            }
            ACT_OPEN_PALETTE | ACT_PREVIEW_OPEN_PALETTE => {
                self.palette_open = true;
                self.palette_query.clear();
                self.palette_selected = 0;
            }
            ACT_CLOSE_PALETTE => {
                self.palette_open = false;
            }
            ACT_PREVIEW_OPEN_DRAWER => {
                self.preview.drawer_open = true;
            }
            ACT_CLOSE_DRAWER => {
                self.preview.drawer_open = false;
            }
            ACT_PREVIEW_OPEN_MODAL => {
                self.preview.modal_open = true;
            }
            ACT_CLOSE_MODAL => {
                self.preview.modal_open = false;
            }
            ACT_PREVIEW_OPEN_ALERT_DIALOG => {
                self.preview.alert_dialog_open = true;
            }
            ACT_CLOSE_ALERT_DIALOG => {
                self.preview.alert_dialog_open = false;
            }
            ACT_PREVIEW_OPEN_SHEET => {
                self.preview.sheet_open = true;
            }
            ACT_CLOSE_SHEET => {
                self.preview.sheet_open = false;
            }
            ACT_PREVIEW_MDIALOG_OPEN => {
                self.preview.mdialog_open = true;
            }
            ACT_CLOSE_MODAL_DIALOG => {
                self.preview.mdialog_open = false;
            }
            ACT_PREVIEW_MDIALOG_SCRIM_TOGGLE => {
                self.preview.mdialog_dismiss_scrim = !self.preview.mdialog_dismiss_scrim;
            }
            ACT_PREVIEW_ITABS_RESET => {
                self.preview.itabs_open = [true, true, true];
                self.preview.itabs_active = 0;
            }
            ACT_PREVIEW_CODE_COPY => {
                self.preview.code_block_copied = !self.preview.code_block_copied;
            }
            ACT_PREVIEW_STEPS_ORIENT => {
                self.preview.steps_vertical = !self.preview.steps_vertical;
            }
            ACT_PREVIEW_METER_STEP => {
                self.preview.meter_value = if self.preview.meter_value >= 96.0 {
                    24.0
                } else {
                    (self.preview.meter_value + 18.0).min(100.0)
                };
            }
            ACT_PREVIEW_METER_SEGMENTS => {
                self.preview.meter_segmented = !self.preview.meter_segmented;
            }
            ACT_PREVIEW_SONNER_RESET => {
                self.preview.sonner_dismissed = [false, false];
            }
            ACT_PREVIEW_CAL_PREV => {
                self.preview.calendar_month = if self.preview.calendar_month <= 1 {
                    12
                } else {
                    self.preview.calendar_month - 1
                };
            }
            ACT_PREVIEW_CAL_NEXT => {
                self.preview.calendar_month = if self.preview.calendar_month >= 12 {
                    1
                } else {
                    self.preview.calendar_month + 1
                };
            }
            ACT_PREVIEW_DATE_TOGGLE => {
                self.preview.date_picker_open = !self.preview.date_picker_open;
            }
            ACT_PREVIEW_COMBO_TOGGLE => {
                self.preview.combobox_open = !self.preview.combobox_open;
            }
            ACT_PREVIEW_DROPDOWN_TOGGLE => {
                self.preview.dropdown_open = !self.preview.dropdown_open;
            }
            ACT_PREVIEW_CONTEXT_TOGGLE => {
                self.preview.context_open = !self.preview.context_open;
            }
            ACT_PREVIEW_POPOVER_TOGGLE => {
                self.preview.popover_open = !self.preview.popover_open;
            }
            ACT_PREVIEW_HOVERCARD_TOGGLE => {
                self.preview.hover_card_open = !self.preview.hover_card_open;
            }
            ACT_PREVIEW_COLLAPSIBLE_TOGGLE => {
                self.preview.collapsible_open = !self.preview.collapsible_open;
            }
            ACT_PREVIEW_PAGE_PREV => {
                self.preview.current_page = self.preview.current_page.saturating_sub(1).max(1);
            }
            ACT_PREVIEW_PAGE_NEXT => {
                self.preview.current_page = (self.preview.current_page + 1).min(10);
            }
            ACT_PREVIEW_RESIZABLE_STEP => {
                self.preview.resizable_ratio = if self.preview.resizable_ratio > 0.65 {
                    0.3
                } else {
                    (self.preview.resizable_ratio + 0.15).min(0.75)
                };
            }
            ACT_PREVIEW_CAROUSEL_PREV => {
                self.preview.carousel_slide =
                    step_slide_index(self.preview.carousel_slide, -1, 5, self.preview.carousel_loop);
            }
            ACT_PREVIEW_CAROUSEL_NEXT => {
                self.preview.carousel_slide =
                    step_slide_index(self.preview.carousel_slide, 1, 5, self.preview.carousel_loop);
            }
            ACT_PREVIEW_CAROUSEL_LOOP_TOGGLE => {
                self.preview.carousel_loop = !self.preview.carousel_loop;
            }
            id if (ACT_PREVIEW_CAROUSEL_DOT_BASE..ACT_PREVIEW_CAROUSEL_DOT_BASE + 5).contains(&id) =>
            {
                self.preview.carousel_slide = (id - ACT_PREVIEW_CAROUSEL_DOT_BASE) as usize;
            }
            ACT_PREVIEW_CAROUSEL_SIZE_PREV => {
                self.preview.carousel_size_slide =
                    step_slide_index(self.preview.carousel_size_slide, -1, 3, false);
            }
            ACT_PREVIEW_CAROUSEL_SIZE_NEXT => {
                self.preview.carousel_size_slide =
                    step_slide_index(self.preview.carousel_size_slide, 1, 3, false);
            }
            ACT_PREVIEW_CAROUSEL_SPACE_PREV => {
                self.preview.carousel_space_slide =
                    step_slide_index(self.preview.carousel_space_slide, -1, 4, true);
            }
            ACT_PREVIEW_CAROUSEL_SPACE_NEXT => {
                self.preview.carousel_space_slide =
                    step_slide_index(self.preview.carousel_space_slide, 1, 4, true);
            }
            ACT_PREVIEW_CAROUSEL_VERT_PREV => {
                self.preview.carousel_vert_slide =
                    step_slide_index(self.preview.carousel_vert_slide, -1, 4, false);
            }
            ACT_PREVIEW_CAROUSEL_VERT_NEXT => {
                self.preview.carousel_vert_slide =
                    step_slide_index(self.preview.carousel_vert_slide, 1, 4, false);
            }
            ACT_PREVIEW_CAROUSEL_API_PREV => {
                self.preview.carousel_api_slide =
                    step_slide_index(self.preview.carousel_api_slide, -1, 5, false);
            }
            ACT_PREVIEW_CAROUSEL_API_NEXT => {
                self.preview.carousel_api_slide =
                    step_slide_index(self.preview.carousel_api_slide, 1, 5, false);
            }
            id if (ACT_PREVIEW_CAROUSEL_API_DOT_BASE..ACT_PREVIEW_CAROUSEL_API_DOT_BASE + 5)
                .contains(&id) =>
            {
                self.preview.carousel_api_slide = (id - ACT_PREVIEW_CAROUSEL_API_DOT_BASE) as usize;
            }
            ACT_PREVIEW_CAROUSEL_AUTO_PREV => {
                self.preview.carousel_auto_slide =
                    wrap_slide_index(self.preview.carousel_auto_slide, -1, 5);
            }
            ACT_PREVIEW_CAROUSEL_AUTO_NEXT => {
                self.preview.carousel_auto_slide =
                    wrap_slide_index(self.preview.carousel_auto_slide, 1, 5);
            }
            ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE => {
                self.preview.carousel_auto_paused = !self.preview.carousel_auto_paused;
            }
            ACT_PREVIEW_CAROUSEL_RTL_PREV => {
                self.preview.carousel_rtl_slide =
                    step_slide_index(self.preview.carousel_rtl_slide, -1, 5, true);
            }
            ACT_PREVIEW_CAROUSEL_RTL_NEXT => {
                self.preview.carousel_rtl_slide =
                    step_slide_index(self.preview.carousel_rtl_slide, 1, 5, true);
            }
            id if (ACT_PREVIEW_AVATAR_OPEN_BASE..ACT_PREVIEW_AVATAR_OPEN_BASE + 4)
                .contains(&id) =>
            {
                if self.preview.avatar_popup_enabled && !self.preview.avatar_disabled {
                    self.preview.avatar_popup_user = (id - ACT_PREVIEW_AVATAR_OPEN_BASE) as usize;
                    self.preview.avatar_popup_open = true;
                }
            }
            ACT_PREVIEW_AVATAR_CLOSE_POPUP => {
                self.preview.avatar_popup_open = false;
            }
            ACT_PREVIEW_AVATAR_POPUP_TOGGLE => {
                self.preview.avatar_popup_enabled = !self.preview.avatar_popup_enabled;
                if !self.preview.avatar_popup_enabled {
                    self.preview.avatar_popup_open = false;
                }
            }
            ACT_PREVIEW_AVATAR_DISABLED_TOGGLE => {
                self.preview.avatar_disabled = !self.preview.avatar_disabled;
                if self.preview.avatar_disabled {
                    self.preview.avatar_popup_open = false;
                }
            }
            ACT_PREVIEW_AVATAR_IMAGE_TOGGLE => {
                self.preview.avatar_show_image = !self.preview.avatar_show_image;
            }
            ACT_PREVIEW_AVATAR_SHAPE_TOGGLE => {
                self.preview.avatar_shape = match self.preview.avatar_shape {
                    AvatarShape::Circle => AvatarShape::RoundedSquare,
                    AvatarShape::RoundedSquare => AvatarShape::Circle,
                };
            }
            id if (ACT_PREVIEW_AVATAR_SIZE_BASE..ACT_PREVIEW_AVATAR_SIZE_BASE + 3)
                .contains(&id) =>
            {
                self.preview.avatar_size = match id - ACT_PREVIEW_AVATAR_SIZE_BASE {
                    0 => AvatarSize::Sm,
                    2 => AvatarSize::Lg,
                    _ => AvatarSize::Default,
                };
            }
            ACT_PREVIEW_AVATAR_BADGE_CYCLE => {
                self.preview.avatar_badge_mode = (self.preview.avatar_badge_mode + 1) % 4;
            }
            ACT_PREVIEW_AVATAR_RING_TOGGLE => {
                self.preview.avatar_ring_enabled = !self.preview.avatar_ring_enabled;
            }
            ACT_PREVIEW_AVATAR_TINT_CYCLE => {
                self.preview.avatar_tint_idx = (self.preview.avatar_tint_idx + 1) % 5;
            }
            ACT_PREVIEW_AVATAR_DROPDOWN_TOGGLE => {
                self.preview.avatar_dropdown_open = !self.preview.avatar_dropdown_open;
            }
            id if (ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE
                ..ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE + 4)
                .contains(&id) =>
            {
                self.preview.avatar_dropdown_selected =
                    match id - ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE {
                        0 => "Profile",
                        1 => "Billing",
                        2 => "Settings",
                        _ => "Log out",
                    };
                self.preview.avatar_dropdown_open = false;
            }
            id if (ACT_PREVIEW_TOOLTIP_SIDE_BASE..ACT_PREVIEW_TOOLTIP_SIDE_BASE + 4)
                .contains(&id) =>
            {
                self.preview.tooltip_side = match id - ACT_PREVIEW_TOOLTIP_SIDE_BASE {
                    1 => TooltipPlacement::Right,
                    2 => TooltipPlacement::Bottom,
                    3 => TooltipPlacement::Left,
                    _ => TooltipPlacement::Top,
                };
            }
            ACT_PREVIEW_TOOLTIP_ARROW_TOGGLE => {
                self.preview.tooltip_arrow = !self.preview.tooltip_arrow;
            }
            ACT_PREVIEW_TOOLTIP_PIN_TOGGLE => {
                self.preview.tooltip_pinned = !self.preview.tooltip_pinned;
            }
            ACT_PREVIEW_CHART_TOGGLE => {
                self.preview.chart_kind_idx = (self.preview.chart_kind_idx + 1) % 8;
            }
            ACT_THEME_MODE_DARK => {
                self.preset = ThemePreset::Dark;
                self.rebuild_theme();
            }
            ACT_THEME_MODE_LIGHT => {
                self.preset = ThemePreset::Light;
                self.rebuild_theme();
            }
            ACT_COPY_THEME_CODE => {
                let snippet = self.theme_code_snippet();
                copy_to_clipboard(&snippet);
                self.theme_copied = true;
            }
            ACT_PREVIEW_ANIMATE_REPLAY => {
                self.preview.animate_replay_gen = self.preview.animate_replay_gen.wrapping_add(1);
            }
            ACT_PREVIEW_TABLE_TOGGLE_ALL => {
                let all_on = self.preview.table_selected.iter().all(|&s| s);
                self.preview.table_selected = [!all_on; 8];
            }
            ACT_PREVIEW_TABLE_PAGE_PREV => {
                self.preview.table_page = self.preview.table_page.saturating_sub(1).max(1);
            }
            ACT_PREVIEW_TABLE_PAGE_NEXT => {
                self.preview.table_page = (self.preview.table_page + 1).min(2);
            }
            ACT_PREVIEW_TABLE_COMPACT => {
                self.preview.table_compact = !self.preview.table_compact;
            }
            ACT_PREVIEW_SIDEBAR_COLLAPSE => {
                self.preview.sidebar_collapsed = !self.preview.sidebar_collapsed;
            }
            ACT_PREVIEW_SIDEBAR_EXPAND_CHILD => {
                self.preview.sidebar_playground_open = !self.preview.sidebar_playground_open;
            }
            ACT_PREVIEW_PRIMARY => {
                self.preview.button_clicks += 1;
            }
            ACT_PREVIEW_SWITCH => {
                self.preview.switch_on = !self.preview.switch_on;
            }
            ACT_PREVIEW_CHECKBOX => {
                self.preview.checkbox_state = match self.preview.checkbox_state {
                    CheckboxState::Unchecked => CheckboxState::Checked,
                    CheckboxState::Checked => CheckboxState::Indeterminate,
                    CheckboxState::Indeterminate => CheckboxState::Unchecked,
                };
            }
            ACT_PREVIEW_SLIDER_STEP => {
                self.preview.slider_value = if self.preview.slider_value >= 100.0 {
                    0.0
                } else {
                    (self.preview.slider_value + 15.0).min(100.0)
                };
            }
            ACT_PREVIEW_STEPPER_DEC => {
                self.preview.stepper_value = (self.preview.stepper_value - 1).max(0);
            }
            ACT_PREVIEW_STEPPER_INC => {
                self.preview.stepper_value = (self.preview.stepper_value + 1).min(10);
            }
            ACT_PREVIEW_INPUT => {
                let next_focus = self.focused_field != Some(FocusedField::TextInput);
                self.focused_field = next_focus.then_some(FocusedField::TextInput);
                self.preview.control_state.focused = next_focus;
            }
            ACT_PREVIEW_TEXTAREA => {
                let next_focus = self.focused_field != Some(FocusedField::TextArea);
                self.focused_field = next_focus.then_some(FocusedField::TextArea);
                self.preview.control_state.focused = next_focus;
            }
            ACT_PREVIEW_SELECT_TOGGLE => {
                self.preview.select_open = !self.preview.select_open;
            }
            ACT_PREVIEW_SELECT_DISMISS => {
                self.preview.select_open = false;
            }
            ACT_PREVIEW_TOAST_TOGGLE => {
                self.preview.toast_visible = !self.preview.toast_visible;
            }
            ACT_PREVIEW_TOOLTIP_TOGGLE => {
                self.preview.tooltip_visible = !self.preview.tooltip_visible;
            }
            ACT_MATRIX_SIZE_SM => self.preview.size = ControlSize::Sm,
            ACT_MATRIX_SIZE_MD => self.preview.size = ControlSize::Md,
            ACT_MATRIX_SIZE_LG => self.preview.size = ControlSize::Lg,
            ACT_MATRIX_STATE_DEFAULT => {
                self.preview.control_state = ControlState::default();
                self.preview.input_invalid = false;
                self.focused_field = None;
            }
            ACT_MATRIX_STATE_FOCUSED => {
                self.preview.control_state = ControlState {
                    focused: true,
                    disabled: false,
                };
            }
            ACT_MATRIX_STATE_DISABLED => {
                self.preview.control_state = ControlState {
                    focused: false,
                    disabled: true,
                };
                self.focused_field = None;
            }
            ACT_MATRIX_STATE_INVALID => {
                self.preview.input_invalid = !self.preview.input_invalid;
            }
            id if (ACT_SELECT_COMPONENT_BASE..ACT_SELECT_COMPONENT_BASE + comp_count)
                .contains(&id) =>
            {
                let idx = (id - ACT_SELECT_COMPONENT_BASE) as usize;
                if let Some(doc) = COMPONENTS.get(idx) {
                    self.navigate_to(Route::ComponentDetail(doc.id));
                }
            }
            id if (ACT_PREVIEW_TABS_BASE..ACT_PREVIEW_TABS_BASE + 4).contains(&id) => {
                self.preview.active_tab = (id - ACT_PREVIEW_TABS_BASE) as usize;
            }
            id if (ACT_PREVIEW_TREEMAP_BASE..ACT_PREVIEW_TREEMAP_BASE + 4).contains(&id) => {
                self.preview.treemap_selected = Some((id - ACT_PREVIEW_TREEMAP_BASE) as usize);
            }
            id if (ACT_PREVIEW_RADIO_BASE..ACT_PREVIEW_RADIO_BASE + 3).contains(&id) => {
                self.preview.radio_selected = (id - ACT_PREVIEW_RADIO_BASE) as usize;
            }
            id if (ACT_PREVIEW_SELECT_OPT_BASE..ACT_PREVIEW_SELECT_OPT_BASE + 3).contains(&id) => {
                self.preview.select_selected = Some((id - ACT_PREVIEW_SELECT_OPT_BASE) as usize);
                self.preview.select_open = false;
            }
            id if (ACT_PREVIEW_ACCORDION_BASE..ACT_PREVIEW_ACCORDION_BASE + 3).contains(&id) => {
                let idx = (id - ACT_PREVIEW_ACCORDION_BASE) as usize;
                self.preview.accordion_open[idx] = !self.preview.accordion_open[idx];
            }
            id if (ACT_PREVIEW_TABLE_ROW_BASE..ACT_PREVIEW_TABLE_ROW_BASE + 8).contains(&id) => {
                let idx = (id - ACT_PREVIEW_TABLE_ROW_BASE) as usize;
                self.preview.table_selected[idx] = !self.preview.table_selected[idx];
            }
            id if (ACT_PREVIEW_TABLE_SORT_BASE..ACT_PREVIEW_TABLE_SORT_BASE + 4).contains(&id) => {
                let col = (id - ACT_PREVIEW_TABLE_SORT_BASE) as usize;
                if self.preview.table_sort_col == col {
                    self.preview.table_sort_dir = self.preview.table_sort_dir.toggle();
                } else {
                    self.preview.table_sort_col = col;
                    self.preview.table_sort_dir = SortDirection::Asc;
                }
            }
            id if (ACT_PREVIEW_TABLE_FILTER_BASE..ACT_PREVIEW_TABLE_FILTER_BASE + 4)
                .contains(&id) =>
            {
                self.preview.table_filter_idx = (id - ACT_PREVIEW_TABLE_FILTER_BASE) as usize;
                self.preview.table_page = 1;
            }
            id if (ACT_PREVIEW_CHART_SELECT_BASE..ACT_PREVIEW_CHART_SELECT_BASE + 8)
                .contains(&id) =>
            {
                self.preview.chart_selected = Some((id - ACT_PREVIEW_CHART_SELECT_BASE) as usize);
            }
            id if (ACT_PREVIEW_CHART_SERIES_BASE..ACT_PREVIEW_CHART_SERIES_BASE + 2)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_CHART_SERIES_BASE) as usize;
                self.preview.chart_series_hidden[idx] = !self.preview.chart_series_hidden[idx];
            }
            id if (ACT_PREVIEW_CHART_HORIZ_BASE..ACT_PREVIEW_CHART_HORIZ_BASE + 6)
                .contains(&id) =>
            {
                self.preview.chart_horiz_selected =
                    Some((id - ACT_PREVIEW_CHART_HORIZ_BASE) as usize);
            }
            id if (ACT_PREVIEW_SIDEBAR_SUB_BASE..ACT_PREVIEW_SIDEBAR_SUB_BASE + 3)
                .contains(&id) =>
            {
                self.preview.sidebar_active_sub = (id - ACT_PREVIEW_SIDEBAR_SUB_BASE) as usize;
            }
            id if (ACT_PREVIEW_CHART_PATTERN_BASE..ACT_PREVIEW_CHART_PATTERN_BASE + 4)
                .contains(&id) =>
            {
                self.preview.chart_pattern_idx = (id - ACT_PREVIEW_CHART_PATTERN_BASE) as usize;
            }
            id if (ACT_PREVIEW_CHART_PIE_BASE..ACT_PREVIEW_CHART_PIE_BASE + 6).contains(&id) => {
                self.preview.chart_pie_selected = Some((id - ACT_PREVIEW_CHART_PIE_BASE) as usize);
            }
            id if (ACT_THEME_ACCENT_BASE..ACT_THEME_ACCENT_BASE + 6).contains(&id) => {
                self.accent_idx = (id - ACT_THEME_ACCENT_BASE) as usize;
                self.rebuild_theme();
            }
            id if (ACT_THEME_RADIUS_BASE..ACT_THEME_RADIUS_BASE + 5).contains(&id) => {
                self.radius_idx = (id - ACT_THEME_RADIUS_BASE) as usize;
                self.rebuild_theme();
            }
            id if (ACT_PREVIEW_ANIMATE_PRESET_BASE..ACT_PREVIEW_ANIMATE_PRESET_BASE + 6)
                .contains(&id) =>
            {
                self.preview.animate_preset_idx = (id - ACT_PREVIEW_ANIMATE_PRESET_BASE) as usize;
                self.preview.animate_replay_gen = self.preview.animate_replay_gen.wrapping_add(1);
            }
            id if (ACT_PREVIEW_CAL_DAY_BASE..ACT_PREVIEW_CAL_DAY_BASE + 31).contains(&id) => {
                self.preview.calendar_day = Some((id - ACT_PREVIEW_CAL_DAY_BASE) as u32 + 1);
                self.preview.date_picker_open = false;
            }
            id if (ACT_PREVIEW_COMBO_OPT_BASE..ACT_PREVIEW_COMBO_OPT_BASE + 4).contains(&id) => {
                self.preview.combobox_selected = Some((id - ACT_PREVIEW_COMBO_OPT_BASE) as usize);
                self.preview.combobox_open = false;
            }
            id if (ACT_PREVIEW_MENUBAR_BASE..ACT_PREVIEW_MENUBAR_BASE + 3).contains(&id) => {
                let idx = (id - ACT_PREVIEW_MENUBAR_BASE) as usize;
                self.preview.menubar_active = if self.preview.menubar_active == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
            id if (ACT_PREVIEW_NAVMENU_BASE..ACT_PREVIEW_NAVMENU_BASE + 3).contains(&id) => {
                self.preview.nav_menu_active = (id - ACT_PREVIEW_NAVMENU_BASE) as usize;
            }
            id if (ACT_PREVIEW_PAGE_BASE..ACT_PREVIEW_PAGE_BASE + 10).contains(&id) => {
                self.preview.current_page = (id - ACT_PREVIEW_PAGE_BASE) as usize + 1;
            }
            id if (ACT_PREVIEW_SHEET_SIDE_BASE..ACT_PREVIEW_SHEET_SIDE_BASE + 4).contains(&id) => {
                self.preview.sheet_side = match id - ACT_PREVIEW_SHEET_SIDE_BASE {
                    1 => SheetSide::Left,
                    2 => SheetSide::Top,
                    3 => SheetSide::Bottom,
                    _ => SheetSide::Right,
                };
            }
            id if (ACT_PREVIEW_TREE_TOGGLE_BASE..ACT_PREVIEW_TREE_TOGGLE_BASE + 2)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_TREE_TOGGLE_BASE) as usize;
                self.preview.tree_expanded[idx] = !self.preview.tree_expanded[idx];
            }
            id if (ACT_PREVIEW_TREE_SELECT_BASE..ACT_PREVIEW_TREE_SELECT_BASE + 6)
                .contains(&id) =>
            {
                self.preview.tree_selected = (id - ACT_PREVIEW_TREE_SELECT_BASE) as usize;
            }
            id if (ACT_PREVIEW_STEPS_BASE..ACT_PREVIEW_STEPS_BASE + 4).contains(&id) => {
                self.preview.steps_current = (id - ACT_PREVIEW_STEPS_BASE) as usize;
            }
            id if (ACT_PREVIEW_RATING_BASE..ACT_PREVIEW_RATING_BASE + 5).contains(&id) => {
                self.preview.rating_value = (id - ACT_PREVIEW_RATING_BASE) as usize + 1;
            }
            id if (ACT_PREVIEW_COLOR_BASE..ACT_PREVIEW_COLOR_BASE + 6).contains(&id) => {
                self.preview.color_picker_selected = (id - ACT_PREVIEW_COLOR_BASE) as usize;
            }
            id if (ACT_PREVIEW_CHIP_TOGGLE_BASE..ACT_PREVIEW_CHIP_TOGGLE_BASE + 4)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_CHIP_TOGGLE_BASE) as usize;
                self.preview.chips_active[idx] = !self.preview.chips_active[idx];
            }
            id if (ACT_PREVIEW_MULTISELECT_OPT_BASE..ACT_PREVIEW_MULTISELECT_OPT_BASE + 4)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_MULTISELECT_OPT_BASE) as usize;
                self.preview.multiselect_selected[idx] = !self.preview.multiselect_selected[idx];
            }
            id if (ACT_PREVIEW_SONNER_DISMISS_BASE..ACT_PREVIEW_SONNER_DISMISS_BASE + 2)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_SONNER_DISMISS_BASE) as usize;
                self.preview.sonner_dismissed[idx] = true;
            }
            id if (ACT_SIDEBAR_SECTION_BASE..ACT_SIDEBAR_SECTION_BASE + 5).contains(&id) => {
                let idx = (id - ACT_SIDEBAR_SECTION_BASE) as usize;
                self.sidebar_sections_open[idx] = !self.sidebar_sections_open[idx];
            }
            id if (ACT_PREVIEW_ITABS_SELECT_BASE..ACT_PREVIEW_ITABS_SELECT_BASE + 4)
                .contains(&id) =>
            {
                self.preview.itabs_active = (id - ACT_PREVIEW_ITABS_SELECT_BASE) as usize;
            }
            id if (ACT_PREVIEW_ITABS_CLOSE_BASE..ACT_PREVIEW_ITABS_CLOSE_BASE + 3)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_ITABS_CLOSE_BASE) as usize;
                self.preview.itabs_open[idx] = false;
                let open_count = self.preview.itabs_open.iter().filter(|&&v| v).count();
                if open_count == 0 {
                    self.preview.itabs_active = 0;
                } else if self.preview.itabs_active >= open_count {
                    self.preview.itabs_active = open_count - 1;
                }
            }
            id if (ACT_PREVIEW_ITABS_VARIANT_BASE..ACT_PREVIEW_ITABS_VARIANT_BASE + 3)
                .contains(&id) =>
            {
                self.preview.itabs_variant = match id - ACT_PREVIEW_ITABS_VARIANT_BASE {
                    1 => TabVariant::Pill,
                    2 => TabVariant::Enclosed,
                    _ => TabVariant::Underline,
                };
            }
            id if (ACT_PREVIEW_MDIALOG_SIZE_BASE..ACT_PREVIEW_MDIALOG_SIZE_BASE + 4)
                .contains(&id) =>
            {
                self.preview.mdialog_size = match id - ACT_PREVIEW_MDIALOG_SIZE_BASE {
                    0 => DialogSize::Sm,
                    2 => DialogSize::Lg,
                    3 => DialogSize::Xl,
                    _ => DialogSize::Md,
                };
            }
            id if (ACT_PREVIEW_MDIALOG_TONE_BASE..ACT_PREVIEW_MDIALOG_TONE_BASE + 4)
                .contains(&id) =>
            {
                self.preview.mdialog_tone = match id - ACT_PREVIEW_MDIALOG_TONE_BASE {
                    0 => DialogTone::Neutral,
                    2 => DialogTone::Warning,
                    3 => DialogTone::Destructive,
                    _ => DialogTone::Info,
                };
            }
            ACT_NAV_TYPESET => self.navigate_to(Route::Typeset),
            ACT_TYPESET_TAB_DOCS => {
                self.typeset_builder_mode = false;
            }
            ACT_TYPESET_TAB_BUILDER => {
                self.typeset_builder_mode = true;
            }
            ACT_TYPESET_FONT_TOGGLE => {
                let next = if self.typeset_config.body_family == FontFamily::Mono {
                    FontFamily::Sans
                } else {
                    FontFamily::Mono
                };
                self.typeset_config.body_family = next;
                self.typeset_config.heading_family = next;
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_TYPESET_STREAM_NEXT => {
                self.typeset_stream_count = (self.typeset_stream_count + 1).min(6);
            }
            ACT_TYPESET_STREAM_RESET => {
                self.typeset_stream_count = 1;
            }
            ACT_TYPESET_COPY_CODE => {
                self.typeset_code_copied = true;
            }
            ACT_PREVIEW_TYPESET_OPEN_BUILDER => {
                self.typeset_builder_mode = true;
                self.navigate_to(Route::Typeset);
            }
            id if (ACT_TYPESET_PRESET_BASE..ACT_TYPESET_PRESET_BASE + 5).contains(&id) => {
                let idx = (id - ACT_TYPESET_PRESET_BASE) as usize;
                let preset = TypesetPreset::ALL[idx];
                self.typeset_preset = Some(preset);
                self.typeset_config = preset.config();
                self.typeset_code_copied = false;
            }
            id if (ACT_TYPESET_CONTEXT_BASE..ACT_TYPESET_CONTEXT_BASE + 3).contains(&id) => {
                self.typeset_context = (id - ACT_TYPESET_CONTEXT_BASE) as usize;
            }
            id if (ACT_TYPESET_MEASURE_BASE..ACT_TYPESET_MEASURE_BASE + 4).contains(&id) => {
                self.typeset_config.measure = match id - ACT_TYPESET_MEASURE_BASE {
                    1 => Some(540.0),
                    2 => Some(680.0),
                    3 => Some(780.0),
                    _ => None,
                };
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            id if (ACT_PREVIEW_TYPESET_PRESET_BASE..ACT_PREVIEW_TYPESET_PRESET_BASE + 5)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_TYPESET_PRESET_BASE) as usize;
                self.preview.typeset_preview_preset = TypesetPreset::ALL[idx];
            }
            id if (ACT_TOC_SECTION_BASE..ACT_TOC_SECTION_BASE + 16).contains(&id) => {
                let idx = (id - ACT_TOC_SECTION_BASE) as usize;
                let entries = self.current_toc_entries();
                if let Some(&(_, anchor)) = entries.get(idx) {
                    self.pending_toc_anchor
                        .set(Some((self.current_main_scroll_id(), anchor)));
                }
            }
            id if id >= ACT_PALETTE_ITEM_BASE => {
                let idx = (id - ACT_PALETTE_ITEM_BASE) as usize;
                if let Some(doc) = COMPONENTS.get(idx) {
                    self.navigate_to(Route::ComponentDetail(doc.id));
                } else if idx == COMPONENTS.len() {
                    self.navigate_to(Route::ComponentsIndex);
                } else if idx == COMPONENTS.len() + 1 {
                    self.preset = self.preset.next();
                    self.theme = self.preset.build_theme();
                } else if idx == COMPONENTS.len() + 2 {
                    self.navigate_to(Route::Typeset);
                }
                self.palette_open = false;
            }
            _ => {}
        }
    }

    fn on_drag(&mut self, action_id: ActionId, ratio_x: f32, _ratio_y: f32) {
        match action_id {
            ACT_PREVIEW_SLIDER_STEP => {
                self.preview.slider_value =
                    slider_value_from_ratio(ratio_x, 0.0, 100.0, Some(5.0));
            }
            ACT_PREVIEW_SLIDER_OPACITY => {
                self.preview.slider_opacity =
                    slider_value_from_ratio(ratio_x, 0.0, 1.0, Some(0.05));
            }
            ACT_TYPESET_SLIDER_SIZE => {
                self.typeset_config = self
                    .typeset_config
                    .with_size(slider_value_from_ratio(ratio_x, 12.0, 22.0, Some(0.5)));
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_TYPESET_SLIDER_LEADING => {
                self.typeset_config = self
                    .typeset_config
                    .with_leading(slider_value_from_ratio(ratio_x, 1.3, 2.1, Some(0.05)));
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_TYPESET_SLIDER_FLOW => {
                self.typeset_config = self
                    .typeset_config
                    .with_flow(slider_value_from_ratio(ratio_x, 0.75, 2.2, Some(0.05)));
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_PREVIEW_CAROUSEL_SCRUB => {
                let idx = (ratio_x.clamp(0.0, 1.0) * 4.0).round() as usize;
                self.preview.carousel_slide = idx.min(4);
            }
            _ => {}
        }
    }

    fn on_text_input(&mut self, text_str: &str) {
        if self.palette_open {
            self.palette_query.push_str(text_str);
            self.palette_selected = 0;
        } else if let Some(field) = self.focused_field {
            match field {
                FocusedField::TextInput => self.preview.input_value.push_str(text_str),
                FocusedField::TextArea => self.preview.textarea_value.push_str(text_str),
            }
        }
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        match key {
            NamedKey::F1 => {
                self.palette_open = !self.palette_open;
                self.palette_query.clear();
                self.palette_selected = 0;
            }
            NamedKey::Escape => {
                self.palette_open = false;
                self.preview.drawer_open = false;
                self.preview.modal_open = false;
                self.preview.alert_dialog_open = false;
                self.preview.sheet_open = false;
                self.preview.mdialog_open = false;
                self.preview.select_open = false;
                self.preview.date_picker_open = false;
                self.preview.combobox_open = false;
                self.preview.dropdown_open = false;
                self.preview.context_open = false;
                self.preview.popover_open = false;
                self.preview.avatar_popup_open = false;
                self.preview.avatar_dropdown_open = false;
                self.focused_field = None;
                self.preview.control_state.focused = false;
            }
            NamedKey::Backspace => {
                if self.palette_open {
                    self.palette_query.pop();
                    self.palette_selected = 0;
                } else if let Some(field) = self.focused_field {
                    match field {
                        FocusedField::TextInput => {
                            self.preview.input_value.pop();
                        }
                        FocusedField::TextArea => {
                            self.preview.textarea_value.pop();
                        }
                    }
                }
            }
            NamedKey::Enter => {
                if self.palette_open {
                    let items = self.palette_items();
                    let filtered = filter_commands(&items, &self.palette_query);
                    if let Some(item) = filtered.get(self.palette_selected) {
                        self.on_action(item.action_id);
                    }
                } else if self.focused_field == Some(FocusedField::TextArea) {
                    self.preview.textarea_value.push('\n');
                }
            }
            NamedKey::ArrowDown if self.palette_open => {
                let items = self.palette_items();
                let count = filter_commands(&items, &self.palette_query).len();
                if count > 0 {
                    self.palette_selected = (self.palette_selected + 1) % count;
                }
            }
            NamedKey::ArrowUp if self.palette_open => {
                let items = self.palette_items();
                let count = filter_commands(&items, &self.palette_query).len();
                if count > 0 {
                    self.palette_selected = (self.palette_selected + count - 1) % count;
                }
            }
            _ => {}
        }
    }

    fn view(&self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        if let Some((scroll_id, anchor)) = self.pending_toc_anchor.take() {
            arena.scroll_to_anchor(scroll_id, anchor);
        }
        let _blend = arena.animate_value(0x7468_656D_6500_0001, self.theme_transition);
        let navbar = self.render_navbar(arena);

        let body = match self.route {
            Route::Home => self.render_home_landing(arena),
            Route::Blocks => self.render_blocks_page(arena),
            Route::Charts => self.render_charts_page(arena),
            _ => {
                let vw = arena.viewport_width;
                let show_left = vw >= 720.0;
                let show_right = vw >= 860.0;
                let main_pad = if vw < 960.0 {
                    self.theme.space.lg
                } else {
                    self.theme.space.xl
                };

                let route_scroll_id = self.current_main_scroll_id();
                let body_h = (arena.viewport_height - 56.0).max(120.0);
                let main_content = match self.route {
                    Route::Home | Route::Blocks | Route::Charts => unreachable!(),
                    Route::Docs => self.render_docs_intro(arena),
                    Route::ComponentsIndex => self.render_components_index(arena),
                    Route::ComponentDetail(id) => self.render_component_detail(arena, id),
                    Route::Typeset => self.render_typeset_page(arena),
                    Route::Themes => self.render_themes_page(arena),
                };
                let main_scroll = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .min_h(0.0)
                    .clip()
                    .p(main_pad)
                    .scroll_y(route_scroll_id)
                    .child(main_content)
                    .build(arena);

                let mut col_children = Vec::with_capacity(4);
                if show_left {
                    col_children.push(self.render_left_sidebar(arena));
                    let rail_sep = div()
                        .w(1.0)
                        .min_w(1.0)
                        .h_full()
                        .shrink_0()
                        .bg(self.theme.colors.border)
                        .build(arena);
                    col_children.push(rail_sep);
                }
                col_children.push(main_scroll);
                if show_right {
                    col_children.push(self.render_right_sidebar(arena));
                }

                let columns = div()
                    .row()
                    .w_full()
                    .h_full()
                    .min_w(0.0)
                    .min_h(0.0)
                    .max_w(1440.0)
                    .grow(1.0)
                    .children(col_children)
                    .build(arena);

                div()
                    .row()
                    .w_full()
                    .h(body_h)
                    .min_h(0.0)
                    .clip()
                    .justify_center()
                    .child(columns)
                    .build(arena)
            }
        };

        let mut root_children = vec![navbar, body];

        if self.preview.drawer_open {
            let info = text(
                arena,
                "This SplitDrawer is rendered natively by eayui-components using z-layered overlay ordering and scissor clipping.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            let drawer = SplitDrawer::new("Component Inspector", ACT_CLOSE_DRAWER)
                .side(DrawerSide::Right)
                .width(340.0)
                .child(info)
                .build(arena, &self.theme);
            root_children.push(drawer);
        }

        if self.preview.modal_open {
            let body_txt = text(
                arena,
                "This Modal uses MODAL_Z_INDEX (250) with a backdrop scrim, Esc dismissal, and footer actions.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            let cancel = Button::new("Cancel")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL)
                .build(arena, &self.theme);
            let confirm = Button::new("Confirm")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL)
                .build(arena, &self.theme);
            let modal = Modal::new("Confirm Release", ACT_CLOSE_MODAL)
                .description("Publish eayui v0.1.0 with all 28 GPU-rendered components.")
                .child(body_txt)
                .footer_actions([cancel, confirm])
                .build(arena, &self.theme);
            root_children.push(modal);
        }

        if self.preview.alert_dialog_open {
            let dlg = AlertDialog::new(
                "Are you absolutely sure?",
                "This action cannot be undone. This will permanently delete your workspace data.",
                ACT_CLOSE_ALERT_DIALOG,
                ACT_CLOSE_ALERT_DIALOG,
            )
            .build(arena, &self.theme);
            root_children.push(dlg);
        }

        if self.preview.sheet_open {
            let body_txt = text(
                arena,
                "This Sheet anchors to Left, Right, Top, or Bottom with backdrop scrim dismissal and z-layered ordering.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            let done_btn = Button::new("Done")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_SHEET)
                .build(arena, &self.theme);
            let sheet = Sheet::new("Workspace Sheet", ACT_CLOSE_SHEET)
                .side(self.preview.sheet_side)
                .description("Pure Rust GPU slide-over overlay panel.")
                .child(body_txt)
                .footer_actions([done_btn])
                .build(arena, &self.theme);
            root_children.push(sheet);
        }

        if self.preview.mdialog_open {
            let (dlg_title, dlg_desc, dlg_badge, dlg_icon, confirm_label, confirm_var) =
                match self.preview.mdialog_tone {
                    DialogTone::Neutral => (
                        "Workspace Settings",
                        "Configure pure Rust GPU rendering defaults for your workspace.",
                        "Config",
                        IconKind::Settings,
                        "Save Changes",
                        ButtonVariant::Primary,
                    ),
                    DialogTone::Info => (
                        "Publish WASM Bundle",
                        "Deploy all 82 eayui components compiled to wasm32-unknown-unknown.",
                        "v0.11",
                        IconKind::Info,
                        "Publish Now",
                        ButtonVariant::Primary,
                    ),
                    DialogTone::Warning => (
                        "Rebuild Shader Cache",
                        "Clearing cached WGSL pipelines will recompile shaders on next frame.",
                        "Warning",
                        IconKind::AlertTriangle,
                        "Rebuild Cache",
                        ButtonVariant::Primary,
                    ),
                    DialogTone::Destructive => (
                        "Reset Workspace State",
                        "This permanently clears local token overrides and custom presets.",
                        "Danger",
                        IconKind::AlertTriangle,
                        "Confirm Reset",
                        ButtonVariant::Danger,
                    ),
                };
            let body_copy = text(
                arena,
                "ModalDialog supports Sm/Md/Lg/Xl widths, semantic tones, framed GPU icon emblems, scrollable bodies, split footers, and configurable backdrop dismissal.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            let esc_hint = div()
                .row()
                .items_center()
                .gap(6.0)
                .children([
                    Kbd::new("Esc").build(arena, &self.theme),
                    text(
                        arena,
                        "to close",
                        self.theme.colors.text_muted,
                        self.theme.type_scale.caption,
                    ),
                ])
                .build(arena);
            let cancel_btn = Button::new("Cancel")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL_DIALOG)
                .build(arena, &self.theme);
            let confirm_btn = Button::new(confirm_label)
                .variant(confirm_var)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL_DIALOG)
                .build(arena, &self.theme);
            let mdlg = ModalDialog::new(dlg_title, ACT_CLOSE_MODAL_DIALOG)
                .description(dlg_desc)
                .badge(dlg_badge)
                .icon(dlg_icon)
                .size(self.preview.mdialog_size)
                .tone(self.preview.mdialog_tone)
                .dismiss_on_scrim(self.preview.mdialog_dismiss_scrim)
                .child(body_copy)
                .footer_left(esc_hint)
                .footer_actions([cancel_btn, confirm_btn])
                .build(arena, &self.theme);
            root_children.push(mdlg);
        }

        if self.palette_open {
            let items = self.palette_items();
            let palette = CommandPalette::new(
                &self.palette_query,
                &items,
                self.palette_selected,
                ACT_CLOSE_PALETTE,
            )
            .build(arena, &self.theme);
            root_children.push(palette);
        }

        // Smooth spring-animated AvatarDetailPopup (always evaluated so open & close animate).
        {
            let prof = AVATAR_PROFILES[self.preview.avatar_popup_user % AVATAR_PROFILES.len()];
            let tint = avatar_custom_tint(self.preview.avatar_tint_idx);
            let mut preview_img = AvatarImage::new(prof.src, prof.handle)
                .loaded(self.preview.avatar_show_image);
            if let Some(col) = tint {
                preview_img = preview_img.tint(col);
            }
            let mut large_av = Avatar::new(prof.name)
                .custom_size(64.0)
                .shape(self.preview.avatar_shape)
                .image(preview_img)
                .fallback(AvatarFallback::new(prof.initials))
                .ring(self.preview.avatar_ring_enabled);
            if let Some(col) = tint {
                large_av = large_av.ring_color(col);
                if !self.preview.avatar_show_image {
                    large_av = large_av.bg(col.with_alpha(0.24));
                }
            }
            if let Some(badge) = avatar_custom_badge(self.preview.avatar_badge_mode) {
                large_av = large_av.badge(badge.size(18.0));
            }
            let large_av_node = large_av.build(arena, &self.theme);

            let mode_btn = Button::new(if self.preview.avatar_show_image {
                "Fallback"
            } else {
                "Image"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_IMAGE_TOGGLE)
            .build(arena, &self.theme);
            let shape_btn = Button::new(match self.preview.avatar_shape {
                AvatarShape::Circle => "Rounded",
                AvatarShape::RoundedSquare => "Circle",
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_SHAPE_TOGGLE)
            .build(arena, &self.theme);
            let done_btn = Button::new("Close")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_CLOSE_POPUP)
                .build(arena, &self.theme);

            let size_label = match self.preview.avatar_size {
                AvatarSize::Sm => "Sm (24px)",
                AvatarSize::Default => "Default (32px)",
                AvatarSize::Lg => "Lg (40px)",
            };
            let shape_label = match self.preview.avatar_shape {
                AvatarShape::Circle => "Circle",
                AvatarShape::RoundedSquare => "RoundedSquare",
            };
            let mode_label = if self.preview.avatar_show_image {
                "AvatarImage (GPU)"
            } else {
                "AvatarFallback"
            };
            let ring_label = if self.preview.avatar_ring_enabled {
                format!("On ({})", avatar_tint_label(self.preview.avatar_tint_idx))
            } else {
                format!("Off ({})", avatar_tint_label(self.preview.avatar_tint_idx))
            };

            if let Some(popup_node) = AvatarDetailPopup::new(
                self.preview.avatar_popup_open,
                prof.name,
                prof.handle,
                large_av_node,
                ACT_PREVIEW_AVATAR_CLOSE_POPUP,
            )
            .role(prof.role)
            .bio(prof.bio)
            .status(prof.status_text, prof.status_tone)
            .property("Size", size_label)
            .property("Shape", shape_label)
            .property("Render Mode", mode_label)
            .property("Badge", avatar_badge_label(self.preview.avatar_badge_mode))
            .property("Ring / Tint", ring_label)
            .property(
                "Click Popup",
                if self.preview.avatar_popup_enabled {
                    "Enabled"
                } else {
                    "Disabled"
                },
            )
            .footer_actions([mode_btn, shape_btn, done_btn])
            .build(arena, &self.theme)
            {
                root_children.push(popup_node);
            }
        }

        div()
            .col()
            .w_full()
            .grow(1.0)
            .bg(self.theme.colors.canvas)
            .children(root_children)
            .build(arena)
    }
}

/// Copies `text` to the OS clipboard on macOS (`pbcopy`).
fn copy_to_clipboard(text: &str) {
    #[cfg(target_os = "macos")]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};
        if let Ok(mut child) = Command::new("pbcopy").stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = text;
}

/// Runs `eayui-docs` on native desktop or browser WASM canvas.
///
/// # Errors
/// Returns an [`eayui_core::EayError`] if the window or GPU backend cannot start.
pub fn run() -> Result<()> {
    #[allow(unused_mut)]
    let mut initial = Route::Home;
    #[cfg(target_arch = "wasm32")]
    if let Some(win) = web_sys::window()
        && let Ok(hash) = win.location().hash()
        && !hash.is_empty()
    {
        initial = DocsApp::parse_hash(&hash);
    }
    run_app(DocsApp::new(initial))
}

/// WASM entrypoint automatically invoked when the module loads in a browser.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_start() {
    let _ = run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hash_should_resolve_home_components_and_detail() {
        assert_eq!(DocsApp::parse_hash(""), Route::Home);
        assert_eq!(DocsApp::parse_hash("#/"), Route::Home);
        assert_eq!(
            DocsApp::parse_hash("#/docs/components"),
            Route::ComponentsIndex
        );
        assert_eq!(
            DocsApp::parse_hash("#/docs/components/button"),
            Route::ComponentDetail(ComponentId::Button)
        );
        assert_eq!(
            DocsApp::parse_hash("#/docs/components/data-table"),
            Route::ComponentDetail(ComponentId::DataTable)
        );
        assert_eq!(DocsApp::parse_hash("#/docs"), Route::Docs);
        assert_eq!(DocsApp::parse_hash("#/blocks"), Route::Blocks);
        assert_eq!(DocsApp::parse_hash("#/charts"), Route::Charts);
        assert_eq!(DocsApp::parse_hash("#/themes"), Route::Themes);
    }

    #[test]
    fn docs_app_should_render_home_and_all_82_component_pages_without_panic() {
        let mut app = DocsApp::default();
        let mut arena = UiArena::default();
        let theme = *app.theme();
        let _home = app.view(&mut arena, &theme);

        for nav_action in [ACT_NAV_DOCS, ACT_NAV_BLOCKS, ACT_NAV_CHARTS, ACT_NAV_THEMES] {
            app.on_action(nav_action);
            arena.clear();
            let _page = app.view(&mut arena, &theme);
        }

        for (idx, doc) in COMPONENTS.iter().enumerate() {
            app.on_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
            assert_eq!(app.route, Route::ComponentDetail(doc.id));
            arena.clear();
            let _preview_root = app.view(&mut arena, &theme);

            app.on_action(ACT_DETAIL_TAB_CODE);
            arena.clear();
            let _code_root = app.view(&mut arena, &theme);
        }
    }
}
