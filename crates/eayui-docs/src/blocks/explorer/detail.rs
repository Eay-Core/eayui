//! Top hero, breadcrumb, Prev/Next navigation, and live stage
//! composition for the `/blocks` explorer detail page.

use crate::blocks::catalog::{BLOCKS, BlockEntry, find_block_by_index};
use crate::{ANCHOR_BLK_PREVIEW, DocsApp};
use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
use eayui_core::{CursorStyle, NodeId, UiArena};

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

        let nav_arrow = |arena: &mut UiArena, ic: IconKind, act: crate::Msg| -> NodeId {
            ui!(arena, t =>
                Row(
                    w: 30.0,
                    h: 30.0,
                    shrink_0,
                    items_center,
                    justify_center,
                    rounded: t.radius.full,
                    bg: c.surface,
                    border: (1.0, c.border),
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: act,
                    child: Icon(ic, size: 14.0, color: c.text_muted),
                )
            )
        };
        let prev_next = ui!(arena, t =>
            Row(
                items_center,
                gap: 6.0,
                children: [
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
                ],
            )
        );

        // 4. Preview / Code Live Stage (anchored for TOC)
        let block_stage = self.render_block_by_index(arena, entry.index, max_stage_w, 0);

        let toc_menu =
            (arena.viewport_width < crate::blocks::TOC_MIN_W).then(|| self.render_toc_menu(arena));

        ui!(arena, t =>
            Column(
                w_full,
                gap: 26.0,
                pb: 48.0,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: t.space.sm,
                        children: [
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    // 1. Breadcrumb + Sidebar Reopen + Prev/Next circular arrows
                                    if !self.blocks.sidebar_open && arena.viewport_width >= 820.0 {
                                        let reopen = ui!(arena, t =>
                                            Row(
                                                w: 28.0,
                                                h: 28.0,
                                                shrink_0,
                                                items_center,
                                                justify_center,
                                                rounded: t.radius.sm,
                                                border: (1.0, c.border),
                                                hover_bg: c.hover,
                                                cursor: CursorStyle::Pointer,
                                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksToggleSidebar),
                                                child: Icon(
                                                    IconKind::PanelLeftOpen,
                                                    size: 14.0,
                                                    color: c.text_muted,
                                                ),
                                            )
                                        );
                                        reopen
                                    }
                                    Row(
                                        px: 4.0,
                                        py: 2.0,
                                        rounded: t.radius.sm,
                                        hover_bg: c.hover,
                                        cursor: CursorStyle::Pointer,
                                        on_click: crate::Msg::from(
                                            crate::block_msg::ExplorerBlockMsg::BlocksShowAll,
                                        ),
                                        child: Text(
                                            "Blocks",
                                            color: c.text_muted,
                                            size: 12.0,
                                            no_wrap,
                                        ),
                                    ),
                                    Text("/", color: c.text_muted, size: 12.0),
                                    Text(
                                        entry.category.label(),
                                        color: c.text_muted,
                                        size: 12.0,
                                        no_wrap,
                                    ),
                                    Text("/", color: c.text_muted, size: 12.0),
                                    Text(entry.subgroup, color: c.text_muted, size: 12.0, no_wrap),
                                    Text("/", color: c.text_muted, size: 12.0),
                                    Badge(entry.slug, tone: BadgeTone::Neutral),
                                ],
                            ),
                            ..(arena.viewport_width >= 820.0).then_some(prev_next),
                        ],
                    ),
                    // 2. Hero Title & Description
                    Column(
                        w_full,
                        gap: 8.0,
                        children: [
                            Text(entry.title, color: c.text, size: 30.0, weight: Bold),
                            Container(
                                max_w: 700.0,
                                child: Text(entry.summary, color: c.text_muted, size: 14.5),
                            ),
                        ],
                    ),
                    ..toc_menu,
                    Column(w_full, anchor: ANCHOR_BLK_PREVIEW, child: block_stage),
                    self.render_block_install_section(arena, entry),
                    self.render_block_overview_section(arena, entry),
                    self.render_block_faq_section(arena, entry),
                    self.render_block_related_section(arena, entry, avail_w),
                ],
            )
        )
    }
}
