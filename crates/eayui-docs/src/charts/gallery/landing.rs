//! First screen of `/charts`: what the library offers, a picker by question, then one card
//! per chart.

use super::entries::{ENTRIES, Entry, G, GOALS, filtered};
use super::variant_render::variant_chart;
use super::variants::{Opts, snippet_size, variants};
use super::{LIST_ANCHOR, PAGE_SIZE, SWITCH_ID, gallery_page_count};
use crate::page_msg::ChartsPageMsg;
use crate::{DocsApp, FocusedField, Msg};
use eayui_components::{
    AnimatedSwitcher, Button, ButtonVariant, ControlSize, Icon, IconKind, Switch, TextInput,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_no_wrap, text_semibold};

/// Height of a card's preview. Round charts never draw smaller than 160.
const THUMB_H: f32 = 184.0;

/// The example that explains the chart best on a small card.
const fn thumb_variant(g: G) -> usize {
    match g {
        G::Line => 4,
        // Larger cells: a whole year does not fit.
        G::Heatmap => 5,
        G::Ring => 1,
        _ => 0,
    }
}

impl DocsApp {
    pub(super) fn charts_landing(&self, arena: &mut UiArena, width: f32) -> NodeId {
        let t = &self.theme;
        let cs = &self.preview.charts;
        let filter = cs.gallery_filter.min(GOALS.len());
        let items = filtered(filter, &cs.gallery_query);
        let pages = gallery_page_count(filter, &cs.gallery_query);
        let page = cs.gallery_page.min(pages - 1);
        let start = page * PAGE_SIZE;
        let shown = &items[start..(start + PAGE_SIZE).min(items.len())];

        let mut children = vec![
            self.landing_hero(arena, width),
            self.goal_picker(arena, width, filter),
            self.list_toolbar(arena, filter, items.len()),
        ];
        if shown.is_empty() {
            let hint = text(
                arena,
                "No chart matches. Try a shorter word, or pick another question.",
                t.colors.text_muted,
                t.type_scale.body,
            );
            children.push(div().py(t.space.xl).child(hint).build(arena));
        } else {
            let grid = self.card_grid(arena, shown, width);
            let key = (filter * 100 + page + cs.gallery_query.len() * 17) as u64;
            children.push(AnimatedSwitcher::new(SWITCH_ID, key, grid).build(arena));
        }
        if pages > 1 {
            children.push(self.gallery_pager(arena, page, pages));
        }
        div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children(children)
            .build(arena)
    }

    /// What this page is for, next to a chart that can be tried at once.
    fn landing_hero(&self, arena: &mut UiArena, width: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let wide = width >= 900.0;
        let examples: usize = ENTRIES.iter().map(|e| variants(e.kind).len()).sum();
        let guide = Button::new("Read the chart guide")
            .variant(ButtonVariant::Primary)
            .on_click(Msg::from(ChartsPageMsg::ChartsOpenDocs))
            .build(arena, t);
        let copy = div().col().gap(t.space.md).items_start().children([
            text_bold(
                arena,
                "Pick a chart by the question it answers",
                c.text,
                if wide { 38.0 } else { 28.0 },
            ),
            text(
                arena,
                format!(
                    "{} charts and {examples} examples, drawn on the GPU in plain Rust. Hover \
                         them, switch things on and off, then copy the code with its sample data.",
                    ENTRIES.len()
                ),
                c.text_muted,
                t.type_scale.body,
            ),
            guide,
        ]);
        let card_w = if wide { width * 0.54 } else { width };
        let mut o = Opts::preview(card_w - 34.0, 190.0, true);
        o.variant = 3;
        o.tooltip = true;
        o.legend = true;
        o.hidden = self.preview.charts.gallery_hidden;
        o.id = Some(0x6A12);
        let title = text_semibold(arena, "Visits per device", c.text, t.type_scale.small);
        let chart = variant_chart(arena, t, G::StackedArea, &o);
        let card = div()
            .col()
            .w(card_w)
            .shrink_0()
            .gap(t.space.md)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([title, chart])
            .build(arena);
        let (row, copy) = if wide {
            (
                div().row().items_center().gap(t.space.xl),
                copy.grow(1.0).basis_0(),
            )
        } else {
            (div().col().gap(t.space.lg), copy.w_full())
        };
        let copy = copy.build(arena);
        row.w_full().children([copy, card]).build(arena)
    }

    /// One tile per question; on a phone a row of chips.
    fn goal_picker(&self, arena: &mut UiArena, width: f32, filter: usize) -> NodeId {
        let all = (
            "All charts",
            "Browse everything, popular first",
            IconKind::LayoutGrid,
        );
        let tiles = std::iter::once(all).chain(GOALS.iter().map(|g| (g.name, g.question, g.icon)));
        if width < 480.0 {
            let chips: Vec<NodeId> = tiles
                .enumerate()
                .map(|(i, (name, ..))| {
                    let pick = Msg::from(ChartsPageMsg::ChartsGalleryFilterBase(i));
                    self.gallery_chip(arena, name, i == filter, pick)
                })
                .collect();
            return div()
                .row()
                .wrap()
                .w_full()
                .gap(6.0)
                .children(chips)
                .build(arena);
        }
        let tiles: Vec<NodeId> = tiles
            .enumerate()
            .map(|(i, (name, question, icon))| {
                self.goal_tile(arena, i, name, question, icon, i == filter)
            })
            .collect();
        self.even_rows(arena, tiles, if width >= 1000.0 { 4 } else { 2 }, 13.0)
    }

