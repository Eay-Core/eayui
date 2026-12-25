//! Events: a programme to plan a day with, and tickets.

use super::*;
use eayui_components::{QrCode, Stepper};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                391,
                "events-programme",
                "Programme",
                "Programme with Your Own Plan",
            ),
            (BlockCategory::Events, "Programmes"),
            "Two days of talks. Tap one to add it to your plan.",
            "Two talks at the same hour cannot both be heard, so the plan says which ones clash. The picks stay when the day changes.",
            &["badge", "button"],
        ),
        programme,
    ),
    (
        entry(
            (
                392,
                "events-tickets",
                "Tickets",
                "Tickets with a Code for the Door",
            ),
            (BlockCategory::Events, "Tickets"),
            "Choose how many of each, pay, and get one code for the whole group.",
            "A group of five or more pays ten percent less, and the block says how many are missing. The code holds the order, so it works without the internet.",
            &["stepper", "qr-code", "button"],
        ),
        tickets,
    ),
];

const DAYS: [&str; 2] = ["Friday", "Saturday"];
/// `(day, hour, title, who, room)`.
const TALKS: [(usize, &str, &str, &str, &str); 9] = [
    (
        0,
        "10:00",
        "Light without glare",
        "Ines Fournier",
        "Big hall",
    ),
    (0, "10:00", "Your first wick", "Tobias Wren", "Workshop"),
    (
        0,
        "11:30",
        "Repair is a business",
        "Mira Halden",
        "Big hall",
    ),
    (
        0,
        "14:00",
        "Clay that does not crack",
        "Anjali Rao",
        "Workshop",
    ),
    (0, "14:00", "Selling by letter", "Marek Dvorak", "Garden"),
    (
        1,
        "10:00",
        "What lamps cost the sea",
        "Nora Lind",
        "Big hall",
    ),
    (1, "11:30", "Blow a glass bell", "Tobias Wren", "Workshop"),
    (1, "11:30", "A shop with no till", "Aiko Sato", "Garden"),
    (1, "14:00", "Lights off, eyes open", "Everybody", "Garden"),
];

fn programme(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let day = pick(arena, cx.i, 0, DAYS.len(), 0);
    let picks: Vec<bool> = (0..TALKS.len())
        .map(|k| flag(arena, cx.i, 4 + k as u64, k == 0 || k == 3))
        .collect();
    let clash = |k: usize| {
        (0..TALKS.len())
            .any(|o| o != k && picks[o] && (TALKS[o].0, TALKS[o].1) == (TALKS[k].0, TALKS[k].1))
    };

    let mut left = vec![];
    let mut hour = "";
    for (k, (on_day, at, title, who, room)) in TALKS.iter().enumerate() {
        if *on_day != day {
            continue;
        }
        if hour != *at {
            hour = at;
            left.push(ui!(arena, t =>
                Text(*at, color: c.text_muted, size: 12.0, family: Mono)
            ));
        }
        let words = two_lines(arena, t, title, &format!("{who} · {room}"));
        let mark = ui!(arena, t =>
            Icon(
                if picks[k] { IconKind::Check } else { IconKind::Plus },
                size: 15.0,
                color: if picks[k] { c.accent } else { c.text_muted },
            )
        );
        left.push(choice(
            arena,
            t,
            (title, picks[k]),
            vec![words, mark],
            toggle(cx.i, 4 + k as u64),
        ));
    }

    let mine: Vec<usize> = (0..TALKS.len()).filter(|&k| picks[k]).collect();
    let mut plan = vec![ui!(arena, t =>
        Text(format!("Your plan, {} talks", mine.len()), color: c.text, size: 15.0, weight: SemiBold)
    )];
    if mine.is_empty() {
        plan.push(ui!(arena, t =>
            Text("Tap a talk to put it here.", color: c.text_muted, size: 13.0)
        ));
    }
    for k in mine {
        let (on_day, at, title, ..) = TALKS[k];
        plan.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    two_lines(arena, t, title, &format!("{} {at}", DAYS[on_day])),
                    if clash(k) {
                        Badge("Same hour", tone: BadgeTone::Warning)
                    }
                ],
            )
        ));
    }
    let plan = card(arena, cx, plan);
    let days = ui!(arena, t =>
        Row(
            gap: 8.0,
            children: [
                for (k, name) in DAYS.iter().enumerate() {
                    chip(arena, t, name, day == k, set(cx.i, 0, k))
                }
            ],
        )
    );
    let kids = vec![
        heading(
            arena,
            t,
            "Two days about light",
            "Bergen, 12 and 13 June. Three rooms, and coffee in the garden.",
            26.0,
        ),
        days,
        split(arena, cx, (left, 1.4), (vec![plan], 1.0)),
    ];
    page(arena, cx, kids)
}

