//! Success: a paid receipt with paper in the air, and a ticket to keep.

use super::*;
use eayui_components::Confetti;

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
        let tick = Icon::new(IconKind::Check)
            .size(30.0 * grown.min(1.2))
            .color(Rgba::hex(0xFFFFFF))
            .build(arena, t);
        let side = 64.0 * (0.7 + 0.3 * grown);
        let tick = div()
            .row()
            .w(side)
            .h(side)
            .items_center()
            .justify_center()
            .rounded(side / 2.0)
            .bg(c.success)
            .child(tick)
            .build(arena);
        let tick = div()
            .row()
            .w(64.0)
            .h(64.0)
            .items_center()
            .justify_center()
            .child(tick)
            .build(arena);
        kids.push(tick);
        kids.push(text_semibold(arena, "Thank you, it is paid", c.text, 21.0));
        kids.push(muted(arena, t, "We sent the receipt to nora@mail.com"));
    } else {
        kids.push(tile(arena, t, IconKind::CreditCard, c.accent, 64.0));
        kids.push(text_semibold(arena, "Ready to pay", c.text, 21.0));
        kids.push(muted(arena, t, "Card ending in 4242"));
    }
    let paper = taps.div_ceil(2) as u64;
    kids[0] = Confetti::new(key(cx.i, 9), paper, kids[0]).build(arena, t);
    let head = div()
        .col()
        .w_full()
        .items_center()
        .gap(8.0)
        .children(kids)
        .build(arena);
    let mut lines = Vec::new();
    for (name, cents) in BASKET {
        let name = text(arena, name, c.text_secondary, 13.0);
        let sum = mono(arena, t, money(cents));
        lines.push(spread(arena, vec![name, sum]));
    }
    lines.push(rule(arena, t));
    let name = text_semibold(arena, "Total", c.text, 14.0);
    let sum = text_semibold(arena, money(total), c.text, 16.0);
    lines.push(spread(arena, vec![name, sum]));
    let receipt = div()
        .col()
        .w_full()
        .p(16.0)
        .gap(11.0)
        .rounded(t.radius.md)
        .bg(c.elevated.with_alpha(0.6))
        .children(lines)
        .build(arena);
    let act = if done {
        let again = button(arena, t, "Pay again", ButtonVariant::Ghost, next);
        let track = if flag(arena, cx.i, 2, false) {
            "Leaves at 14:05"
        } else {
            "When does it leave?"
        };
        let track = button(arena, t, track, ButtonVariant::Primary, toggle(cx.i, 2));
        spread(arena, vec![again, track])
    } else {
        Button::new(format!("Pay {}", money(total)))
            .full_width(true)
            .on_click(next)
            .build(arena, t)
    };
    let card = panel(arena, t, 20.0, vec![head, receipt, act]);
    over_page(arena, cx, 400.0, card)
}

fn fact(arena: &mut UiArena, t: &EayTheme, name: &str, value: &str) -> NodeId {
    let kids = [
        text(arena, name, t.colors.text_muted, 11.0),
        text_semibold(arena, value, t.colors.text, 15.0),
    ];
    div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(3.0)
        .children(kids)
        .build(arena)
}

fn ticket(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let saved = flag(arena, cx.i, 0, false);
    let shared = pick(arena, cx.i, 1, 2, 0) == 1;
    let share = set(cx.i, 1, 1);
    arena.copy_on_action(share.id(), "https://example.com/tickets/4711-2094-5538");
    let back = c.elevated.with_alpha(0.45);

    let view = scenery(arena, 6, 130.0, 0.0);
    let stage_of = [
        text(arena, "Open air, gates at 19:00", Rgba::hex(0xE8E8EE), 12.0),
        text_semibold(arena, "Marta & the Tides", Rgba::hex(0xFFFFFF), 22.0),
    ];
    let stage_of = div()
        .col()
        .absolute()
        .inset(None, None, Some(14.0), Some(18.0))
        .gap(2.0)
        .children(stage_of)
        .build(arena);
    let view = div().w_full().children([view, stage_of]).build(arena);
    let first = vec![
        fact(arena, t, "Date", "Sat 14 June"),
        fact(arena, t, "Time", "20:30"),
    ];
    let second = vec![
        fact(arena, t, "Place", "Harbour Stage"),
        fact(arena, t, "Seats", "Row C, 11 and 12"),
    ];
    let facts = [row(arena, 12.0, first), row(arena, 12.0, second)];
    let facts = div()
        .col()
        .w_full()
        .p(18.0)
        .gap(16.0)
        .children(facts)
        .build(arena);

    // The tear line: two bites out of the edges and a row of dashes.
    let bite = |arena: &mut UiArena, left: Option<f32>, right: Option<f32>| {
        div()
            .absolute()
            .inset(Some(0.0), right, None, left)
            .w(20.0)
            .h(20.0)
            .rounded(10.0)
            .bg(c.canvas.lerp(c.elevated, back.a))
            .border(1.0, c.border)
            .build(arena)
    };
    let dashes = (0..22)
        .map(|_| div().grow(1.0).h(1.5).bg(c.border_strong).build(arena))
        .collect();
    let dashes = row(arena, 6.0, dashes);
    let dashes = div()
        .row()
        .w_full()
        .h(20.0)
        .items_center()
        .px(18.0)
        .child(dashes)
        .build(arena);
    let bites = [
        dashes,
        bite(arena, Some(-11.0), None),
        bite(arena, None, Some(-11.0)),
    ];
    let tear = div().w_full().h(20.0).children(bites).build(arena);

    // Bars whose widths follow the digits of the number.
    let number = "4711 2094 5538";
    let bars = number
        .bytes()
        .chain(number.bytes().rev())
        .filter(u8::is_ascii_digit)
        .flat_map(|d| {
            [
                (1.0 + f32::from(d % 4), true),
                (1.0 + f32::from(d % 3), false),
            ]
        })
        .map(|(w, ink)| {
            let color = c.text.with_alpha(if ink { 1.0 } else { 0.0 });
            div().w(w).h(46.0).bg(color).build(arena)
        })
        .collect();
    let bars = group(arena, 0.0, bars);
    let number = mono(arena, t, number);
    let stub = div()
        .col()
        .w_full()
        .items_center()
        .p(16.0)
        .gap(8.0)
        .children([bars, number])
        .build(arena);
    let ticket = div()
        .col()
        .w_full()
        .rounded(18.0)
        .clip()
        .bg(c.surface)
        .border(1.0, c.border)
        .children([view, facts, tear, stub])
        .build(arena);

    let done = badge(arena, t, "Booked", BadgeTone::Success);
    let title = heading(arena, t, "See you on Saturday", "Two seats are yours", 21.0);
    let title = div()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .child(title)
        .build(arena);
    let top = row(arena, 12.0, vec![title, done]);
    let act = |arena: &mut UiArena, on: bool, click, (was, is): (&str, &str), icon| {
        let act = Button::new(if on { is } else { was })
            .leading_icon(if on { IconKind::Check } else { icon })
            .variant(ButtonVariant::Outline)
            .full_width(true)
            .on_click(click)
            .build(arena, t);
        column(arena, 1.0, 0.0, vec![act])
    };
    let acts = vec![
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
    ];
    let acts = row(arena, 10.0, acts);
    let all = [top, ticket, acts];
    let all = div().col().w_full().gap(16.0).children(all).build(arena);
    over_page(arena, cx, 420.0, all)
}
