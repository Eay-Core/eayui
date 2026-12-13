//! Multi-domain interactive widgets mixed into the Overview bento grid:
//! GPU telemetry, sprint tasks, live accent/controls lab, timeline, and code runbook.

use eayui_components::{
    Accordion, AccordionItem, Avatar, AvatarGroup, AvatarGroupCount, AvatarStatus, Badge,
    BadgeTone, BadgeVariant, Button, ButtonVariant, Card, Checkbox, CheckboxState, CodeBlock,
    ColorPicker, ColorSwatch, ControlSize, Kbd, Meter, ProgressBar, Rating, Separator, Spinner,
    Status, StatusKind, Stepper, Switch, Timeline, TimelineItem, TimelineStatus, ui,
};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, text};

use crate::{
    ACCENT_HEXES, ACT_ACCENT_BASE, ACT_ACCORDION_BASE, ACT_COPY_SNIPPET, ACT_RATING_BASE,
    ACT_TASK_TOGGLE_BASE, ACT_TOGGLE_ALERTS, ACT_TOGGLE_AUTO_REBAL, ACT_TOGGLE_DIAG,
    ACT_WORKERS_DEC, ACT_WORKERS_INC, FinancialApp,
};

const TASK_LABELS: [&str; 4] = [
    "Ship v0.14 WASM bundle to Pages",
    "Audit WGSL SDF uniform alignment",
    "Approve Cloudflare pending invoice",
    "Publish eayui-components to crates.io",
];

const UI_SNIPPET: &str = r#"ui!(arena, theme =>
    Card("Live GPU Widget", children: [
        Meter("GPU Frame", 1.4, 8.3),
        Badge("120 FPS", tone: BadgeTone::Success),
    ])
)"#;

pub(crate) fn render(app: &FinancialApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let c = &t.colors;

    let telemetry = telemetry_card(app, arena, t);
    let sprint = team_sprint_card(app, arena, t);
    let controls = controls_theme_card(app, arena, t);
    let timeline = activity_timeline_card(arena, t);
    let dev = snippet_and_runbook_card(app, arena, t);

    ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.lg,
            children: [
                Row(
                    w_full,
                    justify_between,
                    items_center,
                    children: [
                        Column(
                            gap: 2.0,
                            children: [
                                Text("Workspace Command Center", size: t.type_scale.heading, weight: SemiBold, color: c.text),
                                Text("Mixed live widgets: GPU telemetry, team sprint, theme lab, timeline, and developer tools", size: t.type_scale.small, color: c.text_muted),
                            ],
                        ),
                        Badge("Mixed Widgets", tone: BadgeTone::Accent, variant: BadgeVariant::Soft),
                    ],
                ),
                Row(
                    w_full,
                    wrap,
                    gap: t.space.lg,
                    items_start,
                    children: [telemetry, sprint, controls],
                ),
                Row(
                    w_full,
                    wrap,
                    gap: t.space.lg,
                    items_start,
                    children: [timeline, dev],
                ),
            ],
        )
    )
}