const KINDS: [(&str, &str, u32, usize); 3] = [
    ("Both days", "Talks, workshop and lunch", 180, 2),
    ("One day", "Friday or Saturday", 110, 0),
    ("Student", "Both days, bring your card", 60, 0),
];
/// People from which the group price counts.
const GROUP: usize = 5;

fn tickets(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let counts = [0, 1, 2].map(|k| pick(arena, cx.i, k as u64, 10, KINDS[k].3));
    let people: usize = counts.iter().sum();
    let full: u32 = (0..3).map(|k| KINDS[k].2 * counts[k] as u32).sum();
    let off = if people >= GROUP { full / 10 } else { 0 };
    let total = full - off;

    if flag(arena, cx.i, 5, false) {
        let code = format!("LIGHT-{}-{}-{}-{total}", counts[0], counts[1], counts[2]);
        let kids = vec![
            ui!(arena, t =>
                Row(w_full, justify_center, child: QrCode(code.as_str(), size: 170.0))
            ),
            ui!(arena, t =>
                Row(
                    w_full,
                    justify_center,
                    child: Text(code.clone(), color: c.text_muted, size: 12.0, family: Mono),
                )
            ),
            heading(
                arena,
                t,
                &format!("See you in Bergen, all {people} of you"),
                "Show this code at the door. It is in your mail too.",
                18.0,
            ),
            ui!(arena, t =>
                Button(
                    "Change the order",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: toggle(cx.i, 5),
                )
            ),
        ];
        let ticket = card(arena, cx, kids);
        return over_page(arena, cx, 360.0, ticket);
    }

    let mut kids = vec![heading(
        arena,
        t,
        "Get your tickets",
        "Two days about light, 12 and 13 June in Bergen.",
        20.0,
    )];
    for (k, (name, sub, price, _)) in KINDS.iter().enumerate() {
        let step = |by| Action::from_id(auto_step_action(key(cx.i, k as u64), by));
        let stepper = Stepper::new(counts[k] as i64, 0, 9)
            .on_decrement(step(-1))
            .on_increment(step(1))
            .build(arena, t);
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    two_lines(arena, t, name, &format!("€{price} · {sub}")),
                    stepper,
                ],
            )
        ));
    }
    kids.push(rule(arena, t));
    let group = match people {
        0 => "Children under twelve come in free.".to_string(),
        n if n >= GROUP => format!("Group price: €{off} less."),
        n => format!("{} more for the group price.", GROUP - n),
    };
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                two_lines(arena, t, &format!("{people} people"), &group),
                Text(format!("€{total}"), color: c.text, size: 22.0, weight: SemiBold),
            ],
        )
    ));
    let mut pay = Button::new(if people == 0 {
        "Choose a ticket"
    } else {
        "Pay"
    })
    .full_width(true)
    .disabled(people == 0);
    if people > 0 {
        pay = pay.on_click(toggle(cx.i, 5));
    }
    kids.push(pay.build(arena, t));
    let order = card(arena, cx, kids);
    over_page(arena, cx, 420.0, order)
}
