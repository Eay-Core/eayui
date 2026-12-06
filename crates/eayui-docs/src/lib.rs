//! Native Rust `eayui` documentation & interactive component showcase app.
//!
//! Renders a shadcn/ui-inspired 3-column layout (top navbar, left category
//! sidebar, center `/docs/components` 3-column directory or per-component
//! `Preview | Code` doc page, and right "On This Page" sidebar) using real
//! `eayui-components` builders on both native desktop and WebAssembly
//! (`wasm32-unknown-unknown`).

#![deny(missing_docs)]

pub mod catalog;
pub mod previews;

use catalog::{COMPONENTS, Category, ComponentId, find_by_id, find_by_slug, index_of};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Card, CheckboxState,
    CommandItem, CommandPalette, ControlSize, ControlState, DataTable, DrawerSide, Modal,
    Separator, SplitDrawer, TableColumn, TableRow, Tabs, filter_commands,
};
use eayui_core::{
    ActionId, ColorRole, EayApp, EayTheme, NodeId, Result, ScrollId, UiArena, div, run_app, text,
};
use previews::{
    ACT_PREVIEW_ACCORDION_BASE, ACT_PREVIEW_CHECKBOX, ACT_PREVIEW_INPUT, ACT_PREVIEW_OPEN_DRAWER,
    ACT_PREVIEW_OPEN_MODAL, ACT_PREVIEW_OPEN_PALETTE, ACT_PREVIEW_PRIMARY, ACT_PREVIEW_RADIO_BASE,
    ACT_PREVIEW_SELECT_DISMISS, ACT_PREVIEW_SELECT_OPT_BASE, ACT_PREVIEW_SELECT_TOGGLE,
    ACT_PREVIEW_SLIDER_STEP, ACT_PREVIEW_STEPPER_DEC, ACT_PREVIEW_STEPPER_INC, ACT_PREVIEW_SWITCH,
    ACT_PREVIEW_TABLE_ROW_BASE, ACT_PREVIEW_TABS_BASE, ACT_PREVIEW_TEXTAREA,
    ACT_PREVIEW_TOAST_TOGGLE, ACT_PREVIEW_TOOLTIP_TOGGLE, ACT_PREVIEW_TREEMAP_BASE, PreviewState,
    build_preview,
};
use winit::keyboard::{ModifiersState, NamedKey};

