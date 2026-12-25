//! Variant tables for the 31 additional gallery charts so every chart in
//! `ENTRIES` has a complete interactive detail page, playground, and code snippets.

use super::entries::G;
use super::variants::{MULTI, SLICES, Variant, v};

const MULTI3: &str = "Chart::multi_series(months, [\n    ChartSeries::new(\"Desktop\", first, desktop),\n    ChartSeries::new(\"Mobile\", second, mobile),\n    ChartSeries::new(\"Tablet\", third, tablet),\n])";
const TREND: &str = "Chart::new(trend)";

const SPARKLINE: [Variant; 4] = [
    v("Area", TREND, &["kind(ChartKind::Area)"]),
    v("Line", TREND, &["kind(ChartKind::Line)"]),
    v(
        "Gradient",
        TREND,
        &[
            "kind(ChartKind::Area)",
            "pattern(ChartFillPattern::Gradient)",
        ],
    ),
    v("Bars", TREND, &["kind(ChartKind::Sparkline)"]),
];

const STORAGE: &str = "Chart::new([ChartPoint::new(\"Storage\", 72.0)])";
const RADIAL: [Variant; 6] = [
    v(
        "Rings",
        SLICES,
        &[
            "kind(ChartKind::Radial)",
            "radial_mode(ChartRadialMode::Rings)",
        ],
    ),
    v(
        "Labeled",
        SLICES,
        &[
            "kind(ChartKind::Radial)",
            "radial_mode(ChartRadialMode::RingsLabel)",
        ],
    ),
    v(
        "Grid",
        SLICES,
        &[
            "kind(ChartKind::Radial)",
            "radial_mode(ChartRadialMode::RingsGrid)",
        ],
    ),
    v(
        "Text gauge",
        STORAGE,
        &[
            "kind(ChartKind::Radial)",
            "radial_mode(ChartRadialMode::TextGauge)",
            "center_metric(\"72%\", \"Storage used\")",
        ],
    ),
    v(
        "Thick gauge",
        STORAGE,
        &[
            "kind(ChartKind::Radial)",
            "radial_mode(ChartRadialMode::ShapeGauge)",
            "center_metric(\"72%\", \"Storage used\")",
        ],
    ),
    v(
        "Stacked half",
        SLICES,
        &[
            "kind(ChartKind::Radial)",
            "radial_mode(ChartRadialMode::StackedHalf)",
            "center_metric(\"925\", \"Visitors\")",
        ],
    ),
];

const STACKED_AREA: [Variant; 5] = [
    v("Default", MULTI, &["kind(ChartKind::StackedArea)"]),
    v(
        "Step",
        MULTI,
        &["kind(ChartKind::StackedArea)", "curve(ChartCurve::Step)"],
    ),
    v(
        "Gradient",
        MULTI,
        &[
            "kind(ChartKind::StackedArea)",
            "pattern(ChartFillPattern::Gradient)",
        ],
    ),
    v("Three series", MULTI3, &["kind(ChartKind::StackedArea)"]),
    v(
        "Right to left",
        MULTI,
        &[
            "kind(ChartKind::StackedArea)",
            "direction(ChartDirection::Rtl)",
        ],
    ),
];

const GROUPED_BAR: [Variant; 5] = [
    v("Default", MULTI, &["kind(ChartKind::GroupedBar)"]),
    v("Three series", MULTI3, &["kind(ChartKind::GroupedBar)"]),
    v(
        "Values",
        MULTI,
        &["kind(ChartKind::GroupedBar)", "show_values(true)"],
    ),
    v(
        "Gradient",
        MULTI,
        &[
            "kind(ChartKind::GroupedBar)",
            "pattern(ChartFillPattern::Gradient)",
        ],
    ),
    v(
        "Right to left",
        MULTI,
        &[
            "kind(ChartKind::GroupedBar)",
            "direction(ChartDirection::Rtl)",
        ],
    ),
];

const HORIZONTAL_BAR: [Variant; 5] = [
    v("Default", SLICES, &["kind(ChartKind::HorizontalBar)"]),
    v(
        "Names inside",
        SLICES,
        &["kind(ChartKind::HorizontalBar)", "custom_labels(true)"],
    ),
    v(
        "Gradient",
        SLICES,
        &[
            "kind(ChartKind::HorizontalBar)",
            "pattern(ChartFillPattern::Gradient)",
        ],
    ),
    v(
        "Striped",
        SLICES,
        &[
            "kind(ChartKind::HorizontalBar)",
            "pattern(ChartFillPattern::Striped)",
        ],
    ),
    v(
        "Active",
        SLICES,
        &[
            "kind(ChartKind::HorizontalBar)",
            "active_index(Some(selected))",
            "on_select(Msg::Pick)",
        ],
    ),
];

