//! Subgroups 4 & 5: Horizontal axes (`129..=134`) + Lanes and plans (`135..=140`).

use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, Checkbox,
    ControlSize, Icon, IconKind, ProgressBar,
};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, UiArena, auto_set_action, auto_step_action, auto_toggle_action,
    div, text, text_mono, text_semibold,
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

fn render_horizontal_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let key = 0x711E_0400u64 + index as u64;
    let active = arena.auto_int(key, 2, 0, (STAGES.len() - 1) as i64) as usize;
    let ratio = (active as f32) / ((STAGES.len() - 1) as f32);
    let anim_ratio = arena.animate_spring(key ^ 0x5050, ratio).clamp(0.0, 1.0);

    // Horizontal nodes & connectors across the axis.
    let nodes: Vec<NodeId> = STAGES
        .iter()
        .enumerate()
        .map(|(i, (name, _, day))| {
            let done = i < active;
            let cur = i == active;
            let dot = match index {
                // Milestone Bar (133) / Compact Scrubber (134)
                133 | 134 => div()
                    .w(if cur { 16.0 } else { 10.0 })
                    .h(if index == 134 { 18.0 } else { 10.0 })
                    .rounded(99.0)
                    .bg(if cur || done {
                        c.accent
                    } else {
                        c.border_strong
                    })
                    .build(arena),
                // Release Pipeline (130) with icon check
                130 => div()
                    .row()
                    .w(28.0)
                    .h(28.0)
                    .items_center()
                    .justify_center()
                    .rounded(99.0)
                    .bg(if cur {
                        c.accent
                    } else if done {
                        c.success.with_alpha(0.2)
                    } else {
                        c.elevated
                    })
                    .border(
                        1.5,
                        if cur {
                            c.accent
                        } else if done {
                            c.success
                        } else {
                            c.border_strong
                        },
                    )
                    .child(
                        Icon::new(if done {
                            IconKind::Check
                        } else {
                            IconKind::CircleDot
                        })
                        .size(13.0)
                        .color(if cur {
                            c.on_accent
                        } else if done {
                            c.success
                        } else {
                            c.text_muted
                        })
                        .build(arena, t),
                    )
                    .build(arena),
                // Stepper / Era Track / Progress Rail
                _ => div()
                    .row()
                    .w(26.0)
                    .h(26.0)
                    .items_center()
                    .justify_center()
                    .rounded(99.0)
                    .bg(if cur {
                        c.accent
                    } else if done {
                        c.accent.with_alpha(0.18)
                    } else {
                        c.surface
                    })
                    .border(
                        1.5,
                        if cur || done {
                            c.accent
                        } else {
                            c.border_strong
                        },
                    )
                    .child(text_semibold(
                        arena,
                        format!("{}", i + 1),
                        if cur {
                            c.on_accent
                        } else if done {
                            c.accent
                        } else {
                            c.text_muted
                        },
                        11.0,
                    ))
                    .build(arena),
            };

            div()
                .col()
                .grow(1.0)
                .basis_0()
                .items_center()
                .gap(6.0)
                .p(8.0)
                .rounded(t.radius.md)
                .bg(if cur {
                    c.elevated
                } else {
                    eayui_core::Rgba::rgba8(0, 0, 0, 0)
                })
                .hover_bg(c.elevated.with_alpha(0.6))
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(auto_set_action(key, i as u16)))
                .children([
                    dot,
                    text_semibold(
                        arena,
                        *name,
                        if cur { c.text } else { c.text_secondary },
                        12.0,
                    ),
                    text_mono(arena, *day, c.text_muted, 10.5),
                ])
                .build(arena)
        })
        .collect();

    let (stage_name, stage_desc, stage_day) = STAGES[active];
    let detail_card = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(12.0)
        .p(14.0)
        .rounded(t.radius.md)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([
            div()
                .col()
                .gap(4.0)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .children([
                            text_semibold(arena, stage_name, c.text, 14.0),
                            Badge::new(stage_day)
                                .tone(BadgeTone::Accent)
                                .build(arena, t),
                        ])
                        .build(arena),
                    text(arena, stage_desc, c.text_muted, 12.0),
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
                    Button::new("Next")
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Primary)
                        .on_click(eayui_core::Action::from_id(auto_step_action(key, 1)))
                        .build(arena, t),
                ])
                .build(arena),
        ])
        .build(arena);

    let switched = AnimatedSwitcher::new(key ^ 0x1111, active as u64 + 1, detail_card)
        .preset(AnimatePreset::Fade)
        .motion(t.motion)
        .build(arena);

    let pct_lbl = format!("{}% complete", (anim_ratio * 100.0).round() as u32);
    let progress_bar = div()
        .row()
        .w_full()
        .items_center()
        .gap(12.0)
        .children([
            div()
                .grow(1.0)
                .child(ProgressBar::new(360.0, anim_ratio).build(arena, t))
                .build(arena),
            text_mono(arena, pct_lbl, c.accent, 11.5),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .gap(12.0)
        .p(16.0)
        .children([
            div().row().w_full().gap(6.0).children(nodes).build(arena),
            progress_bar,
            switched,
        ])
        .build(arena)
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
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .p(11.0)
                    .rounded(t.radius.md)
                    .bg(if checked { c.elevated } else { c.surface })
                    .border(
                        1.0,
                        if checked {
                            c.success.with_alpha(0.45)
                        } else {
                            c.border
                        },
                    )
                    .children([
                        Checkbox::new(eayui_components::CheckboxState::from_bool(checked))
                            .label(*lbl)
                            .on_click(eayui_core::Action::from_id(auto_toggle_action(ck)))
                            .build(arena, t),
                        Badge::new(*team)
                            .tone(if checked {
                                BadgeTone::Success
                            } else {
                                BadgeTone::Neutral
                            })
                            .build(arena, t),
                    ])
                    .build(arena)
            })
            .collect();
        let ratio = done_count as f32 / checks.len() as f32;
        return div()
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
                        text_semibold(
                            arena,
                            format!("Launch Readiness · {}/{}", done_count, checks.len()),
                            c.text,
                            13.5,
                        ),
                        ProgressBar::new(180.0, ratio).build(arena, t),
                    ])
                    .build(arena),
                div().col().w_full().gap(8.0).children(rows).build(arena),
            ])
            .build(arena);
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

    let filter_btns: Vec<NodeId> = ["All Lanes", "Core Engine", "Design System", "Cloud & WASM"]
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

    let lane_rows: Vec<NodeId> = lanes
        .iter()
        .enumerate()
        .filter(|(i, _)| filter == 0 || filter == i + 1)
        .map(|(_, (team, task, start_frac, width_frac, col, span))| {
            let lead_w = (start_frac * 260.0).max(4.0);
            let bar_w = (width_frac * 260.0).max(72.0);
            div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .gap(12.0)
                .p(12.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    div()
                        .col()
                        .w(128.0)
                        .shrink_0()
                        .gap(2.0)
                        .children([
                            text_semibold(arena, *team, c.text, 12.5),
                            text_mono(arena, *span, c.text_muted, 10.5),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .grow(1.0)
                        .min_w(220.0)
                        .h(30.0)
                        .items_center()
                        .px(4.0)
                        .rounded(t.radius.sm)
                        .bg(c.elevated)
                        .children([
                            div().w(lead_w).h(1.0).build(arena),
                            div()
                                .row()
                                .w(bar_w)
                                .h(22.0)
                                .items_center()
                                .px(8.0)
                                .rounded(6.0)
                                .bg(col.with_alpha(0.24))
                                .border(1.0, *col)
                                .child(text_semibold(arena, *task, c.text, 11.0))
                                .build(arena),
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
                .wrap()
                .gap(4.0)
                .p(3.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(filter_btns)
                .build(arena),
            div()
                .col()
                .w_full()
                .gap(8.0)
                .children(lane_rows)
                .build(arena),
        ])
        .build(arena)
}
