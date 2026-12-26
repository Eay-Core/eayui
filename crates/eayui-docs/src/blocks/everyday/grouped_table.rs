//! A table that can be put together by city, by lamp or by the way it was sold.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            425,
            "tables-grouped-sales",
            "Grouped Sales",
            "Table That Groups Itself",
        ),
        (BlockCategory::Tables, "Groups"),
        "The same twelve rows by city, by lamp, or by where they were sold.",
        "Every group adds itself up and can be folded away. Sorting orders the groups and the rows in them, and the last line stays the same whatever you do, because no row is ever lost.",
        &["button", "icon"],
    ),
    grouped,
)];

/// City, lamp, where it was sold, pieces, euros.
const SALES: [([&str; 3], u32, u32); 12] = [
    (["Hamburg", "Bell Lamp", "Shop"], 14, 1_708),
    (["Hamburg", "Night Lamp", "Online"], 22, 1_408),
    (["Hamburg", "Reading Lamp", "Shop"], 5, 545),
    (["Lisbon", "Bell Lamp", "Online"], 9, 1_098),
    (["Lisbon", "Night Lamp", "Shop"], 31, 1_984),
    (["Lisbon", "Reading Lamp", "Online"], 4, 436),
    (["Osaka", "Bell Lamp", "Partner"], 18, 2_196),
    (["Osaka", "Night Lamp", "Partner"], 12, 768),
    (["Osaka", "Reading Lamp", "Online"], 7, 763),
    (["Oslo", "Bell Lamp", "Shop"], 6, 732),
    (["Oslo", "Night Lamp", "Online"], 16, 1_024),
    (["Oslo", "Reading Lamp", "Partner"], 11, 1_199),
];
const BY: [&str; 3] = ["By city", "By lamp", "By place"];
const SORTS: [&str; 3] = ["Name", "Pieces", "Euros"];

/// `13861` as `13,861`.
fn number(n: u32) -> String {
    if n < 1000 {
        return n.to_string();
    }
    format!("{},{:03}", n / 1000, n % 1000)
}

fn sum(rows: &[usize]) -> (u32, u32) {
    rows.iter()
        .fold((0, 0), |(p, e), k| (p + SALES[*k].1, e + SALES[*k].2))
}

/// The groups of column `by` with their rows, both in the order of `sort`.
fn groups(by: usize, sort: usize) -> Vec<(&'static str, Vec<usize>)> {
    let mut out: Vec<(&str, Vec<usize>)> = Vec::new();
    for (k, (names, ..)) in SALES.iter().enumerate() {
        match out.iter_mut().find(|g| g.0 == names[by]) {
            Some(group) => group.1.push(k),
            None => out.push((names[by], vec![k])),
        }
    }
    let most = |(pieces, euros): (u32, u32)| {
        std::cmp::Reverse(match sort {
            0 => 0,
            1 => pieces,
            _ => euros,
        })
    };
    for (_, rows) in &mut out {
        rows.sort_by_key(|k| most((SALES[*k].1, SALES[*k].2)));
    }
    out.sort_by_key(|(name, rows)| (most(sum(rows)), *name));
    out
}

