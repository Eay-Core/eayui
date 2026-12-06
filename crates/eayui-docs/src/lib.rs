//! Native Rust `eayui` documentation & interactive component showcase app.
//!
//! Renders a shadcn/ui-inspired Landing Page (`/`) with live bento component
//! previews, plus a centered symmetrical 3-column documentation portal
//! (`/docs`, `/docs/components`, `/docs/components/<slug>`, `/themes`) using
//! real `eayui-components` builders on native desktop and WebAssembly.

#![deny(missing_docs)]

pub mod catalog;
pub mod previews;

use catalog::{COMPONENTS, Category, ComponentId, find_by_id, find_by_slug, index_of};
use eayui_components::{
    AlertDialog, Avatar, AvatarStatus, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button,
    ButtonVariant, Card, Checkbox, CheckboxState, ColumnAlign, CommandItem, CommandPalette,
    ControlSize, ControlState, DataTable, DrawerSide, Modal, RadioGroup, RadioItem,
    RadioOrientation, Separator, SplitDrawer, Switch, TableColumn, TableRow, Tabs, Toast,
    ToastTone, filter_commands, wrap_slide_index,
};
use eayui_core::{
    ActionId, ColorRole, EayApp, EayTheme, NodeId, Result, ScrollId, UiArena, div, run_app, text,
    text_bold, text_medium, text_mono, text_semibold,
};
use previews::{
    ACT_PREVIEW_ACCORDION_BASE, ACT_PREVIEW_CAL_DAY_BASE, ACT_PREVIEW_CAL_NEXT,
    ACT_PREVIEW_CAL_PREV, ACT_PREVIEW_CAROUSEL_NEXT, ACT_PREVIEW_CAROUSEL_PREV,
    ACT_PREVIEW_CHART_TOGGLE, ACT_PREVIEW_CHECKBOX, ACT_PREVIEW_COLLAPSIBLE_TOGGLE,
    ACT_PREVIEW_COMBO_OPT_BASE, ACT_PREVIEW_COMBO_TOGGLE, ACT_PREVIEW_CONTEXT_TOGGLE,
    ACT_PREVIEW_DATE_TOGGLE, ACT_PREVIEW_DROPDOWN_TOGGLE, ACT_PREVIEW_HOVERCARD_TOGGLE,
    ACT_PREVIEW_INPUT, ACT_PREVIEW_MENUBAR_BASE, ACT_PREVIEW_NAVMENU_BASE,
    ACT_PREVIEW_OPEN_ALERT_DIALOG, ACT_PREVIEW_OPEN_DRAWER, ACT_PREVIEW_OPEN_MODAL,
    ACT_PREVIEW_OPEN_PALETTE, ACT_PREVIEW_PAGE_BASE, ACT_PREVIEW_PAGE_NEXT, ACT_PREVIEW_PAGE_PREV,
    ACT_PREVIEW_POPOVER_TOGGLE, ACT_PREVIEW_PRIMARY, ACT_PREVIEW_RADIO_BASE,
    ACT_PREVIEW_RESIZABLE_STEP, ACT_PREVIEW_SELECT_DISMISS, ACT_PREVIEW_SELECT_OPT_BASE,
    ACT_PREVIEW_SELECT_TOGGLE, ACT_PREVIEW_SLIDER_STEP, ACT_PREVIEW_STEPPER_DEC,
    ACT_PREVIEW_STEPPER_INC, ACT_PREVIEW_SWITCH, ACT_PREVIEW_TABLE_ROW_BASE, ACT_PREVIEW_TABS_BASE,
    ACT_PREVIEW_TEXTAREA, ACT_PREVIEW_TOAST_TOGGLE, ACT_PREVIEW_TOOLTIP_TOGGLE,
    ACT_PREVIEW_TREEMAP_BASE, PreviewState, build_preview,
};
use winit::keyboard::{ModifiersState, NamedKey};

const SCROLL_SIDEBAR: ScrollId = 1;
const SCROLL_MAIN: ScrollId = 2;
const SCROLL_HOME: ScrollId = 3;

const ACT_NAV_HOME: ActionId = 9;
const ACT_NAV_DOCS: ActionId = 10;
const ACT_NAV_COMPONENTS: ActionId = 11;
const ACT_NAV_THEMES: ActionId = 12;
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

