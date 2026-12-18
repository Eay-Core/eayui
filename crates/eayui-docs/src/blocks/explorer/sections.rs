//! Lower sections (`Installation`, `Overview`, `FAQ`, `Related`) and `All blocks`
//! overview directory for the `/blocks` explorer.

use crate::blocks::catalog::{BLOCKS, BlockEntry, block_matches_query, block_order_pos, find_block_by_index};
use crate::blocks::snippets::block_snippet;
use crate::blocks::state::{
    ACT_BLOCKS_CLEAR_SEARCH, ACT_BLOCKS_FAQ_BASE, ACT_BLOCKS_INSTALL_COPY,
    ACT_BLOCKS_INSTALL_TAB_BASE, ACT_BLOCKS_SELECT_BASE, ACT_BLOCKS_SHOW_ALL,
    ACT_BLOCKS_TOGGLE_SIDEBAR,
};
use crate::catalog::COMPONENTS;
use crate::code_syntax::CodeSyntax;
use crate::{
    ACT_NAV_SKILLS, ACT_SELECT_COMPONENT_BASE, ANCHOR_BLK_FAQ, ANCHOR_BLK_INSTALL,
    ANCHOR_BLK_OVERVIEW, ANCHOR_BLK_RELATED, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Separator,
};
use eayui_core::{
    CursorStyle, NodeId, UiArena, div, text, text_bold, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

/// Returns the clipboard payload for the active Installation card tab (`0=Cargo, 1=Prompt, 2=Manual`).
#[must_use]
pub(crate) fn install_copy_payload(block_idx: usize, tab: usize, syntax: CodeSyntax) -> String {
    let entry = find_block_by_index(block_idx).unwrap_or(&BLOCKS[0]);
    match tab {
        0 => format!(
            "cargo add eayui\n# Then import eayui_components::prelude::* and mount `{}`",
            entry.slug
        ),
        1 => format!(
            "Using the eayui Agent Skill (npx skills add eay-core/eayui --skill eayui), build a `{}` ({}) screen using {} with EayTheme tokens and responsive breakpoints.",
            entry.title,
            entry.slug,
            entry.widgets.join(", ")
        ),
        _ => block_snippet(block_idx, syntax).to_string(),
    }
}

impl DocsApp {
    pub(super) fn render_block_install_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let tab = self.blocks.install_tab % 3;
        let copied = self.blocks.install_copied;
        let heading = text_bold(arena, "Installation", c.text, 20.0);

        let tab_labels = ["Cargo", "AI Prompt", "Manual"];
        let tab_btns: Vec<NodeId> = tab_labels
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                let active = tab == i;
                let txt = text_medium(arena, lbl, if active { c.text } else { c.text_muted }, 12.0);
                div()
                    .row()
                    .items_center()
                    .px(11.0)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .bg(if active { c.elevated } else { c.canvas.with_alpha(0.0) })
                    .border(
                        if active { 1.0 } else { 0.0 },
                        if active { c.border_strong } else { c.canvas.with_alpha(0.0) },
                    )
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_BLOCKS_INSTALL_TAB_BASE + i as u64)
                    .child(text_no_wrap(arena, txt))
                    .build(arena)
            })
            .collect();

        let badge_txt = text_mono(arena, "Pure Rust · Skill Ready", c.text_muted, 11.0);
        let tab_header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(14.0)
            .py(10.0)
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([
                div().row().items_center().gap(4.0).children(tab_btns).build(arena),
                text_no_wrap(arena, badge_txt),
            ])
            .build(arena);

        let body = match tab {
            0 => {
                let cmd = text_mono(arena, "cargo add eayui", c.text, 13.0);
                let hint = text_mono(
                    arena,
                    format!("use eayui_components::prelude::*; // mount {}", entry.slug),
                    c.text_muted,
                    11.5,
                );
                let copy_btn = Button::new(if copied { "Copied!" } else { "Copy Command" })
                    .leading_icon(if copied { IconKind::Check } else { IconKind::Copy })
                    .variant(if copied { ButtonVariant::Primary } else { ButtonVariant::Secondary })
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_INSTALL_COPY)
                    .build(arena, t);
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .p(16.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(10.0)
                            .children([
                                Icon::new(IconKind::Terminal)
                                    .size(16.0)
                                    .color(c.accent)
                                    .build(arena, t),
                                div().col().gap(3.0).children([cmd, hint]).build(arena),
                            ])
                            .build(arena),
                        copy_btn,
                    ])
                    .build(arena)
            }
            1 => {
                let icon_box = div()
                    .row()
                    .w(34.0)
                    .h(34.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.full)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .child(
                        Icon::new(IconKind::Sparkles)
                            .size(16.0)
                            .color(c.accent)
                            .build(arena, t),
                    )
                    .build(arena);
                let desc = format!(
                    "Install the official eayui Agent Skill so Claude Code, Cursor, or Codex builds {} directly from one prompt.",
                    entry.slug
                );
                let text_col = div()
                    .col()
                    .grow(1.0)
                    .min_w(200.0)
                    .gap(3.0)
                    .children([
                        text_semibold(arena, "Make your AI an eayui expert", c.text, 14.0),
                        text(arena, desc, c.text_muted, 12.5),
                    ])
                    .build(arena);
                let btns = div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Button::new(if copied { "Prompt Copied!" } else { "Copy Prompt" })
                            .leading_icon(if copied { IconKind::Check } else { IconKind::Copy })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(ACT_BLOCKS_INSTALL_COPY)
                            .build(arena, t),
                        Button::new("Open /skills")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(ACT_NAV_SKILLS)
                            .build(arena, t),
                    ])
                    .build(arena);
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(14.0)
                    .p(16.0)
                    .children([
                        div()
                            .row()
                            .grow(1.0)
                            .min_w(220.0)
                            .items_center()
                            .gap(12.0)
                            .children([icon_box, text_col])
                            .build(arena),
                        btns,
                    ])
                    .build(arena)
            }
            _ => {
                let code = block_snippet(entry.index, self.code_syntax);
                let filename = format!("src/blocks/{}.rs", entry.slug.replace('-', "_"));
                let block = self.render_syntax_code_block(
                    arena,
                    &filename,
                    code,
                    true,
                    ACT_BLOCKS_INSTALL_COPY,
                    copied,
                );
                div().col().w_full().p(12.0).child(block).build(arena)
            }
        };

        let card = div()
            .col()
            .w_full()
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .clip()
            .children([tab_header, body])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(12.0)
            .anchor(ANCHOR_BLK_INSTALL)
            .children([heading, card])
            .build(arena)
    }

    pub(super) fn render_block_overview_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let heading = text_bold(arena, "Overview", c.text, 20.0);
        let para = div()
            .max_w(760.0)
            .child(text(arena, entry.overview, c.text_secondary, 14.0))
            .build(arena);

        let mut chips: Vec<NodeId> = Vec::new();
        let lbl = text_medium(arena, "Built with:", c.text_muted, 12.0);
        chips.push(text_no_wrap(arena, lbl));
        for &slug in entry.widgets {
            let found = COMPONENTS.iter().enumerate().find(|(_, d)| d.slug == slug);
            let txt = text_mono(arena, slug, c.text, 11.5);
            let mut chip = div()
                .row()
                .items_center()
                .px(9.0)
                .py(4.0)
                .rounded(t.radius.full)
                .bg(c.surface)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .child(text_no_wrap(arena, txt));
            if let Some((comp_idx, _)) = found {
                chip = chip
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_SELECT_COMPONENT_BASE + comp_idx as u64);
            }
            chips.push(chip.build(arena));
        }

        let chip_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(chips)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(12.0)
            .anchor(ANCHOR_BLK_OVERVIEW)
            .children([heading, para, chip_row])
            .build(arena)
    }

    pub(super) fn render_block_faq_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let heading = text_bold(arena, "FAQ", c.text, 20.0);
        let mut rows: Vec<NodeId> = Vec::new();
        for (i, &(q, a)) in entry.faqs.iter().take(4).enumerate() {
            let open = (self.blocks.faq_open & (1u8 << i)) != 0;
            let q_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .py(14.0)
                .px(4.0)
                .rounded(t.radius.sm)
                .hover_bg(c.elevated.with_alpha(0.55))
                .cursor(CursorStyle::Pointer)
                .on_click(ACT_BLOCKS_FAQ_BASE + i as u64)
                .children([
                    div()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(text_semibold(arena, q, c.text, 14.5))
                        .build(arena),
                    Icon::new(if open { IconKind::Minus } else { IconKind::Plus })
                        .size(15.0)
                        .color(c.text_muted)
                        .build(arena, t),
                ])
                .build(arena);
            rows.push(q_row);
            if open {
                rows.push(
                    div()
                        .w_full()
                        .max_w(760.0)
                        .px(4.0)
                        .pb(14.0)
                        .child(text(arena, a, c.text_muted, 13.5))
                        .build(arena),
                );
            }
            rows.push(Separator::horizontal().build(arena, t));
        }

        div()
            .col()
            .w_full()
            .gap(4.0)
            .anchor(ANCHOR_BLK_FAQ)
            .children([
                heading,
                Separator::horizontal().build(arena, t),
                div().col().w_full().children(rows).build(arena),
            ])
            .build(arena)
    }

    pub(super) fn render_block_related_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
        avail_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let heading = text_bold(arena, "Related Blocks", c.text, 20.0);

        let mut related: Vec<&BlockEntry> = BLOCKS
            .iter()
            .filter(|b| b.index != entry.index && b.category == entry.category)
            .take(3)
            .collect();
        let pos = block_order_pos(entry.index);
        for offset in 1..BLOCKS.len() {
            if related.len() >= 3 {
                break;
            }
            let cand = &BLOCKS[(pos + offset) % BLOCKS.len()];
            if cand.index != entry.index && !related.iter().any(|r| r.index == cand.index) {
                related.push(cand);
            }
        }

        let cols = if avail_w >= 760.0 { 3 } else { 1 };
        let cards: Vec<NodeId> = related
            .into_iter()
            .map(|b| self.render_block_overview_card(arena, b))
            .collect();
        let grid = if cols == 3 {
            div().row().w_full().gap(12.0).children(cards).build(arena)
        } else {
            div().col().w_full().gap(10.0).children(cards).build(arena)
        };

        div()
            .col()
            .w_full()
            .gap(12.0)
            .anchor(ANCHOR_BLK_RELATED)
            .children([heading, grid])
            .build(arena)
    }

    pub(super) fn render_all_blocks_overview(&self, arena: &mut UiArena, avail_w: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let query = self.blocks.sidebar_query.trim();
        let active_cat = self.blocks.filter_category;
        let matching: Vec<&BlockEntry> = BLOCKS
            .iter()
            .filter(|b| {
                active_cat.map_or(true, |cat| b.category == cat) && block_matches_query(b, query)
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
                    .on_click(ACT_BLOCKS_TOGGLE_SIDEBAR)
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
                    .on_click(ACT_BLOCKS_SHOW_ALL)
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
                            .on_click(ACT_BLOCKS_CLEAR_SEARCH)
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
                sections.push(div().row().w_full().gap(12.0).children(row_kids).build(arena));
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
            .on_click(ACT_BLOCKS_SELECT_BASE + b.index as u64)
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
