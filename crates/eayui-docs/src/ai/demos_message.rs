//! Interactive demo and Rust code snippet for `Message`.

use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator};
use eayui_core::{
    Easing, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
};

/// Code snippet displayed under the `Code` tab for `Message`.
pub(super) fn message_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Person turn: right-aligned rounded bubble\n\
         let user_bubble = div().px(14.0).py(10.0).bg(c.elevated)\n\
             .border(1.0, c.border).rounded(16.0)\n\
             .child(text(arena, \"How do I add a settings dialog?\", c.text, 13.0))\n\
             .build(arena);\n\
         \n\
         // Agent turn: assistant header + streamed reply + CodeBlock + MessageFooter\n\
         let footer = div().row().items_center().gap(4.0).children([\n\
             icon_btn(arena, theme, IconKind::Copy, ACT_COPY),\n\
             icon_btn(arena, theme, IconKind::Check, ACT_GOOD),\n\
             icon_btn(arena, theme, IconKind::Minus, ACT_BAD),\n\
             icon_btn(arena, theme, IconKind::Sparkles, ACT_RETRY),\n\
         ]).build(arena);",
    )
    .filename("message.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders one complete conversational turn: user bubble + agent reply + icon-first MessageFooter.
pub(super) fn render_message(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;

    let icon_btn = |arena: &mut UiArena,
                    icon: IconKind,
                    active: bool,
                    tint: eayui_core::Rgba,
                    act: crate::Msg| {
        let fg = if active { tint } else { c.text_muted };
        div()
            .row()
            .items_center()
            .justify_center()
            .w(28.0)
            .h(28.0)
            .rounded(t.radius.sm)
            .bg(if active {
                tint.with_alpha(0.14)
            } else {
                c.surface.with_alpha(0.0)
            })
            .hover_bg(c.hover)
            .on_click(act)
            .child(Icon::new(icon).size(13.0).color(fg).build(arena, t))
            .build(arena)
    };

    // Person's turn (right-aligned muted bubble + subtle Edit toggle)
    let user_bubble = div()
        .col()
        .max_w(420.0)
        .px(14.0)
        .py(10.0)
        .bg(c.elevated)
        .border(1.0, c.border)
        .rounded(16.0)
        .child(text(
            arena,
            "How do I add a settings dialog?",
            c.text,
            t.type_scale.small,
        ))
        .build(arena);

    let edit_lbl = text(
        arena,
        if st.msg_editing {
            "Cancel edit"
        } else {
            "Edit"
        },
        if st.msg_editing {
            c.accent
        } else {
            c.text_muted
        },
        11.0,
    );
    let edit_lbl = text_no_wrap(arena, edit_lbl);
    let user_footer = div()
        .row()
        .w_full()
        .justify_end()
        .child(
            div()
                .row()
                .items_center()
                .px(8.0)
                .py(3.0)
                .rounded(t.radius.sm)
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiMsgEdit))
                .child(edit_lbl)
                .build(arena),
        )
        .build(arena);

    let mut kids = vec![
        div()
            .col()
            .w_full()
            .items_end()
            .gap(4.0)
            .children([user_bubble, user_footer])
            .build(arena),
    ];

    if st.msg_editing {
        kids.push(
            div()
                .row()
                .w_full()
                .justify_between()
                .items_center()
                .px(12.0)
                .py(8.0)
                .bg(c.elevated)
                .border(1.0, c.accent.with_alpha(0.5))
                .rounded(10.0)
                .children([
                    text(
                        arena,
                        "Editing turn in composer: \"How do I add a settings dialog?\"",
                        c.text_secondary,
                        t.type_scale.caption,
                    ),
                    Button::new("Save")
                        .variant(ButtonVariant::Primary)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiMsgEdit))
                        .build(arena, t),
                ])
                .build(arena),
        );
    }

    // Agent's turn: assistant identity + smooth streaming prose + fenced CodeBlock + ghost icon footer
    let retry_key = 0xAA56_0000_0000 ^ st.msg_retry_gen;
    let prog = arena.animate_tween_from(retry_key, 0.0, 1.0, 0.85, Easing::EaseOut);
    let reply_full = "Add a Dialog node bound to a boolean open flag, then toggle it from the gear icon button in your toolbar:";
    let take_n = ((reply_full.chars().count() as f32) * prog).ceil() as usize;
    let streamed: String = reply_full.chars().take(take_n.max(1)).collect();

    let avatar = div()
        .row()
        .items_center()
        .justify_center()
        .w(22.0)
        .h(22.0)
        .rounded(6.0)
        .bg(c.accent.with_alpha(0.14))
        .border(1.0, c.accent.with_alpha(0.35))
        .child(
            Icon::new(IconKind::Sparkles)
                .size(11.0)
                .color(c.accent)
                .build(arena, t),
        )
        .build(arena);

    let agent_head = div()
        .row()
        .items_center()
        .gap(8.0)
        .children([
            avatar,
            text_medium(arena, "Assistant", c.text, t.type_scale.small),
            text_mono(arena, "GPT-5 · 0.8s", c.text_muted, 10.0),
        ])
        .build(arena);

    let snippet = CodeBlock::new(
        "Dialog::new(\"Settings\", open, ACT_CLOSE)\n\
             .body(settings_form)\n\
             .build(arena, theme)",
    )
    .filename("settings_dialog.rs")
    .language("rust")
    .build(arena, t);

    let status_note = if st.msg_copied {
        Some(("Copied to clipboard", c.success))
    } else if st.msg_vote == 1 {
        Some(("Marked helpful", c.success))
    } else if st.msg_vote == -1 {
        Some(("Feedback recorded", c.danger))
    } else if st.msg_retry_gen > 1 && prog < 0.99 {
        Some(("Regenerating...", c.accent))
    } else {
        None
    };

    let mut footer_kids = vec![
        icon_btn(
            arena,
            if st.msg_copied {
                IconKind::Check
            } else {
                IconKind::Copy
            },
            st.msg_copied,
            c.success,
            crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiMsgCopy)),
        ),
        icon_btn(
            arena,
            IconKind::Check,
            st.msg_vote == 1,
            c.success,
            crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiMsgGood)),
        ),
        icon_btn(
            arena,
            IconKind::Minus,
            st.msg_vote == -1,
            c.danger,
            crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiMsgBad)),
        ),
        icon_btn(
            arena,
            IconKind::Sparkles,
            false,
            c.accent,
            crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiMsgRetry)),
        ),
    ];
    if let Some((msg, col)) = status_note {
        footer_kids.push(div().w(1.0).h(12.0).bg(c.border).build(arena));
        footer_kids.push(text(arena, msg, col, 11.0));
    }

    let footer = div()
        .row()
        .items_center()
        .gap(4.0)
        .children(footer_kids)
        .build(arena);

    let mut agent_kids = vec![
        agent_head,
        text(arena, streamed, c.text_secondary, t.type_scale.small),
    ];
    if prog > 0.35 {
        let code_alpha = ((prog - 0.35) / 0.65).clamp(0.0, 1.0);
        agent_kids.push(
            div()
                .w_full()
                .opacity(code_alpha)
                .child(snippet)
                .build(arena),
        );
    }
    agent_kids.push(Separator::horizontal().build(arena, t));
    agent_kids.push(footer);

    kids.push(
        div()
            .col()
            .w_full()
            .gap(10.0)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(12.0)
            .children(agent_kids)
            .build(arena),
    );

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(12.0)
        .children(kids)
        .build(arena)
}
