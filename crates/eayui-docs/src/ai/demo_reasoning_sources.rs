//! Interactive demos and Rust code snippets for `Reasoning` and `Sources`.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator, Spinner,
};
use eayui_core::{
    ActionId, Easing, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

// ---------------------------------------------------------------------------
// Reasoning (idx == 12)
// ---------------------------------------------------------------------------

const REASONING_TEXT: &str = "Let me check why the range slider stalls at the edge. \
The pointer hit-test is currently attached to the 16px thumb instead of the full track rail. \
When the cursor moves fast, pointer deltas leave the thumb bounds before the next frame. \
Binding drag capture to the rail container and computing normalized ratio from track bounds fixes both edge clamping and fast scrubbing.";

/// Code snippet displayed under the `Code` tab for `Reasoning`.
pub(super) fn reasoning_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Streaming Reasoning block with live elapsed timer + spring collapsible trace\n\
         let prog = arena.animate_tween_from(key, 0.0, 1.0, 3.2, Easing::Linear);\n\
         let streaming = prog < 0.99;\n\
         let label = if streaming { format!(\"Thinking... {:.1}s\", prog * 3.2) }\n\
             else { \"Thought for 3.2s\".into() };\n\
         \n\
         if let Some(body) = arena.collapsible_box(trace_key, open, |a| {\n\
             div().row().gap(10.0).children([\n\
                 div().w(2.0).bg(c.border_strong).rounded(1.0).build(a),\n\
                 text(a, visible_slice, c.text_secondary, t.type_scale.small),\n\
             ]).build(a)\n\
         }) { kids.push(body); }",
    )
    .filename("reasoning.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Reasoning` demo with live streaming thought text and replay.
pub(super) fn render_reasoning(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let key = 0xAE45_0000_0000 ^ st.reason_gen;
    let prog = arena.animate_tween_from(key, 0.0, 1.0, 3.2, Easing::Linear);
    let streaming = prog < 0.99;

    let chars = REASONING_TEXT.len();
    let shown = ((prog * chars as f32) as usize).clamp(16, chars);
    let slice_end = REASONING_TEXT.floor_char_boundary(shown);
    let visible = &REASONING_TEXT[..slice_end];

    let lead = if streaming {
        Spinner::new().size(13.0).color(c.accent).build(arena, t)
    } else {
        Icon::new(IconKind::Sparkles)
            .size(13.0)
            .color(c.accent)
            .build(arena, t)
    };
    let status_lbl = if streaming {
        format!("Thinking... {:.1}s", prog * 3.2)
    } else {
        "Thought for 3.2s".to_string()
    };
    let chev = if st.reason_open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };

    let header = div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(9.0)
        .rounded(t.radius.md)
        .hover_bg(c.hover)
        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReasonToggle))
        .children([
            lead,
            text_medium(
                arena,
                status_lbl,
                if streaming { c.text } else { c.text_secondary },
                t.type_scale.small,
            ),
            div().grow(1.0).build(arena),
            text_mono(
                arena,
                if st.reason_open { "Hide" } else { "Show" },
                c.text_muted,
                10.5,
            ),
            Icon::new(chev)
                .size(11.0)
                .color(c.text_muted)
                .build(arena, t),
        ])
        .build(arena);

    let mut card_kids = vec![header];
    if let Some(body) = arena.collapsible_box(0xAE45_C011, st.reason_open, |arena| {
        let rail = div()
            .w(2.0)
            .shrink_0()
            .rounded(1.0)
            .bg(if streaming { c.accent } else { c.border_strong })
            .build(arena);
        let copy = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(6.0)
            .children([
                text(arena, visible, c.text_secondary, t.type_scale.caption),
                text_mono(
                    arena,
                    if streaming {
                        "streaming reasoning tokens..."
                    } else {
                        "reasoning complete · 64 tokens"
                    },
                    c.text_muted,
                    10.0,
                ),
            ])
            .build(arena);
        div()
            .row()
            .w_full()
            .items_stretch()
            .gap(10.0)
            .px(14.0)
            .pb(12.0)
            .children([rail, copy])
            .build(arena)
    }) {
        card_kids.push(body);
    }

    let reason_card = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border(
            1.0,
            if streaming {
                c.accent.with_alpha(0.5)
            } else {
                c.border
            },
        )
        .rounded(12.0)
        .children(card_kids)
        .build(arena);

    let ans_alpha = ((prog - 0.78) / 0.22).clamp(0.0, 1.0);
    let mut kids = vec![reason_card];
    if ans_alpha > 0.02 {
        let answer = div()
            .col()
            .w_full()
            .gap(6.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(12.0)
            .opacity(ans_alpha)
            .translate(0.0, (1.0 - ans_alpha) * 6.0)
            .children([
                text_semibold(arena, "Fix summary", c.text, t.type_scale.small),
                text(
                    arena,
                    "Move the drag handler onto the track container and derive the slider value from pointer_x relative to the rail rect so fast drags stay smooth.",
                    c.text_secondary,
                    t.type_scale.small,
                ),
            ])
            .build(arena);
        kids.push(answer);
    }

    let footer = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .children([
            Button::new(if streaming {
                "Streaming..."
            } else {
                "Replay reasoning"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReasonReplay))
            .build(arena, t),
            text_mono(arena, "auto-stream · 3.2s", c.text_muted, 10.5),
        ])
        .build(arena);
    kids.push(footer);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(10.0)
        .children(kids)
        .build(arena)
}

// ---------------------------------------------------------------------------
// Sources (idx == 13)
// ---------------------------------------------------------------------------

struct SourceEntry {
    title: &'static str,
    host: &'static str,
    path: &'static str,
    excerpt: &'static str,
    kind: &'static str,
}

const SOURCES_LIST: [SourceEntry; 4] = [
    SourceEntry {
        title: "Flexbox & Clip Architecture",
        host: "docs/ARCHITECTURE.md",
        path: "section §4.2 · GPU Scissor Clipping",
        excerpt: "Every container with .clip() pushes an axis-aligned GPU scissor rect before traversing children, keeping scroll viewports leak-free.",
        kind: "Doc",
    },
    SourceEntry {
        title: "Component Catalog Reference",
        host: "skills/eayui/references/components.md",
        path: "106 widgets · 5 categories",
        excerpt: "Catalogs all GPU-instanced widgets, overlays, and data visualizations built directly on UiArena and EayTheme.",
        kind: "Skill",
    },
    SourceEntry {
        title: "CalendarHeatmap Implementation",
        host: "crates/eayui-components/src/viz/calendar.rs",
        path: "lines 140–232 · smooth_pan()",
        excerpt: "Computes responsive grid height automatically and smoothly pans multi-quarter calendars inside a clipped viewport.",
        kind: "Rust",
    },
    SourceEntry {
        title: "WGSL Uniform Control Flow",
        host: "skills/eayui/references/contributing.md",
        path: "Shader guardrails · wgpu 24",
        excerpt: "Avoids implicit derivatives inside per-instance branches by sampling textures with explicit LOD level 0.0.",
        kind: "Guide",
    },
];

/// Code snippet displayed under the `Code` tab for `Sources`.
pub(super) fn sources_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Collapsible Sources drawer with clickable source rows and excerpt preview\n\
         let trigger = div().row().items_center().gap(8.0).px(12.0).py(8.0)\n\
             .bg(c.surface).border(1.0, c.border).rounded(10.0)\n\
             .on_click(ACT_SOURCES_TOGGLE)\n\
             .children([label, domain_dots, chevron]).build(arena);\n\
         \n\
         if let Some(list) = arena.collapsible_box(key, open, |a| {\n\
             div().col().gap(4.0).children(source_rows).build(a)\n\
         }) { kids.push(list); }",
    )
    .filename("sources.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Sources` demo with spring-collapsible list and excerpt inspector.
pub(super) fn render_sources(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let sel_idx = (st.sources_selected as usize).min(SOURCES_LIST.len() - 1);
    let chev = if st.sources_open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };

    let trigger = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(12.0)
        .py(10.0)
        .hover_bg(c.hover)
        .on_click(crate::Msg::from(
            crate::page_msg::AiPageMsg::AiSourcesToggle,
        ))
        .children([
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    Icon::new(IconKind::Search)
                        .size(13.0)
                        .color(c.accent)
                        .build(arena, t),
                    text_semibold(arena, "Used 4 sources", c.text, t.type_scale.small),
                    text_mono(arena, "workspace", c.text_muted, 10.5),
                ])
                .build(arena),
            Icon::new(chev)
                .size(11.0)
                .color(c.text_muted)
                .build(arena, t),
        ])
        .build(arena);

    let mut card_kids = vec![trigger];
    if let Some(list) = arena.collapsible_box(0x50AC_E001, st.sources_open, |arena| {
        let rows: Vec<NodeId> = SOURCES_LIST
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let active = i == sel_idx;
                let tag = text_mono(
                    arena,
                    s.kind,
                    if active { c.accent } else { c.text_muted },
                    10.0,
                );
                let tag = text_no_wrap(arena, tag);
                let pill = div()
                    .px(6.0)
                    .py(2.0)
                    .shrink_0()
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.accent.with_alpha(0.14)
                    } else {
                        c.canvas
                    })
                    .border(1.0, if active { c.accent } else { c.border })
                    .child(tag)
                    .build(arena);
                let meta = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .children([
                        text_medium(
                            arena,
                            s.title,
                            if active { c.text } else { c.text_secondary },
                            t.type_scale.small,
                        ),
                        text_mono(arena, s.host, c.text_muted, 10.5),
                    ])
                    .build(arena);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .py(7.0)
                    .rounded(t.radius.md)
                    .bg(if active { c.elevated } else { c.surface })
                    .hover_bg(c.hover)
                    .on_click(crate::Msg::from(
                        crate::page_msg::AiPageMsg::AiSourcesPickBase((i as ActionId) as usize),
                    ))
                    .children([
                        text_mono(arena, format!("[{}]", i + 1), c.accent, 11.0),
                        meta,
                        pill,
                    ])
                    .build(arena)
            })
            .collect();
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
        card_kids.push(list);
    }

    let active_src = &SOURCES_LIST[sel_idx];
    let preview = div()
        .col()
        .w_full()
        .gap(6.0)
        .p(14.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(12.0)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_semibold(arena, active_src.title, c.text, t.type_scale.small),
                    text_mono(arena, active_src.path, c.accent, 10.5),
                ])
                .build(arena),
            div()
                .row()
                .w_full()
                .gap(8.0)
                .children([
                    div().w(2.0).bg(c.border_strong).rounded(1.0).build(arena),
                    text(
                        arena,
                        active_src.excerpt,
                        c.text_secondary,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena),
        ])
        .build(arena);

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
            preview,
        ])
        .build(arena)
}
