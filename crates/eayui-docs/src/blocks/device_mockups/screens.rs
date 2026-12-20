//! Interactive micro-app screens and radial studio stage for 3D Device Mockup blocks.

use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, DeviceKind, Icon, IconKind, ProgressBar,
    Status, StatusKind, Switch,
};
use eayui_core::{
    EayTheme, Gradient, NodeId, Rgba, UiArena, auto_set_action, auto_toggle_action, div, text,
    text_semibold,
};

/// Studio radial spotlight stage background wrapping 3D hardware frames.
pub(super) fn studio_stage_bg(
    arena: &mut UiArena,
    t: &EayTheme,
    content: NodeId,
    hint: &str,
) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .w_full()
        .items_center()
        .justify_center()
        .gap(12.0)
        .px(16.0)
        .py(26.0)
        .rounded(t.radius.lg)
        .border(1.0, c.border)
        .bg_gradient(Gradient::radial_stops(
            [0.5, 0.35],
            0.78,
            &[c.accent.with_alpha(0.14), c.canvas],
        ))
        .children([content, text(arena, hint, c.text_muted, t.type_scale.small)])
        .build(arena)
}

/// Interactive micro-app rendered live inside Block #63's 3D device viewport.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_studio_screen(
    arena: &mut UiArena,
    t: &EayTheme,
    kind: DeviceKind,
    tab: usize,
    boost: bool,
    wide: bool,
    k_tab: u64,
    k_boost: u64,
) -> NodeId {
    let c = &t.colors;
    let tabs: Vec<NodeId> = ["Overview", "Wallet", "Deploy"]
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            Button::new(*lbl)
                .size(ControlSize::Sm)
                .variant(if i == tab {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    k_tab, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let (headline, value, pct, subtitle) = match tab {
        0 => (
            "Realtime GPU Telemetry",
            if boost { "120 FPS" } else { "60 FPS" },
            if boost { 0.92 } else { 0.56 },
            "Zero-DOM wgpu + SDF instancing",
        ),
        1 => (
            "Treasury Balance",
            "$148,920.40",
            0.78,
            "+18.4% net inflows this week",
        ),
        _ => (
            "Release v0.52 · WASM",
            "Healthy",
            1.0,
            "All 162 components & 66 blocks live",
        ),
    };

    let metric_card = div()
        .col()
        .w_full()
        .p(12.0)
        .gap(8.0)
        .rounded(12.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text(arena, headline, c.text_muted, 11.0),
                    Badge::new(kind.label())
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                ])
                .build(arena),
            text_semibold(arena, value, c.text, 22.0),
            ProgressBar::new(if wide { 240.0 } else { 170.0 }, pct).build(arena, t),
            text(arena, subtitle, c.text_muted, 10.5),
        ])
        .build(arena);

    let toggle_row = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .p(10.0)
        .rounded(10.0)
        .bg(c.elevated)
        .border(1.0, c.border)
        .children([
            div()
                .col()
                .gap(2.0)
                .children([
                    text_semibold(arena, "ProMotion 120Hz", c.text, 11.5),
                    text(arena, "Spring-damped GPU frames", c.text_muted, 10.0),
                ])
                .build(arena),
            Switch::new("", boost)
                .on_click(eayui_core::Action::from_id(auto_toggle_action(k_boost)))
                .build(arena, t),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .h_full()
        .p(12.0)
        .gap(10.0)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_semibold(arena, "eayui Studio", c.text, 13.0),
                    Status::new("Live", StatusKind::Online).build(arena, t),
                ])
                .build(arena),
            div().row().wrap().gap(4.0).children(tabs).build(arena),
            metric_card,
            toggle_row,
        ])
        .build(arena)
}

