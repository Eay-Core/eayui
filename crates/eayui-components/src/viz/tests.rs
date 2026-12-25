use super::calendar::{level, week_count};
use super::density::hex_round;
use super::flow::sankey_layers;
use super::hierarchy::{sunburst_spans, waffle_counts};
use super::layout::{beeswarm, force_layout, tree_layout};
use super::stats::{histogram, quantile, sorted, summarize};
use super::*;
use eayui_core::{EayTheme, UiArena};

#[test]
fn nice_scale_should_round_outward_to_friendly_steps() {
    assert_eq!(nice_scale(3.0, 97.0, 4), (0.0, 100.0, 25.0));
    assert_eq!(nice_scale(0.0, 0.8, 4), (0.0, 0.8, 0.2));
    let (lo, hi, _) = nice_scale(5.0, 5.0, 4);
    assert!(lo < 5.0 && hi > 5.0);
}

#[test]
fn quantiles_and_box_summary_should_match_tukey_definition() {
    let s = sorted(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 100.0]);
    assert_eq!(quantile(&s, 0.5), 5.0);
    let sum = summarize(&s);
    assert_eq!((sum.q1, sum.median, sum.q3), (3.0, 5.0, 7.0));
    assert_eq!(sum.hi, 8.0);
    assert_eq!(sum.outliers, vec![100.0]);
}

#[test]
fn histogram_should_count_every_sample_including_the_max() {
    let counts = histogram(&[0.0, 0.5, 1.0, 1.0], 0.0, 1.0, 2);
    assert_eq!(counts, vec![1, 3]);
}

#[test]
fn tree_layout_should_centre_parents_over_leaves() {
    let (lay, depth, leaves) = tree_layout(&[None, Some(0), Some(0), Some(1), Some(1)]);
    assert_eq!((depth, leaves), (2, 3));
    assert_eq!(lay[3], (2, 0.0));
    assert_eq!(lay[1], (1, 0.5));
    assert_eq!(lay[0].1, (0.5 + 2.0) / 2.0);
}

#[test]
fn force_layout_should_normalize_into_unit_square() {
    let pos = force_layout(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)], 80);
    assert!(
        pos.iter()
            .all(|p| (0.0..=1.0).contains(&p.0) && (0.0..=1.0).contains(&p.1))
    );
}

#[test]
fn beeswarm_should_never_overlap_dots() {
    let xs = [10.0, 10.5, 11.0, 11.5, 12.0, 30.0];
    let ys = beeswarm(&xs, 3.0);
    for i in 0..xs.len() {
        for j in (i + 1)..xs.len() {
            let d = ((xs[i] - xs[j]).powi(2) + (ys[i] - ys[j]).powi(2)).sqrt();
            assert!(d >= 6.0 * 0.98 - 1e-3, "{i} and {j} overlap");
        }
    }
}

#[test]
fn hierarchy_helpers_should_conserve_totals() {
    let spans = sunburst_spans(&[(None, 0.0), (Some(0), 1.0), (Some(0), 3.0), (None, 4.0)]);
    assert!((spans[0].1 - std::f32::consts::PI).abs() < 1e-4);
    assert!((spans[2].1 / spans[1].1 - 3.0).abs() < 1e-4);
    assert_eq!(spans[1].2, 1);
    let counts = waffle_counts(&[33.3, 33.3, 33.4], 100);
    assert_eq!(counts.iter().sum::<usize>(), 100);
}

#[test]
fn sankey_layers_and_hex_round_should_be_stable() {
    assert_eq!(
        sankey_layers(4, &[(0, 1, 1.0), (1, 2, 1.0), (0, 3, 1.0), (3, 2, 1.0)]),
        vec![0, 1, 2, 1]
    );
    assert_eq!(hex_round(0.1, -0.1), (0, 0));
    assert_eq!(hex_round(0.9, 0.05), (1, 0));
}

#[test]
fn calendar_level_should_bin_counts_into_five_steps() {
    assert_eq!(level(0.0, 10.0), 0);
    assert_eq!(level(1.0, 10.0), 1);
    assert_eq!(level(10.0, 10.0), 4);
    assert_eq!(week_count(365, 6), 53);
    assert_eq!(week_count(0, 0), 0);
}

