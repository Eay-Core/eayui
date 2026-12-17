//! Shared navigation chrome: top navbar, left/right sidebars, code blocks, and command palette items.

use crate::catalog::COMPONENTS;
use crate::changelog::parser::WORKSPACE_VERSION;
use crate::{
    ACT_COPY_CODE, ACT_CYCLE_THEME, ACT_NAV_BENCHMARKS, ACT_NAV_BLOCKS, ACT_NAV_CHANGELOG,
    ACT_NAV_CHARTS, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME, ACT_NAV_ICONS, ACT_NAV_MOTION,
    ACT_NAV_THEMES, ACT_NAV_TYPESET, ACT_OPEN_GITHUB, ACT_OPEN_PALETTE, ACT_PALETTE_ITEM_BASE,
    DocsApp, Route,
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
        let extra_base = ACT_PALETTE_ITEM_BASE + COMPONENTS.len() as u64;
        items.push(
            CommandItem::new("Components Directory", extra_base)
                .detail("Browse all 141 eayui-components")
                .shortcut("/docs/components"),
        );
        items.push(
            CommandItem::new("Icons Gallery", extra_base + 5)
                .detail("Search 1,064 GPU SDF icons across 47 categories")
                .shortcut("/icons"),
        );
        items.push(
            CommandItem::new("UI Blocks", extra_base + 6)
                .detail("13 full-page SaaS, AI & workspace templates")
                .shortcut("/blocks"),
        );
        items.push(
            CommandItem::new("Charts Gallery", extra_base + 7)
                .detail("GPU-accelerated area, bar, line, pie & radar charts")
                .shortcut("/charts"),
        );
        items.push(
            CommandItem::new("Theme Studio", extra_base + 8)
                .detail("Live colour palettes, radius tokens & WCAG audit")
                .shortcut("/themes"),
        );
        items.push(
            CommandItem::new("Motion & Transitions", extra_base + 9)
                .detail("120 FPS springs, choreography & reduced-motion")
                .shortcut("/motion"),
        );
        items.push(
            CommandItem::new("Typeset Docs & Builder", extra_base + 2)
                .detail("Pure Rust typographic rhythm & Markdown builder")
                .shortcut("/typeset"),
        );
        items.push(
            CommandItem::new("GPU Stress Benchmarks", extra_base + 3)
                .detail("10K VirtualList, 500 SDF Cards & Spring Storm")
                .shortcut("/benchmarks"),
        );
        items.push(
            CommandItem::new("AI Components", extra_base + 4)
                .detail("Agent thread patterns composed from eayui widgets")
                .shortcut("/ai"),
        );
        items.push(
            CommandItem::new("Changelog & Releases", extra_base + 10)
                .detail("Latest v0.17.0 release notes, crates.io packages & version history")
                .shortcut("/changelog"),
        );
        items.push(
            CommandItem::new("Open on crates.io", extra_base + 11)
                .detail("View published eayui crate registry page on crates.io")
                .shortcut("crates.io"),
        );
        items.push(
            CommandItem::new("Switch Theme Preset", extra_base + 1)
                .detail("Toggle Dark / Light theme mode")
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

        let cl_active = self.route == Route::Changelog;
        let ver_txt = text_mono(
            arena,
            format!("v{WORKSPACE_VERSION}"),
            if cl_active { c.accent } else { c.text_muted },
            11.0,
        );
        let ver_txt = text_no_wrap(arena, ver_txt);
        let version_pill = div()
            .row()
            .shrink_0()
            .items_center()
            .px(7.0)
            .py(2.5)
            .bg(if cl_active {
                c.accent.with_alpha(0.14)
            } else {
                c.canvas
            })
            .hover_bg(c.hover)
            .border(
                1.0,
                if cl_active {
                    c.accent.with_alpha(0.55)
                } else {
                    c.border
                },
            )
            .rounded(99.0)
            .on_click(ACT_NAV_CHANGELOG)
            .child(ver_txt)
            .build(arena);

        let brand_cluster = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(6.0)
            .children([brand, version_pill])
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
            nav_link(arena, "Icons", self.route == Route::Icons, ACT_NAV_ICONS),
            nav_link(arena, "Themes", self.route == Route::Themes, ACT_NAV_THEMES),
        ];
        if !is_narrow {
            nav_items.insert(
                5,
                nav_link(
                    arena,
                    "Typeset",
                    self.route == Route::Typeset,
                    ACT_NAV_TYPESET,
                ),
            );
            nav_items.insert(
                6,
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
            .children([brand_cluster, nav_div, nav_strip])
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
