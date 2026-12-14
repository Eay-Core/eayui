//! Shared navigation chrome: top navbar, left/right sidebars, code blocks, and command palette items.

use crate::catalog::{COMPONENTS, Category};
use crate::{
    ACT_COPY_CODE, ACT_CYCLE_THEME, ACT_NAV_BENCHMARKS, ACT_NAV_BLOCKS, ACT_NAV_CHARTS,
    ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME, ACT_NAV_MOTION, ACT_NAV_THEMES,
    ACT_NAV_TYPESET, ACT_OPEN_GITHUB, ACT_OPEN_PALETTE, ACT_PALETTE_ITEM_BASE,
    ACT_SELECT_COMPONENT_BASE, ACT_SIDEBAR_SECTION_BASE, DocsApp, Route, SCROLL_SIDEBAR,
};
use eayui_components::{
    Button, ButtonVariant, CommandItem, ControlSize, Icon, IconKind, Image, Separator,
};
use eayui_core::{
    ActionId, EayTheme, ImageId, NodeId, UiArena, decode_rgba8, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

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

        let lang = if title.ends_with(".toml") {
            Some("toml")
        } else if title.contains("Terminal") || title.ends_with(".sh") {
            Some("bash")
        } else {
            Some("rust")
        };
        let font = t.type_scale.small;
        let line_h = (font * 1.38).ceil();
        let line_nodes: Vec<NodeId> = eayui_components::highlight_code(code, lang)
            .into_iter()
            .enumerate()
            .map(|(idx, spans)| {
                let tokens =
                    eayui_components::render_code_line_nodes(arena, t, &spans, font, None, 0.0);
                let code_row = div()
                    .row()
                    .grow(1.0)
                    .basis_0()
                    .min_w(0.0)
                    .pl(if show_line_numbers { 10.0 } else { 0.0 })
                    .items_center()
                    .clip()
                    .children(tokens)
                    .build(arena);
                if show_line_numbers {
                    let num_raw = text_mono(
                        arena,
                        format!("{}", idx + 1),
                        c.text_muted,
                        t.type_scale.caption,
                    );
                    let num_lbl = text_no_wrap(arena, num_raw);
                    let num = div()
                        .row()
                        .w(28.0)
                        .shrink_0()
                        .pr(8.0)
                        .justify_end()
                        .items_center()
                        .child(num_lbl)
                        .build(arena);
                    let sep = div()
                        .w(1.0)
                        .h(line_h)
                        .shrink_0()
                        .bg(c.border.with_alpha(0.55))
                        .build(arena);
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .py(1.0)
                        .children([num, sep, code_row])
                        .build(arena)
                } else {
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .py(1.0)
                        .child(code_row)
                        .build(arena)
                }
            })
            .collect();

        let body = div()
            .col()
            .w_full()
            .py(t.space.sm)
            .px(t.space.sm)
            .bg(c.canvas)
            .clip()
            .children(line_nodes)
            .build(arena);

        div()
            .col()
            .w_full()
            .bg(c.canvas)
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
                "AI Components",
                ACT_PALETTE_ITEM_BASE + COMPONENTS.len() as u64 + 4,
            )
            .detail("Agent thread patterns composed from eayui widgets")
            .shortcut("/ai"),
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
        let t = &self.theme;
        let c = &t.colors;
        let vw = arena.viewport_width;
        let is_tight = vw < 1060.0;
        let is_narrow = vw < 840.0;

        let brand_mark = brand_mark(arena, t, 22.0);
        let brand_word = text_semibold(arena, "eayui", c.text, 15.0);
        let brand_word = text_no_wrap(arena, brand_word);
        let brand = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(8.0)
            .px(6.0)
            .py(4.0)
            .rounded(t.radius.md)
            .hover_bg(c.hover)
            .on_click(ACT_NAV_HOME)
            .children([brand_mark, brand_word])
            .build(arena);

        let nav_div = div().w(1.0).h(16.0).shrink_0().bg(c.border).build(arena);
        let link_px = if is_tight { 7.0 } else { 10.0 };
        let nav_link = |arena: &mut UiArena, label: &str, active: bool, action: ActionId| {
            let lbl = if active {
                text_medium(arena, label, c.text, 13.0)
            } else {
                text(arena, label, c.text_muted, 13.0)
            };
            let lbl = text_no_wrap(arena, lbl);
            let mut item = div()
                .row()
                .shrink_0()
                .items_center()
                .px(link_px)
                .py(5.0)
                .rounded(t.radius.md)
                .hover_bg(c.hover)
                .on_click(action)
                .child(lbl);
            if active {
                item = item.bg(c.elevated);
            }
            item.build(arena)
        };

        let in_comp = matches!(
            self.route,
            Route::ComponentsIndex | Route::ComponentDetail(_)
        );
        let mut nav_items = vec![
            nav_link(arena, "Docs", self.route == Route::Docs, ACT_NAV_DOCS),
            nav_link(arena, "Components", in_comp, ACT_NAV_COMPONENTS),
            nav_link(arena, "Blocks", self.route == Route::Blocks, ACT_NAV_BLOCKS),
            nav_link(arena, "Charts", self.route == Route::Charts, ACT_NAV_CHARTS),
            nav_link(arena, "Themes", self.route == Route::Themes, ACT_NAV_THEMES),
        ];
        if !is_narrow {
            nav_items.insert(
                4,
                nav_link(
                    arena,
                    "Typeset",
                    self.route == Route::Typeset,
                    ACT_NAV_TYPESET,
                ),
            );
            nav_items.insert(
                5,
                nav_link(arena, "Motion", self.route == Route::Motion, ACT_NAV_MOTION),
            );
            nav_items.push(nav_link(
                arena,
                "Benchmarks",
                self.route == Route::Benchmarks,
                ACT_NAV_BENCHMARKS,
            ));
        }
        let nav_strip = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(if is_tight { 2.0 } else { 4.0 })
            .children(nav_items)
            .build(arena);
        let left = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(if is_tight { 8.0 } else { 12.0 })
            .children([brand, nav_div, nav_strip])
            .build(arena);

        let search_icon = Icon::new(IconKind::Search)
            .size(13.0)
            .color(c.text_muted)
            .build(arena, t);
        let cmd_icon = Icon::new(IconKind::Command)
            .size(10.0)
            .color(c.text_muted)
            .build(arena, t);
        let k_txt = text_mono(arena, "K", c.text_muted, 10.5);
        let k_txt = text_no_wrap(arena, k_txt);
        let kbd_cap = div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .gap(1.5)
            .px(4.5)
            .py(1.5)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(4.0)
            .children([cmd_icon, k_txt])
            .build(arena);

        let mut search_parts = vec![search_icon];
        if vw >= 1120.0 {
            let lbl = text(arena, "Search...", c.text_muted, 12.5);
            search_parts.push(text_no_wrap(arena, lbl));
        }
        search_parts.push(kbd_cap);

        let search_btn = div()
            .row()
            .items_center()
            .shrink_0()
            .h(30.0)
            .gap(7.0)
            .px(9.0)
            .bg(c.canvas)
            .hover_bg(c.hover)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .on_click(ACT_OPEN_PALETTE)
            .children(search_parts)
            .build(arena);
        let right_div = div().w(1.0).h(16.0).shrink_0().bg(c.border).build(arena);
        let gh_icon = Icon::new(IconKind::GitHub)
            .size(15.0)
            .color(c.text_secondary)
            .build(arena, t);
        let github_btn = div()
            .row()
            .w(30.0)
            .h(30.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .hover_bg(c.hover)
            .on_click(ACT_OPEN_GITHUB)
            .child(gh_icon)
            .build(arena);
        let theme_icon = Icon::new(if self.theme_studio.mode.is_dark() {
            IconKind::Moon
        } else {
            IconKind::Sun
        })
        .size(14.0)
        .color(c.text_secondary)
        .build(arena, t);
        let theme_btn = div()
            .row()
            .w(30.0)
            .h(30.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .hover_bg(c.hover)
            .on_click(ACT_CYCLE_THEME)
            .child(theme_icon)
            .build(arena);
        let right = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(6.0)
            .children([search_btn, right_div, github_btn, theme_btn])
            .build(arena);

        let nav_px = if is_tight { t.space.md } else { t.space.xl };
        let inner = div()
            .row()
            .w_full()
            .max_w(1440.0)
            .items_center()
            .justify_between()
            .gap(12.0)
            .px(nav_px)
            .children([left, right])
            .build(arena);
        div()
            .row()
            .w_full()
            .h(56.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .bg(c.surface)
            .border(1.0, c.border)
            .child(inner)
            .build(arena)
    }

    /// Renders the left documentation sidebar with collapsible category groups.
    pub(crate) fn render_left_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        // Left-aligned seamless sidebar link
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
            .size(12.0)
            .color(c.text_muted)
            .build(arena, t);
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(6.0)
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
                    &format!("All Components ({})", COMPONENTS.len()),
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
                    "Motion & Transitions",
                    self.route == Route::Motion,
                    ACT_NAV_MOTION,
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

        let ai_sec_idx = Category::ALL.len() + 1;
        let ai_open = self.sidebar_sections_open[ai_sec_idx] || self.route == Route::Ai;
        nodes.push(section_header(
            arena,
            "AI Components",
            ai_open,
            ACT_SIDEBAR_SECTION_BASE + ai_sec_idx as u64,
        ));
        if let Some(ai_box) = arena.collapsible_box(
            0xD0C5_5EC0_0000_0000 + ai_sec_idx as u64,
            ai_open,
            |arena| self.render_ai_sidebar_links(arena),
        ) {
            nodes.push(ai_box);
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
            .w(236.0)
            .min_w(236.0)
            .max_w(236.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .px(12.0)
            .py(t.space.lg)
            .gap(2.0)
            .bg(c.canvas)
            .scroll_y(SCROLL_SIDEBAR)
            .children(nodes)
            .build(arena)
    }
}

/// Registry key for the bundled eayui brand mark texture.
const BRAND_MARK: ImageId = ImageId(0xEA1B_0001);

/// The eayui brand mark (rounded app icon), decoded once into the arena's image registry.
fn brand_mark(arena: &mut UiArena, theme: &EayTheme, size: f32) -> NodeId {
    arena.images.ensure_with(BRAND_MARK, || {
        decode_rgba8(include_bytes!("../../../assets/brand/eayui-256.png"))
            .expect("bundled brand PNG decodes")
    });
    Image::new(BRAND_MARK)
        .size(size, size)
        .bordered(false)
        .build(arena, theme)
}