const SCROLL_SIDEBAR: ScrollId = 1;
const SCROLL_MAIN: ScrollId = 2;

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
        Self::new(Route::ComponentsIndex)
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
        if trimmed == "docs" {
            return Route::Docs;
        }
        if trimmed == "themes" {
            return Route::Themes;
        }
        if let Some(slug) = trimmed.strip_prefix("docs/components/")
            && let Some(doc) = find_by_slug(slug)
        {
            return Route::ComponentDetail(doc.id);
        }
        Route::ComponentsIndex
    }

    /// Formats the current route as a URL hash fragment.
    #[must_use]
    pub fn route_hash(&self) -> String {
        match self.route {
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
        self.focused_field = None;
        self.preview.select_open = false;
        self.sync_browser_hash();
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
            .detail("Browse all 28 eayui-components")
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
        let brand = text(
            arena,
            "eayui",
            self.theme.colors.text,
            self.theme.type_scale.heading,
        );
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

        // shadcn/ui top bar keeps brand + nav links together on the left.
        let left = div()
            .row()
            .gap(self.theme.space.sm)
            .children([brand, badge, nav_docs, nav_comp, nav_themes])
            .build(arena);

        let search_btn = Button::new("Search documentation...   Cmd+K")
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
            .gap(self.theme.space.sm)
            .children([search_btn, theme_btn])
            .build(arena);

        let spacer = div().grow(1.0).build(arena);

        div()
            .row()
            .h(52.0)
            .px(self.theme.space.lg)
            .py(self.theme.space.sm)
            .bg(self.theme.colors.surface)
            .border(1.0, self.theme.colors.border)
            .children([left, spacer, right])
            .build(arena)
    }

    fn render_left_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let mut nodes = Vec::new();

        let gs_heading = text(
            arena,
            "Get Started",
            self.theme.colors.text,
            self.theme.type_scale.small,
        );
        let gs_intro = Button::new("Introduction")
            .variant(if self.route == Route::Docs {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_NAV_DOCS)
            .build(arena, &self.theme);
        let gs_all = Button::new("Components (28)")
            .variant(if self.route == Route::ComponentsIndex {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, &self.theme);
        let gs_themes = Button::new("Theming")
            .variant(if self.route == Route::Themes {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_NAV_THEMES)
            .build(arena, &self.theme);
        nodes.extend([gs_heading, gs_intro, gs_all, gs_themes]);

        for cat in Category::ALL {
            nodes.push(Separator::horizontal().margin(4.0).build(arena, &self.theme));
            let cat_hdr = text(
                arena,
                cat.label(),
                self.theme.colors.text,
                self.theme.type_scale.small,
            );
            nodes.push(cat_hdr);

            for (idx, doc) in COMPONENTS.iter().enumerate() {
                if doc.category == cat {
                    let is_active = self.route == Route::ComponentDetail(doc.id);
                    let item = Button::new(doc.name)
                        .variant(if is_active {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .full_width(true)
                        .on_click(ACT_SELECT_COMPONENT_BASE + idx as u64)
                        .build(arena, &self.theme);
                    nodes.push(item);
                }
            }
        }

        div()
            .col()
            .w(224.0)
            .p(self.theme.space.md)
            .gap(self.theme.space.xs)
            .bg(self.theme.colors.canvas)
            .border(1.0, self.theme.colors.border)
            .scroll_y(SCROLL_SIDEBAR)
            .children(nodes)
            .build(arena)
    }

    fn render_right_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let hdr = text(
            arena,
            "On This Page",
            self.theme.colors.text,
            self.theme.type_scale.small,
        );

        let mut links = vec![hdr];
        match self.route {
            Route::ComponentsIndex => {
                for cat in Category::ALL {
                    let btn = Button::new(cat.label())
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .full_width(true)
                        .on_click(u64::from(cat.action_id()))
                        .build(arena, &self.theme);
                    links.push(btn);
                }
            }
            Route::ComponentDetail(_) => {
                for label in ["Preview", "Usage", "API Reference"] {
                    let lbl = text(
                        arena,
                        label,
                        self.theme.colors.text_muted,
                        self.theme.type_scale.small,
                    );
                    links.push(lbl);
                }
            }
            Route::Docs => {
                for label in ["Overview", "Architecture", "Quick Start"] {
                    let lbl = text(
                        arena,
                        label,
                        self.theme.colors.text_muted,
                        self.theme.type_scale.small,
                    );
                    links.push(lbl);
                }
            }
            Route::Themes => {
                for label in ["Presets", "Color Roles", "Scale Tokens"] {
                    let lbl = text(
                        arena,
                        label,
                        self.theme.colors.text_muted,
                        self.theme.type_scale.small,
                    );
                    links.push(lbl);
                }
            }
        }

        div()
            .col()
            .w(180.0)
            .p(self.theme.space.md)
            .gap(self.theme.space.xs)
            .children(links)
            .build(arena)
    }

    /// Renders a shadcn/ui-inspired `/docs/components` 3-column directory.
    fn render_components_index(&self, arena: &mut UiArena) -> NodeId {
        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Docs", ACT_NAV_DOCS),
            BreadcrumbItem::current("Components"),
        ])
        .build(arena, &self.theme);

        let title = text(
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

            let cat_title = text(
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
                .gap(self.theme.space.sm)
                .children([cat_title, cat_count])
                .build(arena);
            sections.push(cat_row);

            // 3-column grid mirroring ui.shadcn.com/docs/components.
            for triple in cat_items.chunks(3) {
                let mut row_cards = Vec::with_capacity(3);
                for &(idx, doc) in triple {
                    let card_title = text(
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
                        .p(self.theme.space.md)
                        .gap(self.theme.space.xs)
                        .bg(self.theme.colors.surface)
                        .hover_bg(self.theme.colors.elevated)
                        .border(1.0, self.theme.colors.border)
                        .rounded(self.theme.radius.md)
                        .on_click(ACT_SELECT_COMPONENT_BASE + idx as u64)
                        .children([card_title, card_desc])
                        .build(arena);
                    row_cards.push(card);
                }
                for _ in triple.len()..3 {
                    row_cards.push(div().grow(1.0).build(arena));
                }
                let row = div()
                    .row()
                    .gap(self.theme.space.md)
                    .children(row_cards)
                    .build(arena);
                sections.push(row);
            }
        }

        div()
            .col()
            .gap(self.theme.space.md)
            .children(sections)
            .build(arena)
    }

    /// Renders a shadcn/ui-inspired component detail page with `Preview | Code` tabs,
    /// Usage snippet, `DataTable` API Reference, and Prev/Next pagination.
    fn render_component_detail(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let doc = find_by_id(id);
        let current_idx = index_of(id);

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Docs", ACT_NAV_DOCS),
            BreadcrumbItem::link("Components", ACT_NAV_COMPONENTS),
            BreadcrumbItem::current(doc.name),
        ])
        .build(arena, &self.theme);

        let title = text(
            arena,
            doc.name,
            self.theme.colors.text,
            self.theme.type_scale.title,
        );
        let cat_badge = Badge::new(doc.category.label())
            .tone(BadgeTone::Neutral)
            .build(arena, &self.theme);
        let title_row = div()
            .row()
            .gap(self.theme.space.sm)
            .children([title, cat_badge])
            .build(arena);

        let summary = text(
            arena,
            doc.summary,
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );

        let mut children = vec![crumb, title_row, summary];

        // shadcn/ui-style Preview | Code segmented switcher.
        let active_tab_idx = match self.detail_tab {
            DetailTab::Preview => 0,
            DetailTab::Code => 1,
        };
        let stage_tabs = Tabs::new(
            [
                ("Preview", ACT_DETAIL_TAB_PREVIEW),
                ("Code", ACT_DETAIL_TAB_CODE),
            ],
            active_tab_idx,
        )
        .size(ControlSize::Sm)
        .build(arena, &self.theme);
        children.push(stage_tabs);

        match self.detail_tab {
            DetailTab::Preview => {
                if doc.supports_control_matrix {
                    let sm = Button::new("Sm")
                        .variant(if self.preview.size == ControlSize::Sm {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_SM)
                        .build(arena, &self.theme);
                    let md = Button::new("Md")
                        .variant(if self.preview.size == ControlSize::Md {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_MD)
                        .build(arena, &self.theme);
                    let lg = Button::new("Lg")
                        .variant(if self.preview.size == ControlSize::Lg {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_LG)
                        .build(arena, &self.theme);

                    let sep = Separator::vertical()
                        .length(20.0)
                        .margin(4.0)
                        .build(arena, &self.theme);

                    let st_def = Button::new("Default")
                        .variant(
                            if !self.preview.control_state.focused
                                && !self.preview.control_state.disabled
                                && !self.preview.input_invalid
                            {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            },
                        )
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_DEFAULT)
                        .build(arena, &self.theme);
                    let st_foc = Button::new("Focused")
                        .variant(if self.preview.control_state.focused {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_FOCUSED)
                        .build(arena, &self.theme);
                    let st_dis = Button::new("Disabled")
                        .variant(if self.preview.control_state.disabled {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_DISABLED)
                        .build(arena, &self.theme);
                    let st_inv = Button::new("Invalid")
                        .variant(if self.preview.input_invalid {
                            ButtonVariant::Danger
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_INVALID)
                        .build(arena, &self.theme);

                    let controls_row = div()
                        .row()
                        .gap(self.theme.space.xs)
                        .children([sm, md, lg, sep, st_def, st_foc, st_dis, st_inv])
                        .build(arena);
                    children.push(controls_row);
                }

                let preview_body = build_preview(arena, &self.theme, id, &self.preview);
                let stage = div()
                    .col()
                    .p(self.theme.space.xl)
                    .bg(self.theme.colors.surface)
                    .border(1.0, self.theme.colors.border)
                    .rounded(self.theme.radius.lg)
                    .child(preview_body)
                    .build(arena);
                children.push(stage);
            }
            DetailTab::Code => {
                let code_body = text(
                    arena,
                    doc.code_example,
                    self.theme.colors.text,
                    self.theme.type_scale.small,
                );
                let code_card = div()
                    .col()
                    .p(self.theme.space.lg)
                    .bg(self.theme.colors.elevated)
                    .border(1.0, self.theme.colors.border)
                    .rounded(self.theme.radius.lg)
                    .child(code_body)
                    .build(arena);
                children.push(code_card);
            }
        }

        children.push(Separator::horizontal().margin(4.0).build(arena, &self.theme));

        // Usage section (like shadcn/ui Usage block).
        let usage_hdr = text(
            arena,
            "Usage",
            self.theme.colors.text,
            self.theme.type_scale.heading,
        );
        let import_txt = text(
            arena,
            doc.import_path,
            self.theme.colors.text_secondary,
            self.theme.type_scale.small,
        );
        let import_box = div()
            .col()
            .p(self.theme.space.md)
            .bg(self.theme.colors.elevated)
            .border(1.0, self.theme.colors.border)
            .rounded(self.theme.radius.md)
            .child(import_txt)
            .build(arena);
        children.extend([usage_hdr, import_box]);

        // API Reference rendered with DataTable.
        let props_hdr = text(
            arena,
            "API Reference",
            self.theme.colors.text,
            self.theme.type_scale.heading,
        );
        let prop_rows: Vec<TableRow<'_>> = doc
            .props
            .iter()
            .map(|&(name, ty, desc)| TableRow::new([name, ty, desc]))
            .collect();
        let props_table = DataTable::new(
            [
                TableColumn::new("Prop / Method").width(160.0),
                TableColumn::new("Type").width(180.0),
                TableColumn::new("Description"),
            ],
            prop_rows,
        )
        .build(arena, &self.theme);
        children.extend([props_hdr, props_table]);

        children.push(Separator::horizontal().margin(4.0).build(arena, &self.theme));

        // Bottom Prev / Next component pagination (shadcn/ui signature footer).
        let mut pager_children = Vec::new();
        if current_idx > 0 {
            let prev = &COMPONENTS[current_idx - 1];
            let prev_btn = Button::new(format!("<- {}", prev.name))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_SELECT_COMPONENT_BASE + (current_idx - 1) as u64)
                .build(arena, &self.theme);
            pager_children.push(prev_btn);
        }
        pager_children.push(div().grow(1.0).build(arena));
        if current_idx + 1 < COMPONENTS.len() {
            let next = &COMPONENTS[current_idx + 1];
            let next_btn = Button::new(format!("{} ->", next.name))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_SELECT_COMPONENT_BASE + (current_idx + 1) as u64)
                .build(arena, &self.theme);
            pager_children.push(next_btn);
        }
        let pager = div().row().children(pager_children).build(arena);
        children.push(pager);

        div()
            .col()
            .gap(self.theme.space.md)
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
            ACT_NAV_DOCS => self.navigate_to(Route::Docs),
            ACT_NAV_COMPONENTS => self.navigate_to(Route::ComponentsIndex),
            ACT_NAV_THEMES => self.navigate_to(Route::Themes),
            ACT_DETAIL_TAB_PREVIEW => self.detail_tab = DetailTab::Preview,
            ACT_DETAIL_TAB_CODE => self.detail_tab = DetailTab::Code,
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
                self.preview.select_open = false;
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
        let left_sidebar = self.render_left_sidebar(arena);
        let right_sidebar = self.render_right_sidebar(arena);

        let main_content = match self.route {
            Route::Docs => self.render_docs_intro(arena),
            Route::ComponentsIndex => self.render_components_index(arena),
            Route::ComponentDetail(id) => self.render_component_detail(arena, id),
            Route::Themes => self.render_themes_page(arena),
        };
        let main_scroll = div()
            .col()
            .grow(1.0)
            .p(self.theme.space.xl)
            .scroll_y(SCROLL_MAIN)
            .child(main_content)
            .build(arena);

        let columns = div()
            .row()
            .grow(1.0)
            .children([left_sidebar, main_scroll, right_sidebar])
            .build(arena);

        let mut root_children = vec![navbar, columns];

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
            let body = text(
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
                .child(body)
                .footer_actions([cancel, confirm])
                .build(arena, &self.theme);
            root_children.push(modal);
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
    let mut initial = Route::ComponentsIndex;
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
    fn parse_hash_should_resolve_component_detail_and_fallback_to_index() {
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
        assert_eq!(DocsApp::parse_hash(""), Route::ComponentsIndex);
    }

    #[test]
    fn docs_app_should_render_all_28_component_pages_and_code_tabs_without_panic() {
        let mut app = DocsApp::default();
        let mut arena = UiArena::default();
        for (idx, doc) in COMPONENTS.iter().enumerate() {
            app.on_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
            assert_eq!(app.route, Route::ComponentDetail(doc.id));
            arena.clear();
            let theme = *app.theme();
            let _preview_root = app.view(&mut arena, &theme);

            app.on_action(ACT_DETAIL_TAB_CODE);
            arena.clear();
            let _code_root = app.view(&mut arena, &theme);
        }
    }
}
