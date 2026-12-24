//! Success: a paid receipt with paper in the air, and a ticket to keep.

use super::*;
use eayui_components::Confetti;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (362, "success-payment", "Paid", "Paid, with a Receipt"),
            (BlockCategory::Success, "Payments"),
            "A tick, the amount, and everything the bank will ask about.",
            "Paying throws the paper once. The receipt adds up from its own lines.",
            &["confetti", "button"],
        ),
        paid,
    ),
    (
        entry(
            (363, "success-ticket", "Ticket", "Booking with a Ticket"),
            (BlockCategory::Success, "Bookings"),
            "The booking as a ticket you could tear off.",
            "The code on the stub is drawn from the ticket number. Calendar and share answer in place.",
            &["badge", "button"],
        ),
        ticket,
    ),
];

/// What was bought, in cents.
const BASKET: [(&str, u32); 3] = [
    ("Bell Lamp, clay", 10_900),
    ("Spare bulb, warm", 850),
    ("Delivery by bike", 490),
];

fn money(cents: u32) -> String {
    format!("€{}.{:02}", cents / 100, cents % 100)
}

fn paid(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Counts the taps: odd is paid, and each payment throws its own paper.
    let taps = pick(arena, cx.i, 0, 100, 1);
    let done = taps % 2 == 1;
    let next = set(cx.i, 0, (taps + 1) % 100);
    let total: u32 = BASKET.iter().map(|b| b.1).sum();
    let mut kids = Vec::new();
    let grown = arena.animate_spring(key(cx.i, 8), f32::from(done)).max(0.0);
    if done {
        let side = 64.0 * (0.7 + 0.3 * grown);
        let tick = ui!(arena, t =>
            Row(
                w: 64.0,
                h: 64.0,
                items_center,
                justify_center,
                child: Row(
                    w: side,
                    h: side,
                    items_center,
                    justify_center,
                    rounded: side / 2.0,
                    bg: c.success,
                    child: Icon(
                        IconKind::Check,
                        size: 30.0 * grown.min(1.2),
                        color: Rgba::hex(0xFFFFFF),
                    ),
                ),
            )
        );
        kids.push(tick);
        kids.push(ui!(arena, t =>
            Text("Thank you, it is paid", color: c.text, size: 21.0, weight: SemiBold)
        ));
        kids.push(ui!(arena, t =>
            Text("We sent the receipt to nora@mail.com", color: c.text_muted, size: 12.0)
        ));
    } else {
        kids.push(tile(arena, t, IconKind::CreditCard, c.accent, 64.0));
        kids.push(ui!(arena, t =>
            Text("Ready to pay", color: c.text, size: 21.0, weight: SemiBold)
        ));
        kids.push(ui!(arena, t => Text("Card ending in 4242", color: c.text_muted, size: 12.0)));
    }
    let paper = taps.div_ceil(2) as u64;
    kids[0] = ui!(arena, t => Confetti(key(cx.i, 9), paper, kids[0]));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 20.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Column(w_full, items_center, gap: 8.0, children: [..kids]),
                Column(
                    w_full,
                    p: 16.0,
                    gap: 11.0,
                    rounded: t.radius.md,
                    bg: c.elevated.with_alpha(0.6),
                    children: [
                        for (name, cents) in BASKET {
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                gap: 12.0,
                                children: [
                                    Text(name, color: c.text_secondary, size: 13.0),
                                    Text(
                                        money(cents),
                                        color: c.text_muted,
                                        size: 11.0,
                                        family: Mono,
                                        no_wrap,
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
                                Text("Total", color: c.text, size: 14.0, weight: SemiBold),
                                Text(money(total), color: c.text, size: 16.0, weight: SemiBold),
                            ],
                        ),
                    ],
                ),
                if done {
                    let track = if flag(arena, cx.i, 2, false) {
                        "Leaves at 14:05"
                    } else {
                        "When does it leave?"
                    };
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Button(
                                "Pay again",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: next,
                            ),
                            Button(
                                track,
                                variant: ButtonVariant::Primary,
                                size: ButtonSize::Sm,
                                on_click: toggle(cx.i, 2),
                            ),
                        ],
                    )
                } else {
                    Button(format!("Pay {}", money(total)), full_width: true, on_click: next)
                }
            ],
        )
    );
    over_page(arena, cx, 400.0, card)
}

fn fact(arena: &mut UiArena, t: &EayTheme, name: &str, value: &str) -> NodeId {
    ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 3.0,
            children: [
                Text(name, color: t.colors.text_muted, size: 11.0),
                Text(value, color: t.colors.text, size: 15.0, weight: SemiBold),
            ],
        )
    )
}

