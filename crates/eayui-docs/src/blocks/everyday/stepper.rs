//! Steppers: a setup that opens one step at a time, and an order on its way.

use super::*;
use eayui_components::{StepItem, StepStatus, Steps, StepsOrientation, Switch, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                356,
                "stepper-setup",
                "Shop Setup",
                "Shop Setup, One Step at a Time",
            ),
            (BlockCategory::Stepper, "Vertical"),
            "Four steps on a line; only the current one is open.",
            "A finished step folds into one line that says what you chose, and a tap opens it again.",
            &["text-input", "switch", "button"],
        ),
        setup,
    ),
    (
        entry(
            (
                357,
                "stepper-order",
                "Order Progress",
                "Order Progress with Details",
            ),
            (BlockCategory::Stepper, "Horizontal"),
            "Where an order is, from the workshop to the door.",
            "Look back at any step that is done. On a narrow screen the line turns upright.",
            &["steps", "badge", "button"],
        ),
        order,
    ),
];

const STEPS: [&str; 4] = [
    "Name your shop",
    "Where do you send to?",
    "How do you get paid?",
    "Open",
];
const AREAS: [&str; 3] = ["My city", "My country", "Everywhere"];

fn setup(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, STEPS.len() + 1, 0);
    let area = pick(arena, cx.i, 1, AREAS.len(), 1);
    let name = typed(arena, cx, 2, "Lantern & Daughters");
    let (card, cash) = (flag(arena, cx.i, 3, true), flag(arena, cx.i, 4, false));
    if now == STEPS.len() {
        let sub = format!(
            "{} is open for {}.",
            name.trim(),
            AREAS[area].to_lowercase()
        );
        return finished(
            arena,
            cx,
            (IconKind::Store, c.success),
            ("Your shop is open", &sub),
            ("Set it up again", set(cx.i, 0, 0)),
        );
    }
    let paid = match (card, cash) {
        (true, true) => "Card and cash",
        (true, false) => "Card",
        (false, true) => "Cash at the door",
        _ => "Nothing chosen",
    };
    let chosen = [name.trim(), AREAS[area], paid, ""];

    let mut kids = vec![heading(
        arena,
        t,
        "Open your shop",
        &format!("Step {} of {}, about two minutes", now + 1, STEPS.len()),
        20.0,
    )];
    kids.push(ui!(arena, t => Container(h: 18.0)));
    for (k, title) in STEPS.iter().enumerate() {
        let (done, open) = (k < now, k == now);
        let rail = ui!(arena, t =>
            Column(
                self_stretch,
                items_center,
                gap: 4.0,
                children: [
                    Row(
                        w: 28.0,
                        h: 28.0,
                        shrink_0,
                        items_center,
                        justify_center,
                        rounded: 14.0,
                        bg: if done { c.accent } else { c.surface },
                        border: (1.5, if done || open { c.accent } else { c.border }),
                        child: if done {
                            Icon(IconKind::Check, size: 14.0, color: c.on_accent)
                        } else {
                            let color = if open { c.accent } else { c.text_muted };
                            Text((k + 1).to_string(), color: color, size: 12.0, weight: SemiBold)
                        },
                    ),
                    if k + 1 < STEPS.len() {
                        let full = arena.animate_spring(key(cx.i, 8 + k as u64), f32::from(done));
                        Container(
                            w: 2.0,
                            grow: 1.0,
                            min_h: 18.0,
                            bg: c.border.lerp(c.accent, full.clamp(0.0, 1.0)),
                        )
                    }
                ],
            )
        );

        let color = if done || open { c.text } else { c.text_muted };
        let head = ui!(arena, t => Text(*title, color: color, size: 14.5, weight: Medium));
        let mut body = vec![head];
        if done {
            body.push(ui!(arena, t => Text(chosen[k], color: c.text_muted, size: 12.0)));
        }
        if open {
            let mut ready = true;
            match k {
                0 => {
                    ready = !name.trim().is_empty();
                    body.push(field(cx, 2, "Shop name", &name).build(arena, t));
                }
                1 => {
                    body.push(ui!(arena, t =>
                        Row(
                            wrap,
                            w_full,
                            items_center,
                            gap: 6.0,
                            children: [
                                for (a, s) in AREAS.iter().enumerate() {
                                    chip(arena, t, s, a == area, set(cx.i, 1, a))
                                }
                            ],
                        )
                    ));
                }
                2 => {
                    ready = card || cash;
                    for (slot, on, label) in [(3, card, "Card"), (4, cash, "Cash at the door")] {
                        let sw = ui!(arena, t => Switch(label, on, on_click: toggle(cx.i, slot)));
                        body.push(sw);
                    }
                }
                _ => body.push(ui!(arena, t =>
                    Text(
                        "Everything is ready. Your page goes live at once.",
                        color: c.text_muted,
                        size: 12.0,
                    )
                )),
            }
            let label = if k + 1 == STEPS.len() {
                "Open the shop"
            } else {
                "Continue"
            };
            body.push(ui!(arena, t =>
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Button(
                            label,
                            size: ButtonSize::Sm,
                            disabled: !ready,
                            on_click: set(cx.i, 0, k + 1),
                        ),
                        if k > 0 {
                            let back = set(cx.i, 0, k - 1);
                            Button(
                                "Back",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: back,
                            )
                        }
                    ],
                )
            ));
        }
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                gap: 14.0,
                children: [
                    rail,
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: if open { 12.0 } else { 3.0 },
                        pt: 4.0,
                        pb: 20.0,
                        if done {
                            cursor: CursorStyle::Pointer,
                            on_click: set(cx.i, 0, k),
                            accessible: Accessible::new(AccessRole::Button, format!("Change: {title}")),
                        },
                        children: [..body],
                    ),
                ],
            )
        ));
    }
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 22.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 460.0, card)
}

