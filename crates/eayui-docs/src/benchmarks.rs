//! Interactive `/benchmarks` GPU Stress Test page proving `eayui`'s instanced SDF
//! rendering throughput with live FPS/frame-time telemetry, 10,000-row `VirtualList`,
//! 500-card `GridView`, and simultaneous GPU spring waves.

use crate::DocsApp;
use crate::browser_interop::now_ms;
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonSize, ButtonVariant, Icon,
    IconKind, ProgressBar, SegmentOption, SegmentedControl, Separator, StatTile, VirtualList,
};
use eayui_core::{
    ActionId, NodeId, ScrollId, UiArena, div, text, text_bold, text_medium, text_mono,
    text_semibold,
};
use std::cell::Cell;

/// Scroll viewport ID for the `/benchmarks` page container.
pub(crate) const SCROLL_BENCH_PAGE: ScrollId = 9400;
/// Scroll viewport ID for the 10,000-row `VirtualList` benchmark viewport.
pub(crate) const SCROLL_BENCH_VLIST: ScrollId = 9401;
/// Scroll viewport ID for the multi-hundred-card `GridView` benchmark viewport.
pub(crate) const SCROLL_BENCH_GRID: ScrollId = 9402;

/// Switch benchmark workload (`0 = VirtualList 10K`, `1 = GridView 500`, `2 = Spring Storm`).
pub(crate) const ACT_BENCH_MODE_BASE: ActionId = 7500;
/// Select intensity tier (`0 = Low`, `1 = Medium`, `2 = High`, `3 = Extreme`).
pub(crate) const ACT_BENCH_TIER_BASE: ActionId = 7504;
/// Trigger a GPU spring pulse across all tiles in Spring Storm mode.
pub(crate) const ACT_BENCH_PULSE: ActionId = 7510;
/// Toggle continuous animated GPU wave in Spring Storm mode.
pub(crate) const ACT_BENCH_CONTINUOUS: ActionId = 7511;
/// Instant scroll-jump presets inside `VirtualList 10K` (`7512..7516`).
pub(crate) const ACT_BENCH_JUMP_BASE: ActionId = 7512;

/// State & live frame-timing metrics for the `/benchmarks` GPU stress test page.
#[derive(Debug, Clone)]
pub(crate) struct BenchmarksState {
    /// Active workload (`0 = VirtualList 10K`, `1 = GridView`, `2 = Spring Storm`).
    pub mode: usize,
    /// Load tier (`0..4`).
    pub tier: usize,
    /// Toggled phase for Spring Storm impulse animation.
    pub spring_phase: bool,
    /// Whether continuous wave animation is enabled.
    pub continuous_wave: bool,
    /// Pending vertical scroll target for `VirtualList` jump presets.
    pub pending_vlist_scroll: Cell<Option<f32>>,
    /// Timestamp (`ms`) of previous rendered frame.
    pub last_frame_ms: Cell<f64>,
    /// Smoothed frame interval (`ms`).
    pub ema_dt_ms: Cell<f32>,
    /// Total frames measured while viewing `/benchmarks`.
    pub frames_rendered: Cell<u64>,
}

impl Default for BenchmarksState {
    fn default() -> Self {
        Self {
            mode: 0,
            tier: 2,
            spring_phase: false,
            continuous_wave: false,
            pending_vlist_scroll: Cell::new(None),
            last_frame_ms: Cell::new(0.0),
            ema_dt_ms: Cell::new(16.6),
            frames_rendered: Cell::new(0),
        }
    }
}

impl DocsApp {
    /// Handles all actions originating from `/benchmarks` (`7500..7520`).
    pub(crate) fn handle_benchmarks_actions(&mut self, action_id: ActionId) -> bool {
        let b = &mut self.benchmarks;
        match action_id {
            id if (ACT_BENCH_MODE_BASE..ACT_BENCH_MODE_BASE + 3).contains(&id) => {
                b.mode = (id - ACT_BENCH_MODE_BASE) as usize;
            }
            id if (ACT_BENCH_TIER_BASE..ACT_BENCH_TIER_BASE + 4).contains(&id) => {
                b.tier = (id - ACT_BENCH_TIER_BASE) as usize;
            }
            ACT_BENCH_PULSE => {
                b.spring_phase = !b.spring_phase;
            }
            ACT_BENCH_CONTINUOUS => {
                b.continuous_wave = !b.continuous_wave;
                b.spring_phase = !b.spring_phase;
            }
            id if (ACT_BENCH_JUMP_BASE..ACT_BENCH_JUMP_BASE + 4).contains(&id) => {
                let row_target: f32 = match id - ACT_BENCH_JUMP_BASE {
                    0 => 0.0,
                    1 => 2500.0,
                    2 => 5000.0,
                    _ => 9980.0,
                };
                b.pending_vlist_scroll.set(Some(row_target * 38.0));
            }
            _ => return false,
        }
        true
    }