/// Synced cross-platform screen used across Laptop, Tablet, and iPhone in Block #64.
pub(super) fn build_trio_screen(
    arena: &mut UiArena,
    t: &EayTheme,
    scene: usize,
    badge_lbl: &str,
    wide: bool,
) -> NodeId {
    let c = &t.colors;
    let (title, kpi_a, kpi_b, bar_ratio) = match scene {
        0 => ("Revenue Pulse", "$94.2k", "+24.1%", 0.86),
        1 => ("Drop Storefront", "3,412 sold", "98% CSAT", 0.74),
        _ => ("Design Critique", "12 online", "3 threads", 0.68),
    };

    let card_a = div()
        .col()
        .grow(1.0)
        .p(10.0)
        .gap(4.0)
        .rounded(10.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([
            text(arena, "Primary", c.text_muted, 10.0),
            text_semibold(arena, kpi_a, c.text, 16.0),
        ])
        .build(arena);

    let card_b = div()
        .col()
        .grow(1.0)
        .p(10.0)
        .gap(4.0)
        .rounded(10.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([
            text(arena, "Momentum", c.text_muted, 10.0),
            text_semibold(arena, kpi_b, c.success, 16.0),
        ])
        .build(arena);

    let kpis = if wide {
        div()
            .row()
            .w_full()
            .gap(8.0)
            .children([card_a, card_b])
            .build(arena)
    } else {
        div()
            .col()
            .w_full()
            .gap(8.0)
            .children([card_a, card_b])
            .build(arena)
    };

    let chart_card = div()
        .col()
        .w_full()
        .p(10.0)
        .gap(8.0)
        .rounded(10.0)
        .bg(c.elevated)
        .border(1.0, c.border)
        .children([
            text_semibold(arena, "Live Pipeline Throughput", c.text, 11.0),
            ProgressBar::new(if wide { 200.0 } else { 140.0 }, bar_ratio).build(arena, t),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .h_full()
        .p(12.0)
        .gap(10.0)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_semibold(arena, title, c.text, 13.0),
                    Badge::new(badge_lbl)
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                ])
                .build(arena),
            kpis,
            chart_card,
        ])
        .build(arena)
}

/// Synced interactive mobile screen for iPhone vs Android comparator (Block #65).
pub(super) fn build_mobile_compare_screen(
    arena: &mut UiArena,
    t: &EayTheme,
    device_tag: &str,
    view_mode: usize,
    playing: bool,
    k_play: u64,
) -> NodeId {
    let c = &t.colors;
    let artwork = div()
        .col()
        .w_full()
        .h(124.0)
        .items_center()
        .justify_center()
        .gap(6.0)
        .rounded(14.0)
        .bg_gradient(Gradient::linear_stops(
            135.0,
            &[
                c.accent.with_alpha(0.85),
                c.info.with_alpha(0.78),
                Rgba::hex(0x1E1B4B),
            ],
        ))
        .children([
            Icon::new(if view_mode == 0 {
                IconKind::Music
            } else {
                IconKind::CreditCard
            })
            .size(28.0)
            .color(Rgba::hex(0xFFFFFF))
            .build(arena, t),
            text_semibold(
                arena,
                if view_mode == 0 {
                    "Midnight Shaders"
                } else {
                    "eayui Card · •• 4242"
                },
                Rgba::hex(0xFFFFFF),
                13.0,
            ),
        ])
        .build(arena);

    let cta_label = if view_mode == 0 {
        if playing { "Pause Track" } else { "Play Track" }
    } else if playing {
        "Paid · $29.00"
    } else {
        "Tap to Pay · $29.00"
    };

    let cta = Button::new(cta_label)
        .size(ControlSize::Sm)
        .full_width(true)
        .variant(if playing {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .on_click(eayui_core::Action::from_id(auto_toggle_action(k_play)))
        .build(arena, t);

    div()
        .col()
        .w_full()
        .h_full()
        .p(12.0)
        .gap(10.0)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    Badge::new(device_tag)
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                    Status::new(
                        if playing { "Active" } else { "Idle" },
                        if playing {
                            StatusKind::Online
                        } else {
                            StatusKind::Offline
                        },
                    )
                    .build(arena, t),
                ])
                .build(arena),
            artwork,
            text_semibold(
                arena,
                if view_mode == 0 {
                    "Lossless · 24-bit / 96kHz"
                } else {
                    "Instant Biometric Checkout"
                },
                c.text,
                12.5,
            ),
            ProgressBar::new(172.0, if playing { 0.68 } else { 0.25 }).build(arena, t),
            cta,
        ])
        .build(arena)
}
