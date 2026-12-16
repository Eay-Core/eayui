//! Native Rust `eayui` documentation & interactive component showcase app.
//!
//! Renders a shadcn/ui-inspired Landing Page (`/`) with live bento component
//! previews, plus a centered symmetrical 3-column documentation portal
//! (`/docs`, `/docs/components`, `/docs/components/<slug>`, `/themes`) using
//! real `eayui-components` builders on native desktop and WebAssembly.

#![deny(missing_docs)]

pub mod catalog;
pub mod previews;

mod actions;
mod actions_keys;
mod actions_ranges;
mod ai;
mod anchors;
mod benchmarks;
mod blocks;
mod browser_interop;
mod calendar_handlers;
mod charts;
mod charts_handlers;
mod chrome;
mod chrome_sidebar;
mod chrome_toc;
mod clipboard_handlers;
mod code_syntax;
mod code_syntax_curated;
mod context_menu_handlers;
mod date_picker_handlers;
mod detail;
mod drag_handlers;
mod examples;
mod fields;
mod fields_bridge;
mod forms_demo_handlers;
mod ft_handlers;
mod home;
mod icons_page;
mod input_group_item_handlers;
mod motion_page;
mod pages;
mod pages_components;
mod playground;
mod qpn_handlers;
mod sidebar_icons;
mod themes;
mod typeset_page;
mod view_host;
mod view_overlays;

pub(crate) use anchors::*;
pub(crate) use browser_interop::copy_to_clipboard;

use catalog::{ComponentId, find_by_id, find_by_slug};
use eayui_components::{TypesetConfig, TypesetPreset};
use eayui_core::{
    ActionId, BaseColor, ColorRole, EayApp, EayTheme, NodeId, Result, ScrollId, ThemeMode, UiArena,
    run_app,
};
use previews::PreviewState;
use std::cell::Cell;
use winit::keyboard::{ModifiersState, NamedKey};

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
    /// `/icons` searchable pure-GPU SDF icon library gallery.
    Icons,
    /// `/typeset` pure Rust typographic rhythm documentation & interactive builder.
    Typeset,
    /// `/motion` easing, tween, spring, presence, and loop animation documentation.
    Motion,
    /// `/themes` monochrome preset & design token reference.
    Themes,
    /// `/benchmarks` interactive GPU stress test & live FPS benchmark page.
    Benchmarks,
    /// `/ai` agent-interface patterns composed from existing widgets.
    Ai,
}

/// Active tab inside a component detail page (`Preview`, `Code`, or `Playground`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum DetailTab {
    #[default]
    Preview,
    Code,
    Playground,
}

