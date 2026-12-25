//! Forms: a booking in three steps and a short feedback form.

use super::*;
use eayui_components::{
    Checkbox, RadioGroup, RadioItem, StepItem, StepStatus, Stepper, Steps, TextArea, ui,
};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                312,
                "form-cabin-booking",
                "Cabin Booking",
                "Cabin Booking in Three Steps",
            ),
            (BlockCategory::Forms, "Bookings"),
            "Dates, guests and extras on separate steps with a running total.",
            "The total on the last step is worked out from the earlier answers. Going back keeps everything that was filled in.",
            &["steps", "stepper", "radio-group"],
        ),
        booking,
    ),
    (
        entry(
            (
                313,
                "form-quick-feedback",
                "Quick Feedback",
                "Quick Feedback Form",
            ),
            (BlockCategory::Forms, "Surveys and feedback"),
            "Five stars, a few reasons and one optional sentence.",
            "The reasons change with the score: what went well for a high one, what got in the way for a low one.",
            &["text-area", "button"],
        ),
        feedback,
    ),
];

const STAYS: [(&str, &str, u32); 3] = [
    ("Weekend", "Friday to Sunday", 2),
    ("Midweek", "Monday to Thursday", 3),
    ("Full week", "Saturday to Saturday", 7),
];
const EXTRAS: [(&str, &str, u32); 3] = [
    ("Firewood", "Enough for every evening", 18),
    ("Rowing boat", "Two oars, one bucket", 35),
    ("Breakfast basket", "Bread, eggs and jam", 24),
];
const NIGHT: u32 = 96;

