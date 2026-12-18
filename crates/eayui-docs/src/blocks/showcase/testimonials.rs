//! Showcase testimonial blocks: grid and spotlight.

use super::{act_tab, sc_pill};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize,
};
use eayui_core::{BorderSides, NodeId, UiArena, div, text, text_semibold};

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
        let role = self.blocks.sc.tab(61) % 3;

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

        let pills: Vec<NodeId> = ["All", "Engineering", "Design"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, role == i, act_tab(61, i)))
            .collect();

        let cards: Vec<NodeId> = QUOTES
            .iter()
            .filter(|q| role == 0 || q.3 == role)
            .map(|&(quote, author, title, _)| {
                div()
                    .col()
                    .grow(1.0)
                    .basis(0.0)
                    .min_w(220.0)
                    .gap(10.0)
                    .p(16.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        text(arena, format!("\"{quote}\""), c.text, 12.5),
                        div()
                            .row()
                            .items_center()
                            .justify_between()
                            .children([
                                text_semibold(arena, author, c.text, 12.0),
                                text(arena, title, c.text_muted, 11.0),
                            ])
                            .build(arena),
                    ])
                    .build(arena)
            })
            .collect();

        let cards_raw = div()
            .row()
            .wrap()
            .w_full()
            .gap(10.0)
            .children(cards)
            .build(arena);
        let cards_anim = AnimatedSwitcher::new(0x5C61_5001, role as u64, cards_raw)
            .preset(AnimatePreset::Fade)
            .distance(6.0)
            .motion(t.motion)
            .build(arena);
        let body = div()
            .col()
            .w_full()
            .gap(14.0)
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
                        text_semibold(arena, "Trusted by performance-obsessed teams", c.text, 16.5),
                        div().row().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                cards_anim,
            ])
            .build(arena);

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
        let idx = self.blocks.sc.tab(62) % 3;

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

        let dots: Vec<NodeId> = CASES
            .iter()
            .enumerate()
            .map(|(i, &(name, ..))| sc_pill(arena, t, name, idx == i, act_tab(62, i)))
            .collect();

        let quote_raw = div()
            .col()
            .w_full()
            .gap(14.0)
            .children([
                text_semibold(arena, format!("\"{quote}\""), c.text, 16.5),
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .pt(10.0)
                    .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(arena, author, c.text, 13.0),
                                text(arena, role, c.text_muted, 11.5),
                            ])
                            .build(arena),
                        Button::new("Next Story")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(act_tab(62, (idx + 1) % 3))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);
        let quote_anim = AnimatedSwitcher::new(0x5C62_5001, idx as u64, quote_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .gap(16.0)
            .p(24.0)
            .bg(c.surface)
            .border(1.0, c.border_strong)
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
                        div().row().gap(6.0).children(dots).build(arena),
                        Badge::new(format!("{co} · {metric}"))
                            .tone(BadgeTone::Success)
                            .build(arena, t),
                    ])
                    .build(arena),
                quote_anim,
            ])
            .build(arena);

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
