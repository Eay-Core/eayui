use super::*;
use eayui_core::{EayTheme, UiArena};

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
    assert_eq!(compute_y_ticks(340.0), [400.0, 200.0, 0.0]);
    assert_eq!(compute_y_ticks(400.0), [400.0, 200.0, 0.0]);
    assert_eq!(compute_y_ticks(87.0), [100.0, 50.0, 0.0]);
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

#[test]
fn pie_clicks_should_resolve_the_slice_under_the_pointer_by_angle() {
    let t = EayTheme::dark();
    let clicked = |(x, y): (f32, f32), tooltip: bool| {
        let mut a = UiArena::default();
        let bounds = eayui_core::Rect {
            x: 0.0,
            y: 0.0,
            width: 300.0,
            height: 200.0,
        };
        a.pointer
            .tracked_rects
            .insert(0x4856_0000_0000_0000 ^ 5, (bounds, None));
        a.pointer.pos = Some((x, y));
        Chart::new((0..4).map(|i| ChartPoint::new(format!("s{i}"), 1.0)))
            .kind(ChartKind::Pie)
            .size(300.0, 200.0)
            .id(5)
            .show_tooltip(tooltip)
            .on_select(TestPick)
            .build(&mut a, &t);
        a.nodes
            .iter()
            .filter_map(|n| n.on_click)
            .collect::<Vec<_>>()
    };
    // Four equal slices clockwise from 12 o'clock around (150, 100); slice `i`
    // dispatches the indexed family id `base + i`.
    let base = eayui_core::indexed(TestPick);
    for tooltip in [true, false] {
        assert_eq!(clicked((190.0, 120.0), tooltip), [base + 1]);
        assert_eq!(clicked((110.0, 80.0), tooltip), [base + 3]);
        assert!(
            clicked((290.0, 100.0), tooltip).is_empty(),
            "outside the pie"
        );
    }
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct TestPick(usize);
#[cfg(test)]
impl eayui_core::Message for TestPick {}

#[test]
fn neighbouring_area_strips_share_a_side_without_covering_each_other() {
    let mut arena = UiArena::default();
    let c = EayTheme::dark().colors.accent;
    let mut strip =
        |x0, x1| super::primitives::gpu_area_trap(&mut arena, x0, 5.0, x1, 8.0, 40.0, c, c);
    let (a, b) = (strip(10.0, 10.4), strip(10.4, 17.0));
    let side = |n: eayui_core::NodeId| {
        let s = &arena.nodes[n].style;
        (s.inset[3], s.width)
    };
    let ((l, w), (next, _)) = (side(a), side(b));
    assert_eq!(l.zip(w).map(|(l, w)| l + w), next);
}

#[test]
fn neighbouring_ticks_never_read_the_same() {
    use super::types::format_tick;
    let ticks = |step: f32| (0..5).map(move |i| format_tick(0.8 + step * i as f32, step, ""));
    assert!(ticks(0.05).eq(["0.80", "0.85", "0.90", "0.95", "1.00"]));
    assert_eq!(format_tick(1_250.0, 250.0, ""), "1.25k");
    assert_eq!(format_tick(-0.000_001, 0.5, ""), "0.0");
    assert_eq!(format_tick(300.0, 100.0, " ms"), "300 ms");
}

#[test]
fn right_to_left_area_strips_keep_their_heights() {
    let mut arena = UiArena::default();
    let c = EayTheme::dark().colors.accent;
    let mut strip = |x0, y0, x1, y1| {
        let id = super::primitives::gpu_area_trap(&mut arena, x0, y0, x1, y1, 40.0, c, c);
        format!("{:?}", arena.nodes[id].style)
    };
    assert_eq!(strip(10.0, 5.0, 17.0, 8.0), strip(17.0, 8.0, 10.0, 5.0));
}