fn booking(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let step = pick(arena, cx.i, 0, 4, 0);
    let stay = pick(arena, cx.i, 1, STAYS.len(), 0);
    let guests = arena.auto_int(key(cx.i, 2), 2, 1, 6);
    let dogs = arena.auto_int(key(cx.i, 3), 0, 0, 2);
    let extras: Vec<bool> = (0..EXTRAS.len())
        .map(|k| flag(arena, cx.i, 6 + k as u64, k == 0))
        .collect();
    let picked = EXTRAS.iter().zip(&extras).filter(|(_, on)| **on);
    let total = NIGHT * STAYS[stay].2 + picked.map(|(e, _)| e.2).sum::<u32>();

    let names = ["When", "Who", "Extras"];
    let next = ["Continue", "Continue", "Book the cabin", "Start over"][step];
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 18.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(
                    arena,
                    t,
                    "Lakeside cabin",
                    &format!("€{NIGHT} a night, wood stove included."),
                    19.0,
                ),
                Steps(
                    names.iter().enumerate().map(|(k, name)| {
                        let status = match k.cmp(&step) {
                            std::cmp::Ordering::Less => StepStatus::Completed,
                            std::cmp::Ordering::Equal => StepStatus::Current,
                            std::cmp::Ordering::Greater => StepStatus::Upcoming,
                        };
                        StepItem::new(*name, status).on_click(set(cx.i, 0, k))
                    }),
                ),
                Column(
                    w_full,
                    min_h: 170.0,
                    child: match step {
                        0 => {
                            let items = STAYS.iter().enumerate().map(|(k, (name, sub, nights))| {
                                RadioItem::new(*name, set(cx.i, 1, k))
                                    .description(format!("{sub}, {nights} nights"))
                            });
                            RadioGroup(items, Some(stay))
                        }
                        1 => Column(
                            w_full,
                            gap: 16.0,
                            children: [
                                for (slot, value, (min, max), title, sub) in [
                                    (2, guests, (1, 6), "Guests", "The cabin sleeps six"),
                                    (3, dogs, (0, 2), "Dogs", "They get their own blanket"),
                                ] {
                                    let k = key(cx.i, slot);
                                    Row(
                                        w_full,
                                        items_center,
                                        gap: 12.0,
                                        children: [
                                            two_lines(arena, t, title, sub),
                                            Stepper(
                                                value,
                                                min,
                                                max,
                                                on_decrement: Action::from_id(auto_step_action(k, -1)),
                                                on_increment: Action::from_id(auto_step_action(k, 1)),
                                            ),
                                        ],
                                    )
                                }
                                TextInput(
                                    "",
                                    label: "Name on the booking",
                                    placeholder: "Jonas Field",
                                ),
                            ],
                        ),
                        2 => Column(
                            w_full,
                            gap: 8.0,
                            children: [
                                for (k, (name, sub, price)) in EXTRAS.iter().enumerate() {
                                    Checkbox::from_bool(extras[k])
                                        .label(format!("{name} · €{price}"))
                                        .description(*sub)
                                        .card(true)
                                        .full_width(true)
                                        .on_click(toggle(cx.i, 6 + k as u64))
                                }
                            ],
                        ),
                        _ => {
                            let people = if guests == 1 {
                                "one guest".to_string()
                            } else {
                                format!("{guests} guests")
                            };
                            Row(
                                w_full,
                                items_center,
                                gap: 12.0,
                                children: [
                                    tile(arena, t, IconKind::Check, c.success, 40.0),
                                    two_lines(
                                        arena,
                                        t,
                                        "The cabin is yours",
                                        &format!(
                                            "{} for {people}. The key is under the blue pot.",
                                            STAYS[stay].0
                                        ),
                                    ),
                                ],
                            )
                        }
                    },
                ),
                rule(arena, t),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Button(
                            "Back",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            disabled: step == 0,
                            on_click: set(cx.i, 0, step.saturating_sub(1)),
                        ),
                        Row(
                            items_center,
                            gap: 14.0,
                            children: [
                                Text(
                                    format!("€{total}"),
                                    color: c.text,
                                    size: 16.0,
                                    weight: SemiBold,
                                ),
                                Button(
                                    next,
                                    variant: ButtonVariant::Primary,
                                    size: ButtonSize::Sm,
                                    on_click: set(cx.i, 0, (step + 1) % 4),
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    over_page(arena, cx, 520.0, card)
}

const GOOD: [&str; 4] = ["Friendly staff", "Quick", "Fair price", "Easy to find"];
const BAD: [&str; 4] = ["Long wait", "Too loud", "Hard to book", "Not as described"];

fn feedback(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 1, false) {
        let card = ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    tile(arena, t, IconKind::Heart, c.danger, 44.0),
                    heading(arena, t, "Thank you", "A real person reads every one of these.", 18.0),
                    Button(
                        "Answer again",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: toggle(cx.i, 1),
                    ),
                ],
            )
        );
        return over_page(arena, cx, 440.0, card);
    }
    let score = pick(arena, cx.i, 0, 5, 3);
    let words = ["Awful", "Poor", "Fine", "Good", "Great"];
    let good = score >= 3;
    let reasons = if good { GOOD } else { BAD };
    let base = if good { 4 } else { 10 };
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 16.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(arena, t, "How was your visit?", "Two taps are enough.", 18.0),
                Row(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        for k in 0..5 {
                            let on = k <= score;
                            let act = set(cx.i, 0, k);
                            Row(
                                grow: 1.0,
                                h: 52.0,
                                items_center,
                                justify_center,
                                rounded: t.radius.md,
                                bg: if on { c.warning.with_alpha(0.14) } else { c.elevated },
                                cursor: CursorStyle::Pointer,
                                press_effect: act,
                                on_click: act,
                                accessible: eayui_core::Accessible::new(
                                    eayui_core::AccessRole::Button,
                                    words[k],
                                ),
                                child: Icon(
                                    IconKind::Star,
                                    size: 22.0,
                                    color: if on { c.warning } else { c.text_muted },
                                ),
                            )
                        }
                    ],
                ),
                Text(
                    format!(
                        "{}. {}",
                        words[score],
                        if good {
                            "What went well?"
                        } else {
                            "What got in the way?"
                        }
                    ),
                    color: c.text,
                    size: 13.5,
                    weight: Medium,
                ),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        for (k, label) in reasons.iter().enumerate() {
                            let slot = base + k as u64;
                            let on = flag(arena, cx.i, slot, k == 0);
                            chip(arena, t, label, on, toggle(cx.i, slot))
                        }
                    ],
                ),
                TextArea("", placeholder: "Anything else? (optional)", min_rows: 2),
                Button("Send", full_width: true, on_click: toggle(cx.i, 1)),
            ],
        )
    );
    over_page(arena, cx, 440.0, card)
}
