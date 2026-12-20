//! Subgroups 6 & 7: Nested & interactive lists (`141..=147`) + Media & data (`148..=155`).

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Checkbox, ControlSize, Icon, IconKind, ProgressBar,
};
use eayui_core::{
    CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena, auto_set_action, auto_toggle_action,
    div, text, text_mono, text_semibold,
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

fn render_nested_body(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let base_key = 0x711E_0600u64 + ((index as u64) << 4);

    // 142 Filterable Activity — instant facet filtering
    if index == 142 {
        let filter = arena.auto_int(base_key, 0, 0, 3) as usize;
        let cats = ["All", "Deploys", "Security", "Billing"];
        let pills: Vec<NodeId> = cats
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
                    .on_click(eayui_core::Action::from_id(auto_set_action(
                        base_key, i as u16,
                    )))
                    .build(arena, t)
            })
            .collect();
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
        let rows: Vec<NodeId> = events
            .iter()
            .filter(|(cat, _, _, _)| filter == 0 || filter == *cat)
            .map(|(cat, title, when, tone)| {
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .p(11.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                div().w(8.0).h(8.0).rounded(99.0).bg(c.accent).build(arena),
                                text_semibold(arena, *title, c.text, 12.5),
                                Badge::new(cats[*cat]).tone(*tone).build(arena, t),
                            ])
                            .build(arena),
                        text_mono(arena, *when, c.text_muted, 11.0),
                    ])
                    .build(arena)
            })
            .collect();
        return div()
            .col()
            .w_full()
            .gap(10.0)
            .p(16.0)
            .children([
                div().row().wrap().gap(4.0).children(pills).build(arena),
                div().col().w_full().gap(6.0).children(rows).build(arena),
            ])
            .build(arena);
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
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .p(10.0)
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
                            .on_click(eayui_core::Action::from_id(auto_toggle_action(k)))
                            .build(arena, t),
                        Badge::new(if checked { "Done" } else { "Pending" })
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
        return div()
            .col()
            .w_full()
            .gap(10.0)
            .p(16.0)
            .children([
                ProgressBar::new(320.0, done as f32 / steps.len() as f32).build(arena, t),
                div().col().w_full().gap(6.0).children(rows).build(arena),
            ])
            .build(arena);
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

    let rows: Vec<NodeId> = groups
        .iter()
        .enumerate()
        .map(|(i, (title, meta, detail, init_open))| {
            let k = base_key + i as u64 + 1;
            let open = arena.auto_bool(k, *init_open);
            let chev = Icon::new(if open {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            })
            .size(13.0)
            .color(if open { c.accent } else { c.text_muted })
            .build(arena, t);

            let hdr = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .p(11.0)
                .rounded(t.radius.md)
                .bg(if open { c.elevated } else { c.surface })
                .border(
                    1.0,
                    if open {
                        c.accent.with_alpha(0.5)
                    } else {
                        c.border
                    },
                )
                .hover_bg(c.elevated)
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(auto_toggle_action(k)))
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .children([chev, text_semibold(arena, *title, c.text, 13.0)])
                        .build(arena),
                    text_mono(arena, *meta, c.text_muted, 11.0),
                ])
                .build(arena);

            let mut kids = vec![hdr];
            if let Some(drawer) = arena.collapsible_box(k ^ 0xC011_0000, open, |arena| {
                div()
                    .col()
                    .w_full()
                    .mt(6.0)
                    .ml(14.0)
                    .pl(12.0)
                    .py(8.0)
                    .border_left(2.0, c.accent.with_alpha(0.55))
                    .child(text(arena, *detail, c.text_secondary, 12.0))
                    .build(arena)
            }) {
                kids.push(drawer);
            }
            div().col().w_full().children(kids).build(arena)
        })
        .collect();

    div()
        .col()
        .w_full()
        .gap(8.0)
        .p(16.0)
        .children(rows)
        .build(arena)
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

    let rows: Vec<NodeId> = items
        .iter()
        .enumerate()
        .map(|(i, (stamp, title, desc, metric, grad, pct))| {
            let is_cur = i == active;
            let media_thumb = div()
                .row()
                .w(96.0)
                .h(58.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .bg_gradient(Gradient::linear_stops(135.0, grad))
                .child(
                    Icon::new(match index {
                        151 => IconKind::Play,
                        152 => IconKind::AudioWaveform,
                        150 | 155 => IconKind::ChartSpline,
                        _ => IconKind::Sparkles,
                    })
                    .size(20.0)
                    .color(Rgba::hex(0xFFFFFF))
                    .build(arena, t),
                )
                .build(arena);

            let right = div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .children([
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .children([
                            text_mono(arena, *stamp, c.accent, 11.0),
                            Badge::new(*metric).tone(BadgeTone::Accent).build(arena, t),
                        ])
                        .build(arena),
                    text_semibold(arena, *title, c.text, 13.0),
                    text(arena, *desc, c.text_muted, 11.5),
                    ProgressBar::new(180.0, *pct).build(arena, t),
                ])
                .build(arena);

            div()
                .row()
                .w_full()
                .items_center()
                .gap(12.0)
                .p(12.0)
                .rounded(t.radius.md)
                .bg(if is_cur { c.elevated } else { c.surface })
                .border(1.0, if is_cur { c.accent } else { c.border })
                .hover_bg(c.elevated)
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(auto_set_action(key, i as u16)))
                .children([media_thumb, right])
                .build(arena)
        })
        .collect();

    let mut kids = Vec::with_capacity(2);
    if matches!(index, 151 | 152) {
        kids.push(
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .p(10.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children([
                    text_semibold(arena, items[active].1, c.text, 12.5),
                    Button::new(if playing { "Pause" } else { "Play" })
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Primary)
                        .on_click(eayui_core::Action::from_id(auto_toggle_action(key + 8)))
                        .build(arena, t),
                ])
                .build(arena),
        );
    }
    kids.push(div().col().w_full().gap(8.0).children(rows).build(arena));
    div()
        .col()
        .w_full()
        .gap(10.0)
        .p(16.0)
        .children(kids)
        .build(arena)
}
