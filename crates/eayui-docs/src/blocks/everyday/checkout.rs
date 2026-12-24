//! Checkout: everything on one page, and one bill for several people.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (368, "checkout-one-page", "One Page", "Checkout on One Page"),
            (BlockCategory::Checkout, "Paying"),
            "Where to, how to pay, and a total that follows.",
            "Picking up needs no address. The code LAMP10 takes ten percent off the lamps, not off the delivery.",
            &["text-input", "button", "badge"],
        ),
        one_page,
    ),
    (
        entry(
            (
                369,
                "checkout-split-bill",
                "Split the Bill",
                "Split the Bill",
            ),
            (BlockCategory::Checkout, "Sharing"),
            "Tap who had what, and everybody knows their part.",
            "Shared plates are divided to the cent, so the parts always add up to the bill.",
            &["avatar", "badge", "button"],
        ),
        split_bill,
    ),
];

/// An amount in cents as text.
fn money(cents: u32) -> String {
    format!("€{}.{:02}", cents / 100, cents % 100)
}

const BASKET: [(&str, &str, u32, usize); 2] = [
    ("Bell Lamp", "Clay, medium", 10_900, 2),
    ("Night Lamp", "Blown glass", 6_400, 3),
];
const WAYS: [(&str, &str, u32, IconKind); 3] = [
    ("Pick up", "Harbour Street 4, today", 0, IconKind::Store),
    ("By bike", "Tomorrow before noon", 490, IconKind::Bike),
    ("By post", "In three days", 750, IconKind::Truck),
];
const PAY: [(&str, IconKind); 3] = [
    ("Card", IconKind::CreditCard),
    ("Bank", IconKind::Landmark),
    ("Cash", IconKind::Banknote),
];

