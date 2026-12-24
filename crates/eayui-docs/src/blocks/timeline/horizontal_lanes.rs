//! Subgroups 4 & 5: Horizontal axes (`129..=134`) + Lanes and plans (`135..=140`).

use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, Checkbox,
    ControlSize, Icon, IconKind, ProgressBar, ui,
};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, UiArena, auto_set_action, auto_step_action, auto_toggle_action,
};

const STAGES: [(&str, &str, &str); 5] = [
    ("Plan", "RFC approved & scope locked", "Day 1"),
    ("Build", "GPU shaders & Rust components compiled", "Day 4"),
    (
        "Verify",
        "Clippy, unit tests & 600 LOC audit passed",
        "Day 7",
    ),
    ("Canary", "25% edge traffic on WebGPU + WebGL2", "Day 9"),
    ("Launch", "100% GA rollout with zero regressions", "Day 12"),
];

/// Renders Horizontal Axes (`129..=134`) and Lanes & Plans (`135..=140`).
pub(super) fn render_horizontal_or_lane(
    app: &DocsApp,
    arena: &mut UiArena,
    index: usize,
    max_w: f32,
    order: usize,
) -> NodeId {
    let entry = super::find_entry(index);
    let body = if index <= 134 {
        render_horizontal_body(arena, &app.theme, index)
    } else {
        render_lanes_body(arena, &app.theme, index)
    };
    app.block_card(arena, index, entry.slug, entry.title, body, max_w, order)
}

