//! Interactive demo and Rust code snippet for `Stack Trace`.

use crate::DocsApp;
use eayui_components::{CodeBlock, Icon, IconKind, Separator};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text_mono, text_no_wrap, text_semibold,
};

struct StackFrame {
    func: &'static str,
    location: &'static str,
    internal: bool,
    snippet: &'static str,
}

const STACK_FRAMES: [StackFrame; 5] = [
    StackFrame {
        func: "RangeSlider::handle_drag",
        location: "crates/eayui-components/src/numeric_inputs/range_slider.rs:170:18",
        internal: false,
        snippet: "let ratio = ((pointer_x - rail.x) / rail.w).clamp(0.0, 1.0);",
    },
    StackFrame {
        func: "DocsApp::on_drag",
        location: "crates/eayui-docs/src/actions.rs:84:9",
        internal: false,
        snippet: "self.range_val = slider_ratio(pointer_x, bounds);",
    },
    StackFrame {
        func: "UiArena::dispatch_pointer_move",
        location: "crates/eayui-core/src/element/arena.rs:412:13",
        internal: true,
        snippet: "if let Some(act) = hit.drag_action { app.on_drag(act, pos); }",
    },
    StackFrame {
        func: "winit::event_loop::EventLoop::run_app",
        location: "winit/src/platform_impl/web/event_loop.rs:208:21",
        internal: true,
        snippet: "runner.handle_event(WindowEvent::CursorMoved { position });",
    },
    StackFrame {
        func: "eayui_docs::wasm_start",
        location: "crates/eayui-docs/src/lib.rs:94:5",
        internal: false,
        snippet: "eayui_core::run_wasm(DocsApp::new());",
    },
];

