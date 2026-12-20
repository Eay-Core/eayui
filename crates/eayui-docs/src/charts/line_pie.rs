use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, Chart, ChartCurve, ChartDotStyle, ChartKind, ChartPieLabelMode,
    ChartPoint, ChartSeries, ControlSize, chart_blue_palette,
};
use eayui_core::{NodeId, UiArena, div};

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
    pub(super) fn charts_tab_line(
        &self,
        arena: &mut UiArena,
        hero_w: f32,
        card_w: f32,
        cols: usize,
    ) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let active_kpi = self.preview.charts.line_interactive_kpi % 2;

        let kpi_tabs = self.kpi_toggle_pair(
            arena,
            active_kpi,
            "Desktop",
            "24,828",
            "Mobile",
            "25,010",
            eayui_core::indexed(|i| {
                crate::Msg::Page(crate::PageMsg::Charts(
                    crate::page_msg::ChartsPageMsg::ChartsLineKpiBase(i),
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
            .kind(ChartKind::Line)
            .curve(ChartCurve::Linear)
            .color(if active_kpi == 0 { pal[1] } else { pal[0] })
            .framed(false)
            .show_y_axis(false)
            .size(hero_w, 200.0)
            .id(3020)
            .build(arena, t);

        let hero_card = self.chart_card(
            arena,
            20,
            "Line Chart",
            "Line Chart - Interactive",
            "Showing total visitors for the last 3 months",
            Some(kpi_tabs),
            hero_chart,
            "",
            "",
            "Chart::new(daily_points).kind(ChartKind::Line).curve(ChartCurve::Linear).build(arena, theme)",
        );

        let pts_6 = || -> Vec<ChartPoint<'static>> {
            MONTHS_6
                .iter()
                .zip(DESKTOP_6)
                .map(|(m, v)| ChartPoint::new(*m, v))
                .collect()
        };

        let l_default = Chart::new(pts_6())
            .kind(ChartKind::Line)
            .curve(ChartCurve::Smooth)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 155.0)
            .id(3021)
            .build(arena, t);

        let l_linear = Chart::new(pts_6())
            .kind(ChartKind::Line)
            .curve(ChartCurve::Linear)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 155.0)
            .id(3022)
            .build(arena, t);

        let l_step = Chart::new(pts_6())
            .kind(ChartKind::Line)
            .curve(ChartCurve::Step)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 155.0)
            .id(3023)
            .build(arena, t);

        let l_multi = Chart::multi_series(
            MONTHS_6,
            [
                ChartSeries::new("Desktop", pal[0], DESKTOP_6),
                ChartSeries::new("Mobile", pal[2], MOBILE_6),
            ],
        )
        .kind(ChartKind::Line)
        .curve(ChartCurve::Smooth)
        .framed(false)
        .show_y_axis(false)
        .show_legend(false)
        .size(card_w, 155.0)
        .id(3024)
        .build(arena, t);

        let l_dots = Chart::new(pts_6())
            .kind(ChartKind::Line)
            .curve(ChartCurve::Smooth)
            .dot_style(ChartDotStyle::Dot)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 155.0)
            .id(3025)
            .build(arena, t);

        let l_custom_dots = Chart::new(pts_6())
            .kind(ChartKind::Line)
            .curve(ChartCurve::Smooth)
            .dot_style(ChartDotStyle::Ring)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 155.0)
            .id(3026)
            .build(arena, t);

        let l_dots_colors = Chart::new([
            ChartPoint::new("Chrome", 275.0).color(pal[0]),
            ChartPoint::new("Safari", 200.0).color(pal[1]),
            ChartPoint::new("Firefox", 187.0).color(pal[2]),
            ChartPoint::new("Edge", 173.0).color(pal[3]),
            ChartPoint::new("Other", 90.0).color(pal[4]),
        ])
        .kind(ChartKind::Line)
        .curve(ChartCurve::Smooth)
        .dot_style(ChartDotStyle::Colored)
        .color(pal[1])
        .framed(false)
        .show_y_axis(false)
        .show_x_axis(false)
        .size(card_w, 155.0)
        .id(3027)
        .build(arena, t);

        let l_label = Chart::new(pts_6())
            .kind(ChartKind::Line)
            .curve(ChartCurve::Smooth)
            .dot_style(ChartDotStyle::Dot)
            .show_values(true)
            .color(pal[1])
            .framed(false)
            .show_y_axis(false)
            .size(card_w, 155.0)
            .id(3028)
            .build(arena, t);

        let l_custom_label = Chart::new([
            ChartPoint::new("Chrome", 275.0).color(pal[0]),
            ChartPoint::new("Safari", 200.0).color(pal[1]),
            ChartPoint::new("Firefox", 187.0).color(pal[2]),
            ChartPoint::new("Edge", 173.0).color(pal[3]),
            ChartPoint::new("Other", 90.0).color(pal[4]),
        ])
        .kind(ChartKind::Line)
        .curve(ChartCurve::Smooth)
        .dot_style(ChartDotStyle::Colored)
        .custom_labels(true)
        .color(pal[1])
        .framed(false)
        .show_y_axis(false)
        .show_x_axis(false)
        .size(card_w, 155.0)
        .id(3029)
        .build(arena, t);

        let cards = vec![
            self.chart_card(
                arena, 21, "Line Chart", "Line Chart", "January - June 2024", None, l_default,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Line).curve(ChartCurve::Smooth).build(arena, theme)",
            ),
            self.chart_card(
                arena, 22, "Line Chart", "Line Chart - Linear", "January - June 2024", None, l_linear,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Line).curve(ChartCurve::Linear).build(arena, theme)",
            ),
            self.chart_card(
                arena, 23, "Line Chart", "Line Chart - Step", "January - June 2024", None, l_step,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Line).curve(ChartCurve::Step).build(arena, theme)",
            ),
            self.chart_card(
                arena, 24, "Line Chart", "Line Chart - Multiple", "January - June 2024", None, l_multi,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::Line).build(arena, theme)",
            ),
            self.chart_card(
                arena, 25, "Line Chart", "Line Chart - Dots", "January - June 2024", None, l_dots,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Line).dot_style(ChartDotStyle::Dot).build(arena, theme)",
            ),
            self.chart_card(
                arena, 26, "Line Chart", "Line Chart - Custom Dots", "January - June 2024", None, l_custom_dots,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Line).dot_style(ChartDotStyle::Ring).build(arena, theme)",
            ),
            self.chart_card(
                arena, 27, "Line Chart", "Line Chart - Dots Colors", "January - June 2024", None, l_dots_colors,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(browsers).kind(ChartKind::Line).dot_style(ChartDotStyle::Colored).build(arena, theme)",
            ),
            self.chart_card(
                arena, 28, "Line Chart", "Line Chart - Label", "January - June 2024", None, l_label,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(points).kind(ChartKind::Line).dot_style(ChartDotStyle::Dot).show_values(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 29, "Line Chart", "Line Chart - Custom Label", "January - June 2024", None, l_custom_label,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(browsers).kind(ChartKind::Line).custom_labels(true).build(arena, theme)",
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

    pub(super) fn charts_tab_pie(&self, arena: &mut UiArena, card_w: f32, cols: usize) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let slices = || -> Vec<ChartPoint<'static>> {
            vec![
                ChartPoint::new("Chrome", 275.0).color(pal[0]),
                ChartPoint::new("Safari", 200.0).color(pal[1]),
                ChartPoint::new("Firefox", 187.0).color(pal[2]),
                ChartPoint::new("Edge", 173.0).color(pal[3]),
                ChartPoint::new("Other", 90.0).color(pal[4]),
            ]
        };

        let p_default = Chart::new(slices())
            .kind(ChartKind::Pie)
            .framed(false)
            .size(card_w, 185.0)
            .id(3031)
            .build(arena, t);

        let p_no_sep = Chart::new(slices())
            .kind(ChartKind::Pie)
            .pie_gap(0.0)
            .framed(false)
            .size(card_w, 185.0)
            .id(3032)
            .build(arena, t);

        let p_label = Chart::new(slices())
            .kind(ChartKind::Pie)
            .pie_labels(ChartPieLabelMode::Outside)
            .framed(false)
            .size(card_w, 185.0)
            .id(3033)
            .build(arena, t);

        let p_custom_lbl = Chart::new(slices())
            .kind(ChartKind::Pie)
            .pie_labels(ChartPieLabelMode::OutsideCustom)
            .framed(false)
            .size(card_w, 185.0)
            .id(3034)
            .build(arena, t);

        let p_lbl_list = Chart::new(slices())
            .kind(ChartKind::Pie)
            .pie_labels(ChartPieLabelMode::Inside)
            .framed(false)
            .size(card_w, 185.0)
            .id(3035)
            .build(arena, t);

        let p_legend = Chart::new(slices())
            .kind(ChartKind::Pie)
            .show_legend(true)
            .framed(false)
            .size(card_w, 155.0)
            .id(3036)
            .build(arena, t);

        let p_donut = Chart::new(slices())
            .kind(ChartKind::Donut)
            .framed(false)
            .size(card_w, 185.0)
            .id(3037)
            .build(arena, t);

        let p_donut_active = Chart::new(slices())
            .kind(ChartKind::Donut)
            .active_index(Some(0))
            .framed(false)
            .size(card_w, 185.0)
            .id(3038)
            .build(arena, t);

        let p_donut_text = Chart::new(slices())
            .kind(ChartKind::Donut)
            .center_metric("1,125", "Visitors")
            .framed(false)
            .size(card_w, 185.0)
            .id(3039)
            .build(arena, t);

        let p_stacked = Chart::new(slices())
            .kind(ChartKind::Donut)
            .donut_inner_ratio(0.68)
            .inner_ring([
                ChartPoint::new("Jan", 186.0).color(pal[0]),
                ChartPoint::new("Feb", 305.0).color(pal[1]),
                ChartPoint::new("Mar", 237.0).color(pal[2]),
                ChartPoint::new("Apr", 173.0).color(pal[3]),
            ])
            .framed(false)
            .size(card_w, 185.0)
            .id(3040)
            .build(arena, t);

        let month_vals = [
            ("Jan", 186.0),
            ("Feb", 305.0),
            ("Mar", 237.0),
            ("Apr", 173.0),
            ("May", 209.0),
        ];
        let active_m = self.preview.charts.pie_interactive_month % 5;
        let month_btns: Vec<NodeId> = month_vals
            .iter()
            .enumerate()
            .map(|(i, (m, _))| {
                Button::new(*m)
                    .variant(if i == active_m {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsPieMonthBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        let month_row = div().row().gap(2.0).children(month_btns).build(arena);

        let interactive_pts: Vec<ChartPoint<'static>> = month_vals
            .iter()
            .enumerate()
            .map(|(i, (m, v))| ChartPoint::new(*m, *v).color(pal[i % pal.len()]))
            .collect();
        let p_interactive = Chart::new(interactive_pts)
            .kind(ChartKind::Donut)
            .active_index(Some(active_m))
            .center_metric(format!("{:.0}", month_vals[active_m].1), "Visitors")
            .on_select_base(eayui_core::indexed(|i| {
                crate::Msg::Page(crate::PageMsg::Charts(
                    crate::page_msg::ChartsPageMsg::ChartsPieMonthBase(i),
                ))
            }))
            .framed(false)
            .size(card_w, 175.0)
            .id(3041)
            .build(arena, t);

        let cards = vec![
            self.chart_card(
                arena, 30, "Pie Chart", "Pie Chart", "January - June 2024", None, p_default,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Pie).build(arena, theme)",
            ),
            self.chart_card(
                arena, 31, "Pie Chart", "Pie Chart - Separator None", "January - June 2024", None, p_no_sep,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Pie).pie_gap(0.0).build(arena, theme)",
            ),
            self.chart_card(
                arena, 32, "Pie Chart", "Pie Chart - Label", "January - June 2024", None, p_label,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Pie).pie_labels(ChartPieLabelMode::Outside).build(arena, theme)",
            ),
            self.chart_card(
                arena, 33, "Pie Chart", "Pie Chart - Custom Label", "January - June 2024", None, p_custom_lbl,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Pie).pie_labels(ChartPieLabelMode::OutsideCustom).build(arena, theme)",
            ),
            self.chart_card(
                arena, 34, "Pie Chart", "Pie Chart - Label List", "January - June 2024", None, p_lbl_list,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Pie).pie_labels(ChartPieLabelMode::Inside).build(arena, theme)",
            ),
            self.chart_card(
                arena, 35, "Pie Chart", "Pie Chart - Legend", "January - June 2024", None, p_legend,
                "", "",
                "Chart::new(slices).kind(ChartKind::Pie).show_legend(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 36, "Pie Chart", "Pie Chart - Donut", "January - June 2024", None, p_donut,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Donut).build(arena, theme)",
            ),
            self.chart_card(
                arena, 37, "Pie Chart", "Pie Chart - Donut Active", "January - June 2024", None, p_donut_active,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Donut).active_index(Some(0)).build(arena, theme)",
            ),
            self.chart_card(
                arena, 38, "Pie Chart", "Pie Chart - Donut with Text", "January - June 2024", None, p_donut_text,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(slices).kind(ChartKind::Donut).center_metric(\"1,125\", \"Visitors\").build(arena, theme)",
            ),
            self.chart_card(
                arena, 39, "Pie Chart", "Pie Chart - Stacked", "January - June 2024", None, p_stacked,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(outer).kind(ChartKind::Donut).inner_ring(inner).build(arena, theme)",
            ),
            self.chart_card(
                arena, 40, "Pie Chart", "Pie Chart - Interactive", "January - May 2024", Some(month_row), p_interactive,
                "Click a month pill or slice to inspect", "Active slice explodes with outer highlight arc",
                "Chart::new(months).kind(ChartKind::Donut).active_index(Some(active)).center_metric(val, \"Visitors\").build(arena, theme)",
            ),
        ];
        self.chart_grid(arena, cards, cols)
    }
}
