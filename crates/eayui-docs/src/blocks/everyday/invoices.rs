//! Invoices: one that adds itself up, and the pile that waits for money.

use super::*;
use eayui_components::Stepper;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                393,
                "invoices-editor",
                "Write One",
                "Invoice That Adds Itself Up",
            ),
            (BlockCategory::Invoices, "Writing"),
            "Lines with a count, a tax rate and a total that follows.",
            "Every amount is counted in cents and rounded once, on the tax line, so the parts always add up to the total. A line with a count of zero is left out.",
            &["stepper", "text-input", "button"],
        ),
        editor,
    ),
    (
        entry(
            (
                394,
                "invoices-list",
                "Who Owes What",
                "Invoices and Who Still Owes",
            ),
            (BlockCategory::Invoices, "Lists"),
            "Three amounts on top, the invoices below, and one tap when money arrives.",
            "The amounts on top are also the filter. Marking an invoice as paid moves its money from one amount to the other.",
            &["avatar", "badge", "button"],
        ),
        pile,
    ),
];

/// An amount in cents as text.
fn money(cents: u32) -> String {
    format!("€{}.{:02}", cents / 100, cents % 100)
}

const LINES: [(&str, &str, u32, usize); 3] = [
    ("Repair, old lamps", "for each lamp", 4_550, 3),
    ("New cable", "for each metre", 390, 8),
    ("Bringing them back", "by bike", 1_200, 1),
];
const TAXES: [u32; 3] = [0, 9, 21];

fn editor(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let counts = [0, 1, 2].map(|k| pick(arena, cx.i, k as u64, 100, LINES[k].3));
    let tax = pick(arena, cx.i, 3, TAXES.len(), 2);
    let who = typed(arena, cx, 4, "Harbour Hotel");
    let net: u32 = (0..3).map(|k| LINES[k].2 * counts[k] as u32).sum();
    let on_top = (net * TAXES[tax] + 50) / 100;
    if flag(arena, cx.i, 5, false) {
        let sub = format!(
            "{} from {}, due in 14 days.",
            money(net + on_top),
            who.trim()
        );
        return finished(
            arena,
            cx,
            (IconKind::Send, c.success),
            ("Invoice 2041 is on its way", &sub),
            ("Back to the invoice", toggle(cx.i, 5)),
        );
    }

    let mut kids = vec![
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    two_lines(arena, t, "Invoice 2041", "12 May, due 26 May"),
                    Badge("Draft"),
                ],
            )
        ),
        field(cx, 4, "For", &who)
            .placeholder("Who pays?")
            .build(arena, t),
    ];
    for (k, (name, unit, cents, _)) in LINES.iter().enumerate() {
        let step = |by| Action::from_id(auto_step_action(key(cx.i, k as u64), by));
        let stepper = Stepper::new(counts[k] as i64, 0, 99)
            .on_decrement(step(-1))
            .on_increment(step(1))
            .build(arena, t);
        let sum = ui!(arena, t =>
            Row(
                w: 84.0,
                shrink_0,
                justify_end,
                child: Text(
                    money(cents * counts[k] as u32),
                    color: if counts[k] == 0 { c.text_muted } else { c.text },
                    size: 12.5,
                    family: Mono,
                    no_wrap,
                ),
            )
        );
        kids.push(rule(arena, t));
        kids.push(ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                justify_end,
                gap: 10.0,
                children: [
                    Row(
                        grow: 1.0,
                        min_w: 150.0,
                        child: two_lines(arena, t, name, &format!("{} {unit}", money(*cents))),
                    ),
                    stepper,
                    sum,
                ],
            )
        ));
    }
    kids.push(rule(arena, t));
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 6.0,
            children: [
                Row(grow: 1.0, child: Text("Tax", color: c.text_secondary, size: 13.0)),
                for (k, rate) in TAXES.iter().enumerate() {
                    chip(arena, t, &format!("{rate}%"), k == tax, set(cx.i, 3, k))
                }
            ],
        )
    ));
    for (label, cents, size) in [
        ("Without tax", net, 13.0),
        ("Tax", on_top, 13.0),
        ("Total", net + on_top, 20.0),
    ] {
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Text(label, color: c.text_secondary, size: 13.0),
                    Text(money(cents), color: c.text, size: size, weight: SemiBold, no_wrap),
                ],
            )
        ));
    }
    let missing = match (net, who.trim()) {
        (0, _) => Some("Add something to pay for"),
        (_, "") => Some("Say who pays"),
        _ => None,
    };
    let mut send = Button::new(missing.unwrap_or("Send invoice"))
        .full_width(true)
        .disabled(missing.is_some());
    if missing.is_none() {
        send = send.on_click(toggle(cx.i, 5));
    }
    kids.push(send.build(arena, t));
    let sheet = card(arena, cx, kids);
    over_page(arena, cx, 520.0, sheet)
}

