//! Interactive demos and Rust code snippets for `Plan` and `Queue`.

use std::f32::consts::TAU;

use super::ACT_AI_REPLAY;
use super::state::{
    ACT_AI_PLAN_ADVANCE, ACT_AI_PLAN_DESC, ACT_AI_PLAN_TOGGLE, ACT_AI_QUEUE_ADVANCE,
    ACT_AI_QUEUE_DESC_BASE, ACT_AI_QUEUE_DONE_TOGGLE, ACT_AI_QUEUE_ITEM_BASE,
    ACT_AI_QUEUE_TODO_TOGGLE,
};
use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator, Spinner};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold,
};

fn pulse_alpha(arena: &mut UiArena) -> f32 {
    let phase = arena.loop_phase(1.4);
    0.58 + 0.42 * (0.5 + 0.5 * (phase * TAU).sin())
}

fn done_dot(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    div()
        .row()
        .items_center()
        .justify_center()
        .w(16.0)
        .h(16.0)
        .shrink_0()
        .rounded(8.0)
        .bg(c.success.with_alpha(0.16))
        .border(1.0, c.success.with_alpha(0.5))
        .child(Icon::new(IconKind::Check).size(10.0).color(c.success).build(arena, t))
        .build(arena)
}

fn pending_dot(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    div()
        .w(14.0)
        .h(14.0)
        .shrink_0()
        .rounded(7.0)
        .border(1.5, c.border_strong)
        .build(arena)
}

// ---------------------------------------------------------------------------
// Plan (idx == 9)
// ---------------------------------------------------------------------------

const PLAN_STEPS: [&str; 5] = [
    "Audit legacy layout wrappers and tokens",
    "Replace static stubs with interactive builders",
    "Wire keyboard focus and Enter / Shift+Enter handlers",
    "Verify 600 LOC guardrail and clippy lints",
    "Build release WASM and verify live routes",
];