/// Code snippet displayed under the `Code` tab for `Stack Trace`.
pub(super) fn stack_trace_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Error card with filterable internal frames, frame inspector, and Copy action\n\
         let frames: Vec<_> = STACK_FRAMES.iter().enumerate()\n\
             .filter(|(_, f)| show_internal || !f.internal)\n\
             .map(|(i, f)| frame_row(arena, theme, i, f, selected == i))\n\
             .collect();\n\
         \n\
         if let Some(body) = arena.collapsible_box(key, open, |a| {\n\
             div().col().gap(2.0).p(8.0).children(frames).build(a)\n\
         }) { card_kids.push(body); }",
    )
    .filename("stack_trace.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Stack Trace` demo with internal-frame toggle, frame inspector, and copy.
pub(super) fn render_stack_trace(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let sel_idx = (st.stack_selected as usize).min(STACK_FRAMES.len() - 1);
    let chev = if st.stack_open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };

    let internal_lbl = text_mono(
        arena,
        if st.stack_show_internal {
            "Hide internal (2)"
        } else {
            "Show internal (2)"
        },
        if st.stack_show_internal {
            c.text
        } else {
            c.text_muted
        },
        10.5,
    );
    let internal_btn = div()
        .px(8.0)
        .py(4.0)
        .rounded(t.radius.sm)
        .bg(if st.stack_show_internal {
            c.hover
        } else {
            c.elevated
        })
        .border(1.0, c.border)
        .hover_bg(c.hover)
        .on_click(crate::Msg::from(
            crate::page_msg::AiPageMsg::AiStackInternal,
        ))
        .child(text_no_wrap(arena, internal_lbl))
        .build(arena);

    let copy_ic = if st.stack_copied {
        IconKind::Check
    } else {
        IconKind::Copy
    };
    let copy_btn = div()
        .row()
        .items_center()
        .gap(4.0)
        .px(8.0)
        .py(4.0)
        .rounded(t.radius.sm)
        .bg(c.elevated)
        .border(1.0, c.border)
        .hover_bg(c.hover)
        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiStackCopy))
        .children([
            Icon::new(copy_ic)
                .size(11.0)
                .color(if st.stack_copied {
                    c.success
                } else {
                    c.text_muted
                })
                .build(arena, t),
            text_mono(
                arena,
                if st.stack_copied { "Copied" } else { "Copy" },
                if st.stack_copied {
                    c.success
                } else {
                    c.text_muted
                },
                10.5,
            ),
        ])
        .build(arena);

    let header = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(10.0)
        .bg(c.danger.with_alpha(0.08))
        .children([
            div()
                .row()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .gap(8.0)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiStackToggle))
                .children([
                    Icon::new(IconKind::AlertTriangle)
                        .size(14.0)
                        .color(c.danger)
                        .build(arena, t),
                    div()
                        .col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .children([
                            text_semibold(
                                arena,
                                "PanicError: rail width was zero",
                                c.danger,
                                t.type_scale.small,
                            ),
                            text_mono(arena, "range_slider.rs:170 · 5 frames", c.text_muted, 10.5),
                        ])
                        .build(arena),
                ])
                .build(arena),
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([
                    internal_btn,
                    copy_btn,
                    div()
                        .row()
                        .items_center()
                        .justify_center()
                        .w(22.0)
                        .h(22.0)
                        .rounded(t.radius.sm)
                        .hover_bg(c.hover)
                        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiStackToggle))
                        .child(
                            Icon::new(chev)
                                .size(11.0)
                                .color(c.text_muted)
                                .build(arena, t),
                        )
                        .build(arena),
                ])
                .build(arena),
        ])
        .build(arena);

    let mut card_kids = vec![header];
    if let Some(body) = arena.collapsible_box(0x57AC_F001, st.stack_open, |arena| {
        let rows: Vec<NodeId> = STACK_FRAMES
            .iter()
            .enumerate()
            .filter(|(_, f)| st.stack_show_internal || !f.internal)
            .map(|(i, f)| {
                let active = i == sel_idx;
                let tag_txt = if f.internal { "internal" } else { "app" };
                let tag_col = if f.internal { c.text_muted } else { c.accent };
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .px(10.0)
                    .py(6.0)
                    .rounded(t.radius.sm)
                    .bg(if active { c.elevated } else { c.surface })
                    .hover_bg(c.hover)
                    .on_click(crate::Msg::from(
                        crate::page_msg::AiPageMsg::AiStackFrameBase((i as ActionId) as usize),
                    ))
                    .children([
                        div()
                            .col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .children([
                                text_mono(
                                    arena,
                                    f.func,
                                    if f.internal { c.text_muted } else { c.text },
                                    11.5,
                                ),
                                text_mono(arena, f.location, c.text_muted, 10.0),
                            ])
                            .build(arena),
                        text_mono(arena, tag_txt, tag_col, 10.0),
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
                    .gap(2.0)
                    .p(8.0)
                    .children(rows)
                    .build(arena),
            ])
            .build(arena)
    }) {
        card_kids.push(body);
    }

    let sel = &STACK_FRAMES[sel_idx];
    let snippet_box = div()
        .col()
        .w_full()
        .bg(c.canvas)
        .border(1.0, c.border)
        .rounded(10.0)
        .clip()
        .children([
            div()
                .row()
                .w_full()
                .justify_between()
                .px(12.0)
                .py(6.0)
                .bg(c.elevated)
                .children([
                    text_mono(arena, sel.location, c.text_secondary, 10.5),
                    text_mono(arena, format!("frame #{sel_idx}"), c.text_muted, 10.0),
                ])
                .build(arena),
            Separator::horizontal().build(arena, t),
            div()
                .w_full()
                .px(12.0)
                .py(8.0)
                .bg(c.danger.with_alpha(0.08))
                .child(text_mono(arena, sel.snippet, c.text, 11.0))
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
                .border(1.0, c.danger.with_alpha(0.35))
                .rounded(12.0)
                .clip()
                .children(card_kids)
                .build(arena),
            snippet_box,
        ])
        .build(arena)
}
