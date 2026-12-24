//! Integrations: apps to connect, and a small recipe between two of them.

use super::carousel::clock;
use super::*;
use eayui_components::Switch;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                372,
                "integration-directory",
                "App Directory",
                "App Directory with Permissions",
            ),
            (BlockCategory::Integration, "Directories"),
            "Apps to connect, and exactly what each one may do.",
            "Connecting happens next to the list of permissions, never from the card alone.",
            &["badge", "button"],
        ),
        apps,
    ),
    (
        entry(
            (
                373,
                "integration-recipe",
                "Recipe",
                "Recipe Between Two Apps",
            ),
            (BlockCategory::Integration, "Recipes"),
            "When this happens, do that, with a test run you can watch.",
            "Choosing another part clears the last run, so a tick always belongs to the recipe on screen.",
            &["switch", "badge", "button"],
        ),
        recipe,
    ),
];

struct App {
    name: &'static str,
    what: &'static str,
    kind: usize,
    icon: IconKind,
    color: u32,
    may: [&'static str; 2],
    never: &'static str,
}

const KINDS: [&str; 4] = ["All", "Talk", "Money", "Delivery"];
const APPS: [App; 6] = [
    App {
        name: "Tidemail",
        what: "Letters to customers",
        kind: 1,
        icon: IconKind::Mail,
        color: 0x3B82C4,
        may: ["Read names and addresses", "Send mail in your name"],
        never: "Cannot see what people paid",
    },
    App {
        name: "Ledger & Leaf",
        what: "Books and taxes",
        kind: 2,
        icon: IconKind::FileText,
        color: 0x3E9A62,
        may: ["Read invoices", "Read payouts"],
        never: "Cannot move money",
    },
    App {
        name: "Parcel Pony",
        what: "Labels and tracking",
        kind: 3,
        icon: IconKind::Truck,
        color: 0xD98032,
        may: ["Read open orders", "Mark orders as sent"],
        never: "Cannot change prices",
    },
    App {
        name: "Backroom",
        what: "Chat for the team",
        kind: 1,
        icon: IconKind::MessageCircle,
        color: 0x8A5CC7,
        may: ["Post in one room", "Read replies to its posts"],
        never: "Cannot read other rooms",
    },
    App {
        name: "Round Table",
        what: "Lists and sheets",
        kind: 2,
        icon: IconKind::Database,
        color: 0x2F9C9C,
        may: ["Add rows", "Read its own sheets"],
        never: "Cannot delete a sheet",
    },
    App {
        name: "Bike & Bell",
        what: "Couriers in town",
        kind: 3,
        icon: IconKind::Bike,
        color: 0xC74F5B,
        may: ["Read addresses for today", "Send a photo at the door"],
        never: "Cannot keep addresses after delivery",
    },
];

fn apps(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let kind = pick(arena, cx.i, 0, KINDS.len(), 0);
    // One bit for each connected app.
    let linked = pick(arena, cx.i, 1, 1 << APPS.len(), 0b000100);
    let shown: Vec<usize> = (0..APPS.len())
        .filter(|k| kind == 0 || APPS[*k].kind == kind)
        .collect();
    let mut now = pick(arena, cx.i, 2, APPS.len(), 0);
    if !shown.contains(&now) {
        now = shown[0];
    }

    let sub = format!("{} of {} connected", linked.count_ones(), APPS.len());
    let title = heading(arena, t, "Apps", &sub, 21.0);
    let kinds = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 6.0,
            children: [
                for (k, s) in KINDS.iter().enumerate() {
                    chip(arena, t, s, k == kind, set(cx.i, 0, k))
                }
            ],
        )
    );
    let mut lines = Vec::new();
    for line in shown.chunks(if cx.narrow() { 1 } else { 2 }) {
        let mut pair = Vec::new();
        for &k in line {
            let app = &APPS[k];
            let icon = tile(arena, t, app.icon, Rgba::hex(app.color), 40.0);
            let words = two_lines(arena, t, app.name, app.what);
            let mut kids = vec![icon, words];
            if linked & (1 << k) != 0 {
                kids.push(ui!(arena, t =>
                    Icon(IconKind::CircleCheck, size: 17.0, color: c.success)
                ));
            }
            let act = set(cx.i, 2, k);
            pair.push(ui!(arena, t =>
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 0.0,
                    children: [
                        choice(arena, t, (app.name, k == now), kids, act),
                    ],
                )
            ));
        }
        if pair.len() == 1 && !cx.narrow() {
            pair.push(ui!(arena, t => Column(grow: 1.0, basis_0, min_w: 0.0, gap: 0.0)));
        }
        lines.push(ui!(arena, t => Row(w_full, items_center, gap: 10.0, children: [..pair])));
    }
    let lines = ui!(arena, t => Column(w_full, gap: 10.0, children: [..lines]));

    let app = &APPS[now];
    let on = linked & (1 << now) != 0;
    let icon = tile(arena, t, app.icon, Rgba::hex(app.color), 48.0);
    let rights = [
        (IconKind::Check, c.success, app.may[0]),
        (IconKind::Check, c.success, app.may[1]),
        (IconKind::Close, c.danger, app.never),
    ];
    let label = if on { "Disconnect" } else { "Connect" };
    let card = ui!(arena, t =>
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
                        icon,
                        if on {
                            Badge("Connected", tone: BadgeTone::Success)
                        } else {
                            Badge("Not connected", tone: BadgeTone::Neutral)
                        }
                    ],
                ),
                heading(arena, t, app.name, app.what, 18.0),
                for (icon, color, words) in rights {
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            Icon(icon, size: 15.0, color: color),
                            Column(
                                grow: 1.0,
                                basis_0,
                                min_w: 0.0,
                                gap: 0.0,
                                children: [
                                    Text(words, color: c.text_secondary, size: 13.0),
                                ],
                            ),
                        ],
                    )
                }
                Button(
                    label,
                    variant: if on { ButtonVariant::Outline } else { ButtonVariant::Primary },
                    full_width: true,
                    on_click: set(cx.i, 1, linked ^ (1 << now)),
                ),
            ],
        )
    );
    let body = split(arena, cx, (vec![lines], 1.7), (vec![card], 1.0));
    page(arena, cx, vec![title, kinds, body])
}

