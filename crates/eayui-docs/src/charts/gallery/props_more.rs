//! API reference rows for the 31 additional gallery charts.

use super::entries::G;

/// Own builder methods for the 31 newly detailed gallery charts.
pub(super) fn more_own_props(g: G) -> &'static [[&'static str; 4]] {
    match g {
        G::Sparkline => &[
            [
                "kind",
                "ChartKind",
                "Area",
                "Area, Line, or Sparkline (vertical stems).",
            ],
            [
                "curve",
                "ChartCurve",
                "Smooth",
                "Smooth, Linear, or Step interpolation.",
            ],
            [
                "pattern",
                "ChartFillPattern",
                "Solid",
                "Solid or Gradient area wash.",
            ],
            [
                "framed",
                "bool",
                "true",
                "Pass false for borderless KPI-tile embedding.",
            ],
        ],
        G::Radial => &[
            [
                "radial_mode",
                "ChartRadialMode",
                "Rings",
                "Rings, RingsLabel, RingsGrid, TextGauge, ShapeGauge, or StackedHalf.",
            ],
            [
                "center_metric",
                "(str, str)",
                "None",
                "Primary value and caption for gauge and stacked-half modes.",
            ],
        ],
        G::StackedArea => &[
            [
                "multi_series",
                "(labels, [ChartSeries])",
                "-",
                "Category labels and two or more named series.",
            ],
            [
                "curve",
                "ChartCurve",
                "Smooth",
                "Smooth, Linear, or Step interpolation.",
            ],
            [
                "pattern",
                "ChartFillPattern",
                "Solid",
                "Solid or Gradient fill per stacked band.",
            ],
            [
                "direction",
                "ChartDirection",
                "Ltr",
                "Mirror the category axis for RTL layouts.",
            ],
        ],
        G::GroupedBar => &[
            [
                "multi_series",
                "(labels, [ChartSeries])",
                "-",
                "Category labels and side-by-side series.",
            ],
            [
                "show_values",
                "bool",
                "false",
                "Print numeric values above each bar.",
            ],
            [
                "pattern",
                "ChartFillPattern",
                "Solid",
                "Solid, Gradient, Striped, or Dotted bar fill.",
            ],
            [
                "direction",
                "ChartDirection",
                "Ltr",
                "Mirror the category axis for RTL layouts.",
            ],
        ],
        G::HorizontalBar => &[
            [
                "custom_labels",
                "bool",
                "false",
                "Print the name inside its bar.",
            ],
            [
                "pattern",
                "ChartFillPattern",
                "Solid",
                "Solid, Gradient, Striped, or Dotted fill.",
            ],
            [
                "active_index",
                "Option<usize>",
                "None",
                "Highlight one row and dim the rest.",
            ],
        ],
        G::Treemap => &[
            [
                "new",
                "(&[TreemapItem], f32, f32)",
                "-",
                "Weighted items plus explicit canvas width and height.",
            ],
            [
                "selected",
                "Option<usize>",
                "None",
                "Draw a 2px accent focus border around the selected cell.",
            ],
            [
                "TreemapItem::tone",
                "TreemapTone",
                "Neutral",
                "Neutral, Accent, Success, Warning, or Danger cell fill.",
            ],
            [
                "TreemapItem::on_click",
                "ActionId",
                "None",
                "Dispatch an action when the cell is clicked.",
            ],
        ],
        G::Composed => &[[
            "new",
            "[(label, bar, line)]",
            "-",
            "Category rows pairing a bar value with an overlaid line value.",
        ]],
        G::Scatter => &[
            ["new", "[(f32, f32)]", "-", "Primary x/y point series."],
            [
                "series",
                "[(f32, f32)]",
                "-",
                "Append an additional coloured point series.",
            ],
            ["radius", "f32", "4.0", "Dot radius in logical px."],
            [
                "connect",
                "bool",
                "false",
                "Connect points in order with line segments.",
            ],
        ],
        G::Sunburst => &[[
            "new",
            "[(label, Option<parent>, weight)]",
            "-",
            "Parent-indexed hierarchy; branch weights sum from leaves.",
        ]],
        G::Gantt => &[
            [
                "new",
                "[(label, start, end)]",
                "-",
                "Task intervals along a numeric timeline.",
            ],
            [
                "today",
                "f32",
                "None",
                "Draw a vertical reference marker at the given timestamp.",
            ],
        ],
        G::Waterfall => &[
            [
                "new",
                "[(label, delta)]",
                "-",
                "Positive gains and negative deductions in sequence.",
            ],
            [
                "total",
                "Into<Cow<str>>",
                "None",
                "Append a final cumulative total column with this label.",
            ],
        ],
        G::Lollipop => &[[
            "new",
            "[(label, value)]",
            "-",
            "Categorical stems topped with circular dot caps.",
        ]],
        G::Dumbbell => &[[
            "new",
            "[(label, start, end)]",
            "-",
            "Paired before/after values joined by a horizontal gap line.",
        ]],
        G::Uncertainty => &[[
            "new",
            "[(label, mean, low, high)]",
            "-",
            "Point estimate with lower and upper confidence bounds.",
        ]],
        G::Bump => &[[
            "new",
            "(periods, [(label, Vec<usize>)])",
            "-",
            "Period headers and 1-based rank history per series.",
        ]],
        G::Slope => &[[
            "new",
            "((left, right), [(label, a, b)])",
            "-",
            "Two endpoint headers and paired start/end values per item.",
        ]],
        G::Tree => &[[
            "new",
            "[(label, Option<parent>)]",
            "-",
            "Parent-indexed nodes rendered left to right.",
        ]],
        G::Network => &[
            [
                "new",
                "(nodes, [(from, to)])",
                "-",
                "Node labels and undirected edge index pairs.",
            ],
            [
                "groups",
                "[usize]",
                "all 0",
                "Cluster index per node for categorical colouring.",
            ],
        ],
        G::Waffle => &[[
            "new",
            "[(label, weight)]",
            "-",
            "Weighted categories normalized across a 10×10 cell grid.",
        ]],
        G::Marimekko => &[[
            "new",
            "(segments, [(col, Vec<f32>)])",
            "-",
            "Segment names and per-column value breakdowns.",
        ]],
        G::Stream => &[[
            "new",
            "(categories, [(label, Vec<f32>)])",
            "-",
            "X-axis periods and stacked series centred on baseline.",
        ]],
        G::Diverging => &[[
            "new",
            "[(prompt, Vec<f32>)]",
            "-",
            "5-point Likert distributions centred on the middle category.",
        ]],
        G::Histogram => &[
            ["new", "[f32]", "-", "Raw numeric observations to bin."],
            ["bins", "usize", "12", "Number of equal-width buckets."],
        ],
        G::Ridgeline => &[[
            "new",
            "[(label, Vec<f32>)]",
            "-",
            "Named sample groups smoothed via 1D KDE into overlapping ridges.",
        ]],
        G::Ecdf => &[
            ["new", "[f32]", "-", "Primary sample vector."],
            [
                "series",
                "[f32]",
                "-",
                "Overlay another empirical CDF curve for comparison.",
            ],
        ],
        G::Beeswarm => &[[
            "new",
            "[(label, Vec<f32>)]",
            "-",
            "Named sample groups packed without dot overlap.",
        ]],
        G::Violin => &[[
            "new",
            "[(label, Vec<f32>)]",
            "-",
            "Named sample groups drawn as mirrored KDE violins with quartiles.",
        ]],
        G::BoxPlot => &[[
            "new",
            "[(label, Vec<f32>)]",
            "-",
            "Named sample groups summarised into Q1/median/Q3, whiskers, and outliers.",
        ]],
        G::Hexbin => &[
            ["new", "[(f32, f32)]", "-", "Raw 2D x/y point observations."],
            [
                "radius",
                "f32",
                "10.0",
                "Hexagon cell radius in logical px.",
            ],
        ],
        G::Density => &[
            ["new", "[(f32, f32)]", "-", "Raw 2D x/y point observations."],
            [
                "show_points",
                "bool",
                "true",
                "Overlay raw scatter dots over the 2D density surface.",
            ],
        ],
        G::VectorField => &[[
            "new",
            "(cols, rows, [(dx, dy)])",
            "-",
            "Grid dimensions and row-major velocity vectors.",
        ]],
        _ => &[],
    }
}
