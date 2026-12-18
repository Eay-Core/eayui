//! Marketing showcase blocks:
//! - `Features`:     `features-bento` (#36), `features-tabs` (#37)
//! - `FAQ`:          `faq-accordion` (#38), `faq-two-col` (#39)
//! - `Testimonials`: `testimonials-grid` (#61), `testimonials-spotlight` (#62)

use super::{act_tab, act_toggle, sc_pill};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_mono, text_semibold,
};

impl DocsApp {
    /// #36 `features-bento` — Interactive 4-tile GPU Bento Grid.
    pub(super) fn render_sc_features_bento(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 36, max_w);
        let focus = self.blocks.sc.tab(36) % 4;

        let tiles: [(IconKind, &str, &str, &str, f32); 4] = [
            (IconKind::Zap, "GPU Instanced", "0.42 ms", "Single-pass SDF quads & shadows at 120 FPS.", 1.4),
            (IconKind::Layers, "Liquid Glass", "Multi-Pass", "Optical refraction, rim highlights, and dispersion.", 1.0),
            (IconKind::Code, "ui! Macro DSL", "Zero HTML", "Declarative Rust tree syntax with full type safety.", 1.0),
            (IconKind::Globe, "Native + WASM", "100% Parity", "Ship identical pixels to macOS, Windows, Linux, and Web.", 1.4),
        ];