/// What starts the recipe: app, event, and what the test run finds.
const WHEN: [(usize, &str, &str); 3] = [
    (2, "a parcel is sent", "Order 2047 was sent"),
    (1, "an invoice is late", "Invoice 118 is 3 days late"),
    (5, "nobody is at home", "Mill Lane 22, nobody there"),
];
/// What it does then: app, step, and what the test run reports.
const THEN: [(usize, &str, &str); 3] = [
    (0, "write to the customer", "One mail to Nora"),
    (3, "tell the team", "One line in the room"),
    (4, "add a row", "Row 41 in the sheet"),
];
/// Seconds a test run takes.
const RUN: f32 = 2.4;

fn recipe(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let when = pick(arena, cx.i, 0, WHEN.len(), 0);
    let then = pick(arena, cx.i, 1, THEN.len(), 0);
    let on = flag(arena, cx.i, 2, false);
    // A run belongs to the recipe it was made with.
    let made = when * 3 + then;
    if pick(arena, cx.i, 6, 9, made) != made {
        arena.set_auto_int(key(cx.i, 6), made as i64);
        arena.set_auto_f32(key(cx.i, 4), 0.0);
    }
    let at = clock(arena, cx, 3, RUN) / RUN;
    let runs = flag(arena, cx.i, 3, false);
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 14.0,
            children: [
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 0.0,
                    children: [
                        heading(
                            arena,
                            t,
                            "When and then",
                            &format!("When {}, {}.", WHEN[when].1, THEN[then].1),
                            21.0,
                        ),
                    ],
                ),
                Container(
                    shrink_0,
                    child: Switch("On", on, on_click: toggle(cx.i, 2)),
                ),
            ],
        )
    );

    let mut part =
        |label: &str, slot: u64, now: usize, list: [(usize, &str, &str); 3], lit: bool| {
            let label = ui!(arena, t =>
                Text(label, color: c.text_muted, size: 11.0, family: Mono, no_wrap)
            );
            let mut kids = vec![label];
            for (k, (app, what, _)) in list.iter().enumerate() {
                let app = &APPS[*app];
                let icon = tile(arena, t, app.icon, Rgba::hex(app.color), 32.0);
                let words = two_lines(arena, t, what, app.name);
                let act = set(cx.i, slot, k);
                kids.push(choice(arena, t, (what, k == now), vec![icon, words], act));
            }
            let found = if lit { list[now].2 } else { "Not tested yet" };
            let color = if lit { c.success } else { c.text_muted };
            let icon = if lit {
                IconKind::CircleCheck
            } else {
                IconKind::CircleDot
            };
            kids.push(ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        Icon(icon, size: 15.0, color: color),
                        Text(found, color: color, size: 12.0),
                    ],
                )
            ));
            ui!(arena, t =>
                Column(
                    w_full,
                    p: 16.0,
                    gap: 10.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [..kids],
                )
            )
        };
    let first = part("WHEN", 0, when, WHEN, at >= 0.25);
    let second = part("THEN", 1, then, THEN, at >= 1.0);

    // The wire between them, with a spark on its way.
    let spark = ((at - 0.25) / 0.6).clamp(0.0, 1.0);
    let dot = |arena: &mut UiArena, share: f32, across: bool| {
        let lit = share <= spark && at >= 0.25;
        let near = (1.0 - (share - spark).abs() * 5.0).clamp(0.0, 1.0);
        let near = if runs && at >= 0.25 { near } else { 0.0 };
        let side = 4.0 + 5.0 * near;
        let (w, h) = if across { (9.0, 9.0) } else { (9.0, 7.0) };
        ui!(arena, t =>
            Row(
                w: w,
                h: h,
                items_center,
                justify_center,
                child: Container(
                    w: side,
                    h: side,
                    rounded: side / 2.0,
                    bg: if lit { c.success } else { c.border_strong },
                ),
            )
        )
    };
    let body = if cx.narrow() {
        ui!(arena, t =>
            Column(
                w_full,
                gap: 6.0,
                children: [
                    first,
                    Column(
                        w_full,
                        items_center,
                        children: [
                            for k in 0..5 {
                                dot(arena, k as f32 / 4.0, false)
                            }
                        ],
                    ),
                    second,
                ],
            )
        )
    } else {
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Column(grow: 1.0, basis_0, min_w: 0.0, gap: 0.0, children: [first]),
                    Row(
                        items_center,
                        gap: 1.0,
                        children: [
                            for k in 0..7 {
                                dot(arena, k as f32 / 6.0, true)
                            }
                        ],
                    ),
                    Column(grow: 1.0, basis_0, min_w: 0.0, gap: 0.0, children: [second]),
                ],
            )
        )
    };
    let note = match (runs, at >= 1.0, on) {
        (true, ..) => "Trying it with real data, nothing is sent",
        (_, true, true) => "It works, and it is on",
        (_, true, false) => "It works. Switch it on when you like.",
        (_, _, true) => "On, but never tested",
        _ => "Test it before you switch it on",
    };
    let foot = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text(note, color: c.text_muted, size: 12.0),
                Button(
                    if runs { "Testing" } else { "Test it" },
                    leading_icon: IconKind::Play,
                    size: ButtonSize::Sm,
                    disabled: runs,
                    on_click: toggle(cx.i, 3),
                ),
            ],
        )
    );
    page(arena, cx, vec![top, body, foot])
}