const TREEMAP: [Variant; 4] = [
    v(
        "Default",
        "TreemapCanvas::new(&org_items, 640.0, 320.0)",
        &["pattern(TreemapPattern::Hatched)"],
    ),
    v(
        "Disk usage",
        "TreemapCanvas::new(&disk_items, 640.0, 320.0)",
        &["pattern(TreemapPattern::CrossHatch)"],
    ),
    v(
        "Status tones",
        "TreemapCanvas::new(&toned_items, 640.0, 320.0)",
        &["pattern(TreemapPattern::Auto)"],
    ),
    v(
        "Selected",
        "TreemapCanvas::new(&org_items, 640.0, 320.0)",
        &["pattern(TreemapPattern::Dots)", "selected(Some(selected))"],
    ),
];

const COMPOSED: [Variant; 4] = [
    v("Default", "ComposedChart::new(monthly_bar_line)", &[]),
    v("Quarterly", "ComposedChart::new(quarterly_margin)", &[]),
    v("Weekly", "ComposedChart::new(weekly_sla)", &[]),
    v(
        "Custom colors",
        "ComposedChart::new(monthly_bar_line)",
        &["colors([Rgba::hex(0xF59E0B), Rgba::hex(0x06B6D4)])"],
    ),
];

const SCATTER: [Variant; 5] = [
    v(
        "Default",
        "ScatterChart::new(cluster_a)",
        &["series(cluster_b)"],
    ),
    v(
        "Connected",
        "ScatterChart::new(trajectory)",
        &["connect(true)", "radius(4.5)"],
    ),
    v(
        "Large dots",
        "ScatterChart::new(cluster_a)",
        &["series(cluster_b)", "radius(6.5)"],
    ),
    v(
        "Three clusters",
        "ScatterChart::new(cluster_a)",
        &["series(cluster_b)", "series(cluster_c)"],
    ),
    v(
        "Dense cloud",
        "ScatterChart::new(dense_points)",
        &["radius(2.8)"],
    ),
];

const SUNBURST: [Variant; 4] = [
    v("Default", "SunburstChart::new(product_surfaces)", &[]),
    v("Org budget", "SunburstChart::new(org_budget)", &[]),
    v("Two levels", "SunburstChart::new(two_level_mix)", &[]),
    v("File tree", "SunburstChart::new(crate_modules)", &[]),
];

const GANTT: [Variant; 4] = [
    v("Default", "GanttChart::new(launch_tasks)", &["today(8.0)"]),
    v("Sprint", "GanttChart::new(sprint_tasks)", &["today(6.0)"]),
    v("No marker", "GanttChart::new(launch_tasks)", &[]),
    v(
        "Release train",
        "GanttChart::new(release_tracks)",
        &["today(14.0)"],
    ),
];

const WATERFALL: [Variant; 4] = [
    v(
        "Default",
        "WaterfallChart::new(pnl_steps)",
        &["total(\"Net\")"],
    ),
    v(
        "SaaS MRR",
        "WaterfallChart::new(mrr_bridge)",
        &["total(\"End MRR\")"],
    ),
    v("No total", "WaterfallChart::new(pnl_steps)", &[]),
    v(
        "Cash flow",
        "WaterfallChart::new(cash_steps)",
        &["total(\"Closing\")"],
    ),
];

const LOLLIPOP: [Variant; 4] = [
    v("Default", "LollipopChart::new(daily_scores)", &[]),
    v("Ranked", "LollipopChart::new(ranked_runtimes)", &[]),
    v("Monthly", "LollipopChart::new(monthly_velocity)", &[]),
    v(
        "Custom color",
        "LollipopChart::new(daily_scores)",
        &["colors([Rgba::hex(0x10B981)])"],
    ),
];

const DUMBBELL: [Variant; 4] = [
    v("Default", "DumbbellChart::new(conversion_gaps)", &[]),
    v("Latency", "DumbbellChart::new(latency_drops)", &[]),
    v("Mixed shifts", "DumbbellChart::new(mixed_deltas)", &[]),
    v(
        "Custom colors",
        "DumbbellChart::new(conversion_gaps)",
        &["colors([Rgba::hex(0x8B5CF6), Rgba::hex(0x10B981)])"],
    ),
];

const UNCERTAINTY: [Variant; 4] = [
    v("Default", "ErrorBarChart::new(model_scores)", &[]),
    v("Tight CI", "ErrorBarChart::new(large_sample_ci)", &[]),
    v("Asymmetric", "ErrorBarChart::new(latency_bounds)", &[]),
    v(
        "Custom color",
        "ErrorBarChart::new(model_scores)",
        &["colors([Rgba::hex(0xF59E0B)])"],
    ),
];