fn one_page(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let way = pick(arena, cx.i, 0, WAYS.len(), 1);
    let pay = pick(arena, cx.i, 1, PAY.len(), 0);
    let name = typed(arena, cx, 2, "Nora Lind");
    let street = typed(arena, cx, 3, "");
    let code = typed(arena, cx, 4, "");
    let goods: u32 = BASKET.iter().map(|b| b.2).sum();
    let known = code.trim().eq_ignore_ascii_case("LAMP10");
    let off = if known { goods / 10 } else { 0 };
    let total = goods - off + WAYS[way].2;
    if flag(arena, cx.i, 5, false) {
        let sub = format!(
            "{} {}. The receipt is in your mail.",
            money(total),
            match pay {
                2 => "to pay in cash",
                _ => "paid",
            }
        );
        return finished(
            arena,
            cx,
            (IconKind::CircleCheck, c.success),
            ("Your lamps are yours", &sub),
            ("Back to the basket", toggle(cx.i, 5)),
        );
    }

    let mut left = vec![ui!(arena, t =>
        Text("How do they get to you?", color: c.text, size: 15.0, weight: SemiBold)
    )];
    for (k, (title, sub, cost, icon)) in WAYS.iter().enumerate() {
        let icon = tile(arena, t, *icon, c.accent, 34.0);
        let words = two_lines(arena, t, title, sub);
        let cost = match cost {
            0 => "Free".to_string(),
            n => money(*n),
        };
        let cost = ui!(arena, t =>
            Text(cost, color: c.text_muted, size: 11.0, family: Mono, no_wrap)
        );
        let kids = vec![icon, words, cost];
        left.push(choice(arena, t, (title, k == way), kids, set(cx.i, 0, k)));
    }
    left.push(field(cx, 2, "Name", &name).build(arena, t));
    if way > 0 {
        let input = field(cx, 3, "Street and number", &street).placeholder("Mill Lane 22");
        left.push(input.build(arena, t));
    }
    left.push(
        ui!(arena, t => Text("How do you pay?", color: c.text, size: 15.0, weight: SemiBold)),
    );
    left.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 8.0,
            children: [
                for (k, (s, icon)) in PAY.iter().enumerate() {
                    let on = k == pay;
                    let color = if on { c.accent } else { c.text_muted };
                    let icon = ui!(arena, t => Icon(*icon, size: 17.0, color: color));
                    let s = ui!(arena, t => Text(*s, color: c.text, size: 13.0, weight: Medium));
                    let kids = vec![icon, s];
                    let act = set(cx.i, 1, k);
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 0.0,
                        children: [
                            choice(arena, t, (PAY[k].0, on), kids, act),
                        ],
                    )
                }
            ],
        )
    ));

    let mut sum = vec![ui!(arena, t =>
        Text("Your basket", color: c.text, size: 15.0, weight: SemiBold)
    )];
    for (title, sub, cents, seed) in BASKET {
        sum.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Container(
                        w: 44.0,
                        shrink_0,
                        child: scenery(arena, seed, 44.0, t.radius.md),
                    ),
                    two_lines(arena, t, title, sub),
                    Text(money(cents), color: c.text, size: 13.0, weight: Medium),
                ],
            )
        ));
    }
    let input = field(cx, 4, "Discount code", &code).placeholder("Try LAMP10");
    sum.push(input.build(arena, t));
    let mut lines = vec![
        ("Lamps".to_string(), money(goods)),
        (WAYS[way].0.to_string(), money(WAYS[way].2)),
    ];
    if known {
        lines.insert(
            1,
            ("Ten percent off".to_string(), format!("-{}", money(off))),
        );
    }
    for (label, cents) in lines {
        sum.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Text(label, color: c.text_secondary, size: 13.0),
                    Text(cents, color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                ],
            )
        ));
    }
    sum.push(rule(arena, t));
    sum.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text("Total", color: c.text, size: 15.0, weight: SemiBold),
                Text(money(total), color: c.text, size: 20.0, weight: SemiBold),
            ],
        )
    ));
    let missing = match (name.trim(), way, street.trim()) {
        ("", ..) => Some("Add your name"),
        (_, 1.., "") => Some("Add your street"),
        _ => None,
    };
    let label = match missing {
        Some(s) => s.to_string(),
        None if pay == 2 => "Order".to_string(),
        None => format!("Pay {}", money(total)),
    };
    let go = ui!(arena, t =>
        Button(label, full_width: true, disabled: missing.is_some(), on_click: toggle(cx.i, 5))
    );
    sum.push(go);
    let sum = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..sum],
        )
    );
    let body = split(arena, cx, (left, 1.2), (vec![sum], 1.0));
    page(arena, cx, vec![body])
}

const PEOPLE: [&str; 3] = ["Nora Lind", "Tomas Reyes", "Aiko Sato"];
/// Plate, cents, and who had it at the start: one bit for each person.
const PLATES: [(&str, u32, usize); 5] = [
    ("Bread for the table", 650, 0b111),
    ("Mushroom risotto", 1_680, 0b001),
    ("Grilled mackerel", 1_950, 0b010),
    ("Lemon tart", 790, 0b101),
    ("Two bottles of water", 580, 0),
];
const TIPS: [u32; 4] = [0, 5, 10, 15];

/// What each person pays for a plate of `cents`; spare cents go to the first ones.
fn shares(cents: u32, who: usize) -> [u32; 3] {
    let n = who.count_ones();
    let mut out = [0; 3];
    if n == 0 {
        return out;
    }
    let mut spare = cents % n;
    for (k, part) in out.iter_mut().enumerate() {
        if who & (1 << k) != 0 {
            *part = cents / n + u32::from(spare > 0);
            spare = spare.saturating_sub(1);
        }
    }
    out
}

