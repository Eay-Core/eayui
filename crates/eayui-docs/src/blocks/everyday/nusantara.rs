//! Everyday counters: a warung ticket, a mudik bus board, and a loket queue.

use super::*;
use eayui_components::{FlipBoard, Stepper, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                428,
                "store-warung",
                "Warung",
                "Warung Counter with a Rupiah Ticket",
            ),
            (BlockCategory::Store, "Counters"),
            "Pick dishes, see the ticket in rupiah, and pay at the counter.",
            "Food and drink can be filtered. The ticket only lists what has an amount, and it stays empty until something is added.",
            &["stepper", "button"],
        ),
        warung,
    ),
    (
        entry(
            (429, "map-mudik", "Mudik", "Mudik Board with Every Stop"),
            (BlockCategory::Map, "Routes"),
            "Night buses out of Gambir, and the stops of the one you choose.",
            "A late bus stays on the board. The stops keep their clock times, so a delay is easy to read against the hour.",
            &["flip-board", "badge"],
        ),
        mudik,
    ),
    (
        entry(
            (
                430,
                "events-loket",
                "Loket",
                "Loket Queue with the Next Numbers",
            ),
            (BlockCategory::Events, "Queues"),
            "Call the next number, or take one for somebody who just arrived.",
            "The board shows who is being served and the next few tickets. Calling is off when nobody is waiting.",
            &["flip-board", "badge", "button"],
        ),
        loket,
    ),
];

/// `(name, note, rupiah, kind)` where kind 1 is food and 2 is drink.
const DISHES: [(&str, &str, u32, usize, IconKind); 6] = [
    (
        "Nasi uduk",
        "Coconut rice, egg, sambal",
        18_000,
        1,
        IconKind::Utensils,
    ),
    (
        "Soto ayam",
        "Chicken soup, lime, rice",
        22_000,
        1,
        IconKind::Soup,
    ),
    (
        "Gado-gado",
        "Vegetables, peanut sauce",
        20_000,
        1,
        IconKind::Salad,
    ),
    (
        "Pisang goreng",
        "Fried banana, three pieces",
        10_000,
        1,
        IconKind::Cookie,
    ),
    (
        "Es teh manis",
        "Sweet iced tea",
        8_000,
        2,
        IconKind::CupSoda,
    ),
    (
        "Kopi tubruk",
        "Black coffee, no milk",
        12_000,
        2,
        IconKind::Coffee,
    ),
];
const KINDS: [&str; 3] = ["All", "Food", "Drink"];

/// Destination, leave time, minutes late, and the stops with their clock times.
type Route = (
    &'static str,
    &'static str,
    usize,
    &'static [(&'static str, &'static str)],
);

const ROUTES: [Route; 4] = [
    (
        "BANDUNG",
        "06:10",
        0,
        &[
            ("Cikampek", "07:05"),
            ("Padalarang", "08:40"),
            ("Bandung", "09:20"),
        ],
    ),
    (
        "YOGYAKARTA",
        "06:40",
        25,
        &[
            ("Cirebon", "10:10"),
            ("Purwokerto", "12:30"),
            ("Yogyakarta", "15:05"),
        ],
    ),
    (
        "SEMARANG",
        "07:15",
        0,
        &[
            ("Cikampek", "08:00"),
            ("Pekalongan", "11:20"),
            ("Semarang", "13:05"),
        ],
    ),
    (
        "SURABAYA",
        "07:50",
        0,
        &[
            ("Cirebon", "11:15"),
            ("Solo", "16:40"),
            ("Surabaya", "19:10"),
        ],
    ),
];
const HAULS: [&str; 3] = ["All routes", "On time", "Late"];

