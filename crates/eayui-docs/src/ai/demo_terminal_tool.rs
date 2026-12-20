//! Interactive demos and Rust code snippets for `Terminal` and `Tool`.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator, Spinner,
};
use eayui_core::{
    ActionId, Easing, EayTheme, NodeId, UiArena, div, text_medium, text_mono, text_no_wrap,
};

// ---------------------------------------------------------------------------
// Terminal (idx == 18)
// ---------------------------------------------------------------------------

// Kind: 0=cmd, 1=normal, 2=success, 3=danger, 4=muted
const TERM_PASS_LINES: [(&str, u8); 6] = [
    ("$ cargo test -p eayui-docs --lib", 0),
    ("   Compiling eayui-docs v0.14.0", 4),
    ("    Finished `test` profile [unoptimized] in 1.12s", 4),
    ("     Running unittests src/lib.rs", 1),
    ("test result: ok. 14 passed; 0 failed; 0 ignored", 2),
    ("Process exited with code 0 (1.8s)", 2),
];

const TERM_FAIL_LINES: [(&str, u8); 6] = [
    ("$ cargo test -p eayui-docs --lib", 0),
    ("   Compiling eayui-docs v0.14.0", 4),
    ("     Running unittests src/lib.rs", 1),
    ("test ai::parse_hash ... FAILED", 3),
    (
        "assertion `left == right` failed: left: \"/ai\" right: \"#ai\"",
        3,
    ),
    ("Process exited with code 101 (1.4s)", 3),
];

/// Code snippet displayed under the `Code` tab for `Terminal`.
pub(super) fn terminal_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Streaming Terminal output card with status badge, Copy, Clear, and Re-run\n\
         let prog = arena.animate_tween_from(run_key, 0.0, 1.0, 2.2, Easing::Linear);\n\
         let visible_lines = ((prog * lines.len() as f32).ceil() as usize).max(1);\n\
         \n\
         div().col().w_full().bg(c.canvas).border(1.0, c.border).rounded(12.0).clip()\n\
             .children([toolbar, Separator::horizontal().build(arena, t), output_rows])\n\
             .build(arena)",
    )
    .filename("terminal.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Terminal` demo with live streaming output, exit toggle, copy, and clear.
pub(super) fn render_terminal(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let key = 0x7E4A_0000_0000 ^ st.term_gen;
    let prog = arena.animate_tween_from(key, 0.0, 1.0, 2.0, Easing::Linear);
    let running = !st.term_cleared && prog < 0.98;
    let lines = if st.term_fail_mode {
        &TERM_FAIL_LINES
    } else {
        &TERM_PASS_LINES
    };
    let count = if st.term_cleared {
        0
    } else {
        ((prog * lines.len() as f32).ceil() as usize).clamp(1, lines.len())
    };

    let status_pill = if st.term_cleared {
        text_mono(arena, "idle", c.text_muted, 10.0)
    } else if running {
        div()
            .row()
            .items_center()
            .gap(5.0)
            .children([
                Spinner::new().size(10.0).color(c.accent).build(arena, t),
                text_mono(arena, "running", c.accent, 10.0),
            ])
            .build(arena)
    } else if st.term_fail_mode {
        text_mono(arena, "exit 101", c.danger, 10.0)
    } else {
        text_mono(arena, "exit 0", c.success, 10.0)
    };

    let action_btn = |arena: &mut UiArena, label: &str, col: eayui_core::Rgba, act: crate::Msg| {
        let lbl = text_mono(arena, label, col, 10.5);
        div()
            .px(7.0)
            .py(3.0)
            .rounded(t.radius.sm)
            .bg(c.surface)
            .border(1.0, c.border)
            .hover_bg(c.hover)
            .on_click(act)
            .child(text_no_wrap(arena, lbl))
            .build(arena)
    };

    let mode_btn = action_btn(
        arena,
        if st.term_fail_mode {
            "Fail mode"
        } else {
            "Pass mode"
        },
        if st.term_fail_mode {
            c.danger
        } else {
            c.text_muted
        },
        crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiTermMode)),
    );
    let copy_btn = action_btn(
        arena,
        if st.term_copied { "Copied" } else { "Copy" },
        if st.term_copied {
            c.success
        } else {
            c.text_muted
        },
        crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiTermCopy)),
    );
    let clear_btn = action_btn(
        arena,
        "Clear",
        c.text_muted,
        crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiTermClear)),
    );

    let toolbar = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .bg(c.elevated)
        .children([
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    div()
                        .w(8.0)
                        .h(8.0)
                        .rounded(4.0)
                        .bg(c.danger.with_alpha(0.7))
                        .build(arena),
                    div()
                        .w(8.0)
                        .h(8.0)
                        .rounded(4.0)
                        .bg(c.warning.with_alpha(0.7))
                        .build(arena),
                    div()
                        .w(8.0)
                        .h(8.0)
                        .rounded(4.0)
                        .bg(c.success.with_alpha(0.7))
                        .build(arena),
                    text_mono(arena, "zsh · eayui", c.text_secondary, 11.0),
                    status_pill,
                ])
                .build(arena),
            div()
                .row()
                .items_center()
                .gap(5.0)
                .children([mode_btn, copy_btn, clear_btn])
                .build(arena),
        ])
        .build(arena);

    let out_rows: Vec<NodeId> = if count == 0 {
        vec![text_mono(
            arena,
            "$ _  (output cleared — click Re-run)",
            c.text_muted,
            11.5,
        )]
    } else {
        lines[..count]
            .iter()
            .map(|&(line, kind)| {
                let col = match kind {
                    0 => c.text,
                    2 => c.success,
                    3 => c.danger,
                    4 => c.text_muted,
                    _ => c.text_secondary,
                };
                text_mono(arena, line, col, 11.5)
            })
            .collect()
    };

    let body = div()
        .col()
        .w_full()
        .gap(5.0)
        .p(12.0)
        .min_h(132.0)
        .bg(c.canvas)
        .children(out_rows)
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
                .bg(c.canvas)
                .border(1.0, c.border)
                .rounded(12.0)
                .clip()
                .children([toolbar, Separator::horizontal().build(arena, t), body])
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
                        "Re-run command"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiTermRerun))
                    .build(arena, t),
                    text_mono(arena, "streaming stdout · ANSI tones", c.text_muted, 10.5),
                ])
                .build(arena),
        ])
        .build(arena)
}

