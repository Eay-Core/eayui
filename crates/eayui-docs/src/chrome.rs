//! Shared navigation chrome: top navbar, left/right sidebars, code blocks, and command palette items.

use crate::catalog::{COMPONENTS, Category};
use crate::{
    ACT_COPY_CODE, ACT_CYCLE_THEME, ACT_NAV_BENCHMARKS, ACT_NAV_BLOCKS, ACT_NAV_CHARTS,
    ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME, ACT_NAV_THEMES, ACT_NAV_TYPESET,
    ACT_OPEN_PALETTE, ACT_PALETTE_ITEM_BASE, ACT_SELECT_COMPONENT_BASE, ACT_SIDEBAR_SECTION_BASE,
    ACT_TOC_SECTION_BASE, DocsApp, Route, SCROLL_SIDEBAR,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, CommandItem, ControlSize, Icon, IconKind, Separator,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

impl DocsApp {
    /// Renders a uniform, line-numbered code block with a header bar and Copy button.
    pub(crate) fn render_code_block(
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

    pub(crate) fn palette_items(&self) -> Vec<CommandItem<'static>> {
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
            .detail("Browse all 105 eayui-components")
            .shortcut("/docs/components"),
        );
        items.push(
            CommandItem::new(
                "Typeset Docs & Builder",
                ACT_PALETTE_ITEM_BASE + COMPONENTS.len() as u64 + 2,
            )
            .detail("Pure Rust typographic rhythm & Markdown builder")
            .shortcut("/typeset"),
        );
        items.push(
            CommandItem::new(
                "GPU Stress Benchmarks",
                ACT_PALETTE_ITEM_BASE + COMPONENTS.len() as u64 + 3,
            )
            .detail("10K VirtualList, 500 SDF Cards & Spring Storm")
            .shortcut("/benchmarks"),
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

    pub(crate) fn render_navbar(&self, arena: &mut UiArena) -> NodeId {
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
        let nav_blocks = Button::new("Blocks")
            .variant(if self.route == Route::Blocks {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_BLOCKS)
            .build(arena, &self.theme);
        let nav_charts = Button::new("Charts")
            .variant(if self.route == Route::Charts {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_CHARTS)
            .build(arena, &self.theme);
        let nav_typeset = Button::new("Typeset")
            .variant(if self.route == Route::Typeset {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_TYPESET)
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
        let nav_bench = Button::new("Benchmarks")
            .variant(if self.route == Route::Benchmarks {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_BENCHMARKS)
            .build(arena, &self.theme);

        let vw = arena.viewport_width;
        let is_compact = vw < 960.0;
        let is_narrow = vw < 760.0;
        let nav_gap = if is_compact { 4.0 } else { self.theme.space.sm };

        let mut left_items = vec![brand];
        if !is_compact {
            left_items.push(badge);
        }
        left_items.extend([
            nav_docs,
            nav_comp,
            nav_blocks,
            nav_charts,
            nav_typeset,
            nav_themes,
            nav_bench,
        ]);
        let left = div()
            .row()
            .wrap()
            .items_center()
            .gap(nav_gap)
            .children(left_items)
            .build(arena);

        let search_label = if is_narrow {
            "⌘K"
        } else if vw < 1120.0 {
            "Search  ⌘K"
        } else {
            "Search documentation...   ⌘K"
        };
        let search_btn = Button::new(search_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_OPEN_PALETTE)
            .build(arena, &self.theme);
        let theme_btn = Button::new(self.theme_studio.mode.label())
            .leading_icon(if self.theme_studio.mode.is_dark() {
                IconKind::Moon
            } else {
                IconKind::Sun
            })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_CYCLE_THEME)
            .build(arena, &self.theme);
        let right = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(nav_gap)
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
            .max_w(1440.0)
            .items_center()
            .justify_between()
            .gap(nav_gap)
            .px(nav_px)
            .children([left, right])
            .build(arena);

        div()
            .row()
            .w_full()
            .min_h(56.0)
            .py(6.0)
            .items_center()
            .justify_center()
            .bg(self.theme.colors.surface)
            .border(1.0, self.theme.colors.border)
            .child(inner)
            .build(arena)
    }

    /// Renders the `v3.shadcn.com`-inspired Landing Page (`/`) with bold Inter typography
    pub(crate) fn render_left_sidebar(&self, arena: &mut UiArena) -> NodeId {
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

        let section_header = |arena: &mut UiArena, label: &str, open: bool, action: ActionId| {
            let title = text_semibold(arena, label, c.text, t.type_scale.small);
            let chev = Icon::new(if open {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            })
            .size(11.0)
            .color(c.text_muted)
            .build(arena, t);
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(t.space.sm)
                .py(6.0)
                .rounded(t.radius.sm)
                .hover_bg(c.elevated)
                .on_click(action)
                .children([title, chev])
                .build(arena)
        };

        let gs_open = self.sidebar_sections_open[0];
        nodes.push(section_header(
            arena,
            "Getting Started",
            gs_open,
            ACT_SIDEBAR_SECTION_BASE,
        ));
        if let Some(gs_box) = arena.collapsible_box(0xD0C5_5EC0_0000_0000, gs_open, |arena| {
            let items = [
                sidebar_link(arena, "Overview", self.route == Route::Home, ACT_NAV_HOME),
                sidebar_link(
                    arena,
                    "Introduction",
                    self.route == Route::Docs,
                    ACT_NAV_DOCS,
                ),
                sidebar_link(
                    arena,
                    "All Components (105)",
                    self.route == Route::ComponentsIndex,
                    ACT_NAV_COMPONENTS,
                ),
                sidebar_link(
                    arena,
                    "Typeset",
                    self.route == Route::Typeset,
                    ACT_NAV_TYPESET,
                ),
                sidebar_link(
                    arena,
                    "Theming",
                    self.route == Route::Themes,
                    ACT_NAV_THEMES,
                ),
                sidebar_link(
                    arena,
                    "Benchmarks",
                    self.route == Route::Benchmarks,
                    ACT_NAV_BENCHMARKS,
                ),
            ];
            div().col().w_full().gap(2.0).children(items).build(arena)
        }) {
            nodes.push(gs_box);
        }

        for (cat_idx, cat) in Category::ALL.into_iter().enumerate() {
            let sec_idx = cat_idx + 1;
            let is_open = self.sidebar_sections_open[sec_idx];
            nodes.push(section_header(
                arena,
                cat.label(),
                is_open,
                ACT_SIDEBAR_SECTION_BASE + sec_idx as u64,
            ));

            if let Some(cat_box) =
                arena.collapsible_box(0xD0C5_5EC0_0000_0000 + sec_idx as u64, is_open, |arena| {
                    let mut cat_items = Vec::new();
                    for (idx, doc) in COMPONENTS.iter().enumerate() {
                        if doc.category == cat {
                            let is_active = self.route == Route::ComponentDetail(doc.id);
                            cat_items.push(sidebar_link(
                                arena,
                                doc.name,
                                is_active,
                                ACT_SELECT_COMPONENT_BASE + idx as u64,
                            ));
                        }
                    }
                    div()
                        .col()
                        .w_full()
                        .gap(2.0)
                        .children(cat_items)
                        .build(arena)
                })
            {
                nodes.push(cat_box);
            }
        }

        div()
            .col()
            .w(232.0)
            .min_w(232.0)
            .max_w(232.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .px(t.space.sm)
            .py(t.space.lg)
            .gap(2.0)
            .bg(c.canvas)
            .scroll_y(SCROLL_SIDEBAR)
            .children(nodes)
            .build(arena)
    }

    pub(crate) fn render_right_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "On This Page", c.text, t.type_scale.caption);

        let entries = self.current_toc_entries();
        let keys: Vec<u64> = entries.iter().map(|&(_, k)| k).collect();
        let active_idx = arena.active_anchor(self.current_main_scroll_id(), &keys);

        let mut links = Vec::with_capacity(entries.len() + 1);
        links.push(div().row().w_full().py(4.0).px(6.0).child(hdr).build(arena));

        for (idx, &(label, _)) in entries.iter().enumerate() {
            let is_active = idx == active_idx;
            let rail = div()
                .w(2.0)
                .min_w(2.0)
                .h(16.0)
                .shrink_0()
                .rounded(1.0)
                .bg(if is_active { c.text } else { c.border })
                .build(arena);
            let txt = if is_active {
                text_medium(arena, label, c.text, t.type_scale.caption)
            } else {
                text(arena, label, c.text_muted, t.type_scale.caption)
            };
            let item = div()
                .row()
                .w_full()
                .items_center()
                .gap(t.space.sm)
                .px(6.0)
                .py(5.0)
                .rounded(t.radius.sm)
                .hover_bg(c.elevated)
                .on_click(ACT_TOC_SECTION_BASE + idx as u64)
                .children([rail, txt])
                .build(arena);
            links.push(item);
        }

        // Promo card matching ui.shadcn.com right rail
        let promo_title = text_semibold(arena, "Pure Rust GPU UI", c.text, t.type_scale.small);
        let promo_desc = text(
            arena,
            "Zero WebView. 120 FPS instanced SDF rendering across macOS, Windows, Linux & WASM.",
            c.text_muted,
            t.type_scale.caption,
        );
        let promo_cta = Button::new("Explore Themes")
            .variant(ButtonVariant::Secondary)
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

        let toc_col = div().col().w_full().gap(2.0).children(links).build(arena);

        div()
            .col()
            .w(208.0)
            .min_w(208.0)
            .max_w(208.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .clip()
            .px(t.space.md)
            .py(t.space.lg)
            .gap(t.space.lg)
            .children([toc_col, promo_card])
            .build(arena)
    }
}
