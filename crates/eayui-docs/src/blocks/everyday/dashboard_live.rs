//! Dashboards: energy at home and a slow database.

use super::*;
use eayui_components::{
    BarList, BarListItem, BarPlacement, Chart, ChartKind, ChartSeries, ProgressBar, SegmentOption,
    SegmentedControl, Switch, ui,
};

/// `(name, what it does, watts, on at the start)`.
const DEVICES: [(IconKind, &str, &str, u32, bool); 4] = [
    (IconKind::AirVent, "Heat pump", "Keeps 20 °C", 1400, true),
    (IconKind::Car, "Car charger", "Ready at 7:00", 2200, false),
    (IconKind::Fan, "Workshop fan", "Since noon", 90, true),
    (IconKind::Refrigerator, "Fridge", "Always on", 60, true),
];

pub(super) fn energy(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let week = pick(arena, cx.i, 0, 2, 0) == 1;
    let mut rows =
        vec![ui!(arena, t => Text("Devices", color: c.text, size: 13.5, weight: Medium))];
    let mut draw = 240;
    for (k, (icon, name, sub, watts, start)) in DEVICES.into_iter().enumerate() {
        let slot = 4 + k as u64;
        let on = flag(arena, cx.i, slot, start);
        draw += if on { watts } else { 0 };
        let color = if on { c.accent } else { c.text_muted };
        let note = if on {
            format!("{sub}, {watts} W")
        } else {
            "Off".to_string()
        };
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    tile(arena, t, icon, color, 34.0),
                    two_lines(arena, t, name, &note),
                    Switch("", on, on_click: toggle(cx.i, slot)),
                ],
            )
        ));
    }
    const SUN: u32 = 2600;
    let kw = |w: u32| format!("{:.1} kW", w as f32 / 1000.0);
    let (word, tone) = if draw <= SUN {
        ("Running on sun", BadgeTone::Success)
    } else {
        ("Buying power", BadgeTone::Warning)
    };
    let hours = 9400.0 / draw as f32;

    let inner = if cx.narrow() {
        cx.w - 68.0
    } else {
        (cx.w - 82.0) * 0.62 - 34.0
    };
    let scale = draw as f32 / 1790.0;
    let (cats, sun, used): (Vec<&str>, Vec<f32>, Vec<f32>) = if week {
        (
            vec!["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
            vec![14., 18., 9., 21., 23., 19., 22.],
            vec![16., 15., 17., 14., 15., 21., 20.],
        )
    } else {
        (
            vec!["6", "8", "10", "12", "14", "16", "18", "20"],
            vec![0.1, 0.8, 1.9, 2.8, 2.6, 1.7, 0.6, 0.0],
            vec![0.9, 1.6, 1.1, 1.3, 1.8 * scale, 1.5, 2.1, 1.9],
        )
    };
    let options = ["Today", "Week"]
        .iter()
        .enumerate()
        .map(|(k, n)| SegmentOption::new(n, set(cx.i, 0, k)));
    let bar_w = if cx.narrow() {
        inner
    } else {
        (cx.w - 82.0) * 0.38 - 34.0
    };
    let left = vec![ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 16.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 28.0,
                    children: [
                        for (caption, value) in [("From the roof", kw(SUN)), ("House uses", kw(draw))] {
                            Column(
                                gap: 3.0,
                                children: [
                                    Text(caption, color: c.text_muted, size: 12.0),
                                    Text(value, color: c.text, size: 22.0, weight: SemiBold),
                                ],
                            )
                        }
                        Badge(word, tone: tone),
                    ],
                ),
                Chart::multi_series(
                    cats,
                    [
                        ChartSeries::new("Sun", c.warning, sun),
                        ChartSeries::new("Used", c.accent, used),
                    ],
                )
                .kind(if week {
                    ChartKind::GroupedBar
                } else {
                    ChartKind::Area
                })
                .framed(false)
                .legend_bottom(true)
                .value_suffix(if week { " kWh" } else { " kW" })
                .size(inner.max(220.0), 190.0)
                .id(key(cx.i, 20) + u64::from(week)),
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
                children: [..rows],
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
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text("Battery, 72% full", color: c.text, size: 13.0, weight: Medium),
                        ],
                    ),
                    ProgressBar(bar_w.max(120.0), 0.72),
                    Text(
                        &format!("Lasts {hours:.0} hours like this"),
                        color: c.text_muted,
                        size: 12.0,
                    ),
                ],
            )
        ),
    ];
    let kids = vec![
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        child: heading(
                            arena,
                            t,
                            "Energy at home",
                            "Thursday, 14:10, clear sky.",
                            20.0,
                        ),
                    ),
                    SegmentedControl(options, usize::from(week)),
                ],
            )
        ),
        split(arena, cx, (left, 0.62), (right, 0.38)),
    ];
    page(arena, cx, kids)
}

