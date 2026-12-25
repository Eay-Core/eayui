//! Live variant renderers for Comparison and Business `viz` charts
//! (9 chart types: Composed, Gantt, Waterfall, Lollipop, Dumbbell,
//! Uncertainty, Bump, Slope, Diverging).

use super::entries::G;
use super::samples::{DAYS, DESKTOP, MOBILE, MONTHS};
use super::variants::Opts;
use eayui_components::{
    BumpChart, ComposedChart, DivergingBarChart, DumbbellChart, ErrorBarChart, GanttChart,
    LollipopChart, SlopeChart, WaterfallChart,
};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

macro_rules! finish_viz {
    ($arena:expr, $theme:expr, $o:expr, $chart:expr) => {{
        let chart = $chart
            .size($o.w, $o.h)
            .show_labels($o.labels)
            .show_tooltip($o.tooltip)
            .animate($o.animate);
        match $o.id {
            Some(id) => chart.id(id),
            None => chart,
        }
        .build($arena, $theme)
    }};
}

/// Renders variants for Comparison and Business `viz` charts.
pub(super) fn render_compare_viz(arena: &mut UiArena, theme: &EayTheme, g: G, o: &Opts) -> NodeId {
    let v = o.variant;
    let custom_pal = [
        Rgba::hex(0x8B5CF6),
        Rgba::hex(0x10B981),
        Rgba::hex(0xF59E0B),
        Rgba::hex(0xEC4899),
        Rgba::hex(0x06B6D4),
    ];
    match g {
        G::Composed => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                ComposedChart::new([
                    ("Q1", 410.0, 220.0),
                    ("Q2", 485.0, 270.0),
                    ("Q3", 530.0, 310.0),
                    ("Q4", 620.0, 395.0),
                ])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                ComposedChart::new([
                    ("Mon", 140.0, 120.0),
                    ("Tue", 195.0, 145.0),
                    ("Wed", 220.0, 160.0),
                    ("Thu", 185.0, 155.0),
                    ("Fri", 240.0, 175.0),
                    ("Sat", 110.0, 130.0),
                    ("Sun", 95.0, 125.0),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                ComposedChart::new(
                    MONTHS
                        .iter()
                        .zip(DESKTOP.iter().zip(MOBILE))
                        .map(|(m, (b, l))| (*m, *b, l)),
                )
                .colors([Rgba::hex(0xF59E0B), Rgba::hex(0x06B6D4)])
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                ComposedChart::new(
                    MONTHS
                        .iter()
                        .zip(DESKTOP.iter().zip(MOBILE))
                        .map(|(m, (b, l))| (*m, *b, l)),
                )
            ),
        },
        G::Gantt => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                GanttChart::new([
                    ("API Schema", 0.0, 3.0),
                    ("Auth Layer", 2.0, 6.0),
                    ("UI Shell", 3.0, 9.0),
                    ("Charts GPU", 5.0, 11.0),
                    ("QA & Perf", 9.0, 14.0),
                ])
                .today(6.0)
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                GanttChart::new([
                    ("Research", 0.0, 3.0),
                    ("Design", 2.0, 6.0),
                    ("Build", 5.0, 12.0),
                    ("QA", 10.0, 14.0),
                    ("Launch", 13.0, 15.0),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                GanttChart::new([
                    ("RFC", 0.0, 4.0),
                    ("Core", 3.0, 11.0),
                    ("WASM", 6.0, 15.0),
                    ("Shaders", 8.0, 16.0),
                    ("Docs", 11.0, 20.0),
                    ("Bench", 14.0, 19.0),
                    ("RC", 18.0, 22.0),
                    ("Ship", 21.0, 24.0),
                ])
                .today(14.0)
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                GanttChart::new([
                    ("Research", 0.0, 3.0),
                    ("Design", 2.0, 6.0),
                    ("Build", 5.0, 12.0),
                    ("QA", 10.0, 14.0),
                    ("Launch", 13.0, 15.0),
                ])
                .today(8.0)
            ),
        },
        G::Waterfall => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                WaterfallChart::new([
                    ("Start", 280.0),
                    ("New", 95.0),
                    ("Expand", 64.0),
                    ("Contract", -28.0),
                    ("Churn", -42.0),
                ])
                .total("End MRR")
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                WaterfallChart::new([
                    ("Revenue", 420.0),
                    ("COGS", -160.0),
                    ("Payroll", -120.0),
                    ("Services", 90.0),
                    ("Tax", -45.0),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                WaterfallChart::new([
                    ("Opening", 310.0),
                    ("Operating", 185.0),
                    ("CapEx", -92.0),
                    ("Financing", 40.0),
                    ("FX", -18.0),
                ])
                .total("Closing")
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                WaterfallChart::new([
                    ("Revenue", 420.0),
                    ("COGS", -160.0),
                    ("Payroll", -120.0),
                    ("Services", 90.0),
                    ("Tax", -45.0),
                ])
                .total("Net")
            ),
        },
        G::Lollipop => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                LollipopChart::new([
                    ("Rust", 98.0),
                    ("C++", 94.0),
                    ("Zig", 91.0),
                    ("Go", 82.0),
                    ("Swift", 78.0),
                    ("Java", 72.0),
                    ("Node", 64.0),
                    ("Python", 48.0),
                ])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                LollipopChart::new(
                    MONTHS
                        .iter()
                        .zip([42.0, 58.0, 51.0, 67.0, 74.0, 89.0])
                        .map(|(m, val)| (*m, val)),
                )
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                LollipopChart::new(
                    DAYS.iter()
                        .zip([82.0, 94.0, 88.0, 97.0, 76.0, 41.0, 37.0])
                        .map(|(d, val)| (*d, val)),
                )
                .colors([Rgba::hex(0x10B981)])
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                LollipopChart::new(
                    DAYS.iter()
                        .zip([82.0, 94.0, 88.0, 97.0, 76.0, 41.0, 37.0])
                        .map(|(d, val)| (*d, val)),
                )
            ),
        },
        G::Dumbbell => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                DumbbellChart::new([
                    ("Auth", 142.0, 48.0),
                    ("Search", 210.0, 74.0),
                    ("Checkout", 185.0, 62.0),
                    ("Feed", 160.0, 51.0),
                    ("Billing", 124.0, 39.0),
                ])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                DumbbellChart::new([
                    ("Onboarding", 18.0, 36.0),
                    ("Export", 34.0, 21.0),
                    ("Filters", 14.0, 29.0),
                    ("Alerts", 27.0, 19.0),
                    ("Shortcuts", 9.0, 25.0),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                DumbbellChart::new([
                    ("Search", 12.0, 31.0),
                    ("Payments", 22.0, 28.0),
                    ("Feed", 35.0, 18.0),
                    ("Profile", 9.0, 24.0),
                    ("Settings", 15.0, 21.0),
                ])
                .colors([Rgba::hex(0x8B5CF6), Rgba::hex(0x10B981)])
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                DumbbellChart::new([
                    ("Search", 12.0, 31.0),
                    ("Payments", 22.0, 28.0),
                    ("Feed", 35.0, 18.0),
                    ("Profile", 9.0, 24.0),
                    ("Settings", 15.0, 21.0),
                ])
            ),
        },
        G::Uncertainty => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                ErrorBarChart::new([
                    ("v4.1", 0.86, 0.84, 0.88),
                    ("v4.2", 0.89, 0.87, 0.91),
                    ("v4.3", 0.91, 0.90, 0.92),
                    ("v4.4", 0.93, 0.92, 0.94),
                    ("v4.5", 0.95, 0.94, 0.96),
                ])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                ErrorBarChart::new([
                    ("US-East", 42.0, 36.0, 68.0),
                    ("EU-West", 54.0, 44.0, 89.0),
                    ("AP-South", 68.0, 52.0, 118.0),
                    ("Edge", 24.0, 20.0, 38.0),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                ErrorBarChart::new([
                    ("Model A", 0.72, 0.64, 0.80),
                    ("Model B", 0.78, 0.73, 0.83),
                    ("Model C", 0.66, 0.55, 0.74),
                    ("Model D", 0.84, 0.80, 0.88),
                    ("Model E", 0.70, 0.61, 0.77),
                ])
                .colors([Rgba::hex(0xF59E0B)])
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                ErrorBarChart::new([
                    ("Model A", 0.72, 0.64, 0.80),
                    ("Model B", 0.78, 0.73, 0.83),
                    ("Model C", 0.66, 0.55, 0.74),
                    ("Model D", 0.84, 0.80, 0.88),
                    ("Model E", 0.70, 0.61, 0.77),
                ])
            ),
        },
        G::Bump => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                BumpChart::new(
                    ["Q1", "Q2", "Q3", "Q4", "Q5"],
                    [
                        ("eayui", vec![4, 3, 2, 1, 1]),
                        ("React", vec![1, 1, 1, 2, 2]),
                        ("Vue", vec![2, 2, 3, 3, 4]),
                        ("Svelte", vec![3, 4, 4, 4, 3]),
                    ],
                )
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                BumpChart::new(
                    ["W1", "W2", "W3", "W4", "W5", "W6"],
                    [
                        ("Alpha", vec![1, 3, 2, 1, 2, 1]),
                        ("Beta", vec![2, 1, 4, 3, 1, 2]),
                        ("Gamma", vec![4, 2, 1, 2, 3, 4]),
                        ("Delta", vec![3, 4, 3, 5, 4, 3]),
                        ("Nova", vec![6, 5, 6, 4, 5, 5]),
                        ("Pulse", vec![5, 6, 5, 6, 6, 6]),
                    ],
                )
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                BumpChart::new(
                    ["2021", "2022", "2023", "2024", "2025", "2026"],
                    [
                        ("TypeScript", vec![2, 1, 1, 2, 1, 1]),
                        ("Python", vec![1, 2, 2, 1, 2, 2]),
                        ("Rust", vec![5, 4, 3, 3, 3, 3]),
                        ("Go", vec![3, 3, 4, 5, 4, 5]),
                        ("Java", vec![4, 5, 5, 4, 5, 4]),
                    ],
                )
                .colors(custom_pal)
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                BumpChart::new(
                    ["2021", "2022", "2023", "2024", "2025", "2026"],
                    [
                        ("TypeScript", vec![2, 1, 1, 2, 1, 1]),
                        ("Python", vec![1, 2, 2, 1, 2, 2]),
                        ("Rust", vec![5, 4, 3, 3, 3, 3]),
                        ("Go", vec![3, 3, 4, 5, 4, 5]),
                        ("Java", vec![4, 5, 5, 4, 5, 4]),
                    ],
                )
            ),
        },
        G::Slope => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                SlopeChart::new(
                    ("Q1", "Q4"),
                    [
                        ("NA", 48.0, 44.0),
                        ("EMEA", 26.0, 31.0),
                        ("APAC", 18.0, 29.0),
                        ("LATAM", 8.0, 12.0),
                    ],
                )
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                SlopeChart::new(
                    ("Before", "After"),
                    [
                        ("Search", 32.0, 64.0),
                        ("Palette", 14.0, 49.0),
                        ("Filters", 28.0, 41.0),
                        ("Export", 22.0, 19.0),
                        ("Themes", 12.0, 38.0),
                    ],
                )
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                SlopeChart::new(
                    ("2023", "2024"),
                    [
                        ("Web", 42.0, 58.0),
                        ("iOS", 35.0, 31.0),
                        ("Android", 28.0, 37.0),
                        ("Desktop", 19.0, 14.0),
                        ("API", 11.0, 24.0),
                    ],
                )
                .colors(custom_pal)
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                SlopeChart::new(
                    ("2023", "2024"),
                    [
                        ("Web", 42.0, 58.0),
                        ("iOS", 35.0, 31.0),
                        ("Android", 28.0, 37.0),
                        ("Desktop", 19.0, 14.0),
                        ("API", 11.0, 24.0),
                    ],
                )
            ),
        },
        _ => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                DivergingBarChart::new([
                    ("Performance is fast", vec![3.0, 6.0, 10.0, 42.0, 39.0]),
                    ("Docs are clear", vec![5.0, 10.0, 16.0, 40.0, 29.0]),
                    ("API is ergonomic", vec![6.0, 11.0, 14.0, 38.0, 31.0]),
                    ("Migration was easy", vec![12.0, 18.0, 22.0, 30.0, 18.0]),
                ])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                DivergingBarChart::new([
                    ("Strict linting", vec![28.0, 16.0, 6.0, 20.0, 30.0]),
                    ("Dark default", vec![24.0, 14.0, 8.0, 22.0, 32.0]),
                    ("Dense tables", vec![32.0, 18.0, 6.0, 18.0, 26.0]),
                    ("Zero animations", vec![36.0, 18.0, 8.0, 16.0, 22.0]),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                DivergingBarChart::new([
                    ("Would recommend", vec![2.0, 4.0, 8.0, 38.0, 48.0]),
                    ("Reliable builds", vec![1.0, 5.0, 10.0, 40.0, 44.0]),
                    ("Clear error msgs", vec![3.0, 6.0, 12.0, 42.0, 37.0]),
                    ("Great theme tokens", vec![2.0, 5.0, 9.0, 36.0, 48.0]),
                ])
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                DivergingBarChart::new([
                    ("I know what's expected", vec![4.0, 8.0, 12.0, 46.0, 30.0]),
                    ("My manager supports me", vec![8.0, 12.0, 18.0, 38.0, 24.0]),
                    (
                        "I have the tools I need",
                        vec![10.0, 16.0, 20.0, 34.0, 20.0]
                    ),
                    (
                        "Workload is sustainable",
                        vec![18.0, 22.0, 20.0, 26.0, 14.0]
                    ),
                    (
                        "Pay is fair for my role",
                        vec![14.0, 20.0, 24.0, 28.0, 14.0]
                    ),
                ])
            ),
        },
    }
}
