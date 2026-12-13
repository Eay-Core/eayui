//! Deterministic sample data and renderers for every gallery chart type.

use super::entries::G;
use super::variant_render::variant_chart;
use super::variants::Opts;
use eayui_components::{
    BeeswarmChart, BoxPlot, BumpChart, Chart, ChartCurve, ChartKind, ChartPoint, ChartRadialMode,
    ChartSeries, ComposedChart, DensityChart, DivergingBarChart, DumbbellChart, EcdfChart,
    ErrorBarChart, GanttChart, HexbinChart, HistogramChart, LollipopChart, MarimekkoChart,
    NetworkChart, RidgelinePlot, ScatterChart, SlopeChart, StreamChart, SunburstChart, TreeChart,
    TreemapCanvas, TreemapItem, TreemapTone, VectorFieldChart, ViolinPlot, WaffleChart,
    WaterfallChart, chart_dark_palette, chart_light_palette,
};
use eayui_core::{EayTheme, NodeId, UiArena};
use std::f32::consts::TAU;

pub(super) const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
const MONTHS12: [&str; 12] = ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"];
pub(super) const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
pub(super) const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 273.0, 209.0, 314.0];
pub(super) const MOBILE: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

/// Tiny xorshift RNG so sample data is identical every frame.
pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub(super) fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub(super) fn normal(&mut self, mean: f32, sd: f32) -> f32 {
        let u1 = self.f().max(1e-6);
        let u2 = self.f();
        mean + sd * (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }

    fn normals(&mut self, n: usize, mean: f32, sd: f32) -> Vec<f32> {
        (0..n).map(|_| self.normal(mean, sd)).collect()
    }
}

pub(super) fn month_points(values: [f32; 6]) -> Vec<ChartPoint<'static>> {
    MONTHS
        .iter()
        .zip(values)
        .map(|(m, v)| ChartPoint::new(*m, v))
        .collect()
}

