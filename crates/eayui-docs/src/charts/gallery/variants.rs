//! Variants, live options and generated snippets of the gallery charts.

use super::entries::G;
use crate::code_syntax::{CodeSyntax, convert_builder_to_ui_macro};
use std::collections::HashSet;

/// Live prop toggle on the detail page; the discriminant is its bit in `gallery_flags_off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Flag {
    Grid,
    Labels,
    Tooltip,
    Legend,
    Animate,
}

impl Flag {
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Grid => "Grid",
            Self::Labels => "Axes & labels",
            Self::Tooltip => "Tooltip",
            Self::Legend => "Legend",
            Self::Animate => "Animate",
        }
    }
}

/// Everything a variant render needs besides the chart type.
#[derive(Debug, Clone, Copy)]
pub(super) struct Opts {
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) variant: usize,
    pub(super) grid: bool,
    pub(super) labels: bool,
    pub(super) tooltip: bool,
    pub(super) legend: bool,
    pub(super) animate: bool,
    pub(super) id: Option<u64>,
    pub(super) hidden: u8,
    pub(super) selected: Option<usize>,
    /// Wires click-select (off for thumbnails inside clickable cards).
    pub(super) interactive: bool,
}

impl Opts {
    /// Thumbnail/preview options: everything static, axes only when `labels`.
    pub(super) const fn preview(w: f32, h: f32, labels: bool) -> Self {
        Self {
            w,
            h,
            variant: 0,
            grid: labels,
            labels,
            tooltip: false,
            legend: false,
            animate: true,
            id: None,
            hidden: 0,
            selected: None,
            interactive: false,
        }
    }

    /// Detail-page options from the `gallery_flags_off` bitmask.
    pub(super) fn live(w: f32, h: f32, variant: usize, off: u8) -> Self {
        let on = |f: Flag| off & (1 << f as u8) == 0;
        Self {
            w,
            h,
            variant,
            grid: on(Flag::Grid),
            labels: on(Flag::Labels),
            tooltip: on(Flag::Tooltip),
            legend: on(Flag::Legend),
            animate: on(Flag::Animate),
            id: None,
            hidden: 0,
            selected: None,
            interactive: true,
        }
    }
}

/// One named variant: constructor line plus the builder calls that define it.
#[derive(Debug)]
pub(super) struct Variant {
    pub(super) name: &'static str,
    pub(super) head: &'static str,
    pub(super) chain: &'static [&'static str],
}

pub(super) const fn v(
    name: &'static str,
    head: &'static str,
    chain: &'static [&'static str],
) -> Variant {
    Variant { name, head, chain }
}

pub(super) const PTS: &str = "Chart::new(points)";
pub(super) const MULTI: &str = "Chart::multi_series(months, [\n    ChartSeries::new(\"Desktop\", first, desktop),\n    ChartSeries::new(\"Mobile\", second, mobile),\n])";
const TWO_RADARS: &str = "Chart::multi_series(topics, [\n    ChartSeries::new(\"Desktop\", first, ours),\n    ChartSeries::new(\"Mobile\", second, theirs),\n])";
const SCORES: &str = "Chart::new(scores)";
pub(super) const SLICES: &str = "Chart::new(slices)";
const LIVE: &str = "let phase = arena.loop_phase(6.0);\nChart::new(stream_points(phase))";
const LIVE_FAST: &str = "let phase = arena.loop_phase(2.0);\nChart::new(stream_points(phase))";

