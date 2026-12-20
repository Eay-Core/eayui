//! All-blocks overview grid and its cards.

use crate::DocsApp;
use crate::blocks::catalog::{BLOCKS, BlockEntry, block_matches_query};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Separator,
};
use eayui_core::{
    CursorStyle, NodeId, UiArena, div, text, text_bold, text_mono, text_no_wrap, text_semibold,
};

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
            "Click any block below or pick from the left category tree to open its interactive Preview/Code stage, Installation guide, Overview, and FAQ.",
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
            let cols = if avail_w >= 860.0 {
                3
            } else if avail_w >= 560.0 {
                2
            } else {
                1
            };
            for chunk in matching.chunks(cols) {
                let mut row_kids: Vec<NodeId> = chunk
                    .iter()
                    .map(|b| self.render_block_overview_card(arena, b))
                    .collect();
                while row_kids.len() < cols {
                    row_kids.push(div().grow(1.0).basis(0.0).min_w(0.0).build(arena));
                }
                sections.push(
                    div()
                        .row()
                        .w_full()
                        .gap(12.0)
                        .children(row_kids)
                        .build(arena),
                );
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

    pub(super) fn render_block_overview_card(&self, arena: &mut UiArena, b: &BlockEntry) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let slug = Badge::new(b.slug).tone(BadgeTone::Accent).build(arena, t);
        let cat = text_mono(arena, b.category.label(), c.text_muted, 10.5);
        let top = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(6.0)
            .children([slug, text_no_wrap(arena, cat)])
            .build(arena);

        let chips: Vec<NodeId> = b
            .widgets
            .iter()
            .take(3)
            .map(|&w| {
                let lbl = text_mono(arena, w, c.text_muted, 10.0);
                div()
                    .row()
                    .px(6.0)
                    .py(2.0)
                    .rounded(4.0)
                    .bg(c.elevated)
                    .child(text_no_wrap(arena, lbl))
                    .build(arena)
            })
            .collect();

        let thumb = super::thumbnails::render_block_thumbnail(arena, t, b);
        div()
            .col()
            .grow(1.0)
            .basis(0.0)
            .min_w(0.0)
            .gap(8.0)
            .p(12.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .hover_bg(c.elevated)
            .hover_lift(2.0)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksSelectBase((b.index as u64) as usize),
            ))
            .children([
                thumb,
                top,
                text_semibold(arena, b.title, c.text, 14.0),
                text(arena, b.summary, c.text_muted, 12.0),
                div().row().wrap().gap(4.0).children(chips).build(arena),
            ])
            .build(arena)
    }
}
