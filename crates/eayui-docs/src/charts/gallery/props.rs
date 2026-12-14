//! API reference rows for the gallery detail view.

use super::entries::G;
use super::variants::is_viz;

/// `[method, type, default, description]` rows for the API reference table.
pub(super) fn props(g: G) -> Vec<[&'static str; 4]> {
    let own: &[[&str; 4]] = match g {
        G::Line | G::LiveLine => &[
            [
                "curve",
                "ChartCurve",
                "Smooth",
                "Smooth, Linear, or Step interpolation.",
            ],
            [
                "dot_style",
                "ChartDotStyle",
                "None",
                "Point markers: None, Dot, Ring, Colored.",
            ],
            [
                "show_values",
                "bool",
                "false",
                "Print each value above its point.",
            ],
        ],
        G::Area => &[
            ["kind", "ChartKind", "Area", "Area, StackedArea, or Wave."],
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
                "Area fill: Solid, Gradient, Striped, Dotted.",
            ],
        ],
        G::Bar => &[
            [
                "kind",
                "ChartKind",
                "Bar",
                "Bar, HorizontalBar, GroupedBar, StackedBar, NegativeBar, or Sparkline.",
            ],
            [
                "show_values",
                "bool",
                "false",
                "Print each value on its bar.",
            ],
            [
                "active_index",
                "Option<usize>",
                "None",
                "Emphasise one bar and dim the rest.",
            ],
            [
                "direction",
                "ChartDirection",
                "Ltr",
                "Mirror the category axis for RTL layouts.",
            ],
            [
                "pattern",
                "ChartFillPattern",
                "Solid",
                "Bar fill: Solid, Gradient, Striped, Dotted.",
            ],
        ],
        G::Pie | G::Ring => &[
            [
                "pie_gap",
                "f32",
                "1.5",
                "Separator width between slices in px.",
            ],
            [
                "pie_labels",
                "ChartPieLabelMode",
                "None",
                "Slice labels: None, Inside, Outside, OutsideCustom.",
            ],
            [
                "active_index",
                "Option<usize>",
                "None",
                "Pop out one slice.",
            ],
            [
                "donut_inner_ratio",
                "f32",
                "0.56",
                "Hole size for Donut (0.38..0.78).",
            ],
            [
                "center_metric",
                "(str, str)",
                "None",
                "Big value and caption inside the hole.",
            ],
            [
                "inner_ring",
                "points",
                "empty",
                "Second, inner ring of slices (Donut).",
            ],
        ],
        G::Radar => &[
            [
                "radar_grid",
                "ChartRadarGrid",
                "Polygon",
                "Polygon / circle grids, filled or outline, or None.",
            ],
            [
                "radar_fill_alpha",
                "f32",
                "0.42",
                "Area fill opacity (0 draws lines only).",
            ],
            ["dot_style", "ChartDotStyle", "None", "Vertex markers."],
        ],
        G::Gauge => &[
            ["new", "(value, min, max)", "-", "Value and its range."],
            [
                "caption",
                "Into<Cow<str>>",
                "None",
                "Text under the readout.",
            ],
            [
                "segments",
                "usize",
                "28",
                "Tick segments; 1 draws a continuous arc.",
            ],
        ],
        G::Heatmap => &[
            ["new", "daily counts", "-", "One value per day."],
            [
                "starts",
                "(Weekday, month)",
                "Sun, January",
                "Weekday and month of the first day. Month 0 is January.",
            ],
            [
                "week_start",
                "Weekday",
                "Sun",
                "Which day is row 0. Data stays Sunday-first.",
            ],
            [
                "fade_weekends",
                "bool",
                "false",
                "Fade Saturday and Sunday cells and labels.",
            ],
            ["hatch", "bool", "false", "Diagonal stripes on level 4."],
            [
                "quarters",
                "bool",
                "false",
                "Gap, line, and label at each quarter.",
            ],
            [
                "link_legend",
                "bool",
                "false",
                "Legend hover dims the other levels.",
            ],
            [
                "cell",
                "f32",
                "fit",
                "Fixed cell size. A wide year pans on its own.",
            ],
            [
                "loading",
                "bool",
                "false",
                "Shimmering skeleton instead of counts.",
            ],
        ],
        G::Funnel => &[[
            "new",
            "[(label, value)]",
            "-",
            "Stages from widest to narrowest.",
        ]],
        G::Candlestick => &[[
            "new",
            "[(label, o, h, l, c)]",
            "-",
            "One candle per row; green closes up, red down.",
        ]],
        G::Sankey => &[[
            "new",
            "(nodes, [(from, to, value)])",
            "-",
            "Links by node index; layers come from the graph.",
        ]],
        other => super::props_more::more_own_props(other),
    };
    if g == G::Treemap {
        return own.to_vec();
    }
    let common: &[[&str; 4]] = if is_viz(g) {
        &[
            [
                "size",
                "(f32, f32)",
                "per chart",
                "Canvas size in logical px.",
            ],
            [
                "colors",
                "[Rgba]",
                "theme palette",
                "Custom series / accent colours.",
            ],
            ["show_labels", "bool", "true", "Axis and data labels."],
            [
                "show_tooltip",
                "bool",
                "global",
                "Hover tooltip; defaults to arena.chart_tooltips_enabled.",
            ],
            [
                "id",
                "u64",
                "auto",
                "Stable key so the entrance plays once per id.",
            ],
            ["animate", "bool", "true", "Entrance reveal on first frame."],
        ]
    } else {
        &[
            ["kind", "ChartKind", "Bar", "Chart family to draw."],
            [
                "size",
                "(f32, f32)",
                "360 × 120",
                "Stage size in logical px.",
            ],
            ["show_grid", "bool", "true", "Horizontal grid lines."],
            [
                "show_x_axis / show_y_axis",
                "bool",
                "true",
                "Axis labels and ticks.",
            ],
            [
                "show_legend",
                "bool",
                "auto",
                "Legend; multi-series charts show it by default.",
            ],
            [
                "show_tooltip",
                "bool",
                "global",
                "Hover tooltip; defaults to arena.chart_tooltips_enabled.",
            ],
            [
                "selected / on_select_base",
                "usize / ActionId",
                "None",
                "Click-select a point; emits base + index.",
            ],
            [
                "id",
                "u64",
                "None",
                "Stable id; required for the entrance animation.",
            ],
            [
                "animate",
                "bool",
                "true",
                "Spring entrance when an id is set.",
            ],
        ]
    };
    own.iter().chain(common).copied().collect()
}