const LINE: [Variant; 8] = [
    v("Default", PTS, &["kind(ChartKind::Line)"]),
    v(
        "Step",
        PTS,
        &["kind(ChartKind::Line)", "curve(ChartCurve::Step)"],
    ),
    v(
        "Dots",
        PTS,
        &["kind(ChartKind::Line)", "dot_style(ChartDotStyle::Dot)"],
    ),
    v(
        "Labels",
        PTS,
        &[
            "kind(ChartKind::Line)",
            "dot_style(ChartDotStyle::Dot)",
            "show_values(true)",
        ],
    ),
    v("Multiple", MULTI, &["kind(ChartKind::Line)"]),
    v(
        "Colored dots",
        SLICES,
        &["kind(ChartKind::Line)", "dot_style(ChartDotStyle::Colored)"],
    ),
    v("Wave", PTS, &["kind(ChartKind::Wave)"]),
    v(
        "Right to left",
        PTS,
        &["kind(ChartKind::Line)", "direction(ChartDirection::Rtl)"],
    ),
];
const AREA: [Variant; 6] = [
    v("Default", PTS, &["kind(ChartKind::Area)"]),
    v(
        "Step",
        PTS,
        &["kind(ChartKind::Area)", "curve(ChartCurve::Step)"],
    ),
    v(
        "Gradient",
        PTS,
        &[
            "kind(ChartKind::Area)",
            "pattern(ChartFillPattern::Gradient)",
        ],
    ),
    v("Multiple", MULTI, &["kind(ChartKind::Area)"]),
    v("Stacked", MULTI, &["kind(ChartKind::StackedArea)"]),
    v("Wave", PTS, &["kind(ChartKind::Wave)"]),
];
const BAR: [Variant; 9] = [
    v("Default", PTS, &["kind(ChartKind::Bar)"]),
    v("Horizontal", PTS, &["kind(ChartKind::HorizontalBar)"]),
    v("Grouped", MULTI, &["kind(ChartKind::GroupedBar)"]),
    v("Stacked", MULTI, &["kind(ChartKind::StackedBar)"]),
    v(
        "Negative",
        "Chart::new(net_change)",
        &["kind(ChartKind::NegativeBar)"],
    ),
    v(
        "Labels",
        PTS,
        &["kind(ChartKind::Bar)", "show_values(true)"],
    ),
    v(
        "Active",
        PTS,
        &[
            "kind(ChartKind::Bar)",
            "active_index(Some(selected))",
            "on_select(Msg::Pick)",
        ],
    ),
    v(
        "Right to left",
        PTS,
        &["kind(ChartKind::Bar)", "direction(ChartDirection::Rtl)"],
    ),
    v("Sparkline", PTS, &["kind(ChartKind::Sparkline)"]),
];
const PIE: [Variant; 5] = [
    v("Default", SLICES, &["kind(ChartKind::Pie)"]),
    v(
        "Separated",
        SLICES,
        &["kind(ChartKind::Pie)", "pie_gap(5.0)"],
    ),
    v(
        "Labels",
        SLICES,
        &[
            "kind(ChartKind::Pie)",
            "pie_labels(ChartPieLabelMode::Outside)",
        ],
    ),
    v(
        "Three",
        "Chart::new(three_slices)",
        &["kind(ChartKind::Pie)"],
    ),
    v(
        "Interactive",
        SLICES,
        &[
            "kind(ChartKind::Pie)",
            "active_index(Some(selected))",
            "on_select(Msg::Pick)",
        ],
    ),
];
const RING: [Variant; 6] = [
    v("Default", SLICES, &["kind(ChartKind::Donut)"]),
    v(
        "Center metric",
        SLICES,
        &[
            "kind(ChartKind::Donut)",
            "center_metric(\"925\", \"Visitors\")",
        ],
    ),
    v(
        "Thin",
        SLICES,
        &["kind(ChartKind::Donut)", "donut_inner_ratio(0.74)"],
    ),
    v(
        "Separated",
        SLICES,
        &["kind(ChartKind::Donut)", "pie_gap(5.0)"],
    ),
    v(
        "Nested",
        SLICES,
        &["kind(ChartKind::Donut)", "inner_ring(last_month)"],
    ),
    v(
        "Interactive",
        SLICES,
        &[
            "kind(ChartKind::Donut)",
            "active_index(Some(selected))",
            "on_select(Msg::Pick)",
            "center_metric(value, name)",
        ],
    ),
];
const RADAR: [Variant; 6] = [
    v("Default", SCORES, &["kind(ChartKind::Radar)"]),
    v(
        "Filled grid",
        SCORES,
        &[
            "kind(ChartKind::Radar)",
            "radar_grid(ChartRadarGrid::PolygonFilled)",
        ],
    ),
    v(
        "Circle",
        SCORES,
        &[
            "kind(ChartKind::Radar)",
            "radar_grid(ChartRadarGrid::Circle)",
        ],
    ),
    v(
        "Lines only",
        SCORES,
        &[
            "kind(ChartKind::Radar)",
            "radar_fill_alpha(0.0)",
            "dot_style(ChartDotStyle::Ring)",
        ],
    ),
    v(
        "No grid",
        SCORES,
        &["kind(ChartKind::Radar)", "radar_grid(ChartRadarGrid::None)"],
    ),
    v("Multiple", TWO_RADARS, &["kind(ChartKind::Radar)"]),
];
const LIVE_LINE: [Variant; 5] = [
    v("Smooth", LIVE, &["kind(ChartKind::Line)"]),
    v(
        "Step",
        LIVE,
        &["kind(ChartKind::Line)", "curve(ChartCurve::Step)"],
    ),
    v(
        "Area",
        LIVE,
        &[
            "kind(ChartKind::Area)",
            "pattern(ChartFillPattern::Gradient)",
        ],
    ),
    v("Wave", LIVE, &["kind(ChartKind::Wave)"]),
    v("Fast", LIVE_FAST, &["kind(ChartKind::Line)"]),
];
const GAUGE: [Variant; 5] = [
    v(
        "Default",
        "GaugeChart::new(72.0, 0.0, 100.0)",
        &["caption(\"CPU load\")"],
    ),
    v(
        "Continuous",
        "GaugeChart::new(72.0, 0.0, 100.0)",
        &["caption(\"CPU load\")", "segments(1)"],
    ),
    v(
        "Coarse",
        "GaugeChart::new(72.0, 0.0, 100.0)",
        &["caption(\"CPU load\")", "segments(12)"],
    ),
    v(
        "Empty",
        "GaugeChart::new(8.0, 0.0, 100.0)",
        &["caption(\"Idle\")"],
    ),
    v(
        "Full",
        "GaugeChart::new(97.0, 0.0, 100.0)",
        &["caption(\"Disk\")"],
    ),
];
const HEATMAP: [Variant; 7] = [
    v(
        "Year",
        "CalendarHeatmap::new(daily_counts)",
        &["starts(Weekday::Sat, 10)"],
    ),
    v(
        "Patterns",
        "CalendarHeatmap::new(daily_counts)",
        &["starts(Weekday::Sat, 10)", "hatch(true)"],
    ),
    v(
        "Weekdays",
        "CalendarHeatmap::new(daily_counts)",
        &[
            "starts(Weekday::Sat, 10)",
            "week_start(Weekday::Mon)",
            "fade_weekends(true)",
        ],
    ),
    v(
        "Quarters",
        "CalendarHeatmap::new(daily_counts)",
        &["starts(Weekday::Sat, 10)", "quarters(true)"],
    ),
    v(
        "Legend",
        "CalendarHeatmap::new(daily_counts)",
        &["starts(Weekday::Sat, 10)", "link_legend(true)"],
    ),
    v(
        "Scroll",
        "CalendarHeatmap::new(daily_counts)",
        &["starts(Weekday::Sat, 10)", "cell(22.0)"],
    ),
    v(
        "Loading",
        "CalendarHeatmap::new(daily_counts)",
        &["starts(Weekday::Sat, 10)", "loading(true)"],
    ),
];
const FUNNEL: [Variant; 4] = [
    v("Default", "FunnelChart::new(pipeline)", &[]),
    v("Steep", "FunnelChart::new(leaky_pipeline)", &[]),
    v(
        "Three stages",
        "FunnelChart::new([(\"Visits\", 9_000.0), (\"Signups\", 2_400.0), (\"Paid\", 610.0)])",
        &[],
    ),
    v("Seven stages", "FunnelChart::new(long_pipeline)", &[]),
];
const CANDLESTICK: [Variant; 4] = [
    v("Default", "CandlestickChart::new(ohlc_rows)", &[]),
    v("Bearish", "CandlestickChart::new(falling_rows)", &[]),
    v("Volatile", "CandlestickChart::new(volatile_rows)", &[]),
    v("60 days", "CandlestickChart::new(two_months)", &[]),
];
const SANKEY: [Variant; 4] = [
    v(
        "Default",
        "SankeyChart::new(funnel_nodes, funnel_links)",
        &[],
    ),
    v(
        "Budget",
        "SankeyChart::new(budget_nodes, budget_links)",
        &[],
    ),
    v(
        "Two layers",
        "SankeyChart::new(channels_and_plans, plan_links)",
        &[],
    ),
    v("Mesh", "SankeyChart::new(mesh_nodes, mesh_links)", &[]),
];