const STATES: [(&str, IconKind); 3] = [
    ("Late", IconKind::CircleAlert),
    ("Waiting", IconKind::Clock),
    ("Paid", IconKind::CircleCheck),
];
/// `(number, who, cents, when, state)`.
const PILE: [(u32, &str, u32, &str, usize); 6] = [
    (2040, "Harbour Hotel", 48_200, "due 20 May", 1),
    (2039, "Sofia Conti", 9_350, "due 18 May", 1),
    (2036, "Mill Lane School", 126_000, "9 days late", 0),
    (2035, "Marek Dvorak", 4_550, "2 days late", 0),
    (2033, "Lind and Daughters", 77_400, "paid 2 May", 2),
    (2031, "The Night Ferry", 31_900, "paid 28 April", 2),
];

fn pile(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // 0 shows all of them.
    let shown = pick(arena, cx.i, 0, STATES.len() + 1, 0);
    let states: Vec<usize> = PILE
        .iter()
        .enumerate()
        .map(|(k, bill)| match flag(arena, cx.i, 4 + k as u64, false) {
            true => 2,
            false => bill.4,
        })
        .collect();
    let colors = [c.danger, c.warning, c.success];

    let sums = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            gap: 10.0,
            children: [
                for (s, (name, icon)) in STATES.iter().enumerate() {
                    let bills = (0..PILE.len()).filter(|&k| states[k] == s);
                    let sum: u32 = bills.map(|k| PILE[k].2).sum();
                    let on = shown == s + 1;
                    let kids = vec![
                        tile(arena, t, *icon, colors[s], 34.0),
                        two_lines(arena, t, &money(sum), name),
                    ];
                    let act = set(cx.i, 0, if on { 0 } else { s + 1 });
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 150.0,
                        child: choice(arena, t, (name, on), kids, act),
                    )
                }
            ],
        )
    );
    let mut rows = vec![];
    for (k, (number, who, cents, when, _)) in PILE.iter().enumerate() {
        let state = states[k];
        if shown > 0 && shown != state + 1 {
            continue;
        }
        if !rows.is_empty() {
            rows.push(rule(arena, t));
        }
        let when = if state == PILE[k].4 {
            *when
        } else {
            "paid today"
        };
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Avatar(*who, custom_size: 32.0),
                    two_lines(arena, t, who, &format!("{number} · {when}")),
                    Text(money(*cents), color: c.text, size: 12.5, family: Mono, no_wrap),
                    if state != 2 {
                        Button(
                            "Paid",
                            a11y_label: format!("Invoice {number} is paid"),
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Xs,
                            on_click: toggle(cx.i, 4 + k as u64),
                        )
                    } else {
                        Icon(IconKind::CircleCheck, size: 16.0, color: c.success)
                    }
                ],
            )
        ));
    }
    if rows.is_empty() {
        rows.push(ui!(arena, t =>
            Text("Nothing here. That is good news.", color: c.text_muted, size: 13.0)
        ));
    }
    let title = heading(
        arena,
        t,
        "Money on its way",
        "Six invoices since the end of April.",
        24.0,
    );
    let rows = card(arena, cx, rows);
    page(arena, cx, vec![title, sums, rows])
}
