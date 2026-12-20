//! Interactive chart gallery: every chart type as a preview card with a
//! category filter, pagination, live variant playground, and API reference.

mod about;
mod detail;
mod entries;
mod props;
mod props_more;
mod render_compare;
mod render_density;
mod render_dist;
mod render_flow;
mod samples;
mod variant_render;
mod variants;
mod variants_more;

use crate::DocsApp;
use crate::FocusedField;
use eayui_components::{AnimatedSwitcher, ControlSize, Icon, IconKind, TextInput};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold};
use entries::{CATEGORIES, ENTRIES, filtered};
use samples::sample_chart;

const PAGE_SIZE: usize = 12;
// Tall enough for polar `Chart` kinds, whose stage never shrinks below ~140px.
const CARD_H: f32 = 204.0;
const SWITCH_ID: u64 = 0xC4A7_6A11;

/// Anchor of a detail-page section. Slot 15 is the API reference.
pub(crate) const fn gallery_section_anchor(slot: u64) -> u64 {
    0xC4A7_2000 + slot
}

/// Number of gallery pages for `filter` + `query` (always at least one).
pub(crate) fn gallery_page_count(filter: usize, query: &str) -> usize {
    filtered(filter, query).len().div_ceil(PAGE_SIZE).max(1)
}

impl DocsApp {
    /// Gallery tab body laid out for an available `width`.
    pub(super) fn charts_tab_gallery(&self, arena: &mut UiArena, width: f32) -> NodeId {
        let cs = &self.preview.charts;
        let filter = cs.gallery_filter.min(CATEGORIES.len());
        let items = filtered(filter, &cs.gallery_query);
        let pages = gallery_page_count(filter, &cs.gallery_query);
        let page = cs.gallery_page.min(pages - 1);

        match cs.gallery_open.filter(|&i| i < ENTRIES.len()) {
            Some(i) => self.gallery_detail(arena, i, width),
            None => {
                let start = page * PAGE_SIZE;
                let slice = &items[start..(start + PAGE_SIZE).min(items.len())];
                let grid = self.gallery_grid(arena, slice, width);
                let key = (filter as u64)
                    .wrapping_mul(100)
                    .wrapping_add(page as u64)
                    .wrapping_add(cs.gallery_query.len() as u64 * 17);
                let grid = AnimatedSwitcher::new(SWITCH_ID, key, grid).build(arena);
                let pager = self.gallery_pager(arena, page, pages);
                div()
                    .col()
                    .w_full()
                    .gap(self.theme.space.md)
                    .children([grid, pager])
                    .build(arena)
            }
        }
    }