/// Variants for `g` — every gallery entry has a full interactive detail page.
pub(super) fn variants(g: G) -> &'static [Variant] {
    match g {
        G::Line => &LINE,
        G::Area => &AREA,
        G::Bar => &BAR,
        G::Pie => &PIE,
        G::Ring => &RING,
        G::Radar => &RADAR,
        G::LiveLine => &LIVE_LINE,
        G::Gauge => &GAUGE,
        G::Heatmap => &HEATMAP,
        G::Funnel => &FUNNEL,
        G::Candlestick => &CANDLESTICK,
        G::Sankey => &SANKEY,
        other => super::variants_more::more_variants(other),
    }
}

/// Whether `g` is built with `eayui_components::Chart` (`false` for `viz::*` and `TreemapCanvas`).
pub(super) const fn is_chart_widget(g: G) -> bool {
    matches!(
        g,
        G::Line
            | G::Area
            | G::Bar
            | G::Pie
            | G::Ring
            | G::Radar
            | G::LiveLine
            | G::Sparkline
            | G::Radial
            | G::StackedArea
            | G::GroupedBar
            | G::HorizontalBar
    )
}

/// `viz` charts take `show_labels`, `show_tooltip`, `id`, and `animate` instead of `Chart` props.
pub(super) const fn is_viz(g: G) -> bool {
    !is_chart_widget(g) && !matches!(g, G::Treemap)
}

