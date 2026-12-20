//! Release history timeline, category filters, and collapsible version cards.

use super::ChangelogFilter;
use super::parser::{ReleaseEntry, ReleaseSection, SectionKind, releases};
use crate::{ANCHOR_CL_HISTORY, ANCHOR_CL_REL_BASE, DocsApp};
use eayui_components::{
    Badge, BadgeTone, BadgeVariant, Button, ButtonSize, ButtonVariant, Icon, IconKind, Separator,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text, text_bold, text_mono, text_no_wrap,
    text_semibold,
};

impl DocsApp {
    pub(super) fn render_release_history_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let rels = releases();

        let total_added: usize = rels.iter().map(|r| r.count_kind(SectionKind::Added)).sum();
        let total_changed: usize = rels
            .iter()
            .map(|r| r.count_kind(SectionKind::Changed))
            .sum();
        let total_fixed: usize = rels.iter().map(|r| r.count_kind(SectionKind::Fixed)).sum();
        let total_all = total_added + total_changed + total_fixed;

        let hdr = div()
            .row()
            .wrap()
            .w_full()
            .anchor(ANCHOR_CL_HISTORY)
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Icon::new(IconKind::History)
                            .size(16.0)
                            .color(c.accent)
                            .build(arena, t),
                        text_bold(arena, "Release History", c.text, 19.0),
                        Badge::new(format!("{} releases", rels.len()))
                            .tone(BadgeTone::Neutral)
                            .variant(BadgeVariant::Soft)
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([
                        Button::new("Expand all")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ClExpandAll))
                            .build(arena, t),
                        Button::new("Collapse older")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .on_click(crate::Msg::from(
                                crate::page_msg::MiscPageMsg::ClCollapseOlder,
                            ))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let filters = [
            (
                ChangelogFilter::All,
                format!("All ({total_all})"),
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::ClFilterAll,
                )),
            ),
            (
                ChangelogFilter::Added,
                format!("Added ({total_added})"),
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::ClFilterAdded,
                )),
            ),
            (
                ChangelogFilter::Changed,
                format!("Changed ({total_changed})"),
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::ClFilterChanged,
                )),
            ),
            (
                ChangelogFilter::Fixed,
                format!("Fixed ({total_fixed})"),
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::ClFilterFixed,
                )),
            ),
        ];
        let filter_btns: Vec<NodeId> = filters
            .into_iter()
            .map(|(f, label, act)| {
                let active = self.changelog.filter == f;
                Button::new(label)
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(act)
                    .build(arena, t)
            })
            .collect();
        let filter_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(filter_btns)
            .build(arena);

        let mut release_cards = Vec::new();
        for (idx, rel) in rels.iter().enumerate() {
            let matching_sections: Vec<_> = rel
                .sections
                .iter()
                .filter(|s| self.changelog.filter.matches(s.kind))
                .collect();
            if matching_sections.is_empty() {
                continue;
            }
            let card = self.render_release_card(arena, idx, rel, &matching_sections);
            release_cards.push(card);
        }

        let list = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children(release_cards)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([hdr, filter_bar, list])
            .build(arena)
    }

    fn render_release_card(
        &self,
        arena: &mut UiArena,
        idx: usize,
        rel: &ReleaseEntry,
        sections: &[&ReleaseSection],
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let expanded = self.changelog.is_expanded(idx);
        let is_latest = idx == 0;

        let chev = Icon::new(if expanded {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        })
        .size(14.0)
        .color(c.text_muted)
        .build(arena, t);

        let ver_raw = text_mono(arena, format!("v{}", rel.version), c.text, 15.0);
        let ver_lbl = text_no_wrap(arena, ver_raw);

        let mut left_parts = vec![chev, ver_lbl];
        if is_latest {
            left_parts.push(Badge::new("Latest").tone(BadgeTone::Accent).build(arena, t));
        }
        if !rel.date.is_empty() {
            let clk = Icon::new(IconKind::Clock)
                .size(12.0)
                .color(c.text_muted)
                .build(arena, t);
            let date_raw = text(arena, &rel.date, c.text_muted, t.type_scale.caption);
            let date_txt = text_no_wrap(arena, date_raw);
            left_parts.push(
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([clk, date_txt])
                    .build(arena),
            );
        }

        let added = rel.count_kind(SectionKind::Added);
        let changed = rel.count_kind(SectionKind::Changed);
        let fixed = rel.count_kind(SectionKind::Fixed);
        if added > 0 {
            left_parts.push(
                Badge::new(format!("+{added}"))
                    .tone(BadgeTone::Success)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            );
        }
        if changed > 0 {
            left_parts.push(
                Badge::new(format!("~{changed}"))
                    .tone(BadgeTone::Info)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            );
        }
        if fixed > 0 {
            left_parts.push(
                Badge::new(format!("{fixed} fixed"))
                    .tone(BadgeTone::Warning)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            );
        }

        let toggle_area = div()
            .row()
            .wrap()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .gap(8.0)
            .px(4.0)
            .py(2.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(crate::Msg::from(
                crate::page_msg::MiscPageMsg::ClToggleReleaseBase((idx as ActionId) as usize),
            ))
            .children(left_parts)
            .build(arena);

        let mut link_btns = vec![
            Button::new("Tag")
                .leading_icon(IconKind::Tag)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(
                    crate::page_msg::MiscPageMsg::ClOpenTagBase((idx as ActionId) as usize),
                ))
                .build(arena, t),
        ];
        if rel.compare_url.is_some() {
            link_btns.push(
                Button::new("Diff")
                    .leading_icon(IconKind::GitCommit)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ClOpenCompareBase((idx as ActionId) as usize),
                    ))
                    .build(arena, t),
            );
        }
        let right_links = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(4.0)
            .children(link_btns)
            .build(arena);

        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(14.0)
            .py(11.0)
            .bg(if is_latest { c.elevated } else { c.surface })
            .children([toggle_area, right_links])
            .build(arena);

        let mut card_children = vec![header];
        if expanded {
            card_children.push(Separator::horizontal().build(arena, t));
            let sec_nodes: Vec<NodeId> = sections
                .iter()
                .map(|sec| render_release_section(arena, t, sec))
                .collect();
            let body = div()
                .col()
                .w_full()
                .gap(14.0)
                .p(16.0)
                .bg(c.canvas)
                .children(sec_nodes)
                .build(arena);
            card_children.push(body);
        }

        let mut card = div()
            .col()
            .w_full()
            .bg(c.surface)
            .border(1.0, if is_latest { c.border_strong } else { c.border })
            .rounded(t.radius.lg)
            .clip()
            .children(card_children);
        if idx < 5 {
            card = card.anchor(ANCHOR_CL_REL_BASE + idx as u64);
        }
        card.build(arena)
    }
}

