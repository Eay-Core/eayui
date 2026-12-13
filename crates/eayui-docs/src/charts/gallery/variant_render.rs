//! Renders every variant of the twelve detail-page charts with live options.

use super::entries::G;
use super::samples::{DESKTOP, MOBILE, MONTHS, Rng, month_points};
use super::variants::{Opts, has_legend, is_viz};
use crate::previews::{ACT_CHARTS_GALLERY_SELECT_BASE, ACT_CHARTS_GALLERY_SERIES_BASE};
use eayui_components::{
    CalendarHeatmap, CandlestickChart, Chart, ChartCurve, ChartDirection, ChartDotStyle,
    ChartFillPattern, ChartKind, ChartPieLabelMode, ChartPoint, ChartRadarGrid, ChartSeries,
    FunnelChart, GaugeChart, SankeyChart, Weekday, chart_dark_palette, chart_light_palette,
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
const NET: [f32; 6] = [186.0, -120.0, 237.0, -73.0, 209.0, -140.0];
const RADAR_A: [f32; 6] = [86.0, 70.0, 92.0, 64.0, 78.0, 58.0];
const RADAR_B: [f32; 6] = [60.0, 82.0, 55.0, 74.0, 50.0, 70.0];

fn palette(theme: &EayTheme) -> [Rgba; 5] {
    if theme.is_dark() {
        chart_dark_palette()
    } else {
        chart_light_palette()
    }
}

fn slices(values: [f32; 5], pal: [Rgba; 5]) -> Vec<ChartPoint<'static>> {
    BROWSERS
        .iter()
        .zip(values)
        .zip(pal)
        .map(|((b, v), c)| ChartPoint::new(b.0, v).color(c))
        .collect()
}

/// Renders variant `o.variant` of `g` (one of the twelve detail-page charts).
pub(super) fn variant_chart(arena: &mut UiArena, theme: &EayTheme, g: G, o: &Opts) -> NodeId {
    if is_viz(g) {
        return viz_variant(arena, theme, g, o);
    }
    let chart = chart_variant(arena, theme, g, o);
    chart.build(arena, theme)
}

fn chart_variant(arena: &mut UiArena, theme: &EayTheme, g: G, o: &Opts) -> Chart<'static> {
    let pal = palette(theme);
    let v = o.variant;
    let browser_values = BROWSERS.map(|b| b.1);
    let series = |a: [f32; 6], b: [f32; 6]| {
        Chart::multi_series(
            MONTHS,
            [
                ChartSeries::new("Desktop", pal[0], a)
                    .hidden(o.hidden & 1 != 0)
                    .on_toggle(ACT_CHARTS_GALLERY_SERIES_BASE),
                ChartSeries::new("Mobile", pal[1], b)
                    .hidden(o.hidden & 2 != 0)
                    .on_toggle(ACT_CHARTS_GALLERY_SERIES_BASE + 1),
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
                        .map(|(m, v)| ChartPoint::signed(*m, v)),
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
                series(RADAR_A, RADAR_B)
            } else {
                Chart::new(month_points(RADAR_A))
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
    let mut chart = chart
        .framed(false)
        .size(o.w, o.h)
        .show_grid(o.grid)
        .show_x_axis(o.labels && g != G::LiveLine)
        .show_y_axis(o.labels)
        .show_tooltip(o.tooltip)
        .show_legend(o.legend && has_legend(g, v))
        .animate(o.animate);
    if o.interactive && g != G::LiveLine {
        chart = chart
            .selected(o.selected)
            .on_select_base(ACT_CHARTS_GALLERY_SELECT_BASE);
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
            // Saturday start: weekend rows are Sunday (0) and Saturday (6).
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
            let mut price = 210.0_f32;
            let rows: Vec<(String, f32, f32, f32, f32)> = (0..n)
                .map(|i| {
                    let open = price;
                    price += rng.normal(drift, sd);
                    let hi = open.max(price) + rng.f() * 3.0;
                    let lo = open.min(price) - rng.f() * 3.0;
                    (format!("D{}", i + 1), open, hi, lo, price)
                })
                .collect();
            finish!(CandlestickChart::new(rows))
        }
        _ => {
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
    }
}
