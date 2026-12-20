use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, Chart, ChartCurve, ChartKind, ChartPoint, ChartSeries, ControlSize,
    chart_blue_palette,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold};

const MONTHS_6: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
const DESKTOP_6: [f32; 6] = [186.0, 305.0, 237.0, 73.0, 209.0, 214.0];
const MOBILE_6: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

const DENSE_DAYS: [&str; 24] = [
    "Apr 2", "Apr 6", "Apr 10", "Apr 14", "Apr 18", "Apr 22", "Apr 26", "Apr 30", "May 4", "May 8",
    "May 12", "May 16", "May 20", "May 24", "May 28", "Jun 1", "Jun 5", "Jun 9", "Jun 13",
    "Jun 17", "Jun 21", "Jun 25", "Jun 28", "Jun 30",
];
const DENSE_DESKTOP: [f32; 24] = [
    222.0, 301.0, 261.0, 137.0, 364.0, 224.0, 385.0, 454.0, 385.0, 149.0, 197.0, 338.0, 177.0,
    294.0, 233.0, 178.0, 442.0, 438.0, 81.0, 475.0, 169.0, 141.0, 407.0, 446.0,
];
const DENSE_MOBILE: [f32; 24] = [
    150.0, 340.0, 190.0, 220.0, 410.0, 170.0, 380.0, 380.0, 420.0, 210.0, 240.0, 400.0, 230.0,
    220.0, 190.0, 200.0, 440.0, 480.0, 130.0, 520.0, 210.0, 190.0, 360.0, 400.0,
];

impl DocsApp {
    pub(super) fn charts_tab_area(
        &self,
        arena: &mut UiArena,
        hero_w: f32,
        card_w: f32,
        cols: usize,
    ) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let range_idx = self.preview.charts.area_range_idx % 3;
        let slice_start = match range_idx {
            1 => 10,
            2 => 17,
            _ => 0,
        };
        let range_btns: Vec<NodeId> = ["Last 3 months", "Last 30 days", "Last 7 days"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if i == range_idx {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsAreaRangeBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        let range_group = div().row().gap(4.0).children(range_btns).build(arena);

        let hero_chart = Chart::multi_series(
            DENSE_DAYS[slice_start..].iter().copied(),
            [
                ChartSeries::new(
                    "Mobile",
                    pal[0],
                    DENSE_MOBILE[slice_start..].iter().copied(),
                ),
                ChartSeries::new(
                    "Desktop",
                    pal[2],
                    DENSE_DESKTOP[slice_start..].iter().copied(),
                ),
            ],
        )
        .kind(ChartKind::StackedArea)
        .curve(ChartCurve::Smooth)
        .framed(false)
        .show_y_axis(false)
        .legend_bottom(true)
        .size(hero_w, 210.0)
        .id(3001)
        .build(arena, t);

        let hero_card = self.chart_card(
            arena,
            0,
            "Area Chart",
            "Area Chart - Interactive",
            "Showing total visitors for the last 3 months",
            Some(range_group),
            hero_chart,
            "",
            "",
            "Chart::multi_series(days, [mobile, desktop])\n    .kind(ChartKind::StackedArea)\n    .curve(ChartCurve::Smooth)\n    .legend_bottom(true)\n    .build(arena, theme)",
        );

        let pts_6 = || -> Vec<ChartPoint<'static>> {
            MONTHS_6
                .iter()
                .zip(DESKTOP_6)
                .map(|(m, v)| ChartPoint::new(*m, v))
                .collect()
        };

        let c_default = Chart::new(pts_6())
            .kind(ChartKind::Area)
            .curve(ChartCurve::Smooth)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 160.0)
            .id(3002)
            .build(arena, t);

