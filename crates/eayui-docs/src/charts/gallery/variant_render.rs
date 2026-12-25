//! Renders every variant of all 43 gallery charts with live interactive options.

use super::entries::G;
use super::render_compare::render_compare_viz;
use super::render_density::render_density_viz;
use super::render_dist::render_dist_viz;
use super::render_flow::render_flow_viz;
use super::samples::{DESKTOP, MOBILE, MONTHS, Rng, month_points};
use super::variants::{Opts, has_legend, is_chart_widget};
use eayui_components::{
    CalendarHeatmap, CandlestickChart, Chart, ChartCurve, ChartDirection, ChartDotStyle,
    ChartFillPattern, ChartKind, ChartPieLabelMode, ChartPoint, ChartRadarGrid, ChartRadialMode,
    ChartSeries, FunnelChart, GaugeChart, SankeyChart, Weekday,
};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena};
use std::f32::consts::TAU;

const BROWSERS: [(&str, f32); 5] = [
    ("Chrome", 275.0),
    ("Safari", 200.0),
    ("Firefox", 187.0),
    ("Edge", 173.0),
    ("Other", 90.0),
];
const LAST_MONTH: [f32; 5] = [240.0, 180.0, 210.0, 120.0, 70.0];
const TABLET: [f32; 6] = [44.0, 68.0, 52.0, 74.0, 58.0, 82.0];
const NET: [f32; 6] = [186.0, -120.0, 237.0, -73.0, 209.0, -140.0];
const TOPICS: [&str; 6] = ["Speed", "Design", "Docs", "Price", "Support", "Safety"];
const RADAR_A: [f32; 6] = [86.0, 70.0, 92.0, 64.0, 78.0, 58.0];
const RADAR_B: [f32; 6] = [60.0, 82.0, 55.0, 74.0, 50.0, 70.0];

fn palette(theme: &EayTheme) -> [Rgba; 5] {
    theme.colors.chart
}

fn slices(values: [f32; 5], pal: [Rgba; 5]) -> Vec<ChartPoint<'static>> {
    BROWSERS
        .iter()
        .zip(values)
        .zip(pal)
        .map(|((b, v), c)| ChartPoint::new(b.0, v).color(c))
        .collect()
}

/// Renders variant `o.variant` of any gallery chart `g`.
pub(super) fn variant_chart(arena: &mut UiArena, theme: &EayTheme, g: G, o: &Opts) -> NodeId {
    if is_chart_widget(g) {
        return chart_variant(arena, theme, g, o).build(arena, theme);
    }
    viz_variant(arena, theme, g, o)
}