const BUMP: [Variant; 4] = [
    v("Default", "BumpChart::new(years, languages)", &[]),
    v("Frameworks", "BumpChart::new(quarters, frameworks)", &[]),
    v("Close race", "BumpChart::new(weeks, teams)", &[]),
    v(
        "Custom palette",
        "BumpChart::new(years, languages)",
        &["colors(custom_palette)"],
    ),
];

const SLOPE: [Variant; 4] = [
    v(
        "Default",
        "SlopeChart::new((\"2023\", \"2024\"), platforms)",
        &[],
    ),
    v(
        "Revenue mix",
        "SlopeChart::new((\"Q1\", \"Q4\"), revenue_regions)",
        &[],
    ),
    v(
        "Adoption",
        "SlopeChart::new((\"Before\", \"After\"), features)",
        &[],
    ),
    v(
        "Custom colors",
        "SlopeChart::new((\"2023\", \"2024\"), platforms)",
        &["colors(custom_palette)"],
    ),
];

const TREE: [Variant; 4] = [
    v("Default", "TreeChart::new(eng_org)", &[]),
    v("Deep chain", "TreeChart::new(module_deps)", &[]),
    v("Wide fan-out", "TreeChart::new(gateway_routes)", &[]),
    v("Binary tree", "TreeChart::new(decision_tree)", &[]),
];

const NETWORK: [Variant; 4] = [
    v(
        "Default",
        "NetworkChart::new(services, edges)",
        &["groups(service_groups)"],
    ),
    v(
        "Hub & spoke",
        "NetworkChart::new(hub_nodes, hub_edges)",
        &["groups(hub_groups)"],
    ),
    v(
        "Two clusters",
        "NetworkChart::new(cluster_nodes, cluster_edges)",
        &["groups(cluster_groups)"],
    ),
    v("No groups", "NetworkChart::new(services, edges)", &[]),
];

const WAFFLE: [Variant; 4] = [
    v("Default", "WaffleChart::new(browser_share)", &[]),
    v(
        "Binary split",
        "WaffleChart::new([(\"Passed\", 78.0), (\"Failed\", 22.0)])",
        &[],
    ),
    v(
        "Three-way",
        "WaffleChart::new([(\"Desktop\", 54.0), (\"Mobile\", 33.0), (\"Tablet\", 13.0)])",
        &[],
    ),
    v(
        "Custom colors",
        "WaffleChart::new(browser_share)",
        &["colors(custom_palette)"],
    ),
];

const MARIMEKKO: [Variant; 4] = [
    v("Default", "MarimekkoChart::new(segments, regions)", &[]),
    v(
        "Two segments",
        "MarimekkoChart::new([\"New\", \"Expansion\"], new_and_expansion)",
        &[],
    ),
    v(
        "Product lines",
        "MarimekkoChart::new(tiers, product_lines)",
        &[],
    ),
    v(
        "Custom palette",
        "MarimekkoChart::new(segments, regions)",
        &["colors(custom_palette)"],
    ),
];

const STREAM: [Variant; 4] = [
    v("Default", "StreamChart::new(year, genres)", &[]),
    v("Three layers", "StreamChart::new(year, traffic_mix)", &[]),
    v(
        "Surging wave",
        "StreamChart::new(year, seasonal_peaks)",
        &[],
    ),
    v(
        "Custom palette",
        "StreamChart::new(year, genres)",
        &["colors(custom_palette)"],
    ),
];

const DIVERGING: [Variant; 4] = [
    v("Default", "DivergingBarChart::new(engagement_survey)", &[]),
    v("Product NPS", "DivergingBarChart::new(nps_survey)", &[]),
    v("Polarized", "DivergingBarChart::new(polarized_poll)", &[]),
    v(
        "High consensus",
        "DivergingBarChart::new(consensus_poll)",
        &[],
    ),
];

const HISTOGRAM: [Variant; 5] = [
    v(
        "Default",
        "HistogramChart::new(normal_samples)",
        &["bins(18)"],
    ),
    v(
        "Coarse bins",
        "HistogramChart::new(normal_samples)",
        &["bins(8)"],
    ),
    v(
        "Fine bins",
        "HistogramChart::new(normal_samples)",
        &["bins(32)"],
    ),
    v(
        "Bimodal",
        "HistogramChart::new(bimodal_samples)",
        &["bins(22)"],
    ),
    v(
        "Right-skewed",
        "HistogramChart::new(skewed_samples)",
        &["bins(20)"],
    ),
];

const RIDGELINE: [Variant; 4] = [
    v("Default", "RidgelinePlot::new(monthly_groups)", &[]),
    v("Latency shifts", "RidgelinePlot::new(tier_latencies)", &[]),
    v("Seasonal", "RidgelinePlot::new(eight_cohorts)", &[]),
    v("Bimodal groups", "RidgelinePlot::new(bimodal_cohorts)", &[]),
];