#[test]
fn every_viz_chart_should_build_with_data_and_when_empty() {
    let mut a = UiArena::default();
    let t = EayTheme::dark();
    let pts = [(1.0, 2.0), (2.0, 3.5), (3.0, 1.0), (4.0, 4.0)];
    let groups = || {
        vec![
            ("A", vec![1.0, 2.0, 2.5, 3.0, 9.0]),
            ("B", vec![2.0, 3.0, 4.0]),
        ]
    };
    let empty_groups: Vec<(&str, Vec<f32>)> = Vec::new();
    let nodes = [
        ScatterChart::new(pts)
            .series([(0.5, 1.0)])
            .connect(true)
            .build(&mut a, &t),
        ScatterChart::new([]).build(&mut a, &t),
        ComposedChart::new([("Q1", 3.0, 4.0), ("Q2", 5.0, 2.0)]).build(&mut a, &t),
        HistogramChart::new([1.0, 2.0, 2.0, 5.0])
            .bins(4)
            .build(&mut a, &t),
        HistogramChart::new([]).build(&mut a, &t),
        EcdfChart::new([3.0, 1.0, 2.0])
            .series([2.0, 4.0])
            .build(&mut a, &t),
        WaterfallChart::new([("Start", 10.0), ("Cost", -4.0)])
            .total("End")
            .build(&mut a, &t),
        LollipopChart::new([("Mon", 3.0)]).build(&mut a, &t),
        DumbbellChart::new([("A", 1.0, 3.0)]).build(&mut a, &t),
        SlopeChart::new(("2023", "2024"), [("A", 1.0, 3.0), ("B", 4.0, 2.0)]).build(&mut a, &t),
        BumpChart::new(["Q1", "Q2"], [("A", vec![1, 2]), ("B", vec![2, 1])]).build(&mut a, &t),
        DivergingBarChart::new([("Q", vec![10.0, 20.0, 30.0, 25.0, 15.0])]).build(&mut a, &t),
        DivergingBarChart::new([("Q", Vec::new())]).build(&mut a, &t),
        ErrorBarChart::new([("A", 2.0, 1.0, 3.0)]).build(&mut a, &t),
        BoxPlot::new(groups()).build(&mut a, &t),
        BoxPlot::new(empty_groups.clone()).build(&mut a, &t),
        ViolinPlot::new(groups()).build(&mut a, &t),
        RidgelinePlot::new(groups()).build(&mut a, &t),
        BeeswarmChart::new(groups()).build(&mut a, &t),
        HeatmapChart::new(["r"], ["a", "b"], [1.0, 2.0]).build(&mut a, &t),
        HeatmapChart::new(Vec::<&str>::new(), Vec::<&str>::new(), []).build(&mut a, &t),
        CalendarHeatmap::new([0.0, 2.0, 9.0])
            .starts(Weekday::Sat, 10)
            .hatch(true)
            .quarters(true)
            .cell(22.0)
            .build(&mut a, &t),
        CalendarHeatmap::new([]).loading(true).build(&mut a, &t),
        HexbinChart::new(pts).radius(6.0).build(&mut a, &t),
        DensityChart::new(pts).show_points(false).build(&mut a, &t),
        VectorFieldChart::new(2, 1, [(1.0, 0.0), (0.0, 0.0)]).build(&mut a, &t),
        CandlestickChart::new([("D1", 10.0, 12.0, 9.0, 11.0)]).build(&mut a, &t),
        GanttChart::new([("Design", 0.0, 3.0)])
            .today(1.5)
            .build(&mut a, &t),
        GaugeChart::new(72.0, 0.0, 100.0)
            .caption("CPU")
            .build(&mut a, &t),
        GaugeChart::new(-5.0, 0.0, 0.0)
            .segments(1)
            .build(&mut a, &t),
        FunnelChart::new([("Visits", 100.0), ("Paid", 20.0)]).build(&mut a, &t),
        SunburstChart::new([("Root", None, 0.0), ("Leaf", Some(0), 2.0)]).build(&mut a, &t),
        MarimekkoChart::new(["x", "y"], [("A", vec![1.0, 2.0])]).build(&mut a, &t),
        WaffleChart::new([("A", 60.0), ("B", 40.0)]).build(&mut a, &t),
        SankeyChart::new(["a", "b", "c"], [(0, 1, 2.0), (1, 2, 1.0), (2, 0, 1.0)])
            .build(&mut a, &t),
        SankeyChart::new(Vec::<&str>::new(), []).build(&mut a, &t),
        StreamChart::new(["a", "b", "c"], [("S", vec![1.0, 3.0, 2.0])]).build(&mut a, &t),
        StreamChart::new(Vec::<&str>::new(), empty_groups).build(&mut a, &t),
        TreeChart::new([("root", None), ("a", Some(0)), ("cycle", Some(2))]).build(&mut a, &t),
        NetworkChart::new(["a", "b"], [(0, 1), (0, 9)])
            .groups([1])
            .build(&mut a, &t),
    ];
    assert!(nodes.iter().all(|n| a.nodes.get(*n).is_some()));
}

