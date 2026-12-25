//! Who works when: a week of shifts that says what is still wrong with it.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            413,
            "team-shifts",
            "Shifts",
            "Week of Shifts That Checks Itself",
        ),
        (BlockCategory::Team, "Schedules"),
        "Tap a day to go from off to early to late.",
        "Every day needs somebody early and somebody late, nobody works more than five days, and a late evening is never followed by an early morning. The week can be shared once all of that is true.",
        &["avatar", "badge", "button"],
    ),
    shifts,
)];

const PEOPLE: [&str; 4] = ["Nora Lind", "Tomas Reyes", "Aiko Sato", "Ben Adeyemi"];
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const EARLY: usize = 1;
const LATE: usize = 2;
const NAMES: [&str; 3] = ["off", "early", "late"];
/// The week as it starts, with two things wrong.
const PLAN: [[usize; 7]; 4] = [
    [EARLY, EARLY, EARLY, EARLY, EARLY, 0, 0],
    [0, 0, LATE, LATE, LATE, LATE, 0],
    [LATE, LATE, 0, 0, 0, EARLY, EARLY],
    [0, 0, LATE, EARLY, 0, 0, 0],
];

/// Everything that is wrong with `week`, in plain words.
fn problems(week: &[[usize; 7]; 4]) -> Vec<String> {
    let mut out = Vec::new();
    for (d, day) in DAYS.iter().enumerate() {
        for shift in [EARLY, LATE] {
            if week.iter().all(|person| person[d] != shift) {
                out.push(format!("{day} has nobody {}", NAMES[shift]));
            }
        }
    }
    for (person, name) in week.iter().zip(PEOPLE) {
        let name = name.split(' ').next().unwrap_or(name);
        let days = person.iter().filter(|s| **s > 0).count();
        if days > 5 {
            out.push(format!("{name} works {days} days"));
        }
        for d in 1..7 {
            if (person[d - 1], person[d]) == (LATE, EARLY) {
                let (from, to) = (DAYS[d - 1], DAYS[d]);
                out.push(format!("{name} is late on {from} and early on {to}"));
            }
        }
    }
    out
}

fn shifts(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mut week = PLAN;
    for (p, person) in week.iter_mut().enumerate() {
        for (d, shift) in person.iter_mut().enumerate() {
            *shift = pick(arena, cx.i, (p * 7 + d) as u64, 3, *shift);
        }
    }
    let wrong = problems(&week);
    if flag(arena, cx.i, 28, false) {
        return finished(
            arena,
            cx,
            (IconKind::CalendarCheck, c.success),
            (
                "The week is out",
                "All four have it on their phones by now.",
            ),
            ("Change it again", toggle(cx.i, 28)),
        );
    }

    let narrow = cx.narrow();
    let (name_w, gap) = if narrow { (54.0, 3.0) } else { (150.0, 6.0) };
    let mut rows = Vec::new();
    let days: Vec<_> = DAYS
        .iter()
        .map(|day| {
            let short = if narrow { &day[..1] } else { &day[..3] };
            ui!(arena, t =>
                Row(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    justify_center,
                    child: Text(short, color: c.text_muted, size: 12.0, weight: Medium),
                )
            )
        })
        .collect();
    rows.push(ui!(arena, t =>
        Row(
            w_full,
            gap: gap,
            children: [Container(w: name_w, shrink_0), ..days],
        )
    ));
    for (p, person) in week.iter().enumerate() {
        let first = PEOPLE[p].split(' ').next().unwrap_or("");
        let count = person.iter().filter(|s| **s > 0).count();
        let who = if narrow {
            ui!(arena, t => Text(first, color: c.text, size: 12.5, weight: Medium, no_wrap))
        } else {
            let sub = format!("{} hours", count * 8);
            ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    children: [
                        Avatar(PEOPLE[p], custom_size: 30.0),
                        two_lines(arena, t, first, &sub),
                    ],
                )
            )
        };
        let cells: Vec<_> = person
            .iter()
            .enumerate()
            .map(|(d, &shift)| {
                let (fg, bg, edge) = match shift {
                    EARLY => (
                        c.warning,
                        c.warning.with_alpha(0.16),
                        c.warning.with_alpha(0.4),
                    ),
                    LATE => (c.info, c.info.with_alpha(0.16), c.info.with_alpha(0.4)),
                    _ => (c.text_muted, c.surface, c.border),
                };
                let act = set(cx.i, (p * 7 + d) as u64, (shift + 1) % 3);
                let label = format!("{first}, {}: {}", DAYS[d], NAMES[shift]);
                let icon = match shift {
                    EARLY => IconKind::Sun,
                    LATE => IconKind::Moon,
                    _ => IconKind::Minus,
                };
                ui!(arena, t =>
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        h: if narrow { 38.0 } else { 52.0 },
                        items_center,
                        justify_center,
                        gap: 3.0,
                        rounded: t.radius.md,
                        bg: bg,
                        border: (1.0, edge),
                        cursor: CursorStyle::Pointer,
                        press_effect: act,
                        on_click: act,
                        accessible: Accessible::new(AccessRole::Button, label),
                        children: [
                            Icon(icon, size: 15.0, color: fg),
                            if !narrow && shift > 0 {
                                Text(NAMES[shift], color: fg, size: 11.0, weight: Medium)
                            }
                        ],
                    )
                )
            })
            .collect();
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: gap,
                children: [
                    Container(w: name_w, shrink_0, child: who),
                    ..cells,
                ],
            )
        ));
    }
    let grid = ui!(arena, t => Column(w_full, gap: gap, children: [..rows]));

    let mut notes = Vec::new();
    for words in &wrong {
        notes.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    Icon(IconKind::AlertTriangle, size: 16.0, color: c.warning),
                    Text(words.as_str(), color: c.text, size: 13.0),
                ],
            )
        ));
    }
    if wrong.is_empty() {
        notes.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    Icon(IconKind::CircleCheck, size: 16.0, color: c.success),
                    Text("Everybody can live with this week.", color: c.text, size: 13.0),
                ],
            )
        ));
    }
    let label = match wrong.len() {
        0 => "Share the week".to_string(),
        1 => "1 thing to fix".to_string(),
        n => format!("{n} things to fix"),
    };
    notes.push(ui!(arena, t =>
        Row(
            child: Button(label, disabled: !wrong.is_empty(), on_click: toggle(cx.i, 28)),
        )
    ));
    let notes = card(arena, cx, notes);
    let title = heading(
        arena,
        t,
        "Lamp House, next week",
        "The sun is the early shift, from 7 to 15. The moon is the late one, from 14 to 22.",
        22.0,
    );
    page(arena, cx, vec![title, grid, notes])
}