/// Rupiah with a dot every three digits, as `Rp18.000`.
fn rupiah(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::from("Rp");
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

fn warung(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 7, false) {
        let total = ticket_total(arena, cx);
        let done = finished(
            arena,
            cx,
            (IconKind::Check, c.success),
            (
                &format!("Paid {}", rupiah(total)),
                "The kitchen has the ticket. Take a seat.",
            ),
            ("New order", toggle(cx.i, 7)),
        );
        return page(arena, cx, vec![done]);
    }

    let kind = pick(arena, cx.i, 0, KINDS.len(), 0);
    let amounts: Vec<i64> = DISHES
        .iter()
        .enumerate()
        .map(|(k, _)| arena.auto_int(key(cx.i, 1 + k as u64), 0, 0, 9))
        .collect();
    let total = ticket_total(arena, cx);

    let mut left = vec![
        heading(
            arena,
            t,
            "Warung Pagi",
            "Counter in Menteng. Pay when the ticket looks right.",
            22.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                gap: 8.0,
                children: [
                    for (k, label) in KINDS.iter().enumerate() {
                        chip(arena, t, label, kind == k, set(cx.i, 0, k))
                    }
                ],
            )
        ),
    ];
    for (k, (name, note, price, dish_kind, icon)) in DISHES.iter().enumerate() {
        if kind != 0 && kind != *dish_kind {
            continue;
        }
        let slot = key(cx.i, 1 + k as u64);
        let tone = if *dish_kind == 1 { c.warning } else { c.info };
        left.push(ui!(arena, t =>
            Row(
                w_full,
                wrap,
                items_center,
                gap: 12.0,
                children: [
                    tile(arena, t, *icon, tone, 40.0),
                    two_lines(arena, t, name, note),
                    Text(rupiah(*price), color: c.text, size: 13.0, weight: SemiBold, no_wrap),
                    Stepper(
                        amounts[k],
                        0,
                        9,
                        on_decrement: Action::from_id(auto_step_action(slot, -1)),
                        on_increment: Action::from_id(auto_step_action(slot, 1)),
                    ),
                ],
            )
        ));
        left.push(rule(arena, t));
    }

    let mut lines = vec![heading(
        arena,
        t,
        "Your ticket",
        "Only the dishes with an amount.",
        18.0,
    )];
    let mut any = false;
    for (k, (name, _, price, _, _)) in DISHES.iter().enumerate() {
        if amounts[k] == 0 {
            continue;
        }
        any = true;
        let line = format!("{} × {name}", amounts[k]);
        let sum = rupiah(price * amounts[k] as u32);
        lines.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Text(line, color: c.text, size: 13.0),
                    Text(sum, color: c.text, size: 13.0, weight: Medium, no_wrap),
                ],
            )
        ));
    }
    if !any {
        lines.push(ui!(arena, t =>
            Text("Nothing on the ticket yet", color: c.text_muted, size: 13.0)
        ));
    }
    lines.push(rule(arena, t));
    lines.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text("Total", color: c.text, size: 15.0, weight: SemiBold),
                Text(rupiah(total), color: c.text, size: 18.0, weight: SemiBold),
            ],
        )
    ));
    lines.push(ui!(arena, t =>
        Button(
            "Pay the ticket",
            full_width: true,
            disabled: total == 0,
            on_click: toggle(cx.i, 7),
        )
    ));
    let right = card(arena, cx, lines);
    let body = split(arena, cx, (left, 1.35), (vec![right], 1.0));
    page(arena, cx, vec![body])
}

fn ticket_total(arena: &mut UiArena, cx: &Cx) -> u32 {
    DISHES
        .iter()
        .enumerate()
        .map(|(k, dish)| dish.2 * arena.auto_int(key(cx.i, 1 + k as u64), 0, 0, 9) as u32)
        .sum()
}

