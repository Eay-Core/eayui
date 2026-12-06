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

use catalog::{COMPONENTS, ComponentId, find_by_id, find_by_slug};
use eayui_components::{
    AlertDialog, Button, ButtonVariant, CheckboxState, CommandPalette, ControlSize, ControlState,
    DrawerSide, Modal, SortDirection, SplitDrawer, filter_commands, wrap_slide_index,
};
use eayui_core::{
    ActionId, ColorRole, EayApp, EayTheme, NodeId, Result, ScrollId, UiArena, div, run_app, text,
};
use previews::{
    ACT_PREVIEW_ACCORDION_BASE, ACT_PREVIEW_ANIMATE_PRESET_BASE, ACT_PREVIEW_ANIMATE_REPLAY,
    ACT_PREVIEW_CAL_DAY_BASE, ACT_PREVIEW_CAL_NEXT, ACT_PREVIEW_CAL_PREV,
    ACT_PREVIEW_CAROUSEL_NEXT, ACT_PREVIEW_CAROUSEL_PREV, ACT_PREVIEW_CHART_HORIZ_BASE,
    ACT_PREVIEW_CHART_PATTERN_BASE, ACT_PREVIEW_CHART_PIE_BASE, ACT_PREVIEW_CHART_SELECT_BASE,
    ACT_PREVIEW_CHART_SERIES_BASE, ACT_PREVIEW_CHART_TOGGLE, ACT_PREVIEW_CHECKBOX,
    ACT_PREVIEW_COLLAPSIBLE_TOGGLE, ACT_PREVIEW_COMBO_OPT_BASE, ACT_PREVIEW_COMBO_TOGGLE,
    ACT_PREVIEW_CONTEXT_TOGGLE, ACT_PREVIEW_DATE_TOGGLE, ACT_PREVIEW_DROPDOWN_TOGGLE,
    ACT_PREVIEW_HOVERCARD_TOGGLE, ACT_PREVIEW_INPUT, ACT_PREVIEW_MENUBAR_BASE,
    ACT_PREVIEW_NAVMENU_BASE, ACT_PREVIEW_OPEN_ALERT_DIALOG, ACT_PREVIEW_OPEN_DRAWER,
    ACT_PREVIEW_OPEN_MODAL, ACT_PREVIEW_OPEN_PALETTE, ACT_PREVIEW_PAGE_BASE, ACT_PREVIEW_PAGE_NEXT,
    ACT_PREVIEW_PAGE_PREV, ACT_PREVIEW_POPOVER_TOGGLE, ACT_PREVIEW_PRIMARY, ACT_PREVIEW_RADIO_BASE,
    ACT_PREVIEW_RESIZABLE_STEP, ACT_PREVIEW_SELECT_DISMISS, ACT_PREVIEW_SELECT_OPT_BASE,
    ACT_PREVIEW_SELECT_TOGGLE, ACT_PREVIEW_SIDEBAR_COLLAPSE, ACT_PREVIEW_SIDEBAR_EXPAND_CHILD,
    ACT_PREVIEW_SIDEBAR_SUB_BASE, ACT_PREVIEW_SLIDER_STEP, ACT_PREVIEW_STEPPER_DEC,
    ACT_PREVIEW_STEPPER_INC, ACT_PREVIEW_SWITCH, ACT_PREVIEW_TABLE_COMPACT,
    ACT_PREVIEW_TABLE_FILTER_BASE, ACT_PREVIEW_TABLE_PAGE_NEXT, ACT_PREVIEW_TABLE_PAGE_PREV,
    ACT_PREVIEW_TABLE_ROW_BASE, ACT_PREVIEW_TABLE_SORT_BASE, ACT_PREVIEW_TABLE_TOGGLE_ALL,
    ACT_PREVIEW_TABS_BASE, ACT_PREVIEW_TEXTAREA, ACT_PREVIEW_TOAST_TOGGLE,
    ACT_PREVIEW_TOOLTIP_TOGGLE, ACT_PREVIEW_TREEMAP_BASE, PreviewState,
};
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
            preview: PreviewState::default(),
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
                self.preview.carousel_slide = wrap_slide_index(self.preview.carousel_slide, -1, 3);
            }
            ACT_PREVIEW_CAROUSEL_NEXT => {
                self.preview.carousel_slide = wrap_slide_index(self.preview.carousel_slide, 1, 3);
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
            id if id >= ACT_PALETTE_ITEM_BASE => {
                let idx = (id - ACT_PALETTE_ITEM_BASE) as usize;
                if let Some(doc) = COMPONENTS.get(idx) {
                    self.navigate_to(Route::ComponentDetail(doc.id));
                } else if idx == COMPONENTS.len() {
                    self.navigate_to(Route::ComponentsIndex);
                } else if idx == COMPONENTS.len() + 1 {
                    self.preset = self.preset.next();
                    self.theme = self.preset.build_theme();
                }
                self.palette_open = false;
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
                self.preview.select_open = false;
                self.preview.date_picker_open = false;
                self.preview.combobox_open = false;
                self.preview.dropdown_open = false;
                self.preview.context_open = false;
                self.preview.popover_open = false;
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
        let _blend = arena.animate_value(0x7468_656D_6500_0001, self.theme_transition);
        let navbar = self.render_navbar(arena);

        let body = match self.route {
            Route::Home => self.render_home_landing(arena),
            Route::Blocks => self.render_blocks_page(arena),
            Route::Charts => self.render_charts_page(arena),
            _ => {
                let vw = arena.viewport_width;
                let show_left = vw >= 800.0;
                let show_right = vw >= 1120.0;
                let main_pad = if vw < 800.0 {
                    self.theme.space.md
                } else {
                    self.theme.space.xl
                };

                let main_content = match self.route {
                    Route::Home | Route::Blocks | Route::Charts => unreachable!(),
                    Route::Docs => self.render_docs_intro(arena),
                    Route::ComponentsIndex => self.render_components_index(arena),
                    Route::ComponentDetail(id) => self.render_component_detail(arena, id),
                    Route::Themes => self.render_themes_page(arena),
                };
                let main_scroll = div()
                    .col()
                    .grow(1.0)
                    .p(main_pad)
                    .scroll_y(SCROLL_MAIN)
                    .child(main_content)
                    .build(arena);

                let mut col_children = Vec::with_capacity(3);
                if show_left {
                    col_children.push(self.render_left_sidebar(arena));
                }
                col_children.push(main_scroll);
                if show_right {
                    col_children.push(self.render_right_sidebar(arena));
                }

                let columns = div()
                    .row()
                    .w_full()
                    .max_w(1280.0)
                    .grow(1.0)
                    .children(col_children)
                    .build(arena);

                div()
                    .row()
                    .w_full()
                    .grow(1.0)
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
    fn docs_app_should_render_home_and_all_49_component_pages_without_panic() {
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
