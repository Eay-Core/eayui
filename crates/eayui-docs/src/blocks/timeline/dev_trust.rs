//! Subgroups 8 & 9: Developer logs (`156..=164`) + Trust and operations (`165..=169`).

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, ProgressBar, Status,
    StatusKind,
};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, UiArena, auto_set_action, auto_step_action, div, text,
    text_mono, text_semibold,
};

/// Renders Developer Logs (`156..=164`) and Trust & Operations (`165..=169`).
pub(super) fn render_dev_or_trust(
    app: &DocsApp,
    arena: &mut UiArena,
    index: usize,
    max_w: f32,
    order: usize,
) -> NodeId {
    let entry = super::find_entry(index);
    let body = if index <= 164 {
        render_dev_logs_body(arena, &app.theme, index)
    } else {
        render_trust_ops_body(arena, &app.theme, index)
    };
    app.block_card(
        arena,
        index,
        entry.slug,
        entry.title,
        entry.summary,
        body,
        max_w,
        order,
    )
}

fn render_dev_logs_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let key = 0x711E_0800u64 + ((index as u64) << 4);
    let filter = arena.auto_int(key, 0, 0, 2) as usize;

    let filter_labels = match index {
        161 => ["All HTTP", "2xx OK", "4xx/5xx"],
        164 => ["All Events", "Auth", "RBAC"],
        _ => ["All", "Passed", "Running"],
    };

    let tabs: Vec<NodeId> = filter_labels
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            Button::new(*lbl)
                .size(ControlSize::Sm)
                .variant(if i == filter {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(key, i as u16)))
                .build(arena, t)
        })
        .collect();

    let records = match index {
        156 => [
            (
                "a83f12c",
                "feat(timeline): add 70 modular timeline blocks",
                "main",
                "12s",
                BadgeTone::Success,
                1,
            ),
            (
                "9b4e07a",
                "feat(mockup): add 3D DeviceMockup hardware frames",
                "main",
                "4m",
                BadgeTone::Accent,
                1,
            ),
            (
                "61cd882",
                "perf(wgpu): batch rounded rect SDF draw calls",
                "perf/sdf",
                "22m",
                BadgeTone::Info,
                2,
            ),
            (
                "4f09e11",
                "fix(sidebar): collision-free auto_bool subgroups",
                "main",
                "48m",
                BadgeTone::Warning,
                1,
            ),
        ],
        161 => [
            (
                "200 OK",
                "POST /webhooks/stripe · invoice.paid",
                "42ms",
                "edge-us",
                BadgeTone::Success,
                1,
            ),
            (
                "200 OK",
                "POST /webhooks/github · push.main",
                "68ms",
                "edge-eu",
                BadgeTone::Success,
                1,
            ),
            (
                "502 ERR",
                "POST /webhooks/slack · retry #2 scheduled",
                "1.8s",
                "edge-ap",
                BadgeTone::Danger,
                2,
            ),
            (
                "202 ACC",
                "POST /webhooks/linear · issue.updated",
                "51ms",
                "edge-us",
                BadgeTone::Info,
                1,
            ),
        ],
        162 => [
            (
                "cargo",
                "Compile eayui-core + eayui-components (wasm32)",
                "2.4s",
                "cached",
                BadgeTone::Success,
                1,
            ),
            (
                "bindgen",
                "Generate wasm-bindgen JS glue & .wasm",
                "0.9s",
                "opt-s",
                BadgeTone::Info,
                1,
            ),
            (
                "lint",
                "Verify <= 600 LOC & missing_docs guardrails",
                "0.2s",
                "0 warn",
                BadgeTone::Success,
                1,
            ),
            (
                "deploy",
                "Upload edge bundle & bump cache key",
                "1.1s",
                "running",
                BadgeTone::Warning,
                2,
            ),
        ],
        _ => [
            (
                "STEP 01",
                "Trigger pipeline from commit a83f12c",
                "14:02:11",
                "passed",
                BadgeTone::Success,
                1,
            ),
            (
                "STEP 02",
                "Run clippy, rustdoc & WASM target checks",
                "14:02:38",
                "passed",
                BadgeTone::Success,
                1,
            ),
            (
                "STEP 03",
                "Canary rollout · 25% global POPs",
                "14:03:04",
                "active",
                BadgeTone::Warning,
                2,
            ),
            (
                "STEP 04",
                "Promote production & archive audit log",
                "14:03:45",
                "queued",
                BadgeTone::Info,
                2,
            ),
        ],
    };

    let rows: Vec<NodeId> = records
        .iter()
        .filter(|(_, _, _, _, _, group)| filter == 0 || filter == *group)
        .map(|(code, msg, meta, tag, tone, _)| {
            div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .p(11.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(10.0)
                        .children([
                            div()
                                .px(7.0)
                                .py(3.0)
                                .rounded(t.radius.sm)
                                .bg(c.elevated)
                                .border(1.0, c.border_strong)
                                .child(text_mono(arena, *code, c.accent, 11.0))
                                .build(arena),
                            text_semibold(arena, *msg, c.text, 12.5),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .children([
                            Badge::new(*tag).tone(*tone).build(arena, t),
                            text_mono(arena, *meta, c.text_muted, 11.0),
                        ])
                        .build(arena),
                ])
                .build(arena)
        })
        .collect();

    div()
        .col()
        .w_full()
        .gap(10.0)
        .p(16.0)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    div()
                        .row()
                        .gap(4.0)
                        .p(3.0)
                        .rounded(t.radius.md)
                        .bg(c.elevated)
                        .border(1.0, c.border)
                        .children(tabs)
                        .build(arena),
                    Status::new("Telemetry Live", StatusKind::Online).build(arena, t),
                ])
                .build(arena),
            div().col().w_full().gap(6.0).children(rows).build(arena),
        ])
        .build(arena)
}