fn mudik(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let haul = pick(arena, cx.i, 0, HAULS.len(), 0);
    let chosen = pick(arena, cx.i, 1, ROUTES.len(), 0);
    let size = if cx.narrow() { 18.0 } else { 22.0 };

    let mut left = vec![ui!(arena, t =>
        Row(
            wrap,
            gap: 8.0,
            children: [
                for (k, label) in HAULS.iter().enumerate() {
                    chip(arena, t, label, haul == k, set(cx.i, 0, k))
                }
            ],
        )
    )];
    for (k, (city, leave, late, _)) in ROUTES.iter().enumerate() {
        let late_one = *late > 0;
        if haul == 1 && late_one || haul == 2 && !late_one {
            continue;
        }
        let status = if late_one {
            format!("{late} min late")
        } else {
            "On time".to_string()
        };
        let flaps = ui!(arena, t =>
            Row(
                items_center,
                shrink_0,
                gap: 10.0,
                children: [
                    FlipBoard(*leave, size: size),
                    FlipBoard(*city, size: size, places: 10),
                ],
            )
        );
        let words = ui!(arena, t =>
            Text(status.clone(), color: if late_one { c.warning } else { c.text_muted }, size: 12.0, weight: Medium, no_wrap)
        );
        let row = if cx.narrow() {
            ui!(arena, t => Column(gap: 6.0, children: [flaps, words]))
        } else {
            ui!(arena, t =>
                Row(w_full, items_center, justify_between, gap: 12.0, children: [flaps, words])
            )
        };
        let label = format!("{city}, {status}");
        left.push(choice(
            arena,
            t,
            (&label, k == chosen),
            vec![row],
            set(cx.i, 1, k),
        ));
    }

    let (city, leave, late, stops) = ROUTES[chosen];
    let sub = if late > 0 {
        format!("Leaves {leave}, running {late} min late")
    } else {
        format!("Leaves {leave}, on time")
    };
    let mut right = vec![heading(arena, t, city, &sub, 18.0)];
    for (n, (stop, at)) in [("Gambir", leave)].iter().chain(stops).enumerate() {
        right.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Column(
                        w: 12.0,
                        shrink_0,
                        items_center,
                        children: [
                            if n > 0 {
                                Container(
                                    absolute,
                                    inset: (Some(-24.0), None, None, Some(5.0)),
                                    w: 2.0,
                                    h: 24.0,
                                    bg: c.border_strong,
                                )
                            }
                            Container(w: 12.0, h: 12.0, rounded: 6.0, bg: c.accent),
                        ],
                    ),
                    Row(
                        grow: 1.0,
                        child: Text(*stop, color: c.text, size: 13.5, weight: Medium),
                    ),
                    Text(*at, color: c.text, size: 12.0, family: Mono, no_wrap),
                ],
            )
        ));
    }
    if late > 0 {
        right.push(ui!(arena, t =>
            Row(child: Badge(format!("{late} minutes late"), tone: BadgeTone::Warning))
        ));
    }

    let top = ui!(arena, t =>
        Row(
            w_full,
            wrap,
            items_center,
            gap: 12.0,
            children: [
                tile(arena, t, IconKind::Bus, c.accent, 40.0),
                Column(
                    gap: 2.0,
                    children: [
                        Text("Buses from Gambir", color: c.text, size: 20.0, weight: SemiBold),
                        Text("Mudik coaches for tonight", color: c.text_muted, size: 13.0),
                    ],
                ),
            ],
        )
    );
    let right = card(arena, cx, right);
    let body = split(arena, cx, (left, 1.7), (vec![right], 1.0));
    page(arena, cx, vec![top, body])
}

fn loket(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let called = arena.auto_int(key(cx.i, 0), 0, 0, 40);
    let taken = arena.auto_int(key(cx.i, 1), 0, 0, 40);
    let serving = 12 + called;
    let waiting = (8 - called + taken).max(0);
    let now = format!("A-{serving}");
    let next: Vec<String> = (1..=waiting.min(4))
        .map(|n| format!("A-{}", serving + n))
        .collect();

    let board = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 10.0,
            p: 20.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text("Now serving", color: c.text_muted, size: 12.0, weight: Medium),
                FlipBoard(now.clone(), size: if cx.narrow() { 36.0 } else { 48.0 }),
                Text(format!("Now serving {now}"), color: c.text, size: 15.0, weight: SemiBold),
                Badge(
                    &format!("{waiting} waiting"),
                    tone: if waiting == 0 { BadgeTone::Success } else { BadgeTone::Info },
                ),
            ],
        )
    );

    let mut queue = vec![heading(
        arena,
        t,
        "Next in line",
        "The board keeps the next four numbers.",
        18.0,
    )];
    if next.is_empty() {
        queue.push(ui!(arena, t =>
            Text("The hall is empty", color: c.text_muted, size: 13.0)
        ));
    }
    for ticket in &next {
        queue.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                p: 10.0,
                rounded: t.radius.md,
                bg: c.elevated,
                children: [
                    Text(ticket.clone(), color: c.text, size: 14.0, weight: Medium, family: Mono),
                    Text("Waiting", color: c.text_muted, size: 12.0),
                ],
            )
        ));
    }
    queue.push(ui!(arena, t =>
        Row(
            wrap,
            gap: 8.0,
            children: [
                Button(
                    "Call next",
                    disabled: waiting == 0,
                    on_click: Action::from_id(auto_step_action(key(cx.i, 0), 1)),
                ),
                Button(
                    "Take a number",
                    variant: ButtonVariant::Outline,
                    on_click: Action::from_id(auto_step_action(key(cx.i, 1), 1)),
                ),
            ],
        )
    ));

    let top = heading(
        arena,
        t,
        "Loket 2",
        "Kelurahan Menteng. Take a number and wait for the board.",
        22.0,
    );
    let body = split(arena, cx, (vec![board], 1.0), (queue, 1.0));
    page(arena, cx, vec![top, body])
}
