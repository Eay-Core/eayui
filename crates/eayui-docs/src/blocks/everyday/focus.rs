//! A timer for one task at a time: work, a short break, and a long one after four rounds.

use super::super::navbar::{ask, put};
use super::carousel::clock;
use super::music::play_button;
use super::*;
use eayui_components::{FlipBoard, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (408, "todo-focus", "Focus Timer", "Focus Timer on Flaps"),
        (BlockCategory::TodoList, "Focus"),
        "Twenty-five minutes for one task, then a break.",
        "A round counts for the task you chose. After it comes a short break, and after every fourth round a long one. Skip goes to what comes next, and counts too.",
        &["flip-board", "button"],
    ),
    timer,
)];

/// Name, minutes, and what to do meanwhile.
const MODES: [(&str, f32, &str); 3] = [
    ("Focus", 25.0, "One thing, and nothing else."),
    ("Short break", 5.0, "Stand up. Look out of the window."),
    ("Long break", 15.0, "Four rounds done. Go for a walk."),
];
/// Task, rounds it should take, and rounds done.
const TASKS: [(&str, usize, usize); 3] = [
    ("Write the letter to the harbour", 2, 1),
    ("Sort the lamp drawings", 3, 0),
    ("Answer Nora", 1, 0),
];

fn timer(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mut mode = pick(arena, cx.i, 3, MODES.len(), 0);
    let task = pick(arena, cx.i, 4, TASKS.len(), 0);
    let mut rounds = [0, 1, 2].map(|k| pick(arena, cx.i, 5 + k as u64, 100, TASKS[k].2));
    if let Some(m) = asked(arena, cx.i, 8, MODES.len()) {
        mode = m;
        put(arena, cx.i, 3, mode);
        arena.set_auto_f32(key(cx.i, 1), 0.0);
    }
    let skipped = asked(arena, cx.i, 9, 1).is_some();
    let long = MODES[mode].1 * 60.0;
    let mut at = clock(arena, cx, 0, long);
    if skipped || at >= long {
        if mode == 0 {
            rounds[task] += 1;
            put(arena, cx.i, 5 + task as u64, rounds[task]);
        }
        let all: usize = rounds.iter().sum();
        mode = match mode {
            0 if all.is_multiple_of(4) => 2,
            0 => 1,
            _ => 0,
        };
        put(arena, cx.i, 3, mode);
        arena.set_auto_f32(key(cx.i, 1), 0.0);
        at = 0.0;
    }
    let left = (MODES[mode].1 * 60.0 - at).ceil() as u32;
    let runs = flag(arena, cx.i, 0, false);

    let modes: Vec<_> = MODES
        .iter()
        .enumerate()
        .map(|(k, m)| chip(arena, t, m.0, k == mode, ask(cx.i, 8, k)))
        .collect();
    let room = if cx.narrow() {
        cx.w - 34.0
    } else {
        (cx.w - 82.0) * 0.56
    };
    let size = (room / 3.3).clamp(40.0, 128.0);
    let skip = ui!(arena, t =>
        Button(
            "Skip",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            trailing_icon: IconKind::SkipForward,
            on_click: ask(cx.i, 9, 0),
        )
    );
    let clock = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 20.0,
            children: [
                Row(wrap, justify_center, gap: 8.0, children: [..modes]),
                FlipBoard(format!("{:02}:{:02}", left / 60, left % 60), size: size),
                Text(MODES[mode].2, color: c.text_secondary, size: 14.0),
                Row(
                    items_center,
                    gap: 12.0,
                    children: [play_button(arena, cx, 0), skip],
                ),
            ],
        )
    );

    let mut list = vec![heading(
        arena,
        t,
        "What are you working on?",
        &match rounds.iter().sum::<usize>() {
            1 => "1 round today".to_string(),
            n => format!("{n} rounds today"),
        },
        17.0,
    )];
    for (k, (name, need, _)) in TASKS.iter().enumerate() {
        let done = rounds[k];
        let sub = if done >= *need {
            "Done".to_string()
        } else {
            format!("{done} of {need} rounds")
        };
        let words = two_lines(arena, t, name, &sub);
        let dots = (0..*need).map(|n| {
            let full = n < done;
            let now = k == task && n == done && mode == 0 && runs;
            let color = if full || now {
                c.accent
            } else {
                c.border_strong
            };
            ui!(arena, t =>
                Container(
                    w: 9.0,
                    h: 9.0,
                    shrink_0,
                    rounded: 4.5,
                    bg: if full { color } else { color.with_alpha(0.0) },
                    border: (1.5, color),
                )
            )
        });
        let dots: Vec<_> = dots.collect();
        let dots = ui!(arena, t => Row(shrink_0, gap: 5.0, children: [..dots]));
        let kids = vec![words, dots];
        list.push(choice(arena, t, (name, k == task), kids, set(cx.i, 4, k)));
    }
    let list = card(arena, cx, list);
    let body = split(arena, cx, (vec![clock], 1.3), (vec![list], 1.0));
    page(arena, cx, vec![body])
}