#[test]
fn pick_should_prefer_the_smallest_region_and_respect_wedge_angles() {
    use super::interact::pick;
    use std::f32::consts::{FRAC_PI_2, PI};
    let hits = [
        Hit::rect(0.0, 0.0, 100.0, 100.0, "column"),
        Hit::circle(50.0, 50.0, 4.0, "dot"),
        Hit::rect(200.0, 0.0, -20.0, 10.0, "negative width"),
    ];
    assert_eq!(pick(&hits, 51.0, 52.0), Some(1));
    assert_eq!(pick(&hits, 10.0, 10.0), Some(0));
    assert_eq!(pick(&hits, 190.0, 5.0), Some(2));
    assert_eq!(pick(&hits, 150.0, 5.0), None);

    // Quarter ring from 12 o'clock to 3 o'clock (clockwise, screen coordinates).
    let ring = [Hit::wedge(
        (0.0, 0.0),
        (10.0, 20.0),
        -FRAC_PI_2,
        FRAC_PI_2,
        "q1",
    )];
    assert_eq!(pick(&ring, 10.0, -10.0), Some(0));
    assert_eq!(pick(&ring, -10.0, -10.0), None);
    assert_eq!(pick(&ring, 2.0, -2.0), None);
    let wrap = [Hit::wedge(
        (0.0, 0.0),
        (0.0, 20.0),
        PI * 0.9,
        PI * 0.4,
        "wraps",
    )];
    assert_eq!(pick(&wrap, -10.0, -1.0), Some(0));
}

#[test]
fn hovering_a_mark_should_add_highlight_and_tooltip() {
    let t = EayTheme::dark();
    let nodes_with_pointer = |pos: Option<(f32, f32)>| {
        let mut a = UiArena::default();
        let bounds = eayui_core::Rect {
            x: 0.0,
            y: 0.0,
            width: 300.0,
            height: 200.0,
        };
        a.pointer
            .tracked_rects
            .insert(0x5649_5A00_0000_0000 ^ 9, (bounds, None));
        a.pointer.pos = pos;
        FunnelChart::new([("A", 10.0), ("B", 5.0)])
            .size(300.0, 200.0)
            .id(9)
            .animate(false)
            .show_tooltip(true)
            .build(&mut a, &t);
        a.nodes.len()
    };
    let idle = nodes_with_pointer(None);
    // Two stages in 300px: the first bar spans x 40..110, the gap sits at x 150.
    assert!(nodes_with_pointer(Some((75.0, 100.0))) > idle);
    assert_eq!(
        nodes_with_pointer(Some((150.0, 100.0))),
        idle,
        "gap between bars"
    );
    assert_eq!(
        nodes_with_pointer(Some((400.0, 100.0))),
        idle,
        "outside bounds"
    );
}

#[test]
fn entrance_should_start_hidden_and_be_skippable() {
    let t = EayTheme::dark();
    let mut a = UiArena::default();
    let base = VizBase::new(100.0, 60.0);
    assert_eq!(base.begin(&mut a, Reveal::Wipe).p, 0.0);
    a.elapsed_secs += 2.0;
    assert_eq!(
        base.begin(&mut a, Reveal::Wipe).p,
        0.0,
        "auto key advances per call"
    );
    let mut fixed = VizBase::new(100.0, 60.0);
    fixed.id = Some(7);
    assert_eq!(fixed.begin(&mut a, Reveal::Wipe).p, 0.0);
    a.elapsed_secs += 2.0;
    assert_eq!(fixed.begin(&mut a, Reveal::Wipe).p, 1.0);
    fixed.animate = false;
    let fx = fixed.begin(&mut a, Reveal::Rise);
    assert_eq!(fx.p, 1.0);
    let node = fixed.finish(&mut a, &t, fx, Vec::new(), &[]);
    assert!(a.nodes.get(node).is_some());
}

#[test]
fn slope_labels_keep_their_distance() {
    let mut ys = [50.0, 20.0, 51.0, 98.0, 99.0];
    super::compare::spread(&mut ys, 12.0, 100.0);
    let mut sorted = ys;
    sorted.sort_by(f32::total_cmp);
    assert!(sorted.windows(2).all(|w| w[1] - w[0] >= 11.99), "{ys:?}");
    assert!(ys[1] < ys[0] && ys[0] < ys[2] && ys[4] <= 100.0, "{ys:?}");
}
