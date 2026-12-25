//! Paying by card: the card fills in while you type, and turns over for its code.

use super::*;
use eayui_components::{BankCard, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            405,
            "checkout-card",
            "Pay by Card",
            "Card That Fills in as You Type",
        ),
        (BlockCategory::Checkout, "Cards"),
        "A form on one side, the card itself on the other.",
        "Every digit lands on the card, and the card turns over when you get to the code on its back. A number with a typo is caught before it is sent. Try 4242 four times.",
        &["bank-card", "text-input", "button"],
    ),
    by_card,
)];

/// The digits of `text`, `most` of them.
fn digits(text: &str, most: usize) -> String {
    let digits = text.chars().filter(char::is_ascii_digit);
    digits.take(most).collect()
}

/// Whether the last digit fits the others, which one wrong digit never does.
fn adds_up(number: &str) -> bool {
    let sum: u32 = number
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| match (i % 2, u32::from(b - b'0')) {
            (0, d) => d,
            (_, d) if d > 4 => d * 2 - 9,
            (_, d) => d * 2,
        })
        .sum();
    sum.is_multiple_of(10)
}

fn by_card(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let [number, holder, until, code] = [0, 1, 2, 3].map(|slot| typed(arena, cx, slot, ""));
    if flag(arena, cx.i, 4, false) {
        let number = digits(&number, 16);
        let sub = format!("€173.00 from the card ending in {}.", &number[12..]);
        return finished(
            arena,
            cx,
            (IconKind::CircleCheck, c.success),
            ("Paid", &sub),
            ("Pay again", toggle(cx.i, 4)),
        );
    }
    let on_card = digits(&number, 16);
    let typo = on_card.len() == 16 && !adds_up(&on_card);
    let mut date = digits(&until, 4);
    let month = date.get(..2).and_then(|m| m.parse::<u32>().ok());
    let bad_month = month.is_some_and(|m| !(1..=12).contains(&m));
    let whole_date = date.len() == 4 && !bad_month;
    if date.len() > 2 {
        date.insert(2, '/');
    }
    let secret = digits(&code, 3);
    let missing = if on_card.len() < 16 {
        Some(format!("{} digits to go", 16 - on_card.len()))
    } else if typo {
        Some("Check the number".to_string())
    } else if holder.trim().is_empty() {
        Some("Add the name".to_string())
    } else if !whole_date {
        Some("Add the date".to_string())
    } else if secret.len() < 3 {
        Some("Add the code".to_string())
    } else {
        None
    };

    let room = if cx.narrow() {
        cx.w - 34.0
    } else {
        (cx.w - 82.0) * 0.5
    };
    // The back shows while the code is typed, and a tap turns the card at any time.
    let back = arena.is_auto_field_focused(key(cx.i, 3)) != flag(arena, cx.i, 5, false);
    let shown_name = if holder.trim().is_empty() {
        "Your name"
    } else {
        holder.trim()
    };
    let shown_date = if date.is_empty() { "MM/YY" } else { &date };
    let picture = ui!(arena, t =>
        BankCard(
            format!("{on_card:•<16}"),
            shown_name,
            size: room.clamp(220.0, 360.0),
            bank: "Northwind",
            expires: shown_date,
            code: secret.as_str(),
            flipped: back,
            on_flip: toggle(cx.i, 5),
        )
    );
    let line = |arena: &mut UiArena, name: &str, cost: &str| {
        ui!(arena, t =>
            Row(
                w_full,
                justify_between,
                gap: 12.0,
                children: [
                    Text(name, color: c.text_secondary, size: 13.0),
                    Text(cost, color: c.text, size: 13.0, weight: Medium),
                ],
            )
        )
    };
    let left = vec![ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 20.0,
            children: [
                picture,
                Column(
                    w_full,
                    max_w: 360.0,
                    gap: 8.0,
                    children: [
                        line(arena, "Bell Lamp and Night Lamp", "€173.00"),
                        line(arena, "Delivery", "Free"),
                    ],
                ),
            ],
        )
    )];

    let number = field(cx, 0, "Card number", &number)
        .placeholder("4242 4242 4242 4242")
        .max_length(19)
        .invalid(typo)
        .hint(if typo {
            "One of the digits is wrong"
        } else {
            "The long number on the front"
        });
    let holder = field(cx, 1, "Name on the card", &holder).placeholder("Ada Lindqvist");
    let until = field(cx, 2, "Valid until", &until)
        .placeholder("09/29")
        .max_length(5)
        .invalid(bad_month);
    let code = field(cx, 3, "Security code", &code)
        .placeholder("123")
        .max_length(3);
    let ready = missing.is_none();
    let label = missing.unwrap_or_else(|| "Pay €173.00".to_string());
    let form = vec![
        heading(
            arena,
            t,
            "Pay by card",
            "We never keep the code on the back.",
            20.0,
        ),
        number.build(arena, t),
        holder.build(arena, t),
        ui!(arena, t =>
            Row(
                w_full,
                gap: 12.0,
                children: [
                    Column(grow: 1.0, basis_0, min_w: 0.0, child: until.build(arena, t)),
                    Column(grow: 1.0, basis_0, min_w: 0.0, child: code.build(arena, t)),
                ],
            )
        ),
        ui!(arena, t =>
            Button(
                label,
                full_width: true,
                disabled: !ready,
                leading_icon: IconKind::Lock,
                on_click: toggle(cx.i, 4),
            )
        ),
    ];
    let form = card(arena, cx, form);
    let body = split(arena, cx, (left, 1.0), (vec![form], 1.0));
    page(arena, cx, vec![body])
}
