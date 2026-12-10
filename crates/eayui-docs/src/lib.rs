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
mod anchors;
mod blocks;
mod calendar_handlers;
mod charts;
mod charts_handlers;
mod chrome;
mod date_picker_handlers;
mod detail;
mod drag_handlers;
mod examples;
mod home;
mod pages;
mod typeset_page;
mod view_host;
mod view_overlays;

pub(crate) use anchors::*;

use catalog::{ComponentId, find_by_id, find_by_slug};
use eayui_components::{TypesetConfig, TypesetPreset};
use eayui_core::{
    ActionId, ColorRole, EayApp, EayTheme, NodeId, Result, ScrollId, UiArena, run_app,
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

/// Which text input inside previews or home cards currently owns keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusedField {
    TextInput,
    TextArea,
    DateInput,
    DateTimeInput,
    DateNaturalInput,
    HomeCtrlName,
    HomeCtrlMsg,
    HomeGoalName,
    HomePayoutNotes,
    HomeChatInput,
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
    home: home::HomeState,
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
            home: home::HomeState::default(),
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

    pub(crate) fn rebuild_theme(&mut self) {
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

    pub(crate) fn sync_browser_hash(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(win) = web_sys::window() {
            let _ = win.location().set_hash(&self.route_hash());
        }
    }

    pub(crate) fn navigate_to(&mut self, route: Route) {
        self.route = route;
        self.detail_tab = DetailTab::Preview;
        self.code_copied = false;
        self.focused_field = None;
        self.preview.select_open = false;
        self.preview.avatar_popup_open = false;
        self.preview.avatar_dropdown_open = false;
        self.preview.table_cols_menu_open = false;
        self.preview.dialog_demo_open = false;
        self.preview.shadcn_drawer_open = false;
        self.preview.shadcn_drawer_nested_open = false;
        self.sync_browser_hash();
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

    fn on_text_input(&mut self, text_str: &str) {
        self.handle_text_input(text_str);
    }

    fn on_key_named(&mut self, key: NamedKey, modifiers: ModifiersState) {
        self.handle_key_named(key, modifiers);
    }

    fn view(&self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        self.render_root_view(arena)
    }
}

/// Copies `text` to the OS clipboard on macOS (`pbcopy`).
pub(crate) fn copy_to_clipboard(text: &str) {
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
mod tests {
    use super::*;
    use crate::catalog::COMPONENTS;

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