fn render_horizontal_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let key = 0x711E_0400u64 + index as u64;
    let active = arena.auto_int(key, 2, 0, (STAGES.len() - 1) as i64) as usize;
    let ratio = (active as f32) / ((STAGES.len() - 1) as f32);
    let anim_ratio = arena.animate_spring(key ^ 0x5050, ratio).clamp(0.0, 1.0);

    let (stage_name, stage_desc, stage_day) = STAGES[active];

    let pct_lbl = format!("{}% complete", (anim_ratio * 100.0).round() as u32);

    ui!(arena, t =>
        Column(
            w_full,
            gap: 12.0,
            p: 16.0,
            children: [
                Row(
                    w_full,
                    gap: 6.0,
                    children: [
                        // Horizontal nodes & connectors across the axis.
                        for (i, (name, _, day)) in STAGES.iter().enumerate() {
                            let done = i < active;
                            let cur = i == active;
                            Column(
                                grow: 1.0,
                                basis_0,
                                items_center,
                                gap: 6.0,
                                p: 8.0,
                                rounded: t.radius.md,
                                bg: if cur {
                                    c.elevated
                                } else {
                                    eayui_core::Rgba::rgba8(0, 0, 0, 0)
                                },
                                hover_bg: c.elevated.with_alpha(0.6),
                                cursor: CursorStyle::Pointer,
                                on_click: eayui_core::Action::from_id(auto_set_action(key, i as u16)),
                                children: [
                                    match index {
                                        // Milestone Bar (133) / Compact Scrubber (134)
                                        133 | 134 => Container(
                                            w: if cur { 16.0 } else { 10.0 },
                                            h: if index == 134 { 18.0 } else { 10.0 },
                                            rounded: 99.0,
                                            bg: if cur || done {
                                                c.accent
                                            } else {
                                                c.border_strong
                                            },
                                        ),
                                        // Release Pipeline (130) with icon check
                                        130 => Row(
                                            w: 28.0,
                                            h: 28.0,
                                            items_center,
                                            justify_center,
                                            rounded: 99.0,
                                            bg: if cur {
                                                c.accent
                                            } else if done {
                                                c.success.with_alpha(0.2)
                                            } else {
                                                c.elevated
                                            },
                                            border: (
                                                1.5,
                                                if cur {
                                                    c.accent
                                                } else if done {
                                                    c.success
                                                } else {
                                                    c.border_strong
                                                },
                                            ),
                                            child: Icon(
                                                if done {
                                                    IconKind::Check
                                                } else {
                                                    IconKind::CircleDot
                                                },
                                                size: 13.0,
                                                color: if cur {
                                                    c.on_accent
                                                } else if done {
                                                    c.success
                                                } else {
                                                    c.text_muted
                                                },
                                            ),
                                        ),
                                        // Stepper / Era Track / Progress Rail
                                        _ => Row(
                                            w: 26.0,
                                            h: 26.0,
                                            items_center,
                                            justify_center,
                                            rounded: 99.0,
                                            bg: if cur {
                                                c.accent
                                            } else if done {
                                                c.accent.with_alpha(0.18)
                                            } else {
                                                c.surface
                                            },
                                            border: (
                                                1.5,
                                                if cur || done {
                                                    c.accent
                                                } else {
                                                    c.border_strong
                                                },
                                            ),
                                            child: Text(
                                                format!("{}", i + 1),
                                                color: if cur {
                                                    c.on_accent
                                                } else if done {
                                                    c.accent
                                                } else {
                                                    c.text_muted
                                                },
                                                size: 11.0,
                                                weight: SemiBold,
                                            ),
                                        ),
                                    }
                                    Text(
                                        *name,
                                        color: if cur { c.text } else { c.text_secondary },
                                        size: 12.0,
                                        weight: SemiBold,
                                    ),
                                    Text(*day, color: c.text_muted, size: 10.5, family: Mono),
                                ],
                            )
                        }
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        Container(grow: 1.0, child: ProgressBar(360.0, anim_ratio)),
                        Text(pct_lbl, color: c.accent, size: 11.5, family: Mono),
                    ],
                ),
                AnimatedSwitcher(
                    key ^ 0x1111,
                    active as u64 + 1,
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        p: 14.0,
                        rounded: t.radius.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        children: [
                            Column(
                                gap: 4.0,
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            Text(
                                                stage_name,
                                                color: c.text,
                                                size: 14.0,
                                                weight: SemiBold,
                                            ),
                                            Badge(stage_day, tone: BadgeTone::Accent),
                                        ],
                                    ),
                                    Text(stage_desc, color: c.text_muted, size: 12.0),
                                ],
                            ),
                            Row(
                                gap: 6.0,
                                children: [
                                    Button(
                                        "Prev",
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Outline,
                                        on_click: eayui_core::Action::from_id(auto_step_action(key, -1)),
                                    ),
                                    Button(
                                        "Next",
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Primary,
                                        on_click: eayui_core::Action::from_id(auto_step_action(key, 1)),
                                    ),
                                ],
                            ),
                        ],
                    ),
                    preset: AnimatePreset::Fade,
                    motion: t.motion,
                ),
            ],
        )
    )
}