        let c_linear = Chart::new(pts_6())
            .kind(ChartKind::Area)
            .curve(ChartCurve::Linear)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 160.0)
            .id(3003)
            .build(arena, t);

        let c_step = Chart::new(pts_6())
            .kind(ChartKind::Area)
            .curve(ChartCurve::Step)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 160.0)
            .id(3004)
            .build(arena, t);

        let c_stacked = Chart::multi_series(
            MONTHS_6,
            [
                ChartSeries::new("Mobile", pal[0], MOBILE_6),
                ChartSeries::new("Desktop", pal[2], DESKTOP_6),
            ],
        )
        .kind(ChartKind::StackedArea)
        .curve(ChartCurve::Smooth)
        .framed(false)
        .show_y_axis(false)
        .show_legend(false)
        .size(card_w, 160.0)
        .id(3005)
        .build(arena, t);

        let c_legend = Chart::multi_series(
            MONTHS_6,
            [
                ChartSeries::new("Desktop", pal[2], DESKTOP_6),
                ChartSeries::new("Mobile", pal[0], MOBILE_6),
            ],
        )
        .kind(ChartKind::StackedArea)
        .curve(ChartCurve::Smooth)
        .framed(false)
        .show_y_axis(false)
        .legend_bottom(true)
        .size(card_w, 144.0)
        .id(3006)
        .build(arena, t);

        let c_axes = Chart::multi_series(
            MONTHS_6,
            [
                ChartSeries::new("Mobile", pal[0], MOBILE_6),
                ChartSeries::new("Desktop", pal[1], DESKTOP_6),
            ],
        )
        .kind(ChartKind::Area)
        .curve(ChartCurve::Smooth)
        .framed(false)
        .show_y_axis(true)
        .show_legend(false)
        .size(card_w, 160.0)
        .id(3007)
        .build(arena, t);

        let cards = vec![
            self.chart_card(
                arena, 1, "Area Chart", "Area Chart", "Showing total visitors for the last 6 months",
                None, c_default, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Area).curve(ChartCurve::Smooth).build(arena, theme)",
            ),
            self.chart_card(
                arena, 2, "Area Chart", "Area Chart - Linear", "Showing total visitors for the last 6 months",
                None, c_linear, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Area).curve(ChartCurve::Linear).build(arena, theme)",
            ),
            self.chart_card(
                arena, 3, "Area Chart", "Area Chart - Step", "Showing total visitors for the last 6 months",
                None, c_step, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Area).curve(ChartCurve::Step).build(arena, theme)",
            ),
            self.chart_card(
                arena, 4, "Area Chart", "Area Chart - Stacked", "Showing total visitors for the last 6 months",
                None, c_stacked, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::multi_series(months, [mobile, desktop]).kind(ChartKind::StackedArea).build(arena, theme)",
            ),
            self.chart_card(
                arena, 5, "Area Chart", "Area Chart - Legend", "Showing total visitors for the last 6 months",
                None, c_legend, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::StackedArea).legend_bottom(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 6, "Area Chart", "Area Chart - Axes", "Showing total visitors for the last 6 months",
                None, c_axes, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::multi_series(months, [mobile, desktop]).kind(ChartKind::Area).show_y_axis(true).build(arena, theme)",
            ),
        ];
        let grid = self.chart_grid(arena, cards, cols);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([hero_card, grid])
            .build(arena)
    }

    pub(super) fn charts_tab_bar(
        &self,
        arena: &mut UiArena,
        hero_w: f32,
        card_w: f32,
        cols: usize,
    ) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let active_kpi = self.preview.charts.bar_interactive_kpi % 2;

        let kpi_tabs = self.kpi_toggle_pair(
            arena,
            active_kpi,
            "Desktop",
            "24,828",
            "Mobile",
            "25,010",
            eayui_core::indexed(|i| {
                crate::Msg::Page(crate::PageMsg::Charts(
                    crate::page_msg::ChartsPageMsg::ChartsBarKpiBase(i),
                ))
            }),
        );

        let hero_vals = if active_kpi == 0 {
            &DENSE_DESKTOP
        } else {
            &DENSE_MOBILE
        };
        let hero_pts: Vec<ChartPoint<'static>> = DENSE_DAYS
            .iter()
            .zip(hero_vals.iter())
            .map(|(d, &v)| ChartPoint::new(*d, v))
            .collect();
        let hero_chart = Chart::new(hero_pts)
            .kind(ChartKind::Bar)
            .color(if active_kpi == 0 { pal[1] } else { pal[2] })
            .framed(false)
            .show_y_axis(false)
            .size(hero_w, 200.0)
            .id(3010)
            .build(arena, t);

        let hero_card = self.chart_card(
            arena,
            10,
            "Bar Chart",
            "Bar Chart - Interactive",
            "Showing total visitors for the last 3 months",
            Some(kpi_tabs),
            hero_chart,
            "",
            "",
            "Chart::new(daily_points).kind(ChartKind::Bar).color(pal[1]).build(arena, theme)",
        );

        let pts_6 = || -> Vec<ChartPoint<'static>> {
            MONTHS_6
                .iter()
                .zip(DESKTOP_6)
                .map(|(m, v)| ChartPoint::new(*m, v))
                .collect()
        };

        let b_default = Chart::new(pts_6())
            .kind(ChartKind::Bar)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 155.0)
            .id(3011)
            .build(arena, t);

        let b_horiz = Chart::new(pts_6())
            .kind(ChartKind::HorizontalBar)
            .color(pal[1])
            .framed(false)
            .size(card_w, 155.0)
            .id(3012)
            .build(arena, t);

        let b_multi = Chart::multi_series(
            MONTHS_6,
            [
                ChartSeries::new("Desktop", pal[0], DESKTOP_6),
                ChartSeries::new("Mobile", pal[2], MOBILE_6),
            ],
        )
        .kind(ChartKind::GroupedBar)
        .framed(false)
        .show_y_axis(false)
        .show_legend(false)
        .size(card_w, 155.0)
        .id(3013)
        .build(arena, t);

        let b_stacked = Chart::multi_series(
            MONTHS_6,
            [
                ChartSeries::new("Desktop", pal[0], DESKTOP_6),
                ChartSeries::new("Mobile", pal[2], MOBILE_6),
            ],
        )
        .kind(ChartKind::StackedBar)
        .framed(false)
        .show_y_axis(false)
        .legend_bottom(true)
        .size(card_w, 138.0)
        .id(3014)
        .build(arena, t);

        let b_label = Chart::new(pts_6())
            .kind(ChartKind::Bar)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .show_values(true)
            .size(card_w, 145.0)
            .id(3015)
            .build(arena, t);

        let b_custom_lbl = Chart::new(pts_6())
            .kind(ChartKind::HorizontalBar)
            .color(pal[1])
            .framed(false)
            .custom_labels(true)
            .size(card_w, 155.0)
            .id(3016)
            .build(arena, t);

        let browsers = [
            ChartPoint::new("Chrome", 275.0).color(pal[0]),
            ChartPoint::new("Safari", 200.0).color(pal[1]),
            ChartPoint::new("Firefox", 187.0).color(pal[2]),
            ChartPoint::new("Edge", 173.0).color(pal[3]),
            ChartPoint::new("Other", 90.0).color(pal[4]),
        ];
        let b_mixed = Chart::new(browsers.clone())
            .kind(ChartKind::HorizontalBar)
            .framed(false)
            .size(card_w, 155.0)
            .id(3017)
            .build(arena, t);

        let b_active = Chart::new(browsers)
            .kind(ChartKind::Bar)
            .framed(false)
            .show_y_axis(false)
            .active_index(Some(self.preview.charts.active_bar_idx % 5))
            .on_select(|i| {
                crate::Msg::Page(crate::PageMsg::Charts(
                    crate::page_msg::ChartsPageMsg::ChartsActiveBarBase(i),
                ))
            })
            .size(card_w, 155.0)
            .id(3018)
            .build(arena, t);

        let b_negative = Chart::new([
            ChartPoint::signed("Jan", 186.0).color(pal[1]),
            ChartPoint::signed("Feb", 205.0).color(pal[1]),
            ChartPoint::signed("Mar", -207.0).color(pal[3]),
            ChartPoint::signed("Apr", 173.0).color(pal[1]),
            ChartPoint::signed("May", -209.0).color(pal[3]),
            ChartPoint::signed("Jun", 214.0).color(pal[1]),
        ])
        .kind(ChartKind::NegativeBar)
        .framed(false)
        .size(card_w, 160.0)
        .id(3019)
        .build(arena, t);

        let cards = vec![
            self.chart_card(
                arena, 11, "Bar Chart", "Bar Chart", "January - June 2024", None, b_default,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Bar).build(arena, theme)",
            ),
            self.chart_card(
                arena, 12, "Bar Chart", "Bar Chart - Horizontal", "January - June 2024", None, b_horiz,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::HorizontalBar).build(arena, theme)",
            ),
            self.chart_card(
                arena, 13, "Bar Chart", "Bar Chart - Multiple", "January - June 2024", None, b_multi,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::GroupedBar).build(arena, theme)",
            ),
            self.chart_card(
                arena, 14, "Bar Chart", "Bar Chart - Stacked + Legend", "January - June 2024", None, b_stacked,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::StackedBar).legend_bottom(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 15, "Bar Chart", "Bar Chart - Label", "January - June 2024", None, b_label,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Bar).show_values(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 16, "Bar Chart", "Bar Chart - Custom Label", "January - June 2024", None, b_custom_lbl,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::HorizontalBar).custom_labels(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 17, "Bar Chart", "Bar Chart - Mixed", "January - June 2024", None, b_mixed,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(browser_points).kind(ChartKind::HorizontalBar).build(arena, theme)",
            ),
            self.chart_card(
                arena, 18, "Bar Chart", "Bar Chart - Active", "Click any bar to highlight", None, b_active,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(browsers).kind(ChartKind::Bar).active_index(Some(active)).build(arena, theme)",
            ),
            self.chart_card(
                arena, 19, "Bar Chart", "Bar Chart - Negative", "January - June 2024", None, b_negative,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(signed_points).kind(ChartKind::NegativeBar).build(arena, theme)",
            ),
        ];
        let grid = self.chart_grid(arena, cards, cols);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([hero_card, grid])
            .build(arena)
    }

    /// Clickable dual KPI tab switcher (`Desktop 24,828 | Mobile 25,010`) used by Interactive Bar & Line hero cards.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn kpi_toggle_pair(
        &self,
        arena: &mut UiArena,
        active_idx: usize,
        lbl_a: &str,
        val_a: &str,
        lbl_b: &str,
        val_b: &str,
        base_action: u64,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let items: Vec<NodeId> = [(lbl_a, val_a), (lbl_b, val_b)]
            .into_iter()
            .enumerate()
            .map(|(i, (lbl, val))| {
                let is_on = i == active_idx;
                div()
                    .col()
                    .px(14.0)
                    .py(8.0)
                    .bg(if is_on { c.elevated } else { c.surface })
                    .border(1.0, if is_on { c.border_strong } else { c.border })
                    .rounded(t.radius.md)
                    .hover_bg(c.hover)
                    .on_click(eayui_core::Action::from_id(base_action + i as u64))
                    .children([
                        text(arena, lbl, c.text_muted, 11.0),
                        text_bold(arena, val, c.text, 18.0),
                    ])
                    .build(arena)
            })
            .collect();
        div().row().gap(6.0).children(items).build(arena)
    }
}
