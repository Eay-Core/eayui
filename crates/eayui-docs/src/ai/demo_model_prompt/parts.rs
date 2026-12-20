//! Continuation of `demo_model_prompt.rs` (split to stay under 600 lines).

use super::*;

/// Renders the interactive `Model Selector` demo with true floating radio menus and zero layout shift.
pub(crate) fn render_model_selector(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let model = MODELS[(st.model_idx as usize).min(MODELS.len() - 1)];
    let effort = EFFORTS[(st.effort_idx as usize).min(EFFORTS.len() - 1)];
    let any_open = st.model_menu_open || st.effort_menu_open;

    let textarea = div()
        .w_full()
        .px(6.0)
        .pt(4.0)
        .child(
            InputGroupTextarea::new("")
                .placeholder("Ask the agent to refactor a component or write tests...")
                .min_height(64.0)
                .build(arena, t),
        )
        .build(arena);

    let model_btn = floating_model_menu(
        arena,
        t,
        st.model_idx as usize,
        st.model_menu_open,
        crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiModelMenu)),
        0.0,
        1,
    );
    let effort_btn = floating_effort_menu(
        arena,
        t,
        st.effort_idx as usize,
        st.effort_menu_open,
        crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiEffortMenu)),
        0.0,
        1,
    );
    let send_btn = InputGroupButton::icon_only(IconKind::ArrowRight)
        .size(InputGroupButtonSize::IconSm)
        .variant(ButtonVariant::Primary)
        .rounded_full(true)
        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiMenuDismiss))
        .build(arena, t);

    let toolbar = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(10.0)
        .py(8.0)
        .children([
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([model_btn, effort_btn])
                .build(arena),
            send_btn,
        ])
        .build(arena);

    let composer = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(14.0)
        .children([textarea, Separator::horizontal().build(arena, t), toolbar])
        .build(arena);

    let payload = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(12.0)
        .py(7.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(10.0)
        .children([
            text_mono(
                arena,
                format!("model: \"{}\"  ·  effort: \"{}\"", model.1, effort.0),
                c.text_secondary,
                11.0,
            ),
            text_mono(arena, model.0, c.text_muted, 10.5),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .pb(if any_open { 210.0 } else { 0.0 })
        .gap(10.0)
        .children([composer, payload])
        .build(arena)
}
