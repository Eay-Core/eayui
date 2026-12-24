//! Top hero, breadcrumb, Prev/Next navigation, syntax pill switcher, and live stage
//! composition for the `/blocks` explorer detail page.

use crate::blocks::catalog::{BLOCKS, BlockEntry, find_block_by_index};
use crate::code_syntax::CodeSyntax;
use crate::{ANCHOR_BLK_PREVIEW, DocsApp};
use eayui_components::{Badge, BadgeTone, Icon, IconKind};
use eayui_core::{
    CursorStyle, NodeId, UiArena, div, text, text_bold, text_medium, text_mono, text_no_wrap,
};

pub(crate) use super::sections::install_copy_payload;

impl DocsApp {
    /// Renders the center column of `/blocks`: either the dedicated Single Block Detail Page
    /// or the filterable `All blocks` card directory.
    pub(crate) fn render_blocks_main_content(&self, arena: &mut UiArena, avail_w: f32) -> NodeId {
        if let Some(idx) = self.blocks.selected_block {
            let entry = find_block_by_index(idx).unwrap_or(&BLOCKS[0]);
            self.render_block_detail_content(arena, entry, avail_w)
        } else {
            self.render_all_blocks_overview(arena, avail_w)
        }
    }

    fn render_block_detail_content(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
        avail_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let max_stage_w = (avail_w - 34.0).max(300.0);

        // 1. Breadcrumb + Sidebar Reopen + Prev/Next circular arrows
        let mut crumb_kids: Vec<NodeId> = Vec::new();
        if !self.blocks.sidebar_open && arena.viewport_width >= 820.0 {
            let reopen = div()
                .row()
                .w(28.0)
                .h(28.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(t.radius.sm)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::ExplorerBlockMsg::BlocksToggleSidebar,
                ))
                .child(
                    Icon::new(IconKind::PanelLeftOpen)
                        .size(14.0)
                        .color(c.text_muted)
                        .build(arena, t),
                )
                .build(arena);
            crumb_kids.push(reopen);
        }
        let b_lbl = text(arena, "Blocks", c.text_muted, 12.0);
        let b_link = div()
            .row()
            .px(4.0)
            .py(2.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksShowAll,
            ))
            .child(text_no_wrap(arena, b_lbl))
            .build(arena);
        let sep1 = text(arena, "/", c.text_muted, 12.0);
        let cat_lbl = text(arena, entry.category.label(), c.text_muted, 12.0);
        crumb_kids.extend([b_link, sep1, text_no_wrap(arena, cat_lbl)]);
        if let Some(sub) = entry.subgroup {
            let sep_sub = text(arena, "/", c.text_muted, 12.0);
            let sub_lbl = text(arena, sub, c.text_muted, 12.0);
            crumb_kids.extend([sep_sub, text_no_wrap(arena, sub_lbl)]);
        }
        let sep2 = text(arena, "/", c.text_muted, 12.0);
        let slug_badge = Badge::new(entry.slug)
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        crumb_kids.extend([sep2, slug_badge]);

        let crumbs = div()
            .row()
            .wrap()
            .items_center()
            .gap(6.0)
            .children(crumb_kids)
            .build(arena);

        let nav_arrow = |arena: &mut UiArena, ic: IconKind, act: crate::Msg| -> NodeId {
            div()
                .row()
                .w(30.0)
                .h(30.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(t.radius.full)
                .bg(c.surface)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(act)
                .child(Icon::new(ic).size(14.0).color(c.text_muted).build(arena, t))
                .build(arena)
        };
        let prev_next = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                nav_arrow(
                    arena,
                    IconKind::ChevronLeft,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksPrev,
                    )),
                ),
                nav_arrow(
                    arena,
                    IconKind::ChevronRight,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksNext,
                    )),
                ),
            ])
            .build(arena);

        let top_meta = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .child(crumbs)
            .children((arena.viewport_width >= 820.0).then_some(prev_next))
            .build(arena);

        // 2. Hero Title & Description
        let title_col = div()
            .col()
            .w_full()
            .gap(8.0)
            .children([
                text_bold(arena, entry.title, c.text, 30.0),
                div()
                    .max_w(700.0)
                    .child(text(arena, entry.summary, c.text_muted, 14.5))
                    .build(arena),
            ])
            .build(arena);

        // 3. Syntax Pill Switcher (`ui! Macro` | `Builder API`) + Engine pill
        let is_ui = self.code_syntax == CodeSyntax::UiMacro;
        let syntax_pill =
            |arena: &mut UiArena, ic: IconKind, lbl: &str, active: bool, act: crate::Msg| {
                let icon = Icon::new(ic)
                    .size(13.0)
                    .color(if active { c.text } else { c.text_muted })
                    .build(arena, t);
                let txt = text_medium(arena, lbl, if active { c.text } else { c.text_muted }, 12.0);
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .gap(6.0)
                    .px(12.0)
                    .py(5.0)
                    .rounded(t.radius.full)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .border(
                        if active { 1.0 } else { 0.0 },
                        if active {
                            c.border_strong
                        } else {
                            c.canvas.with_alpha(0.0)
                        },
                    )
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act)
                    .children([icon, text_no_wrap(arena, txt)])
                    .build(arena)
            };
        let syntax_strip = div()
            .row()
            .items_center()
            .gap(2.0)
            .p(3.0)
            .rounded(t.radius.full)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([
                syntax_pill(
                    arena,
                    IconKind::Sparkles,
                    "ui! Macro",
                    is_ui,
                    crate::Msg::Page(crate::PageMsg::Detail(
                        crate::page_msg::DetailPageMsg::CodeSyntaxUi,
                    )),
                ),
                syntax_pill(
                    arena,
                    IconKind::Code,
                    "Builder API",
                    !is_ui,
                    crate::Msg::Page(crate::PageMsg::Detail(
                        crate::page_msg::DetailPageMsg::CodeSyntaxBuilder,
                    )),
                ),
            ])
            .build(arena);

        let engine_txt = text_mono(arena, crate::stats::engine_label(), c.text_secondary, 11.5);
        let engine_pill = div()
            .row()
            .items_center()
            .gap(6.0)
            .px(11.0)
            .py(6.0)
            .rounded(t.radius.full)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([
                Icon::new(IconKind::Layers)
                    .size(13.0)
                    .color(c.accent)
                    .build(arena, t),
                text_no_wrap(arena, engine_txt),
            ])
            .build(arena);

        let bar_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([syntax_strip, engine_pill])
            .build(arena);

        // 4. Preview / Code Live Stage (anchored for TOC)
        let block_stage = self.render_block_by_index(arena, entry.index, max_stage_w, 0);
        let preview_sec = div()
            .col()
            .w_full()
            .anchor(ANCHOR_BLK_PREVIEW)
            .child(block_stage)
            .build(arena);

        let install_sec = self.render_block_install_section(arena, entry);
        let overview_sec = self.render_block_overview_section(arena, entry);
        let faq_sec = self.render_block_faq_section(arena, entry);
        let related_sec = self.render_block_related_section(arena, entry, avail_w);

        div()
            .col()
            .w_full()
            .gap(26.0)
            .pb(48.0)
            .children([
                top_meta,
                title_col,
                bar_row,
                preview_sec,
                install_sec,
                overview_sec,
                faq_sec,
                related_sec,
            ])
            .build(arena)
    }
}
