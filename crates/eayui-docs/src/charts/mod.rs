//! Full shadcn-inspired Pure-GPU Charts Library (`/charts`): a gallery of every
//! chart type plus Area, Bar, Line, Pie, Radar, Radial, and Tooltip showcases.

mod area_bar;
mod gallery;
mod line_pie;
mod radar_radial_tooltips;

pub(crate) use gallery::{gallery_page_count, gallery_section_anchor};

use crate::previews::{
    ACT_CHARTS_CODE_TOGGLE_BASE, ACT_CHARTS_OPEN_DOCS, ACT_CHARTS_TAB_BASE,
    ACT_CHARTS_TOGGLE_TOOLTIPS,
};
use crate::{DocsApp, SCROLL_MAIN};
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator, Switch,
    gpu_trending_up_icon,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_no_wrap, text_semibold};

const CHART_TABS: [&str; 8] = [
    "Gallery",
    "Area Charts",
    "Bar Charts",
    "Line Charts",
    "Pie Charts",
    "Radar Charts",
    "Radial Charts",
    "Tooltips",
];

impl DocsApp {
    /// Renders the complete `/charts` showcase matching `ui.shadcn.com/charts/*`.
    pub(crate) fn render_charts_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vw = arena.viewport_width;
        let page_px = if vw < 800.0 { t.space.md } else { t.space.xl };
        let content_w = (vw - page_px * 2.0).clamp(320.0, 1220.0);
        let cols: usize = if content_w >= 1040.0 {
            3
        } else if content_w >= 680.0 {
            2
        } else {
            1
        };
        let col_gap = t.space.md;
        let card_inner_w = ((content_w - col_gap * (cols.saturating_sub(1)) as f32) / cols as f32
            - 36.0)
            .clamp(220.0, 380.0);
        let hero_inner_w = (content_w - 40.0).clamp(260.0, 1180.0);

        let hero = div()
            .col()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .py(t.space.md)
            .children([
                text_bold(arena, "Beautiful Charts & Graphs", c.text, 34.0),
                div()
                    .max_w(680.0)
                    .child(text(
                        arena,
                        "A collection of ready-to-use Pure Rust GPU chart components. From basic charts to rich data displays, copy and paste into your apps.",
                        c.text_muted,
                        t.type_scale.body,
                    ))
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(t.space.sm)
                    .py(4.0)
                    .children([
                        Button::new("Browse Charts")
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(ACT_CHARTS_TAB_BASE)
                            .build(arena, t),
                        Button::new("Documentation")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(ACT_CHARTS_OPEN_DOCS)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let active_tab = self.preview.charts.active_tab % CHART_TABS.len();
        let tab_nodes: Vec<NodeId> = CHART_TABS
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                let is_active = i == active_tab;
                let lbl_node = text_medium(
                    arena,
                    *lbl,
                    if is_active { c.text } else { c.text_muted },
                    t.type_scale.small,
                );
                let lbl_node = text_no_wrap(arena, lbl_node);
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .px(12.0)
                    .py(6.0)
                    .rounded(t.radius.full)
                    .bg(if is_active { c.elevated } else { c.canvas })
                    .border(
                        if is_active { 1.0 } else { 0.0 },
                        if is_active { c.border_strong } else { c.canvas },
                    )
                    .hover_bg(c.hover)
                    .on_click(ACT_CHARTS_TAB_BASE + i as u64)
                    .child(lbl_node)
                    .build(arena)
            })
            .collect();

        let tooltip_switch = Switch::new(
            if self.preview.charts.tooltips_enabled {
                "Tooltips: On"
            } else {
                "Tooltips: Off"
            },
            self.preview.charts.tooltips_enabled,
        )
        .size(ControlSize::Sm)
        .on_click(ACT_CHARTS_TOGGLE_TOOLTIPS)
        .build(arena, t);

        let right_controls = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(t.space.md)
            .children([
                tooltip_switch,
                text(arena, "Theme: Blue", c.text_muted, t.type_scale.caption),
            ])
            .build(arena);

        let tab_bar = div()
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
                    .gap(4.0)
                    .children(tab_nodes)
                    .build(arena),
                right_controls,
            ])
            .build(arena);

