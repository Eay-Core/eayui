//! Shared navigation chrome: sidebars, code blocks, and command palette items (top bar lives in `navbar.rs`).

use crate::catalog::COMPONENTS;
use crate::{ACT_COPY_CODE, ACT_PALETTE_ITEM_BASE, DocsApp};
use eayui_components::{Button, ButtonVariant, CommandItem, ControlSize, Separator};
use eayui_core::{NodeId, UiArena, div, text_medium, text_mono, text_no_wrap};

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
}
