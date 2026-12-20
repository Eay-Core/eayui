//! Continuation of `demo_plan_queue.rs` (split to stay under 600 lines).

use super::*;

/// Renders the interactive `Plan` demo (collapsible header + progress bar + description inside body + step rail).
pub(crate) fn render_plan(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let done = (st.plan_done as usize).min(PLAN_STEPS.len());
    let total = PLAN_STEPS.len();
    let is_running = done < total;
    let ratio = done as f32 / total as f32;

    let lead_glyph = if is_running {
        Spinner::new().size(14.0).build(arena, t)
    } else {
        done_dot(arena, t)
    };

    let track_w = 60.0_f32;
    let bar = div()
        .row()
        .w(track_w)
        .h(5.0)
        .rounded(3.0)
        .bg(c.elevated)
        .clip()
        .child(
            div()
                .w((track_w * ratio).max(if done > 0 { 4.0 } else { 0.0 }))
                .h(5.0)
                .rounded(3.0)
                .bg(if is_running { c.accent } else { c.success })
                .build(arena),
        )
        .build(arena);

    let chev = if st.plan_open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };

    let header = div()
        .row()
        .w_full()
        .items_center()
        .gap(10.0)
        .px(14.0)
        .py(11.0)
        .hover_bg(c.hover)
        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiPlanToggle))
        .children([
            lead_glyph,
            text_semibold(
                arena,
                "Plan: upgrade AI component suite",
                c.text,
                t.type_scale.small,
            ),
            div().grow(1.0).build(arena),
            bar,
            text_mono(
                arena,
                format!("{done}/{total}"),
                if is_running {
                    c.text_secondary
                } else {
                    c.success
                },
                11.0,
            ),
            Icon::new(chev)
                .size(12.0)
                .color(c.text_muted)
                .build(arena, t),
        ])
        .build(arena);

    let mut card_kids = vec![header];
    if let Some(body) = arena.collapsible_box(0x91A4_5000, st.plan_open, |arena| {
        let mut inner = Vec::new();
        if st.plan_show_desc {
            inner.push(
                div()
                    .row()
                    .w_full()
                    .gap(8.0)
                    .px(10.0)
                    .py(8.0)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(8.0)
                    .child(text(
                        arena,
                        "Upfront plan decided before editing. Each step updates in place as the agent progresses.",
                        c.text_muted,
                        t.type_scale.caption,
                    ))
                    .build(arena),
            );
        }

        let step_rows: Vec<NodeId> = PLAN_STEPS
            .iter()
            .enumerate()
            .map(|(i, &label)| {
                let is_done = i < done;
                let is_active = i == done;
                let glyph = if is_done {
                    done_dot(arena, t)
                } else if is_active {
                    div()
                        .row()
                        .w(16.0)
                        .h(16.0)
                        .shrink_0()
                        .items_center()
                        .justify_center()
                        .child(Spinner::new().size(13.0).build(arena, t))
                        .build(arena)
                } else {
                    div()
                        .row()
                        .w(16.0)
                        .h(16.0)
                        .shrink_0()
                        .items_center()
                        .justify_center()
                        .child(pending_dot(arena, t))
                        .build(arena)
                };
                let fg = if is_done {
                    c.text_muted
                } else if is_active {
                    c.text.with_alpha(pulse_alpha(arena))
                } else {
                    c.text_secondary
                };
                let mut kids = vec![
                    glyph,
                    text(arena, label, fg, t.type_scale.small),
                    div().grow(1.0).build(arena),
                ];
                if is_active {
                    kids.push(text_mono(arena, "Running", c.accent, 10.5));
                }
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .py(6.0)
                    .rounded(8.0)
                    .bg(if is_active { c.elevated } else { c.surface })
                    .children(kids)
                    .build(arena)
            })
            .collect();

        inner.push(div().col().w_full().gap(3.0).children(step_rows).build(arena));

        div()
            .col()
            .w_full()
            .children([
                Separator::horizontal().build(arena, t),
                div().col().w_full().gap(8.0).p(12.0).children(inner).build(arena),
            ])
            .build(arena)
    }) {
        card_kids.push(body);
    }

    let plan_card = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(12.0)
        .clip()
        .children(card_kids)
        .build(arena);

    let controls = div()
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
                    Button::new(if is_running {
                        "Complete Next Step"
                    } else {
                        "Restart Plan"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiPlanAdvance))
                    .build(arena, t),
                    Button::new(if st.plan_show_desc {
                        "Hide Description"
                    } else {
                        "Show Description"
                    })
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiPlanDesc))
                    .build(arena, t),
                ])
                .build(arena),
            text_mono(
                arena,
                if is_running {
                    format!("{} remaining", total - done)
                } else {
                    String::from("All steps done")
                },
                if is_running { c.text_muted } else { c.success },
                11.0,
            ),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(10.0)
        .children([plan_card, controls])
        .build(arena)
}