/// Renders the sample chart for `g` at `w`×`h`; `labels` toggles axes/labels (off for thumbnails).
pub(super) fn sample_chart(
    arena: &mut UiArena,
    theme: &EayTheme,
    g: G,
    w: f32,
    h: f32,
    labels: bool,
) -> NodeId {
    let pal = if theme.is_dark() {
        chart_dark_palette()
    } else {
        chart_light_palette()
    };
    let basic = |c: Chart<'static>| {
        c.framed(false)
            .size(w, h)
            .show_x_axis(labels)
            .show_y_axis(labels)
            .show_grid(labels)
            .show_legend(false)
            .show_tooltip(false)
    };
    let mut rng = Rng::new(g as u64 + 7);
    match g {
        G::Line
        | G::Area
        | G::Bar
        | G::Pie
        | G::Ring
        | G::Gauge
        | G::Heatmap
        | G::Funnel
        | G::Candlestick
        | G::Sankey
        | G::Radar
        | G::LiveLine => variant_chart(arena, theme, g, &Opts::preview(w, h, labels)),
        G::Sparkline => {
            let pts = (0..20).map(|i| ChartPoint::new("", 40.0 + rng.normal(0.0, 6.0) + i as f32));
            basic(Chart::new(pts))
                .kind(ChartKind::Area)
                .curve(ChartCurve::Smooth)
                .show_x_axis(false)
                .show_y_axis(false)
                .show_grid(false)
                .build(arena, theme)
        }
        G::Radial | G::HorizontalBar => {
            let browsers = [
                ("Chrome", 275.0),
                ("Safari", 200.0),
                ("Firefox", 187.0),
                ("Edge", 173.0),
                ("Other", 90.0),
            ];
            let pts = browsers
                .iter()
                .zip(pal)
                .map(|((l, v), c)| ChartPoint::new(*l, *v).color(c));
            let chart = basic(Chart::new(pts));
            match g {
                G::Radial => chart
                    .kind(ChartKind::Radial)
                    .radial_mode(ChartRadialMode::Rings),
                _ => chart.kind(ChartKind::HorizontalBar),
            }
            .build(arena, theme)
        }
        G::StackedArea | G::GroupedBar => {
            let series = [
                ChartSeries::new("Desktop", pal[0], DESKTOP),
                ChartSeries::new("Mobile", pal[1], MOBILE),
            ];
            basic(Chart::multi_series(MONTHS, series))
                .kind(if g == G::GroupedBar {
                    ChartKind::GroupedBar
                } else {
                    ChartKind::StackedArea
                })
                .build(arena, theme)
        }
        G::Composed => ComposedChart::new(
            MONTHS
                .iter()
                .zip(DESKTOP.iter().zip(MOBILE))
                .map(|(m, (b, l))| (*m, *b, l)),
        )
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Scatter => {
            let a: Vec<(f32, f32)> = (0..40)
                .map(|_| (rng.normal(30.0, 8.0), rng.normal(40.0, 9.0)))
                .collect();
            let b: Vec<(f32, f32)> = (0..40)
                .map(|_| (rng.normal(62.0, 9.0), rng.normal(68.0, 8.0)))
                .collect();
            ScatterChart::new(a)
                .series(b)
                .size(w, h)
                .show_labels(labels)
                .build(arena, theme)
        }
        G::Sunburst => SunburstChart::new([
            ("Web", None, 0.0),
            ("Docs", Some(0), 0.0),
            ("Blog", Some(0), 25.0),
            ("App", None, 0.0),
            ("iOS", Some(3), 30.0),
            ("Android", Some(3), 26.0),
            ("Desktop", Some(3), 12.0),
            ("API", None, 0.0),
            ("REST", Some(7), 22.0),
            ("GraphQL", Some(7), 14.0),
            ("Guides", Some(1), 22.0),
            ("Reference", Some(1), 18.0),
        ])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Gantt => GanttChart::new([
            ("Research", 0.0, 3.0),
            ("Design", 2.0, 6.0),
            ("Build", 5.0, 12.0),
            ("QA", 10.0, 14.0),
            ("Launch", 13.0, 15.0),
        ])
        .today(8.0)
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Waterfall => WaterfallChart::new([
            ("Revenue", 420.0),
            ("COGS", -160.0),
            ("Payroll", -120.0),
            ("Services", 90.0),
            ("Tax", -45.0),
        ])
        .total("Net")
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Lollipop => LollipopChart::new(
            DAYS.iter()
                .zip([82.0, 94.0, 88.0, 97.0, 76.0, 41.0, 37.0])
                .map(|(d, v)| (*d, v)),
        )
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Dumbbell => DumbbellChart::new([
            ("Search", 12.0, 31.0),
            ("Payments", 22.0, 28.0),
            ("Feed", 35.0, 18.0),
            ("Profile", 9.0, 24.0),
            ("Settings", 15.0, 21.0),
        ])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Uncertainty => ErrorBarChart::new([
            ("Model A", 0.72, 0.64, 0.80),
            ("Model B", 0.78, 0.73, 0.83),
            ("Model C", 0.66, 0.55, 0.74),
            ("Model D", 0.84, 0.80, 0.88),
            ("Model E", 0.70, 0.61, 0.77),
        ])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Bump => BumpChart::new(
            ["2021", "2022", "2023", "2024", "2025", "2026"],
            [
                ("TypeScript", vec![2, 1, 1, 2, 1, 1]),
                ("Python", vec![1, 2, 2, 1, 2, 2]),
                ("Rust", vec![5, 4, 3, 3, 3, 3]),
                ("Go", vec![3, 3, 4, 5, 4, 5]),
                ("Java", vec![4, 5, 5, 4, 5, 4]),
            ],
        )
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Slope => SlopeChart::new(
            ("2023", "2024"),
            [
                ("Web", 42.0, 58.0),
                ("iOS", 35.0, 31.0),
                ("Android", 28.0, 37.0),
                ("Desktop", 19.0, 14.0),
                ("API", 11.0, 24.0),
            ],
        )
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Treemap => {
            let items = [
                TreemapItem::new("Platform", 420.0).tone(TreemapTone::Accent),
                TreemapItem::new("Machine Learning", 310.0),
                TreemapItem::new("Data", 220.0).tone(TreemapTone::Success),
                TreemapItem::new("Infra", 180.0),
                TreemapItem::new("Design", 120.0).tone(TreemapTone::Warning),
                TreemapItem::new("Security", 90.0),
                TreemapItem::new("Ops", 60.0),
            ];
            TreemapCanvas::new(&items, w, h).build(arena, theme)
        }
        G::Tree => TreeChart::new([
            ("Eng", None),
            ("Platform", Some(0)),
            ("Product", Some(0)),
            ("Intelligence", Some(0)),
            ("API", Some(1)),
            ("Infra", Some(1)),
            ("Web", Some(2)),
            ("iOS", Some(2)),
            ("Design", Some(2)),
            ("Applied ML", Some(3)),
            ("Search", Some(3)),
        ])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Network => NetworkChart::new(
            [
                "Core", "Auth", "Billing", "Search", "Feed", "Notify", "Users", "Cache", "DB",
                "Queue", "Mail", "Push",
            ],
            [
                (0, 1),
                (0, 2),
                (0, 3),
                (0, 4),
                (1, 6),
                (2, 6),
                (3, 7),
                (4, 7),
                (7, 8),
                (6, 8),
                (4, 5),
                (5, 9),
                (9, 10),
                (9, 11),
                (2, 9),
            ],
        )
        .groups([0, 1, 1, 2, 2, 3, 1, 4, 4, 3, 3, 3])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Waffle => WaffleChart::new([
            ("Chrome", 62.0),
            ("Safari", 21.0),
            ("Edge", 9.0),
            ("Firefox", 5.0),
            ("Other", 3.0),
        ])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Marimekko => MarimekkoChart::new(
            ["Enterprise", "SMB", "Consumer"],
            [
                ("NA", vec![40.0, 25.0, 35.0]),
                ("EU", vec![30.0, 35.0, 35.0]),
                ("APAC", vec![20.0, 30.0, 50.0]),
                ("LATAM", vec![15.0, 25.0, 60.0]),
            ],
        )
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Stream => {
            let series: Vec<(&str, Vec<f32>)> = ["Rock", "Pop", "Jazz", "Hip-hop", "Indie"]
                .iter()
                .enumerate()
                .map(|(k, name)| {
                    let vals = (0..12)
                        .map(|i| {
                            12.0 + 8.0 * (i as f32 * 0.6 + k as f32 * 1.3).sin().abs()
                                + rng.f() * 4.0
                        })
                        .collect();
                    (*name, vals)
                })
                .collect();
            StreamChart::new(MONTHS12, series)
                .size(w, h)
                .show_labels(labels)
                .build(arena, theme)
        }
        G::Diverging => DivergingBarChart::new([
            ("I know what's expected", vec![4.0, 8.0, 12.0, 46.0, 30.0]),
            ("My manager supports me", vec![8.0, 12.0, 18.0, 38.0, 24.0]),
            (
                "I have the tools I need",
                vec![10.0, 16.0, 20.0, 34.0, 20.0],
            ),
            (
                "Workload is sustainable",
                vec![18.0, 22.0, 20.0, 26.0, 14.0],
            ),
            (
                "Pay is fair for my role",
                vec![14.0, 20.0, 24.0, 28.0, 14.0],
            ),
        ])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Histogram => HistogramChart::new(rng.normals(320, 240.0, 60.0))
            .bins(18)
            .size(w, h)
            .show_labels(labels)
            .build(arena, theme),
        G::Ridgeline => {
            let groups: Vec<(&str, Vec<f32>)> = MONTHS
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    (
                        *m,
                        rng.normals(80, 4.0 + i as f32 * 3.0, 2.5 + i as f32 * 0.3),
                    )
                })
                .collect();
            RidgelinePlot::new(groups)
                .size(w, h)
                .show_labels(labels)
                .build(arena, theme)
        }
        G::Ecdf => {
            let a: Vec<f32> = rng
                .normals(200, 0.0, 0.5)
                .into_iter()
                .map(|v| 120.0 * v.exp())
                .collect();
            let b: Vec<f32> = rng
                .normals(200, 0.0, 0.4)
                .into_iter()
                .map(|v| 180.0 * v.exp())
                .collect();
            EcdfChart::new(a)
                .series(b)
                .size(w, h)
                .show_labels(labels)
                .build(arena, theme)
        }
        G::Beeswarm => BeeswarmChart::new([
            ("Payments", rng.normals(28, 14.0, 4.0)),
            ("Search", rng.normals(28, 22.0, 6.0)),
            ("Mobile", rng.normals(28, 30.0, 7.0)),
            ("Platform", rng.normals(28, 18.0, 3.0)),
        ])
        .size(w, h)
        .show_labels(labels)
        .build(arena, theme),
        G::Violin => {
            let mut bimodal = rng.normals(60, 900.0, 120.0);
            bimodal.extend(rng.normals(60, 1500.0, 140.0));
            ViolinPlot::new([
                ("Chrome", rng.normals(120, 1100.0, 180.0)),
                ("Safari", rng.normals(120, 1300.0, 220.0)),
                ("Firefox", bimodal),
                ("Edge", rng.normals(120, 1600.0, 300.0)),
            ])
            .size(w, h)
            .show_labels(labels)
            .build(arena, theme)
        }
        G::BoxPlot => {
            let mut group = |mean: f32, sd: f32| {
                let mut v = rng.normals(60, mean, sd);
                v.extend([mean + sd * 3.6, mean - sd * 3.2]);
                v
            };
            BoxPlot::new([
                ("p50", group(120.0, 18.0)),
                ("p75", group(160.0, 24.0)),
                ("p90", group(210.0, 30.0)),
                ("p99", group(290.0, 45.0)),
            ])
            .size(w, h)
            .show_labels(labels)
            .build(arena, theme)
        }
        G::Hexbin => {
            let pts: Vec<(f32, f32)> = (0..500)
                .map(|_| {
                    let x = rng.normal(50.0, 16.0);
                    (x, 0.8 * x + rng.normal(10.0, 9.0))
                })
                .collect();
            HexbinChart::new(pts)
                .size(w, h)
                .show_labels(labels)
                .build(arena, theme)
        }
        G::Density => {
            let mut pts: Vec<(f32, f32)> = (0..120)
                .map(|_| (rng.normal(30.0, 8.0), rng.normal(60.0, 10.0)))
                .collect();
            pts.extend((0..120).map(|_| (rng.normal(65.0, 10.0), rng.normal(35.0, 8.0))));
            DensityChart::new(pts)
                .size(w, h)
                .show_labels(labels)
                .build(arena, theme)
        }
        G::VectorField => {
            let (cols, rows) = (16, 9);
            let vectors = (0..cols * rows).map(|i| {
                let x = (i % cols) as f32 / (cols - 1) as f32 - 0.5;
                let y = (i / cols) as f32 / (rows - 1) as f32 - 0.5;
                (-y + 0.3, x)
            });
            VectorFieldChart::new(cols, rows, vectors)
                .size(w, h)
                .show_labels(labels)
                .build(arena, theme)
        }
    }
}
