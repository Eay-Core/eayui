//! Live variant renderers for Hierarchy and Flow `viz` charts
//! (6 chart types: Sunburst, Waffle, Marimekko, Tree, Network, Stream).

use super::entries::G;
use super::samples::{MONTHS12, Rng};
use super::variants::Opts;
use eayui_components::{
    MarimekkoChart, NetworkChart, StreamChart, SunburstChart, TreeChart, WaffleChart,
};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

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

/// Renders variants for Hierarchy and Flow `viz` charts.
pub(super) fn render_flow_viz(
    arena: &mut UiArena,
    theme: &EayTheme,
    g: G,
    o: &Opts,
    rng: &mut Rng,
) -> NodeId {
    let v = o.variant;
    let custom_pal = [
        Rgba::hex(0x3B82F6),
        Rgba::hex(0x10B981),
        Rgba::hex(0xF59E0B),
        Rgba::hex(0xEC4899),
        Rgba::hex(0x06B6D4),
        Rgba::hex(0x8B5CF6),
    ];
    match g {
        G::Sunburst => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                SunburstChart::new([
                    ("Eng", None, 0.0),
                    ("Core", Some(0), 42.0),
                    ("Infra", Some(0), 28.0),
                    ("Product", None, 0.0),
                    ("Design", Some(3), 18.0),
                    ("Research", Some(3), 14.0),
                    ("GTM", None, 0.0),
                    ("Sales", Some(6), 26.0),
                    ("Marketing", Some(6), 20.0),
                    ("Ops", None, 16.0),
                ])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                SunburstChart::new([
                    ("Cloud", None, 0.0),
                    ("Compute", Some(0), 44.0),
                    ("Storage", Some(0), 22.0),
                    ("Edge", None, 0.0),
                    ("CDN", Some(3), 19.0),
                    ("Workers", Some(3), 15.0),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                SunburstChart::new([
                    ("eayui", None, 0.0),
                    ("core", Some(0), 0.0),
                    ("gpu", Some(1), 32.0),
                    ("layout", Some(1), 20.0),
                    ("components", Some(0), 0.0),
                    ("charts", Some(4), 38.0),
                    ("forms", Some(4), 26.0),
                    ("docs", Some(0), 24.0),
                ])
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                SunburstChart::new([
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
            ),
        },
        G::Waffle => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                WaffleChart::new([("Passed", 78.0), ("Failed", 22.0)])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                WaffleChart::new([("Desktop", 54.0), ("Mobile", 33.0), ("Tablet", 13.0)])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                WaffleChart::new([
                    ("Chrome", 62.0),
                    ("Safari", 21.0),
                    ("Edge", 9.0),
                    ("Firefox", 5.0),
                    ("Other", 3.0),
                ])
                .colors(custom_pal)
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                WaffleChart::new([
                    ("Chrome", 62.0),
                    ("Safari", 21.0),
                    ("Edge", 9.0),
                    ("Firefox", 5.0),
                    ("Other", 3.0),
                ])
            ),
        },
        G::Marimekko => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                MarimekkoChart::new(
                    ["New", "Expansion"],
                    [
                        ("Q1", vec![55.0, 25.0]),
                        ("Q2", vec![48.0, 40.0]),
                        ("Q3", vec![42.0, 56.0]),
                        ("Q4", vec![50.0, 74.0]),
                    ],
                )
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                MarimekkoChart::new(
                    ["Free", "Pro", "Team", "Ent"],
                    [
                        ("Core", vec![18.0, 32.0, 28.0, 42.0]),
                        ("Charts", vec![12.0, 28.0, 24.0, 26.0]),
                        ("Motion", vec![15.0, 22.0, 18.0, 15.0]),
                        ("CLI", vec![24.0, 14.0, 10.0, 8.0]),
                    ],
                )
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                MarimekkoChart::new(
                    ["Enterprise", "SMB", "Consumer"],
                    [
                        ("NA", vec![40.0, 25.0, 35.0]),
                        ("EU", vec![30.0, 35.0, 35.0]),
                        ("APAC", vec![20.0, 30.0, 50.0]),
                        ("LATAM", vec![15.0, 25.0, 60.0]),
                    ],
                )
                .colors(custom_pal)
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                MarimekkoChart::new(
                    ["Enterprise", "SMB", "Consumer"],
                    [
                        ("NA", vec![40.0, 25.0, 35.0]),
                        ("EU", vec![30.0, 35.0, 35.0]),
                        ("APAC", vec![20.0, 30.0, 50.0]),
                        ("LATAM", vec![15.0, 25.0, 60.0]),
                    ],
                )
            ),
        },
        G::Tree => match v {
            1 => finish_viz!(
                arena,
                theme,
                o,
                TreeChart::new([
                    ("App", None),
                    ("Router", Some(0)),
                    ("Charts", Some(1)),
                    ("Gallery", Some(2)),
                    ("Variants", Some(3)),
                    ("Theme", Some(1)),
                    ("Tokens", Some(5)),
                    ("GPU", Some(0)),
                    ("SDF", Some(7)),
                ])
            ),
            2 => finish_viz!(
                arena,
                theme,
                o,
                TreeChart::new([
                    ("Gateway", None),
                    ("Auth", Some(0)),
                    ("Billing", Some(0)),
                    ("Search", Some(0)),
                    ("Feed", Some(0)),
                    ("Media", Some(0)),
                    ("Notify", Some(0)),
                    ("Audit", Some(0)),
                    ("Export", Some(0)),
                ])
            ),
            3 => finish_viz!(
                arena,
                theme,
                o,
                TreeChart::new([
                    ("Root", None),
                    ("L", Some(0)),
                    ("R", Some(0)),
                    ("LL", Some(1)),
                    ("LR", Some(1)),
                    ("RL", Some(2)),
                    ("RR", Some(2)),
                    ("A", Some(3)),
                    ("B", Some(3)),
                    ("C", Some(4)),
                    ("D", Some(4)),
                    ("E", Some(5)),
                    ("F", Some(5)),
                    ("G", Some(6)),
                    ("H", Some(6)),
                ])
            ),
            _ => finish_viz!(
                arena,
                theme,
                o,
                TreeChart::new([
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
            ),
        },
        G::Network => {
            let default_nodes = [
                "Core", "Auth", "Billing", "Search", "Feed", "Notify", "Users", "Cache", "DB",
                "Queue", "Mail", "Push",
            ];
            let default_edges = [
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
            ];
            match v {
                1 => finish_viz!(
                    arena,
                    theme,
                    o,
                    NetworkChart::new(
                        [
                            "Broker", "W1", "W2", "W3", "W4", "W5", "W6", "W7", "W8", "W9", "W10",
                        ],
                        (1..=10).map(|i| (0, i)),
                    )
                    .groups([0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3])
                ),
                2 => finish_viz!(
                    arena,
                    theme,
                    o,
                    NetworkChart::new(
                        [
                            "Web", "iOS", "CLI", "API", "Bridge", "Auth", "DB", "Cache", "Log"
                        ],
                        [
                            (0, 3),
                            (1, 3),
                            (2, 3),
                            (0, 1),
                            (3, 4),
                            (4, 5),
                            (4, 6),
                            (5, 6),
                            (6, 7),
                            (6, 8),
                            (7, 8),
                        ],
                    )
                    .groups([0, 0, 0, 0, 1, 2, 2, 2, 2])
                ),
                3 => finish_viz!(
                    arena,
                    theme,
                    o,
                    NetworkChart::new(default_nodes, default_edges)
                ),
                _ => finish_viz!(
                    arena,
                    theme,
                    o,
                    NetworkChart::new(default_nodes, default_edges)
                        .groups([0, 1, 1, 2, 2, 3, 1, 4, 4, 3, 3, 3])
                ),
            }
        }
        _ => {
            let names: &[&str] = match v {
                1 => &["Organic", "Direct", "Referral"],
                2 => &["Compute", "GPU", "Storage", "Network", "Cache", "Queue"],
                _ => &["Rock", "Pop", "Jazz", "Hip-hop", "Indie"],
            };
            let amp = if v == 2 { 15.0 } else { 8.0 };
            let series: Vec<(&str, Vec<f32>)> = names
                .iter()
                .enumerate()
                .map(|(k, name)| {
                    let vals = (0..12)
                        .map(|i| {
                            10.0 + amp * (i as f32 * 0.55 + k as f32 * 1.3).sin().abs()
                                + rng.f() * 4.0
                        })
                        .collect();
                    (*name, vals)
                })
                .collect();
            let chart = StreamChart::new(MONTHS12, series);
            if v == 3 {
                finish_viz!(arena, theme, o, chart.colors(custom_pal))
            } else {
                finish_viz!(arena, theme, o, chart)
            }
        }
    }
}