/// Whether the variant renders a legend (multi-series or slices).
pub(super) fn has_legend(g: G, variant: usize) -> bool {
    matches!(g, G::Pie | G::Ring)
        || (g == G::Radial && variant < 3)
        || variants(g)
            .get(variant)
            .is_some_and(|v| v.head.starts_with("Chart::multi_series"))
}

/// Live toggles that change something for this chart variant.
pub(super) fn flags_for(g: G, variant: usize) -> Vec<Flag> {
    if g == G::Treemap {
        return Vec::new();
    }
    let mut flags = match g {
        _ if is_viz(g) => vec![Flag::Labels, Flag::Tooltip],
        G::Pie | G::Ring | G::Radial | G::Sparkline => vec![Flag::Tooltip],
        G::Radar => vec![Flag::Labels, Flag::Tooltip],
        _ => vec![Flag::Grid, Flag::Labels, Flag::Tooltip],
    };
    if has_legend(g, variant) {
        flags.push(Flag::Legend);
    }
    flags.push(Flag::Animate);
    flags
}

/// Size printed in the snippets, and drawn on wide stages.
pub(super) const fn snippet_size(g: G) -> (f32, f32) {
    match g {
        // A sparkline is meant to sit next to a number.
        G::Sparkline => (240.0, 64.0),
        _ => (640.0, 320.0),
    }
}

