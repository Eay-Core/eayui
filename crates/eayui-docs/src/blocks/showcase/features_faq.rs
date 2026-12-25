//! Marketing showcase blocks:
//! - `Features`:     `features-bento` (#36), `features-tabs` (#37)
//! - `FAQ`:          `faq-accordion` (#38), `faq-two-col` (#39)
//! - `Testimonials`: `testimonials-grid` (#61), `testimonials-spotlight` (#62)

use super::{act_tab, act_toggle, is_on, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena};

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
        let focus = tab(arena, 36) % 4;

        let tiles: [(IconKind, &str, &str, &str, f32); 4] = [
            (
                IconKind::Zap,
                "GPU Instanced",
                "0.42 ms",
                "Single-pass SDF quads & shadows at 120 FPS.",
                1.4,
            ),
            (
                IconKind::Layers,
                "Liquid Glass",
                "Multi-Pass",
                "Optical refraction, rim highlights, and dispersion.",
                1.0,
            ),
            (
                IconKind::Code,
                "ui! Macro DSL",
                "Zero HTML",
                "Declarative Rust tree syntax with full type safety.",
                1.0,
            ),
            (
                IconKind::Globe,
                "Native + WASM",
                "100% Parity",
                "Ship identical pixels to macOS, Windows, Linux, and Web.",
                1.4,
            ),
        ];

        let mut nodes = Vec::with_capacity(4);
        for (i, &(ic, title, tag, desc, grow)) in tiles.iter().enumerate() {
            let active = i == focus;
            let lift =
                arena.animate_spring(0x5C36_0000 ^ (i as u64), if active { -3.0 } else { 0.0 });
            nodes.push(ui!(arena, t =>
                Column(
                    grow: grow,
                    basis: 0.0,
                    min_w: 210.0,
                    gap: 8.0,
                    p: 16.0,
                    rounded: t.radius.lg,
                    bg: if active { c.elevated } else { c.surface },
                    border: (1.0, if active { c.accent } else { c.border }),
                    translate: (0.0, lift),
                    hover_bg: c.elevated,
                    cursor: CursorStyle::Pointer,
                    on_click: act_tab(36, i),
                    children: [
                        Row(
                            w_full,
                            justify_between,
                            items_center,
                            children: [
                                Icon(
                                    ic,
                                    size: 17.0,
                                    color: if active { c.accent } else { c.text_muted },
                                ),
                                Badge(
                                    tag,
                                    tone: if active {
                                        BadgeTone::Accent
                                    } else {
                                        BadgeTone::Neutral
                                    },
                                ),
                            ],
                        ),
                        Text(title, color: c.text, size: 14.5, weight: SemiBold),
                        Text(desc, color: c.text_muted, size: 12.0),
                    ],
                )
            ));
        }

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(wrap, w_full, gap: 12.0, children: [nodes[0], nodes[1]]),
                    Row(wrap, w_full, gap: 12.0, children: [nodes[2], nodes[3]]),
                ],
            )
        );

        self.sc_wrap(
            arena,
            36,
            "features-bento",
            "Bento Feature Grid",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let active = tab(arena, 37) % 3;

        const SPECS: [(IconKind, &str, &str, &str); 3] = [
            (
                IconKind::Sliders,
                "Design Tokens",
                "EayTheme::named(...)",
                "Switch between Zinc, Rose, Amber, Midnight, and Custom brand palettes instantaneously without relayout.",
            ),
            (
                IconKind::Activity,
                "Spring Motion",
                "arena.animate_spring",
                "Physically-based spring interpolation and FLIP layout transitions running locked to monitor refresh.",
            ),
            (
                IconKind::ShieldCheck,
                "Type-Safe Actions",
                "ActionId + UiArena",
                "Deterministic zero-allocation click dispatch and focus routing across desktop and WebAssembly.",
            ),
        ];

        let mut tab_rows = Vec::with_capacity(3);
        for (i, &(ic, title, sub, _)) in SPECS.iter().enumerate() {
            let is_act = i == active;
            tab_rows.push(ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    p: 12.0,
                    rounded: t.radius.md,
                    bg: if is_act { c.elevated } else { c.surface },
                    border: (1.0, if is_act { c.accent } else { c.border }),
                    hover_bg: c.elevated,
                    cursor: CursorStyle::Pointer,
                    on_click: act_tab(37, i),
                    children: [
                        Icon(ic, size: 16.0, color: if is_act { c.accent } else { c.text_muted }),
                        Column(
                            gap: 2.0,
                            children: [
                                Text(title, color: c.text, size: 13.0, weight: SemiBold),
                                Text(sub, color: c.text_muted, size: 10.5, family: Mono),
                            ],
                        ),
                    ],
                )
            ));
        }

        let (ic, title, code, desc) = SPECS[active];

        let body = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                gap: 16.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Column(grow: 1.0, basis: 0.0, min_w: 210.0, gap: 8.0, children: [..tab_rows]),
                    Column(
                        grow: 1.4,
                        basis: 0.0,
                        min_w: 240.0,
                        child: AnimatedSwitcher(
                            0x5C37_5001,
                            active as u64,
                            Column(
                                w_full,
                                gap: 12.0,
                                p: 20.0,
                                rounded: t.radius.lg,
                                bg: c.surface,
                                border: (1.0, c.border_strong),
                                children: [
                                    Icon(ic, size: 22.0, color: c.accent),
                                    Text(title, color: c.text, size: 17.0, weight: SemiBold),
                                    Text(desc, color: c.text_muted, size: 13.0),
                                    Row(
                                        px: 12.0,
                                        py: 8.0,
                                        rounded: t.radius.md,
                                        bg: c.canvas,
                                        border: (1.0, c.border),
                                        child: Text(
                                            code,
                                            color: c.accent,
                                            size: 12.0,
                                            family: Mono,
                                        ),
                                    ),
                                ],
                            ),
                            preset: AnimatePreset::SlideUp,
                            distance: 8.0,
                            motion: t.motion,
                        ),
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            37,
            "features-tabs",
            "Interactive Feature Showcase",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let cat = tab(arena, 38) % 3;

        const SETS: [[(&str, &str); 3]; 3] = [
            [
                (
                    "Does eayui require a browser DOM or CSS?",
                    "No. Everything renders directly onto a GPU surface via wgpu, Taffy Flexbox, and cosmic-text.",
                ),
                (
                    "Which platforms are supported?",
                    "Native macOS (Metal), Windows (DX12/Vulkan), Linux (Vulkan), and browser WebAssembly (WebGPU/WebGL2).",
                ),
                (
                    "Is there a declarative DSL?",
                    "Yes — use the Flutter-inspired ui!(arena, theme => ...) macro or the ergonomic Builder API.",
                ),
            ],
            [
                (
                    "What license does eayui use?",
                    "Dual-licensed under MIT and Apache-2.0 so you can embed it freely in commercial and open-source apps.",
                ),
                (
                    "Are all 63 showcase blocks copyable?",
                    "Yes. Every block exposes both ui! Macro and Builder Rust code ready to paste straight into your crate.",
                ),
                (
                    "Can we build custom themes?",
                    "Override any ColorTokens, RadiusTokens, or SpacingTokens field or pick from 8 built-in NamedTheme recipes.",
                ),
            ],
            [
                (
                    "How fast is frame rendering?",
                    "Typical dashboard frames measure under 0.5 ms on GPU thanks to instanced SDF quad batching.",
                ),
                (
                    "How does Liquid Glass perform on WebGL2?",
                    "Liquid Glass automatically adapts its blur taps and refraction pass for both WebGPU and WebGL2.",
                ),
                (
                    "Does it support 60Hz and 120Hz displays?",
                    "Yes — animations use frame-delta spring physics so motion feels identical across 60Hz, 120Hz, and 240Hz.",
                ),
            ],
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
                                "Frequently Asked Questions",
                                color: c.text,
                                size: 17.0,
                                weight: SemiBold,
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["General", "Licensing", "Performance"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, cat == i, act_tab(38, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    AnimatedSwitcher(
                        0x5C38_5001,
                        cat as u64,
                        Column(
                            w_full,
                            gap: 8.0,
                            children: [
                                for (i, &(q, a)) in SETS[cat].iter().enumerate() {
                                    let open = is_on(arena, 38, i as u8);
                                    Column(
                                        w_full,
                                        p: 14.0,
                                        rounded: t.radius.md,
                                        bg: c.surface,
                                        border: (1.0, if open { c.border_strong } else { c.border }),
                                        hover_bg: c.elevated,
                                        cursor: CursorStyle::Pointer,
                                        on_click: act_toggle(38, i as u8),
                                        children: [
                                            Row(
                                                w_full,
                                                items_center,
                                                justify_between,
                                                gap: 10.0,
                                                children: [
                                                    Text(
                                                        q,
                                                        color: c.text,
                                                        size: 13.0,
                                                        weight: SemiBold,
                                                    ),
                                                    Text(
                                                        if open { "−" } else { "+" },
                                                        color: c.text_muted,
                                                        size: 14.0,
                                                        family: Mono,
                                                    ),
                                                ],
                                            ),
                                            if let Some(ans) = arena.collapsible_box(
                                                0x5C38_0000 ^ ((cat as u64) << 4) ^ (i as u64),
                                                open,
                                                |arena| ui!(arena, t =>
                                                    Column(
                                                        w_full,
                                                        pt: 6.0,
                                                        child: Text(
                                                            a,
                                                            color: c.text_muted,
                                                            size: 12.5,
                                                        ),
                                                    )
                                                ),
                                            ) {
                                                ans
                                            }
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
            38,
            "faq-accordion",
            "Categorized FAQ Accordion",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let pinged = is_on(arena, 39, 4);

        let qa = [
            (
                "Can I mix eayui with existing wgpu passes?",
                "Yes — eayui exposes its render pipeline so you can overlay crisp HUDs over 3D scenes.",
            ),
            (
                "How is text shaped on WASM?",
                "cosmic-text handles full Unicode shaping, emoji fallback, and crisp subpixel glyph caching.",
            ),
            (
                "How do AI coding agents learn eayui?",
                "Install the official /skills SKILL.md package so agents write idiomatic ui! macro code immediately.",
            ),
        ];

        let body = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                gap: 22.0,
                p: 24.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Column(
                        grow: 0.9,
                        basis: 0.0,
                        min_w: 200.0,
                        gap: 10.0,
                        children: [
                            Badge("Support", tone: BadgeTone::Accent),
                            Text(
                                "Questions about adopting eayui?",
                                color: c.text,
                                size: 18.0,
                                weight: SemiBold,
                            ),
                            Text(
                                "Everything you need to know about architecture, WASM bundle sizes, and enterprise support.",
                                color: c.text_muted,
                                size: 12.5,
                            ),
                            Button(
                                if pinged { "Support Ticket Opened" } else { "Ask Engineering" },
                                variant: if pinged {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Primary
                                },
                                size: ControlSize::Sm,
                                on_click: act_toggle(39, 4),
                            ),
                        ],
                    ),
                    Column(
                        grow: 1.3,
                        basis: 0.0,
                        min_w: 240.0,
                        children: [
                            for (i, &(q, a)) in qa.iter().enumerate() {
                                let open = is_on(arena, 39, i as u8);
                                Column(
                                    w_full,
                                    py: 11.0,
                                    border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                    cursor: CursorStyle::Pointer,
                                    on_click: act_toggle(39, i as u8),
                                    children: [
                                        Row(
                                            w_full,
                                            justify_between,
                                            items_center,
                                            children: [
                                                Text(
                                                    q,
                                                    color: c.text,
                                                    size: 12.5,
                                                    weight: SemiBold,
                                                ),
                                                Text(
                                                    if open { "−" } else { "+" },
                                                    color: c.text_muted,
                                                    size: 13.0,
                                                    family: Mono,
                                                ),
                                            ],
                                        ),
                                        if let Some(ans) = arena.collapsible_box(
                                            0x5C39_0000 ^ (i as u64),
                                            open,
                                            |arena| ui!(arena, t =>
                                                Column(
                                                    w_full,
                                                    pt: 5.0,
                                                    child: Text(a, color: c.text_muted, size: 12.0),
                                                )
                                            ),
                                        ) {
                                            ans
                                        }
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
            39,
            "faq-two-col",
            "Two-Column Help Matrix",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