fn chart_variant(arena: &mut UiArena, theme: &EayTheme, g: G, o: &Opts) -> Chart<'static> {
    let pal = palette(theme);
    let v = o.variant;
    let browser_values = BROWSERS.map(|b| b.1);
    let two_series = |labels: [&'static str; 6], a: [f32; 6], b: [f32; 6]| {
        Chart::multi_series(
            labels,
            [
                ChartSeries::new("Desktop", pal[0], a)
                    .hidden(o.hidden & 1 != 0)
                    .on_toggle(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsGallerySeriesBase(0),
                    )),
                ChartSeries::new("Mobile", pal[1], b)
                    .hidden(o.hidden & 2 != 0)
                    .on_toggle(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsGallerySeriesBase(1_usize),
                    )),
            ],
        )
    };
    let series = |a, b| two_series(MONTHS, a, b);
    let series3 = || {
        Chart::multi_series(
            MONTHS,
            [
                ChartSeries::new("Desktop", pal[0], DESKTOP)
                    .hidden(o.hidden & 1 != 0)
                    .on_toggle(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsGallerySeriesBase(0),
                    )),
                ChartSeries::new("Mobile", pal[1], MOBILE)
                    .hidden(o.hidden & 2 != 0)
                    .on_toggle(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsGallerySeriesBase(1_usize),
                    )),
                ChartSeries::new("Tablet", pal[2], TABLET),
            ],
        )
    };
    let chart = match g {
        G::Line => {
            let c = match v {
                4 => series(DESKTOP, MOBILE).kind(ChartKind::Line),
                5 => Chart::new(slices(browser_values, pal)).kind(ChartKind::Line),
                6 => Chart::new(month_points(DESKTOP)).kind(ChartKind::Wave),
                _ => Chart::new(month_points(DESKTOP)).kind(ChartKind::Line),
            }
            .curve(if v == 1 {
                ChartCurve::Step
            } else {
                ChartCurve::Smooth
            })
            .dot_style(match v {
                2 | 3 => ChartDotStyle::Dot,
                5 => ChartDotStyle::Colored,
                _ => ChartDotStyle::None,
            })
            .show_values(v == 3);
            if v == 7 {
                c.direction(ChartDirection::Rtl)
            } else {
                c
            }
        }
        G::Area => {
            let c = match v {
                3 => series(DESKTOP, MOBILE).kind(ChartKind::Area),
                4 => series(DESKTOP, MOBILE).kind(ChartKind::StackedArea),
                5 => Chart::new(month_points(DESKTOP)).kind(ChartKind::Wave),
                _ => Chart::new(month_points(DESKTOP)).kind(ChartKind::Area),
            }
            .curve(if v == 1 {
                ChartCurve::Step
            } else {
                ChartCurve::Smooth
            });
            if v == 2 {
                c.pattern(ChartFillPattern::Gradient)
            } else {
                c
            }
        }
        G::Bar => {
            let c = match v {
                1 => Chart::new(month_points(DESKTOP)).kind(ChartKind::HorizontalBar),
                2 => series(DESKTOP, MOBILE).kind(ChartKind::GroupedBar),
                3 => series(DESKTOP, MOBILE).kind(ChartKind::StackedBar),
                4 => Chart::new(
                    MONTHS
                        .iter()
                        .zip(NET)
                        .map(|(m, val)| ChartPoint::signed(*m, val)),
                )
                .kind(ChartKind::NegativeBar),
                8 => Chart::new(month_points(DESKTOP)).kind(ChartKind::Sparkline),
                _ => Chart::new(month_points(DESKTOP)).kind(ChartKind::Bar),
            }
            .show_values(v == 5);
            match v {
                6 => c.active_index(Some(o.selected.unwrap_or(2))),
                7 => c.direction(ChartDirection::Rtl),
                _ => c,
            }
        }
        G::Pie | G::Ring => {
            let pie = g == G::Pie;
            let pts = if pie && v == 3 {
                [("Chrome", 275.0), ("Safari", 200.0), ("Other", 450.0)]
                    .into_iter()
                    .zip(pal)
                    .map(|((name, val), col)| ChartPoint::new(name, val).color(col))
                    .collect()
            } else {
                slices(browser_values, pal)
            };
            let c = Chart::new(pts).kind(if pie {
                ChartKind::Pie
            } else {
                ChartKind::Donut
            });
            let n = if pie && v == 3 { 3 } else { BROWSERS.len() };
            let sel = o.selected.unwrap_or(0).min(n - 1);
            match (pie, v) {
                (true, 1) | (false, 3) => c.pie_gap(5.0),
                (true, 2) => c.pie_labels(ChartPieLabelMode::Outside),
                (true, 4) => c.active_index(Some(sel)),
                (false, 1) => c.center_metric("925", "Visitors"),
                (false, 2) => c.donut_inner_ratio(0.74),
                (false, 4) => c.inner_ring(slices(LAST_MONTH, pal.map(|p| p.with_alpha(0.7)))),
                (false, 5) => c
                    .active_index(Some(sel))
                    .center_metric(format!("{}", BROWSERS[sel].1), BROWSERS[sel].0),
                _ => c,
            }
        }
        G::Radar => {
            let c = if v == 5 {
                two_series(TOPICS, RADAR_A, RADAR_B)
            } else {
                Chart::new(
                    TOPICS
                        .into_iter()
                        .zip(RADAR_A)
                        .map(|(t, v)| ChartPoint::new(t, v)),
                )
            }
            .kind(ChartKind::Radar);
            match v {
                1 => c.radar_grid(ChartRadarGrid::PolygonFilled),
                2 => c.radar_grid(ChartRadarGrid::Circle),
                3 => c.radar_fill_alpha(0.0).dot_style(ChartDotStyle::Ring),
                4 => c.radar_grid(ChartRadarGrid::None),
                _ => c,
            }
        }
        G::Sparkline => {
            let mut rng = Rng::new(G::Sparkline as u64 + 7 + v as u64 * 13);
            let pts: Vec<ChartPoint<'static>> = (0..20)
                .map(|i| ChartPoint::new("", 40.0 + rng.normal(0.0, 6.0) + i as f32))
                .collect();
            let c = Chart::new(pts).curve(ChartCurve::Smooth);
            match v {
                1 => c.kind(ChartKind::Line),
                2 => c.kind(ChartKind::Area).pattern(ChartFillPattern::Gradient),
                3 => c.kind(ChartKind::Sparkline),
                _ => c.kind(ChartKind::Area),
            }
        }
        G::Radial => {
            let points = match v {
                3 | 4 => vec![ChartPoint::new("Storage", 72.0)],
                _ => slices(browser_values, pal),
            };
            let c = Chart::new(points).kind(ChartKind::Radial);
            match v {
                1 => c.radial_mode(ChartRadialMode::RingsLabel),
                2 => c.radial_mode(ChartRadialMode::RingsGrid),
                3 => c
                    .radial_mode(ChartRadialMode::TextGauge)
                    .center_metric("72%", "Storage used"),
                4 => c
                    .radial_mode(ChartRadialMode::ShapeGauge)
                    .center_metric("72%", "Storage used"),
                5 => c
                    .radial_mode(ChartRadialMode::StackedHalf)
                    .center_metric("925", "Visitors"),
                _ => c.radial_mode(ChartRadialMode::Rings),
            }
        }
        G::StackedArea => {
            let c = if v == 3 {
                series3()
            } else {
                series(DESKTOP, MOBILE)
            }
            .kind(ChartKind::StackedArea)
            .curve(if v == 1 {
                ChartCurve::Step
            } else {
                ChartCurve::Smooth
            });
            match v {
                2 => c.pattern(ChartFillPattern::Gradient),
                4 => c.direction(ChartDirection::Rtl),
                _ => c,
            }
        }
        G::GroupedBar => {
            let c = if v == 1 {
                series3()
            } else {
                series(DESKTOP, MOBILE)
            }
            .kind(ChartKind::GroupedBar)
            .show_values(v == 2);
            match v {
                3 => c.pattern(ChartFillPattern::Gradient),
                4 => c.direction(ChartDirection::Rtl),
                _ => c,
            }
        }
        G::HorizontalBar => {
            let c = Chart::new(slices(browser_values, pal))
                .kind(ChartKind::HorizontalBar)
                .custom_labels(v == 1);
            match v {
                2 => c.pattern(ChartFillPattern::Gradient),
                3 => c.pattern(ChartFillPattern::Striped),
                4 => c.active_index(Some(o.selected.unwrap_or(0).min(BROWSERS.len() - 1))),
                _ => c,
            }
        }
        _ => {
            // Live line: 0 Smooth, 1 Step, 2 Area, 3 Wave, 4 Fast.
            let phase = arena.loop_phase(if v == 4 { 2.0 } else { 6.0 }) * TAU;
            let pts = (0..32).map(|i| {
                let x = i as f32 * 0.35 + phase;
                ChartPoint::new("", 50.0 + 18.0 * x.sin() + 7.0 * (x * 2.7).sin())
            });
            let c = Chart::new(pts).curve(if v == 1 {
                ChartCurve::Step
            } else {
                ChartCurve::Smooth
            });
            match v {
                2 => c.kind(ChartKind::Area).pattern(ChartFillPattern::Gradient),
                3 => c.kind(ChartKind::Wave),
                _ => c.kind(ChartKind::Line),
            }
        }
    };
    let hide_axes = g == G::Sparkline;
    let mut chart = chart
        .framed(false)
        .size(o.w, o.h)
        .show_grid(o.grid && !hide_axes)
        .show_x_axis(o.labels && g != G::LiveLine && !hide_axes)
        .show_y_axis(o.labels && !hide_axes)
        .show_tooltip(o.tooltip)
        .show_legend(o.legend && has_legend(g, v))
        .animate(o.animate);
    if o.interactive && g != G::LiveLine {
        chart = chart.selected(o.selected).on_select(|i| {
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGallerySelectBase(i),
            ))
        });
    }
    match o.id {
        Some(id) => chart.id(id),
        None => chart,
    }
}