// ---------------------------------------------------------------------------
// Tool (idx == 20)
// ---------------------------------------------------------------------------

const TOOL_INPUT_JSON: &str =
    "{\n  \"path\": \"crates/eayui-components/src/viz/calendar.rs\",\n  \"lines\": [140, 178]\n}";
const TOOL_OUTPUT_OK: &str = "{\n  \"status\": \"ok\",\n  \"lines_read\": 39,\n  \"summary\": \"smooth_pan() clips grid inside viewport_h\"\n}";
const TOOL_OUTPUT_ERR: &str =
    "{\n  \"error\": \"EACCES\",\n  \"message\": \"file locked by another cargo process\"\n}";

/// Code snippet displayed under the `Code` tab for `Tool`.
pub(super) fn tool_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Collapsible Tool call card with status badge and Input/Output inspector\n\
         let head = div().row().w_full().items_center().justify_between()\n\
             .on_click(ACT_TOOL_TOGGLE)\n\
             .children([status_icon, tool_name, duration_badge, chevron]).build(arena);\n\
         \n\
         if let Some(body) = arena.collapsible_box(tool_key, open, |a| {\n\
             div().col().gap(8.0).p(12.0).children([tab_bar, payload_code]).build(a)\n\
         }) { card_kids.push(body); }",
    )
    .filename("tool.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Tool` call demo with state switcher (Completed/Running/Error) and Input/Output tabs.
pub(super) fn render_tool(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let chev = if st.tool_open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };

    let states = ["Completed", "Running", "Error"];
    let state_pills: Vec<NodeId> = states
        .iter()
        .enumerate()
        .map(|(i, &lbl)| {
            let active = st.tool_state as usize == i;
            let txt = text_medium(
                arena,
                lbl,
                if active { c.on_accent } else { c.text_muted },
                11.0,
            );
            div()
                .px(9.0)
                .py(4.0)
                .rounded(t.radius.full)
                .bg(if active { c.accent } else { c.surface })
                .border(1.0, if active { c.accent } else { c.border })
                .hover_bg(if active { c.accent } else { c.hover })
                .on_click(crate::Msg::from(
                    crate::page_msg::AiPageMsg::AiToolStateBase((i as ActionId) as usize),
                ))
                .child(text_no_wrap(arena, txt))
                .build(arena)
        })
        .collect();

    let (lead, badge_lbl, badge_col) = match st.tool_state {
        1 => (
            Spinner::new().size(13.0).color(c.accent).build(arena, t),
            "running...",
            c.accent,
        ),
        2 => (
            Icon::new(IconKind::AlertTriangle)
                .size(13.0)
                .color(c.danger)
                .build(arena, t),
            "failed · 0.3s",
            c.danger,
        ),
        _ => (
            Icon::new(IconKind::Check)
                .size(13.0)
                .color(c.success)
                .build(arena, t),
            "done · 0.2s",
            c.success,
        ),
    };

    let head = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(10.0)
        .hover_bg(c.hover)
        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiToolToggle))
        .children([
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    lead,
                    text_mono(arena, "read_file", c.text, 12.0),
                    text_mono(arena, "viz/calendar.rs", c.text_muted, 11.0),
                ])
                .build(arena),
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    div()
                        .px(7.0)
                        .py(2.0)
                        .rounded(t.radius.full)
                        .bg(badge_col.with_alpha(0.14))
                        .child(text_mono(arena, badge_lbl, badge_col, 10.0))
                        .build(arena),
                    Icon::new(chev)
                        .size(11.0)
                        .color(c.text_muted)
                        .build(arena, t),
                ])
                .build(arena),
        ])
        .build(arena);

    let mut card_kids = vec![head];
    if let Some(body) = arena.collapsible_box(0x7001_C011, st.tool_open, |arena| {
        let tab_btn = |arena: &mut UiArena, lbl: &str, idx: u8| {
            let active = st.tool_tab == idx;
            let txt = text_mono(arena, lbl, if active { c.text } else { c.text_muted }, 11.0);
            div()
                .px(9.0)
                .py(4.0)
                .rounded(t.radius.sm)
                .bg(if active { c.elevated } else { c.surface })
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiToolTabBase(
                    (idx as ActionId) as usize,
                )))
                .child(text_no_wrap(arena, txt))
                .build(arena)
        };
        let t_out = tab_btn(
            arena,
            if st.tool_state == 2 {
                "Error"
            } else {
                "Output"
            },
            0,
        );
        let t_in = tab_btn(arena, "Input", 1);
        let copy_n = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(7.0)
            .py(3.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiToolCopy))
            .children([
                Icon::new(if st.tool_copied {
                    IconKind::Check
                } else {
                    IconKind::Copy
                })
                .size(11.0)
                .color(if st.tool_copied {
                    c.success
                } else {
                    c.text_muted
                })
                .build(arena, t),
                text_mono(
                    arena,
                    if st.tool_copied { "Copied" } else { "Copy" },
                    if st.tool_copied {
                        c.success
                    } else {
                        c.text_muted
                    },
                    10.5,
                ),
            ])
            .build(arena);

        let payload_node = if st.tool_tab == 1 {
            div()
                .w_full()
                .p(10.0)
                .rounded(8.0)
                .bg(c.canvas)
                .border(1.0, c.border)
                .child(text_mono(arena, TOOL_INPUT_JSON, c.text_secondary, 11.0))
                .build(arena)
        } else if st.tool_state == 1 {
            div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .p(12.0)
                .rounded(8.0)
                .bg(c.canvas)
                .border(1.0, c.border)
                .children([
                    Spinner::new().size(12.0).color(c.accent).build(arena, t),
                    text_mono(arena, "Waiting for tool output...", c.text_muted, 11.0),
                ])
                .build(arena)
        } else {
            let is_err = st.tool_state == 2;
            div()
                .w_full()
                .p(10.0)
                .rounded(8.0)
                .bg(if is_err {
                    c.danger.with_alpha(0.08)
                } else {
                    c.canvas
                })
                .border(
                    1.0,
                    if is_err {
                        c.danger.with_alpha(0.35)
                    } else {
                        c.border
                    },
                )
                .child(text_mono(
                    arena,
                    if is_err {
                        TOOL_OUTPUT_ERR
                    } else {
                        TOOL_OUTPUT_OK
                    },
                    if is_err { c.danger } else { c.text_secondary },
                    11.0,
                ))
                .build(arena)
        };

        div()
            .col()
            .w_full()
            .children([
                Separator::horizontal().build(arena, t),
                div()
                    .col()
                    .w_full()
                    .gap(8.0)
                    .p(10.0)
                    .children([
                        div()
                            .row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .children([
                                div().row().gap(4.0).children([t_out, t_in]).build(arena),
                                copy_n,
                            ])
                            .build(arena),
                        payload_node,
                    ])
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
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    div().row().gap(6.0).children(state_pills).build(arena),
                    text_mono(arena, "simulate tool state", c.text_muted, 10.5),
                ])
                .build(arena),
            div()
                .col()
                .w_full()
                .bg(c.surface)
                .border(
                    1.0,
                    if st.tool_state == 2 {
                        c.danger.with_alpha(0.35)
                    } else {
                        c.border
                    },
                )
                .rounded(12.0)
                .children(card_kids)
                .build(arena),
        ])
        .build(arena)
}