fn ticket(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let saved = flag(arena, cx.i, 0, false);
    let shared = pick(arena, cx.i, 1, 2, 0) == 1;
    let share = set(cx.i, 1, 1);
    arena.copy_on_action(share.id(), "https://example.com/tickets/4711-2094-5538");
    let back = c.elevated.with_alpha(0.45);

    // The tear line: two bites out of the edges and a row of dashes.
    let bite = |arena: &mut UiArena, left: Option<f32>, right: Option<f32>| {
        ui!(arena, t =>
            Container(
                absolute,
                inset: (Some(0.0), right, None, left),
                w: 20.0,
                h: 20.0,
                rounded: 10.0,
                bg: c.canvas.lerp(c.elevated, back.a),
                border: (1.0, c.border),
            )
        )
    };

    // Bars whose widths follow the digits of the number.
    let number = "4711 2094 5538";
    let act = |arena: &mut UiArena, on: bool, click, (was, is): (&str, &str), icon| {
        ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                gap: 0.0,
                children: [
                    Button(
                        if on { is } else { was },
                        leading_icon: if on { IconKind::Check } else { icon },
                        variant: ButtonVariant::Outline,
                        full_width: true,
                        on_click: click,
                    ),
                ],
            )
        )
    };
    let all = ui!(arena, t =>
        Column(
            w_full,
            gap: 16.0,
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        Container(
                            grow: 1.0,
                            basis_0,
                            min_w: 0.0,
                            child: heading(
                                arena,
                                t,
                                "See you on Saturday",
                                "Two seats are yours",
                                21.0,
                            ),
                        ),
                        Badge("Booked", tone: BadgeTone::Success),
                    ],
                ),
                Column(
                    w_full,
                    rounded: 18.0,
                    clip,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [
                        Container(
                            w_full,
                            children: [
                                scenery(arena, 6, 130.0, 0.0),
                                Column(
                                    absolute,
                                    inset: (None, None, Some(14.0), Some(18.0)),
                                    gap: 2.0,
                                    children: [
                                        Text(
                                            "Open air, gates at 19:00",
                                            color: Rgba::hex(0xE8E8EE),
                                            size: 12.0,
                                        ),
                                        Text(
                                            "Marta & the Tides",
                                            color: Rgba::hex(0xFFFFFF),
                                            size: 22.0,
                                            weight: SemiBold,
                                        ),
                                    ],
                                ),
                            ],
                        ),
                        Column(
                            w_full,
                            p: 18.0,
                            gap: 16.0,
                            children: [
                                Row(
                                    w_full,
                                    items_center,
                                    gap: 12.0,
                                    children: [
                                        fact(arena, t, "Date", "Sat 14 June"),
                                        fact(arena, t, "Time", "20:30"),
                                    ],
                                ),
                                Row(
                                    w_full,
                                    items_center,
                                    gap: 12.0,
                                    children: [
                                        fact(arena, t, "Place", "Harbour Stage"),
                                        fact(arena, t, "Seats", "Row C, 11 and 12"),
                                    ],
                                ),
                            ],
                        ),
                        Container(
                            w_full,
                            h: 20.0,
                            children: [
                                Row(
                                    w_full,
                                    h: 20.0,
                                    items_center,
                                    px: 18.0,
                                    child: Row(
                                        w_full,
                                        items_center,
                                        gap: 6.0,
                                        children: [
                                            for _ in 0..22 {
                                                Container(grow: 1.0, h: 1.5, bg: c.border_strong)
                                            }
                                        ],
                                    ),
                                ),
                                bite(arena, Some(-11.0), None),
                                bite(arena, None, Some(-11.0)),
                            ],
                        ),
                        Column(
                            w_full,
                            items_center,
                            p: 16.0,
                            gap: 8.0,
                            children: [
                                Row(
                                    items_center,
                                    gap: 0.0,
                                    children: [
                                        for (w, ink) in number
                                            .bytes()
                                            .chain(number.bytes().rev())
                                            .filter(u8::is_ascii_digit)
                                            .flat_map(|d| {
                                                [
                                                    (1.0 + f32::from(d % 4), true),
                                                    (1.0 + f32::from(d % 3), false),
                                                ]
                                            })
                                        {
                                            let color =
                                                c.text.with_alpha(if ink { 1.0 } else { 0.0 });
                                            Container(w: w, h: 46.0, bg: color)
                                        }
                                    ],
                                ),
                                Text(
                                    number,
                                    color: c.text_muted,
                                    size: 11.0,
                                    family: Mono,
                                    no_wrap,
                                ),
                            ],
                        ),
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    children: [
                        act(
                            arena,
                            saved,
                            toggle(cx.i, 0),
                            ("Add to calendar", "In your calendar"),
                            IconKind::Calendar,
                        ),
                        act(
                            arena,
                            shared,
                            share,
                            ("Send to a friend", "Link copied"),
                            IconKind::Share,
                        ),
                    ],
                ),
            ],
        )
    );
    over_page(arena, cx, 420.0, all)
}
