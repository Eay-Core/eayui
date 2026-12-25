//! Marketing showcase blocks #30–#35:
//! - `About`: `about-statement` (#30), `about-team` (#31)
//! - `Hero`:  `hero-centered` (#32), `hero-split` (#33)
//! - `CTA`:   `cta-split` (#34), `cta-newsletter` (#35)

use super::{act_tab, act_toggle, is_on, sc_metric, sc_pill, tab};
use crate::DocsApp;
use crate::blocks::navbar::{pick, set};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize,
    IconKind, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena};

impl DocsApp {
    /// #30 `about-statement` — Editorial bold statement with highlight marker & 3 commitments.
    pub(super) fn render_sc_about_statement(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 30, max_w);
        let accent_marker = is_on(arena, 30, 0);

        let accent_t = arena.animate_spring(0xA30_0001, if accent_marker { 1.0 } else { 0.0 });
        let highlight_bg = c.elevated.lerp(c.accent.with_alpha(0.22), accent_t);
        let highlight_fg = c.text.lerp(c.accent, accent_t);

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 22.0,
                p: 28.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        items_center,
                        children: [
                            Badge("Manifesto", tone: BadgeTone::Neutral),
                            sc_pill(
                                arena,
                                t,
                                if accent_marker {
                                    "Marker: Accent"
                                } else {
                                    "Marker: Subtle"
                                },
                                accent_marker,
                                act_toggle(30, 0),
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        items_center,
                        gap: 8.0,
                        py: 12.0,
                        children: [
                            Text(
                                "An interface should",
                                color: c.text,
                                size: 28.0,
                                weight: SemiBold,
                            ),
                            Row(
                                px: 14.0,
                                py: 4.0,
                                rounded: t.radius.md,
                                bg: highlight_bg,
                                border: (1.0, c.border),
                                child: Text(
                                    "outlast its first frame.",
                                    color: highlight_fg,
                                    size: 28.0,
                                    weight: SemiBold,
                                ),
                            ),
                            Text(
                                "Pure Rust rendering without DOM drift, stylesheet bloat, or Electron memory overhead.",
                                color: c.text_muted,
                                size: 13.0,
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        gap: 12.0,
                        pt: 14.0,
                        border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
                        children: [
                            for &(h, d) in [
                                (
                                    "Repairable",
                                    "Every GPU primitive ships with readable Rust source and zero hidden macros.",
                                ),
                                (
                                    "Traceable",
                                    "Deterministic Taffy layout trees and explicit frame-time budgets down to 0.4 ms.",
                                ),
                                (
                                    "Portable",
                                    "Compile the exact same UI tree to Metal, Vulkan, DX12, and browser WebGPU.",
                                ),
                            ]
                            .iter() {
                                Column(
                                    grow: 1.0,
                                    basis: 0.0,
                                    min_w: 165.0,
                                    gap: 6.0,
                                    p: 16.0,
                                    rounded: t.radius.md,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [
                                        Text(h, color: c.text, size: 14.0, weight: SemiBold),
                                        Text(d, color: c.text_muted, size: 12.0),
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
            30,
            "about-statement",
            "Bold Statement About",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #31 `about-team` — Filterable team & leadership directory.
    pub(super) fn render_sc_about_team(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 31, max_w);
        let dept = tab(arena, 31) % 3;

        const MEMBERS: [(&str, &str, &str, usize, &str); 6] = [
            (
                "EK",
                "Eka Prasetya",
                "Founder & Graphics Lead",
                1,
                "Jakarta",
            ),
            ("AL", "Ada Lovelace", "Core Layout Engineer", 1, "London"),
            ("GH", "Grace Hopper", "Shader Compiler Lead", 1, "New York"),
            ("TD", "Tamsin Dray", "Design Systems Director", 2, "Berlin"),
            ("MR", "Mina Ren", "Motion & Glass Designer", 2, "Tokyo"),
            (
                "KT",
                "Kenji Takahashi",
                "WASM Runtime Architect",
                1,
                "Osaka",
            ),
        ];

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
                        gap: 10.0,
                        children: [
                            Column(
                                gap: 3.0,
                                children: [
                                    Text(
                                        "Built by systems engineers & designers",
                                        color: c.text,
                                        size: 17.0,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        "Distributed across 6 cities shipping 120 FPS Rust UI.",
                                        color: c.text_muted,
                                        size: 12.5,
                                    ),
                                ],
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["All Team", "Engineering", "Design"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, dept == i, act_tab(31, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    {
                        {
                            let grid = ui!(arena, t =>
                                Row(
                                    wrap,
                                    w_full,
                                    gap: 10.0,
                                    children: [
                                        for &(init, name, role, _, city) in MEMBERS.iter().filter(|m| dept == 0 || m.3 == dept) {
                                            Row(
                                                grow: 1.0,
                                                basis: 0.0,
                                                min_w: 210.0,
                                                items_center,
                                                gap: 12.0,
                                                p: 14.0,
                                                rounded: t.radius.md,
                                                bg: c.surface,
                                                border: (1.0, c.border),
                                                children: [
                                                    Row(
                                                        w: 38.0,
                                                        h: 38.0,
                                                        shrink_0,
                                                        items_center,
                                                        justify_center,
                                                        rounded: t.radius.full,
                                                        bg: c.elevated,
                                                        border: (1.0, c.border_strong),
                                                        child: Text(
                                                            init,
                                                            color: c.text,
                                                            size: 12.0,
                                                            weight: SemiBold,
                                                        ),
                                                    ),
                                                    Column(
                                                        grow: 1.0,
                                                        min_w: 0.0,
                                                        gap: 2.0,
                                                        children: [
                                                            Text(
                                                                name,
                                                                color: c.text,
                                                                size: 13.0,
                                                                weight: SemiBold,
                                                            ),
                                                            Text(
                                                                role,
                                                                color: c.text_muted,
                                                                size: 11.5,
                                                            ),
                                                            Text(
                                                                city,
                                                                color: c.accent,
                                                                size: 10.0,
                                                                family: Mono,
                                                            ),
                                                        ],
                                                    ),
                                                ],
                                            )
                                        }
                                    ],
                                )
                            );
                            ui!(arena, t =>
                                AnimatedSwitcher(
                                    0xA31_0001,
                                    dept as u64,
                                    grid,
                                    preset: AnimatePreset::Fade,
                                    motion: t.motion,
                                )
                            )
                        }
                    },
                ],
            )
        );

        self.sc_wrap(
            arena,
            31,
            "about-team",
            "Team & Culture Directory",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #32 `hero-centered` — Editorial centered hero with Cargo snippet copy & GPU trust metrics.
    pub(super) fn render_sc_hero_centered(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 32, max_w);
        let copied = pick(arena, 32, 1, 2, 0) == 1;
        let copy = set(32, 1, 1);
        arena.copy_on_action(copy.id(), "cargo add eayui-components");

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 18.0,
                p: 28.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Badge("New · Liquid Glass and floating bars", tone: BadgeTone::Accent),
                    Text(
                        "Build GPU-native UI in pure Rust.",
                        color: c.text,
                        size: 28.0,
                        weight: SemiBold,
                    ),
                    Text(
                        "Accessible widgets, a Flutter-style ui! macro DSL, and WebGPU/Metal parity with zero HTML or CSS.",
                        color: c.text_muted,
                        size: 13.5,
                    ),
                    Row(
                        wrap,
                        items_center,
                        gap: 10.0,
                        children: [
                            Button(
                                "Get Started",
                                variant: ButtonVariant::Primary,
                                size: ControlSize::Md,
                                leading_icon: IconKind::Rocket,
                                on_click: act_toggle(32, 1),
                            ),
                            Row(
                                items_center,
                                gap: 10.0,
                                px: 14.0,
                                py: 8.5,
                                rounded: t.radius.md,
                                bg: c.surface,
                                border: (1.0, c.border_strong),
                                hover_bg: c.elevated,
                                cursor: CursorStyle::Pointer,
                                on_click: copy,
                                children: [
                                    Text(
                                        "$ cargo add eayui-components",
                                        color: c.text,
                                        size: 12.0,
                                        family: Mono,
                                    ),
                                    Badge(
                                        if copied { "Copied" } else { "Copy" },
                                        tone: if copied {
                                            BadgeTone::Success
                                        } else {
                                            BadgeTone::Neutral
                                        },
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        gap: 10.0,
                        pt: 8.0,
                        children: [
                            sc_metric(arena, t, "Frame Budget", "0.42 ms", "120 FPS steady"),
                            sc_metric(arena, t, "Components", "161", "Zero HTML / DOM"),
                            sc_metric(arena, t, "Targets", "Native + WASM", "Single Rust crate"),
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            32,
            "hero-centered",
            "Editorial Centered Hero",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #33 `hero-split` — Split hero pairing value prop on left with live interactive preview card.
    pub(super) fn render_sc_hero_split(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 33, max_w);
        let tab = tab(arena, 33) % 3;

        let previews = [
            (
                "ui! Macro DSL",
                "12 lines -> full AppShell",
                "Compile-time checked layout tree",
            ),
            (
                "Liquid Glass",
                "Multi-pass refraction",
                "Real-time specular rim & blur",
            ),
            (
                "Zero-Copy WASM",
                "1.1 MB brotli bundle",
                "Instant WebGPU + WebGL2 fallback",
            ),
        ];
        let (p_title, p_val, p_sub) = previews[tab];

        let body = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 20.0,
                p: 24.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Column(
                        grow: 1.1,
                        basis: 0.0,
                        min_w: 240.0,
                        gap: 14.0,
                        children: [
                            Badge("GPU Instanced", tone: BadgeTone::Accent),
                            Text(
                                "Ship desktop & web apps from one codebase.",
                                color: c.text,
                                size: 22.0,
                                weight: SemiBold,
                            ),
                            Text(
                                "Compose responsive workspaces, real-time charts, and Liquid Glass surfaces without touching a single line of CSS.",
                                color: c.text_muted,
                                size: 12.5,
                            ),
                            Row(
                                wrap,
                                gap: 8.0,
                                children: [
                                    Button(
                                        "Explore Blocks",
                                        variant: ButtonVariant::Primary,
                                        size: ControlSize::Sm,
                                        on_click: act_tab(33, (tab + 1) % 3),
                                    ),
                                    Button(
                                        "View Benchmarks",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: act_tab(33, 2),
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        basis: 0.0,
                        min_w: 230.0,
                        gap: 12.0,
                        p: 16.0,
                        rounded: t.radius.lg,
                        bg: c.surface,
                        border: (1.0, c.border_strong),
                        children: [
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["DSL", "Glass", "WASM"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, tab == i, act_tab(33, i))
                                    }
                                ],
                            ),
                            {
                                {
                                    let pane = ui!(arena, t =>
                                        Column(
                                            w_full,
                                            gap: 8.0,
                                            children: [
                                                Text(
                                                    p_title,
                                                    color: c.text,
                                                    size: 16.0,
                                                    weight: SemiBold,
                                                ),
                                                Text(
                                                    p_val,
                                                    color: c.accent,
                                                    size: 13.0,
                                                    family: Mono,
                                                ),
                                                Text(p_sub, color: c.text_muted, size: 12.0),
                                            ],
                                        )
                                    );
                                    ui!(arena, t =>
                                        AnimatedSwitcher(
                                            0xA33_0001,
                                            tab as u64,
                                            pane,
                                            preset: AnimatePreset::SlideUp,
                                            distance: 8.0,
                                            motion: t.motion,
                                        )
                                    )
                                }
                            },
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            33,
            "hero-split",
            "Split Product Hero",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