        let mut nodes = Vec::with_capacity(4);
        for (i, &(ic, title, tag, desc, grow)) in tiles.iter().enumerate() {
            let active = i == focus;
            let lift = arena.animate_spring(0x5C36_0000 ^ (i as u64), if active { -3.0 } else { 0.0 });
            nodes.push(
                div()
                    .col()
                    .grow(grow)
                    .basis(0.0)
                    .min_w(210.0)
                    .gap(8.0)
                    .p(16.0)
                    .rounded(t.radius.lg)
                    .bg(if active { c.elevated } else { c.surface })
                    .border(1.0, if active { c.accent } else { c.border })
                    .translate(0.0, lift)
                    .hover_bg(c.elevated)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_tab(36, i))
                    .children([
                        div()
                            .row()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .children([
                                Icon::new(ic)
                                    .size(17.0)
                                    .color(if active { c.accent } else { c.text_muted })
                                    .build(arena, t),
                                Badge::new(tag)
                                    .tone(if active { BadgeTone::Accent } else { BadgeTone::Neutral })
                                    .build(arena, t),
                            ])
                            .build(arena),
                        text_semibold(arena, title, c.text, 14.5),
                        text(arena, desc, c.text_muted, 12.0),
                    ])
                    .build(arena),
            );
        }

        let body = div()
            .col()
            .w_full()
            .gap(12.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div().row().wrap().w_full().gap(12.0).children([nodes[0], nodes[1]]).build(arena),
                div().row().wrap().w_full().gap(12.0).children([nodes[2], nodes[3]]).build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 36, "features-bento", "Bento Feature Grid", order, preview_w, max_w, body)
    }

    /// #37 `features-tabs` — Vertical capability tabs synced with architectural detail stage.
    pub(super) fn render_sc_features_tabs(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 37, max_w);
        let active = self.blocks.sc.tab(37) % 3;

        const SPECS: [(IconKind, &str, &str, &str); 3] = [
            (IconKind::Sliders, "Design Tokens", "EayTheme::named(...)", "Switch between Zinc, Rose, Amber, Midnight, and Custom brand palettes instantaneously without relayout."),
            (IconKind::Activity, "Spring Motion", "arena.animate_spring", "Physically-based spring interpolation and FLIP layout transitions running locked to monitor refresh."),
            (IconKind::ShieldCheck, "Type-Safe Actions", "ActionId + UiArena", "Deterministic zero-allocation click dispatch and focus routing across desktop and WebAssembly."),
        ];

        let mut tab_rows = Vec::with_capacity(3);
        for (i, &(ic, title, sub, _)) in SPECS.iter().enumerate() {
            let is_act = i == active;
            tab_rows.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .p(12.0)
                    .rounded(t.radius.md)
                    .bg(if is_act { c.elevated } else { c.surface })
                    .border(1.0, if is_act { c.accent } else { c.border })
                    .hover_bg(c.elevated)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_tab(37, i))
                    .children([
                        Icon::new(ic)
                            .size(16.0)
                            .color(if is_act { c.accent } else { c.text_muted })
                            .build(arena, t),
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(arena, title, c.text, 13.0),
                                text_mono(arena, sub, c.text_muted, 10.5),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
            );
        }

        let (ic, title, code, desc) = SPECS[active];
        let stage_raw = div()
            .col()
            .w_full()
            .gap(12.0)
            .p(20.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .children([
                Icon::new(ic).size(22.0).color(c.accent).build(arena, t),
                text_semibold(arena, title, c.text, 17.0),
                text(arena, desc, c.text_muted, 13.0),
                div()
                    .row()
                    .px(12.0)
                    .py(8.0)
                    .rounded(t.radius.md)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .child(text_mono(arena, code, c.accent, 12.0))
                    .build(arena),
            ])
            .build(arena);
        let stage_anim = AnimatedSwitcher::new(0x5C37_5001, active as u64, stage_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);
        let stage = div()
            .col()
            .grow(1.4)
            .basis(0.0)
            .min_w(240.0)
            .child(stage_anim)
            .build(arena);

        let body = div()
            .row()
            .wrap()
            .w_full()
            .gap(16.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div().col().grow(1.0).basis(0.0).min_w(210.0).gap(8.0).children(tab_rows).build(arena),
                stage,
            ])
            .build(arena);

        self.sc_wrap(arena, 37, "features-tabs", "Interactive Feature Showcase", order, preview_w, max_w, body)
    }

    /// #38 `faq-accordion` — Categorized FAQ accordion with topic tabs.
    pub(super) fn render_sc_faq_accordion(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 38, max_w);
        let cat = self.blocks.sc.tab(38) % 3;

        const SETS: [[(&str, &str); 3]; 3] = [
            [
                ("Does eayui require a browser DOM or CSS?", "No. Everything renders directly onto a GPU surface via wgpu, Taffy Flexbox, and cosmic-text."),
                ("Which platforms are supported?", "Native macOS (Metal), Windows (DX12/Vulkan), Linux (Vulkan), and browser WebAssembly (WebGPU/WebGL2)."),
                ("Is there a declarative DSL?", "Yes — use the Flutter-inspired ui!(arena, theme => ...) macro or the ergonomic Builder API."),
            ],
            [
                ("What license does eayui use?", "Dual-licensed under MIT and Apache-2.0 so you can embed it freely in commercial and open-source apps."),
                ("Are all 63 showcase blocks copyable?", "Yes. Every block exposes both ui! Macro and Builder Rust code ready to paste straight into your crate."),
                ("Can we build custom themes?", "Override any ColorTokens, RadiusTokens, or SpacingTokens field or pick from 8 built-in NamedTheme recipes."),
            ],
            [
                ("How fast is frame rendering?", "Typical dashboard frames measure under 0.5 ms on GPU thanks to instanced SDF quad batching."),
                ("How does Liquid Glass perform on WebGL2?", "Liquid Glass automatically adapts its blur taps and refraction pass for both WebGPU and WebGL2."),
                ("Does it support 60Hz and 120Hz displays?", "Yes — animations use frame-delta spring physics so motion feels identical across 60Hz, 120Hz, and 240Hz."),
            ],
        ];

        let pills: Vec<NodeId> = ["General", "Licensing", "Performance"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, cat == i, act_tab(38, i)))
            .collect();

        let mut rows = Vec::with_capacity(3);
        for (i, &(q, a)) in SETS[cat].iter().enumerate() {
            let open = self.blocks.sc.is_on(38, i as u8);
            let mut kids = vec![
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(10.0)
                    .children([
                        text_semibold(arena, q, c.text, 13.0),
                        text_mono(arena, if open { "−" } else { "+" }, c.text_muted, 14.0),
                    ])
                    .build(arena),
            ];
            if let Some(ans) = arena.collapsible_box(0x5C38_0000 ^ ((cat as u64) << 4) ^ (i as u64), open, |arena| {
                div().col().w_full().pt(6.0).child(text(arena, a, c.text_muted, 12.5)).build(arena)
            }) {
                kids.push(ans);
            }
            rows.push(
                div()
                    .col()
                    .w_full()
                    .p(14.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, if open { c.border_strong } else { c.border })
                    .hover_bg(c.elevated)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_toggle(38, i as u8))
                    .children(kids)
                    .build(arena),
            );
        }

        let list_raw = div().col().w_full().gap(8.0).children(rows).build(arena);
        let list_anim = AnimatedSwitcher::new(0x5C38_5001, cat as u64, list_raw)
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
                        text_semibold(arena, "Frequently Asked Questions", c.text, 17.0),
                        div().row().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                list_anim,
            ])
            .build(arena);

        self.sc_wrap(arena, 38, "faq-accordion", "Categorized FAQ Accordion", order, preview_w, max_w, body)
    }

    /// #39 `faq-two-col` — Two-column help matrix with support card.
    pub(super) fn render_sc_faq_two_col(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 39, max_w);
        let pinged = self.blocks.sc.is_on(39, 4);

        let left = div()
            .col()
            .grow(0.9)
            .basis(0.0)
            .min_w(200.0)
            .gap(10.0)
            .children([
                Badge::new("Support").tone(BadgeTone::Accent).build(arena, t),
                text_semibold(arena, "Questions about adopting eayui?", c.text, 18.0),
                text(
                    arena,
                    "Everything you need to know about architecture, WASM bundle sizes, and enterprise support.",
                    c.text_muted,
                    12.5,
                ),
                Button::new(if pinged { "Support Ticket Opened" } else { "Ask Engineering" })
                    .variant(if pinged { ButtonVariant::Secondary } else { ButtonVariant::Primary })
                    .size(ControlSize::Sm)
                    .on_click(act_toggle(39, 4))
                    .build(arena, t),
            ])
            .build(arena);

        let qa = [
            ("Can I mix eayui with existing wgpu passes?", "Yes — eayui exposes its render pipeline so you can overlay crisp HUDs over 3D scenes."),
            ("How is text shaped on WASM?", "cosmic-text handles full Unicode shaping, emoji fallback, and crisp subpixel glyph caching."),
            ("How do AI coding agents learn eayui?", "Install the official /skills SKILL.md package so agents write idiomatic ui! macro code immediately."),
        ];
        let mut right_rows = Vec::with_capacity(3);
        for (i, &(q, a)) in qa.iter().enumerate() {
            let open = self.blocks.sc.is_on(39, i as u8);
            let mut kids = vec![
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        text_semibold(arena, q, c.text, 12.5),
                        text_mono(arena, if open { "−" } else { "+" }, c.text_muted, 13.0),
                    ])
                    .build(arena),
            ];
            if let Some(ans) = arena.collapsible_box(0x5C39_0000 ^ (i as u64), open, |arena| {
                div().col().w_full().pt(5.0).child(text(arena, a, c.text_muted, 12.0)).build(arena)
            }) {
                kids.push(ans);
            }
            right_rows.push(
                div()
                    .col()
                    .w_full()
                    .py(11.0)
                    .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_toggle(39, i as u8))
                    .children(kids)
                    .build(arena),
            );
        }

        let body = div()
            .row()
            .wrap()
            .w_full()
            .gap(22.0)
            .p(24.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                left,
                div().col().grow(1.3).basis(0.0).min_w(240.0).children(right_rows).build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 39, "faq-two-col", "Two-Column Help Matrix", order, preview_w, max_w, body)
    }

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
            ("We replaced our 420 MB Electron IDE shell with eayui and dropped RAM usage by 88%.", "Nadia K.", "Staff Systems Eng", 1),
            ("Liquid Glass refraction on native Metal and browser WebGPU without writing CSS is unreal.", "Soren V.", "Principal Designer", 2),
            ("Having 63 copyable blocks in pure Rust cut our internal dashboard delivery from weeks to days.", "Devon R.", "VP Engineering", 1),
            ("The typography hierarchy and monochrome tokens feel like a handcrafted native macOS app.", "Lina M.", "Design Lead", 2),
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

        let cards_raw = div().row().wrap().w_full().gap(10.0).children(cards).build(arena);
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

        self.sc_wrap(arena, 61, "testimonials-grid", "Customer Proof Grid", order, preview_w, max_w, body)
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
            ("Spanbench", "-84% RAM", "Moving our observability console to pure Rust GPU rendering eliminated GC pauses during live incident storms.", "Tamsin Dray", "CTO at Spanbench"),
            ("Orbit Cloud", "120 FPS", "One Rust workspace now powers our macOS desktop client and zero-install browser preview with identical fidelity.", "Marcus Chen", "Head of Platform"),
            ("DataForge", "4x Faster", "Our SQL workbench renders 50,000 rows smoothly in WebGPU without virtual-DOM reconciliation lag.", "Amina Patel", "Lead Architect"),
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
                        Badge::new(format!("{co} · {metric}")).tone(BadgeTone::Success).build(arena, t),
                    ])
                    .build(arena),
                quote_anim,
            ])
            .build(arena);

        self.sc_wrap(arena, 62, "testimonials-spotlight", "Featured Case Study", order, preview_w, max_w, body)
    }
}
