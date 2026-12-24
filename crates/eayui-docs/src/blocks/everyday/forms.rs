//! Forms: a booking in three steps and a short feedback form.

use super::*;
use eayui_components::{
    Checkbox, RadioGroup, RadioItem, StepItem, StepStatus, Stepper, Steps, TextArea, TextInput,
};

pub(super) const FAMILY: Family = Family {
    blocks: &[
        (
            entry(
                (
                    312,
                    "form-cabin-booking",
                    "Cabin Booking",
                    "Cabin Booking in Three Steps",
                ),
                BlockCategory::Forms,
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
                BlockCategory::Forms,
                "Five stars, a few reasons and one optional sentence.",
                "The reasons change with the score: what went well for a high one, what got in the way for a low one.",
                &["text-area", "button"],
            ),
            feedback,
        ),
    ],
    ui: r#"use eayui_components::{Button, ButtonVariant, Stepper, Steps, ui};

let form = ui!(arena, theme => Column(w_full, gap: 18.0, p: 24.0, children: [
    Steps(step_items),
    step_body,
    Row(justify_between, children: [
        Button("Back", variant: ButtonVariant::Ghost, disabled: step == 0, on_click: Msg::Back),
        Button(next_label, on_click: Msg::Next),
    ]),
]));"#,
    builder: r#"let steps = Steps::new(["When", "Who", "Extras"].iter().enumerate().map(|(i, name)| {
    let status = match i.cmp(&step) {
        Ordering::Less => StepStatus::Completed,
        Ordering::Equal => StepStatus::Current,
        Ordering::Greater => StepStatus::Upcoming,
    };
    StepItem::new(*name, status).on_click(Msg::Step(i))
}))
.build(arena, theme);"#,
};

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
    let steps = Steps::new(names.iter().enumerate().map(|(k, name)| {
        let status = match k.cmp(&step) {
            std::cmp::Ordering::Less => StepStatus::Completed,
            std::cmp::Ordering::Equal => StepStatus::Current,
            std::cmp::Ordering::Greater => StepStatus::Upcoming,
        };
        StepItem::new(*name, status).on_click(set(cx.i, 0, k))
    }))
    .build(arena, t);

    let body = match step {
        0 => {
            let items = STAYS.iter().enumerate().map(|(k, (name, sub, nights))| {
                RadioItem::new(*name, set(cx.i, 1, k))
                    .description(format!("{sub}, {nights} nights"))
            });
            RadioGroup::new(items, Some(stay)).build(arena, t)
        }
        1 => {
            let mut rows = Vec::new();
            for (slot, value, (min, max), title, sub) in [
                (2, guests, (1, 6), "Guests", "The cabin sleeps six"),
                (3, dogs, (0, 2), "Dogs", "They get their own blanket"),
            ] {
                let k = key(cx.i, slot);
                let kids = vec![
                    two_lines(arena, t, title, sub),
                    Stepper::new(value, min, max)
                        .on_decrement(Action::from_id(auto_step_action(k, -1)))
                        .on_increment(Action::from_id(auto_step_action(k, 1)))
                        .build(arena, t),
                ];
                rows.push(row(arena, 12.0, kids));
            }
            rows.push(
                TextInput::new("")
                    .label("Name on the booking")
                    .placeholder("Jonas Field")
                    .build(arena, t),
            );
            div().col().w_full().gap(16.0).children(rows).build(arena)
        }
        2 => {
            let rows: Vec<NodeId> = EXTRAS
                .iter()
                .enumerate()
                .map(|(k, (name, sub, price))| {
                    Checkbox::from_bool(extras[k])
                        .label(format!("{name} · €{price}"))
                        .description(*sub)
                        .card(true)
                        .full_width(true)
                        .on_click(toggle(cx.i, 6 + k as u64))
                        .build(arena, t)
                })
                .collect();
            div().col().w_full().gap(8.0).children(rows).build(arena)
        }
        _ => {
            let people = if guests == 1 {
                "one guest".to_string()
            } else {
                format!("{guests} guests")
            };
            let kids = vec![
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
            ];
            row(arena, 12.0, kids)
        }
    };
    let back = Button::new("Back")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .disabled(step == 0)
        .on_click(set(cx.i, 0, step.saturating_sub(1)))
        .build(arena, t);
    let next = ["Continue", "Continue", "Book the cabin", "Start over"][step];
    let price = text_semibold(arena, format!("€{total}"), c.text, 16.0);
    let next = button(
        arena,
        t,
        next,
        ButtonVariant::Primary,
        set(cx.i, 0, (step + 1) % 4),
    );
    let right = group(arena, 14.0, vec![price, next]);
    let kids = vec![
        heading(
            arena,
            t,
            "Lakeside cabin",
            &format!("€{NIGHT} a night, wood stove included."),
            19.0,
        ),
        steps,
        div().col().w_full().min_h(170.0).child(body).build(arena),
        rule(arena, t),
        spread(arena, vec![back, right]),
    ];
    let card = panel(arena, t, 18.0, kids);
    over_page(arena, cx, 520.0, card)
}

