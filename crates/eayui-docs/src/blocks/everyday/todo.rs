//! Todo lists: a day that gets shorter, and four corners for what matters.

use super::*;
use eayui_components::Checkbox;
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
    let ring = eayui_core::Canvas::new(62.0, 62.0)
        .paint(|p| {
            p.arc((31.0, 31.0), 30.0, 24.0, -FRAC_PI_2, TAU, c.elevated);
            if share > 0.0 {
                p.arc((31.0, 31.0), 30.0, 24.0, -FRAC_PI_2, TAU * share, c.accent);
            }
        })
        .build(arena);
    let label = text_semibold(arena, label, c.text, 13.0);
    let label = text_no_wrap(arena, label);
    let label = div()
        .row()
        .absolute()
        .inset_all(0.0)
        .items_center()
        .justify_center()
        .child(label)
        .build(arena);
    div()
        .w(62.0)
        .h(62.0)
        .shrink_0()
        .children([ring, label])
        .build(arena)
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
    let title = heading(arena, t, "Thursday", &words, 22.0);
    let count = format!("{ready}/{}", tasks.len());
    let ring = ring(arena, t, share.clamp(0.0, 1.0), &count);
    let mut kids = vec![row(arena, 14.0, vec![title, ring])];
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
        let input = TextInput::new(&draft)
            .placeholder("What else?")
            .field_id(key(cx.i, slot))
            .build(arena, t);
        kids.push(input);
    }
    for (k, (task, note)) in tasks.iter().enumerate() {
        if done[k] && hide {
            continue;
        }
        let act = toggle(cx.i, 8 + k as u64);
        let tick = Checkbox::from_bool(done[k])
            .anim_id(key(cx.i, 21 + k as u64))
            .on_click(act)
            .build(arena, t);
        let color = if done[k] { c.text_muted } else { c.text };
        let name = text_medium(arena, task.as_str(), color, 14.0);
        let layout = TextLayout {
            strikethrough: done[k],
            ..TextLayout::default()
        };
        let name = text_style(arena, name, layout);
        let note = text(arena, *note, c.text_muted, 11.5);
        let words = div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .gap(2.0)
            .cursor(CursorStyle::Pointer)
            .on_click(act)
            .tab_stop(false)
            .children([name, note])
            .build(arena);
        kids.push(row(arena, 12.0, vec![tick, words]));
    }
    kids.push(rule(arena, t));
    let show = if hide { "Show done" } else { "Hide done" };
    let show = button(arena, t, show, ButtonVariant::Ghost, toggle(cx.i, 0));
    let note = if added == MORE {
        "That is all this demo keeps."
    } else {
        "Enter adds a line"
    };
    let note = muted(arena, t, note);
    kids.push(spread(arena, vec![note, show]));
    let card = panel(arena, t, 15.0, kids);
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
    let title = heading(arena, t, "This week", &sub, 21.0);
    let title = div()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .child(title)
        .build(arena);
    let mut top = vec![title];
    if held > 0 {
        let let_go = set(cx.i, 8, 0);
        top.push(button(arena, t, "Let go", ButtonVariant::Ghost, let_go));
    }
    let top = row(arena, 12.0, top);
    let mut cells = Vec::new();
    for (q, (name, why, icon)) in CORNERS.iter().enumerate() {
        let inside: Vec<usize> = (0..JOBS.len()).filter(|k| place[*k] == q).collect();
        let target = held > 0 && place[held - 1] != q;
        let icon = tile(arena, t, *icon, colors[q], 32.0);
        let words = two_lines(arena, t, name, why);
        let count = mono(arena, t, inside.len().to_string());
        let head = row(arena, 10.0, vec![icon, words, count]);
        let jobs = inside
            .iter()
            .map(|&k| {
                let on = held == k + 1;
                let act = set(cx.i, 8, if on { 0 } else { k + 1 });
                chip(arena, t, JOBS[k].0, on, act)
            })
            .collect();
        let jobs = wrapped(arena, 6.0, jobs);
        let mut kids = vec![head, jobs];
        if target {
            let put = set(cx.i, held as u64 - 1, q);
            kids.push(button(
                arena,
                t,
                "Move it here",
                ButtonVariant::Outline,
                put,
            ));
        }
        let edge = if target { colors[q] } else { c.border };
        let cell = div()
            .col()
            .w_full()
            .min_h(168.0)
            .p(16.0)
            .gap(14.0)
            .items_start()
            .rounded(t.radius.lg)
            .bg(c.surface.lerp(colors[q], 0.04))
            .border(1.0, edge)
            .children(kids)
            .build(arena);
        cells.push(cell);
    }
    let grid = if cx.narrow() {
        div().col().w_full().gap(12.0).children(cells).build(arena)
    } else {
        let rows: Vec<NodeId> = cells
            .chunks(2)
            .map(|pair| {
                let pair: Vec<NodeId> = pair
                    .iter()
                    .map(|n| column(arena, 1.0, 0.0, vec![*n]))
                    .collect();
                row(arena, 14.0, pair)
            })
            .collect();
        div().col().w_full().gap(14.0).children(rows).build(arena)
    };
    page(arena, cx, vec![top, grid])
}