    /// Gallery chrome: search + category chips + tooltips (no Area/Bar/… section tabs —
    /// those showcases are covered by gallery cards).
    pub(super) fn gallery_unified_chrome(
        &self,
        arena: &mut UiArena,
        right_controls: NodeId,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let cs = &self.preview.charts;
        let filter = cs.gallery_filter.min(CATEGORIES.len());
        let count = filtered(filter, &cs.gallery_query).len();
        let focused = self.focused_field == Some(FocusedField::ChartsGallerySearch);
        let search = TextInput::new(cs.gallery_query.as_str())
            .placeholder("Search charts...")
            .size(ControlSize::Sm)
            .width(200.0)
            .focused(focused)
            .field_id(crate::fields_bridge::fid(
                crate::FocusedField::ChartsGallerySearch,
            ))
            .on_click(crate::Msg::from(
                crate::page_msg::ChartsPageMsg::ChartsGallerySearchFocus,
            ))
            .build(arena, t);
        let chips: Vec<NodeId> = std::iter::once("All types")
            .chain(CATEGORIES)
            .enumerate()
            .map(|(i, name)| {
                let action = crate::Msg::Page(crate::PageMsg::Charts(
                    crate::page_msg::ChartsPageMsg::ChartsGalleryFilterBase(
                        (i as ActionId) as usize,
                    ),
                ));
                self.gallery_chip(arena, name, i == filter, action)
            })
            .collect();
        let summary = if cs.gallery_query.trim().is_empty() && filter == 0 {
            format!("{count} chart types")
        } else {
            format!("{count} of {} chart types", ENTRIES.len())
        };
        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(6.0)
                    .grow(1.0)
                    .basis_0()
                    .children(std::iter::once(search).chain(chips))
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .gap(t.space.md)
                    .children([
                        right_controls,
                        text(arena, summary, c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
            ])
            .build(arena)
    }

    fn gallery_grid(&self, arena: &mut UiArena, items: &[usize], width: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let cols: usize = match width {
            w if w >= 1000.0 => 4,
            w if w >= 740.0 => 3,
            w if w >= 480.0 => 2,
            _ => 1,
        };
        let cell_w = ((width - 2.0 - (cols - 1) as f32) / cols as f32).max(160.0);
        // Thumbnails are static previews inside clickable cards.
        let tooltips = std::mem::replace(&mut arena.chart_tooltips_enabled, false);
        let cards: Vec<NodeId> = items
            .iter()
            .map(|&i| self.gallery_card(arena, i, cell_w))
            .collect();
        arena.chart_tooltips_enabled = tooltips;
        let mut rows = Vec::new();
        for chunk in cards.chunks(cols) {
            let mut row = chunk.to_vec();
            while row.len() < cols {
                // Same padding as a card: flex basis is floored at padding, so widths stay equal.
                row.push(
                    div()
                        .grow(1.0)
                        .basis_0()
                        .h(CARD_H)
                        .p(16.0)
                        .bg(c.canvas)
                        .build(arena),
                );
            }
            rows.push(div().row().w_full().gap(1.0).children(row).build(arena));
        }
        // 1px gaps over a border-coloured backdrop draw the shared grid lines.
        div()
            .col()
            .w_full()
            .gap(1.0)
            .bg(c.border)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(rows)
            .build(arena)
    }

    fn gallery_card(&self, arena: &mut UiArena, i: usize, cell_w: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let e = &ENTRIES[i];
        let (left, top, bleed) = (44.0, 64.0, 10.0);
        let pw = cell_w - left + bleed;
        let ph = CARD_H - top + bleed;
        let chart = sample_chart(
            arena,
            t,
            e.kind,
            (pw - 24.0 - bleed).max(120.0),
            (ph - 24.0 - bleed).max(48.0),
            false,
        );
        // Preview panel bleeds past the bottom-right edge and is clipped by the card.
        let panel = div()
            .absolute()
            .inset(Some(top), None, None, Some(left))
            .w(pw)
            .h(ph)
            .p(12.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .child(chart)
            .build(arena);
        let title = text_medium(arena, e.name, c.text, 14.0);
        let title = text_no_wrap(arena, title);
        let cat = text(arena, CATEGORIES[e.cat], c.text_muted, 12.0);
        div()
            .col()
            .grow(1.0)
            .basis_0()
            .h(CARD_H)
            .gap(2.0)
            .p(16.0)
            .bg(c.surface)
            .hover_bg(c.hover)
            .clip()
            .on_click(crate::Msg::from(
                crate::page_msg::ChartsPageMsg::ChartsGalleryOpenBase((i as ActionId) as usize),
            ))
            .children([title, cat, panel])
            .build(arena)
    }

    fn gallery_pager(&self, arena: &mut UiArena, page: usize, pages: usize) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let prev = self.pager_button(
            arena,
            IconKind::ChevronLeft,
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGalleryPrev,
            )),
            page > 0,
        );
        let next = self.pager_button(
            arena,
            IconKind::ChevronRight,
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGalleryNext,
            )),
            page + 1 < pages,
        );
        let label = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([
                text(arena, "Page", c.text_muted, t.type_scale.small),
                text_semibold(arena, format!("{}", page + 1), c.text, t.type_scale.small),
                text(
                    arena,
                    format!("of {pages}"),
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);
        div()
            .row()
            .w_full()
            .items_center()
            .justify_center()
            .gap(t.space.md)
            .children([prev, label, next])
            .build(arena)
    }

    fn pager_button(
        &self,
        arena: &mut UiArena,
        icon: IconKind,
        action: impl Into<eayui_core::Action>,
        enabled: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let glyph = Icon::new(icon)
            .size(14.0)
            .color(if enabled {
                c.text
            } else {
                c.text_muted.with_alpha(0.5)
            })
            .build(arena, t);
        let b = div()
            .w(32.0)
            .h(32.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .border(1.0, c.border)
            .bg(c.surface)
            .child(glyph);
        if enabled {
            b.hover_bg(c.hover).on_click(action).build(arena)
        } else {
            b.build(arena)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::EayTheme;

    #[test]
    fn every_entry_should_render_as_thumbnail_and_detail() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        for e in &ENTRIES {
            sample_chart(&mut arena, &theme, e.kind, 200.0, 80.0, false);
            sample_chart(&mut arena, &theme, e.kind, 900.0, 320.0, true);
        }
    }

    #[test]
    fn every_variant_should_render_with_matching_code_and_props() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let detailed: Vec<_> = ENTRIES
            .iter()
            .filter(|e| !variants::variants(e.kind).is_empty())
            .collect();
        assert_eq!(detailed.len(), ENTRIES.len());
        for e in detailed {
            let vars = variants::variants(e.kind);
            assert!(vars.len() <= 15, "slot 15 is the API reference");
            assert!(!props::props(e.kind).is_empty(), "{:?}", e.kind);
            for k in 0..vars.len() {
                assert!(!about::about(e.kind, k).is_empty(), "{:?} {k}", e.kind);
            }
            for k in 0..vars.len() {
                let has_animate = variants::flags_for(e.kind, k).contains(&variants::Flag::Animate);
                for off in [0, 0b1_1111] {
                    let mut o = variants::Opts::live(700.0, 320.0, k, off);
                    o.id = Some(k as u64);
                    o.hidden = 1;
                    o.selected = Some(1);
                    variant_render::variant_chart(&mut arena, &theme, e.kind, &o);
                    let code = variants::variant_code(e.kind, &o);
                    assert!(code.ends_with(".build(arena, theme)"), "{code}");
                    assert_eq!(
                        code.contains("animate(false)"),
                        off != 0 && has_animate,
                        "{code}"
                    );
                }
            }
        }
    }

    #[test]
    fn filters_should_partition_entries_and_fit_open_actions() {
        let per_cat: usize = (1..=CATEGORIES.len()).map(|f| filtered(f, "").len()).sum();
        assert_eq!(per_cat, ENTRIES.len());
        assert!(ENTRIES.len() <= 64);
        assert_eq!(gallery_page_count(0, ""), ENTRIES.len().div_ceil(PAGE_SIZE));
        assert!(filtered(0, "heatmap").len() < ENTRIES.len());
        assert!(!filtered(0, "heatmap").is_empty());
        let kinds: std::collections::HashSet<_> = ENTRIES.iter().map(|e| e.kind).collect();
        assert_eq!(kinds.len(), ENTRIES.len());
    }
}