/// Builder expression that draws what the stage shows.
pub(super) fn variant_code(g: G, o: &Opts) -> String {
    let Some(var) = variants(g).get(o.variant) else {
        return String::new();
    };
    let mut calls: Vec<String> = var.chain.iter().map(|s| (*s).to_string()).collect();
    if g == G::Sparkline {
        calls.push("framed(false)".into());
        for part in ["x_axis", "y_axis", "grid"] {
            calls.push(format!("show_{part}(false)"));
        }
    }
    if g != G::Treemap {
        let (w, h) = snippet_size(g);
        calls.push(format!("size({w:.1}, {h:.1})"));
    }
    let multi = var.head.starts_with("Chart::multi_series");
    for f in flags_for(g, o.variant) {
        let on = match f {
            Flag::Grid => o.grid,
            Flag::Labels => o.labels,
            Flag::Tooltip => o.tooltip,
            Flag::Legend => o.legend,
            Flag::Animate => o.animate,
        };
        match (f, on, is_viz(g)) {
            (Flag::Grid, false, _) => calls.push("show_grid(false)".into()),
            (Flag::Labels, false, true) => calls.push("show_labels(false)".into()),
            (Flag::Labels, false, false) => {
                calls.extend(["show_x_axis(false)".into(), "show_y_axis(false)".into()]);
            }
            (Flag::Tooltip, false, _) => calls.push("show_tooltip(false)".into()),
            // Only charts with several series have a legend by default.
            (Flag::Legend, on, _) if on != multi => calls.push(format!("show_legend({on})")),
            (Flag::Animate, true, _) => calls.push("id(1)".into()),
            (Flag::Animate, false, _) => calls.push("animate(false)".into()),
            _ => {}
        }
    }
    if let Some(i) = o.selected
        && (g == G::Treemap || is_chart_widget(g))
        && !var.chain.iter().any(|c| c.contains("Some(selected)"))
    {
        calls.push(format!("selected(Some({i}))"));
    }
    let mut out = String::from(var.head);
    // Series switched off in the legend.
    for (bit, name) in ["desktop", "mobile"].iter().enumerate() {
        if o.hidden & 1 << bit != 0 {
            out = out.replace(&format!(", {name})"), &format!(", {name}).hidden(true)"));
        }
    }
    for call in calls {
        out.push_str("\n    .");
        out.push_str(&call);
    }
    out.push_str("\n    .build(arena, theme)");
    out
}

/// The whole snippet for `o`, ready to paste: import, sample data, then the chart.
pub(super) fn full_code(g: G, o: &Opts, syntax: CodeSyntax) -> String {
    let code = variant_code(g, o);
    let data: Vec<&str> = sample_data(&code).collect();
    let mut out = String::from("use eayui_components::*;\n");
    if code.contains("Rgba::") || data.iter().any(|d| d.contains("Rgba::")) {
        out.push_str("use eayui_core::Rgba;\n");
    }
    out.push('\n');
    for data in data {
        out.push_str(data);
        out.push('\n');
    }
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str(&match syntax {
        CodeSyntax::Builder => code,
        CodeSyntax::UiMacro => convert_builder_to_ui_macro(&code),
    });
    out
}

/// Statements of `snippet_data.txt` whose name `code` uses, in the order of the file.
fn sample_data(code: &str) -> impl Iterator<Item = &'static str> {
    let words: HashSet<String> = code
        .lines()
        // A method may share its name with a list, as `.segments(12)` does.
        .map(|line| match line.trim().strip_prefix('.') {
            Some(call) => call.split_once('(').map_or(call, |(_, args)| args),
            None => line,
        })
        .flat_map(|line| line.split(|c: char| !c.is_alphanumeric() && c != '_'))
        .map(str::to_string)
        .collect();
    // `center` is the one entry that defines names of its own.
    let center = words.contains("name") && words.contains("value");
    include_str!("snippet_data.txt")
        .split("== ")
        .filter_map(|block| block.split_once('\n'))
        .filter(move |(name, _)| words.contains(*name) || (center && *name == "center"))
        .map(|(_, data)| data.trim_end())
}