    fn goal_tile(
        &self,
        arena: &mut UiArena,
        i: usize,
        name: &str,
        question: &str,
        icon: IconKind,
        active: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let icon = Icon::new(icon)
            .size(18.0)
            .color(if active { c.text } else { c.text_muted })
            .build(arena, t);
        let count = text(
            arena,
            filtered(i, "").len().to_string(),
            c.text_muted,
            t.type_scale.caption,
        );
        let words = div()
            .col()
            .grow(1.0)
            .basis_0()
            .gap(2.0)
            .children([
                text_medium(arena, name, c.text, t.type_scale.small),
                text(arena, question, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        div()
            .row()
            .grow(1.0)
            .basis_0()
            .items_center()
            .gap(12.0)
            .p(12.0)
            .rounded(t.radius.lg)
            .bg(if active { c.elevated } else { c.surface })
            .border(1.0, if active { c.border_strong } else { c.border })
            .hover_bg(c.hover)
            .on_click(Msg::from(ChartsPageMsg::ChartsGalleryFilterBase(i)))
            .children([icon, words, count])
            .build(arena)
    }

    fn list_toolbar(&self, arena: &mut UiArena, filter: usize, count: usize) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let cs = &self.preview.charts;
        let title = if filter == 0 {
            "All charts"
        } else {
            GOALS[filter - 1].name
        };
        let heading = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                text_semibold(arena, title, c.text, 18.0),
                text(arena, count.to_string(), c.text_muted, t.type_scale.small),
            ])
            .build(arena);
        let tooltips = Switch::new("Hover values", cs.tooltips_enabled)
            .size(ControlSize::Sm)
            .on_click(Msg::from(ChartsPageMsg::ChartsToggleTooltips))
            .build(arena, t);
        let search = TextInput::new(cs.gallery_query.as_str())
            .placeholder("Search charts...")
            .size(ControlSize::Sm)
            .width(220.0)
            .focused(self.focused_field == Some(FocusedField::ChartsGallerySearch))
            .field_id(crate::fields_bridge::fid(FocusedField::ChartsGallerySearch))
            .on_click(Msg::from(ChartsPageMsg::ChartsGallerySearchFocus))
            .build(arena, t);
        let controls = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.md)
            .children([tooltips, search])
            .build(arena);
        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .anchor(LIST_ANCHOR)
            .children([heading, controls])
            .build(arena)
    }

    fn card_grid(&self, arena: &mut UiArena, items: &[usize], width: f32) -> NodeId {
        let cols: usize = match width {
            w if w >= 1000.0 => 4,
            w if w >= 740.0 => 3,
            w if w >= 480.0 => 2,
            _ => 1,
        };
        let gap = self.theme.space.md;
        let cell_w = (width - gap * (cols - 1) as f32) / cols as f32;
        // Thumbnails are static previews inside clickable cards.
        let tooltips = std::mem::replace(&mut arena.chart_tooltips_enabled, false);
        let cards = items
            .iter()
            .map(|&i| self.gallery_card(arena, i, cell_w))
            .collect();
        arena.chart_tooltips_enabled = tooltips;
        self.even_rows(arena, cards, cols, 1.0)
    }

    /// Rows of `cols` equally wide cells, the last one filled up with empty cells. `inset` is the
    /// border and padding of a cell on one side: a cell never gets narrower than that.
    pub(super) fn even_rows(
        &self,
        arena: &mut UiArena,
        cells: Vec<NodeId>,
        cols: usize,
        inset: f32,
    ) -> NodeId {
        let gap = self.theme.space.md;
        let rows: Vec<NodeId> = cells
            .chunks(cols)
            .map(|chunk| {
                let mut row = chunk.to_vec();
                row.resize_with(cols, || div().grow(1.0).basis_0().px(inset).build(arena));
                div()
                    .row()
                    .w_full()
                    .items_stretch()
                    .gap(gap)
                    .children(row)
                    .build(arena)
            })
            .collect();
        div().col().w_full().gap(gap).children(rows).build(arena)
    }

    fn gallery_card(&self, arena: &mut UiArena, i: usize, cell_w: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let Entry {
            kind, name, blurb, ..
        } = ENTRIES[i];
        let h = if kind == G::Sparkline {
            snippet_size(kind).1
        } else {
            THUMB_H - 24.0
        };
        let mut o = Opts::preview(cell_w - 34.0, h, false);
        o.variant = thumb_variant(kind);
        let chart = variant_chart(arena, t, kind, &o);
        let preview = div()
            .col()
            .w_full()
            .h(THUMB_H)
            .shrink_0()
            .items_center()
            .justify_center()
            .clip()
            .child(chart)
            .build(arena);
        let title = text_medium(arena, name, c.text, t.type_scale.small);
        let title = text_no_wrap(arena, title);
        let count = text(
            arena,
            format!("{} examples", variants(kind).len()),
            c.text_muted,
            t.type_scale.caption,
        );
        let count = text_no_wrap(arena, count);
        let top = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([title, count])
            .build(arena);
        let words = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(14.0)
            .children([top, text(arena, blurb, c.text_muted, t.type_scale.caption)])
            .build(arena);
        div()
            .col()
            .grow(1.0)
            .basis_0()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .hover_bg(c.hover)
            .clip()
            .on_click(Msg::from(ChartsPageMsg::ChartsGalleryOpenBase(i)))
            .children([preview, words])
            .build(arena)
    }
}
