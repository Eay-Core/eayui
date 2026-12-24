//! Dashboards: shop orders and a running incident. Energy at home and the slow database are
//! in [`super::dashboard_live`].

use super::*;
use eayui_components::{
    Sparkline, SparklineTone, SparklineVariant, StepItem, StepStatus, Steps, ui,
};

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
    ui!(arena, t =>
        Column(
            grow: 1.0,
            basis: 210.0,
            min_w: 0.0,
            child: Column(
                w_full,
                p: 16.0,
                gap: 0.0,
                rounded: t.radius.lg,
                bg: t.colors.surface,
                border: (1.0, t.colors.border),
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Column(
                                min_w: 0.0,
                                gap: 4.0,
                                children: [
                                    Text(caption, color: t.colors.text_muted, size: 12.0),
                                    Text(value, color: t.colors.text, size: 21.0, weight: SemiBold),
                                    Text(note, color: t.colors.text_muted, size: 12.0),
                                ],
                            ),
                            Sparkline(
                                curve,
                                variant: SparklineVariant::Area,
                                tone: tone,
                                size: (84.0, 40.0),
                            ),
                        ],
                    ),
                ],
            ),
        )
    )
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
    let mut rows = Vec::new();
    for (k, (number, buyer, what, price, _)) in ORDERS.iter().enumerate() {
        if shown > 0 && at[k] != shown - 1 {
            continue;
        }
        if !rows.is_empty() {
            rows.push(rule(arena, t));
        }
        let (state, tone) = STATES[at[k]];
        let next = [("Pack", 1), ("Hand over", 2), ("Undo", 0)][at[k]];
        let variant = if at[k] == 2 {
            ButtonVariant::Ghost
        } else {
            ButtonVariant::Outline
        };
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    if !cx.narrow() {
                        Text(
                            format!("#{number}"),
                            color: c.text_muted,
                            size: 11.0,
                            family: Mono,
                            no_wrap,
                        ),
                        Avatar(*buyer, custom_size: 32.0),
                    }
                    two_lines(arena, t, what, buyer),
                    if !cx.narrow() {
                        Badge(state, tone: tone),
                        Row(
                            w: 56.0,
                            shrink_0,
                            justify_end,
                            child: Text(
                                format!("€{price}"),
                                color: c.text,
                                size: 13.0,
                                weight: Medium,
                            ),
                        ),
                    }
                    Row(
                        w: 92.0,
                        shrink_0,
                        justify_end,
                        child: Button(
                            next.0,
                            variant: variant,
                            size: ButtonSize::Sm,
                            on_click: set(cx.i, 4 + k as u64, next.1),
                        ),
                    ),
                ],
            )
        ));
    }
    if rows.is_empty() {
        rows.push(ui!(arena, t =>
            Text("Nothing here. Time for coffee.", color: c.text_muted, size: 12.0)
        ));
    }
    let kids = vec![
        heading(
            arena,
            t,
            "Good morning, Lantern shop",
            "Thursday, and the van has not come yet.",
            20.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 12.0,
                children: [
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
                ],
            )
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    chip(arena, t, &format!("All {}", ORDERS.len()), shown == 0, set(cx.i, 0, 0)),
                    for (s, (name, _)) in STATES.iter().enumerate() {
                        let label = format!("{name} {}", count(s));
                        chip(arena, t, &label, shown == s + 1, set(cx.i, 0, s + 1))
                    }
                ],
            )
        ),
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 10.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [..rows],
            )
        ),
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
    let names = if cx.narrow() {
        ["Look", "Found", "Fix", "Done"]
    } else {
        PHASES
    };
    let steps = ui!(arena, t =>
        Steps(
            names.iter().enumerate().map(|(k, name)| {
                let status = match k.cmp(&phase) {
                    std::cmp::Ordering::Less => StepStatus::Completed,
                    std::cmp::Ordering::Equal if over => StepStatus::Completed,
                    std::cmp::Ordering::Equal => StepStatus::Current,
                    std::cmp::Ordering::Greater => StepStatus::Upcoming,
                };
                StepItem::new(*name, status).on_click(set(cx.i, 0, k))
            }),
        )
    );
    let lost = ["€420", "€1,130", "€1,610", "€1,680"][phase];
    let next = ui!(arena, t =>
        Button(
            ["We found it", "Start the fix", "It works again", "Play again"][phase],
            variant: if over { ButtonVariant::Outline } else { ButtonVariant::Primary },
            size: ButtonSize::Sm,
            on_click: set(cx.i, 0, (phase + 1) % 4),
        )
    );
    let left = vec![ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text("Log", color: c.text, size: 13.5, weight: Medium),
                for (time, who, what) in LOG[..phase + 2].iter().rev() {
                    Row(
                        w_full,
                        items_start,
                        gap: 10.0,
                        children: [
                            Container(
                                w: 44.0,
                                shrink_0,
                                pt: 2.0,
                                child: Text(
                                    *time,
                                    color: c.text_muted,
                                    size: 11.0,
                                    family: Mono,
                                    no_wrap,
                                ),
                            ),
                            Column(
                                grow: 1.0,
                                basis_0,
                                min_w: 0.0,
                                gap: 3.0,
                                children: [
                                    Text(*what, color: c.text, size: 13.0),
                                    Text(*who, color: c.text_muted, size: 12.0),
                                ],
                            ),
                        ],
                    )
                }
            ],
        )
    )];
    let right = vec![
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 12.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Text("Services", color: c.text, size: 13.5, weight: Medium),
                    for (name, states) in SERVICES {
                        let (word, color) =
                            [("Down", c.danger), ("Slow", c.warning), ("Fine", c.success)]
                                [states[phase]];
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: 12.0,
                            children: [
                                Text(name, color: c.text_secondary, size: 13.0),
                                Row(
                                    items_center,
                                    gap: 7.0,
                                    children: [
                                        Container(w: 8.0, h: 8.0, rounded: 4.0, bg: color),
                                        Text(word, color: color, size: 12.5, weight: Medium),
                                    ],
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
                            Text("Orders lost so far", color: c.text_muted, size: 12.0),
                            Text(lost, color: c.text, size: 14.0, weight: SemiBold),
                        ],
                    ),
                ],
            )
        ),
        next,
    ];
    let kids = vec![
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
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
                        Badge("Resolved", tone: BadgeTone::Success)
                    } else {
                        Badge("Urgent", tone: BadgeTone::Danger)
                    }
                ],
            )
        ),
        steps,
        split(arena, cx, (left, 1.5), (right, 1.0)),
    ];
    page(arena, cx, kids)
}