/// `(name, milliseconds, milliseconds with the index, the query, the index)`.
const QUERIES: [(&str, f64, f64, &str, &str); 4] = [
    (
        "Open orders of a shop",
        840.0,
        12.0,
        "select * from orders where shop_id = $1 and state = 'open'",
        "orders (shop_id, state)",
    ),
    (
        "Newest reviews",
        410.0,
        9.0,
        "select * from reviews order by created_at desc limit 20",
        "reviews (created_at desc)",
    ),
    (
        "Find a buyer by name",
        265.0,
        31.0,
        "select id, name from buyers where lower(name) like $1",
        "buyers (lower(name))",
    ),
    (
        "Stock per shelf",
        120.0,
        38.0,
        "select shelf, sum(count) from stock group by shelf",
        "stock (shelf) include (count)",
    ),
];

pub(super) fn database(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let at = pick(arena, cx.i, 0, QUERIES.len(), 0);
    let fixed: Vec<bool> = (0..QUERIES.len())
        .map(|k| flag(arena, cx.i, 4 + k as u64, false))
        .collect();
    let ms = |k: usize| {
        if fixed[k] { QUERIES[k].2 } else { QUERIES[k].1 }
    };
    let total: f64 = (0..QUERIES.len()).map(ms).sum();
    let load = (0.12 + total as f32 / 2600.0).min(1.0);
    let bars: Vec<BarListItem> = QUERIES
        .iter()
        .enumerate()
        .map(|(k, q)| {
            let item = BarListItem::new(q.0, ms(k)).value(format!("{} ms", ms(k)));
            if fixed[k] {
                item.icon(IconKind::Zap)
            } else {
                item.icon(IconKind::Hourglass)
            }
        })
        .collect();
    let place = if cx.narrow() {
        BarPlacement::Behind
    } else {
        BarPlacement::Column
    };

    let (name, before, after, sql, index) = QUERIES[at];
    let (title, note) = if fixed[at] {
        (
            format!("{after} ms, was {before} ms"),
            format!("Uses the index on {index}."),
        )
    } else {
        (
            format!("{before} ms, could be {after} ms"),
            format!("An index on {index} would help."),
        )
    };

    let half = if cx.narrow() {
        cx.w - 68.0
    } else {
        (cx.w - 82.0) * 0.5 - 34.0
    }
    .max(120.0);
    let left = vec![
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 12.0,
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
                            Text(
                                format!("{:.0}% busy", load * 100.0),
                                color: c.text,
                                size: 18.0,
                                weight: SemiBold,
                            ),
                            Text(
                                &format!("{:.0} of 100 connections", load * 84.0),
                                color: c.text_muted,
                                size: 12.0,
                            ),
                        ],
                    ),
                    ProgressBar(half, load, animated: key(cx.i, 20)),
                ],
            )
        ),
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Text("Slowest queries", color: c.text, size: 13.5, weight: Medium),
                    BarList(bars, placement: place),
                ],
            )
        ),
    ];
    let right = vec![ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text(name, color: c.text, size: 13.5, weight: Medium),
                Container(
                    w_full,
                    p: 12.0,
                    rounded: t.radius.md,
                    bg: c.elevated,
                    child: Text(sql, color: c.text_secondary, size: 12.0, family: Mono),
                ),
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        tile(
                            arena,
                            t,
                            if fixed[at] {
                                IconKind::Check
                            } else {
                                IconKind::Lightbulb
                            },
                            if fixed[at] { c.success } else { c.warning },
                            36.0,
                        ),
                        two_lines(arena, t, &title, &note),
                    ],
                ),
                Button(
                    if fixed[at] { "Drop the index" } else { "Add the index" },
                    variant: if fixed[at] {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Primary
                    },
                    size: ButtonSize::Sm,
                    on_click: toggle(cx.i, 4 + at as u64),
                ),
            ],
        )
    )];
    let kids = vec![
        heading(
            arena,
            t,
            "lantern-main",
            "One writer, two readers, 48 GB on disk.",
            20.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    for (k, q) in QUERIES.iter().enumerate() {
                        chip(arena, t, q.0, k == at, set(cx.i, 0, k))
                    }
                ],
            )
        ),
        split(arena, cx, (left, 1.0), (right, 1.0)),
    ];
    page(arena, cx, kids)
}