/// Which text input inside previews or home cards currently owns keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusedField {
    TextInput,
    TextArea,
    DateInput,
    DateTimeInput,
    DateNaturalInput,
    HomeGoalName,
    HomeChatInput,
    /// Search box on the `/charts` Gallery toolbar.
    ChartsGallerySearch,
    Combobox(u8),
    LabelField(u8),
    InputGroupField(u8),
    QpnField(u8),
    FtField(u8),
    TagInput,
    MarkdownEditor,
    /// Interactive multi-file GPU `CodeEditor` showcase.
    CodeEditor,
    /// Prompt textarea on the `/ai` Prompt Input showcase.
    AiPromptInput,
    /// Interactive GPU `Terminal` command prompt.
    TerminalInput,
    /// Interactive `JsonViewer` live search filter input.
    JsonSearch,
    /// Interactive `/icons` gallery live search input.
    IconsSearch,
    /// Interactive Spatial Tools & Authoring Inputs focused slot.
    SpatialAuthoring(u8),
    /// Inline search input on the `/docs/components` directory page.
    ComponentsSearch,
    /// Custom accent hex field in the Theme Studio.
    ThemeAccentHex,
    /// `theme.toml` import textarea in the Theme Studio.
    ThemeImport,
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
    #[allow(dead_code)]
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Cobalt,
            Self::Cobalt => Self::Dark,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Cobalt => "Cobalt",
        }
    }

    pub(crate) fn build_theme(self) -> EayTheme {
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
    code_syntax: code_syntax::CodeSyntax,
    code_copied: bool,
    skill_copied: bool,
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
    palette_scroll_sync: Cell<bool>,
    focused_field: Option<FocusedField>,
    components_query: String,
    components_category: Option<catalog::Category>,
    kbd_focus_ring_active: bool,
    sidebar_sections_open: [bool; 7],
    typeset_builder_mode: bool,
    typeset_preset: Option<TypesetPreset>,
    typeset_config: TypesetConfig,
    typeset_context: usize,
    typeset_stream_count: usize,
    typeset_code_copied: bool,
    pending_toc_anchor: Cell<Option<(ScrollId, u64)>>,
    preview: PreviewState,
    playground: playground::PlaygroundState,
    home: home::HomeState,
    blocks: blocks::BlocksState,
    icons: icons_page::IconsPageState,
    benchmarks: benchmarks::BenchmarksState,
    theme_studio: themes::ThemeStudioState,
    motion: motion_page::MotionState,
    ai_pattern: u8,
    ai_open: bool,
    ai_choice: Option<bool>,
    ai_code: bool,
    ai_step_open: u8,
    ai_replay_gen: u64,
    ai_chat_turns: u8,
    ai_checkpoint_restored: bool,
    ai_context_open: bool,
    ai_context_step: u8,
    ai_demo: ai::AiDemoState,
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
        let mut theme_studio = themes::ThemeStudioState::default();
        let mut preset = ThemePreset::Dark;
        if let Some(saved) = browser_interop::load_theme_prefs() {
            theme_studio.mode = if saved.is_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            preset = if saved.is_dark {
                ThemePreset::Dark
            } else {
                ThemePreset::Light
            };
            if let Some(&bc) = BaseColor::ALL.get(saved.base_idx) {
                theme_studio.base_color = bc;
            }
            theme_studio.accent_idx = saved.accent_idx.min(themes::ACCENT_PRESETS.len() - 1);
            theme_studio.radius_idx = saved.radius_idx.min(themes::RADIUS_PRESETS.len() - 1);
            themes::advanced::decode_adv(&saved.adv, &mut theme_studio.adv);
        }

        let built = preset.build_theme();
        let mut app = Self {
            route: initial_route,
            detail_tab: DetailTab::Preview,
            code_syntax: code_syntax::CodeSyntax::UiMacro,
            code_copied: false,
            skill_copied: false,
            preset,
            accent_idx: theme_studio.accent_idx,
            radius_idx: theme_studio.radius_idx,
            theme_copied: false,
            prev_theme: built,
            theme: built,
            theme_transition: 1.0,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            palette_scroll_sync: Cell::new(false),
            focused_field: None,
            components_query: String::new(),
            components_category: None,
            kbd_focus_ring_active: false,
            sidebar_sections_open: [true; 7],
            typeset_builder_mode: false,
            typeset_preset: Some(TypesetPreset::Docs),
            typeset_config: TypesetConfig::docs(),
            typeset_context: 0,
            typeset_stream_count: 2,
            typeset_code_copied: false,
            pending_toc_anchor: Cell::new(None),
            preview: PreviewState::default(),
            playground: playground::PlaygroundState::default(),
            home: home::HomeState::default(),
            blocks: blocks::BlocksState::default(),
            icons: icons_page::IconsPageState::default(),
            benchmarks: benchmarks::BenchmarksState::default(),
            theme_studio,
            motion: motion_page::MotionState::default(),
            ai_pattern: 0,
            ai_open: true,
            ai_choice: None,
            ai_code: false,
            ai_step_open: 1,
            ai_replay_gen: 1,
            ai_chat_turns: 1,
            ai_checkpoint_restored: false,
            ai_context_open: true,
            ai_context_step: 1,
            ai_demo: ai::AiDemoState::default(),
        };
        app.apply_theme_from_studio(false);
        app
    }

    pub(crate) fn current_main_scroll_id(&self) -> ScrollId {
        match self.route {
            Route::Docs => SCROLL_MAIN,
            Route::ComponentsIndex => SCROLL_MAIN + 100,
            Route::Themes => SCROLL_MAIN + 101,
            Route::Typeset => SCROLL_MAIN + 102,
            Route::Motion => SCROLL_MAIN + 103,
            Route::Ai => SCROLL_MAIN + 106,
            Route::ComponentDetail(id) => SCROLL_MAIN + 200 + id as ScrollId,
            _ => SCROLL_MAIN,
        }
    }

    fn apply_theme_from_studio(&mut self, persist: bool) {
        self.prev_theme = self.theme;
        self.theme = themes::advanced::studio_theme(&self.theme_studio);
        self.theme_transition = if persist { 0.0 } else { 1.0 };
        self.theme_copied = false;
        self.theme_studio.copied_export = false;
        self.theme_studio.copied_scaffold = false;
        if persist {
            let base_idx = BaseColor::ALL
                .iter()
                .position(|&bc| bc == self.theme_studio.base_color)
                .unwrap_or(0);
            browser_interop::save_theme_prefs(browser_interop::SavedThemePrefs {
                is_dark: self.theme_studio.mode.is_dark(),
                base_idx,
                accent_idx: self.theme_studio.accent_idx,
                radius_idx: self.theme_studio.radius_idx,
                adv: themes::advanced::encode_adv(&self.theme_studio.adv),
            });
        }
    }

    pub(crate) fn rebuild_theme(&mut self) {
        self.apply_theme_from_studio(true);
    }

    /// Generates copy-ready Rust code reproducing the active customized [`EayTheme`].
    pub(crate) fn theme_code_snippet(&self) -> String {
        self.theme_export_snippet(0)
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
        if trimmed == "icons" {
            return Route::Icons;
        }
        if trimmed == "typeset" || trimmed == "docs/typeset" {
            return Route::Typeset;
        }
        if trimmed == "motion" {
            return Route::Motion;
        }
        if trimmed == "themes" {
            return Route::Themes;
        }
        if trimmed == "benchmarks" {
            return Route::Benchmarks;
        }
        if trimmed == "ai" {
            return Route::Ai;
        }
        if let Some(slug) = trimmed.strip_prefix("docs/components/") {
            if slug == "field" {
                return Route::ComponentDetail(ComponentId::FormField);
            }
            if let Some(doc) = find_by_slug(slug) {
                return Route::ComponentDetail(doc.id);
            }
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
            Route::Icons => "#/icons".to_string(),
            Route::Typeset => "#/typeset".to_string(),
            Route::Motion => "#/motion".to_string(),
            Route::Themes => "#/themes".to_string(),
            Route::Benchmarks => "#/benchmarks".to_string(),
            Route::Ai => "#/ai".to_string(),
        }
    }

    pub(crate) fn sync_browser_hash(&self) {
        browser_interop::push_browser_hash(&self.route_hash());
    }

    pub(crate) fn navigate_to(&mut self, route: Route) {
        self.navigate_internal(route, true);
    }

    pub(crate) fn navigate_from_external_hash(&mut self, route: Route) {
        self.navigate_internal(route, false);
    }

    fn navigate_internal(&mut self, route: Route, push_hash: bool) {
        self.route = route;
        self.detail_tab = DetailTab::Preview;
        self.code_copied = false;
        self.skill_copied = false;
        self.focused_field = None;
        self.preview.md_editor_focused = false;
        self.preview.app_chrome.tag_focused = false;
        self.preview.select_open = false;
        self.preview.avatar_popup_open = false;
        self.preview.avatar_dropdown_open = false;
        self.preview.table_cols_menu_open = false;
        self.preview.dialog_demo_open = false;
        self.preview.shadcn_drawer_open = false;
        self.preview.shadcn_drawer_nested_open = false;
        self.preview.ig_item.ig_focused_slot = None;
        self.preview.ig_item.ig_mode_open = false;
        self.preview.ig_item.ig_dropdown_open = false;
        self.preview.ig_item.item_dropdown_open = false;
        self.close_qpn_overlays();
        self.close_ft_overlays();
        self.close_all_comboboxes();
        if push_hash {
            self.sync_browser_hash();
        }
    }
}

