//! Registry of every chart type shown in the `/charts` gallery.

/// Gallery filter categories (index `0` in the UI is "All types").
pub(super) const CATEGORIES: [&str; 7] = [
    "Basic",
    "Comparison",
    "Distribution",
    "Density",
    "Business",
    "Hierarchy",
    "Flow",
];

/// Chart type rendered by a gallery card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum G {
    Line,
    Area,
    Bar,
    Pie,
    Ring,
    Gauge,
    Heatmap,
    Funnel,
    Candlestick,
    Sankey,
    Radar,
    LiveLine,
    Composed,
    Scatter,
    Sunburst,
    Gantt,
    Waterfall,
    Lollipop,
    Dumbbell,
    Uncertainty,
    Bump,
    Slope,
    Sparkline,
    Radial,
    Treemap,
    Tree,
    Network,
    Waffle,
    Marimekko,
    Stream,
    Diverging,
    Histogram,
    Ridgeline,
    Ecdf,
    Beeswarm,
    Violin,
    BoxPlot,
    Hexbin,
    Density,
    VectorField,
    StackedArea,
    GroupedBar,
    HorizontalBar,
}

/// One gallery card: display name, category index, blurb, and builder snippet.
pub(super) struct Entry {
    pub(super) kind: G,
    pub(super) name: &'static str,
    pub(super) cat: usize,
    pub(super) blurb: &'static str,
    pub(super) code: &'static str,
}

const fn e(
    kind: G,
    name: &'static str,
    cat: usize,
    blurb: &'static str,
    code: &'static str,
) -> Entry {
    Entry {
        kind,
        name,
        cat,
        blurb,
        code,
    }
}

