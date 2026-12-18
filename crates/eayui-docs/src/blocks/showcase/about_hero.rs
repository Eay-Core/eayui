//! Marketing showcase blocks #30–#35:
//! - `About`: `about-statement` (#30), `about-team` (#31)
//! - `Hero`:  `hero-centered` (#32), `hero-split` (#33)
//! - `CTA`:   `cta-split` (#34), `cta-newsletter` (#35)

use super::{act_tab, act_toggle, sc_metric, sc_pill};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold,
};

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
        let accent_marker = self.blocks.sc.is_on(30, 0);

        let accent_t = arena.animate_spring(0xA30_0001, if accent_marker { 1.0 } else { 0.0 });
        let highlight_bg = c.elevated.lerp(c.accent.with_alpha(0.22), accent_t);
        let highlight_fg = c.text.lerp(c.accent, accent_t);

        let pillars: Vec<NodeId> = [
            ("Repairable", "Every GPU primitive ships with readable Rust source and zero hidden macros."),
            ("Traceable", "Deterministic Taffy layout trees and explicit frame-time budgets down to 0.4 ms."),
            ("Portable", "Compile the exact same UI tree to Metal, Vulkan, DX12, and browser WebGPU."),
        ]
        .iter()
        .map(|&(h, d)| {
            div()
                .col()
                .grow(1.0)
                .basis(0.0)
                .min_w(165.0)
                .gap(6.0)
                .p(16.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    text_semibold(arena, h, c.text, 14.0),
                    text(arena, d, c.text_muted, 12.0),
                ])
                .build(arena)
        })
        .collect();

        let body = div()
            .col()
            .w_full()
            .gap(22.0)
            .p(28.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        Badge::new("Manifesto").tone(BadgeTone::Neutral).build(arena, t),
                        sc_pill(
                            arena,
                            t,
                            if accent_marker { "Marker: Accent" } else { "Marker: Subtle" },
                            accent_marker,
                            act_toggle(30, 0),
                        ),
                    ])
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .py(12.0)
                    .children([
                        text_semibold(arena, "An interface should", c.text, 28.0),
                        div()
                            .row()
                            .px(14.0)
                            .py(4.0)
                            .rounded(t.radius.md)
                            .bg(highlight_bg)
                            .border(1.0, c.border)
                            .child(text_semibold(arena, "outlast its first frame.", highlight_fg, 28.0))
                            .build(arena),
                        text(
                            arena,
                            "Pure Rust rendering without DOM drift, stylesheet bloat, or Electron memory overhead.",
                            c.text_muted,
                            13.0,
                        ),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(12.0)
                    .pt(14.0)
                    .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
                    .children(pillars)
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 30, "about-statement", "Bold Statement About", order, preview_w, max_w, body)
    }

    /// #31 `about-team` — Filterable team & leadership directory.
    pub(super) fn render_sc_about_team(&self, arena: &mut UiArena, max_w: f32, order: usize) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 31, max_w);
        let dept = self.blocks.sc.tab(31) % 3;

        const MEMBERS: [(&str, &str, &str, usize, &str); 6] = [
            ("EK", "Eka Prasetya", "Founder & Graphics Lead", 1, "Jakarta"),
            ("AL", "Ada Lovelace", "Core Layout Engineer", 1, "London"),
            ("GH", "Grace Hopper", "Shader Compiler Lead", 1, "New York"),
            ("TD", "Tamsin Dray", "Design Systems Director", 2, "Berlin"),
            ("MR", "Mina Ren", "Motion & Glass Designer", 2, "Tokyo"),
            ("KT", "Kenji Takahashi", "WASM Runtime Architect", 1, "Osaka"),
        ];

        let filter_pills: Vec<NodeId> = ["All Team", "Engineering", "Design"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, dept == i, act_tab(31, i)))
            .collect();

        let cards: Vec<NodeId> = MEMBERS
            .iter()
            .filter(|m| dept == 0 || m.3 == dept)
            .map(|&(init, name, role, _, city)| {
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .min_w(210.0)
                    .items_center()
                    .gap(12.0)
                    .p(14.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        div()
                            .row()
                            .w(38.0)
                            .h(38.0)
                            .shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(t.radius.full)
                            .bg(c.elevated)
                            .border(1.0, c.border_strong)
                            .child(text_semibold(arena, init, c.text, 12.0))
                            .build(arena),
                        div()
                            .col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .children([
                                text_semibold(arena, name, c.text, 13.0),
                                text(arena, role, c.text_muted, 11.5),
                                text_mono(arena, city, c.accent, 10.0),
                            ])
                            .build(arena),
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
                    .gap(10.0)
                    .children([
                        div()
                            .col()
                            .gap(3.0)
                            .children([
                                text_semibold(arena, "Built by systems engineers & designers", c.text, 17.0),
                                text(arena, "Distributed across 6 cities shipping 120 FPS Rust UI.", c.text_muted, 12.5),
                            ])
                            .build(arena),
                        div().row().gap(4.0).children(filter_pills).build(arena),
                    ])
                    .build(arena),
                {
                    let grid = div().row().wrap().w_full().gap(10.0).children(cards).build(arena);
                    AnimatedSwitcher::new(0xA31_0001, dept as u64, grid)
                        .preset(AnimatePreset::Fade)
                        .motion(t.motion)
                        .build(arena)
                },
            ])
            .build(arena);

        self.sc_wrap(arena, 31, "about-team", "Team & Culture Directory", order, preview_w, max_w, body)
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
        let copied = self.blocks.sc.is_on(32, 0);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(18.0)
            .p(28.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Badge::new("v0.18.0 · Liquid Glass + 63 Blocks")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                text_semibold(arena, "Build GPU-native UI in pure Rust.", c.text, 28.0),
                text(
                    arena,
                    "161 accessible widgets, Flutter-style ui! macro DSL, and WebGPU/Metal parity with zero HTML or CSS.",
                    c.text_muted,
                    13.5,
                ),
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(10.0)
                    .children([
                        Button::new("Get Started")
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Md)
                            .leading_icon(IconKind::Rocket)
                            .on_click(act_toggle(32, 1))
                            .build(arena, t),
                        div()
                            .row()
                            .items_center()
                            .gap(10.0)
                            .px(14.0)
                            .py(8.5)
                            .rounded(t.radius.md)
                            .bg(c.surface)
                            .border(1.0, c.border_strong)
                            .hover_bg(c.elevated)
                            .cursor(CursorStyle::Pointer)
                            .on_click(act_toggle(32, 0))
                            .children([
                                text_mono(arena, "$ cargo add eayui-components", c.text, 12.0),
                                Badge::new(if copied { "Copied" } else { "Copy" })
                                    .tone(if copied { BadgeTone::Success } else { BadgeTone::Neutral })
                                    .build(arena, t),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .pt(8.0)
                    .children([
                        sc_metric(arena, t, "Frame Budget", "0.42 ms", "120 FPS steady"),
                        sc_metric(arena, t, "Components", "161", "Zero HTML / DOM"),
                        sc_metric(arena, t, "Targets", "Native + WASM", "Single Rust crate"),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 32, "hero-centered", "Editorial Centered Hero", order, preview_w, max_w, body)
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
        let tab = self.blocks.sc.tab(33) % 3;

        let left = div()
            .col()
            .grow(1.1)
            .basis(0.0)
            .min_w(240.0)
            .gap(14.0)
            .children([
                Badge::new("GPU Instanced").tone(BadgeTone::Accent).build(arena, t),
                text_semibold(arena, "Ship desktop & web apps from one codebase.", c.text, 22.0),
                text(
                    arena,
                    "Compose responsive workspaces, real-time charts, and Liquid Glass surfaces without touching a single line of CSS.",
                    c.text_muted,
                    12.5,
                ),
                div()
                    .row()
                    .wrap()
                    .gap(8.0)
                    .children([
                        Button::new("Explore Blocks")
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(act_tab(33, (tab + 1) % 3))
                            .build(arena, t),
                        Button::new("View Benchmarks")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(act_tab(33, 2))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let previews = [
            ("ui! Macro DSL", "12 lines -> full AppShell", "Compile-time checked layout tree"),
            ("Liquid Glass", "Multi-pass refraction", "Real-time specular rim & blur"),
            ("Zero-Copy WASM", "1.1 MB brotli bundle", "Instant WebGPU + WebGL2 fallback"),
        ];
        let (p_title, p_val, p_sub) = previews[tab];
        let tabs: Vec<NodeId> = ["DSL", "Glass", "WASM"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, tab == i, act_tab(33, i)))
            .collect();

        let right = div()
            .col()
            .grow(1.0)
            .basis(0.0)
            .min_w(230.0)
            .gap(12.0)
            .p(16.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .children([
                div().row().gap(4.0).children(tabs).build(arena),
                {
                    let pane = div()
                        .col()
                        .w_full()
                        .gap(8.0)
                        .children([
                            text_semibold(arena, p_title, c.text, 16.0),
                            text_mono(arena, p_val, c.accent, 13.0),
                            text(arena, p_sub, c.text_muted, 12.0),
                        ])
                        .build(arena);
                    AnimatedSwitcher::new(0xA33_0001, tab as u64, pane)
                        .preset(AnimatePreset::SlideUp)
                        .distance(8.0)
                        .motion(t.motion)
                        .build(arena)
                },
            ])
            .build(arena);

        let body = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(20.0)
            .p(24.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([left, right])
            .build(arena);

        self.sc_wrap(arena, 33, "hero-split", "Split Product Hero", order, preview_w, max_w, body)
    }

    /// #34 `cta-split` — Split Launch CTA with target preset pills & copy feedback.
    pub(super) fn render_sc_cta_split(&self, arena: &mut UiArena, max_w: f32, order: usize) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 34, max_w);
        let target = self.blocks.sc.tab(34) % 3;
        let copied = self.blocks.sc.is_on(34, 0);
        let cmds = [
            "cargo add eayui-components",
            "cargo build --target wasm32-unknown-unknown --release",
            "cargo add eayui-components --features glass",
        ];

        let pills: Vec<NodeId> = ["Desktop", "WASM", "Liquid Glass"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, target == i, act_tab(34, i)))
            .collect();

        let body = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(16.0)
            .p(24.0)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(t.radius.lg)
            .children([
                div()
                    .col()
                    .grow(1.0)
                    .min_w(220.0)
                    .gap(8.0)
                    .children([
                        text_semibold(arena, "Ready to render at 120 FPS?", c.text, 19.0),
                        text(
                            arena,
                            "Drop eayui into any Cargo workspace and build cross-platform UI today.",
                            c.text_muted,
                            12.5,
                        ),
                        div().row().wrap().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                div()
                    .col()
                    .gap(8.0)
                    .min_w(240.0)
                    .children([
                        {
                            let cmd_box = div()
                                .row()
                                .items_center()
                                .justify_between()
                                .gap(10.0)
                                .px(12.0)
                                .py(9.0)
                                .rounded(t.radius.md)
                                .bg(c.canvas)
                                .border(1.0, c.border)
                                .children([
                                    text_mono(arena, cmds[target], c.text, 11.0),
                                    Icon::new(IconKind::Terminal).size(13.0).color(c.text_muted).build(arena, t),
                                ])
                                .build(arena);
                            AnimatedSwitcher::new(0xA34_0001, target as u64, cmd_box)
                                .preset(AnimatePreset::Fade)
                                .motion(t.motion)
                                .build(arena)
                        },
                        Button::new(if copied { "Command Copied!" } else { "Copy Install Command" })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(act_toggle(34, 0))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 34, "cta-split", "Split Launch CTA", order, preview_w, max_w, body)
    }

    /// #35 `cta-newsletter` — Developer changelog subscribe CTA with cadence selector.
    pub(super) fn render_sc_cta_newsletter(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 35, max_w);
        let cadence = self.blocks.sc.tab(35) % 2;
        let subscribed = self.blocks.sc.is_on(35, 1);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(14.0)
            .p(26.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Icon::new(IconKind::Mail).size(22.0).color(c.accent).build(arena, t),
                text_semibold(arena, "Follow every crate release & shader note", c.text, 18.0),
                text(
                    arena,
                    "Zero fluff. Only benchmark breakthroughs, new blocks, and breaking API notes.",
                    c.text_muted,
                    12.5,
                ),
                div()
                    .row()
                    .gap(6.0)
                    .children([
                        sc_pill(arena, t, "Major Releases", cadence == 0, act_tab(35, 0)),
                        sc_pill(arena, t, "Weekly Digest", cadence == 1, act_tab(35, 1)),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .row()
                            .px(14.0)
                            .py(8.0)
                            .min_w(210.0)
                            .rounded(t.radius.md)
                            .bg(c.surface)
                            .border(1.0, c.border)
                            .child(text_medium(arena, "dev@eay.core", c.text_secondary, 12.5))
                            .build(arena),
                        Button::new(if subscribed { "Subscribed" } else { "Subscribe" })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(act_toggle(35, 1))
                            .build(arena, t),
                    ])
                    .build(arena),
                {
                    let sub_opt = arena.collapsible_box(0xA35_0001, subscribed, |arena| {
                        Badge::new("Confirmed — you are on the release list.")
                            .tone(BadgeTone::Success)
                            .build(arena, t)
                    });
                    let mut col = div().col().items_center().gap(6.0);
                    if let Some(n) = sub_opt {
                        col = col.child(n);
                    }
                    col.child(text(arena, "Join 4,200+ Rust UI engineers. Unsubscribe anytime.", c.text_muted, 11.0))
                        .build(arena)
                },
            ])
            .build(arena);

        self.sc_wrap(arena, 35, "cta-newsletter", "Developer Changelog CTA", order, preview_w, max_w, body)
    }
}
