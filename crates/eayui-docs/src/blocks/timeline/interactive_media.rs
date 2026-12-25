//! Subgroups 6 & 7: Nested & interactive lists (`141..=147`) + Media & data (`148..=155`).

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Checkbox, ControlSize, Icon, IconKind, ProgressBar, ui,
};
use eayui_core::{
    CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena, auto_set_action, auto_toggle_action,
};

/// Renders Nested & Interactive Lists (`141..=147`) and Media & Data (`148..=155`).
pub(super) fn render_interactive_or_media(
    app: &DocsApp,
    arena: &mut UiArena,
    index: usize,
    max_w: f32,
    order: usize,
) -> NodeId {
    let entry = super::find_entry(index);
    let body = if index <= 147 {
        render_nested_body(arena, &app.theme, index)
    } else {
        render_media_body(arena, &app.theme, index)
    };
    app.block_card(arena, index, entry.slug, entry.title, body, max_w, order)
}

fn render_nested_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let base_key = 0x711E_0600u64 + ((index as u64) << 4);

    // 142 Filterable Activity — instant facet filtering
    if index == 142 {
        let filter = arena.auto_int(base_key, 0, 0, 3) as usize;
        let cats = ["All", "Deploys", "Security", "Billing"];
        let events = [
            (1, "v0.52.3 promoted to edge", "2m ago", BadgeTone::Success),
            (
                2,
                "SSO SAML certificate rotated",
                "18m ago",
                BadgeTone::Warning,
            ),
            (
                3,
                "Enterprise seat invoice settled",
                "1h ago",
                BadgeTone::Info,
            ),
            (
                1,
                "WebGL2 fallback benchmarked",
                "3h ago",
                BadgeTone::Accent,
            ),
        ];
        return ui!(arena, t =>
            Column(
                w_full,
                gap: 10.0,
                p: 16.0,
                children: [
                    Row(
                        wrap,
                        gap: 4.0,
                        children: [
                            for (i, lbl) in cats.iter().enumerate() {
                                Button(
                                    *lbl,
                                    size: ControlSize::Sm,
                                    variant: if i == filter {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    on_click: eayui_core::Action::from_id(auto_set_action(
                                        base_key, i as u16,
                                    )),
                                )
                            }
                        ],
                    ),
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            for (cat, title, when, tone) in events
                                .iter()
                                .filter(|(cat, _, _, _)| filter == 0 || filter == *cat)
                            {
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    p: 11.0,
                                    rounded: t.radius.md,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [
                                        Row(
                                            items_center,
                                            gap: 8.0,
                                            children: [
                                                Container(
                                                    w: 8.0,
                                                    h: 8.0,
                                                    rounded: 99.0,
                                                    bg: c.accent,
                                                ),
                                                Text(
                                                    *title,
                                                    color: c.text,
                                                    size: 12.5,
                                                    weight: SemiBold,
                                                ),
                                                Badge(cats[*cat], tone: *tone),
                                            ],
                                        ),
                                        Text(*when, color: c.text_muted, size: 11.0, family: Mono),
                                    ],
                                )
                            }
                        ],
                    ),
                ],
            )
        );
    }

    // 143 Checkable Runbook — interactive operational checklist timeline
    if index == 143 {
        let steps = [
            ("Drain canary region eu-west-1", true),
            ("Verify zero shader validation errors", true),
            ("Promote WASM bundle cache key", false),
            ("Post release summary to #eng-ship", false),
        ];
        let mut done = 0usize;
        let rows: Vec<NodeId> = steps
            .iter()
            .enumerate()
            .map(|(i, (lbl, init))| {
                let k = base_key + i as u64 + 1;
                let checked = arena.auto_bool(k, *init);
                if checked {
                    done += 1;
                }
                ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        p: 10.0,
                        rounded: t.radius.md,
                        bg: if checked { c.elevated } else { c.surface },
                        border: (1.0, if checked { c.success.with_alpha(0.45) } else { c.border }),
                        children: [
                            Checkbox(
                                eayui_components::CheckboxState::from_bool(checked),
                                label: *lbl,
                                on_click: eayui_core::Action::from_id(auto_toggle_action(k)),
                            ),
                            Badge(
                                if checked { "Done" } else { "Pending" },
                                tone: if checked { BadgeTone::Success } else { BadgeTone::Neutral },
                            ),
                        ],
                    )
                )
            })
            .collect();
        return ui!(arena, t =>
            Column(
                w_full,
                gap: 10.0,
                p: 16.0,
                children: [
                    ProgressBar(320.0, done as f32 / steps.len() as f32),
                    Column(w_full, gap: 6.0, children: [..rows]),
                ],
            )
        );
    }

    // 141 Expandable Threads / 144 Commented / 145 Grouped / 146 Phases / 147 Diff Feed
    let groups = [
        (
            "Phase 1 · Shader Instancing",
            "3 sub-events · 14:10",
            "• Batched SDF quads into single draw call\n• Reduced WebGL2 uniform uploads by 62%\n• Verified 120Hz frame pacing",
            true,
        ),
        (
            "Phase 2 · Theme & Motion Tokens",
            "2 sub-events · 15:25",
            "• Added 1× / 0.25× / Off global motion scale\n• Unified collapsible_box spring stiffness",
            false,
        ),
        (
            "Phase 3 · Edge Rollout & QA",
            "4 sub-events · 16:40",
            "• Verified all 70 Timeline blocks <= 600 LOC\n• Signed off WCAG monochrome contrast",
            false,
        ),
    ];

    ui!(arena, t =>
        Column(
            w_full,
            gap: 8.0,
            p: 16.0,
            children: [
                for (i, (title, meta, detail, init_open)) in groups.iter().enumerate() {
                    let k = base_key + i as u64 + 1;
                    let open = arena.auto_bool(k, *init_open);
                    Column(
                        w_full,
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                p: 11.0,
                                rounded: t.radius.md,
                                bg: if open { c.elevated } else { c.surface },
                                border: (
                                    1.0,
                                    if open {
                                        c.accent.with_alpha(0.5)
                                    } else {
                                        c.border
                                    },
                                ),
                                hover_bg: c.elevated,
                                cursor: CursorStyle::Pointer,
                                on_click: eayui_core::Action::from_id(auto_toggle_action(k)),
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            Icon(
                                                if open {
                                                    IconKind::ChevronDown
                                                } else {
                                                    IconKind::ChevronRight
                                                },
                                                size: 13.0,
                                                color: if open { c.accent } else { c.text_muted },
                                            ),
                                            Text(
                                                *title,
                                                color: c.text,
                                                size: 13.0,
                                                weight: SemiBold,
                                            ),
                                        ],
                                    ),
                                    Text(*meta, color: c.text_muted, size: 11.0, family: Mono),
                                ],
                            ),
                            if let Some(drawer) =
                                arena.collapsible_box(k ^ 0xC011_0000, open, |arena| ui!(arena, t =>
                                    Column(
                                        w_full,
                                        mt: 6.0,
                                        ml: 14.0,
                                        pl: 12.0,
                                        py: 8.0,
                                        border_left: (2.0, c.accent.with_alpha(0.55)),
                                        child: Text(*detail, color: c.text_secondary, size: 12.0),
                                    )
                                ))
                            {
                                drawer
                            }
                        ],
                    )
                }
            ],
        )
    )
}