const GOOD: [&str; 4] = ["Friendly staff", "Quick", "Fair price", "Easy to find"];
const BAD: [&str; 4] = ["Long wait", "Too loud", "Hard to book", "Not as described"];

fn feedback(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 1, false) {
        let kids = vec![
            tile(arena, t, IconKind::Heart, c.danger, 44.0),
            heading(
                arena,
                t,
                "Thank you",
                "A real person reads every one of these.",
                18.0,
            ),
            button(
                arena,
                t,
                "Answer again",
                ButtonVariant::Outline,
                toggle(cx.i, 1),
            ),
        ];
        let card = panel(arena, t, 14.0, kids);
        return over_page(arena, cx, 440.0, card);
    }
    let score = pick(arena, cx.i, 0, 5, 3);
    let words = ["Awful", "Poor", "Fine", "Good", "Great"];
    let stars: Vec<NodeId> = (0..5)
        .map(|k| {
            let on = k <= score;
            let star = Icon::new(IconKind::Star)
                .size(22.0)
                .color(if on { c.warning } else { c.text_muted })
                .build(arena, t);
            let act = set(cx.i, 0, k);
            div()
                .row()
                .grow(1.0)
                .h(52.0)
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .bg(if on {
                    c.warning.with_alpha(0.14)
                } else {
                    c.elevated
                })
                .cursor(CursorStyle::Pointer)
                .press_effect(act)
                .on_click(act)
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    words[k],
                ))
                .child(star)
                .build(arena)
        })
        .collect();
    let good = score >= 3;
    let reasons = if good { GOOD } else { BAD };
    let base = if good { 4 } else { 10 };
    let chips = reasons
        .iter()
        .enumerate()
        .map(|(k, label)| {
            let slot = base + k as u64;
            let on = flag(arena, cx.i, slot, k == 0);
            chip(arena, t, label, on, toggle(cx.i, slot))
        })
        .collect();
    let kids = vec![
        heading(
            arena,
            t,
            "How was your visit?",
            "Two taps are enough.",
            18.0,
        ),
        row(arena, 8.0, stars),
        text_medium(
            arena,
            format!(
                "{}. {}",
                words[score],
                if good {
                    "What went well?"
                } else {
                    "What got in the way?"
                }
            ),
            c.text,
            13.5,
        ),
        wrapped(arena, 8.0, chips),
        TextArea::new("")
            .placeholder("Anything else? (optional)")
            .min_rows(2)
            .build(arena, t),
        Button::new("Send")
            .full_width(true)
            .on_click(toggle(cx.i, 1))
            .build(arena, t),
    ];
    let card = panel(arena, t, 16.0, kids);
    over_page(arena, cx, 440.0, card)
}
