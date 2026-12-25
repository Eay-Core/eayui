//! Counting down to an evening, with a seat and a reminder.

use super::*;
use eayui_components::{FlipBoard, ui};
use std::time::Duration;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            409,
            "events-countdown",
            "Countdown",
            "Countdown to the Opening Night",
        ),
        (BlockCategory::Events, "Countdowns"),
        "Days, hours, minutes and seconds on flaps.",
        "Keep a seat and choose when to be reminded. The line at the bottom says in words what will happen.",
        &["flip-board", "button"],
    ),
    opening,
)];

/// Seconds from the first look to the opening.
const UNTIL: u32 = ((12 * 24 + 7) * 60 + 42) * 60 + 30;
/// A reminder on its button and in a sentence.
const REMIND: [(&str, &str); 3] = [
    ("A week before", "a week before"),
    ("The day before", "the day before"),
    ("One hour before", "one hour before"),
];

/// `words` as a list in a sentence.
fn and(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_string(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

fn opening(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let into_second = Duration::from_nanos(arena.now.subsec_nanos().into());
    arena.redraw_after(Duration::from_secs(1) - into_second);
    let left = UNTIL.saturating_sub(arena.now.as_secs() as u32);
    let parts = [
        ("days", left / 86_400),
        ("hours", left / 3_600 % 24),
        ("minutes", left / 60 % 60),
        ("seconds", left % 60),
    ];
    let coming = flag(arena, cx.i, 0, false);
    let when = [0, 1, 2].map(|k| flag(arena, cx.i, 1 + k, k == 1));

    let room = cx.w - if cx.narrow() { 34.0 } else { 58.0 };
    let gap = if cx.narrow() { 10.0 } else { 22.0 };
    // Two places for each of the four numbers.
    let size = ((room - gap * 3.0) / (4.0 * 1.42)).clamp(30.0, 104.0);
    let parts = parts.map(|(name, n)| {
        ui!(arena, t =>
            Column(
                items_center,
                gap: 8.0,
                children: [
                    FlipBoard(format!("{n:02}"), size: size),
                    Text(name, color: c.text_muted, size: 12.0),
                ],
            )
        )
    });
    let high = if cx.narrow() { 130.0 } else { 170.0 };
    let title = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 6.0,
            children: [
                Text(
                    "The Lamp House opens",
                    color: c.text,
                    size: if cx.narrow() { 24.0 } else { 32.0 },
                    weight: SemiBold,
                ),
                Text("Friday at eight, Mill Lane 22", color: c.text_secondary, size: 14.0),
            ],
        )
    );
    let mut chips = Vec::new();
    for (k, (label, _)) in REMIND.iter().enumerate() {
        chips.push(chip(arena, t, label, when[k], toggle(cx.i, 1 + k as u64)));
    }
    let mails: Vec<_> = REMIND
        .iter()
        .zip(when)
        .filter(|(_, on)| *on)
        .map(|(r, _)| r.1)
        .collect();
    let words = match (coming, mails.is_empty()) {
        (false, _) => "Entry is free. There are 80 seats.".to_string(),
        (true, true) => "Your seat is kept. We will not write to you.".to_string(),
        (true, false) => format!("Your seat is kept. We write to you {}.", and(&mails)),
    };
    let kids = vec![
        scenery(arena, 2, high, t.radius.lg),
        title,
        ui!(arena, t => Row(w_full, justify_center, gap: gap, children: [..parts])),
        ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 14.0,
                children: [
                    Button(
                        if coming { "I cannot come" } else { "Keep a seat for me" },
                        variant: if coming { ButtonVariant::Outline } else { ButtonVariant::Primary },
                        on_click: toggle(cx.i, 0),
                    ),
                    if coming {
                        Row(wrap, justify_center, gap: 8.0, children: [..chips])
                    }
                    Text(words, color: c.text_muted, size: 13.0, align: Center),
                ],
            )
        ),
    ];
    page(arena, cx, kids)
}