fn render_release_section(arena: &mut UiArena, t: &EayTheme, sec: &ReleaseSection) -> NodeId {
    let c = &t.colors;
    let (tone, dot_col) = match sec.kind {
        SectionKind::Added => (BadgeTone::Success, c.success),
        SectionKind::Changed => (BadgeTone::Info, c.info),
        SectionKind::Fixed => (BadgeTone::Warning, c.warning),
    };

    let sec_hdr = div()
        .row()
        .items_center()
        .gap(8.0)
        .children([
            Badge::new(sec.kind.label())
                .tone(tone)
                .variant(BadgeVariant::Soft)
                .build(arena, t),
            text(
                arena,
                format!("{} items", sec.items.len()),
                c.text_muted,
                t.type_scale.caption,
            ),
        ])
        .build(arena);

    let mut rows = Vec::with_capacity(sec.items.len());
    for item in &sec.items {
        let dot = div()
            .w(5.0)
            .h(5.0)
            .mt(7.0)
            .shrink_0()
            .rounded(99.0)
            .bg(dot_col)
            .build(arena);

        let mut text_col_items = Vec::new();
        if let Some(lead) = item.lead.as_deref() {
            text_col_items.push(text_semibold(arena, lead, c.text, t.type_scale.small));
            if !item.body.is_empty() {
                text_col_items.push(text(
                    arena,
                    &item.body,
                    c.text_secondary,
                    t.type_scale.small,
                ));
            }
        } else {
            text_col_items.push(text(
                arena,
                &item.body,
                c.text_secondary,
                t.type_scale.small,
            ));
        }

        if !item.sub_items.is_empty() {
            let sub_rows: Vec<NodeId> = item
                .sub_items
                .iter()
                .map(|sub| {
                    let dash = text_mono(arena, "-", c.text_muted, t.type_scale.caption);
                    let sub_txt = text(arena, sub, c.text_muted, t.type_scale.caption);
                    div()
                        .row()
                        .w_full()
                        .items_start()
                        .gap(6.0)
                        .children([dash, div().grow(1.0).min_w(0.0).child(sub_txt).build(arena)])
                        .build(arena)
                })
                .collect();
            text_col_items.push(
                div()
                    .col()
                    .w_full()
                    .pl(8.0)
                    .pt(2.0)
                    .gap(3.0)
                    .children(sub_rows)
                    .build(arena),
            );
        }

        let content = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .children(text_col_items)
            .build(arena);
        rows.push(
            div()
                .row()
                .w_full()
                .items_start()
                .gap(10.0)
                .children([dot, content])
                .build(arena),
        );
    }

    div()
        .col()
        .w_full()
        .gap(8.0)
        .children([
            sec_hdr,
            div().col().w_full().gap(8.0).children(rows).build(arena),
        ])
        .build(arena)
}
