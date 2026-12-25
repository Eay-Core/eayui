//! Todo lists: a day that gets shorter, and four corners for what matters.

use super::*;
use eayui_components::Checkbox;
use eayui_components::ui;
use eayui_core::text::TextLayout;
use eayui_core::text_style;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (360, "todo-today", "Today", "Today, One Line at a Time"),
            (BlockCategory::TodoList, "Lists"),
            "Type, press Enter, and tick it off.",
            "The ring counts new lines too. Done lines can be hidden, and clearing starts the day again.",
            &["checkbox", "text-input", "canvas", "button"],
        ),
        today,
    ),
    (
        entry(
            (
                361,
                "todo-matrix",
                "Four Corners",
                "Four Corners of Priority",
            ),
            (BlockCategory::TodoList, "Boards"),
            "Now, later, hand over or drop: every task has one corner.",
            "Choose a task, then tap the corner it belongs to. The counts follow.",
            &["button"],
        ),
        matrix,
    ),
];

const TASKS: [(&str, &str); 4] = [
    ("Order more clay", "Before noon"),
    ("Call the glass blower", "Anna, about the night lamp"),
    ("Photograph number 114", "Daylight is best"),
    ("Water the lemon tree", "Two cans"),
];
/// The most lines that can be added.
const MORE: usize = 4;

/// Ring filled up to `share` with `label` in its middle.
fn ring(arena: &mut UiArena, t: &EayTheme, share: f32, label: &str) -> NodeId {
    use std::f32::consts::{FRAC_PI_2, TAU};
    let c = &t.colors;
    ui!(arena, t =>
        Container(
            w: 62.0,
            h: 62.0,
            shrink_0,
            children: [
                eayui_core::Canvas::new(62.0, 62.0).paint(|p| {
                    p.arc((31.0, 31.0), 30.0, 24.0, -FRAC_PI_2, TAU, c.elevated);
                    if share > 0.0 {
                        p.arc((31.0, 31.0), 30.0, 24.0, -FRAC_PI_2, TAU * share, c.accent);
                    }
                }),
                Row(
                    absolute,
                    inset_all: 0.0,
                    items_center,
                    justify_center,
                    child: Text(label, color: c.text, size: 13.0, weight: SemiBold, no_wrap),
                ),
            ],
        )
    )
}

fn today(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let hide = flag(arena, cx.i, 0, false);
    let added = pick(arena, cx.i, 1, MORE + 1, 0);
    let mut tasks: Vec<(String, &str)> = TASKS.map(|(a, b)| (a.to_string(), b)).to_vec();
    for k in 0..added {
        tasks.push((typed(arena, cx, 2 + k as u64, ""), "Added today"));
    }
    let done: Vec<bool> = (0..tasks.len())
        .map(|k| flag(arena, cx.i, 8 + k as u64, k == 0))
        .collect();
    let ready = done.iter().filter(|d| **d).count();
    let share = arena.animate_spring(key(cx.i, 20), ready as f32 / tasks.len() as f32);

    let left = tasks.len() - ready;
    let words = match left {
        0 => "All done. Go outside.".to_string(),
        1 => "One thing left".to_string(),
        n => format!("{n} things left"),
    };
    let count = format!("{ready}/{}", tasks.len());
    let mut kids = vec![ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 14.0,
            children: [
                heading(arena, t, "Thursday", &words, 22.0),
                ring(arena, t, share.clamp(0.0, 1.0), &count),
            ],
        )
    )];
    if added < MORE {
        let slot = 2 + added as u64;
        let draft = typed(arena, cx, slot, "");
        let add = Action::from_id(auto_step_action(key(cx.i, 1), 1));
        let filled = !draft.trim().is_empty();
        arena.set_auto_field_submit(key(cx.i, slot), true, filled.then(|| add.id()));
        // The next line takes over the focus.
        if added > 0 && arena.is_auto_field_focused(key(cx.i, slot - 1)) {
            arena.focus_auto_field(key(cx.i, slot));
        }
        let input = ui!(arena, t =>
            TextInput(&draft, placeholder: "What else?", field_id: key(cx.i, slot))
        );
        kids.push(input);
    }
    for (k, (task, note)) in tasks.iter().enumerate() {
        if done[k] && hide {
            continue;
        }
        let act = toggle(cx.i, 8 + k as u64);
        let color = if done[k] { c.text_muted } else { c.text };
        let name = ui!(arena, t => Text(task.as_str(), color: color, size: 14.0, weight: Medium));
        let layout = TextLayout {
            strikethrough: done[k],
            ..TextLayout::default()
        };
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Checkbox::from_bool(done[k]).anim_id(key(cx.i, 21 + k as u64)).on_click(act),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 2.0,
                        cursor: CursorStyle::Pointer,
                        on_click: act,
                        tab_stop: (false,),
                        children: [
                            text_style(arena, name, layout),
                            Text(*note, color: c.text_muted, size: 11.5),
                        ],
                    ),
                ],
            )
        ));
    }
    kids.push(rule(arena, t));
    let show = if hide { "Show done" } else { "Hide done" };
    let note = if added == MORE {
        "That is all this demo keeps."
    } else {
        "Enter adds a line"
    };
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text(note, color: c.text_muted, size: 12.0),
                Button(
                    show,
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: toggle(cx.i, 0),
                ),
            ],
        )
    ));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 15.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 440.0, card)
}

