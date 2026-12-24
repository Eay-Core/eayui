//! Dashboards: shop orders and a running incident. Energy at home and the slow database are
//! in [`super::dashboard_live`].

use super::*;
use eayui_components::{Sparkline, SparklineTone, SparklineVariant, StepItem, StepStatus, Steps};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                332,
                "dashboard-orders",
                "Shop Orders",
                "Shop Orders of the Day",
            ),
            (BlockCategory::Dashboard, "Orders and shops"),
            "Today's sales and the parcels that still have to be packed.",
            "Packing a parcel moves it to the next state and the filter counts follow, so the list doubles as a to-do list.",
            &["sparkline", "chips", "badge", "button"],
        ),
        orders,
    ),
    (
        entry(
            (
                333,
                "dashboard-incident",
                "Incident Room",
                "Incident Room with Live Log",
            ),
            (BlockCategory::Dashboard, "Incidents"),
            "What is broken, how far the fix is and what was done when.",
            "Each step adds its line to the log and changes the affected services, from investigating to resolved.",
            &["steps", "status", "badge", "button"],
        ),
        incident,
    ),
    (
        entry(
            (
                334,
                "dashboard-home-energy",
                "Home Energy",
                "Home Energy with Solar",
            ),
            (BlockCategory::Dashboard, "Homes and devices"),
            "Sun on the roof against what the house uses, device by device.",
            "Turning a device off changes the current draw, the use line and how long the battery lasts.",
            &["chart", "switch", "progress-bar", "segmented-control"],
        ),
        dashboard_live::energy,
    ),
    (
        entry(
            (
                335,
                "dashboard-database",
                "Slow Queries",
                "Database with Slow Queries",
            ),
            (BlockCategory::Dashboard, "Databases"),
            "Which queries take the time, and what an index would do.",
            "Pick a query to read it. Adding the suggested index shortens its bar and the total above.",
            &["bar-list", "progress-bar", "button"],
        ),
        dashboard_live::database,
    ),
];

/// Number with a caption and a small curve.
fn figure(
    arena: &mut UiArena,
    t: &EayTheme,
    (caption, value, note): (&str, &str, &str),
    (curve, tone): (&[f32], SparklineTone),
) -> NodeId {
    let words = [
        muted(arena, t, caption),
        text_semibold(arena, value, t.colors.text, 21.0),
        muted(arena, t, note),
    ];
    let words = div().col().min_w(0.0).gap(4.0).children(words).build(arena);
    let line = Sparkline::new(curve)
        .variant(SparklineVariant::Area)
        .tone(tone)
        .size(84.0, 40.0)
        .build(arena, t);
    let body = spread(arena, vec![words, line]);
    let card = panel(arena, t, 0.0, vec![body]);
    div()
        .col()
        .grow(1.0)
        .basis(210.0)
        .min_w(0.0)
        .child(card)
        .build(arena)
}

/// `(number, buyer, what, price, state at the start)`.
const ORDERS: [(&str, &str, &str, u32, usize); 6] = [
    ("1048", "Hana Mori", "Two reading lamps", 128, 0),
    ("1047", "Pieter Vos", "Paper shade, large", 54, 0),
    ("1046", "Amara Obi", "Desk lamp, brass", 89, 0),
    ("1045", "Luis Prado", "Candle set", 32, 1),
    ("1044", "Greta Falk", "String of lights", 46, 1),
    ("1043", "Yusuf Kaya", "Floor lamp", 210, 2),
];
const STATES: [(&str, BadgeTone); 3] = [
    ("To pack", BadgeTone::Warning),
    ("Packed", BadgeTone::Info),
    ("On its way", BadgeTone::Success),
];