const ACT_PALETTE_ITEM_BASE: ActionId = 600;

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
    theme: EayTheme,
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
        Self {
            route: initial_route,
            detail_tab: DetailTab::Preview,
            code_copied: false,
            preset,
            theme: preset.build_theme(),
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            focused_field: None,
            preview: PreviewState::default(),
        }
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

    /// Renders a uniform, line-numbered code block with a header bar and Copy button.
    fn render_code_block(
        &self,
        arena: &mut UiArena,
        title: &str,
        code: &str,
        show_line_numbers: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr_title = text_medium(arena, title, c.text_muted, t.type_scale.caption);
        let copy_btn = Button::new(if self.code_copied { "Copied!" } else { "Copy" })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_COPY_CODE)
            .build(arena, t);
        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(t.space.md)
            .py(t.space.xs)
            .bg(c.elevated)
            .children([hdr_title, copy_btn])
            .build(arena);

        let divider = Separator::horizontal().build(arena, t);

        let mut line_nodes = Vec::new();
        for (idx, raw_line) in code.lines().enumerate() {
            let trimmed = raw_line.trim_start();
            let line_color = if trimmed.starts_with("//") {
                c.text_muted
            } else if trimmed.starts_with("use ") || trimmed.starts_with("cargo ") {
                c.text_secondary
            } else {
                c.text
            };
            let display = if raw_line.is_empty() { " " } else { raw_line };
            let code_txt = text_mono(arena, display, line_color, t.type_scale.small);

            if show_line_numbers {
                let num = div()
                    .row()
                    .w(24.0)
                    .justify_end()
                    .child(text_mono(
                        arena,
                        format!("{}", idx + 1),
                        c.text_muted,
                        t.type_scale.caption,
                    ))
                    .build(arena);
                let row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(t.space.md)
                    .children([num, code_txt])
                    .build(arena);
                line_nodes.push(row);
            } else {
                line_nodes.push(code_txt);
            }
        }

        let body = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .children(line_nodes)
            .build(arena);

        div()
            .col()
            .w_full()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([header, divider, body])
            .build(arena)
    }

    fn palette_items(&self) -> Vec<CommandItem<'static>> {
        let mut items: Vec<CommandItem<'static>> = COMPONENTS
            .iter()
            .enumerate()
            .map(|(idx, c)| {
                CommandItem::new(c.name, ACT_PALETTE_ITEM_BASE + idx as u64)
                    .detail(c.category.label())
                    .shortcut("Component")
            })
            .collect();
        items.push(
            CommandItem::new(
                "Components Directory",
                ACT_PALETTE_ITEM_BASE + COMPONENTS.len() as u64,
            )
            .detail("Browse all 49 eayui-components")
            .shortcut("/docs/components"),
        );
        items.push(
            CommandItem::new(
                "Switch Theme Preset",
                ACT_PALETTE_ITEM_BASE + COMPONENTS.len() as u64 + 1,
            )
            .detail("Cycle Dark / Light / Cobalt")
            .shortcut("Theme"),
        );
        items
    }

    fn render_navbar(&self, arena: &mut UiArena) -> NodeId {
        let brand = Button::new("eayui")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Md)
            .on_click(ACT_NAV_HOME)
            .build(arena, &self.theme);
        let badge = Badge::new("v0.1")
            .tone(BadgeTone::Neutral)
            .build(arena, &self.theme);

        let nav_docs = Button::new("Docs")
            .variant(if self.route == Route::Docs {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_DOCS)
            .build(arena, &self.theme);
        let nav_comp = Button::new("Components")
            .variant(
                if matches!(
                    self.route,
                    Route::ComponentsIndex | Route::ComponentDetail(_)
                ) {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                },
            )
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, &self.theme);
        let nav_themes = Button::new("Themes")
            .variant(if self.route == Route::Themes {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_THEMES)
            .build(arena, &self.theme);

        let left = div()
            .row()
            .items_center()
            .gap(self.theme.space.sm)
            .children([brand, badge, nav_docs, nav_comp, nav_themes])
            .build(arena);

        let is_compact = arena.viewport_width < 800.0;
        let search_label = if is_compact {
            "Search  Cmd+K"
        } else {
            "Search documentation...   Cmd+K"
        };
        let search_btn = Button::new(search_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_OPEN_PALETTE)
            .build(arena, &self.theme);
        let theme_btn = Button::new(self.preset.label())
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_CYCLE_THEME)
            .build(arena, &self.theme);
        let right = div()
            .row()
            .items_center()
            .gap(self.theme.space.sm)
            .children([search_btn, theme_btn])
            .build(arena);

        let nav_px = if is_compact {
            self.theme.space.md
        } else {
            self.theme.space.xl
        };
        let inner = div()
            .row()
            .w_full()
            .max_w(1280.0)
            .items_center()
            .justify_between()
            .px(nav_px)
            .children([left, right])
            .build(arena);

        div()
            .row()
            .w_full()
            .h(56.0)
            .items_center()
            .justify_center()
            .bg(self.theme.colors.surface)
            .border(1.0, self.theme.colors.border)
            .child(inner)
            .build(arena)
    }

    /// Renders the `v3.shadcn.com`-inspired Landing Page (`/`) with bold Inter typography
    /// and a symmetrical live interactive dashboard bento grid.
    fn render_home_landing(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        // --- Hero (left-aligned inside centered max-w container, matching v3.shadcn.com) ---
        let announce = text_medium(
            arena,
            "Pure Rust GPU UI  •  49 Components  ->",
            c.text_secondary,
            t.type_scale.small,
        );
        let hero_title = text_bold(arena, "Build your component library", c.text, 34.0);
        let hero_sub = text(
            arena,
            "A set of beautifully-designed, GPU-instanced Rust components powered by wgpu, taffy Flexbox, and cosmic-text. Native desktop & WebAssembly.",
            c.text_muted,
            t.type_scale.label,
        );
        let cta_start = Button::new("Get Started")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_DOCS)
            .build(arena, t);
        let cta_browse = Button::new("Browse Components")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let cta_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([cta_start, cta_browse])
            .build(arena);

        let hero = div()
            .col()
            .w_full()
            .py(t.space.xl)
            .gap(t.space.sm)
            .children([announce, hero_title, hero_sub, cta_row])
            .build(arena);

        // --- Example category strip ---
        let ex_tabs = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children([
                Button::new("Examples")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_HOME)
                    .build(arena, t),
                Button::new("Components (49)")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_COMPONENTS)
                    .build(arena, t),
                Button::new("Themes")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_THEMES)
                    .build(arena, t),
                Button::new("Docs")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_DOCS)
                    .build(arena, t),
            ])
            .build(arena);

        // Helper for crisp shadcn card shell (children evaluated before arena borrow).
        let card_shell = |children: Vec<NodeId>, arena: &mut UiArena| {
            div()
                .col()
                .grow(1.0)
                .gap(t.space.sm)
                .p(t.space.lg)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children(children)
                .build(arena)
        };

        // --- Top Row (4 symmetrical cards matching v3.shadcn.com) ---
        // 1. Total Revenue
        let rev_dots: Vec<NodeId> = [22.0_f32, 34.0, 26.0, 18.0, 28.0, 32.0, 52.0]
            .into_iter()
            .map(|h| {
                let stem = div()
                    .w(2.0)
                    .h(h)
                    .bg(c.border_strong)
                    .rounded(1.0)
                    .build(arena);
                let dot = div()
                    .w(6.0)
                    .h(6.0)
                    .bg(c.accent)
                    .rounded(t.radius.full)
                    .build(arena);
                div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .gap(2.0)
                    .children([dot, stem])
                    .build(arena)
            })
            .collect();
        let rev_chart = div()
            .row()
            .w_full()
            .h(64.0)
            .items_end()
            .gap(t.space.xs)
            .children(rev_dots)
            .build(arena);
        let card_revenue = card_shell(
            vec![
                text_medium(arena, "Total Revenue", c.text_secondary, t.type_scale.small),
                text_bold(arena, "$15,231.89", c.text, 24.0),
                text(arena, "+20.1% from last month", c.text_muted, t.type_scale.caption),
                rev_chart,
            ],
            arena,
        );

        // 2. Subscriptions (+2350 + 8 vertical white bars)
        let sub_bars: Vec<NodeId> = [48.0_f32, 62.0, 38.0, 56.0, 44.0, 52.0, 58.0, 42.0]
            .into_iter()
            .map(|h| {
                div()
                    .grow(1.0)
                    .h(h)
                    .bg(c.accent)
                    .rounded(t.radius.sm)
                    .build(arena)
            })
            .collect();
        let sub_chart = div()
            .row()
            .w_full()
            .h(64.0)
            .items_end()
            .gap(6.0)
            .children(sub_bars)
            .build(arena);
        let card_subs = card_shell(
            vec![
                text_medium(arena, "Subscriptions", c.text_secondary, t.type_scale.small),
                text_bold(arena, "+2350", c.text, 24.0),
                text(arena, "+180.1% from last month", c.text_muted, t.type_scale.caption),
                sub_chart,
            ],
            arena,
        );

        // 3. Calendar (June 2026 7-column grid)
        let cal_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(arena, "<", c.text_muted, t.type_scale.small),
                text_semibold(arena, "June 2026", c.text, t.type_scale.small),
                text(arena, ">", c.text_muted, t.type_scale.small),
            ])
            .build(arena);
        let dow_cells: Vec<NodeId> = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .into_iter()
            .map(|d| {
                div()
                    .row()
                    .grow(1.0)
                    .justify_center()
                    .child(text(arena, d, c.text_muted, t.type_scale.caption))
                    .build(arena)
            })
            .collect();
        let dow_row = div().row().w_full().children(dow_cells).build(arena);
        let weeks: [[&str; 7]; 4] = [
            ["31", "1", "2", "3", "4", "5", "6"],
            ["7", "8", "9", "10", "11", "12", "13"],
            ["14", "15", "16", "17", "18", "19", "20"],
            ["21", "22", "23", "24", "25", "26", "27"],
        ];
        let mut cal_rows = vec![cal_hdr, dow_row];
        for week in weeks {
            let cells: Vec<NodeId> = week
                .into_iter()
                .map(|day| {
                    let is_selected = day == "5" || day == "13";
                    let is_in_range = matches!(day, "6" | "7" | "8" | "9" | "10" | "11" | "12");
                    let fg = if is_selected {
                        c.on_accent
                    } else if day == "31" {
                        c.text_muted
                    } else {
                        c.text
                    };
                    let mut cell = div()
                        .row()
                        .grow(1.0)
                        .h(22.0)
                        .items_center()
                        .justify_center()
                        .rounded(t.radius.sm)
                        .child(text_medium(arena, day, fg, t.type_scale.caption));
                    if is_selected {
                        cell = cell.bg(c.accent);
                    } else if is_in_range {
                        cell = cell.bg(c.elevated);
                    }
                    cell.build(arena)
                })
                .collect();
            cal_rows.push(div().row().w_full().gap(2.0).children(cells).build(arena));
        }
        let card_calendar = card_shell(cal_rows, arena);

        // 4. Move Goal (interactive - / 360 / + + 12 bars + Set Goal button)
        let goal_cal = 300 + self.preview.stepper_value * 15;
        let dec_btn = Button::new("-")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_STEPPER_DEC)
            .build(arena, t);
        let inc_btn = Button::new("+")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_STEPPER_INC)
            .build(arena, t);
        let goal_center = div()
            .col()
            .grow(1.0)
            .items_center()
            .children([
                text_bold(arena, format!("{goal_cal}"), c.text, 28.0),
                text(arena, "CALORIES/DAY", c.text_muted, 10.0),
            ])
            .build(arena);
        let goal_ctrl = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([dec_btn, goal_center, inc_btn])
            .build(arena);
        let goal_bars: Vec<NodeId> =
            [28.0_f32, 22.0, 16.0, 26.0, 20.0, 24.0, 18.0, 30.0, 22.0, 16.0, 24.0, 28.0]
                .into_iter()
                .map(|h| {
                    div()
                        .grow(1.0)
                        .h(h)
                        .bg(c.accent)
                        .rounded(2.0)
                        .build(arena)
                })
                .collect();
        let goal_chart = div()
            .row()
            .w_full()
            .h(34.0)
            .items_end()
            .gap(4.0)
            .children(goal_bars)
            .build(arena);
        let set_goal_btn = Button::new("Set Goal")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let card_goal = card_shell(
            vec![
                text_semibold(arena, "Move Goal", c.text, t.type_scale.body),
                text(
                    arena,
                    "Set your daily activity goal.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                goal_ctrl,
                goal_chart,
                set_goal_btn,
            ],
            arena,
        );

        let vw = arena.viewport_width;
        let top_section = if vw >= 1120.0 {
            div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([card_revenue, card_subs, card_calendar, card_goal])
                .build(arena)
        } else if vw >= 760.0 {
            let r1 = div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([card_revenue, card_subs])
                .build(arena);
            let r2 = div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([card_calendar, card_goal])
                .build(arena);
            div().col().w_full().gap(t.space.md).children([r1, r2]).build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([card_revenue, card_subs, card_calendar, card_goal])
                .build(arena)
        };

        // --- Bottom Row (3 balanced columns matching v3.shadcn.com) ---
        // Col 1: Team Members + Cookie Settings
        let member_row = |arena: &mut UiArena, name: &str, email: &str, role: &str, st: AvatarStatus| {
            let av = Avatar::new(name).size(ControlSize::Sm).status(st).build(arena, t);
            let nm = text_medium(arena, name, c.text, t.type_scale.small);
            let em = text(arena, email, c.text_muted, t.type_scale.caption);
            let info = div().col().grow(1.0).gap(1.0).children([nm, em]).build(arena);
            let role_btn = Badge::new(role).tone(BadgeTone::Neutral).build(arena, t);
            div()
                .row()
                .w_full()
                .items_center()
                .gap(t.space.sm)
                .children([av, info, role_btn])
                .build(arena)
        };
        let card_team = card_shell(
            vec![
                text_semibold(arena, "Team Members", c.text, t.type_scale.label),
                text(
                    arena,
                    "Invite your team members to collaborate.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                member_row(arena, "Sofia Davis", "m@example.com", "Owner v", AvatarStatus::Online),
                member_row(arena, "Jackson Lee", "p@example.com", "Member v", AvatarStatus::Away),
                member_row(arena, "Isabella Nguyen", "i@example.com", "Member v", AvatarStatus::Busy),
            ],
            arena,
        );

        let sw_strict = Switch::new(
            if self.preview.switch_on {
                "Strictly Necessary (On)"
            } else {
                "Strictly Necessary (Off)"
            },
            self.preview.switch_on,
        )
        .size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_SWITCH)
        .build(arena, t);
        let cb_func = Checkbox::new(self.preview.checkbox_state)
            .label("Functional Cookies")
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_CHECKBOX)
            .build(arena, t);
        let card_cookies = card_shell(
            vec![
                text_semibold(arena, "Cookie Settings", c.text, t.type_scale.label),
                text(
                    arena,
                    "Manage your cookie settings here.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                sw_strict,
                Separator::horizontal().build(arena, t),
                cb_func,
            ],
            arena,
        );

        let col_left = div()
            .col()
            .grow(1.0)
            .gap(t.space.md)
            .children([card_team, card_cookies])
            .build(arena);

        // Col 2: Chat card (Sofia Davis)
        let chat_av = Avatar::new("Sofia Davis")
            .size(ControlSize::Sm)
            .status(AvatarStatus::Online)
            .build(arena, t);
        let chat_user = div()
            .col()
            .grow(1.0)
            .children([
                text_semibold(arena, "Sofia Davis", c.text, t.type_scale.small),
                text(arena, "m@example.com", c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let chat_plus = Button::new("+")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_OPEN_MODAL)
            .build(arena, t);
        let chat_hdr = div()
            .row()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .children([chat_av, chat_user, chat_plus])
            .build(arena);

        let bubble_left = |arena: &mut UiArena, msg: &str| {
            let b = div()
                .px(t.space.md)
                .py(t.space.sm)
                .bg(c.elevated)
                .rounded(t.radius.md)
                .child(text(arena, msg, c.text, t.type_scale.small))
                .build(arena);
            div().row().w_full().justify_start().child(b).build(arena)
        };
        let bubble_right = |arena: &mut UiArena, msg: &str| {
            let b = div()
                .px(t.space.md)
                .py(t.space.sm)
                .bg(c.accent)
                .rounded(t.radius.md)
                .child(text_medium(arena, msg, c.on_accent, t.type_scale.small))
                .build(arena);
            div().row().w_full().justify_end().child(b).build(arena)
        };

        let chat_input = div()
            .row()
            .grow(1.0)
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(text(
                arena,
                "Type your message...",
                c.text_muted,
                t.type_scale.small,
            ))
            .build(arena);
        let chat_send = Button::new("Send")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let chat_footer = div()
            .row()
            .w_full()
            .items_center()
            .gap(t.space.xs)
            .children([chat_input, chat_send])
            .build(arena);

        let col_mid = card_shell(
            vec![
                chat_hdr,
                Separator::horizontal().build(arena, t),
                bubble_left(arena, "Hi, how can I help you today?"),
                bubble_right(arena, "Hey, I'm having trouble with my account."),
                bubble_left(arena, "What seems to be the problem?"),
                bubble_right(arena, "I can't log in."),
                div().grow(1.0).build(arena),
                chat_footer,
            ],
            arena,
        );

        // Col 3: Workspace Crates (DataTable + RadioGroup + Toast)
        let table = DataTable::new(
            [
                TableColumn::new("Crate").width(120.0),
                TableColumn::new("Role"),
                TableColumn::new("Tests").width(56.0).align(ColumnAlign::Right),
            ],
            [
                TableRow::new(["eayui-core", "wgpu SDF + Taffy", "69"]),
                TableRow::new(["eayui-comp", "28 Rust builders", "51"]),
                TableRow::new(["eayui-docs", "Native & WASM", "28"]),
            ],
        )
        .build(arena, t);
        let backend_radio = RadioGroup::new(
            [
                RadioItem::new("Metal", ACT_PREVIEW_RADIO_BASE),
                RadioItem::new("Vulkan", ACT_PREVIEW_RADIO_BASE + 1),
                RadioItem::new("WebGPU", ACT_PREVIEW_RADIO_BASE + 2),
            ],
            Some(self.preview.radio_selected),
        )
        .orientation(RadioOrientation::Horizontal)
        .size(ControlSize::Sm)
        .build(arena, t);
        let toast = Toast::new("100% Pure Rust GPU", "Zero HTML/CSS — 120 FPS native & WASM.")
            .tone(ToastTone::Success)
            .build(arena, t);

        let col_right = card_shell(
            vec![
                text_semibold(arena, "Workspace & Pipeline", c.text, t.type_scale.label),
                text(
                    arena,
                    "Live DataTable, RadioGroup, and Toast.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                table,
                backend_radio,
                toast,
            ],
            arena,
        );

        let bottom_section = if vw >= 1120.0 {
            div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([col_left, col_mid, col_right])
                .build(arena)
        } else if vw >= 760.0 {
            let b1 = div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([col_left, col_mid])
                .build(arena);
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([b1, col_right])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([col_left, col_mid, col_right])
                .build(arena)
        };

        let page_px = if vw < 800.0 { t.space.md } else { t.space.xl };
        let container = div()
            .col()
            .w_full()
            .max_w(1280.0)
            .gap(t.space.md)
            .px(page_px)
            .py(t.space.lg)
            .children([hero, ex_tabs, top_section, bottom_section])
            .build(arena);

        div()
            .col()
            .w_full()
            .grow(1.0)
            .items_center()
            .scroll_y(SCROLL_HOME)
            .child(container)
            .build(arena)
    }

    fn render_left_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        // Left-aligned seamless sidebar item matching v3.shadcn.com
        let sidebar_link = |arena: &mut UiArena, label: &str, active: bool, action: ActionId| {
            let lbl = if active {
                text_medium(arena, label, c.text, t.type_scale.small)
            } else {
                text(arena, label, c.text_muted, t.type_scale.small)
            };
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .px(t.space.sm)
                .py(5.0)
                .rounded(t.radius.sm)
                .hover_bg(c.elevated)
                .on_click(action)
                .child(lbl);
            if active {
                row = row.bg(c.elevated);
            }
            row.build(arena)
        };

        let mut nodes = Vec::new();

        let gs_heading = div()
            .row()
            .px(t.space.sm)
            .py(t.space.xs)
            .child(text_semibold(arena, "Getting Started", c.text, t.type_scale.small))
            .build(arena);
        nodes.push(gs_heading);
        nodes.push(sidebar_link(arena, "Overview", self.route == Route::Home, ACT_NAV_HOME));
        nodes.push(sidebar_link(arena, "Introduction", self.route == Route::Docs, ACT_NAV_DOCS));
        nodes.push(sidebar_link(
            arena,
            "All Components (49)",
            self.route == Route::ComponentsIndex,
            ACT_NAV_COMPONENTS,
        ));
        nodes.push(sidebar_link(arena, "Theming", self.route == Route::Themes, ACT_NAV_THEMES));

        for cat in Category::ALL {
            let cat_hdr = div()
                .row()
                .px(t.space.sm)
                .py(t.space.sm)
                .child(text_semibold(arena, cat.label(), c.text, t.type_scale.small))
                .build(arena);
            nodes.push(cat_hdr);

            for (idx, doc) in COMPONENTS.iter().enumerate() {
                if doc.category == cat {
                    let is_active = self.route == Route::ComponentDetail(doc.id);
                    nodes.push(sidebar_link(
                        arena,
                        doc.name,
                        is_active,
                        ACT_SELECT_COMPONENT_BASE + idx as u64,
                    ));
                }
            }
        }

        div()
            .col()
            .w(220.0)
            .px(t.space.sm)
            .py(t.space.lg)
            .gap(2.0)
            .bg(c.canvas)
            .scroll_y(SCROLL_SIDEBAR)
            .children(nodes)
            .build(arena)
    }

    fn render_right_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "On This Page", c.text, t.type_scale.small);

        let mut links = vec![hdr];
        match self.route {
            Route::ComponentsIndex => {
                for cat in Category::ALL {
                    let item = div()
                        .row()
                        .w_full()
                        .py(3.0)
                        .hover_bg(c.elevated)
                        .rounded(t.radius.sm)
                        .on_click(u64::from(cat.action_id()))
                        .child(text(arena, cat.label(), c.text_muted, t.type_scale.small))
                        .build(arena);
                    links.push(item);
                }
            }
            Route::ComponentDetail(_) => {
                for label in ["Preview", "Installation", "Usage", "API Reference"] {
                    links.push(text(arena, label, c.text_muted, t.type_scale.small));
                }
            }
            Route::Docs | Route::Home => {
                for label in ["Overview", "Architecture", "Quick Start"] {
                    links.push(text(arena, label, c.text_muted, t.type_scale.small));
                }
            }
            Route::Themes => {
                for label in ["Presets", "Color Roles", "Scale Tokens"] {
                    links.push(text(arena, label, c.text_muted, t.type_scale.small));
                }
            }
        }

        // Promo card matching v3.shadcn.com right rail
        let promo_title = text_semibold(arena, "Pure Rust GPU UI", c.text, t.type_scale.body);
        let promo_desc = text(
            arena,
            "Zero WebView. 120 FPS instanced SDF rendering across macOS, Windows, Linux & WASM.",
            c.text_muted,
            t.type_scale.caption,
        );
        let promo_cta = Button::new("Explore Themes")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_THEMES)
            .build(arena, t);
        let promo_card = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([promo_title, promo_desc, promo_cta])
            .build(arena);

        let toc_col = div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children(links)
            .build(arena);

        div()
            .col()
            .w(210.0)
            .px(t.space.md)
            .py(t.space.lg)
            .gap(t.space.lg)
            .children([toc_col, promo_card])
            .build(arena)
    }

    fn render_components_index(&self, arena: &mut UiArena) -> NodeId {
        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", ACT_NAV_HOME),
            BreadcrumbItem::current("Components"),
        ])
        .build(arena, &self.theme);

        let title = text_bold(
            arena,
            "Components",
            self.theme.colors.text,
            self.theme.type_scale.title,
        );
        let count_badge = Badge::new(format!("{} components", COMPONENTS.len()))
            .tone(BadgeTone::Neutral)
            .build(arena, &self.theme);
        let title_row = div()
            .row()
            .items_center()
            .gap(self.theme.space.sm)
            .children([title, count_badge])
            .build(arena);

        let subtitle = text(
            arena,
            "Here you can find all GPU-instanced Rust components available in eayui-components. Click any component for a live interactive preview and Builder API reference.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );
        let top_sep = Separator::horizontal().margin(4.0).build(arena, &self.theme);

        let mut sections = vec![crumb, title_row, subtitle, top_sep];

        for cat in Category::ALL {
            let cat_items: Vec<(usize, &catalog::ComponentDoc)> = COMPONENTS
                .iter()
                .enumerate()
                .filter(|(_, c)| c.category == cat)
                .collect();

            let cat_title = text_semibold(
                arena,
                cat.label(),
                self.theme.colors.text,
                self.theme.type_scale.heading,
            );
            let cat_count = Badge::new(format!("{}", cat_items.len()))
                .tone(BadgeTone::Neutral)
                .build(arena, &self.theme);
            let cat_row = div()
                .row()
                .items_center()
                .gap(self.theme.space.sm)
                .children([cat_title, cat_count])
                .build(arena);
            sections.push(cat_row);

            let cols = if arena.viewport_width >= 1120.0 {
                3
            } else if arena.viewport_width >= 760.0 {
                2
            } else {
                1
            };

            for chunk in cat_items.chunks(cols) {
                let mut row_cards = Vec::with_capacity(cols);
                for &(idx, doc) in chunk {
                    let card_title = text_semibold(
                        arena,
                        doc.name,
                        self.theme.colors.text,
                        self.theme.type_scale.label,
                    );
                    let card_desc = text(
                        arena,
                        doc.summary,
                        self.theme.colors.text_muted,
                        self.theme.type_scale.caption,
                    );
                    let card = div()
                        .col()
                        .grow(1.0)
                        .p(self.theme.space.lg)
                        .gap(self.theme.space.xs)
                        .bg(self.theme.colors.surface)
                        .hover_bg(self.theme.colors.elevated)
                        .border(1.0, self.theme.colors.border)
                        .rounded(self.theme.radius.lg)
                        .on_click(ACT_SELECT_COMPONENT_BASE + idx as u64)
                        .children([card_title, card_desc])
                        .build(arena);
                    row_cards.push(card);
                }
                for _ in chunk.len()..cols {
                    row_cards.push(div().grow(1.0).build(arena));
                }
                let row = div()
                    .row()
                    .w_full()
                    .gap(self.theme.space.md)
                    .children(row_cards)
                    .build(arena);
                sections.push(row);
            }
        }

        div()
            .col()
            .w_full()
            .gap(self.theme.space.md)
            .children(sections)
            .build(arena)
    }

    fn render_component_detail(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let doc = find_by_id(id);
        let current_idx = index_of(id);

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Docs", ACT_NAV_DOCS),
            BreadcrumbItem::link("Components", ACT_NAV_COMPONENTS),
            BreadcrumbItem::current(doc.name),
        ])
        .separator(">")
        .build(arena, t);

        let title = text_bold(arena, doc.name, c.text, 28.0);
        let summary = text(arena, doc.summary, c.text_muted, t.type_scale.body);

        let badge_cat = Badge::new(doc.category.label())
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        let badge_api = Badge::new("Builder API")
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        let badge_row = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children([badge_cat, badge_api])
            .build(arena);

        // Sleek underline Preview | Code tabs matching v3.shadcn.com
        let underline_tab = |arena: &mut UiArena, label: &str, active: bool, action: ActionId| {
            let lbl = if active {
                text_semibold(arena, label, c.text, t.type_scale.small)
            } else {
                text_medium(arena, label, c.text_muted, t.type_scale.small)
            };
            let bar = div()
                .w_full()
                .h(2.0)
                .bg(if active { c.accent } else { c.canvas })
                .build(arena);
            div()
                .col()
                .gap(t.space.xs)
                .px(t.space.sm)
                .py(t.space.xs)
                .hover_bg(c.elevated)
                .rounded(t.radius.sm)
                .on_click(action)
                .children([lbl, bar])
                .build(arena)
        };
        let tab_preview = underline_tab(
            arena,
            "Preview",
            self.detail_tab == DetailTab::Preview,
            ACT_DETAIL_TAB_PREVIEW,
        );
        let tab_code = underline_tab(
            arena,
            "Code",
            self.detail_tab == DetailTab::Code,
            ACT_DETAIL_TAB_CODE,
        );
        let tabs_bar = div()
            .col()
            .w_full()
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(t.space.sm)
                    .children([tab_preview, tab_code])
                    .build(arena),
                Separator::horizontal().build(arena, t),
            ])
            .build(arena);

        let mut children = vec![crumb, title, summary, badge_row, tabs_bar];

        match self.detail_tab {
            DetailTab::Preview => {
                // Top toolbar inside the Preview Stage (Theme + optional Size/State matrix)
                let mut toolbar_left = vec![
                    Badge::new(format!("Theme: {}", self.preset.label()))
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                ];
                if doc.supports_control_matrix {
                    let sm = Button::new("Sm")
                        .variant(if self.preview.size == ControlSize::Sm {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_SM)
                        .build(arena, t);
                    let md = Button::new("Md")
                        .variant(if self.preview.size == ControlSize::Md {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_MD)
                        .build(arena, t);
                    let lg = Button::new("Lg")
                        .variant(if self.preview.size == ControlSize::Lg {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_LG)
                        .build(arena, t);
                    let sep = Separator::vertical().length(16.0).build(arena, t);
                    let st_def = Button::new("Default")
                        .variant(
                            if !self.preview.control_state.focused
                                && !self.preview.control_state.disabled
                                && !self.preview.input_invalid
                            {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_DEFAULT)
                        .build(arena, t);
                    let st_foc = Button::new("Focused")
                        .variant(if self.preview.control_state.focused {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_FOCUSED)
                        .build(arena, t);
                    let st_dis = Button::new("Disabled")
                        .variant(if self.preview.control_state.disabled {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_DISABLED)
                        .build(arena, t);
                    let st_inv = Button::new("Invalid")
                        .variant(if self.preview.input_invalid {
                            ButtonVariant::Danger
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_INVALID)
                        .build(arena, t);
                    toolbar_left.extend([sm, md, lg, sep, st_def, st_foc, st_dis, st_inv]);
                }

                let left_grp = div()
                    .row()
                    .items_center()
                    .gap(t.space.xs)
                    .children(toolbar_left)
                    .build(arena);
                let theme_switch = Button::new(format!("Preset: {}", self.preset.label()))
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_CYCLE_THEME)
                    .build(arena, t);
                let stage_toolbar = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([left_grp, theme_switch])
                    .build(arena);

                let preview_body = build_preview(arena, t, id, &self.preview);
                let preview_center = div()
                    .col()
                    .w_full()
                    .grow(1.0)
                    .min_h(260.0)
                    .items_center()
                    .justify_center()
                    .py(t.space.xl)
                    .child(preview_body)
                    .build(arena);

                let stage = div()
                    .col()
                    .w_full()
                    .min_h(320.0)
                    .p(t.space.md)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(t.radius.lg)
                    .children([stage_toolbar, preview_center])
                    .build(arena);
                children.push(stage);
            }
            DetailTab::Code => {
                let full_snippet = format!("{}\n\n{}", doc.import_path, doc.code_example);
                let code_card = self.render_code_block(
                    arena,
                    &format!("examples/{}.rs", doc.slug.replace('-', "_")),
                    &full_snippet,
                    true,
                );
                children.push(code_card);
            }
        }

        // Installation section matching v3.shadcn.com
        let install_hdr = text_semibold(arena, "Installation", c.text, t.type_scale.heading);
        let install_sep = Separator::horizontal().build(arena, t);
        let install_box = self.render_code_block(
            arena,
            "Cargo CLI",
            "cargo add eayui-core eayui-components",
            false,
        );
        children.extend([install_hdr, install_sep, install_box]);

        let usage_hdr = text_semibold(arena, "Usage", c.text, t.type_scale.heading);
        let usage_sep = Separator::horizontal().build(arena, t);
        let import_box = self.render_code_block(arena, "Rust Import", doc.import_path, false);
        children.extend([usage_hdr, usage_sep, import_box]);

        let props_hdr = text_semibold(arena, "API Reference", c.text, t.type_scale.heading);
        let props_sep = Separator::horizontal().build(arena, t);
        let prop_rows: Vec<TableRow<'_>> = doc
            .props
            .iter()
            .map(|&(name, ty, desc)| TableRow::new([name, ty, desc]))
            .collect();
        let props_table = DataTable::new(
            [
                TableColumn::new("Prop / Method").width(150.0),
                TableColumn::new("Type").width(170.0),
                TableColumn::new("Description"),
            ],
            prop_rows,
        )
        .build(arena, t);
        children.extend([props_hdr, props_sep, props_table]);

        children.push(Separator::horizontal().margin(4.0).build(arena, t));

        let mut pager_children = Vec::new();
        if current_idx > 0 {
            let prev = &COMPONENTS[current_idx - 1];
            let prev_btn = Button::new(format!("<- {}", prev.name))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_SELECT_COMPONENT_BASE + (current_idx - 1) as u64)
                .build(arena, t);
            pager_children.push(prev_btn);
        }
        pager_children.push(div().grow(1.0).build(arena));
        if current_idx + 1 < COMPONENTS.len() {
            let next = &COMPONENTS[current_idx + 1];
            let next_btn = Button::new(format!("{} ->", next.name))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_SELECT_COMPONENT_BASE + (current_idx + 1) as u64)
                .build(arena, t);
            pager_children.push(next_btn);
        }
        let pager = div()
            .row()
            .w_full()
            .items_center()
            .children(pager_children)
            .build(arena);
        children.push(pager);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(children)
            .build(arena)
    }

    fn render_docs_intro(&self, arena: &mut UiArena) -> NodeId {
        let title = text(
            arena,
            "eayui Documentation",
            self.theme.colors.text,
            self.theme.type_scale.title,
        );
        let lead = text(
            arena,
            "Immediate-mode, GPU-instanced Rust UI engine powered by wgpu, taffy Flexbox, and cosmic-text.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );
        let card_body = text(
            arena,
            "Every widget on this page is rendered by eayui-core's SDF rectangle pipeline and cosmic-text glyph atlas, running identically on native desktop and WebAssembly.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );
        let cta = Button::new(format!("Browse {} Components", COMPONENTS.len()))
            .variant(ButtonVariant::Primary)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, &self.theme);
        let card = Card::new("Zero HTML/CSS — 100% Native Rust")
            .children([card_body, cta])
            .build(arena, &self.theme);

        div()
            .col()
            .w_full()
            .gap(self.theme.space.md)
            .children([title, lead, card])
            .build(arena)
    }

    fn render_themes_page(&self, arena: &mut UiArena) -> NodeId {
        let title = text(
            arena,
            "Design System & Themes",
            self.theme.colors.text,
            self.theme.type_scale.title,
        );
        let lead = text(
            arena,
            "Monochrome-first semantic color roles with WCAG AA contrast validation and TOML theme loading.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );

        let tabs = Tabs::new(
            [
                ("Dark (Default)", ACT_CYCLE_THEME),
                ("Light", ACT_CYCLE_THEME),
                ("Cobalt", ACT_CYCLE_THEME),
            ],
            match self.preset {
                ThemePreset::Dark => 0,
                ThemePreset::Light => 1,
                ThemePreset::Cobalt => 2,
            },
        )
        .build(arena, &self.theme);

        let swatches = [
            ("canvas", self.theme.colors.canvas),
            ("surface", self.theme.colors.surface),
            ("elevated", self.theme.colors.elevated),
            ("accent", self.theme.colors.accent),
            ("success", self.theme.colors.success),
            ("warning", self.theme.colors.warning),
            ("danger", self.theme.colors.danger),
        ];
        let mut swatch_nodes = Vec::new();
        for (name, color) in swatches {
            let box_el = div()
                .w(28.0)
                .h(28.0)
                .bg(color)
                .border(1.0, self.theme.colors.border)
                .rounded(self.theme.radius.sm)
                .build(arena);
            let lbl = text(
                arena,
                name,
                self.theme.colors.text,
                self.theme.type_scale.small,
            );
            let tile = div()
                .row()
                .items_center()
                .gap(self.theme.space.sm)
                .children([box_el, lbl])
                .build(arena);
            swatch_nodes.push(tile);
        }
        let card = Card::new("Color Tokens")
            .children(swatch_nodes)
            .build(arena, &self.theme);

        div()
            .col()
            .w_full()
            .gap(self.theme.space.md)
            .children([title, lead, tabs, card])
            .build(arena)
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
            }
            ACT_CYCLE_THEME => {
                self.preset = self.preset.next();
                self.theme = self.preset.build_theme();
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
                self.preview.chart_sparkline = !self.preview.chart_sparkline;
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
            id if (ACT_PREVIEW_TABLE_ROW_BASE..ACT_PREVIEW_TABLE_ROW_BASE + 3).contains(&id) => {
                self.preview.table_selected_row = Some((id - ACT_PREVIEW_TABLE_ROW_BASE) as usize);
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
        let navbar = self.render_navbar(arena);

        let body = if self.route == Route::Home {
            self.render_home_landing(arena)
        } else {
            let vw = arena.viewport_width;
            let show_left = vw >= 800.0;
            let show_right = vw >= 1120.0;
            let main_pad = if vw < 800.0 {
                self.theme.space.md
            } else {
                self.theme.space.xl
            };

            let main_content = match self.route {
                Route::Home => unreachable!(),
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
        assert_eq!(DocsApp::parse_hash("#/themes"), Route::Themes);
    }

    #[test]
    fn docs_app_should_render_home_and_all_49_component_pages_without_panic() {
        let mut app = DocsApp::default();
        let mut arena = UiArena::default();
        let theme = *app.theme();
        let _home = app.view(&mut arena, &theme);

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
