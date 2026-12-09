use eayui_core::{EayTheme, UiArena};
use super::*;

#[test]
fn normalize_chart_heights_should_scale_relative_to_peak() {
    let pts = [ChartPoint::new("A", 50.0), ChartPoint::new("B", 100.0)];
    let h = normalize_chart_heights(&pts, 100.0);
    assert!((h[0] - 50.0).abs() < 1e-3);
    assert!((h[1] - 100.0).abs() < 1e-3);
}

#[test]
fn interpolate_wave_samples_should_produce_smooth_points() {
    let pts = [
        ChartPoint::new("A", 20.0),
        ChartPoint::new("B", 100.0),
        ChartPoint::new("C", 40.0),
    ];
    let samples = interpolate_wave_samples(&pts, 100.0, 4);
    assert_eq!(samples.len(), 9);
}

#[test]
fn compute_y_ticks_and_format_value_should_format_cleanly() {
    assert_eq!(compute_y_ticks(340.0), [340.0, 170.0, 0.0]);
    assert_eq!(format_chart_value(1_250.0, ""), "1.2k");
    assert_eq!(format_chart_value(340.0, " ms"), "340 ms");
    assert_eq!(format_chart_value(14.5, "%"), "14.5%");
}

#[test]
fn pie_donut_wave_and_patterned_bar_charts_should_build_without_panic() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();

    for pattern in [
        ChartFillPattern::Solid,
        ChartFillPattern::Striped,
        ChartFillPattern::Dotted,
        ChartFillPattern::Gradient,
    ] {
        let bar = Chart::new([ChartPoint::new("A", 50.0), ChartPoint::new("B", 100.0)])
            .pattern(pattern)
            .id(1)
            .build(&mut arena, &t);
        assert!(!arena.nodes[bar].children.is_empty());
    }

    let wave = Chart::new([
        ChartPoint::new("Jan", 40.0),
        ChartPoint::new("Feb", 90.0),
        ChartPoint::new("Mar", 60.0),
    ])
    .kind(ChartKind::Wave)
    .id(2)
    .build(&mut arena, &t);
    assert!(!arena.nodes[wave].children.is_empty());

    let donut = Chart::new([
        ChartPoint::new("Desktop", 62.0),
        ChartPoint::new("Mobile", 28.0),
        ChartPoint::new("Tablet", 10.0),
    ])
    .kind(ChartKind::Donut)
    .selected(Some(0))
    .id(3)
    .build(&mut arena, &t);
    assert!(!arena.nodes[donut].children.is_empty());

    let pie = Chart::new([ChartPoint::new("Rust", 80.0), ChartPoint::new("WGSL", 20.0)])
        .kind(ChartKind::Pie)
        .id(4)
        .build(&mut arena, &t);
    assert!(!arena.nodes[pie].children.is_empty());
}
