//! Command Menu & Stats showcase blocks #45–#48:
//! - `CommandMenu`: `command-launcher` (#45), `command-search` (#46)
//! - `Stats`:       `stats-kpi-grid` (#47), `stats-funnel` (#48)

use super::{act_tab, act_toggle, sc_bar_spring, sc_metric, sc_pill};
use crate::DocsApp;
use eayui_components::{AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Icon, IconKind};
use eayui_core::{
    CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap, text_semibold,
};

impl DocsApp {
    /// #45 `command-launcher` — Keyboard-first command palette with category tabs & pin actions.
    pub(super) fn render_sc_command_launcher(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 45, max_w);
        let group = self.blocks.sc.tab(45) % 3;

        const ITEMS: [(&str, &str, &str, usize, IconKind); 6] = [
            ("Create New Project", "Workspace", "⌘N", 1, IconKind::Rocket),
            (
                "Switch Color Theme",
                "Appearance",
                "⌘T",
                1,
                IconKind::Sparkles,
            ),
            (
                "Toggle Liquid Glass",
                "Appearance",
                "⌘G",
                1,
                IconKind::Layers,
            ),
            ("Inspect Layout Tree", "DevTools", "⌘⇧I", 2, IconKind::Code),
            ("Run Cargo Check", "DevTools", "⌘⇧B", 2, IconKind::Terminal),
            (
                "Open Billing Portal",
                "Account",
                "⌘,",
                1,
                IconKind::CreditCard,
            ),
        ];

