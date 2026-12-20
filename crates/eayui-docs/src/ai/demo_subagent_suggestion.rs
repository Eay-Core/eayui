//! Interactive demos and Rust code snippets for `Subagent` and `Suggestion`.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator, Spinner,
};
use eayui_core::{
    ActionId, Easing, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

// ---------------------------------------------------------------------------
// Subagent (idx == 15)
// ---------------------------------------------------------------------------

struct SubCall {
    tool: &'static str,
    target: &'static str,
    duration: &'static str,
    output: &'static str,
    threshold: f32,
}

const SUBAGENT_CALLS: [SubCall; 3] = [
    SubCall {
        tool: "grep_files",
        target: "CalendarHeatmap",
        duration: "0.4s",
        output: "Found 4 matches across calendar.rs, entries.rs, and detail.rs.",
        threshold: 0.28,
    },
    SubCall {
        tool: "read_file",
        target: "viz/calendar.rs:140-210",
        duration: "0.7s",
        output: "Horizontal scroll pan uses loop_phase(20.0) inside a .clip() viewport.",
        threshold: 0.62,
    },
    SubCall {
        tool: "summarize",
        target: "audit report",
        duration: "0.5s",
        output: "Verified zero layout overflow and smooth cosine ease-in-out pan curve.",
        threshold: 0.90,
    },
];

/// Code snippet displayed under the `Code` tab for `Subagent`.
pub(super) fn subagent_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Nested Subagent run card with replayable tool-call timeline\n\
         let prog = arena.animate_tween_from(run_key, 0.0, 1.0, 3.2, Easing::Linear);\n\
         let status = if prog < 0.92 { \"Running · 3 tools\" } else { \"Completed · 1.6s\" };\n\
         \n\
         if let Some(calls) = arena.collapsible_box(sub_key, open, |a| {\n\
             div().col().gap(4.0).children(call_rows).build(a)\n\
         }) { card_kids.push(calls); }",
    )
    .filename("subagent.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Subagent` demo with live tool-call timeline and expandable payloads.
pub(super) fn render_subagent(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let key = 0x50BA_6E00_0000 ^ st.subagent_gen;
    let prog = arena.animate_tween_from(key, 0.0, 1.0, 3.2, Easing::Linear);
    let running = prog < 0.92;
    let chev = if st.subagent_open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };

    let status_dot = if running {
        Spinner::new().size(13.0).color(c.accent).build(arena, t)
    } else {
        div()
            .row()
            .items_center()
            .justify_center()
            .w(15.0)
            .h(15.0)
            .rounded(8.0)
            .bg(c.success)
            .child(
                Icon::new(IconKind::Check)
                    .size(9.0)
                    .color(c.on_accent)
                    .build(arena, t),
            )
            .build(arena)
    };

    let badge = div()
        .px(7.0)
        .py(2.0)
        .rounded(t.radius.full)
        .bg(if running {
            c.accent.with_alpha(0.14)
        } else {
            c.success.with_alpha(0.14)
        })
        .child(text_mono(
            arena,
            if running {
                "running"
            } else {
                "3 calls · 1.6s"
            },
            if running { c.accent } else { c.success },
            10.0,
        ))
        .build(arena);

    let header = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(10.0)
        .hover_bg(c.hover)
        .on_click(crate::Msg::from(
            crate::page_msg::AiPageMsg::AiSubagentToggle,
        ))
        .children([
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    status_dot,
                    text_semibold(arena, "Explore Agent", c.text, t.type_scale.small),
                    text_mono(arena, "codebase_audit", c.text_muted, 10.5),
                ])
                .build(arena),
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    badge,
                    Icon::new(chev)
                        .size(11.0)
                        .color(c.text_muted)
                        .build(arena, t),
                ])
                .build(arena),
        ])
        .build(arena);

    let mut card_kids = vec![header];
    if let Some(body) = arena.collapsible_box(0x50BA_C011, st.subagent_open, |arena| {
        let mut rows = Vec::new();
        for (i, call) in SUBAGENT_CALLS.iter().enumerate() {
            let done = prog >= call.threshold;
            let prev_done = i == 0 || prog >= SUBAGENT_CALLS[i - 1].threshold;
            let active = !done && prev_done;
            let expanded = (st.subagent_call_open & (1 << i)) != 0;

            let icon_n = if done {
                Icon::new(IconKind::Check)
                    .size(11.0)
                    .color(c.success)
                    .build(arena, t)
            } else if active {
                Spinner::new().size(11.0).color(c.accent).build(arena, t)
            } else {
                div()
                    .w(8.0)
                    .h(8.0)
                    .rounded(4.0)
                    .border(1.5, c.border_strong)
                    .build(arena)
            };

            let row_head = div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(10.0)
                .py(6.0)
                .rounded(t.radius.sm)
                .bg(if active { c.elevated } else { c.surface })
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(
                    crate::page_msg::AiPageMsg::AiSubagentCallBase((i as ActionId) as usize),
                ))
                .children([
                    icon_n,
                    text_mono(arena, call.tool, c.text, 11.5),
                    text_mono(arena, call.target, c.text_muted, 10.5),
                    div().grow(1.0).build(arena),
                    text_mono(
                        arena,
                        if done {
                            call.duration
                        } else if active {
                            "..."
                        } else {
                            "queued"
                        },
                        c.text_muted,
                        10.0,
                    ),
                ])
                .build(arena);

            let mut item_kids = vec![row_head];
            if let Some(detail) =
                arena.collapsible_box(0x50BA_D000 ^ i as u64, expanded && done, |arena| {
                    div()
                        .row()
                        .w_full()
                        .gap(8.0)
                        .pl(24.0)
                        .pr(10.0)
                        .pb(6.0)
                        .children([
                            div().w(1.0).bg(c.border_strong).build(arena),
                            text(arena, call.output, c.text_secondary, t.type_scale.caption),
                        ])
                        .build(arena)
                })
            {
                item_kids.push(detail);
            }
            rows.push(div().col().w_full().children(item_kids).build(arena));
        }

        if !running {
            rows.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .mt(4.0)
                    .px(10.0)
                    .py(8.0)
                    .rounded(t.radius.md)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .children([
                        Icon::new(IconKind::Sparkles)
                            .size(12.0)
                            .color(c.accent)
                            .build(arena, t),
                        text(
                            arena,
                            "Returned 3 verified findings to parent agent.",
                            c.text_secondary,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
            );
        }

        div()
            .col()
            .w_full()
            .children([
                Separator::horizontal().build(arena, t),
                div()
                    .col()
                    .w_full()
                    .gap(3.0)
                    .p(8.0)
                    .children(rows)
                    .build(arena),
            ])
            .build(arena)
    }) {
        card_kids.push(body);
    }

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(10.0)
        .children([
            div()
                .col()
                .w_full()
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(12.0)
                .children(card_kids)
                .build(arena),
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    Button::new(if running {
                        "Running..."
                    } else {
                        "Replay subagent"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::AiPageMsg::AiSubagentReplay,
                    ))
                    .build(arena, t),
                    text_mono(
                        arena,
                        "click any completed call to inspect",
                        c.text_muted,
                        10.5,
                    ),
                ])
                .build(arena),
        ])
        .build(arena)
}