        let body_section = match active_tab {
            0 => self.charts_tab_gallery(arena, vw.min(1220.0) - page_px * 2.0),
            1 => self.charts_tab_area(arena, hero_inner_w, card_inner_w, cols),
            2 => self.charts_tab_bar(arena, hero_inner_w, card_inner_w, cols),
            3 => self.charts_tab_line(arena, hero_inner_w, card_inner_w, cols),
            4 => self.charts_tab_pie(arena, card_inner_w, cols),
            5 => self.charts_tab_radar(arena, card_inner_w, cols),
            6 => self.charts_tab_radial(arena, card_inner_w, cols),
            _ => self.charts_tab_tooltips(arena, card_inner_w, cols),
        };

        let container = div()
            .col()
            .w_full()
            .max_w(1220.0)
            .gap(t.space.lg)
            .px(page_px)
            .py(t.space.lg)
            .children([
                hero,
                Separator::horizontal().build(arena, t),
                tab_bar,
                body_section,
            ])
            .build(arena);

        let body_h = (arena.viewport_height - 56.0).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .scroll_y(SCROLL_MAIN + 103)
            .child(container)
            .build(arena)
    }

    /// Standard shadcn-style chart showcase card with top chrome strip, title/subtitle,
    /// optional header controls, GPU chart body, inline expandable code preview, and trend footer.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn chart_card(
        &self,
        arena: &mut UiArena,
        card_id: usize,
        category_tag: &str,
        title: &str,
        subtitle: &str,
        header_right: Option<NodeId>,
        chart_body: NodeId,
        footer_trend: &str,
        footer_note: &str,
        code_snippet: &str,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let is_code_open = self.preview.charts.expanded_code_card == Some(card_id);

        let top_left = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                Icon::new(IconKind::Grid)
                    .size(12.0)
                    .color(c.text_muted)
                    .build(arena, t),
                text(arena, category_tag, c.text_muted, 11.5),
            ])
            .build(arena);

        let code_btn = Button::new(if is_code_open {
            "Hide Code"
        } else {
            "View Code"
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(ACT_CHARTS_CODE_TOGGLE_BASE + card_id as u64)
        .build(arena, t);

        let top_strip = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(14.0)
            .py(8.0)
            .border(1.0, c.border.with_alpha(0.6))
            .bg(c.elevated.with_alpha(0.45))
            .children([top_left, code_btn])
            .build(arena);

        let title_block = div()
            .col()
            .gap(2.0)
            .children([
                text_semibold(arena, title, c.text, t.type_scale.small),
                text(arena, subtitle, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);

        let header_row = if let Some(right) = header_right {
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .children([title_block, right])
                .build(arena)
        } else {
            title_block
        };

        let mut inner_children = vec![header_row, chart_body];
        if is_code_open {
            inner_children.push(
                CodeBlock::new(code_snippet)
                    .language("rust")
                    .build(arena, t),
            );
        }

        if !footer_trend.is_empty() || !footer_note.is_empty() {
            let mut foot_lines = Vec::new();
            if !footer_trend.is_empty() {
                foot_lines.push(
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .children([
                            text_medium(arena, footer_trend, c.text, 12.0),
                            gpu_trending_up_icon(arena, 13.0, c.text),
                        ])
                        .build(arena),
                );
            }
            if !footer_note.is_empty() {
                foot_lines.push(text(arena, footer_note, c.text_muted, 11.5));
            }
            inner_children.push(
                div()
                    .col()
                    .w_full()
                    .gap(2.0)
                    .py(2.0)
                    .children(foot_lines)
                    .build(arena),
            );
        }

        let card_body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(16.0)
            .children(inner_children)
            .build(arena);

        div()
            .col()
            .grow(1.0)
            .basis_0()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([top_strip, card_body])
            .build(arena)
    }

    /// Lays out `cards` into a balanced multi-column grid with `cols` columns per row.
    pub(super) fn chart_grid(
        &self,
        arena: &mut UiArena,
        cards: Vec<NodeId>,
        cols: usize,
    ) -> NodeId {
        let gap = self.theme.space.md;
        let c = cols.max(1);
        let mut rows: Vec<NodeId> = Vec::new();
        for chunk in cards.chunks(c) {
            let mut row_items: Vec<NodeId> = chunk.to_vec();
            while row_items.len() < c {
                row_items.push(div().grow(1.0).basis_0().build(arena));
            }
            rows.push(
                div()
                    .row()
                    .w_full()
                    .items_stretch()
                    .gap(gap)
                    .children(row_items)
                    .build(arena),
            );
        }
        div().col().w_full().gap(gap).children(rows).build(arena)
    }
}