fn render_media_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let key = 0x711E_0700u64 + ((index as u64) << 4);
    let active = arena.auto_int(key, 0, 0, 2) as usize;
    let playing = arena.auto_bool(key + 8, true);

    let items = [
        (
            "00:00 · v0.52",
            "GPU Optical Liquid Glass",
            "Real-time background refraction & chromatic rim lighting.",
            "1.4ms GPU",
            [c.accent, c.info],
            0.32_f32,
        ),
        (
            "02:18 · v0.53",
            "3D Hardware Device Mockups",
            "Extruded titanium frames with spring-damped pointer parallax.",
            "120 FPS",
            [c.info, c.success],
            0.66_f32,
        ),
        (
            "05:40 · v0.54",
            "Timeline Block Collection",
            "70 modular pure-Rust timeline blocks across 9 subgroups.",
            "+70 blocks",
            [c.warning, c.accent],
            0.94_f32,
        ),
    ];
    ui!(arena, t =>
        Column(
            w_full,
            gap: 10.0,
            p: 16.0,
            children: [
                if matches!(index, 151 | 152) {
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        p: 10.0,
                        rounded: t.radius.md,
                        bg: c.elevated,
                        border: (1.0, c.border),
                        children: [
                            Text(items[active].1, color: c.text, size: 12.5, weight: SemiBold),
                            Button(
                                if playing { "Pause" } else { "Play" },
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Primary,
                                on_click: eayui_core::Action::from_id(auto_toggle_action(key + 8)),
                            ),
                        ],
                    )
                }
                Column(
                    w_full,
                    gap: 8.0,
                    children: [
                        for (i, (stamp, title, desc, metric, grad, pct)) in items.iter().enumerate() {
                            let is_cur = i == active;
                            Row(
                                w_full,
                                items_center,
                                gap: 12.0,
                                p: 12.0,
                                rounded: t.radius.md,
                                bg: if is_cur { c.elevated } else { c.surface },
                                border: (1.0, if is_cur { c.accent } else { c.border }),
                                hover_bg: c.elevated,
                                cursor: CursorStyle::Pointer,
                                on_click: eayui_core::Action::from_id(auto_set_action(key, i as u16)),
                                children: [
                                    Row(
                                        w: 96.0,
                                        h: 58.0,
                                        shrink_0,
                                        items_center,
                                        justify_center,
                                        rounded: t.radius.md,
                                        bg_gradient: Gradient::linear_stops(135.0, grad),
                                        child: Icon(
                                            match index {
                                                151 => IconKind::Play,
                                                152 => IconKind::AudioWaveform,
                                                150 | 155 => IconKind::ChartSpline,
                                                _ => IconKind::Sparkles,
                                            },
                                            size: 20.0,
                                            color: Rgba::hex(0xFFFFFF),
                                        ),
                                    ),
                                    Column(
                                        grow: 1.0,
                                        min_w: 0.0,
                                        gap: 4.0,
                                        children: [
                                            Row(
                                                w_full,
                                                items_center,
                                                justify_between,
                                                children: [
                                                    Text(
                                                        *stamp,
                                                        color: c.accent,
                                                        size: 11.0,
                                                        family: Mono,
                                                    ),
                                                    Badge(*metric, tone: BadgeTone::Accent),
                                                ],
                                            ),
                                            Text(
                                                *title,
                                                color: c.text,
                                                size: 13.0,
                                                weight: SemiBold,
                                            ),
                                            Text(*desc, color: c.text_muted, size: 11.5),
                                            ProgressBar(180.0, *pct),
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