fn render_trust_ops_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let key = 0x711E_0900u64 + ((index as u64) << 4);
    let step = arena.auto_int(key, 2, 0, 3) as usize;

    let (header_title, badge_txt, steps) = match index {
        165 => (
            "Order #EAY-9421 · Express Courier",
            "In Transit",
            [
                ("Order Confirmed", "Warehouse Singapore · 08:10"),
                ("Packed & Dispatched", "Air freight scan · 13:45"),
                ("Out for Delivery", "Local hub · ETA Today 18:00"),
                ("Delivered", "Signed at reception"),
            ],
        ),
        166 => (
            "Public Status · All Regions Operational",
            "Resolved",
            [
                (
                    "Investigating",
                    "Elevated edge latency detected in ap-southeast",
                ),
                (
                    "Identified",
                    "Upstream BGP route flap isolated in 4 minutes",
                ),
                ("Monitoring", "Traffic rerouted; p99 back under 18ms"),
                ("Resolved", "Incident closed with full postmortem published"),
            ],
        ),
        167 => (
            "90-Day SLA Uptime · 99.98%",
            "Healthy",
            [
                ("US-East Primary", "100.00% uptime · 11ms p50"),
                ("EU-Central Edge", "99.99% uptime · 14ms p50"),
                ("AP-Southeast POP", "99.96% uptime · 19ms p50"),
                ("Global Control Plane", "100.00% uptime · 0 dropped writes"),
            ],
        ),
        168 => (
            "Identity Verification (KYC)",
            "Step 3 of 4",
            [
                ("Email & Phone Verified", "OTP confirmed via hardware key"),
                (
                    "Government ID Scanned",
                    "Passport MRZ validated automatically",
                ),
                (
                    "Biometric Liveness",
                    "3D depth match passed 99.4% confidence",
                ),
                ("Account Approved", "Instant payout limits unlocked"),
            ],
        ),
        _ => (
            "SOC 2 Type II & ISO 27001 Governance",
            "Compliant",
            [
                (
                    "Evidence Automated",
                    "142 continuous cloud controls passing",
                ),
                (
                    "Access Review Signed",
                    "Zero stale admin keys across production",
                ),
                (
                    "Pen-Test Verified",
                    "Independent report closed with 0 criticals",
                ),
                ("Certificate Renewed", "Valid through Dec 2027"),
            ],
        ),
    };

    let mut uptime_strip = None;
    if index == 167 {
        let bars: Vec<NodeId> = (0..28)
            .map(|i| {
                div()
                    .grow(1.0)
                    .h(22.0)
                    .rounded(2.0)
                    .bg(if i == 19 { c.warning } else { c.success })
                    .build(arena)
            })
            .collect();
        uptime_strip = Some(
            div()
                .row()
                .w_full()
                .gap(3.0)
                .p(8.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children(bars)
                .build(arena),
        );
    }

    let rows: Vec<NodeId> = steps
        .iter()
        .enumerate()
        .map(|(i, (title, sub))| {
            let done = i <= step;
            let cur = i == step;
            div()
                .row()
                .w_full()
                .items_center()
                .gap(12.0)
                .p(11.0)
                .rounded(t.radius.md)
                .bg(if cur { c.elevated } else { c.surface })
                .border(1.0, if cur { c.accent } else { c.border })
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(auto_set_action(key, i as u16)))
                .children([
                    div()
                        .row()
                        .w(24.0)
                        .h(24.0)
                        .shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(99.0)
                        .bg(if done {
                            c.success.with_alpha(0.18)
                        } else {
                            c.elevated
                        })
                        .border(1.5, if done { c.success } else { c.border_strong })
                        .child(
                            Icon::new(if done {
                                IconKind::Check
                            } else {
                                IconKind::Clock
                            })
                            .size(12.0)
                            .color(if done { c.success } else { c.text_muted })
                            .build(arena, t),
                        )
                        .build(arena),
                    div()
                        .col()
                        .grow(1.0)
                        .gap(2.0)
                        .children([
                            text_semibold(arena, *title, c.text, 12.5),
                            text(arena, *sub, c.text_muted, 11.5),
                        ])
                        .build(arena),
                    Badge::new(if cur {
                        "Current"
                    } else if done {
                        "Verified"
                    } else {
                        "Upcoming"
                    })
                    .tone(if cur {
                        BadgeTone::Accent
                    } else if done {
                        BadgeTone::Success
                    } else {
                        BadgeTone::Neutral
                    })
                    .build(arena, t),
                ])
                .build(arena)
        })
        .collect();

    let mut kids = vec![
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
                        text_semibold(arena, header_title, c.text, 13.5),
                        Badge::new(badge_txt)
                            .tone(BadgeTone::Success)
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .gap(6.0)
                    .children([
                        Button::new("Prev")
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(eayui_core::Action::from_id(auto_step_action(key, -1)))
                            .build(arena, t),
                        Button::new("Advance")
                            .size(ControlSize::Sm)
                            .variant(ButtonVariant::Primary)
                            .on_click(eayui_core::Action::from_id(auto_step_action(key, 1)))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena),
        ProgressBar::new(360.0, (step + 1) as f32 / steps.len() as f32).build(arena, t),
    ];
    if let Some(strip) = uptime_strip {
        kids.push(strip);
    }
    kids.push(div().col().w_full().gap(6.0).children(rows).build(arena));

    div()
        .col()
        .w_full()
        .gap(10.0)
        .p(16.0)
        .children(kids)
        .build(arena)
}