        let pills: Vec<NodeId> = ["All", "Actions", "DevTools"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, group == i, act_tab(45, i)))
            .collect();

        let rows: Vec<NodeId> = ITEMS
            .iter()
            .enumerate()
            .filter(|(_, item)| group == 0 || item.3 == group)
            .map(|(idx, &(title, cat, kbd, _, icon))| {
                let pinned = self.blocks.sc.is_on(45, idx as u8);
                let kbd_lbl = text_mono(arena, kbd, c.text_muted, 10.5);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(10.0)
                    .px(12.0)
                    .py(8.5)
                    .rounded(t.radius.md)
                    .bg(if pinned { c.elevated } else { c.surface })
                    .border(1.0, if pinned { c.border_strong } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_toggle(45, idx as u8))
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(10.0)
                            .children([
                                Icon::new(icon)
                                    .size(14.0)
                                    .color(if pinned { c.accent } else { c.text_secondary })
                                    .build(arena, t),
                                text_medium(arena, title, c.text, 12.5),
                                text(arena, cat, c.text_muted, 11.0),
                            ])
                            .build(arena),
                        div()
                            .row()
                            .items_center()
                            .gap(6.0)
                            .children([
                                if pinned {
                                    Badge::new("Pinned").tone(BadgeTone::Accent).build(arena, t)
                                } else {
                                    div().w(0.0).h(0.0).build(arena)
                                },
                                div()
                                    .row()
                                    .px(6.0)
                                    .py(2.0)
                                    .rounded(t.radius.sm)
                                    .bg(c.canvas)
                                    .border(1.0, c.border)
                                    .child(text_no_wrap(arena, kbd_lbl))
                                    .build(arena),
                            ])
                            .build(arena),
                    ])
                    .build(arena)
            })
            .collect();

        let rows_raw = div().col().w_full().gap(6.0).children(rows).build(arena);
        let rows_anim = AnimatedSwitcher::new(0x5C45_5001, group as u64, rows_raw)
            .preset(AnimatePreset::Fade)
            .distance(6.0)
            .motion(t.motion)
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .gap(12.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(10.0)
                    .px(12.0)
                    .py(10.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border_strong)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(IconKind::Command)
                                    .size(15.0)
                                    .color(c.accent)
                                    .build(arena, t),
                                text(
                                    arena,
                                    "Type a command or click to pin...",
                                    c.text_muted,
                                    12.5,
                                ),
                            ])
                            .build(arena),
                        div().row().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                rows_anim,
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            45,
            "command-launcher",
            "Command Menu Launcher",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #46 `command-search` — Scoped global workspace search with instant result preview.
    pub(super) fn render_sc_command_search(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 46, max_w);
        let scope = self.blocks.sc.tab(46) % 3;
        let selected = if self.blocks.sc.is_on(46, 1) { 1 } else { 0 };

        const RESULTS: [(&str, &str, &str, usize); 4] = [
            (
                "crates/eayui-core/src/renderer.rs",
                "GPU Instanced Quad Pipeline",
                "428 LOC · Modified 2m ago",
                0,
            ),
            (
                "crates/eayui-docs/src/blocks/catalog.rs",
                "28-Category Blocks Registry",
                "266 LOC · Modified 6m ago",
                0,
            ),
            (
                "docs/liquid-glass-guide.md",
                "Optical Refraction & Rim Tuning",
                "Docs · Updated today",
                1,
            ),
            (
                "PR #418 — Fix Offcanvas Z-Index",
                "Merged by eka · +24 -4",
                "Pull Request · #418",
                2,
            ),
        ];

        let scope_pills: Vec<NodeId> = ["Code", "Docs", "Issues"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, scope == i, act_tab(46, i)))
            .collect();

        let filtered: Vec<&(&str, &str, &str, usize)> = RESULTS
            .iter()
            .filter(|r| scope == 0 && r.3 == 0 || scope > 0 && r.3 == scope)
            .collect();
        let active_item = filtered
            .get(selected.min(filtered.len().saturating_sub(1)))
            .copied()
            .unwrap_or(&RESULTS[0]);

        let list_nodes: Vec<NodeId> = filtered
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let is_sel = i == selected.min(filtered.len().saturating_sub(1));
                div()
                    .col()
                    .w_full()
                    .gap(3.0)
                    .px(12.0)
                    .py(10.0)
                    .rounded(t.radius.md)
                    .bg(if is_sel { c.elevated } else { c.surface })
                    .border(1.0, if is_sel { c.accent } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_toggle(46, 1))
                    .children([
                        text_medium(arena, item.1, c.text, 12.5),
                        text_mono(arena, item.0, c.text_muted, 10.5),
                    ])
                    .build(arena)
            })
            .collect();

        let preview_raw = div()
            .col()
            .w_full()
            .gap(10.0)
            .p(16.0)
            .rounded(t.radius.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([
                Badge::new("Instant Preview")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                text_semibold(arena, active_item.1, c.text, 15.0),
                text_mono(arena, active_item.0, c.accent, 11.0),
                text(arena, active_item.2, c.text_muted, 11.5),
                div()
                    .p(10.0)
                    .rounded(t.radius.sm)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .child(text_mono(
                        arena,
                        "pub fn render_frame(&mut self, arena: &UiArena) -> Result<()>",
                        c.text_secondary,
                        10.5,
                    ))
                    .build(arena),
            ])
            .build(arena);
        let preview_anim = AnimatedSwitcher::new(
            0x5C46_5001,
            ((scope as u64) << 4) | (selected as u64),
            preview_raw,
        )
        .preset(AnimatePreset::SlideUp)
        .distance(6.0)
        .motion(t.motion)
        .build(arena);
        let preview = div()
            .col()
            .grow(1.1)
            .basis(0.0)
            .min_w(220.0)
            .child(preview_anim)
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(IconKind::Search)
                                    .size(15.0)
                                    .color(c.text_muted)
                                    .build(arena, t),
                                text_semibold(arena, "Search workspace", c.text, 14.0),
                            ])
                            .build(arena),
                        div().row().gap(4.0).children(scope_pills).build(arena),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(12.0)
                    .children([
                        div()
                            .col()
                            .grow(1.0)
                            .basis(0.0)
                            .min_w(220.0)
                            .gap(8.0)
                            .children(list_nodes)
                            .build(arena),
                        preview,
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            46,
            "command-search",
            "Global Workspace Search",
            order,
            preview_w,
            max_w,
            body,
        )
    }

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
        let range = self.blocks.sc.tab(47) % 3;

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

        let pills: Vec<NodeId> = ["7D", "30D", "90D"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, range == i, act_tab(47, i)))
            .collect();

        let cards: Vec<NodeId> = sets[range]
            .iter()
            .map(|&(lbl, val, delta)| sc_metric(arena, t, lbl, val, delta))
            .collect();

        let cards_raw = div()
            .row()
            .wrap()
            .w_full()
            .gap(10.0)
            .children(cards)
            .build(arena);
        let cards_anim = AnimatedSwitcher::new(0x5C47_5001, range as u64, cards_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(6.0)
            .motion(t.motion)
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(arena, "Platform Growth Telemetry", c.text, 16.0),
                                text(
                                    arena,
                                    "Live rollup across native desktop & WebGPU deployments.",
                                    c.text_muted,
                                    11.5,
                                ),
                            ])
                            .build(arena),
                        div().row().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                cards_anim,
            ])
            .build(arena);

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
        let channel = self.blocks.sc.tab(48) % 2;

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

        let bars: Vec<NodeId> = stages
            .iter()
            .enumerate()
            .map(|(i, &(name, stat, pct))| {
                div()
                    .col()
                    .w_full()
                    .gap(5.0)
                    .children([
                        div()
                            .row()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .children([
                                text_medium(arena, name, c.text, 12.5),
                                text_mono(arena, stat, c.text_muted, 11.0),
                            ])
                            .build(arena),
                        sc_bar_spring(arena, t, 0x5C48_0000 ^ (i as u64), 10.0, pct),
                    ])
                    .build(arena)
            })
            .collect();

        let body = div()
            .col()
            .w_full()
            .gap(16.0)
            .p(22.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_semibold(arena, "Developer Activation Funnel", c.text, 16.0),
                        div()
                            .row()
                            .gap(4.0)
                            .children([
                                sc_pill(arena, t, "Organic Web", channel == 0, act_tab(48, 0)),
                                sc_pill(arena, t, "GitHub CLI", channel == 1, act_tab(48, 1)),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                div().col().w_full().gap(12.0).children(bars).build(arena),
            ])
            .build(arena);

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
