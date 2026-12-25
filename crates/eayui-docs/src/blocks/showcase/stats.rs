//! Stats showcase blocks: `stats-kpi-grid` (#47) and `stats-funnel` (#48).

use super::{act_tab, sc_bar_spring, sc_metric, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{AnimatePreset, AnimatedSwitcher, ui};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// #47 `stats-kpi-grid` — Executive KPI strip with timeframe switcher (`7D / 30D / 90D`).
    pub(super) fn render_sc_stats_kpi_grid(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 47, max_w);
        let range = tab(arena, 47) % 3;

        let sets = [
            [
                ("Net MRR", "$148,920", "+14.2% vs prior 7d"),
                ("Active Workspaces", "8,412", "+6.8% weekly"),
                ("Avg Frame Time", "0.41 ms", "-0.09 ms faster"),
                ("WASM Cache Hit", "99.4%", "+0.6% CDN"),
            ],
            [
                ("Net MRR", "$612,480", "+22.6% vs prior 30d"),
                ("Active Workspaces", "12,940", "+18.1% monthly"),
                ("Avg Frame Time", "0.43 ms", "-0.14 ms faster"),
                ("WASM Cache Hit", "99.1%", "+1.2% CDN"),
            ],
            [
                ("Net MRR", "$1.78M", "+41.0% vs prior 90d"),
                ("Active Workspaces", "19,210", "+34.5% quarterly"),
                ("Avg Frame Time", "0.45 ms", "-0.22 ms faster"),
                ("WASM Cache Hit", "98.9%", "+2.4% CDN"),
            ],
        ];

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        children: [
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(
                                        "Platform Growth Telemetry",
                                        color: c.text,
                                        size: 16.0,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        "Live rollup across native desktop & WebGPU deployments.",
                                        color: c.text_muted,
                                        size: 11.5,
                                    ),
                                ],
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["7D", "30D", "90D"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, range == i, act_tab(47, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    AnimatedSwitcher(
                        0x5C47_5001,
                        range as u64,
                        Row(
                            wrap,
                            w_full,
                            gap: 10.0,
                            children: [
                                for &(lbl, val, delta) in sets[range].iter() {
                                    sc_metric(arena, t, lbl, val, delta)
                                }
                            ],
                        ),
                        preset: AnimatePreset::SlideUp,
                        distance: 6.0,
                        motion: t.motion,
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            47,
            "stats-kpi-grid",
            "Executive KPI Strip",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #48 `stats-funnel` — Acquisition & activation conversion funnel with channel switcher.
    pub(super) fn render_sc_stats_funnel(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 48, max_w);
        let channel = tab(arena, 48) % 2;

        let stages: [(&str, &str, f32); 4] = if channel == 0 {
            [
                ("1. Docs Landing Visit", "48,200 (100%)", 1.00),
                ("2. Opened Live Playground", "29,884 (62%)", 0.62),
                ("3. Ran cargo add eayui", "14,942 (31%)", 0.31),
                ("4. Production Deploy", "6,266 (13%)", 0.13),
            ]
        } else {
            [
                ("1. GitHub Template Clone", "18,400 (100%)", 1.00),
                ("2. Built First AppShell", "13,984 (76%)", 0.76),
                ("3. Added Liquid Glass", "9,016 (49%)", 0.49),
                ("4. Shipped Release", "4,784 (26%)", 0.26),
            ]
        };

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 16.0,
                p: 22.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        justify_between,
                        items_center,
                        gap: 8.0,
                        children: [
                            Text(
                                "Developer Activation Funnel",
                                color: c.text,
                                size: 16.0,
                                weight: SemiBold,
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    sc_pill(arena, t, "Organic Web", channel == 0, act_tab(48, 0)),
                                    sc_pill(arena, t, "GitHub CLI", channel == 1, act_tab(48, 1)),
                                ],
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        gap: 12.0,
                        children: [
                            for (i, &(name, stat, pct)) in stages.iter().enumerate() {
                                Column(
                                    w_full,
                                    gap: 5.0,
                                    children: [
                                        Row(
                                            w_full,
                                            justify_between,
                                            items_center,
                                            children: [
                                                Text(
                                                    name,
                                                    color: c.text,
                                                    size: 12.5,
                                                    weight: Medium,
                                                ),
                                                Text(
                                                    stat,
                                                    color: c.text_muted,
                                                    size: 11.0,
                                                    family: Mono,
                                                ),
                                            ],
                                        ),
                                        sc_bar_spring(
                                            arena,
                                            t,
                                            0x5C48_0000 ^ (i as u64),
                                            10.0,
                                            pct,
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            48,
            "stats-funnel",
            "Conversion Funnel Stats",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