fn orders(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let shown = pick(arena, cx.i, 0, 4, 0);
    let at: Vec<usize> = ORDERS
        .iter()
        .enumerate()
        .map(|(k, o)| pick(arena, cx.i, 4 + k as u64, 3, o.4))
        .collect();
    let count = |s: usize| at.iter().filter(|a| **a == s).count();
    let waiting = count(0).to_string();
    let figures = vec![
        figure(
            arena,
            t,
            ("Sales today", "€1,284", "€190 more than last Thursday"),
            (&[3., 4., 4., 6., 5., 8., 9., 12.], SparklineTone::Success),
        ),
        figure(
            arena,
            t,
            ("Orders", "23", "Most came before lunch"),
            (&[2., 5., 9., 8., 4., 3., 5., 4.], SparklineTone::Accent),
        ),
        figure(
            arena,
            t,
            ("Waiting for you", &waiting, "The van comes at 16:00"),
            (&[9., 8., 8., 6., 5., 4., 4., 3.], SparklineTone::Warning),
        ),
    ];
    let mut chips = vec![chip(
        arena,
        t,
        &format!("All {}", ORDERS.len()),
        shown == 0,
        set(cx.i, 0, 0),
    )];
    for (s, (name, _)) in STATES.iter().enumerate() {
        let label = format!("{name} {}", count(s));
        chips.push(chip(arena, t, &label, shown == s + 1, set(cx.i, 0, s + 1)));
    }
    let mut rows = Vec::new();
    for (k, (number, buyer, what, price, _)) in ORDERS.iter().enumerate() {
        if shown > 0 && at[k] != shown - 1 {
            continue;
        }
        if !rows.is_empty() {
            rows.push(rule(arena, t));
        }
        let (state, tone) = STATES[at[k]];
        let mut kids = Vec::new();
        if !cx.narrow() {
            kids.push(mono(arena, t, format!("#{number}")));
            kids.push(face(arena, t, buyer, 32.0));
        }
        kids.push(two_lines(arena, t, what, buyer));
        if !cx.narrow() {
            kids.push(badge(arena, t, state, tone));
            let price = text_medium(arena, format!("€{price}"), c.text, 13.0);
            kids.push(
                div()
                    .row()
                    .w(56.0)
                    .shrink_0()
                    .justify_end()
                    .child(price)
                    .build(arena),
            );
        }
        let next = [("Pack", 1), ("Hand over", 2), ("Undo", 0)][at[k]];
        let variant = if at[k] == 2 {
            ButtonVariant::Ghost
        } else {
            ButtonVariant::Outline
        };
        let act = button(arena, t, next.0, variant, set(cx.i, 4 + k as u64, next.1));
        kids.push(
            div()
                .row()
                .w(92.0)
                .shrink_0()
                .justify_end()
                .child(act)
                .build(arena),
        );
        rows.push(row(arena, 12.0, kids));
    }
    if rows.is_empty() {
        rows.push(muted(arena, t, "Nothing here. Time for coffee."));
    }
    let kids = vec![
        heading(
            arena,
            t,
            "Good morning, Lantern shop",
            "Thursday, and the van has not come yet.",
            20.0,
        ),
        wrapped(arena, 12.0, figures),
        wrapped(arena, 8.0, chips),
        panel(arena, t, 10.0, rows),
    ];
    page(arena, cx, kids)
}

const PHASES: [&str; 4] = ["Looking", "Found", "Fixing", "Resolved"];
/// `(time, who, what)`, one more is shown with each phase.
const LOG: [(&str, &str, &str); 5] = [
    (
        "14:02",
        "Watchdog",
        "Checkout answers slower than two seconds.",
    ),
    (
        "14:05",
        "Ilse Brandt",
        "Took this. Only shops in Europe are affected.",
    ),
    (
        "14:19",
        "Ilse Brandt",
        "Found it: the new stock check runs once per item.",
    ),
    (
        "14:31",
        "Dewi Lestari",
        "The old check is back on half of the servers.",
    ),
    ("14:40", "Watchdog", "All shops answer within 180 ms again."),
];
/// State of each service per phase: `0` down, `1` slow, `2` fine.
const SERVICES: [(&str, [usize; 4]); 4] = [
    ("Checkout", [0, 0, 1, 2]),
    ("Stock", [1, 1, 1, 2]),
    ("Search", [1, 2, 2, 2]),
    ("Accounts", [2, 2, 2, 2]),
];

