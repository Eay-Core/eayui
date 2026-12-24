//! Integrations: apps to connect, and a small recipe between two of them.

use super::carousel::clock;
use super::*;
use eayui_components::Switch;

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
    let kinds = KINDS
        .iter()
        .enumerate()
        .map(|(k, s)| chip(arena, t, s, k == kind, set(cx.i, 0, k)))
        .collect();
    let kinds = wrapped(arena, 6.0, kinds);
    let mut lines = Vec::new();
    for line in shown.chunks(if cx.narrow() { 1 } else { 2 }) {
        let mut pair = Vec::new();
        for &k in line {
            let app = &APPS[k];
            let icon = tile(arena, t, app.icon, Rgba::hex(app.color), 40.0);
            let words = two_lines(arena, t, app.name, app.what);
            let mut kids = vec![icon, words];
            if linked & (1 << k) != 0 {
                kids.push(
                    Icon::new(IconKind::CircleCheck)
                        .size(17.0)
                        .color(c.success)
                        .build(arena, t),
                );
            }
            let act = set(cx.i, 2, k);
            let card = choice(arena, t, (app.name, k == now), kids, act);
            pair.push(column(arena, 1.0, 0.0, vec![card]));
        }
        if pair.len() == 1 && !cx.narrow() {
            pair.push(column(arena, 1.0, 0.0, Vec::new()));
        }
        lines.push(row(arena, 10.0, pair));
    }
    let lines = div().col().w_full().gap(10.0).children(lines).build(arena);

    let app = &APPS[now];
    let on = linked & (1 << now) != 0;
    let icon = tile(arena, t, app.icon, Rgba::hex(app.color), 48.0);
    let state = if on {
        badge(arena, t, "Connected", BadgeTone::Success)
    } else {
        badge(arena, t, "Not connected", BadgeTone::Neutral)
    };
    let top = spread(arena, vec![icon, state]);
    let name = heading(arena, t, app.name, app.what, 18.0);
    let mut kids = vec![top, name];
    let rights = [
        (IconKind::Check, c.success, app.may[0]),
        (IconKind::Check, c.success, app.may[1]),
        (IconKind::Close, c.danger, app.never),
    ];
    for (icon, color, words) in rights {
        let icon = Icon::new(icon).size(15.0).color(color).build(arena, t);
        let words = text(arena, words, c.text_secondary, 13.0);
        let words = column(arena, 1.0, 0.0, vec![words]);
        kids.push(row(arena, 10.0, vec![icon, words]));
    }
    let label = if on { "Disconnect" } else { "Connect" };
    let act = Button::new(label)
        .variant(if on {
            ButtonVariant::Outline
        } else {
            ButtonVariant::Primary
        })
        .full_width(true)
        .on_click(set(cx.i, 1, linked ^ (1 << now)))
        .build(arena, t);
    kids.push(act);
    let card = panel(arena, t, 14.0, kids);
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

    let title = heading(
        arena,
        t,
        "When and then",
        &format!("When {}, {}.", WHEN[when].1, THEN[then].1),
        21.0,
    );
    let title = column(arena, 1.0, 0.0, vec![title]);
    let switch = Switch::new("On", on)
        .on_click(toggle(cx.i, 2))
        .build(arena, t);
    let switch = div().shrink_0().child(switch).build(arena);
    let top = row(arena, 14.0, vec![title, switch]);

    let mut part =
        |label: &str, slot: u64, now: usize, list: [(usize, &str, &str); 3], lit: bool| {
            let label = mono(arena, t, label);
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
            let icon = Icon::new(icon).size(15.0).color(color).build(arena, t);
            let found = text(arena, found, color, 12.0);
            kids.push(row(arena, 8.0, vec![icon, found]));
            panel(arena, t, 10.0, kids)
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
        let dot = div()
            .w(side)
            .h(side)
            .rounded(side / 2.0)
            .bg(if lit { c.success } else { c.border_strong })
            .build(arena);
        let (w, h) = if across { (9.0, 9.0) } else { (9.0, 7.0) };
        div()
            .row()
            .w(w)
            .h(h)
            .items_center()
            .justify_center()
            .child(dot)
            .build(arena)
    };
    let body = if cx.narrow() {
        let dots: Vec<NodeId> = (0..5).map(|k| dot(arena, k as f32 / 4.0, false)).collect();
        let wire = div()
            .col()
            .w_full()
            .items_center()
            .children(dots)
            .build(arena);
        let kids = [first, wire, second];
        div().col().w_full().gap(6.0).children(kids).build(arena)
    } else {
        let dots: Vec<NodeId> = (0..7).map(|k| dot(arena, k as f32 / 6.0, true)).collect();
        let wire = group(arena, 1.0, dots);
        let first = column(arena, 1.0, 0.0, vec![first]);
        let second = column(arena, 1.0, 0.0, vec![second]);
        row(arena, 12.0, vec![first, wire, second])
    };
    let note = match (runs, at >= 1.0, on) {
        (true, ..) => "Trying it with real data, nothing is sent",
        (_, true, true) => "It works, and it is on",
        (_, true, false) => "It works. Switch it on when you like.",
        (_, _, true) => "On, but never tested",
        _ => "Test it before you switch it on",
    };
    let note = muted(arena, t, note);
    let test = Button::new(if runs { "Testing" } else { "Test it" })
        .leading_icon(IconKind::Play)
        .size(ButtonSize::Sm)
        .disabled(runs)
        .on_click(toggle(cx.i, 3))
        .build(arena, t);
    let foot = spread(arena, vec![note, test]);
    page(arena, cx, vec![top, body, foot])
}
