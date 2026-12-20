//! Live variant renderers for Density and Treemap charts
//! (5 chart types: Treemap, Scatter, Hexbin, Density, VectorField).

use super::entries::G;
use super::samples::Rng;
use super::variants::Opts;
use eayui_components::{
    DensityChart, HexbinChart, ScatterChart, TreemapCanvas, TreemapItem, TreemapPattern,
    TreemapTone, VectorFieldChart,
};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena};

macro_rules! finish_viz {
    ($arena:expr, $theme:expr, $o:expr, $chart:expr) => {{
        let chart = $chart
            .size($o.w, $o.h)
            .show_labels($o.labels)
            .show_tooltip($o.tooltip)
            .animate($o.animate);
        match $o.id {
            Some(id) => chart.id(id),
            None => chart,
        }
        .build($arena, $theme)
    }};
}

/// Renders variants for Treemap and Density `viz` charts.
pub(super) fn render_density_viz(
    arena: &mut UiArena,
    theme: &EayTheme,
    g: G,
    o: &Opts,
    rng: &mut Rng,
) -> NodeId {
    let v = o.variant;
    match g {
        G::Treemap => {
            let mut items: Vec<TreemapItem<'static>> = match v {
                1 => vec![
                    TreemapItem::new("target/", 540.0)
                        .subtitle("Cargo artifacts")
                        .value_label("540 MB")
                        .delta("+18%")
                        .tone(TreemapTone::Warning),
                    TreemapItem::new("node_modules/", 290.0)
                        .subtitle("JS toolchains")
                        .value_label("290 MB")
                        .delta("+4%")
                        .tone(TreemapTone::Danger),
                    TreemapItem::new("assets/", 160.0)
                        .subtitle("Textures & fonts")
                        .value_label("160 MB")
                        .tone(TreemapTone::Violet),
                    TreemapItem::new("crates/", 120.0)
                        .subtitle("Rust workspace")
                        .value_label("120 MB")
                        .delta("-3%")
                        .tone(TreemapTone::Success),
                    TreemapItem::new("docs/", 65.0)
                        .value_label("65 MB")
                        .tone(TreemapTone::Info),
                    TreemapItem::new(".git/", 45.0)
                        .value_label("45 MB")
                        .tone(TreemapTone::Neutral),
                ],
                2 => vec![
                    TreemapItem::new("Accent", 320.0)
                        .subtitle("Primary focus")
                        .tone(TreemapTone::Accent),
                    TreemapItem::new("Violet", 260.0)
                        .subtitle("AI & compute")
                        .tone(TreemapTone::Violet),
                    TreemapItem::new("Info", 220.0)
                        .subtitle("Telemetry")
                        .tone(TreemapTone::Info),
                    TreemapItem::new("Success", 190.0)
                        .subtitle("Healthy")
                        .tone(TreemapTone::Success),
                    TreemapItem::new("Warning", 140.0)
                        .subtitle("Caution")
                        .tone(TreemapTone::Warning),
                    TreemapItem::new("Danger", 110.0)
                        .subtitle("Hotspot")
                        .tone(TreemapTone::Danger),
                    TreemapItem::new("Neutral", 85.0)
                        .subtitle("Baseline")
                        .tone(TreemapTone::Neutral),
                ],
                _ => vec![
                    TreemapItem::new("Platform", 420.0)
                        .subtitle("Core infra & GPU")
                        .value_label("$420K")
                        .delta("+12.4%")
                        .tone(TreemapTone::Accent),
                    TreemapItem::new("Machine Learning", 310.0)
                        .subtitle("Inference & evals")
                        .value_label("$310K")
                        .delta("+24.1%")
                        .tone(TreemapTone::Violet),
                    TreemapItem::new("Data", 220.0)
                        .subtitle("Streaming pipelines")
                        .value_label("$220K")
                        .delta("+6.8%")
                        .tone(TreemapTone::Info),
                    TreemapItem::new("Infra", 180.0)
                        .subtitle("Edge & CDN")
                        .value_label("$180K")
                        .delta("-2.1%")
                        .tone(TreemapTone::Success),
                    TreemapItem::new("Design", 120.0)
                        .subtitle("Design system")
                        .value_label("$120K")
                        .tone(TreemapTone::Warning),
                    TreemapItem::new("Security", 90.0)
                        .value_label("$90K")
                        .tone(TreemapTone::Danger),
                    TreemapItem::new("Ops", 60.0)
                        .value_label("$60K")
                        .tone(TreemapTone::Neutral),
                ],
            };
            if o.interactive {
                for (idx, item) in items.iter_mut().enumerate() {
                    *item = item.clone().on_click(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsGallerySelectBase(
                            (idx as ActionId) as usize,
                        ),
                    ));
                }
            }
            let sel = if v == 3 {
                Some(o.selected.unwrap_or(0).min(items.len() - 1))
            } else {
                o.selected.map(|s| s.min(items.len() - 1))
            };
            let pat = match v {
                1 => TreemapPattern::CrossHatch,
                2 => TreemapPattern::Auto,
                3 => TreemapPattern::Dots,
                _ => TreemapPattern::Hatched,
            };
            TreemapCanvas::new(&items, o.w, o.h)
                .pattern(pat)
                .animate(o.animate)
                .selected(sel)
                .show_inspector(o.interactive)
                .build(arena, theme)
        }
        G::Scatter => {
            let cluster = |r: &mut Rng, n: usize, mx: f32, my: f32, sd: f32| -> Vec<(f32, f32)> {
                (0..n)
                    .map(|_| (r.normal(mx, sd), r.normal(my, sd)))
                    .collect()
            };
            match v {
                1 => {
                    let path: Vec<(f32, f32)> = (0..18)
                        .map(|i| {
                            let t = i as f32 * 0.35;
                            (
                                12.0 + i as f32 * 4.6,
                                48.0 + t.sin() * 24.0 + i as f32 * 1.1,
                            )
                        })
                        .collect();
                    finish_viz!(
                        arena,
                        theme,
                        o,
                        ScatterChart::new(path).connect(true).radius(4.5)
                    )
                }
                2 => {
                    let a = cluster(rng, 22, 32.0, 42.0, 9.0);
                    let b = cluster(rng, 22, 64.0, 68.0, 9.0);
                    finish_viz!(arena, theme, o, ScatterChart::new(a).series(b).radius(6.5))
                }
                3 => {
                    let a = cluster(rng, 32, 26.0, 34.0, 7.5);
                    let b = cluster(rng, 32, 54.0, 64.0, 8.0);
                    let c = cluster(rng, 32, 76.0, 38.0, 7.5);
                    finish_viz!(arena, theme, o, ScatterChart::new(a).series(b).series(c))
                }
                4 => {
                    let pts: Vec<(f32, f32)> = (0..180)
                        .map(|_| {
                            let x = rng.normal(50.0, 17.0);
                            (x, 0.7 * x + rng.normal(14.0, 10.0))
                        })
                        .collect();
                    finish_viz!(arena, theme, o, ScatterChart::new(pts).radius(2.8))
                }
                _ => {
                    let a = cluster(rng, 40, 30.0, 40.0, 8.5);
                    let b = cluster(rng, 40, 62.0, 68.0, 8.5);
                    finish_viz!(arena, theme, o, ScatterChart::new(a).series(b))
                }
            }
        }
        G::Hexbin => {
            let corr = |r: &mut Rng, n: usize| -> Vec<(f32, f32)> {
                (0..n)
                    .map(|_| {
                        let x = r.normal(50.0, 16.0);
                        (x, 0.8 * x + r.normal(10.0, 9.0))
                    })
                    .collect()
            };
            match v {
                1 => finish_viz!(
                    arena,
                    theme,
                    o,
                    HexbinChart::new(corr(rng, 520)).radius(6.0)
                ),
                2 => finish_viz!(
                    arena,
                    theme,
                    o,
                    HexbinChart::new(corr(rng, 520)).radius(14.0)
                ),
                3 => {
                    let mut pts: Vec<(f32, f32)> = (0..260)
                        .map(|_| (rng.normal(28.0, 8.0), rng.normal(64.0, 9.0)))
                        .collect();
                    pts.extend((0..260).map(|_| (rng.normal(70.0, 9.0), rng.normal(32.0, 8.0))));
                    finish_viz!(arena, theme, o, HexbinChart::new(pts).radius(9.0))
                }
                _ => finish_viz!(arena, theme, o, HexbinChart::new(corr(rng, 500))),
            }
        }
        G::Density => {
            let dual = |r: &mut Rng| -> Vec<(f32, f32)> {
                let mut pts: Vec<(f32, f32)> = (0..120)
                    .map(|_| (r.normal(30.0, 8.0), r.normal(60.0, 10.0)))
                    .collect();
                pts.extend((0..120).map(|_| (r.normal(65.0, 10.0), r.normal(35.0, 8.0))));
                pts
            };
            match v {
                1 => finish_viz!(
                    arena,
                    theme,
                    o,
                    DensityChart::new(dual(rng)).show_points(false)
                ),
                2 => {
                    let pts: Vec<(f32, f32)> = (0..200)
                        .map(|_| (rng.normal(50.0, 11.0), rng.normal(50.0, 11.0)))
                        .collect();
                    finish_viz!(arena, theme, o, DensityChart::new(pts))
                }
                3 => {
                    let mut pts: Vec<(f32, f32)> = (0..80)
                        .map(|_| (rng.normal(24.0, 7.0), rng.normal(28.0, 7.0)))
                        .collect();
                    pts.extend((0..80).map(|_| (rng.normal(52.0, 7.0), rng.normal(72.0, 7.0))));
                    pts.extend((0..80).map(|_| (rng.normal(78.0, 7.0), rng.normal(34.0, 7.0))));
                    finish_viz!(arena, theme, o, DensityChart::new(pts))
                }
                _ => finish_viz!(arena, theme, o, DensityChart::new(dual(rng))),
            }
        }
        _ => match v {
            1 => {
                let (cols, rows) = (16, 9);
                let vectors = (0..cols * rows).map(|i| {
                    let x = (i % cols) as f32 / (cols - 1) as f32 - 0.5;
                    let y = (i / cols) as f32 / (rows - 1) as f32 - 0.5;
                    let (ax, ay) = (x + 0.28, y);
                    let (bx, by) = (x - 0.28, y);
                    let da = (ax * ax + ay * ay).max(0.03);
                    let db = (bx * bx + by * by).max(0.03);
                    (ax / da - bx / db, ay / da - by / db)
                });
                finish_viz!(arena, theme, o, VectorFieldChart::new(cols, rows, vectors))
            }
            2 => {
                let (cols, rows) = (18, 10);
                let vectors = (0..cols * rows).map(|i| {
                    let x = (i % cols) as f32 / (cols - 1) as f32 * std::f32::consts::TAU;
                    let y = (i / cols) as f32 / (rows - 1) as f32 - 0.5;
                    (0.85, (x + y * 2.0).sin() * 0.65)
                });
                finish_viz!(arena, theme, o, VectorFieldChart::new(cols, rows, vectors))
            }
            3 => {
                let (cols, rows) = (10, 6);
                let vectors = (0..cols * rows).map(|i| {
                    let x = (i % cols) as f32 / (cols - 1) as f32 - 0.5;
                    let y = (i / cols) as f32 / (rows - 1) as f32 - 0.5;
                    (-y + 0.25, x + 0.1)
                });
                finish_viz!(arena, theme, o, VectorFieldChart::new(cols, rows, vectors))
            }
            _ => {
                let (cols, rows) = (16, 9);
                let vectors = (0..cols * rows).map(|i| {
                    let x = (i % cols) as f32 / (cols - 1) as f32 - 0.5;
                    let y = (i / cols) as f32 / (rows - 1) as f32 - 0.5;
                    (-y + 0.3, x)
                });
                finish_viz!(arena, theme, o, VectorFieldChart::new(cols, rows, vectors))
            }
        },
    }
}