fn grouped(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0 the grouping, 1 the order, 2..=4 one bit for each folded group of a grouping.
    let by = pick(arena, cx.i, 0, BY.len(), 0);
    let sort = pick(arena, cx.i, 1, SORTS.len(), 2);
    let folded = pick(arena, cx.i, 2 + by as u64, 1 << 4, 0);
    let groups = groups(by, sort);
    let everything: Vec<usize> = (0..SALES.len()).collect();
    let total = sum(&everything);
    // The two columns that the groups are not made of.
    let others: Vec<usize> = (0..3).filter(|k| *k != by).collect();

    let mut lines = vec![head(arena, cx, sort)];
    for (name, rows) in &groups {
        // The bit belongs to the name, so it stays with the group when the order changes.
        let first = rows.iter().min().copied().unwrap_or(0);
        let bit = 1
            << SALES[..first]
                .iter()
                .map(|s| s.0[by])
                .collect::<std::collections::BTreeSet<_>>()
                .len();
        let open = folded & bit == 0;
        let (pieces, euros) = sum(rows);
        let icon = if open {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        };
        let share = euros as f32 / total.1 as f32;
        lines.push(ui!(arena, t =>
            Row(
                w_full,
                h: 44.0,
                items_center,
                gap: 8.0,
                px: 12.0,
                bg: c.elevated.with_alpha(0.6),
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 2 + by as u64, folded ^ bit),
                accessible: Accessible::new(
                    AccessRole::Button,
                    format!("{name}, {} rows, {} euros", rows.len(), number(euros)),
                )
                .expanded(open),
                children: [
                    Icon(icon, size: 15.0, color: c.text_muted),
                    Row(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        items_center,
                        gap: 10.0,
                        children: [
                            Row(
                                w: 104.0,
                                shrink_0,
                                child: Text(
                                    *name,
                                    color: c.text,
                                    size: 13.5,
                                    weight: SemiBold,
                                    no_wrap,
                                ),
                            ),
                            if !cx.narrow() {
                                Row(
                                    w: 110.0,
                                    h: 5.0,
                                    rounded: 3.0,
                                    clip,
                                    bg: c.border,
                                    child: Container(w: 110.0 * share, h: 5.0, bg: c.accent),
                                )
                            }
                            if !cx.narrow() {
                                Text(
                                    format!("{:.0} %", share * 100.0),
                                    color: c.text_muted,
                                    size: 11.5,
                                    no_wrap,
                                )
                            }
                        ],
                    ),
                    cell(arena, cx, &number(pieces), true),
                    cell(arena, cx, &number(euros), true),
                ],
            )
        ));
        if !open {
            continue;
        }
        for k in rows {
            let (names, pieces, euros) = SALES[*k];
            let [a, b] = [others[0], others[1]].map(|o| names[o]);
            lines.push(ui!(arena, t =>
                Row(
                    w_full,
                    h: 36.0,
                    items_center,
                    gap: 8.0,
                    pl: 35.0,
                    pr: 12.0,
                    children: [
                        Column(
                            grow: 1.0,
                            basis_0,
                            min_w: 0.0,
                            child: Text(a, color: c.text_secondary, size: 13.0, no_wrap),
                        ),
                        if !cx.narrow() {
                            Column(
                                grow: 1.0,
                                basis_0,
                                min_w: 0.0,
                                child: Text(b, color: c.text_muted, size: 13.0, no_wrap),
                            )
                        }
                        cell(arena, cx, &number(pieces), false),
                        cell(arena, cx, &number(euros), false),
                    ],
                )
            ));
        }
    }
    lines.push(rule(arena, t));
    lines.push(ui!(arena, t =>
        Row(
            w_full,
            h: 46.0,
            items_center,
            gap: 8.0,
            px: 12.0,
            children: [
                Row(
                    grow: 1.0,
                    basis_0,
                    child: Text("All together", color: c.text, size: 13.5, weight: SemiBold),
                ),
                cell(arena, cx, &number(total.0), true),
                cell(arena, cx, &number(total.1), true),
            ],
        )
    ));
    let sub = format!("{} rows in {} groups", SALES.len(), groups.len());
    let title = heading(arena, t, "Lamps sold in June", &sub, 20.0);
    let all = (1 << groups.len()) - 1;
    let shut = folded == all;
    let tools = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_between,
            gap: 10.0,
            children: [
                Row(
                    gap: 6.0,
                    children: [
                        for (k, name) in BY.into_iter().enumerate() {
                            chip(arena, t, name, k == by, set(cx.i, 0, k))
                        }
                    ],
                ),
                Button(
                    if shut { "Unfold all" } else { "Fold all" },
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: set(cx.i, 2 + by as u64, if shut { 0 } else { all }),
                ),
            ],
        )
    );
    let table = ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            clip,
            children: [..lines],
        )
    );
    page(arena, cx, vec![title, tools, table])
}

/// The headings, which are also the buttons that sort.
fn head(arena: &mut UiArena, cx: &Cx, sort: usize) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mut cells = Vec::new();
    for (k, name) in SORTS.into_iter().enumerate() {
        let on = k == sort;
        let label = ui!(arena, t =>
            Row(
                items_center,
                gap: 4.0,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 1, k),
                accessible: Accessible::new(AccessRole::Button, format!("Sort by {name}"))
                    .selected(on),
                children: [
                    Text(
                        name,
                        color: if on { c.text } else { c.text_muted },
                        size: 12.0,
                        weight: Medium,
                        no_wrap,
                    ),
                    if on {
                        Icon(IconKind::ArrowDown, size: 12.0, color: c.text)
                    }
                ],
            )
        );
        cells.push(if k == 0 {
            ui!(arena, t => Row(grow: 1.0, basis_0, child: label))
        } else {
            ui!(arena, t => Row(w: side(cx), shrink_0, justify_end, child: label))
        });
    }
    ui!(arena, t =>
        Row(w_full, h: 38.0, items_center, gap: 8.0, px: 12.0, children: [..cells])
    )
}

/// Width of a column of numbers.
fn side(cx: &Cx) -> f32 {
    if cx.narrow() { 62.0 } else { 90.0 }
}

fn cell(arena: &mut UiArena, cx: &Cx, text: &str, bold: bool) -> NodeId {
    let c = &cx.t.colors;
    let color = if bold { c.text } else { c.text_secondary };
    ui!(arena, cx.t =>
        Row(
            w: side(cx),
            shrink_0,
            justify_end,
            child: Text(text, color: color, size: 12.5, family: Mono, no_wrap),
        )
    )
}