fn viz_variant(arena: &mut UiArena, theme: &EayTheme, g: G, o: &Opts) -> NodeId {
    let v = o.variant;
    let mut rng = Rng::new(g as u64 + 7 + v as u64 * 31);
    macro_rules! finish {
        ($chart:expr) => {{
            let chart = $chart
                .size(o.w, o.h)
                .show_labels(o.labels)
                .show_tooltip(o.tooltip)
                .animate(o.animate);
            match o.id {
                Some(id) => chart.id(id),
                None => chart,
            }
            .build(arena, theme)
        }};
    }
    match g {
        G::Gauge => {
            let (value, caption) = match v {
                3 => (8.0, "Idle"),
                4 => (97.0, "Disk"),
                _ => (72.0, "CPU load"),
            };
            let gauge = GaugeChart::new(value, 0.0, 100.0).caption(caption);
            finish!(match v {
                1 => gauge.segments(1),
                2 => gauge.segments(12),
                _ => gauge,
            })
        }
        G::Heatmap => {
            let counts: Vec<f32> = (0..365)
                .map(|i| {
                    let sun = (i + 6) % 7;
                    let quiet = sun == 0 || sun == 6;
                    let season = (i as f32 / 46.0).sin() * 1.1 + 1.6;
                    (if quiet { 0.35 } else { 2.4 } * season + rng.f()).max(0.0)
                })
                .collect();
            let map = CalendarHeatmap::new(counts).starts(Weekday::Sat, 10);
            finish!(match v {
                1 => map.hatch(true),
                2 => map.week_start(Weekday::Mon).fade_weekends(true),
                3 => map.quarters(true),
                4 => map.link_legend(true),
                5 => map.cell(22.0),
                6 => map.loading(true),
                _ => map,
            })
        }
        G::Funnel => {
            let stages: &[(&str, f32)] = match v {
                1 => &[
                    ("Visitors", 12_400.0),
                    ("Leads", 3_100.0),
                    ("Qualified", 900.0),
                    ("Proposals", 240.0),
                    ("Closed", 60.0),
                ],
                2 => &[("Visits", 9_000.0), ("Signups", 2_400.0), ("Paid", 610.0)],
                3 => &[
                    ("Impression", 48_000.0),
                    ("Click", 12_400.0),
                    ("Visit", 6_800.0),
                    ("Signup", 3_200.0),
                    ("Activate", 1_500.0),
                    ("Trial", 820.0),
                    ("Paid", 310.0),
                ],
                _ => &[
                    ("Visitors", 12_400.0),
                    ("Leads", 6_800.0),
                    ("Qualified", 3_200.0),
                    ("Proposals", 1_500.0),
                    ("Closed", 620.0),
                ],
            };
            finish!(FunnelChart::new(stages.iter().copied()))
        }
        G::Candlestick => {
            let (n, drift, sd) = match v {
                1 => (24, -0.9, 4.0),
                2 => (24, 0.3, 9.0),
                3 => (60, 0.5, 3.5),
                _ => (24, 0.8, 4.0),
            };
            // Without its average the noise cannot turn a rising month into a falling one.
            let mut moves = rng.normals(n, 0.0, sd);
            let average = moves.iter().sum::<f32>() / n as f32;
            moves.iter_mut().for_each(|m| *m += drift - average);
            let mut price = 210.0_f32;
            let rows: Vec<(String, f32, f32, f32, f32)> = moves
                .into_iter()
                .enumerate()
                .map(|(i, change)| {
                    let open = price;
                    price += change;
                    let hi = open.max(price) + rng.f() * 3.0;
                    let lo = open.min(price) - rng.f() * 3.0;
                    (format!("D{}", i + 1), open, hi, lo, price)
                })
                .collect();
            finish!(CandlestickChart::new(rows))
        }
        G::Sankey => {
            let (nodes, links): (&[&str], &[(usize, usize, f32)]) = match v {
                1 => (
                    &[
                        "Salary",
                        "Freelance",
                        "Budget",
                        "Rent",
                        "Food",
                        "Transport",
                        "Savings",
                        "Fun",
                    ],
                    &[
                        (0, 2, 4200.0),
                        (1, 2, 1300.0),
                        (2, 3, 1800.0),
                        (2, 4, 900.0),
                        (2, 5, 400.0),
                        (2, 6, 1600.0),
                        (2, 7, 800.0),
                    ],
                ),
                2 => (
                    &["Organic", "Paid", "Referral", "Starter", "Pro"],
                    &[
                        (0, 3, 30.0),
                        (0, 4, 14.0),
                        (1, 3, 12.0),
                        (1, 4, 16.0),
                        (2, 3, 8.0),
                        (2, 4, 10.0),
                    ],
                ),
                3 => (
                    &["A", "B", "C", "X", "Y", "Z"],
                    &[
                        (0, 3, 12.0),
                        (0, 4, 8.0),
                        (0, 5, 6.0),
                        (1, 3, 10.0),
                        (1, 4, 14.0),
                        (1, 5, 5.0),
                        (2, 3, 7.0),
                        (2, 4, 9.0),
                        (2, 5, 11.0),
                    ],
                ),
                _ => (
                    &[
                        "Organic",
                        "Paid",
                        "Referral",
                        "Signup",
                        "Trial",
                        "Paid plan",
                        "Churn",
                    ],
                    &[
                        (0, 3, 40.0),
                        (1, 3, 25.0),
                        (2, 3, 15.0),
                        (3, 4, 60.0),
                        (3, 6, 20.0),
                        (4, 5, 38.0),
                        (4, 6, 22.0),
                    ],
                ),
            };
            finish!(SankeyChart::new(
                nodes.iter().copied(),
                links.iter().copied()
            ))
        }
        G::Composed
        | G::Gantt
        | G::Waterfall
        | G::Lollipop
        | G::Dumbbell
        | G::Uncertainty
        | G::Bump
        | G::Slope
        | G::Diverging => render_compare_viz(arena, theme, g, o),
        G::Histogram | G::Ridgeline | G::Ecdf | G::Beeswarm | G::Violin | G::BoxPlot => {
            render_dist_viz(arena, theme, g, o, &mut rng)
        }
        G::Treemap | G::Scatter | G::Hexbin | G::Density | G::VectorField => {
            render_density_viz(arena, theme, g, o, &mut rng)
        }
        _ => render_flow_viz(arena, theme, g, o, &mut rng),
    }
}