fn render_lanes_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let key = 0x711E_0500u64 + index as u64;

    // 140 Launch Checklist — interactive checkable timeline lanes with live readiness meter.
    if index == 140 {
        let checks = [
            ("WASM bundle verified under 2.5MB gzip", "Core Engine", true),
            (
                "Light & Dark monochrome themes audited",
                "Design System",
                true,
            ),
            ("Reduced-motion & slow-mo parity verified", "Motion", false),
            ("Production edge cache invalidated", "Cloud Ops", false),
        ];
        let mut done_count = 0usize;
        let rows: Vec<NodeId> = checks
            .iter()
            .enumerate()
            .map(|(i, (lbl, team, init))| {
                let ck = key ^ ((i as u64 + 1) << 4);
                let checked = arena.auto_bool(ck, *init);
                if checked {
                    done_count += 1;
                }
                ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        p: 11.0,
                        rounded: t.radius.md,
                        bg: if checked { c.elevated } else { c.surface },
                        border: (1.0, if checked { c.success.with_alpha(0.45) } else { c.border }),
                        children: [
                            Checkbox(
                                eayui_components::CheckboxState::from_bool(checked),
                                label: *lbl,
                                on_click: eayui_core::Action::from_id(auto_toggle_action(ck)),
                            ),
                            Badge(
                                *team,
                                tone: if checked { BadgeTone::Success } else { BadgeTone::Neutral },
                            ),
                        ],
                    )
                )
            })
            .collect();
        let ratio = done_count as f32 / checks.len() as f32;
        return ui!(arena, t =>
            Column(
                w_full,
                gap: 10.0,
                p: 16.0,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text(
                                format!("Launch Readiness · {}/{}", done_count, checks.len()),
                                color: c.text,
                                size: 13.5,
                                weight: SemiBold,
                            ),
                            ProgressBar(180.0, ratio),
                        ],
                    ),
                    Column(w_full, gap: 8.0, children: [..rows]),
                ],
            )
        );
    }

    // Swimlane / Gantt / Sprint / Product Quarters / Dependency Track (135..=139).
    let filter = arena.auto_int(key, 0, 0, 3) as usize;
    let lanes = [
        (
            "Core Engine",
            "WGPU Shader & Taffy Layout",
            0.05_f32,
            0.55_f32,
            c.accent,
            "W1–W3",
        ),
        (
            "Design System",
            "Tokens, Icons & 3D Mockups",
            0.22_f32,
            0.50_f32,
            c.info,
            "W2–W4",
        ),
        (
            "Cloud & WASM",
            "Edge Cache & Telemetry",
            0.48_f32,
            0.46_f32,
            c.success,
            "W4–W6",
        ),
    ];

    ui!(arena, t =>
        Column(
            w_full,
            gap: 10.0,
            p: 16.0,
            children: [
                Row(
                    wrap,
                    gap: 4.0,
                    p: 3.0,
                    rounded: t.radius.md,
                    bg: c.elevated,
                    border: (1.0, c.border),
                    children: [
                        for (i, lbl) in ["All Lanes", "Core Engine", "Design System", "Cloud & WASM"]
                            .iter()
                            .enumerate()
                        {
                            Button(
                                *lbl,
                                size: ControlSize::Sm,
                                variant: if i == filter {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Ghost
                                },
                                on_click: eayui_core::Action::from_id(auto_set_action(key, i as u16)),
                            )
                        }
                    ],
                ),
                Column(
                    w_full,
                    gap: 8.0,
                    children: [
                        for (_, (team, task, start_frac, width_frac, col, span)) in lanes
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| filter == 0 || filter == i + 1)
                        {
                            let lead_w = (start_frac * 260.0).max(4.0);
                            let bar_w = (width_frac * 260.0).max(72.0);
                            Row(
                                wrap,
                                w_full,
                                items_center,
                                gap: 12.0,
                                p: 12.0,
                                rounded: t.radius.md,
                                bg: c.surface,
                                border: (1.0, c.border),
                                children: [
                                    Column(
                                        w: 128.0,
                                        shrink_0,
                                        gap: 2.0,
                                        children: [
                                            Text(
                                                *team,
                                                color: c.text,
                                                size: 12.5,
                                                weight: SemiBold,
                                            ),
                                            Text(
                                                *span,
                                                color: c.text_muted,
                                                size: 10.5,
                                                family: Mono,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        grow: 1.0,
                                        min_w: 220.0,
                                        h: 30.0,
                                        items_center,
                                        px: 4.0,
                                        rounded: t.radius.sm,
                                        bg: c.elevated,
                                        children: [
                                            Container(w: lead_w, h: 1.0),
                                            Row(
                                                w: bar_w,
                                                h: 22.0,
                                                items_center,
                                                px: 8.0,
                                                rounded: 6.0,
                                                bg: col.with_alpha(0.24),
                                                border: (1.0, *col),
                                                child: Text(
                                                    *task,
                                                    color: c.text,
                                                    size: 11.0,
                                                    weight: SemiBold,
                                                ),
                                            ),
                                        ],
                                    ),
                                ],
                            )
                        }
                    ],
                ),
            ],
        )
    )
}