/// Step, when, what happened, and the icon for it.
const ORDER: [(&str, &str, &str, IconKind); 4] = [
    (
        "Ordered",
        "Mon 9:12",
        "One Bell Lamp in clay, medium. Paid by card.",
        IconKind::Receipt,
    ),
    (
        "Made",
        "Wed 15:40",
        "Marek threw and glazed it. Number 114 of this run.",
        IconKind::Wrench,
    ),
    (
        "On its way",
        "Thu 8:05",
        "Left the workshop in a box without plastic.",
        IconKind::Truck,
    ),
    (
        "Delivered",
        "Fri",
        "The courier rings once and waits.",
        IconKind::Home,
    ),
];

fn order(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // How far the order is, and the step being looked at plus one; zero follows the order.
    let far = pick(arena, cx.i, 0, ORDER.len(), 2);
    let looked = pick(arena, cx.i, 1, ORDER.len() + 1, 0);
    let seen = looked.checked_sub(1).unwrap_or(far).min(far);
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
                    child: heading(arena, t, "Order 2047", "Bell Lamp, clay, medium", 21.0),
                ),
                if far + 1 == ORDER.len() {
                    Badge("Delivered", tone: BadgeTone::Success)
                } else {
                    Badge("Arrives Friday", tone: BadgeTone::Accent)
                }
            ],
        )
    );
    let items: Vec<StepItem> = ORDER
        .iter()
        .enumerate()
        .map(|(k, (name, when, ..))| {
            let status = match k {
                k if k < far || far + 1 == ORDER.len() => StepStatus::Completed,
                k if k == far => StepStatus::Current,
                _ => StepStatus::Upcoming,
            };
            let item = StepItem::new(*name, status).description(*when);
            if k <= far {
                item.on_click(set(cx.i, 1, if k == far { 0 } else { k + 1 }))
            } else {
                item
            }
        })
        .collect();
    let way = if cx.narrow() {
        StepsOrientation::Vertical
    } else {
        StepsOrientation::Horizontal
    };
    let steps = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 0.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Steps(items, orientation: way),
            ],
        )
    );

    let (name, when, words, icon) = ORDER[seen];
    let icon = tile(arena, t, icon, c.accent, 44.0);
    let words = two_lines(arena, t, &format!("{name}, {when}"), words);
    let mut kids = vec![icon, words];
    if seen == far {
        let (label, look, to) = match ORDER.get(far + 1) {
            Some(next) => (
                format!("Mark as {}", next.0.to_lowercase()),
                ButtonVariant::Primary,
                far + 1,
            ),
            None => ("Start over".to_string(), ButtonVariant::Outline, 0),
        };
        kids.push(ui!(arena, t =>
            Button(&label, variant: look, size: ButtonSize::Sm, on_click: set(cx.i, 0, to))
        ));
    }
    let detail = if cx.narrow() {
        let act = (kids.len() > 2).then(|| kids.remove(2));
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Row(w_full, items_center, gap: 14.0, children: [..kids]),
                    ..act,
                ],
            )
        )
    } else {
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 0.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Row(w_full, items_center, gap: 14.0, children: [..kids]),
                ],
            )
        )
    };
    page(arena, cx, vec![top, steps, detail])
}
