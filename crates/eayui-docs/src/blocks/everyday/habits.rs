//! A week of small habits, each with a goal and a streak.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (415, "todo-habits", "Habits", "Week of Habits with Streaks"),
        (BlockCategory::TodoList, "Habits"),
        "Four habits, seven days, and how long each one has lasted.",
        "Tap a day to mark it. The days in a row count back from today, and today only breaks them once it is over. Days that have not come yet cannot be marked.",
        &["icon", "badge"],
    ),
    habits,
)];

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
/// Friday.
const TODAY: usize = 4;
/// Name, icon, days a week, days in a row before Monday, and the days done, Monday first.
const HABITS: [(&str, IconKind, usize, usize, [bool; 7]); 4] = [
    ("Read ten pages", IconKind::BookOpen, 7, 9, days(0b1111)),
    ("Walk to work", IconKind::Footprints, 5, 0, days(0b1011)),
    ("In bed by eleven", IconKind::Moon, 6, 2, days(0b0110)),
    ("Water the plants", IconKind::Leaf, 2, 0, days(0b0001)),
];

/// The lowest bit is Monday.
const fn days(bits: u8) -> [bool; 7] {
    let mut out = [false; 7];
    let mut d = 0;
    while d < 7 {
        out[d] = bits >> d & 1 == 1;
        d += 1;
    }
    out
}

/// Days in a row up to today, with `before` from the weeks before this one.
fn streak(done: &[bool; 7], before: usize) -> usize {
    // Today is not over, so it only counts when it is done.
    let end = if done[TODAY] { TODAY + 1 } else { TODAY };
    let run = done[..end].iter().rev().take_while(|d| **d).count();
    if run == end { run + before } else { run }
}

fn habits(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let narrow = cx.narrow();
    let side = if narrow { 30.0 } else { 36.0 };
    let (mut reached, mut rows) = (0, Vec::new());
    for (h, (name, icon, goal, before, start)) in HABITS.iter().enumerate() {
        let slot = |d: usize| (h * 7 + d) as u64;
        let done: [bool; 7] = std::array::from_fn(|d| flag(arena, cx.i, slot(d), start[d]));
        let count = done.iter().filter(|d| **d).count();
        let met = count >= *goal;
        reached += usize::from(met);
        let run = streak(&done, *before);
        let row = match run {
            0 => "starts again today".to_string(),
            1 => "1 day in a row".to_string(),
            n => format!("{n} days in a row"),
        };
        let color = c.chart[h];
        let mut dots = Vec::new();
        for (d, day) in DAYS.iter().enumerate() {
            let on = done[d];
            let (bg, edge) = match (on, d == TODAY) {
                (true, _) => (color, color),
                (false, true) => (c.canvas, c.text),
                _ => (c.canvas, c.border),
            };
            let look = ui!(arena, t =>
                Row(
                    w: side,
                    h: side,
                    shrink_0,
                    items_center,
                    justify_center,
                    rounded: side,
                    bg: bg,
                    border: (1.0, edge),
                    children: [
                        if on {
                            Icon(IconKind::Check, size: 15.0, color: c.canvas)
                        }
                        if !on {
                            Text(
                                &day[..1],
                                color: if d > TODAY { c.border_strong } else { c.text_muted },
                                size: 12.0,
                                weight: Medium,
                            )
                        }
                    ],
                )
            );
            // Tomorrow cannot be done today.
            if d > TODAY {
                dots.push(look);
                continue;
            }
            let act = toggle(cx.i, slot(d));
            let label = format!("{name}, {day}: {}", if on { "done" } else { "not done" });
            dots.push(ui!(arena, t =>
                Container(
                    rounded: side,
                    cursor: CursorStyle::Pointer,
                    press_effect: act,
                    on_click: act,
                    accessible: Accessible::new(AccessRole::Button, label).selected(on),
                    child: look,
                )
            ));
        }
        let sub = format!("{count} of {goal} this week, {row}");
        let who = ui!(arena, t =>
            Row(
                w_full,
                shrink: 1.0,
                min_w: 0.0,
                items_center,
                gap: 12.0,
                children: [
                    tile(arena, t, *icon, color, 38.0),
                    two_lines(arena, t, name, &sub),
                    if met {
                        Icon(IconKind::Trophy, size: 17.0, color: c.success)
                    }
                ],
            )
        );
        let dots = ui!(arena, t =>
            Row(gap: if narrow { 6.0 } else { 8.0 }, shrink_0, children: [..dots])
        );
        rows.push(if narrow {
            ui!(arena, t => Column(w_full, gap: 12.0, children: [who, dots]))
        } else {
            ui!(arena, t => Row(w_full, items_center, gap: 14.0, children: [who, dots]))
        });
    }
    let sub = match reached {
        0 => "It is Friday. No goal reached yet.".to_string(),
        4 => "It is Friday, and every goal is reached.".to_string(),
        n => format!("It is Friday. {n} of 4 goals reached."),
    };
    let top = heading(arena, t, "This week", &sub, 22.0);
    let list = card(arena, cx, rows);
    page(arena, cx, vec![top, list])
}