const CORNERS: [(&str, &str, IconKind); 4] = [
    ("Do now", "Matters and cannot wait", IconKind::Zap),
    ("Plan", "Matters, has time", IconKind::Calendar),
    ("Hand over", "Urgent, not yours", IconKind::Users),
    ("Drop", "Neither", IconKind::Trash),
];
const JOBS: [(&str, usize); 7] = [
    ("Fix the kiln door", 0),
    ("Answer the museum", 0),
    ("Draw the spring lamp", 1),
    ("New photos", 1),
    ("Print labels", 2),
    ("Sort old boxes", 3),
    ("Compare printers", 3),
];

fn matrix(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // The task in hand, plus one.
    let held = pick(arena, cx.i, 8, JOBS.len() + 1, 0);
    let place: Vec<usize> = (0..JOBS.len())
        .map(|k| pick(arena, cx.i, k as u64, CORNERS.len(), JOBS[k].1))
        .collect();
    let colors = [c.danger, c.info, c.warning, c.text_muted];
    let sub = match held {
        0 => "Choose a task to move it".to_string(),
        k => format!("Where does \"{}\" go?", JOBS[k - 1].0),
    };
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                Container(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    child: heading(arena, t, "This week", &sub, 21.0),
                ),
                if held > 0 {
                    let let_go = set(cx.i, 8, 0);
                    Button(
                        "Let go",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: let_go,
                    )
                }
            ],
        )
    );
    let mut cells = Vec::new();
    for (q, (name, why, icon)) in CORNERS.iter().enumerate() {
        let inside: Vec<usize> = (0..JOBS.len()).filter(|k| place[*k] == q).collect();
        let target = held > 0 && place[held - 1] != q;
        let edge = if target { colors[q] } else { c.border };
        let cell = ui!(arena, t =>
            Column(
                w_full,
                min_h: 168.0,
                p: 16.0,
                gap: 14.0,
                items_start,
                rounded: t.radius.lg,
                bg: c.surface.lerp(colors[q], 0.04),
                border: (1.0, edge),
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            tile(arena, t, *icon, colors[q], 32.0),
                            two_lines(arena, t, name, why),
                            Text(
                                inside.len().to_string(),
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                                no_wrap,
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        gap: 6.0,
                        children: [
                            for &k in inside.iter() {
                                let on = held == k + 1;
                                let act = set(cx.i, 8, if on { 0 } else { k + 1 });
                                chip(arena, t, JOBS[k].0, on, act)
                            }
                        ],
                    ),
                    if target {
                        let put = set(cx.i, held as u64 - 1, q);
                        Button(
                            "Move it here",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: put,
                        )
                    }
                ],
            )
        );
        cells.push(cell);
    }
    let grid = if cx.narrow() {
        ui!(arena, t => Column(w_full, gap: 12.0, children: [..cells]))
    } else {
        ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                children: [
                    for pair in cells.chunks(2) {
                        Row(
                            w_full,
                            items_center,
                            gap: 14.0,
                            children: [
                                for n in pair.iter() {
                                    Column(
                                        grow: 1.0,
                                        basis_0,
                                        min_w: 0.0,
                                        gap: 0.0,
                                        children: [*n],
                                    )
                                }
                            ],
                        )
                    }
                ],
            )
        )
    };
    page(arena, cx, vec![top, grid])
}