/// All gallery entries in "popular first" order.
pub(super) const ENTRIES: [Entry; 43] = [
    e(
        G::Line,
        "Line chart",
        0,
        "Smooth, step, multi-series, wave, or RTL trends.",
        "Chart::new(points)\n    .kind(ChartKind::Line)\n    .curve(ChartCurve::Smooth)\n    .build(arena, theme)",
    ),
    e(
        G::Area,
        "Area chart",
        0,
        "Filled trend — step, gradient, overlapping, stacked, or wave.",
        "Chart::new(points)\n    .kind(ChartKind::Area)\n    .build(arena, theme)",
    ),
    e(
        G::Bar,
        "Bar chart",
        0,
        "Vertical, horizontal, grouped, stacked, negative, or sparkline.",
        "Chart::new(points)\n    .kind(ChartKind::Bar)\n    .build(arena, theme)",
    ),
    e(
        G::Pie,
        "Pie chart",
        0,
        "Part-to-whole wedges — separated, labeled, or interactive.",
        "Chart::new(slices)\n    .kind(ChartKind::Pie)\n    .build(arena, theme)",
    ),
    e(
        G::Ring,
        "Ring chart",
        0,
        "Donut with KPI hole, thin ring, nested ring, or click-select.",
        "Chart::new(slices)\n    .kind(ChartKind::Donut)\n    .center_metric(\"12,100\", \"Visitors\")\n    .build(arena, theme)",
    ),
    e(
        G::Gauge,
        "Gauge",
        4,
        "240° gauge — continuous, coarse ticks, empty, or full.",
        "GaugeChart::new(72.0, 0.0, 100.0)\n    .caption(\"CPU load\")\n    .build(arena, theme)",
    ),
    e(
        G::Heatmap,
        "Heatmap",
        3,
        "One cell per day, one column per week.",
        "CalendarHeatmap::new(daily_counts)\n    .starts(Weekday::Sat, 10)\n    .build(arena, theme)",
    ),
    e(
        G::Funnel,
        "Funnel chart",
        4,
        "Conversion funnel — steep, short, or seven stages.",
        "FunnelChart::new([(\"Visitors\", 12_400.0), (\"Leads\", 6_800.0), (\"Closed\", 620.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Candlestick,
        "Candlestick chart",
        4,
        "Open / high / low / close price candles.",
        "CandlestickChart::new(ohlc_rows)\n    .build(arena, theme)",
    ),
    e(
        G::Sankey,
        "Sankey diagram",
        6,
        "Value-weighted flows — budget, two layers, or a mesh.",
        "SankeyChart::new(nodes, [(0, 2, 40.0), (1, 2, 25.0), (2, 3, 50.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Radar,
        "Radar chart",
        0,
        "Multi-axis polygon — circle grid, lines only, or two series.",
        "Chart::new(points)\n    .kind(ChartKind::Radar)\n    .build(arena, theme)",
    ),
    e(
        G::LiveLine,
        "Live line chart",
        0,
        "Streaming line — step, area, wave, or faster scroll.",
        "let phase = arena.loop_phase(4.0);\nChart::new(stream_points(phase))\n    .kind(ChartKind::Line)\n    .build(arena, theme)",
    ),
    e(
        G::Composed,
        "Composed chart",
        1,
        "Bars and a smooth line on one axis.",
        "ComposedChart::new([(\"Jan\", 186.0, 80.0), (\"Feb\", 305.0, 200.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Scatter,
        "Scatter chart",
        3,
        "Numeric x/y correlation, multi-series.",
        "ScatterChart::new(points)\n    .series(more_points)\n    .build(arena, theme)",
    ),
    e(
        G::Sunburst,
        "Sunburst chart",
        5,
        "Hierarchy as concentric rings.",
        "SunburstChart::new([(\"Web\", None, 0.0), (\"Docs\", Some(0), 40.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Gantt,
        "Gantt chart",
        4,
        "Task timeline with a today marker.",
        "GanttChart::new([(\"Design\", 0.0, 4.0), (\"Build\", 3.0, 9.0)])\n    .today(5.0)\n    .build(arena, theme)",
    ),
    e(
        G::Waterfall,
        "Waterfall chart",
        1,
        "Running total of gains and losses.",
        "WaterfallChart::new([(\"Revenue\", 420.0), (\"COGS\", -160.0)])\n    .total(\"Net\")\n    .build(arena, theme)",
    ),
    e(
        G::Lollipop,
        "Lollipop chart",
        1,
        "Minimal stems with dot caps.",
        "LollipopChart::new([(\"Mon\", 82.0), (\"Tue\", 94.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Dumbbell,
        "Dumbbell chart",
        1,
        "Before/after gap per row.",
        "DumbbellChart::new([(\"Search\", 12.0, 31.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Uncertainty,
        "Uncertainty chart",
        2,
        "Means with confidence whiskers.",
        "ErrorBarChart::new([(\"Model A\", 0.72, 0.64, 0.80)])\n    .build(arena, theme)",
    ),
    e(
        G::Bump,
        "Bump chart",
        1,
        "Rank changes over periods.",
        "BumpChart::new(years, [(\"Rust\", vec![4, 3, 2, 1])])\n    .build(arena, theme)",
    ),
    e(
        G::Slope,
        "Slope chart",
        1,
        "How each item moved between two states.",
        "SlopeChart::new((\"2023\", \"2024\"), [(\"Web\", 42.0, 58.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Sparkline,
        "Sparkline",
        0,
        "Word-sized trend for KPI tiles.",
        "Chart::new(points)\n    .kind(ChartKind::Area)\n    .framed(false)\n    .show_x_axis(false)\n    .show_y_axis(false)\n    .show_grid(false)\n    .build(arena, theme)",
    ),
    e(
        G::Radial,
        "Radial chart",
        0,
        "Concentric progress rings.",
        "Chart::new(points)\n    .kind(ChartKind::Radial)\n    .radial_mode(ChartRadialMode::Rings)\n    .build(arena, theme)",
    ),
    e(
        G::Treemap,
        "Treemap",
        5,
        "Nested rectangles sized by weight.",
        "TreemapCanvas::new(&items, width, height)\n    .build(arena, theme)",
    ),
    e(
        G::Tree,
        "Tree chart",
        6,
        "Tidy left-to-right hierarchy.",
        "TreeChart::new([(\"Platform\", None), (\"API\", Some(0))])\n    .build(arena, theme)",
    ),
    e(
        G::Network,
        "Network chart",
        6,
        "Force-directed node-link graph.",
        "NetworkChart::new(nodes, edges)\n    .groups(groups)\n    .build(arena, theme)",
    ),
    e(
        G::Waffle,
        "Waffle chart",
        5,
        "100 cells, one per percent.",
        "WaffleChart::new([(\"Chrome\", 62.0), (\"Safari\", 21.0)])\n    .build(arena, theme)",
    ),
    e(
        G::Marimekko,
        "Marimekko chart",
        5,
        "Variable-width 100% stacked columns.",
        "MarimekkoChart::new(segments, [(\"NA\", vec![40.0, 25.0, 35.0])])\n    .build(arena, theme)",
    ),
    e(
        G::Stream,
        "Stream chart",
        6,
        "Stacked layers around a centred baseline.",
        "StreamChart::new(months, [(\"Rock\", rock), (\"Pop\", pop)])\n    .build(arena, theme)",
    ),
    e(
        G::Diverging,
        "Diverging bar chart",
        1,
        "Likert scales centred on neutral.",
        "DivergingBarChart::new([(\"Pay\", vec![8.0, 14.0, 20.0, 34.0, 24.0])])\n    .build(arena, theme)",
    ),
    e(
        G::Histogram,
        "Histogram",
        2,
        "Raw samples binned into buckets.",
        "HistogramChart::new(samples)\n    .bins(16)\n    .build(arena, theme)",
    ),
    e(
        G::Ridgeline,
        "Ridgeline plot",
        2,
        "Overlapping density ridges per group.",
        "RidgelinePlot::new([(\"Jan\", jan), (\"Feb\", feb)])\n    .build(arena, theme)",
    ),
    e(
        G::Ecdf,
        "ECDF chart",
        2,
        "Empirical cumulative distribution.",
        "EcdfChart::new(latencies)\n    .series(baseline)\n    .build(arena, theme)",
    ),
    e(
        G::Beeswarm,
        "Beeswarm chart",
        2,
        "Collision-packed dots per category.",
        "BeeswarmChart::new([(\"Payments\", ms), (\"Search\", ms2)])\n    .build(arena, theme)",
    ),
    e(
        G::Violin,
        "Violin plot",
        2,
        "Mirrored densities with quartiles.",
        "ViolinPlot::new([(\"v1\", a), (\"v2\", b)])\n    .build(arena, theme)",
    ),
    e(
        G::BoxPlot,
        "Box plot",
        2,
        "Quartiles, whiskers, and outliers.",
        "BoxPlot::new([(\"p50\", a), (\"p90\", b)])\n    .build(arena, theme)",
    ),
    e(
        G::Hexbin,
        "Hexbin chart",
        3,
        "Hexagonal binning of dense points.",
        "HexbinChart::new(points)\n    .radius(8.0)\n    .build(arena, theme)",
    ),
    e(
        G::Density,
        "Density chart",
        3,
        "2D kernel density with raw points.",
        "DensityChart::new(points)\n    .build(arena, theme)",
    ),
    e(
        G::VectorField,
        "Vector field",
        3,
        "Direction and magnitude on a grid.",
        "VectorFieldChart::new(cols, rows, vectors)\n    .build(arena, theme)",
    ),
    e(
        G::StackedArea,
        "Stacked area chart",
        0,
        "Multi-series cumulative areas.",
        "Chart::multi_series(months, series)\n    .kind(ChartKind::StackedArea)\n    .build(arena, theme)",
    ),
    e(
        G::GroupedBar,
        "Grouped bar chart",
        0,
        "Side-by-side series per category.",
        "Chart::multi_series(months, series)\n    .kind(ChartKind::GroupedBar)\n    .build(arena, theme)",
    ),
    e(
        G::HorizontalBar,
        "Horizontal bar chart",
        0,
        "Ranked bars with inline labels.",
        "Chart::new(points)\n    .kind(ChartKind::HorizontalBar)\n    .build(arena, theme)",
    ),
];

/// Indices into [`ENTRIES`] matching `filter` (`0` = all, `n` = `CATEGORIES[n - 1]`)
/// and an optional case-insensitive `query` against name and blurb.
pub(super) fn filtered(filter: usize, query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    ENTRIES
        .iter()
        .enumerate()
        .filter(|(_, e)| filter == 0 || e.cat + 1 == filter)
        .filter(|(_, e)| {
            q.is_empty()
                || e.name.to_ascii_lowercase().contains(&q)
                || e.blurb.to_ascii_lowercase().contains(&q)
        })
        .map(|(i, _)| i)
        .collect()
}