const ECDF: [Variant; 4] = [
    v(
        "Default",
        "EcdfChart::new(current_ms)",
        &["series(baseline_ms)"],
    ),
    v("Single series", "EcdfChart::new(current_ms)", &[]),
    v(
        "Three releases",
        "EcdfChart::new(v1_ms)",
        &["series(v2_ms)", "series(v3_ms)"],
    ),
    v(
        "Normal vs skewed",
        "EcdfChart::new(normal_ms)",
        &["series(heavy_tail_ms)"],
    ),
];

const BEESWARM: [Variant; 4] = [
    v("Default", "BeeswarmChart::new(service_teams)", &[]),
    v("Dense swarm", "BeeswarmChart::new(dense_cohorts)", &[]),
    v("Outliers", "BeeswarmChart::new(outlier_groups)", &[]),
    v("Compact", "BeeswarmChart::new(ab_groups)", &[]),
];

const VIOLIN: [Variant; 4] = [
    v("Default", "ViolinPlot::new(browser_timings)", &[]),
    v("Tight vs wide", "ViolinPlot::new(variance_groups)", &[]),
    v("Skewed", "ViolinPlot::new(region_tails)", &[]),
    v("Two groups", "ViolinPlot::new(ab_timings)", &[]),
];

const BOX_PLOT: [Variant; 4] = [
    v("Default", "BoxPlot::new(percentile_groups)", &[]),
    v("Clean", "BoxPlot::new(clean_quartiles)", &[]),
    v("Wide spread", "BoxPlot::new(wide_regions)", &[]),
    v("Six cohorts", "BoxPlot::new(six_benchmarks)", &[]),
];

const HEXBIN: [Variant; 4] = [
    v("Default", "HexbinChart::new(correlated_pts)", &[]),
    v(
        "Fine hexes",
        "HexbinChart::new(correlated_pts)",
        &["radius(6.0)"],
    ),
    v(
        "Large hexes",
        "HexbinChart::new(correlated_pts)",
        &["radius(14.0)"],
    ),
    v(
        "Dual clusters",
        "HexbinChart::new(dual_cluster_pts)",
        &["radius(9.0)"],
    ),
];

const DENSITY: [Variant; 4] = [
    v("Default", "DensityChart::new(dual_cluster_pts)", &[]),
    v(
        "Heatmap only",
        "DensityChart::new(dual_cluster_pts)",
        &["show_points(false)"],
    ),
    v("Single peak", "DensityChart::new(core_cluster_pts)", &[]),
    v("Three hotspots", "DensityChart::new(tri_cluster_pts)", &[]),
];

const VECTOR_FIELD: [Variant; 4] = [
    v(
        "Vortex",
        "VectorFieldChart::new(16, 9, vortex_vectors)",
        &[],
    ),
    v(
        "Source sink",
        "VectorFieldChart::new(16, 9, dipole_vectors)",
        &[],
    ),
    v(
        "Wave flow",
        "VectorFieldChart::new(18, 10, wave_vectors)",
        &[],
    ),
    v(
        "Coarse grid",
        "VectorFieldChart::new(10, 6, coarse_vectors)",
        &[],
    ),
];

/// Variant slice for the 31 newly detailed chart types.
pub(super) fn more_variants(g: G) -> &'static [Variant] {
    match g {
        G::Sparkline => &SPARKLINE,
        G::Radial => &RADIAL,
        G::StackedArea => &STACKED_AREA,
        G::GroupedBar => &GROUPED_BAR,
        G::HorizontalBar => &HORIZONTAL_BAR,
        G::Treemap => &TREEMAP,
        G::Composed => &COMPOSED,
        G::Scatter => &SCATTER,
        G::Sunburst => &SUNBURST,
        G::Gantt => &GANTT,
        G::Waterfall => &WATERFALL,
        G::Lollipop => &LOLLIPOP,
        G::Dumbbell => &DUMBBELL,
        G::Uncertainty => &UNCERTAINTY,
        G::Bump => &BUMP,
        G::Slope => &SLOPE,
        G::Tree => &TREE,
        G::Network => &NETWORK,
        G::Waffle => &WAFFLE,
        G::Marimekko => &MARIMEKKO,
        G::Stream => &STREAM,
        G::Diverging => &DIVERGING,
        G::Histogram => &HISTOGRAM,
        G::Ridgeline => &RIDGELINE,
        G::Ecdf => &ECDF,
        G::Beeswarm => &BEESWARM,
        G::Violin => &VIOLIN,
        G::BoxPlot => &BOX_PLOT,
        G::Hexbin => &HEXBIN,
        G::Density => &DENSITY,
        G::VectorField => &VECTOR_FIELD,
        _ => &[],
    }
}
