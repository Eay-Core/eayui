//! Registry of every chart type shown in the `/charts` gallery.

use eayui_components::IconKind;

/// What a reader wants to find out. Filters the gallery (index `0` in the UI is all charts).
pub(super) struct Goal {
    pub(super) name: &'static str,
    pub(super) question: &'static str,
    pub(super) icon: IconKind,
}

const fn goal(name: &'static str, question: &'static str, icon: IconKind) -> Goal {
    Goal {
        name,
        question,
        icon,
    }
}

pub(super) const GOALS: [Goal; 7] = [
    goal(
        "Change over time",
        "Is it going up or down?",
        IconKind::LineChart,
    ),
    goal("Comparison", "Which one is bigger?", IconKind::BarChart),
    goal(
        "Parts of a whole",
        "What is it made of?",
        IconKind::PieChart,
    ),
    goal("Spread", "What is normal, what is rare?", IconKind::Sigma),
    goal(
        "Relationship",
        "Do two things move together?",
        IconKind::ChartScatter,
    ),
    goal(
        "Flow and structure",
        "Where does it go?",
        IconKind::Workflow,
    ),
    goal("Progress", "How far along are we?", IconKind::Target),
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

/// One gallery card: name, index into [`GOALS`], and when to use the chart.
pub(super) struct Entry {
    pub(super) kind: G,
    pub(super) name: &'static str,
    pub(super) goal: usize,
    pub(super) blurb: &'static str,
}

const fn e(kind: G, name: &'static str, goal: usize, blurb: &'static str) -> Entry {
    Entry {
        kind,
        name,
        goal,
        blurb,
    }
}

/// All gallery entries in "popular first" order.
pub(super) const ENTRIES: [Entry; 43] = [
    e(G::Line, "Line chart", 0, "Follow a value through time."),
    e(
        G::Area,
        "Area chart",
        0,
        "A trend where the amount matters as much as the direction.",
    ),
    e(G::Bar, "Bar chart", 1, "Compare amounts side by side."),
    e(G::Pie, "Pie chart", 2, "Show a few parts of one whole."),
    e(
        G::Ring,
        "Ring chart",
        2,
        "A pie with room for the total in the middle.",
    ),
    e(G::Gauge, "Gauge", 6, "One reading against its range."),
    e(G::Heatmap, "Heatmap", 0, "A year of days at a glance."),
    e(
        G::Funnel,
        "Funnel chart",
        5,
        "See where people drop out between steps.",
    ),
    e(
        G::Candlestick,
        "Candlestick chart",
        0,
        "Open, high, low and close of a price.",
    ),
    e(
        G::Sankey,
        "Sankey diagram",
        5,
        "Follow amounts as they split and join.",
    ),
    e(
        G::Radar,
        "Radar chart",
        1,
        "Compare profiles across several qualities.",
    ),
    e(
        G::LiveLine,
        "Live line chart",
        0,
        "A signal that keeps moving.",
    ),
    e(
        G::Composed,
        "Composed chart",
        0,
        "Two measures of one period, as bars and a line.",
    ),
    e(
        G::Scatter,
        "Scatter chart",
        4,
        "Find out whether two numbers move together.",
    ),
    e(
        G::Sunburst,
        "Sunburst chart",
        2,
        "Shares of shares, ring by ring.",
    ),
    e(
        G::Gantt,
        "Gantt chart",
        6,
        "Tasks, their length and their overlap.",
    ),
    e(
        G::Waterfall,
        "Waterfall chart",
        1,
        "What pushed a total up and what pulled it down.",
    ),
    e(
        G::Lollipop,
        "Lollipop chart",
        1,
        "Bars with less ink, for longer lists.",
    ),
    e(
        G::Dumbbell,
        "Dumbbell chart",
        1,
        "Before and after, one row each.",
    ),
    e(
        G::Uncertainty,
        "Uncertainty chart",
        3,
        "An average with the range it may lie in.",
    ),
    e(G::Bump, "Bump chart", 0, "Who overtakes whom in a ranking."),
    e(
        G::Slope,
        "Slope chart",
        0,
        "The change between exactly two moments.",
    ),
    e(
        G::Sparkline,
        "Sparkline",
        0,
        "A trend small enough to sit next to a number.",
    ),
    e(
        G::Radial,
        "Radial chart",
        1,
        "A handful of values as rings.",
    ),
    e(
        G::Treemap,
        "Treemap",
        2,
        "Many parts of one whole, sized by weight.",
    ),
    e(
        G::Tree,
        "Tree chart",
        5,
        "Who belongs to whom, from left to right.",
    ),
    e(G::Network, "Network chart", 5, "What is connected to what."),
    e(
        G::Waffle,
        "Waffle chart",
        2,
        "Percentages you can count in squares.",
    ),
    e(
        G::Marimekko,
        "Marimekko chart",
        2,
        "Shares inside columns that differ in size.",
    ),
    e(
        G::Stream,
        "Stream chart",
        0,
        "Many layers rising and falling together.",
    ),
    e(
        G::Diverging,
        "Diverging bar chart",
        1,
        "Agreement against disagreement, around the middle.",
    ),
    e(
        G::Histogram,
        "Histogram",
        3,
        "How often each range of values occurs.",
    ),
    e(
        G::Ridgeline,
        "Ridgeline plot",
        3,
        "The shape of many groups, one behind the other.",
    ),
    e(
        G::Ecdf,
        "ECDF chart",
        3,
        "Which share of the values stays below a limit.",
    ),
    e(
        G::Beeswarm,
        "Beeswarm chart",
        3,
        "Every single value, without overlap.",
    ),
    e(G::Violin, "Violin plot", 3, "The full shape of each group."),
    e(
        G::BoxPlot,
        "Box plot",
        3,
        "Median, quartiles and outliers of each group.",
    ),
    e(
        G::Hexbin,
        "Hexbin chart",
        4,
        "Where thousands of points pile up.",
    ),
    e(
        G::Density,
        "Density chart",
        4,
        "Hotspots in a cloud of points.",
    ),
    e(
        G::VectorField,
        "Vector field",
        4,
        "Direction and strength at every place.",
    ),
    e(
        G::StackedArea,
        "Stacked area chart",
        0,
        "A total and its parts through time.",
    ),
    e(
        G::GroupedBar,
        "Grouped bar chart",
        1,
        "Compare several series in each category.",
    ),
    e(
        G::HorizontalBar,
        "Horizontal bar chart",
        1,
        "A ranking with long names.",
    ),
];

/// Indices into [`ENTRIES`] matching `filter` (`0` = all, `n` = `GOALS[n - 1]`)
/// and an optional case-insensitive `query` against name and blurb.
pub(super) fn filtered(filter: usize, query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    ENTRIES
        .iter()
        .enumerate()
        .filter(|(_, e)| filter == 0 || e.goal + 1 == filter)
        .filter(|(_, e)| {
            q.is_empty()
                || e.name.to_ascii_lowercase().contains(&q)
                || e.blurb.to_ascii_lowercase().contains(&q)
        })
        .map(|(i, _)| i)
        .collect()
}