impl EayApp for DocsApp {
    fn title(&self) -> &str {
        "eayui — Pure Rust Component Library"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        self.handle_action(action_id);
    }

    fn on_drag(&mut self, action_id: ActionId, ratio_x: f32, ratio_y: f32) {
        self.handle_drag(action_id, ratio_x, ratio_y);
    }

    fn on_drag_end(&mut self, action_id: ActionId) {
        self.handle_drag_end(action_id);
    }

    fn on_drop(&mut self, drop: eayui_core::DragSession) {
        self.handle_drop(drop);
    }

    fn on_text_input(&mut self, text_str: &str) {
        if !self.theme_text_input(text_str) {
            self.handle_text_input(text_str);
        }
    }

    fn on_key_named(&mut self, key: NamedKey, modifiers: ModifiersState) {
        if !self.theme_key_named(key) {
            self.handle_key_named(key, modifiers);
        }
    }

    fn on_system_theme(&mut self, dark: bool) {
        self.handle_system_theme(dark);
    }

    fn on_select_all(&mut self) {
        self.handle_select_all();
    }

    fn on_copy(&mut self) -> Option<String> {
        self.handle_copy()
    }

    fn on_cut(&mut self) -> Option<String> {
        self.handle_cut()
    }

    fn on_paste(&mut self, text: &str) {
        if !self.theme_text_input(text) {
            self.handle_paste(text);
        }
    }

    fn on_field_change(&mut self, field: u64, text: &str) {
        self.handle_field_change(field, text);
    }

    fn on_field_submit(&mut self, field: u64) {
        self.handle_field_submit(field);
    }

    fn on_field_focus(&mut self, field: u64, focused: bool) {
        self.bridge_field_focus(field, focused);
    }

    fn on_undo(&mut self, redo: bool) {
        self.handle_undo(redo);
    }

    fn view(&self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        self.motion.prefers.set(arena.prefers_reduced_motion);
        arena.reduced_motion = self.motion.reduced.unwrap_or(arena.prefers_reduced_motion);
        self.release_fields_for_palette(arena);
        self.render_root_view(arena)
    }
}

/// Runs `eayui-docs` on native desktop or browser WASM canvas.
///
/// # Errors
/// Returns an [`eayui_core::EayError`] if the window or GPU backend cannot start.
pub fn run() -> Result<()> {
    browser_interop::install_hashchange_listener();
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
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("eayui-docs panic: {info}");
        web_sys::console::error_1(&msg.clone().into());
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(overlay) = doc.get_element_by_id("boot-overlay") {
                let _ = overlay.set_attribute("class", "");
            }
            if let Some(err_el) = doc.get_element_by_id("boot-error") {
                let _ = err_el.set_attribute("style", "display: block");
                err_el.set_text_content(Some(&msg));
            }
        }
    }));
    let _ = run();
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