// ---------------------------------------------------------------------------
// Suggestion (idx == 16)
// ---------------------------------------------------------------------------

struct PromptSuggestion {
    cat: u8, // 1=Code, 2=Debug, 3=Docs
    label: &'static str,
    reply: &'static str,
}

const SUGGESTIONS: [PromptSuggestion; 6] = [
    PromptSuggestion {
        cat: 1,
        label: "Explain this diff",
        reply: "This diff moves horizontal heatmap scrolling inside a clipped viewport and replaces linear ping-pong with cosine ease-in-out.",
    },
    PromptSuggestion {
        cat: 1,
        label: "Add unit tests for calendar",
        reply: "Added 3 unit tests covering leap-year week columns, custom color palettes, and zero-overflow pan bounds.",
    },
    PromptSuggestion {
        cat: 2,
        label: "Why did WGSL validation fail?",
        reply: "textureSample() was called inside a non-uniform branch. Switching to textureSampleLevel(..., 0.0) resolves uniform control flow.",
    },
    PromptSuggestion {
        cat: 2,
        label: "Profile frame time bottlenecks",
        reply: "Layout pass averages 0.18ms and SDF instance upload averages 0.24ms — well under the 8.3ms budget for 120 FPS.",
    },
    PromptSuggestion {
        cat: 3,
        label: "Document BoxDecoration tokens",
        reply: "Generated doc comments for linear_gradient, radial_gradient, layered shadows, and backdrop_blur across eayui-core.",
    },
    PromptSuggestion {
        cat: 3,
        label: "Summarize recent changes",
        reply: "Updated AI Components showcase with floating overlays, spring collapsibles, and compact chart detail headers.",
    },
];

const SUGGEST_CATS: [&str; 4] = ["All", "Code", "Debug", "Docs"];