fn telemetry_card(app: &FinancialApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let gpu_load = if app.diagnostics_running { 74.0 } else { 22.0 };
    let vram_mb = 38.0 + (app.workers as f32 * 4.5);

    let cpu_meter =
        Meter::new("CPU Idle Load", 4.0 + app.workers as f32 * 1.8, 100.0).build(arena, t);
    let gpu_meter = Meter::new("GPU SDF Pipeline", gpu_load, 100.0).build(arena, t);
    let mem_meter = Meter::new("Atlas & Arena VRAM", vram_mb, 256.0).build(arena, t);

    ui!(arena, t =>
        Card(
            "System & GPU Telemetry",
            subtitle: "Threshold-aware Meter gauges + live backend Status",
            width: 295.0,
            action: Button(
                if app.diagnostics_running { "Stop" } else { "Diagnose" },
                variant: if app.diagnostics_running { ButtonVariant::Danger } else { ButtonVariant::Outline },
                size: ControlSize::Sm,
                on_click: ACT_TOGGLE_DIAG,
            ),
            children: [
                Row(
                    wrap,
                    gap: t.space.sm,
                    children: [
                        Status("Metal GPU", StatusKind::Online),
                        Status("WASM Mirror", StatusKind::Online),
                        Status("Sync Queue", if app.diagnostics_running { StatusKind::Building } else { StatusKind::Online }),
                    ],
                ),
                Separator::horizontal(),
                cpu_meter,
                gpu_meter,
                mem_meter,
                if app.diagnostics_running {
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            Row(
                                gap: t.space.xs,
                                items_center,
                                children: [
                                    Spinner(size: 14.0),
                                    Text("Profiling shader instances...", size: t.type_scale.caption, color: c.text_secondary),
                                ],
                            ),
                            ProgressBar(250.0, 0.0, indeterminate: true),
                        ],
                    )
                }
            ],
        )
    )
}

fn team_sprint_card(app: &FinancialApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let done_count = app.tasks_done.iter().filter(|&&d| d).count();
    let ratio = done_count as f32 / TASK_LABELS.len() as f32;

    let avatars = [
        Avatar::new("Ada Lovelace")
            .size(ControlSize::Sm)
            .status(AvatarStatus::Online)
            .build(arena, t),
        Avatar::new("Linus T")
            .size(ControlSize::Sm)
            .status(AvatarStatus::Online)
            .build(arena, t),
        Avatar::new("Grace Hopper")
            .size(ControlSize::Sm)
            .status(AvatarStatus::Away)
            .build(arena, t),
        AvatarGroupCount::new("+4").build(arena, t),
    ];
    let group = AvatarGroup::new(avatars).build(arena);

    let checks: Vec<NodeId> = TASK_LABELS
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let state = if app.tasks_done[i] {
                CheckboxState::Checked
            } else {
                CheckboxState::Unchecked
            };
            Checkbox::new(state)
                .label(*label)
                .on_click(ACT_TASK_TOGGLE_BASE + i as u64)
                .build(arena, t)
        })
        .collect();

    ui!(arena, t =>
        Card(
            "Team & Sprint Checklist",
            subtitle: "Interactive Checkbox tasks with live completion ratio",
            width: 310.0,
            action: Badge(format!("{done_count}/{}", TASK_LABELS.len()), tone: if done_count == TASK_LABELS.len() { BadgeTone::Success } else { BadgeTone::Accent }, variant: BadgeVariant::Soft),
            children: [
                Row(
                    w_full,
                    justify_between,
                    items_center,
                    children: [
                        group,
                        Text("7 online", size: t.type_scale.caption, color: c.text_muted),
                    ],
                ),
                ProgressBar(265.0, ratio),
                Separator::horizontal(),
                Column(
                    w_full,
                    gap: t.space.xs,
                    children: [
                        for cb in checks {
                            cb
                        }
                    ],
                ),
            ],
        )
    )
}

fn controls_theme_card(app: &FinancialApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let swatches = ACCENT_HEXES.iter().map(|(name, hex)| {
        ColorSwatch::new(*name, Rgba::parse_hex(hex).unwrap_or(t.colors.accent))
    });
    let picker = ColorPicker::new(swatches, app.accent_idx, ACT_ACCENT_BASE)
        .label("Live App Accent")
        .build(arena, t);
    let rating = Rating::new(app.rating, 5)
        .label("Workspace UX")
        .on_select_base(ACT_RATING_BASE)
        .build(arena, t);
    let stepper = Stepper::new(app.workers, 1, 16)
        .label("Worker Threads")
        .on_decrement(ACT_WORKERS_DEC)
        .on_increment(ACT_WORKERS_INC)
        .build(arena, t);

    ui!(arena, t =>
        Card(
            "Live Controls & Theme Accent",
            subtitle: "Pick a swatch to re-theme the entire GPU app instantly",
            width: 300.0,
            children: [
                picker,
                Separator::horizontal(),
                Switch("Auto-rebalance idle cash", app.auto_rebalance, on_click: ACT_TOGGLE_AUTO_REBAL),
                Switch("Real-time threshold alerts", app.live_alerts, on_click: ACT_TOGGLE_ALERTS),
                Separator::horizontal(),
                stepper,
                rating,
            ],
        )
    )
}

