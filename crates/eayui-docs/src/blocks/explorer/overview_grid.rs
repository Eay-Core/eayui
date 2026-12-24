//! All-blocks overview grid and its cards.

use super::miniature::near_view;
use crate::DocsApp;
use crate::blocks::catalog::{BLOCKS, BlockEntry, block_matches_query};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Separator,
};
use eayui_core::{
    AccessRole, Accessible, CursorStyle, NodeId, UiArena, div, text, text_bold, text_mono,
    text_semibold,
};

/// Blocks of one category on the full gallery page.
const PER_CATEGORY: usize = 4;
const CARD_PAD: f32 = 8.0;
const ROW_ANCHOR: u64 = 0x4D49_4E52_0000_0000;

impl DocsApp {
    pub(super) fn render_all_blocks_overview(&self, arena: &mut UiArena, avail_w: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let query = self.blocks.sidebar_query.trim();
        let active_cat = self.blocks.filter_category;
        let matching: Vec<&BlockEntry> = BLOCKS
            .iter()
            .filter(|b| {
                active_cat.is_none_or(|cat| b.category == cat) && block_matches_query(b, query)
            })
            .collect();

        let mut header_left = Vec::new();
        if !self.blocks.sidebar_open && arena.viewport_width >= 820.0 {
            header_left.push(
                div()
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
                    .build(arena),
            );
        }
        let heading_str = active_cat.map_or_else(
            || "All Blocks".to_string(),
            |cat| format!("{} Blocks", cat.label()),
        );
        header_left.push(text_bold(arena, heading_str, c.text, 30.0));
        header_left.push(
            Badge::new(format!("{} templates", matching.len()))
                .tone(BadgeTone::Accent)
                .build(arena, t),
        );
        if active_cat.is_some() {
            header_left.push(
                Button::new(format!("Show all {}", BLOCKS.len()))
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksShowAll,
                    ))
                    .build(arena, t),
            );
        }

        let title_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(10.0)
            .children(header_left)
            .build(arena);
        let subtitle = text(
            arena,
            "Screens and sections to copy into your app. Each one works: open it to try it, resize it and take its code.",
            c.text_muted,
            14.0,
        );

        let mut sections = vec![title_row, subtitle, Separator::horizontal().build(arena, t)];
        if matching.is_empty() {
            sections.push(
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .py(36.0)
                    .rounded(t.radius.lg)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        text_semibold(
                            arena,
                            format!("No blocks found for \"{}\"", query),
                            c.text,
                            15.0,
                        ),
                        Button::new("Clear filter")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(crate::Msg::from(
                                crate::block_msg::ExplorerBlockMsg::BlocksClearSearch,
                            ))
                            .build(arena, t),
                    ])
                    .build(arena),
            );
        } else {
            // The full gallery shows the start of each category, a filter shows all of its blocks.
            let grouped = active_cat.is_none() && query.is_empty();
            let mut y = 140.0;
            for group in matching.chunk_by(|a, b| a.category == b.category) {
                let mut shown = group;
                if grouped {
                    shown = &group[..group.len().min(PER_CATEGORY)];
                    sections.push(self.render_category_heading(arena, group));
                    y += 60.0;
                }
                sections.push(self.render_block_cards(arena, shown, avail_w, &mut y));
            }
        }

        div()
            .col()
            .w_full()
            .gap(16.0)
            .pb(48.0)
            .children(sections)
            .build(arena)
    }

    /// Name of a category, how many blocks it has and a way to see all of them.
    fn render_category_heading(&self, arena: &mut UiArena, group: &[&BlockEntry]) -> NodeId {
        let (t, c) = (&self.theme, &self.theme.colors);
        let category = group[0].category;
        let name = text_semibold(arena, category.label(), c.text, 18.0);
        let count = text_mono(arena, group.len().to_string(), c.text_muted, 12.0);
        let mut kids = vec![
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([name, count])
                .build(arena),
        ];
        if group.len() > PER_CATEGORY {
            kids.push(
                Button::new(format!("See all {}", group.len()))
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .trailing_icon(IconKind::ArrowRight)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksShowCatBase(category.index()),
                    ))
                    .build(arena, t),
            );
        }
        div()
            .row()
            .w_full()
            .h(32.0)
            .mt(12.0)
            .items_center()
            .justify_between()
            .children(kids)
            .build(arena)
    }

    /// Rows of cards. `y` is the expected place of the next row on the page.
    pub(super) fn render_block_cards(
        &self,
        arena: &mut UiArena,
        blocks: &[&BlockEntry],
        avail_w: f32,
        y: &mut f32,
    ) -> NodeId {
        const GAP: f32 = 16.0;
        let cols = if avail_w >= 620.0 { 2 } else { 1 };
        let card_w = (avail_w - GAP * (cols as f32 - 1.0)) / cols as f32;
        let size = (card_w - CARD_PAD * 2.0, (card_w * 0.56).round());
        let row_h = size.1 + 84.0;
        let mut rows = Vec::new();
        for chunk in blocks.chunks(cols) {
            let anchor = ROW_ANCHOR ^ chunk[0].index as u64;
            let live = near_view(arena, anchor, *y, row_h);
            *y += row_h + GAP;
            let mut kids: Vec<NodeId> = chunk
                .iter()
                .map(|b| self.render_block_overview_card(arena, b, size, live))
                .collect();
            while kids.len() < cols {
                kids.push(div().grow(1.0).basis(0.0).min_w(0.0).build(arena));
            }
            rows.push(
                div()
                    .row()
                    .w_full()
                    .gap(GAP)
                    .anchor(anchor)
                    .children(kids)
                    .build(arena),
            );
        }
        div().col().w_full().gap(GAP).children(rows).build(arena)
    }

    fn render_block_overview_card(
        &self,
        arena: &mut UiArena,
        b: &BlockEntry,
        size: (f32, f32),
        live: bool,
    ) -> NodeId {
        let c = &self.theme.colors;
        let picture = self.render_block_miniature(arena, b, size, live);
        let words = [
            text_semibold(arena, b.title, c.text, 14.0),
            text(arena, b.summary, c.text_muted, 12.5),
        ];
        let words = div()
            .col()
            .w_full()
            .gap(4.0)
            .px(4.0)
            .pb(4.0)
            .children(words)
            .build(arena);
        div()
            .col()
            .grow(1.0)
            .basis(0.0)
            .min_w(0.0)
            .gap(10.0)
            .p(CARD_PAD)
            .rounded(self.theme.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .hover_bg(c.elevated)
            .hover_lift(2.0)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksSelectBase(b.index),
            ))
            .accessible(Accessible::new(AccessRole::Button, b.title))
            .children([picture, words])
            .build(arena)
    }
}
