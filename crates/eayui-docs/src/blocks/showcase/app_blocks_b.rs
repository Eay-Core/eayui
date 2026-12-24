//! Application showcase blocks:
//! - `Calendar`:    `calendar-agenda` (#56)
//! - `Chat`:        `chat-support` (#57)
//! - `EmptyState`:  `empty-project` (#59), `empty-search` (#60)

use super::{act_tab, act_toggle, is_on, tab};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui,
};
use eayui_core::{CursorStyle, NodeId, UiArena};

impl DocsApp {
    /// #56 `calendar-agenda` — Interactive weekly day-strip agenda with RSVP status toggles.
    pub(super) fn render_sc_calendar_agenda(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 56, max_w);
        let day = tab(arena, 56) % 5;

        const DAYS: [(&str, &str); 5] = [
            ("Mon 14", "3 events"),
            ("Tue 15", "2 events"),
            ("Wed 16", "4 events"),
            ("Thu 17", "2 events"),
            ("Fri 18", "3 events"),
        ];

        let events: [(&str, &str, &str, u8); 3] = match day {
            0 => [
                (
                    "09:30 – 10:15",
                    "WGSL Glass Shader Sync",
                    "Core Graphics · Room A",
                    0,
                ),
                (
                    "13:00 – 13:45",
                    "Design Token Review",
                    "Tamsin + Mina · Meet",
                    1,
                ),
                (
                    "16:00 – 16:30",
                    "v0.18 Release Triage",
                    "Platform Engineering",
                    2,
                ),
            ],
            1 => [
                (
                    "10:00 – 11:00",
                    "WASM Bundle Size Audit",
                    "Perf Working Group",
                    0,
                ),
                (
                    "14:30 – 15:15",
                    "Sidebar Icon Rail Walkthrough",
                    "Docs & Blocks Team",
                    1,
                ),
                (
                    "17:00 – 17:30",
                    "Community Office Hours",
                    "Discord Stage",
                    2,
                ),
            ],
            _ => [
                (
                    "09:00 – 09:45",
                    "Layout Engine Profiling",
                    "Taffy Integration",
                    0,
                ),
                (
                    "11:30 – 12:15",
                    "Customer Feedback Synthesis",
                    "Enterprise Accounts",
                    1,
                ),
                (
                    "15:00 – 16:00",
                    "Sprint Demo & Show-and-Tell",
                    "All Hands",
                    2,
                ),
            ],
        };

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        items_center,
                        children: [
                            Text(
                                "December 2026 · Team Schedule",
                                color: c.text,
                                size: 16.0,
                                weight: SemiBold,
                            ),
                            Badge("UTC+7", tone: BadgeTone::Neutral),
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        gap: 8.0,
                        children: [
                            for (i, &(label, count)) in DAYS.iter().enumerate() {
                                let active = day == i;
                                let act_t = arena.animate_spring(
                                    0xA56_0000 + i as u64,
                                    if active { 1.0 } else { 0.0 },
                                );
                                Column(
                                    grow: 1.0,
                                    basis: 0.0,
                                    min_w: 90.0,
                                    items_center,
                                    gap: 3.0,
                                    py: 9.0,
                                    px: 8.0,
                                    rounded: t.radius.md,
                                    bg: c.surface.lerp(c.accent, act_t),
                                    border: (1.0, c.border.lerp(c.accent, act_t)),
                                    hover_bg: if active { c.accent } else { c.hover },
                                    cursor: CursorStyle::Pointer,
                                    on_click: act_tab(56, i),
                                    children: [
                                        Text(
                                            label,
                                            color: if active { c.canvas } else { c.text },
                                            size: 12.0,
                                            weight: SemiBold,
                                        ),
                                        Text(
                                            count,
                                            color: if active { c.canvas } else { c.text_muted },
                                            size: 10.5,
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                    {
                        {
                            let rows = ui!(arena, t =>
                                Column(
                                    w_full,
                                    gap: 8.0,
                                    children: [
                                        for &(time, title, loc, bit) in events.iter() {
                                            let attending = is_on(arena, 56, bit);
                                            Row(
                                                wrap,
                                                w_full,
                                                items_center,
                                                justify_between,
                                                gap: 10.0,
                                                px: 14.0,
                                                py: 11.0,
                                                rounded: t.radius.md,
                                                bg: c.surface,
                                                border: (1.0, c.border),
                                                children: [
                                                    Row(
                                                        items_center,
                                                        gap: 12.0,
                                                        children: [
                                                            Text(
                                                                time,
                                                                color: c.accent,
                                                                size: 11.0,
                                                                family: Mono,
                                                            ),
                                                            Column(
                                                                gap: 2.0,
                                                                children: [
                                                                    Text(
                                                                        title,
                                                                        color: c.text,
                                                                        size: 13.0,
                                                                        weight: SemiBold,
                                                                    ),
                                                                    Text(
                                                                        loc,
                                                                        color: c.text_muted,
                                                                        size: 11.0,
                                                                    ),
                                                                ],
                                                            ),
                                                        ],
                                                    ),
                                                    Button(
                                                        if attending {
                                                            "Attending"
                                                        } else {
                                                            "RSVP Yes"
                                                        },
                                                        variant: if attending {
                                                            ButtonVariant::Primary
                                                        } else {
                                                            ButtonVariant::Outline
                                                        },
                                                        size: ControlSize::Sm,
                                                        on_click: act_toggle(56, bit),
                                                    ),
                                                ],
                                            )
                                        }
                                    ],
                                )
                            );
                            ui!(arena, t =>
                                AnimatedSwitcher(
                                    0xA56_0100,
                                    day as u64,
                                    rows,
                                    preset: AnimatePreset::SlideUp,
                                    distance: 8.0,
                                    motion: t.motion,
                                )
                            )
                        }
                    },
                ],
            )
        );

        self.sc_wrap(
            arena,
            56,
            "calendar-agenda",
            "Weekly Agenda Schedule",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #57 `chat-support` — Split customer support inbox with conversation selector & quick resolve.
    pub(super) fn render_sc_chat_support(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 57, max_w);
        let thread = tab(arena, 57) % 3;
        let resolved = is_on(arena, 57, thread as u8);

        const THREADS: [(&str, &str, &str, &str); 3] = [
            (
                "Nadia Kusuma",
                "WebGPU fallback on Safari 18",
                "Hi team — does eayui fall back cleanly when WebGPU is disabled?",
                "Yes! eayui detects adapter support at boot and falls back to WebGL2 with identical Taffy layout.",
            ),
            (
                "Daniel Park",
                "Custom EayTheme accent tokens",
                "Can we load brand hex tokens dynamically from our org settings API?",
                "Construct an EayTheme with your ColorTokens overrides and swap self.theme on the next frame.",
            ),
            (
                "Sora Sato",
                "Liquid Glass blur budget on M1",
                "What is the GPU cost of 6 concurrent LiquidGlass panels at 120Hz?",
                "Around 0.35 ms total on Apple Silicon thanks to shared backdrop capture and instanced SDF edges.",
            ),
        ];

        let list: Vec<NodeId> = THREADS
            .iter()
            .enumerate()
            .map(|(i, &(sender, subj, _, _))| {
                let active = thread == i;
                let done = is_on(arena, 57, i as u8);
                ui!(arena, t =>
                    Column(
                        w_full,
                        gap: 3.0,
                        px: 11.0,
                        py: 9.5,
                        rounded: t.radius.md,
                        bg: if active { c.elevated } else { c.surface },
                        border: (1.0, if active { c.accent } else { c.border }),
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: act_tab(57, i),
                        children: [
                            Row(
                                w_full,
                                justify_between,
                                items_center,
                                children: [
                                    Text(sender, color: c.text, size: 12.5, weight: SemiBold),
                                    Badge(
                                        if done { "Resolved" } else { "Open" },
                                        tone: if done {
                                            BadgeTone::Success
                                        } else {
                                            BadgeTone::Accent
                                        },
                                    ),
                                ],
                            ),
                            Text(subj, color: c.text_muted, size: 11.0),
                        ],
                    )
                )
            })
            .collect();

        let (sender, subj, question, reply) = THREADS[thread];

        let body = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                gap: 12.0,
                p: 18.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Column(grow: 1.0, basis: 0.0, min_w: 210.0, gap: 8.0, children: [..list]),
                    AnimatedSwitcher(
                        0xA57_0100,
                        thread as u64,
                        Column(
                            grow: 1.4,
                            basis: 0.0,
                            min_w: 260.0,
                            gap: 12.0,
                            p: 16.0,
                            rounded: t.radius.md,
                            bg: c.surface,
                            border: (1.0, c.border),
                            children: [
                                Row(
                                    wrap,
                                    w_full,
                                    justify_between,
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Column(
                                            gap: 2.0,
                                            children: [
                                                Text(
                                                    subj,
                                                    color: c.text,
                                                    size: 14.5,
                                                    weight: SemiBold,
                                                ),
                                                Text(
                                                    format!("From {sender} · Priority SLA"),
                                                    color: c.text_muted,
                                                    size: 11.0,
                                                ),
                                            ],
                                        ),
                                        Button(
                                            if resolved {
                                                "Reopen Ticket"
                                            } else {
                                                "Mark Resolved"
                                            },
                                            variant: if resolved {
                                                ButtonVariant::Outline
                                            } else {
                                                ButtonVariant::Primary
                                            },
                                            size: ControlSize::Sm,
                                            on_click: act_toggle(57, thread as u8),
                                        ),
                                    ],
                                ),
                                Column(
                                    gap: 4.0,
                                    p: 12.0,
                                    rounded: t.radius.md,
                                    bg: c.canvas,
                                    border: (1.0, c.border),
                                    children: [
                                        Text(
                                            sender,
                                            color: c.text_secondary,
                                            size: 11.0,
                                            weight: Medium,
                                        ),
                                        Text(question, color: c.text, size: 12.5),
                                    ],
                                ),
                                Column(
                                    gap: 4.0,
                                    p: 12.0,
                                    rounded: t.radius.md,
                                    bg: c.elevated,
                                    border: (1.0, c.border_strong),
                                    children: [
                                        Text(
                                            "Support Engineer · Suggested Reply",
                                            color: c.accent,
                                            size: 11.0,
                                            weight: Medium,
                                        ),
                                        Text(reply, color: c.text, size: 12.5),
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
            57,
            "chat-support",
            "Support Inbox Split",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
