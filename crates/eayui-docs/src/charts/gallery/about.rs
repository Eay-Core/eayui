//! One-line description of each documented example, in variant order.

use super::entries::G;

/// Sentence for example `i` of `g`. Empty when the chart has no detail page.
pub(super) fn about(g: G, i: usize) -> &'static str {
    let lines: &[&str] = match g {
        G::Line => &[
            "Smooth curve through one series.",
            "Value holds, then jumps at the next point.",
            "A filled dot on every point.",
            "The value printed above each point.",
            "Desktop and mobile on one chart. Click a legend item to hide that series.",
            "Each point takes its own colour.",
            "A soft wash under a smooth spline — ChartKind::Wave.",
            "Categories run right to left.",
        ],
        G::Area => &[
            "Smooth area under one series.",
            "Steps, filled down to the baseline.",
            "The fill fades out toward the baseline.",
            "Two series overlapping. Click a legend item to hide one.",
            "Two series stacked, so the top edge is the total.",
            "A soft wash under a smooth spline — ChartKind::Wave.",
        ],
        G::Bar => &[
            "One vertical bar per category.",
            "The same values, drawn as rows with the label on the left.",
            "Desktop and mobile side by side in each category.",
            "Desktop and mobile stacked in one column.",
            "Gains above the baseline, losses below it.",
            "The value printed on each bar.",
            "One bar stays emphasised. Click another to move it.",
            "Categories run right to left.",
            "Thin stems with a dot on top — a sparkline of the same months.",
        ],
        G::Pie => &[
            "Share of the whole, one slice per category.",
            "A wider gap between slices.",
            "Name and value outside each slice.",
            "Only three slices — Chrome, Safari, and Other.",
            "The selected slice pops out. Click another to move it.",
        ],
        G::Ring => &[
            "Same shares as the pie, with a hole in the middle.",
            "A total and a caption in the hole.",
            "A thinner ring — more hole, less stroke.",
            "A wider gap between slices.",
            "A second ring inside the first (this month vs last).",
            "The selected slice pops out and its value fills the hole.",
        ],
        G::Radar => &[
            "One series on a polygon grid.",
            "The polygon cells are filled.",
            "Concentric circles instead of a polygon.",
            "The outline only, with ring markers.",
            "No grid, just the series.",
            "Two series on the same axes.",
        ],
        G::LiveLine => &[
            "A smooth line redrawn every frame.",
            "The same stream, drawn as steps.",
            "The stream filled as a gradient area.",
            "A soft wash under a smooth spline — ChartKind::Wave.",
            "The same shape, scrolling three times faster.",
        ],
        G::Gauge => &[
            "Segmented arc for one value in a range.",
            "One continuous arc instead of ticks.",
            "Fewer, wider ticks.",
            "Needle near empty — almost nothing used.",
            "Needle near full — almost everything used.",
        ],
        G::Heatmap => &[
            "One cell per day, one column per week, Sunday first. November through October.",
            "Counts fall into five levels. The busiest level is hatched.",
            "Monday is the first row. Saturday and Sunday fade, labels included.",
            "A gap, a line, and a label open each calendar quarter.",
            "Hover a legend swatch to dim every day outside that level. Hover a day to lift it.",
            "Cells stay 22px, so the year is wider than the chart and pans on its own. Weekday labels stay put.",
            "A shimmering skeleton of the same grid, with no counts yet.",
        ],
        G::Funnel => &[
            "Five stages, each narrower than the one before.",
            "The same stages with a much steeper drop-off.",
            "Three stages instead of five.",
            "Seven stages — a longer conversion path.",
        ],
        G::Candlestick => &[
            "A rising month. Green closes up, red closes down.",
            "The same length of series, drifting down.",
            "Wider swings from one day to the next.",
            "Sixty sessions instead of twenty-four.",
        ],
        G::Sankey => &[
            "Signups flowing from three channels into trial, paid, and churn.",
            "Income on the left, spending on the right.",
            "Three channels splitting straight into two plans.",
            "Many-to-many links — every source feeds every sink.",
        ],
        _ => &[],
    };
    lines.get(i).copied().unwrap_or("")
}