fn activity_timeline_card(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let items = [
        TimelineItem::new("v0.14.0 WASM bundle deployed", "2m ago")
            .description("GitHub Pages artifact updated (106 components, 0 warnings).")
            .status(TimelineStatus::Completed)
            .badge("PROD"),
        TimelineItem::new("Stripe Enterprise payout settled", "1h ago")
            .description("+$48,200.00 credited to Operating Checking.")
            .status(TimelineStatus::Active),
        TimelineItem::new("Cloudflare invoice awaiting approval", "3h ago")
            .description("Open Ledger or Recent Transactions to approve settlement.")
            .status(TimelineStatus::Warning)
            .badge("PENDING"),
        TimelineItem::new("Shader atlas cache warmed", "Yesterday")
            .description("Inter 400-700 + JetBrains Mono glyphs pre-packed.")
            .status(TimelineStatus::Neutral),
    ];
    let timeline = Timeline::new(items).build(arena, t);

    ui!(arena, t =>
        Card(
            "Activity Timeline",
            subtitle: "Chronological engineering & treasury event stream",
            width: 440.0,
            children: [
                timeline,
                Separator::horizontal(),
                Row(
                    w_full,
                    gap: t.space.xs,
                    items_center,
                    children: [
                        Text("Shortcuts:", size: t.type_scale.caption, color: c.text_muted),
                        Kbd("Tab"),
                        Text("next field", size: t.type_scale.caption, color: c.text_muted),
                        Kbd("Enter"),
                        Text("confirm", size: t.type_scale.caption, color: c.text_muted),
                        Kbd("Esc"),
                        Text("dismiss", size: t.type_scale.caption, color: c.text_muted),
                    ],
                ),
            ],
        )
    )
}

fn snippet_and_runbook_card(app: &FinancialApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let code = CodeBlock::new(UI_SNIPPET)
        .filename("overview_widget.rs")
        .language("rust")
        .copied(app.snippet_copied)
        .on_copy(ACT_COPY_SNIPPET)
        .build(arena, t);

    let b0 = text(
        arena,
        "EayTheme::to_builder().accent_hex(...) automatically derives WCAG-safe on_accent and hover washes in one frame.",
        c.text_secondary,
        t.type_scale.small,
    );
    let b1 = text(
        arena,
        "eayui only requests continuous redraws while a spring, shimmer, or spinner is active.",
        c.text_secondary,
        t.type_scale.small,
    );
    let b2 = text(
        arena,
        "Yes — the same Rust UI tree compiles to wasm32-unknown-unknown with WebGPU and WebGL2 fallback.",
        c.text_secondary,
        t.type_scale.small,
    );

    let faq = Accordion::new([
        AccordionItem::new(
            "How does live re-theming work?",
            app.accordion_open[0],
            ACT_ACCORDION_BASE,
        )
        .body(b0),
        AccordionItem::new(
            "Why 0% idle CPU at 120 FPS?",
            app.accordion_open[1],
            ACT_ACCORDION_BASE + 1,
        )
        .body(b1),
        AccordionItem::new(
            "Can this compile to WebAssembly?",
            app.accordion_open[2],
            ACT_ACCORDION_BASE + 2,
        )
        .body(b2),
    ])
    .build(arena, t);

    ui!(arena, t =>
        Card(
            "Developer Snippet & Runbook",
            subtitle: "Monospace CodeBlock + collapsible Accordion",
            width: 450.0,
            children: [code, faq],
        )
    )
}
