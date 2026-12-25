//! Finding the evening on which most people can come.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            419,
            "calendar-common-day",
            "Common Day",
            "Day That Works for Most",
        ),
        (BlockCategory::Calendar, "Polls"),
        "Six evenings, four friends, and you.",
        "Tap the evenings you can come. The one that suits the most people is marked as you go, and it can be fixed with one tap, which also says who will miss it.",
        &["avatar", "badge", "button"],
    ),
    common,
)];

const FRIENDS: [&str; 4] = ["Nora Lind", "Tomas Reyes", "Aiko Sato", "Ben Adeyemi"];
/// Day, date, and which of the friends can come.
const EVENINGS: [(&str, &str, [bool; 4]); 6] = [
    ("Monday", "4 May", [true, false, false, true]),
    ("Wednesday", "6 May", [true, true, false, true]),
    ("Thursday", "7 May", [false, true, true, false]),
    ("Friday", "8 May", [true, true, true, false]),
    ("Saturday", "9 May", [false, false, true, true]),
    ("Tuesday", "12 May", [true, false, true, false]),
];

/// The evening most can come to, the earliest when several are as good.
fn best(counts: &[usize; 6]) -> usize {
    (0..6).rev().max_by_key(|&k| counts[k]).unwrap_or(0)
}

fn common(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let you: [bool; 6] = std::array::from_fn(|k| flag(arena, cx.i, k as u64, false));
    let counts: [usize; 6] =
        std::array::from_fn(|k| EVENINGS[k].2.iter().filter(|b| **b).count() + usize::from(you[k]));
    let top = best(&counts);
    let (day, date, can) = EVENINGS[top];
    if flag(arena, cx.i, 6, false) {
        let mut out: Vec<&str> = FRIENDS
            .iter()
            .zip(can)
            .filter(|(_, can)| !can)
            .filter_map(|(name, _)| name.split(' ').next())
            .collect();
        if !you[top] {
            out.push("You");
        }
        let sub = match out.as_slice() {
            [] => "Everybody can come.".to_string(),
            names => format!("Cannot come: {}.", names.join(", ")),
        };
        return finished(
            arena,
            cx,
            (IconKind::CalendarCheck, c.success),
            (&format!("Dinner on {day}, {date}"), &sub),
            ("Look for another day", toggle(cx.i, 6)),
        );
    }

    let mut rows = Vec::new();
    for (k, (day, date, can)) in EVENINGS.iter().enumerate() {
        let on = you[k];
        let mut faces = Vec::new();
        for (name, _) in FRIENDS.iter().zip(can).filter(|(_, can)| **can) {
            faces.push(ui!(arena, t => Avatar(*name, custom_size: 26.0)));
        }
        if on {
            faces.push(
                ui!(arena, t => Avatar("You", custom_size: 26.0, bg: c.accent, fg: c.on_accent)),
            );
        }
        let kids = vec![
            mark(arena, t, on),
            two_lines(arena, t, day, date),
            ui!(arena, t =>
                Row(
                    items_center,
                    shrink_0,
                    gap: 4.0,
                    children: [
                        if k == top && !cx.narrow() {
                            Badge("Best so far", tone: BadgeTone::Success)
                        }
                        ..faces,
                        Row(
                            w: 34.0,
                            justify_end,
                            child: Text(
                                format!("{}/5", counts[k]),
                                color: if k == top { c.success } else { c.text_muted },
                                size: 12.5,
                                weight: Medium,
                                no_wrap,
                            ),
                        ),
                    ],
                )
            ),
        ];
        let label = format!("{day}, {date}");
        rows.push(choice(arena, t, (&label, on), kids, toggle(cx.i, k as u64)));
    }
    let title = heading(
        arena,
        t,
        "Dinner at the workshop",
        "Tap the evenings you can come. The others have already answered.",
        22.0,
    );
    let list = ui!(arena, t => Column(w_full, gap: 8.0, children: [..rows]));
    let fix = ui!(arena, t =>
        Row(
            child: Button(
                format!("Fix {day}, {date}"),
                leading_icon: IconKind::CalendarCheck,
                on_click: toggle(cx.i, 6),
            ),
        )
    );
    page(arena, cx, vec![title, list, fix])
}