fn incident(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let phase = pick(arena, cx.i, 0, PHASES.len(), 1);
    let over = phase == 3;
    let head = vec![
        tile(
            arena,
            t,
            if over {
                IconKind::CircleCheck
            } else {
                IconKind::Flame
            },
            if over { c.success } else { c.danger },
            42.0,
        ),
        two_lines(
            arena,
            t,
            "Checkout is slow in Europe",
            if over {
                "Resolved after 38 minutes"
            } else {
                "Started at 14:02, led by Ilse Brandt"
            },
        ),
        if over {
            badge(arena, t, "Resolved", BadgeTone::Success)
        } else {
            badge(arena, t, "Urgent", BadgeTone::Danger)
        },
    ];
    let names = if cx.narrow() {
        ["Look", "Found", "Fix", "Done"]
    } else {
        PHASES
    };
    let steps = Steps::new(names.iter().enumerate().map(|(k, name)| {
        let status = match k.cmp(&phase) {
            std::cmp::Ordering::Less => StepStatus::Completed,
            std::cmp::Ordering::Equal if over => StepStatus::Completed,
            std::cmp::Ordering::Equal => StepStatus::Current,
            std::cmp::Ordering::Greater => StepStatus::Upcoming,
        };
        StepItem::new(*name, status).on_click(set(cx.i, 0, k))
    }))
    .build(arena, t);

    let mut services = vec![text_medium(arena, "Services", c.text, 13.5)];
    for (name, states) in SERVICES {
        let (word, color) =
            [("Down", c.danger), ("Slow", c.warning), ("Fine", c.success)][states[phase]];
        let dot = div().w(8.0).h(8.0).rounded(4.0).bg(color).build(arena);
        let state = text_medium(arena, word, color, 12.5);
        let left = text(arena, name, c.text_secondary, 13.0);
        let state = group(arena, 7.0, vec![dot, state]);
        services.push(spread(arena, vec![left, state]));
    }
    let lost = ["€420", "€1,130", "€1,610", "€1,680"][phase];
    services.push(rule(arena, t));
    let left = muted(arena, t, "Orders lost so far");
    let lost = text_semibold(arena, lost, c.text, 14.0);
    services.push(spread(arena, vec![left, lost]));

    let mut log = vec![text_medium(arena, "Log", c.text, 13.5)];
    for (time, who, what) in LOG[..phase + 2].iter().rev() {
        let words = [text(arena, *what, c.text, 13.0), muted(arena, t, who)];
        let words = div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .gap(3.0)
            .children(words)
            .build(arena);
        let time = mono(arena, t, *time);
        let time = div().w(44.0).shrink_0().pt(2.0).child(time).build(arena);
        log.push(
            div()
                .row()
                .w_full()
                .items_start()
                .gap(10.0)
                .children([time, words])
                .build(arena),
        );
    }
    let next = Button::new(
        [
            "We found it",
            "Start the fix",
            "It works again",
            "Play again",
        ][phase],
    )
    .variant(if over {
        ButtonVariant::Outline
    } else {
        ButtonVariant::Primary
    })
    .size(ButtonSize::Sm)
    .on_click(set(cx.i, 0, (phase + 1) % 4))
    .build(arena, t);
    let left = vec![panel(arena, t, 14.0, log)];
    let right = vec![panel(arena, t, 12.0, services), next];
    let kids = vec![
        row(arena, 12.0, head),
        steps,
        split(arena, cx, (left, 1.5), (right, 1.0)),
    ];
    page(arena, cx, kids)
}