    /// Renders the full-width interactive `/benchmarks` GPU Stress Test page.
    pub(crate) fn render_benchmarks_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.benchmarks;

        // Update smoothed frame timing
        let now = now_ms();
        let prev = b.last_frame_ms.get();
        if prev > 0.0 && now > prev {
            let dt = (now - prev) as f32;
            if dt > 0.5 && dt < 250.0 {
                let cur = b.ema_dt_ms.get();
                b.ema_dt_ms.set(cur * 0.85 + dt * 0.15);
            }
        }
        b.last_frame_ms.set(now);
        b.frames_rendered
            .set(b.frames_rendered.get().saturating_add(1));

        let dt_ms = b.ema_dt_ms.get().clamp(2.0, 200.0);
        let fps = (1000.0 / dt_ms).min(240.0);

        if let Some(y) = b.pending_vlist_scroll.take() {
            arena.set_scroll_offset(SCROLL_BENCH_VLIST, y);
        }

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", crate::Msg::Nav(crate::Nav::Home)),
            BreadcrumbItem::current("Benchmarks"),
        ])
        .build(arena, t);

        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .children([
                div()
                    .col()
                    .gap(4.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                text_bold(arena, "GPU Stress Benchmarks", c.text, 28.0),
                                Badge::new("Instanced SDF · WebGPU / WebGL2")
                                    .tone(BadgeTone::Accent)
                                    .build(arena, t),
                            ])
                            .build(arena),
                        text(
                            arena,
                            "Live browser benchmark suite exercising VirtualList windowing, high-density SDF card grids, and simultaneous spring physics.",
                            c.text_muted,
                            t.type_scale.body,
                        ),
                    ])
                    .build(arena),
                SegmentedControl::new(
                    [
                        SegmentOption::new("VirtualList 10K", crate::Msg::Page(crate::PageMsg::Bench(crate::page_msg::BenchPageMsg::BenchModeBase(0))))
                            .icon(IconKind::Menu),
                        SegmentOption::new("SDF Grid 500", crate::Msg::Page(crate::PageMsg::Bench(crate::page_msg::BenchPageMsg::BenchModeBase(1))))
                            .icon(IconKind::Grid),
                        SegmentOption::new("Spring Storm", crate::Msg::Page(crate::PageMsg::Bench(crate::page_msg::BenchPageMsg::BenchModeBase(2))))
                            .icon(IconKind::Sparkles),
                    ],
                    b.mode,
                )
                .build(arena, t),
            ])
            .build(arena);

        let vlist_counts = [1_000usize, 5_000, 10_000, 25_000];
        let grid_counts = [80usize, 180, 320, 500];
        let spring_counts = [48usize, 96, 144, 192];
        let tier = b.tier.min(3);

        let workload_desc = match b.mode {
            1 => format!("{} SDF Cards", grid_counts[tier]),
            2 => format!("{} GPU Springs", spring_counts[tier]),
            _ => format!("{} Virtual Rows", vlist_counts[tier]),
        };

        let tier_btns: Vec<NodeId> = ["Low", "Medium", "High", "Extreme"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if tier == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::BenchPageMsg::BenchTierBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        let mut toolbar_right = Vec::new();
        match b.mode {
            0 => {
                for (i, lbl) in ["Jump #1", "Jump #2.5K", "Jump #5K", "Jump #9.9K"]
                    .into_iter()
                    .enumerate()
                {
                    toolbar_right.push(
                        Button::new(lbl)
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Xs)
                            .on_click(crate::Msg::from(
                                crate::page_msg::BenchPageMsg::BenchJumpBase((i as u64) as usize),
                            ))
                            .build(arena, t),
                    );
                }
            }
            2 => {
                toolbar_right.push(
                    Button::new("Trigger Spring Pulse")
                        .leading_icon(IconKind::Sparkles)
                        .variant(ButtonVariant::Primary)
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::from(crate::page_msg::BenchPageMsg::BenchPulse))
                        .build(arena, t),
                );
                toolbar_right.push(
                    Button::new(if b.continuous_wave {
                        "Continuous Wave: ON"
                    } else {
                        "Continuous Wave: OFF"
                    })
                    .variant(if b.continuous_wave {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::BenchPageMsg::BenchContinuous,
                    ))
                    .build(arena, t),
                );
            }
            _ => {
                toolbar_right.push(
                    Badge::new("2 Instanced Draw Calls (Rects + Glyphs)")
                        .tone(BadgeTone::Success)
                        .build(arena, t),
                );
            }
        }

        let controls_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .p(12.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([text_medium(arena, "Load Tier:", c.text_muted, 12.0)])
                    .children(tier_btns)
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .gap(6.0)
                    .children(toolbar_right)
                    .build(arena),
            ])
            .build(arena);

        // Build active workload stage
        let stage = match b.mode {
            1 => self.render_bench_grid(arena, grid_counts[tier]),
            2 => self.render_bench_springs(arena, spring_counts[tier], now),
            _ => self.render_bench_vlist(arena, vlist_counts[tier]),
        };

        // Compute live node count AFTER building the workload
        let live_nodes = arena.nodes.len();
        let metrics_row = div()
            .row()
            .wrap()
            .w_full()
            .gap(10.0)
            .children([
                div()
                    .grow(1.0)
                    .min_w(160.0)
                    .child(
                        StatTile::new("Live Frame Rate", format!("{fps:.0} FPS"))
                            .tag(format!("{dt_ms:.1} ms"), BadgeTone::Success)
                            .build(arena, t),
                    )
                    .build(arena),
                div()
                    .grow(1.0)
                    .min_w(160.0)
                    .child(
                        StatTile::new("Active Workload", workload_desc)
                            .tag(
                                format!("Frame #{}", b.frames_rendered.get()),
                                BadgeTone::Accent,
                            )
                            .build(arena, t),
                    )
                    .build(arena),
                div()
                    .grow(1.0)
                    .min_w(160.0)
                    .child(
                        StatTile::new("Arena Nodes Built", format!("{live_nodes}"))
                            .tag("O(visible)", BadgeTone::Neutral)
                            .build(arena, t),
                    )
                    .build(arena),
                div()
                    .grow(1.0)
                    .min_w(160.0)
                    .child(
                        StatTile::new("Render Pipeline", "2 Passes")
                            .tag("SDF + Glyphs", BadgeTone::Accent)
                            .build(arena, t),
                    )
                    .build(arena),
            ])
            .build(arena);

        let page_px = if arena.is_compact() {
            t.space.md
        } else {
            t.space.xl
        };
        let container = div()
            .col()
            .w_full()
            .max_w(1360.0)
            .gap(t.space.md)
            .px(page_px)
            .py(t.space.lg)
            .children([
                crumb,
                header,
                metrics_row,
                controls_bar,
                Separator::horizontal().build(arena, t),
                stage,
            ])
            .build(arena);

        let body_h = (arena.viewport_height - self.chrome_h()).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .pt(self.glass_top())
            .scroll_y(SCROLL_BENCH_PAGE)
            .child(container)
            .build(arena)
    }

    fn render_bench_vlist(&self, arena: &mut UiArena, total_rows: usize) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let list = VirtualList::new(
            total_rows,
            38.0,
            420.0,
            SCROLL_BENCH_VLIST,
            |arena, t, idx| {
                let c = &t.colors;
                let status = match idx % 4 {
                    0 => ("Ready", BadgeTone::Success),
                    1 => ("Running", BadgeTone::Accent),
                    2 => ("Queued", BadgeTone::Warning),
                    _ => ("Cached", BadgeTone::Neutral),
                };
                let pct = ((idx * 37) % 100) as f32 / 100.0;
                div()
                    .row()
                    .w_full()
                    .h(34.0)
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .px(12.0)
                    .bg(if idx % 2 == 0 { c.surface } else { c.canvas })
                    .border(1.0, c.border)
                    .rounded(t.radius.sm)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(10.0)
                            .children([
                                text_mono(arena, format!("#{:05}", idx + 1), c.text_muted, 11.5),
                                text_medium(
                                    arena,
                                    format!("GPU Batch Task · shard-{}", (idx % 64) + 1),
                                    c.text,
                                    12.5,
                                ),
                            ])
                            .build(arena),
                        div()
                            .row()
                            .items_center()
                            .gap(10.0)
                            .children([
                                ProgressBar::new(90.0, pct).build(arena, t),
                                Badge::new(status.0).tone(status.1).build(arena, t),
                            ])
                            .build(arena),
                    ])
                    .build(arena)
            },
        )
        .build(arena, t);

        div()
            .col()
            .w_full()
            .gap(8.0)
            .children([
                text(
                    arena,
                    format!(
                        "Scroll inside the viewport or use Jump buttons — VirtualList slices {total_rows} logical rows into ~15 live GPU nodes."
                    ),
                    c.text_muted,
                    12.0,
                ),
                list,
            ])
            .build(arena)
    }

    fn render_bench_grid(&self, arena: &mut UiArena, card_count: usize) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let mut cards = Vec::with_capacity(card_count);
        for i in 0..card_count {
            let ratio = ((i * 29 + 13) % 100) as f32 / 100.0;
            let tone = match i % 4 {
                0 => BadgeTone::Accent,
                1 => BadgeTone::Success,
                2 => BadgeTone::Warning,
                _ => BadgeTone::Neutral,
            };
            cards.push(
                div()
                    .col()
                    .w(176.0)
                    .gap(6.0)
                    .p(10.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .hover_bg(c.elevated)
                    .rounded(t.radius.md)
                    .children([
                        div()
                            .row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .children([
                                text_semibold(arena, format!("Tile #{:03}", i + 1), c.text, 12.0),
                                Badge::new(format!("{}%", (ratio * 100.0) as u32))
                                    .tone(tone)
                                    .build(arena, t),
                            ])
                            .build(arena),
                        ProgressBar::new(152.0, ratio).build(arena, t),
                        text(arena, "SDF instanced rect", c.text_muted, 10.5),
                    ])
                    .build(arena),
            );
        }

        div()
            .col()
            .w_full()
            .h(440.0)
            .p(12.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .scroll_y(SCROLL_BENCH_GRID)
            .child(
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(8.0)
                    .children(cards)
                    .build(arena),
            )
            .build(arena)
    }

    fn render_bench_springs(&self, arena: &mut UiArena, count: usize, now_ms_val: f64) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.benchmarks;
        if b.continuous_wave {
            arena.wants_continuous_frame = true;
        }
        let phase_sec = (now_ms_val / 1000.0) as f32;

        let mut tiles = Vec::with_capacity(count);
        for i in 0..count {
            let target = if b.continuous_wave {
                (phase_sec * 3.2 + (i as f32) * 0.28).sin() * 0.5 + 0.5
            } else if b.spring_phase {
                if i % 2 == 0 { 1.0 } else { 0.15 }
            } else if i % 2 == 0 {
                0.15
            } else {
                1.0
            };
            let v = arena.animate_spring(0xBE4C_0000 + i as u64, target);
            let bg = c.surface.lerp(c.accent, v * 0.45);
            let y_off = -8.0 * v;

            tiles.push(
                div()
                    .col()
                    .w(68.0)
                    .h(52.0)
                    .items_center()
                    .justify_center()
                    .gap(2.0)
                    .bg(bg)
                    .border(1.0, if v > 0.55 { c.accent } else { c.border })
                    .rounded(t.radius.md)
                    .translate(0.0, y_off)
                    .children([
                        Icon::new(IconKind::Sparkles)
                            .size(12.0)
                            .color(if v > 0.55 { c.accent } else { c.text_muted })
                            .build(arena, t),
                        text_mono(arena, format!("{:02}", i + 1), c.text, 10.5),
                    ])
                    .build(arena),
            );
        }

        div()
            .col()
            .w_full()
            .gap(8.0)
            .p(16.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                text(
                    arena,
                    format!(
                        "{count} independent GPU spring physics channels running simultaneously."
                    ),
                    c.text_muted,
                    12.0,
                ),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(8.0)
                    .children(tiles)
                    .build(arena),
            ])
            .build(arena)
    }
}
