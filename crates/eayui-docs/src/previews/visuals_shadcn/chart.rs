//! `Chart` preview: kind switcher plus the selected chart.

use super::*;
use eayui_components::ui;

pub(super) fn build_chart_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
    stage_w: f32,
) -> NodeId {
    let pal = eayui_components::chart_blue_palette();
    let mode_names = [
        "Grouped Bar",
        "Area (Smooth)",
        "Line (Dots)",
        "Donut + Text",
        "Radar",
        "Radial Gauge",
        "Negative Bar",
        "Horizontal",
    ];
    let mode_idx = state.chart_kind_idx % mode_names.len();

    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
    let desk = [186.0, 305.0, 237.0, 73.0, 209.0, 214.0];
    let mob = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];
    let chart = match mode_idx {
        1 => Chart::multi_series(
            months,
            [
                ChartSeries::new("Mobile", pal[0], mob),
                ChartSeries::new("Desktop", pal[2], desk),
            ],
        )
        .kind(ChartKind::StackedArea)
        .curve(eayui_components::ChartCurve::Smooth)
        .legend_bottom(true)
        .show_y_axis(false)
        .size(stage_w, 140.0)
        .title("Area Chart - Desktop vs Mobile")
        .subtitle("Anti-aliased Catmull-Rom GPU spline with vertical gradient")
        .selected(state.chart_selected)
        .on_select(|i| crate::Msg::Preview(crate::PreviewMsg::ChartSelect(i)))
        .id(102)
        .build(arena, theme),
        2 => Chart::multi_series(
            months,
            [
                ChartSeries::new("Desktop", pal[1], desk),
                ChartSeries::new("Mobile", pal[0], mob),
            ],
        )
        .kind(ChartKind::Line)
        .curve(eayui_components::ChartCurve::Smooth)
        .dot_style(eayui_components::ChartDotStyle::Dot)
        .legend_bottom(true)
        .show_y_axis(false)
        .size(stage_w, 140.0)
        .title("Line Chart - Multiple Series")
        .subtitle("Click any month column to inspect values")
        .selected(state.chart_selected)
        .on_select(|i| crate::Msg::Preview(crate::PreviewMsg::ChartSelect(i)))
        .id(103)
        .build(arena, theme),
        3 => ui!(arena, theme =>
            Chart(
                [
                    ChartPoint::new("Chrome", 275.0).color(pal[0]),
                    ChartPoint::new("Safari", 200.0).color(pal[1]),
                    ChartPoint::new("Firefox", 187.0).color(pal[2]),
                    ChartPoint::new("Edge", 173.0).color(pal[3]),
                    ChartPoint::new("Other", 90.0).color(pal[4]),
                ],
                kind: ChartKind::Donut,
                active_index: state.chart_pie_selected,
                center_metric: ("1,125", "Visitors"),
                show_legend: true,
                size: (stage_w, 165.0),
                title: "Donut Chart - Browser Visitors",
                on_select: |i| crate::Msg::Preview(crate::PreviewMsg::ChartPie(i)),
                id: 104,
            )
        ),
        4 => Chart::multi_series(
            months,
            [
                ChartSeries::new("Desktop", pal[0], desk),
                ChartSeries::new("Mobile", pal[2], mob),
            ],
        )
        .kind(ChartKind::Radar)
        .legend_bottom(true)
        .size(stage_w, 175.0)
        .title("Radar Chart - 6-Month Profile")
        .id(105)
        .build(arena, theme),
        5 => ui!(arena, theme =>
            Chart(
                [
                    ChartPoint::new("Desktop", 1260.0).color(pal[0]),
                    ChartPoint::new("Mobile", 570.0).color(pal[2]),
                ],
                kind: ChartKind::Radial,
                radial_mode: eayui_components::ChartRadialMode::StackedHalf,
                center_metric: ("1,830", "Visitors"),
                size: (stage_w, 165.0),
                title: "Radial Chart - Semi-Circle Gauge",
                id: 106,
            )
        ),
        6 => ui!(arena, theme =>
            Chart(
                [
                    ChartPoint::signed("Jan", 186.0).color(pal[1]),
                    ChartPoint::signed("Feb", 205.0).color(pal[1]),
                    ChartPoint::signed("Mar", -207.0).color(pal[3]),
                    ChartPoint::signed("Apr", 173.0).color(pal[1]),
                    ChartPoint::signed("May", -209.0).color(pal[3]),
                    ChartPoint::signed("Jun", 214.0).color(pal[1]),
                ],
                kind: ChartKind::NegativeBar,
                size: (stage_w, 155.0),
                title: "Bar Chart - Negative Diverging",
                id: 107,
            )
        ),
        7 => ui!(arena, theme =>
            Chart(
                [
                    ChartPoint::new("Chrome", 275.0).color(pal[0]),
                    ChartPoint::new("Safari", 200.0).color(pal[1]),
                    ChartPoint::new("Firefox", 187.0).color(pal[2]),
                    ChartPoint::new("Edge", 173.0).color(pal[3]),
                    ChartPoint::new("Other", 90.0).color(pal[4]),
                ],
                kind: ChartKind::HorizontalBar,
                custom_labels: true,
                size: (stage_w, 155.0),
                title: "Horizontal Bar - Custom Labels",
                selected: state.chart_horiz_selected,
                on_select: |i| crate::Msg::Preview(crate::PreviewMsg::ChartHoriz(i)),
                id: 108,
            )
        ),
        _ => Chart::multi_series(
            months,
            [
                ChartSeries::new("Desktop", pal[2], desk)
                    .hidden(state.chart_series_hidden[0])
                    .on_toggle(crate::Msg::Preview(crate::PreviewMsg::ChartSeries(0))),
                ChartSeries::new("Mobile", pal[0], mob)
                    .hidden(state.chart_series_hidden[1])
                    .on_toggle(crate::Msg::Preview(crate::PreviewMsg::ChartSeries(1))),
            ],
        )
        .kind(ChartKind::GroupedBar)
        .legend_bottom(true)
        .show_y_axis(false)
        .size(stage_w, 145.0)
        .title("Bar Chart - Desktop vs Mobile")
        .subtitle("Click bars or legend items to inspect and toggle series")
        .selected(state.chart_selected)
        .on_select(|i| crate::Msg::Preview(crate::PreviewMsg::ChartSelect(i)))
        .id(101)
        .build(arena, theme),
    };
    ui!(arena, theme =>
        Column(
            gap: theme.space.sm,
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: theme.space.xs,
                    children: [
                        Button(
                            format!("Chart: {} (cycle)", mode_names[mode_idx]),
                            variant: ButtonVariant::Secondary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::ChartToggle),
                        ),
                        Button(
                            "Open Charts Library",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Charts(
                                crate::ChartsMsg::OpenLibrary,
                            )),
                        ),
                    ],
                ),
                chart,
            ],
        )
    )
}
