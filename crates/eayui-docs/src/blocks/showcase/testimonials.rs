//! Showcase testimonial blocks: grid and spotlight.

use super::{act_tab, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui,
};
use eayui_core::{BorderSides, NodeId, UiArena};

impl DocsApp {
    /// #61 `testimonials-grid` — Filterable customer proof cards.
    pub(super) fn render_sc_testimonials_grid(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 61, max_w);
        let role = tab(arena, 61) % 3;

        const QUOTES: [(&str, &str, &str, usize); 4] = [
            (
                "We replaced our 420 MB Electron IDE shell with eayui and dropped RAM usage by 88%.",
                "Nadia K.",
                "Staff Systems Eng",
                1,
            ),
            (
                "Liquid Glass refraction on native Metal and browser WebGPU without writing CSS is unreal.",
                "Soren V.",
                "Principal Designer",
                2,
            ),
            (
                "Having 63 copyable blocks in pure Rust cut our internal dashboard delivery from weeks to days.",
                "Devon R.",
                "VP Engineering",
                1,
            ),
            (
                "The typography hierarchy and monochrome tokens feel like a handcrafted native macOS app.",
                "Lina M.",
                "Design Lead",
                2,
            ),
        ];
        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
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
                                "Trusted by performance-obsessed teams",
                                color: c.text,
                                size: 16.5,
                                weight: SemiBold,
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["All", "Engineering", "Design"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, role == i, act_tab(61, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    AnimatedSwitcher(
                        0x5C61_5001,
                        role as u64,
                        Row(
                            wrap,
                            w_full,
                            gap: 10.0,
                            children: [
                                for &(quote, author, title, _) in QUOTES.iter().filter(|q| role == 0 || q.3 == role) {
                                    Column(
                                        grow: 1.0,
                                        basis: 0.0,
                                        min_w: 220.0,
                                        gap: 10.0,
                                        p: 16.0,
                                        rounded: t.radius.md,
                                        bg: c.surface,
                                        border: (1.0, c.border),
                                        children: [
                                            Text(format!("\"{quote}\""), color: c.text, size: 12.5),
                                            Row(
                                                items_center,
                                                justify_between,
                                                children: [
                                                    Text(
                                                        author,
                                                        color: c.text,
                                                        size: 12.0,
                                                        weight: SemiBold,
                                                    ),
                                                    Text(title, color: c.text_muted, size: 11.0),
                                                ],
                                            ),
                                        ],
                                    )
                                }
                            ],
                        ),
                        preset: AnimatePreset::Fade,
                        distance: 6.0,
                        motion: t.motion,
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            61,
            "testimonials-grid",
            "Customer Proof Grid",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #62 `testimonials-spotlight` — Interactive Prev/Next featured case study card.
    pub(super) fn render_sc_testimonials_spotlight(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 62, max_w);
        let idx = tab(arena, 62) % 3;

        const CASES: [(&str, &str, &str, &str, &str); 3] = [
            (
                "Spanbench",
                "-84% RAM",
                "Moving our observability console to pure Rust GPU rendering eliminated GC pauses during live incident storms.",
                "Tamsin Dray",
                "CTO at Spanbench",
            ),
            (
                "Orbit Cloud",
                "120 FPS",
                "One Rust workspace now powers our macOS desktop client and zero-install browser preview with identical fidelity.",
                "Marcus Chen",
                "Head of Platform",
            ),
            (
                "DataForge",
                "4x Faster",
                "Our SQL workbench renders 50,000 rows smoothly in WebGPU without virtual-DOM reconciliation lag.",
                "Amina Patel",
                "Lead Architect",
            ),
        ];
        let (co, metric, quote, author, role) = CASES[idx];

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 16.0,
                p: 24.0,
                bg: c.surface,
                border: (1.0, c.border_strong),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        justify_between,
                        items_center,
                        gap: 8.0,
                        children: [
                            Row(
                                gap: 6.0,
                                children: [
                                    for (i, &(name, ..)) in CASES.iter().enumerate() {
                                        sc_pill(arena, t, name, idx == i, act_tab(62, i))
                                    }
                                ],
                            ),
                            Badge(format!("{co} · {metric}"), tone: BadgeTone::Success),
                        ],
                    ),
                    AnimatedSwitcher(
                        0x5C62_5001,
                        idx as u64,
                        Column(
                            w_full,
                            gap: 14.0,
                            children: [
                                Text(
                                    format!("\"{quote}\""),
                                    color: c.text,
                                    size: 16.5,
                                    weight: SemiBold,
                                ),
                                Row(
                                    w_full,
                                    justify_between,
                                    items_center,
                                    pt: 10.0,
                                    border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
                                    children: [
                                        Column(
                                            gap: 2.0,
                                            children: [
                                                Text(
                                                    author,
                                                    color: c.text,
                                                    size: 13.0,
                                                    weight: SemiBold,
                                                ),
                                                Text(role, color: c.text_muted, size: 11.5),
                                            ],
                                        ),
                                        Button(
                                            "Next Story",
                                            variant: ButtonVariant::Outline,
                                            size: ControlSize::Sm,
                                            on_click: act_tab(62, (idx + 1) % 3),
                                        ),
                                    ],
                                ),
                            ],
                        ),
                        preset: AnimatePreset::SlideUp,
                        distance: 8.0,
                        motion: t.motion,
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            62,
            "testimonials-spotlight",
            "Featured Case Study",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
