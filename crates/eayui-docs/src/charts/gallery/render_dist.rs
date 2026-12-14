//! Live variant renderers for Distribution `viz` charts
//! (6 chart types: Histogram, Ridgeline, Ecdf, Beeswarm, Violin, BoxPlot).

use super::entries::G;
use super::samples::{MONTHS, Rng};
use super::variants::Opts;
use eayui_components::{
    BeeswarmChart, BoxPlot, EcdfChart, HistogramChart, RidgelinePlot, ViolinPlot,
};
use eayui_core::{EayTheme, NodeId, UiArena};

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

/// Renders variants for Distribution `viz` charts.
pub(super) fn render_dist_viz(
    arena: &mut UiArena,
    theme: &EayTheme,
    g: G,
    o: &Opts,
    rng: &mut Rng,
) -> NodeId {
    let v = o.variant;
    match g {
        G::Histogram => {
            let (samples, bins) = match v {
                1 => (rng.normals(320, 240.0, 60.0), 8),
                2 => (rng.normals(320, 240.0, 60.0), 32),
                3 => {
                    let mut s = rng.normals(160, 140.0, 26.0);
                    s.extend(rng.normals(160, 290.0, 32.0));
                    (s, 22)
                }
                4 => (
                    rng.normals(320, 0.0, 0.55)
                        .into_iter()
                        .map(|z| 80.0 * z.exp())
                        .collect(),
                    20,
                ),
                _ => (rng.normals(320, 240.0, 60.0), 18),
            };
            finish_viz!(arena, theme, o, HistogramChart::new(samples).bins(bins))
        }
        G::Ridgeline => {
            let groups: Vec<(&str, Vec<f32>)> = match v {
                1 => vec![
                    ("Edge", rng.normals(80, 18.0, 3.0)),
                    ("API", rng.normals(80, 34.0, 6.0)),
                    ("Search", rng.normals(80, 56.0, 11.0)),
                    ("Batch", rng.normals(80, 84.0, 16.0)),
                ],
                2 => ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
                    .iter()
                    .enumerate()
                    .map(|(i, m)| {
                        let shift = (i as f32 * 0.7).sin() * 6.0 + i as f32 * 2.2;
                        (*m, rng.normals(70, 10.0 + shift, 2.8))
                    })
                    .collect(),
                3 => ["A", "B", "C", "D", "E"]
                    .iter()
                    .enumerate()
                    .map(|(i, lbl)| {
                        let mut s = rng.normals(45, 20.0 + i as f32 * 4.0, 3.5);
                        s.extend(rng.normals(45, 38.0 + i as f32 * 5.0, 4.0));
                        (*lbl, s)
                    })
                    .collect(),
                _ => MONTHS
                    .iter()
                    .enumerate()
                    .map(|(i, m)| {
                        (
                            *m,
                            rng.normals(80, 4.0 + i as f32 * 3.0, 2.5 + i as f32 * 0.3),
                        )
                    })
                    .collect(),
            };
            finish_viz!(arena, theme, o, RidgelinePlot::new(groups))
        }
        G::Ecdf => {
            let log_norm = |r: &mut Rng, scale: f32, sd: f32| -> Vec<f32> {
                r.normals(200, 0.0, sd)
                    .into_iter()
                    .map(|z| scale * z.exp())
                    .collect()
            };
            match v {
                1 => {
                    let a = log_norm(rng, 120.0, 0.5);
                    finish_viz!(arena, theme, o, EcdfChart::new(a))
                }
                2 => {
                    let a = log_norm(rng, 95.0, 0.38);
                    let b = log_norm(rng, 135.0, 0.45);
                    let c = log_norm(rng, 190.0, 0.52);
                    finish_viz!(arena, theme, o, EcdfChart::new(a).series(b).series(c))
                }
                3 => {
                    let a = rng.normals(200, 180.0, 34.0);
                    let b = log_norm(rng, 150.0, 0.65);
                    finish_viz!(arena, theme, o, EcdfChart::new(a).series(b))
                }
                _ => {
                    let a = log_norm(rng, 120.0, 0.5);
                    let b = log_norm(rng, 180.0, 0.4);
                    finish_viz!(arena, theme, o, EcdfChart::new(a).series(b))
                }
            }
        }
        G::Beeswarm => {
            let groups: Vec<(&str, Vec<f32>)> = match v {
                1 => vec![
                    ("Core", rng.normals(48, 16.0, 4.0)),
                    ("Sync", rng.normals(48, 26.0, 5.5)),
                    ("Edge", rng.normals(48, 35.0, 6.0)),
                ],
                2 => {
                    let mut a = rng.normals(24, 15.0, 2.2);
                    a.extend([33.0, 38.0]);
                    let mut b = rng.normals(24, 21.0, 2.5);
                    b.extend([42.0, 45.0]);
                    let mut c = rng.normals(24, 18.0, 2.0);
                    c.extend([36.0]);
                    vec![("Auth", a), ("Billing", b), ("Search", c)]
                }
                3 => vec![
                    ("Control", rng.normals(34, 24.0, 5.0)),
                    ("Variant", rng.normals(34, 17.0, 4.2)),
                ],
                _ => vec![
                    ("Payments", rng.normals(28, 14.0, 4.0)),
                    ("Search", rng.normals(28, 22.0, 6.0)),
                    ("Mobile", rng.normals(28, 30.0, 7.0)),
                    ("Platform", rng.normals(28, 18.0, 3.0)),
                ],
            };
            finish_viz!(arena, theme, o, BeeswarmChart::new(groups))
        }
        G::Violin => {
            let groups: Vec<(&str, Vec<f32>)> = match v {
                1 => vec![
                    ("Cached", rng.normals(120, 420.0, 45.0)),
                    ("Warm", rng.normals(120, 680.0, 110.0)),
                    ("Cold", rng.normals(120, 1080.0, 290.0)),
                    ("Fallback", rng.normals(120, 1340.0, 340.0)),
                ],
                2 => {
                    let skewed = |r: &mut Rng, base: f32, sd: f32| -> Vec<f32> {
                        r.normals(120, 0.0, sd)
                            .into_iter()
                            .map(|z| base * z.exp())
                            .collect()
                    };
                    vec![
                        ("US", skewed(rng, 320.0, 0.35)),
                        ("EU", skewed(rng, 410.0, 0.42)),
                        ("AP", skewed(rng, 520.0, 0.48)),
                        ("SA", skewed(rng, 610.0, 0.52)),
                    ]
                }
                3 => {
                    let mut b = rng.normals(70, 820.0, 110.0);
                    b.extend(rng.normals(50, 1260.0, 130.0));
                    vec![
                        ("Control", rng.normals(120, 1180.0, 210.0)),
                        ("Treatment", b),
                    ]
                }
                _ => {
                    let mut bimodal = rng.normals(60, 900.0, 120.0);
                    bimodal.extend(rng.normals(60, 1500.0, 140.0));
                    vec![
                        ("Chrome", rng.normals(120, 1100.0, 180.0)),
                        ("Safari", rng.normals(120, 1300.0, 220.0)),
                        ("Firefox", bimodal),
                        ("Edge", rng.normals(120, 1600.0, 300.0)),
                    ]
                }
            };
            finish_viz!(arena, theme, o, ViolinPlot::new(groups))
        }
        _ => {
            let mut with_outliers = |mean: f32, sd: f32| {
                let mut s = rng.normals(60, mean, sd);
                s.extend([mean + sd * 3.6, mean - sd * 3.2]);
                s
            };
            let groups: Vec<(&str, Vec<f32>)> = match v {
                1 => vec![
                    ("p50", rng.normals(80, 110.0, 12.0)),
                    ("p75", rng.normals(80, 145.0, 16.0)),
                    ("p90", rng.normals(80, 185.0, 20.0)),
                    ("p99", rng.normals(80, 235.0, 26.0)),
                ],
                2 => vec![
                    ("US-E", with_outliers(130.0, 32.0)),
                    ("US-W", with_outliers(155.0, 44.0)),
                    ("EU", with_outliers(190.0, 52.0)),
                    ("AP", with_outliers(240.0, 64.0)),
                    ("Edge", with_outliers(95.0, 22.0)),
                ],
                3 => vec![
                    ("v1", with_outliers(260.0, 34.0)),
                    ("v2", with_outliers(220.0, 28.0)),
                    ("v3", with_outliers(185.0, 24.0)),
                    ("v4", with_outliers(160.0, 20.0)),
                    ("v5", with_outliers(132.0, 16.0)),
                    ("v6", with_outliers(108.0, 14.0)),
                ],
                _ => vec![
                    ("p50", with_outliers(120.0, 18.0)),
                    ("p75", with_outliers(160.0, 24.0)),
                    ("p90", with_outliers(210.0, 30.0)),
                    ("p99", with_outliers(290.0, 45.0)),
                ],
            };
            finish_viz!(arena, theme, o, BoxPlot::new(groups))
        }
    }
}