/// Code snippet displayed under the `Code` tab for `Suggestion`.
pub(super) fn suggestion_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// One-click prompt suggestion chips with category filtering\n\
         let chips: Vec<_> = SUGGESTIONS.iter().enumerate()\n\
             .filter(|(_, s)| cat == 0 || s.cat == cat)\n\
             .map(|(i, s)| {\n\
                 div().row().items_center().gap(6.0).px(11.0).py(6.0)\n\
                     .rounded(t.radius.full).bg(c.surface).border(1.0, c.border)\n\
                     .hover_bg(c.hover).on_click(ACT_PICK_BASE + i as u64)\n\
                     .children([sparkle_icon, text_no_wrap(a, label)]).build(a)\n\
             }).collect();",
    )
    .filename("suggestion.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Suggestion` demo with filterable prompt chips and live dispatch preview.
pub(super) fn render_suggestion(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;

    let cat_pills: Vec<NodeId> = SUGGEST_CATS
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let active = st.suggest_cat as usize == i;
            let lbl = text_medium(
                arena,
                name,
                if active { c.on_accent } else { c.text_muted },
                11.5,
            );
            div()
                .px(10.0)
                .py(4.0)
                .rounded(t.radius.full)
                .bg(if active { c.accent } else { c.surface })
                .border(1.0, if active { c.accent } else { c.border })
                .hover_bg(if active { c.accent } else { c.hover })
                .on_click(crate::Msg::from(
                    crate::page_msg::AiPageMsg::AiSuggestCatBase((i as ActionId) as usize),
                ))
                .child(text_no_wrap(arena, lbl))
                .build(arena)
        })
        .collect();

    let chips: Vec<NodeId> = SUGGESTIONS
        .iter()
        .enumerate()
        .filter(|(_, s)| st.suggest_cat == 0 || s.cat == st.suggest_cat)
        .map(|(i, s)| {
            let active = st.suggest_selected == Some(i as u8);
            let lbl = text_medium(
                arena,
                s.label,
                if active { c.accent } else { c.text },
                t.type_scale.caption,
            );
            div()
                .row()
                .items_center()
                .gap(6.0)
                .px(11.0)
                .py(7.0)
                .rounded(t.radius.full)
                .bg(if active {
                    c.accent.with_alpha(0.14)
                } else {
                    c.surface
                })
                .border(1.0, if active { c.accent } else { c.border })
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(
                    crate::page_msg::AiPageMsg::AiSuggestPickBase((i as ActionId) as usize),
                ))
                .children([
                    Icon::new(IconKind::Sparkles)
                        .size(11.0)
                        .color(if active { c.accent } else { c.text_muted })
                        .build(arena, t),
                    text_no_wrap(arena, lbl),
                ])
                .build(arena)
        })
        .collect();

    let mut kids = vec![
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                div().row().gap(6.0).children(cat_pills).build(arena),
                text_mono(arena, "1-click send", c.text_muted, 10.5),
            ])
            .build(arena),
        div()
            .row()
            .wrap()
            .w_full()
            .gap(8.0)
            .children(chips)
            .build(arena),
    ];

    if let Some(pick_idx) = st.suggest_selected {
        let item = &SUGGESTIONS[(pick_idx as usize).min(SUGGESTIONS.len() - 1)];
        let anim_key = 0x5066_E570 ^ st.suggest_gen;
        let prog = arena.animate_tween_from(anim_key, 0.0, 1.0, 0.65, Easing::EaseOut);
        let len = item.reply.len();
        let end = item
            .reply
            .floor_char_boundary(((prog * len as f32) as usize).clamp(8, len));
        let user_chip = div()
            .row()
            .w_full()
            .justify_end()
            .child(
                div()
                    .px(12.0)
                    .py(7.0)
                    .rounded(14.0)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .child(text(arena, item.label, c.text, t.type_scale.small))
                    .build(arena),
            )
            .build(arena);
        let reply_box = div()
            .col()
            .w_full()
            .gap(6.0)
            .p(12.0)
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
                        div()
                            .row()
                            .items_center()
                            .gap(6.0)
                            .children([
                                Icon::new(IconKind::Sparkles)
                                    .size(12.0)
                                    .color(c.accent)
                                    .build(arena, t),
                                text_semibold(arena, "Assistant", c.text, t.type_scale.caption),
                            ])
                            .build(arena),
                        div()
                            .px(6.0)
                            .py(2.0)
                            .rounded(t.radius.sm)
                            .hover_bg(c.hover)
                            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiSuggestClear))
                            .child(text_mono(arena, "Clear", c.text_muted, 10.0))
                            .build(arena),
                    ])
                    .build(arena),
                text(
                    arena,
                    &item.reply[..end],
                    c.text_secondary,
                    t.type_scale.small,
                ),
            ])
            .build(arena);
        kids.push(
            div()
                .col()
                .w_full()
                .gap(8.0)
                .children([user_chip, reply_box])
                .build(arena),
        );
    } else {
        kids.push(
            div()
                .w_full()
                .px(12.0)
                .py(10.0)
                .rounded(10.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .child(text(
                    arena,
                    "Click any suggestion chip above to dispatch it as a turn.",
                    c.text_muted,
                    t.type_scale.caption,
                ))
                .build(arena),
        );
    }

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(12.0)
        .children(kids)
        .build(arena)
}