/// Code snippet displayed under the `Code` tab for `Plan`.
pub(super) fn plan_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Collapsible Plan card with inline progress bar, optional description, and live steps\n\
         if let Some(body) = arena.collapsible_box(PLAN_KEY, plan_open, |arena| {\n\
             div().col().w_full().gap(4.0).p(12.0).children([\n\
                 description_banner,\n\
                 step_rows_column,\n\
             ]).build(arena)\n\
         }) {\n\
             card_kids.push(body);\n\
         }",
    )
    .filename("plan.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Plan` demo (collapsible header + progress bar + description inside body + step rail).
pub(super) fn render_plan(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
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
        .on_click(ACT_AI_PLAN_TOGGLE)
        .children([
            lead_glyph,
            text_semibold(arena, "Plan: upgrade AI component suite", c.text, t.type_scale.small),
            div().grow(1.0).build(arena),
            bar,
            text_mono(
                arena,
                format!("{done}/{total}"),
                if is_running { c.text_secondary } else { c.success },
                11.0,
            ),
            Icon::new(chev).size(12.0).color(c.text_muted).build(arena, t),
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
                    .on_click(ACT_AI_PLAN_ADVANCE)
                    .build(arena, t),
                    Button::new(if st.plan_show_desc {
                        "Hide Description"
                    } else {
                        "Show Description"
                    })
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_AI_PLAN_DESC)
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

// ---------------------------------------------------------------------------
// Queue (idx == 11)
// ---------------------------------------------------------------------------

struct QueueTodo {
    title: &'static str,
    description: Option<&'static str>,
}

const QUEUE_TODOS: [QueueTodo; 5] = [
    QueueTodo {
        title: "Update component registry snapshots",
        description: None,
    },
    QueueTodo {
        title: "Fix the focus ring on the select trigger",
        description: Some("It is clipped by overflow clipping on the outer field wrapper."),
    },
    QueueTodo {
        title: "Add keyboard navigation tests for combobox",
        description: Some("Verify ArrowUp, ArrowDown, Enter, and Escape dismissal paths."),
    },
    QueueTodo {
        title: "Bump WASM cache-busting version",
        description: None,
    },
    QueueTodo {
        title: "Add release notes and changelog entry",
        description: None,
    },
];

/// Code snippet displayed under the `Code` tab for `Queue`.
pub(super) fn queue_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Queue: two spring-collapsible sections (To do + Completed)\n\
         // Click any item circle to move between sections; items with notes expand inline.\n\
         if let Some(todo_body) = arena.collapsible_box(TODO_KEY, todo_open, |arena| {\n\
             div().col().w_full().gap(2.0).children(todo_rows).build(arena)\n\
         }) {\n\
             sections.push(todo_body);\n\
         }",
    )
    .filename("queue.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Queue` demo (spring To do / Completed sections + tactile status rings + inline notes).
pub(super) fn render_queue(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;

    let todo_indices: Vec<usize> = (0..QUEUE_TODOS.len())
        .filter(|i| (st.queue_done_mask & (1 << i)) == 0)
        .collect();
    let done_indices: Vec<usize> = (0..QUEUE_TODOS.len())
        .filter(|i| (st.queue_done_mask & (1 << i)) != 0)
        .collect();
    let active_todo = todo_indices.first().copied();

    let render_item = |arena: &mut UiArena, idx: usize, is_done: bool, is_running: bool| {
        let item = &QUEUE_TODOS[idx];
        let desc_open = (st.queue_desc_open & (1 << idx)) != 0;
        let glyph = if is_done {
            done_dot(arena, t)
        } else if is_running {
            Spinner::new().size(13.0).build(arena, t)
        } else {
            pending_dot(arena, t)
        };
        let status_btn = div()
            .row()
            .items_center()
            .justify_center()
            .w(24.0)
            .h(24.0)
            .shrink_0()
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(ACT_AI_QUEUE_ITEM_BASE + idx as ActionId)
            .child(glyph)
            .build(arena);

        let title_fg = if is_done {
            c.text_muted
        } else if is_running {
            c.text.with_alpha(pulse_alpha(arena))
        } else {
            c.text_secondary
        };

        let mut row_kids = vec![
            status_btn,
            text(arena, item.title, title_fg, t.type_scale.small),
            div().grow(1.0).build(arena),
        ];
        if is_running {
            row_kids.push(text_mono(arena, "Active", c.accent, 10.0));
        }
        if item.description.is_some() {
            let chev = if desc_open {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            };
            row_kids.push(
                div()
                    .row()
                    .items_center()
                    .justify_center()
                    .w(22.0)
                    .h(22.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(ACT_AI_QUEUE_DESC_BASE + idx as ActionId)
                    .child(Icon::new(chev).size(11.0).color(c.text_muted).build(arena, t))
                    .build(arena),
            );
        }

        let header = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .px(8.0)
            .py(5.0)
            .rounded(8.0)
            .bg(if is_running { c.elevated } else { c.surface })
            .hover_bg(c.hover)
            .children(row_kids)
            .build(arena);

        let mut col_kids = vec![header];
        if let Some(desc) = item.description
            && let Some(desc_box) =
                arena.collapsible_box(0x90E0_D000 ^ idx as u64, desc_open, |arena| {
                    div()
                        .row()
                        .w_full()
                        .pl(38.0)
                        .pr(10.0)
                        .pb(6.0)
                        .gap(8.0)
                        .children([
                            div().w(2.0).bg(c.border_strong).build(arena),
                            text(arena, desc, c.text_muted, t.type_scale.caption),
                        ])
                        .build(arena)
                })
        {
            col_kids.push(desc_box);
        }
        div().col().w_full().children(col_kids).build(arena)
    };

    let section_header =
        |arena: &mut UiArena, dot: NodeId, label: String, open: bool, act: ActionId| {
            let chev = if open {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            };
            div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(12.0)
                .py(9.0)
                .hover_bg(c.hover)
                .on_click(act)
                .children([
                    dot,
                    text_medium(arena, label, c.text, t.type_scale.small),
                    div().grow(1.0).build(arena),
                    Icon::new(chev).size(11.0).color(c.text_muted).build(arena, t),
                ])
                .build(arena)
        };

    let todo_dot = pending_dot(arena, t);
    let todo_head = section_header(
        arena, todo_dot, format!("{} to do", todo_indices.len()), st.queue_todo_open,
        ACT_AI_QUEUE_TODO_TOGGLE,
    );
    let mut card_kids = vec![todo_head];
    if let Some(todo_body) = arena.collapsible_box(0x90E0_0001, st.queue_todo_open, |arena| {
        let rows: Vec<NodeId> = if todo_indices.is_empty() {
            vec![div().px(36.0).py(6.0).child(text(arena, "All tasks completed.", c.text_muted, 12.0)).build(arena)]
        } else {
            todo_indices
                .iter()
                .map(|idx| render_item(arena, *idx, false, active_todo == Some(*idx)))
                .collect()
        };
        div().col().w_full().gap(2.0).px(6.0).pb(8.0).children(rows).build(arena)
    }) {
        card_kids.push(todo_body);
    }

    card_kids.push(Separator::horizontal().build(arena, t));

    let done_dot_n = done_dot(arena, t);
    let done_head = section_header(
        arena, done_dot_n, format!("{} completed", done_indices.len()), st.queue_done_open,
        ACT_AI_QUEUE_DONE_TOGGLE,
    );
    card_kids.push(done_head);
    if let Some(done_body) = arena.collapsible_box(0x90E0_0002, st.queue_done_open, |arena| {
        let rows: Vec<NodeId> = if done_indices.is_empty() {
            vec![div().px(36.0).py(6.0).child(text(arena, "No completed tasks yet.", c.text_muted, 12.0)).build(arena)]
        } else {
            done_indices
                .iter()
                .map(|idx| render_item(arena, *idx, true, false))
                .collect()
        };
        div()
            .col()
            .w_full()
            .gap(2.0)
            .px(6.0)
            .pb(8.0)
            .children(rows)
            .build(arena)
    }) {
        card_kids.push(done_body);
    }

    let queue_card = div()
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
            Button::new(if todo_indices.is_empty() {
                "Reset Queue"
            } else {
                "Complete Active Task"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(if todo_indices.is_empty() {
                ACT_AI_REPLAY
            } else {
                ACT_AI_QUEUE_ADVANCE
            })
            .build(arena, t),
            text(
                arena,
                format!("Click any circle to toggle · {}/{} done", done_indices.len(), QUEUE_TODOS.len()),
                c.text_muted,
                11.0,
            ),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(10.0)
        .children([queue_card, controls])
        .build(arena)
}
