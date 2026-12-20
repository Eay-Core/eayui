//! Interactive demo and Rust code snippet for `Task`.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator, Spinner,
};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text, text_mono, text_semibold};

struct TaskStep {
    title: &'static str,
    file: &'static str,
    note: &'static str,
}

const TASK_STEPS: [TaskStep; 4] = [
    TaskStep {
        title: "Read scissor clip bounds in renderer",
        file: "arena_render.rs",
        note: "Verified clip rects intersect cleanly with parent viewport bounds.",
    },
    TaskStep {
        title: "Add smooth cosine pan easing",
        file: "calendar.rs",
        note: "Replaced linear bounce with 18% endpoint pauses and cosine ease-in-out.",
    },
    TaskStep {
        title: "Clip heatmap labels inside viewport",
        file: "calendar.rs",
        note: "Moved month header row into the same .clip() container as day cells.",
    },
    TaskStep {
        title: "Verify WASM build and 600 LOC guardrail",
        file: "wasm-task.mjs",
        note: "Ran lint and release wasm-bindgen build with zero warnings.",
    },
];

/// Code snippet displayed under the `Code` tab for `Task`.
pub(super) fn task_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Live Task group with progress bar, file pills, and expandable step notes\n\
         if let Some(body) = arena.collapsible_box(task_key, open, |a| {\n\
             let rows: Vec<_> = steps.iter().enumerate().map(|(i, s)| {\n\
                 task_step_row(a, theme, s, i < done, i == done)\n\
             }).collect();\n\
             div().col().gap(3.0).p(8.0).children(rows).build(a)\n\
         }) { card_kids.push(body); }",
    )
    .filename("task.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Task` demo with live progress, file chips, and expandable step notes.
pub(super) fn render_task(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let total = TASK_STEPS.len();
    let done = (st.task_done as usize).min(total);
    let ratio = done as f32 / total as f32;
    let chev = if st.task_open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    };

    let progress_bar = div()
        .w(56.0)
        .h(5.0)
        .rounded(3.0)
        .bg(c.border)
        .clip()
        .child(
            div()
                .w(56.0 * ratio)
                .h(5.0)
                .rounded(3.0)
                .bg(if done == total { c.success } else { c.accent })
                .build(arena),
        )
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
        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiTaskToggle))
        .children([
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    if done < total {
                        Spinner::new().size(13.0).color(c.accent).build(arena, t)
                    } else {
                        Icon::new(IconKind::Check)
                            .size(13.0)
                            .color(c.success)
                            .build(arena, t)
                    },
                    text_semibold(
                        arena,
                        "Update heatmap viewport clipping",
                        c.text,
                        t.type_scale.small,
                    ),
                ])
                .build(arena),
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    progress_bar,
                    text_mono(arena, format!("{done}/{total}"), c.text_muted, 10.5),
                    Icon::new(chev)
                        .size(11.0)
                        .color(c.text_muted)
                        .build(arena, t),
                ])
                .build(arena),
        ])
        .build(arena);

    let mut card_kids = vec![header];
    if let Some(body) = arena.collapsible_box(0x7A5C_0001, st.task_open, |arena| {
        let mut rows = Vec::new();
        for (i, step) in TASK_STEPS.iter().enumerate() {
            let is_done = i < done;
            let is_active = i == done;
            let note_open = (st.task_step_open & (1 << i)) != 0;

            let glyph = if is_done {
                div()
                    .row()
                    .items_center()
                    .justify_center()
                    .w(14.0)
                    .h(14.0)
                    .shrink_0()
                    .rounded(7.0)
                    .bg(c.success)
                    .child(
                        Icon::new(IconKind::Check)
                            .size(8.5)
                            .color(c.on_accent)
                            .build(arena, t),
                    )
                    .build(arena)
            } else if is_active {
                Spinner::new().size(13.0).color(c.accent).build(arena, t)
            } else {
                div()
                    .w(13.0)
                    .h(13.0)
                    .shrink_0()
                    .rounded(7.0)
                    .border(1.5, c.border_strong)
                    .build(arena)
            };

            let file_chip = div()
                .row()
                .items_center()
                .gap(4.0)
                .px(6.0)
                .py(2.0)
                .shrink_0()
                .rounded(t.radius.sm)
                .bg(c.canvas)
                .border(1.0, c.border)
                .children([
                    Icon::new(IconKind::File)
                        .size(10.0)
                        .color(c.text_muted)
                        .build(arena, t),
                    text_mono(arena, step.file, c.text_muted, 10.0),
                ])
                .build(arena);

            let row = div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(10.0)
                .py(6.0)
                .rounded(t.radius.sm)
                .bg(if is_active { c.elevated } else { c.surface })
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(
                    crate::page_msg::AiPageMsg::AiTaskStepBase((i as ActionId) as usize),
                ))
                .children([
                    glyph,
                    text(
                        arena,
                        step.title,
                        if is_done { c.text_muted } else { c.text },
                        t.type_scale.small,
                    ),
                    div().grow(1.0).build(arena),
                    file_chip,
                ])
                .build(arena);

            let mut item_kids = vec![row];
            if let Some(note_box) =
                arena.collapsible_box(0x7A5C_E000 ^ i as u64, note_open, |arena| {
                    div()
                        .row()
                        .w_full()
                        .gap(8.0)
                        .pl(28.0)
                        .pr(10.0)
                        .pb(5.0)
                        .children([
                            div().w(1.0).bg(c.border_strong).build(arena),
                            text(arena, step.note, c.text_secondary, t.type_scale.caption),
                        ])
                        .build(arena)
                })
            {
                item_kids.push(note_box);
            }
            rows.push(div().col().w_full().children(item_kids).build(arena));
        }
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
                    Button::new(if done == total {
                        "Restart task"
                    } else {
                        "Advance step"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiTaskAdvance))
                    .build(arena, t),
                    text_mono(
                        arena,
                        "click any step to toggle details",
                        c.text_muted,
                        10.5,
                    ),
                ])
                .build(arena),
        ])
        .build(arena)
}
