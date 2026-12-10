use crate::DocsApp;
use eayui_components::{
    Chart, ChartDotStyle, ChartKind, ChartPoint, ChartRadarGrid, ChartRadialMode, ChartSeries,
    ChartTooltip, ChartTooltipEntry, ChartTooltipIndicator, chart_blue_palette,
};
use eayui_core::{NodeId, UiArena, div};

const MONTHS_6: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
const DESKTOP_6: [f32; 6] = [186.0, 305.0, 237.0, 273.0, 209.0, 214.0];
const MOBILE_6: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

impl DocsApp {
    pub(super) fn charts_tab_radar(&self, arena: &mut UiArena, card_w: f32, cols: usize) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let pts_6 = || -> Vec<ChartPoint<'static>> {
            MONTHS_6
                .iter()
                .zip(DESKTOP_6)
                .map(|(m, v)| ChartPoint::new(*m, v))
                .collect()
        };
        let dual_series = || {
            Chart::multi_series(
                MONTHS_6,
                [
                    ChartSeries::new("Desktop", pal[0], DESKTOP_6),
                    ChartSeries::new("Mobile", pal[2], MOBILE_6),
                ],
            )
            .kind(ChartKind::Radar)
            .framed(false)
            .show_legend(false)
            .size(card_w, 195.0)
        };

        let r_default = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3050)
            .build(arena, t);

        let r_dots = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .dot_style(ChartDotStyle::Dot)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3051)
            .build(arena, t);

        let r_lines = dual_series().radar_fill_alpha(0.0).id(3052).build(arena, t);

        let r_custom_lbl = dual_series().custom_labels(true).id(3053).build(arena, t);

        let r_grid_custom = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .radar_grid(ChartRadarGrid::PolygonOutline)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3054)
            .build(arena, t);

        let r_grid_none = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .radar_grid(ChartRadarGrid::None)
            .dot_style(ChartDotStyle::Dot)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3055)
            .build(arena, t);

        let r_circle = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .radar_grid(ChartRadarGrid::Circle)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3056)
            .build(arena, t);

        let r_circle_nolines = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .radar_grid(ChartRadarGrid::CircleNoLines)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3057)
            .build(arena, t);

        let r_circle_filled = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .radar_grid(ChartRadarGrid::CircleFilled)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3058)
            .build(arena, t);

        let r_poly_filled = Chart::new(pts_6())
            .kind(ChartKind::Radar)
            .radar_grid(ChartRadarGrid::PolygonFilled)
            .color(pal[1])
            .framed(false)
            .size(card_w, 195.0)
            .id(3059)
            .build(arena, t);

        let r_multi = dual_series().id(3060).build(arena, t);

        let r_legend = Chart::multi_series(
            MONTHS_6,
            [
                ChartSeries::new("Desktop", pal[0], DESKTOP_6),
                ChartSeries::new("Mobile", pal[2], MOBILE_6),
            ],
        )
        .kind(ChartKind::Radar)
        .framed(false)
        .show_legend(true)
        .legend_bottom(true)
        .size(card_w, 175.0)
        .id(3061)
        .build(arena, t);

        let cards = vec![
            self.chart_card(
                arena, 41, "Radar Chart", "Radar Chart", "Showing total visitors for the last 6 months",
                None, r_default, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).build(arena, theme)",
            ),
            self.chart_card(
                arena, 42, "Radar Chart", "Radar Chart - Dots", "Showing total visitors for the last 6 months",
                None, r_dots, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).dot_style(ChartDotStyle::Dot).build(arena, theme)",
            ),
            self.chart_card(
                arena, 43, "Radar Chart", "Radar Chart - Lines Only", "Showing total visitors for the last 6 months",
                None, r_lines, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::multi_series(months, series).kind(ChartKind::Radar).radar_fill_alpha(0.0).build(arena, theme)",
            ),
            self.chart_card(
                arena, 44, "Radar Chart", "Radar Chart - Custom Label", "Showing total visitors for the last 6 months",
                None, r_custom_lbl, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::multi_series(months, series).kind(ChartKind::Radar).custom_labels(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 45, "Radar Chart", "Radar Chart - Grid Custom", "Showing total visitors for the last 6 months",
                None, r_grid_custom, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).radar_grid(ChartRadarGrid::PolygonOutline).build(arena, theme)",
            ),
            self.chart_card(
                arena, 46, "Radar Chart", "Radar Chart - Grid None", "Showing total visitors for the last 6 months",
                None, r_grid_none, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).radar_grid(ChartRadarGrid::None).build(arena, theme)",
            ),
            self.chart_card(
                arena, 47, "Radar Chart", "Radar Chart - Grid Circle", "Showing total visitors for the last 6 months",
                None, r_circle, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).radar_grid(ChartRadarGrid::Circle).build(arena, theme)",
            ),
            self.chart_card(
                arena, 48, "Radar Chart", "Radar Chart - Grid Circle - No lines", "Showing total visitors for the last 6 months",
                None, r_circle_nolines, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).radar_grid(ChartRadarGrid::CircleNoLines).build(arena, theme)",
            ),
            self.chart_card(
                arena, 49, "Radar Chart", "Radar Chart - Grid Circle Filled", "Showing total visitors for the last 6 months",
                None, r_circle_filled, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).radar_grid(ChartRadarGrid::CircleFilled).build(arena, theme)",
            ),
            self.chart_card(
                arena, 50, "Radar Chart", "Radar Chart - Grid Filled", "Showing total visitors for the last 6 months",
                None, r_poly_filled, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::new(points).kind(ChartKind::Radar).radar_grid(ChartRadarGrid::PolygonFilled).build(arena, theme)",
            ),
            self.chart_card(
                arena, 51, "Radar Chart", "Radar Chart - Multiple", "Showing total visitors for the last 6 months",
                None, r_multi, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::Radar).build(arena, theme)",
            ),
            self.chart_card(
                arena, 52, "Radar Chart", "Radar Chart - Legend", "Showing total visitors for the last 6 months",
                None, r_legend, "Trending up by 5.2% this month", "January - June 2024",
                "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::Radar).legend_bottom(true).build(arena, theme)",
            ),
        ];
        self.chart_grid(arena, cards, cols)
    }

    pub(super) fn charts_tab_radial(
        &self,
        arena: &mut UiArena,
        card_w: f32,
        cols: usize,
    ) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();
        let browsers = || -> Vec<ChartPoint<'static>> {
            vec![
                ChartPoint::new("Other", 90.0).color(pal[4]),
                ChartPoint::new("Edge", 173.0).color(pal[3]),
                ChartPoint::new("Firefox", 187.0).color(pal[2]),
                ChartPoint::new("Safari", 200.0).color(pal[1]),
                ChartPoint::new("Chrome", 275.0).color(pal[0]),
            ]
        };

        let rad_rings = Chart::new(browsers())
            .kind(ChartKind::Radial)
            .radial_mode(ChartRadialMode::Rings)
            .framed(false)
            .size(card_w, 185.0)
            .id(3070)
            .build(arena, t);

        let rad_label = Chart::new(browsers())
            .kind(ChartKind::Radial)
            .radial_mode(ChartRadialMode::RingsLabel)
            .framed(false)
            .size(card_w, 185.0)
            .id(3071)
            .build(arena, t);

        let rad_grid = Chart::new(browsers())
            .kind(ChartKind::Radial)
            .radial_mode(ChartRadialMode::RingsGrid)
            .framed(false)
            .size(card_w, 185.0)
            .id(3072)
            .build(arena, t);

        let rad_text = Chart::new([ChartPoint::new("Visitors", 72.0).color(pal[1])])
            .kind(ChartKind::Radial)
            .radial_mode(ChartRadialMode::TextGauge)
            .center_metric("200", "Visitors")
            .framed(false)
            .size(card_w, 185.0)
            .id(3073)
            .build(arena, t);

        let rad_shape = Chart::new([ChartPoint::new("Visitors", 82.0).color(pal[1])])
            .kind(ChartKind::Radial)
            .radial_mode(ChartRadialMode::ShapeGauge)
            .center_metric("1,260", "Visitors")
            .framed(false)
            .size(card_w, 185.0)
            .id(3074)
            .build(arena, t);

        let rad_stacked = Chart::new([
            ChartPoint::new("Desktop", 1260.0).color(pal[0]),
            ChartPoint::new("Mobile", 570.0).color(pal[2]),
        ])
        .kind(ChartKind::Radial)
        .radial_mode(ChartRadialMode::StackedHalf)
        .center_metric("1,830", "Visitors")
        .framed(false)
        .size(card_w, 185.0)
        .id(3075)
        .build(arena, t);

        let cards = vec![
            self.chart_card(
                arena, 53, "Radial Chart", "Radial Chart", "January - June 2024", None, rad_rings,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(browsers).kind(ChartKind::Radial).radial_mode(ChartRadialMode::Rings).build(arena, theme)",
            ),
            self.chart_card(
                arena, 54, "Radial Chart", "Radial Chart - Label", "January - June 2024", None, rad_label,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(browsers).kind(ChartKind::Radial).radial_mode(ChartRadialMode::RingsLabel).build(arena, theme)",
            ),
            self.chart_card(
                arena, 55, "Radial Chart", "Radial Chart - Grid", "January - June 2024", None, rad_grid,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(browsers).kind(ChartKind::Radial).radial_mode(ChartRadialMode::RingsGrid).build(arena, theme)",
            ),
            self.chart_card(
                arena, 56, "Radial Chart", "Radial Chart - Text", "January - June 2024", None, rad_text,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(pts).kind(ChartKind::Radial).radial_mode(ChartRadialMode::TextGauge).center_metric(\"200\", \"Visitors\").build(arena, theme)",
            ),
            self.chart_card(
                arena, 57, "Radial Chart", "Radial Chart - Shape", "January - June 2024", None, rad_shape,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(pts).kind(ChartKind::Radial).radial_mode(ChartRadialMode::ShapeGauge).center_metric(\"1,260\", \"Visitors\").build(arena, theme)",
            ),
            self.chart_card(
                arena, 58, "Radial Chart", "Radial Chart - Stacked", "January - June 2024", None, rad_stacked,
                "Trending up by 5.2% this month", "Showing total visitors for the last 6 months",
                "Chart::new(dual).kind(ChartKind::Radial).radial_mode(ChartRadialMode::StackedHalf).center_metric(\"1,830\", \"Visitors\").build(arena, theme)",
            ),
        ];
        self.chart_grid(arena, cards, cols)
    }

    pub(super) fn charts_tab_tooltips(
        &self,
        arena: &mut UiArena,
        card_w: f32,
        cols: usize,
    ) -> NodeId {
        let t = &self.theme;
        let pal = chart_blue_palette();

        let mini_bars_with_tooltip = |arena: &mut UiArena, tooltip: NodeId, id: u64| -> NodeId {
            let bars = Chart::multi_series(
                ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
                [
                    ChartSeries::new(
                        "Running",
                        pal[0],
                        [450.0, 380.0, 520.0, 140.0, 600.0, 480.0],
                    ),
                    ChartSeries::new(
                        "Swimming",
                        pal[2],
                        [300.0, 420.0, 120.0, 550.0, 350.0, 400.0],
                    ),
                ],
            )
            .kind(ChartKind::StackedBar)
            .framed(false)
            .show_grid(false)
            .show_y_axis(false)
            .show_legend(false)
            .show_tooltip(false)
            .size(card_w, 125.0)
            .id(id)
            .build(arena, t);

            let tip_wrap = div()
                .absolute()
                .inset(Some(6.0), Some(8.0), None, None)
                .child(tooltip)
                .build(arena);

            div()
                .col()
                .w(card_w)
                .h(148.0)
                .justify_end()
                .children([bars, tip_wrap])
                .build(arena)
        };

        let std_entries = || {
            [
                ChartTooltipEntry::new("Running", "450", pal[0]),
                ChartTooltipEntry::new("Swimming", "300", pal[2]),
            ]
        };

        let tip_default = ChartTooltip::new(std_entries())
            .heading("2024-07-15")
            .indicator(ChartTooltipIndicator::Dot)
            .build(arena, t);
        let tt_default = mini_bars_with_tooltip(arena, tip_default, 3080);

        let tip_line = ChartTooltip::new(std_entries())
            .heading("2024-07-15")
            .indicator(ChartTooltipIndicator::Line)
            .build(arena, t);
        let tt_line = mini_bars_with_tooltip(arena, tip_line, 3081);

        let tip_no_ind = ChartTooltip::new(std_entries())
            .heading("2024-07-15")
            .hide_indicator(true)
            .build(arena, t);
        let tt_no_ind = mini_bars_with_tooltip(arena, tip_no_ind, 3082);

        let tip_dashed = ChartTooltip::new(std_entries())
            .heading("2024-07-15")
            .indicator(ChartTooltipIndicator::Dashed)
            .build(arena, t);
        let tt_dashed = mini_bars_with_tooltip(arena, tip_dashed, 3083);

        let tip_no_lbl = ChartTooltip::new(std_entries())
            .heading("2024-07-15")
            .hide_label(true)
            .build(arena, t);
        let tt_no_lbl = mini_bars_with_tooltip(arena, tip_no_lbl, 3084);

        let tip_fmt = ChartTooltip::new([
            ChartTooltipEntry::new("Running", "450 kcal", pal[0]),
            ChartTooltipEntry::new("Swimming", "300 kcal", pal[2]),
        ])
        .heading("Activities")
        .indicator(ChartTooltipIndicator::Dot)
        .build(arena, t);
        let tt_formatter = mini_bars_with_tooltip(arena, tip_fmt, 3085);

        let tip_adv = ChartTooltip::new([
            ChartTooltipEntry::new("Running", "450 kcal", pal[0]),
            ChartTooltipEntry::new("Swimming", "300 kcal", pal[2]),
        ])
        .heading("Jul 15, 2024")
        .indicator(ChartTooltipIndicator::Dot)
        .total("Total", "750 kcal")
        .build(arena, t);
        let tt_advanced = mini_bars_with_tooltip(arena, tip_adv, 3086);

        let cards = vec![
            self.chart_card(
                arena, 59, "Tooltip", "Tooltip - Default", "Default tooltip with dot indicator.", None, tt_default, "", "",
                "ChartTooltip::new(entries).heading(\"2024-07-15\").indicator(ChartTooltipIndicator::Dot).build(arena, theme)",
            ),
            self.chart_card(
                arena, 60, "Tooltip", "Tooltip - Line Indicator", "Tooltip with vertical line indicator.", None, tt_line, "", "",
                "ChartTooltip::new(entries).heading(\"2024-07-15\").indicator(ChartTooltipIndicator::Line).build(arena, theme)",
            ),
            self.chart_card(
                arena, 61, "Tooltip", "Tooltip - No Indicator", "Tooltip with hide_indicator(true).", None, tt_no_ind, "", "",
                "ChartTooltip::new(entries).heading(\"2024-07-15\").hide_indicator(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 62, "Tooltip", "Tooltip - Dashed Indicator", "Tooltip with vertical dashed indicator.", None, tt_dashed, "", "",
                "ChartTooltip::new(entries).heading(\"2024-07-15\").indicator(ChartTooltipIndicator::Dashed).build(arena, theme)",
            ),
            self.chart_card(
                arena, 63, "Tooltip", "Tooltip - No Label", "Tooltip with hide_label(true).", None, tt_no_lbl, "", "",
                "ChartTooltip::new(entries).hide_label(true).build(arena, theme)",
            ),
            self.chart_card(
                arena, 64, "Tooltip", "Tooltip - Custom Formatter", "Tooltip with formatted units and custom heading.", None, tt_formatter, "", "",
                "ChartTooltip::new(kcal_entries).heading(\"Activities\").build(arena, theme)",
            ),
            self.chart_card(
                arena, 65, "Tooltip", "Tooltip - Advanced", "Tooltip with custom formatted rows and Total footer.", None, tt_advanced, "", "",
                "ChartTooltip::new(kcal_entries).heading(\"Jul 15, 2024\").total(\"Total\", \"750 kcal\").build(arena, theme)",
            ),
        ];
        self.chart_grid(arena, cards, cols)
    }
}