fn split_bill(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let tip = pick(arena, cx.i, 5, TIPS.len(), 2);
    let who: Vec<usize> = PLATES
        .iter()
        .enumerate()
        .map(|(k, p)| pick(arena, cx.i, k as u64, 8, p.2))
        .collect();
    let mut owes = [0u32; 3];
    let mut open = 0;
    for (k, plate) in PLATES.iter().enumerate() {
        if who[k] == 0 {
            open += plate.1;
        }
        for (sum, part) in owes.iter_mut().zip(shares(plate.1, who[k])) {
            *sum += part;
        }
    }
    let owes = owes.map(|cents| cents + (cents * TIPS[tip] + 50) / 100);
    let bill: u32 = PLATES.iter().map(|p| p.1).sum();

    let title = heading(
        arena,
        t,
        "Dinner at the Old Mill",
        &format!("{} for five plates. Tap who had what.", money(bill)),
        21.0,
    );
    let left = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                for (k, (plate, cents, _)) in PLATES.iter().enumerate() {
                    let faces: Vec<NodeId> = (0..PEOPLE.len())
                        .map(|p| {
                            let on = who[k] & (1 << p) != 0;
                            ui!(arena, t =>
                                Container(
                                    p: 2.0,
                                    rounded: 19.0,
                                    border: (
                                        2.0,
                                        if on {
                                            c.accent
                                        } else {
                                            c.accent.with_alpha(0.0)
                                        },
                                    ),
                                    opacity: if on { 1.0 } else { 0.4 },
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(cx.i, k as u64, who[k] ^ (1 << p)),
                                    accessible: Accessible::new(
                                        AccessRole::Button,
                                        format!("{} had {plate}", PEOPLE[p]),
                                    )
                                    .selected(on),
                                    child: Avatar(PEOPLE[p], custom_size: 30.0),
                                )
                            )
                        })
                        .collect();
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            two_lines(arena, t, plate, &money(*cents)),
                            Row(items_center, gap: 2.0, children: [..faces]),
                        ],
                    )
                }
            ],
        )
    );
    let right = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("Tip", color: c.text, size: 13.0, weight: Medium),
                        Row(
                            items_center,
                            gap: 5.0,
                            children: [
                                for (k, n) in TIPS.iter().enumerate() {
                                    chip(arena, t, &format!("{n}%"), k == tip, set(cx.i, 5, k))
                                }
                            ],
                        ),
                    ],
                ),
                rule(arena, t),
                for (p, name) in PEOPLE.iter().enumerate() {
                    let paid = flag(arena, cx.i, 6 + p as u64, false);
                    let act = if paid {
                        ("Paid", ButtonVariant::Ghost)
                    } else {
                        ("Ask", ButtonVariant::Outline)
                    };
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            Avatar(*name, custom_size: 34.0),
                            two_lines(arena, t, name, &money(owes[p])),
                            Button(
                                act.0,
                                a11y_label: format!("{} {name}", act.0),
                                variant: act.1,
                                size: ButtonSize::Sm,
                                on_click: toggle(cx.i, 6 + p as u64),
                            ),
                        ],
                    )
                }
                rule(arena, t),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("Together", color: c.text, size: 14.0, weight: SemiBold),
                        Text(money(owes.iter().sum()), color: c.text, size: 18.0, weight: SemiBold),
                    ],
                ),
                Row(
                    child: if open > 0 {
                        let s = format!("{} belongs to nobody yet", money(open));
                        Badge(&s, tone: BadgeTone::Warning)
                    } else {
                        Badge("Every plate has somebody", tone: BadgeTone::Success)
                    },
                ),
            ],
        )
    );
    let body = split(arena, cx, (vec![left], 1.15), (vec![right], 1.0));
    page(arena, cx, vec![title, body])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_add_up_to_the_plate() {
        for who in 1..8 {
            for cents in [1, 2, 100, 651, 1_000] {
                assert_eq!(shares(cents, who).iter().sum::<u32>(), cents);
            }
        }
        assert_eq!(shares(100, 0b111), [34, 33, 33]);
        assert_eq!(shares(100, 0), [0; 3]);
    }
}
