//! Lists that are added to, changed and cleaned up: a stock list, and orders in bulk.

use super::chat::round;
use super::*;
use eayui_components::{Checkbox, CheckboxState, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                370,
                "crud-stock-list",
                "Stock List",
                "Stock List with Editing in the Row",
            ),
            (BlockCategory::Crud, "One at a time"),
            "Add, rename, count and delete without leaving the list.",
            "A row turns into its own form. Deleting can be undone, and low stock is marked by itself.",
            &["text-input", "badge", "button"],
        ),
        stock,
    ),
    (
        entry(
            (
                371,
                "crud-bulk-orders",
                "Orders in Bulk",
                "Orders, Many at Once",
            ),
            (BlockCategory::Crud, "Many at once"),
            "Select orders and move them on together.",
            "The box at the top selects what is shown, and only that. The bar appears with the first tick.",
            &["checkbox", "badge", "button"],
        ),
        bulk,
    ),
];

const START: [(&str, usize); 5] = [
    ("Bell Lamp, clay", 14),
    ("Bell Lamp, moss", 3),
    ("Night Lamp", 22),
    ("Reading Lamp", 0),
    ("Spare bulb, warm", 140),
];
/// The most rows the demo keeps.
const ROWS: usize = 8;
const MOST: usize = 999;

fn stock(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0 the open row plus one, 1 rows so far, 2.. names, 10.. counts, 18.. deleted,
    // 26 the row deleted last plus one, 27 the search, 28 what was asked for.
    let deleted = |k: usize| key(cx.i, 18 + k as u64);
    match asked(arena, cx.i, 28, 2 + ROWS) {
        Some(0) => {
            let rows = pick(arena, cx.i, 1, ROWS + 1, START.len());
            arena.set_auto_int(key(cx.i, 1), rows as i64 + 1);
            arena.set_auto_int(key(cx.i, 0), rows as i64 + 1);
            arena.focus_auto_field(key(cx.i, 2 + rows as u64));
        }
        Some(1) => {
            if let Some(k) = pick(arena, cx.i, 26, ROWS + 1, 0).checked_sub(1) {
                arena.set_auto_int(deleted(k), 0);
            }
            arena.set_auto_int(key(cx.i, 26), 0);
        }
        Some(k) => {
            arena.set_auto_int(deleted(k - 2), 1);
            arena.set_auto_int(key(cx.i, 26), k as i64 - 1);
            arena.set_auto_int(key(cx.i, 0), 0);
        }
        None => {}
    }
    let open = pick(arena, cx.i, 0, ROWS + 1, 0);
    let rows = pick(arena, cx.i, 1, ROWS + 1, START.len());
    let last = pick(arena, cx.i, 26, ROWS + 1, 0);
    let query = typed(arena, cx, 27, "");
    let mut names = Vec::new();
    let mut counts = Vec::new();
    for k in 0..rows {
        let (name, count) = START.get(k).copied().unwrap_or(("", 1));
        names.push(typed(arena, cx, 2 + k as u64, name));
        counts.push(pick(arena, cx.i, 10 + k as u64, MOST + 1, count));
    }
    let there: Vec<usize> = (0..rows)
        .filter(|k| pick(arena, cx.i, 18 + *k as u64, 2, 0) == 0)
        .collect();
    let wanted = query.trim().to_lowercase();
    let shown: Vec<usize> = there
        .iter()
        .copied()
        .filter(|k| open == k + 1 || names[*k].to_lowercase().contains(&wanted))
        .collect();

    let pieces: usize = there.iter().map(|k| counts[*k]).sum();

    let mut kids = Vec::new();
    for &k in &shown {
        if !kids.is_empty() {
            kids.push(rule(arena, t));
        }
        let (name, count) = (names[k].trim(), counts[k]);
        if open == k + 1 {
            let done = set(cx.i, 0, 0);
            let named = !name.is_empty();
            let name_key = key(cx.i, 2 + k as u64);
            arena.set_auto_field_submit(name_key, true, named.then(|| done.id()));
            let look = (c.text, c.elevated);
            let count_slot = 10 + k as u64;
            let less = set(cx.i, count_slot, count.saturating_sub(1));
            let more = set(cx.i, count_slot, (count + 1).min(MOST));
            let form = ui!(arena, t =>
                Column(
                    w_full,
                    py: 12.0,
                    gap: 10.0,
                    children: [
                        TextInput(&names[k], placeholder: "What is it?", field_id: name_key),
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: 12.0,
                            children: [
                                Row(
                                    items_center,
                                    gap: 4.0,
                                    children: [
                                        round(arena, t, (IconKind::Minus, "One less"), look, less),
                                        Row(
                                            w: 38.0,
                                            justify_center,
                                            child: Text(
                                                count.to_string(),
                                                color: c.text,
                                                size: 15.0,
                                                weight: SemiBold,
                                            ),
                                        ),
                                        round(arena, t, (IconKind::Plus, "One more"), look, more),
                                    ],
                                ),
                                Button(
                                    "Done",
                                    size: ButtonSize::Sm,
                                    disabled: !named,
                                    on_click: done,
                                ),
                            ],
                        ),
                    ],
                )
            );
            kids.push(form);
            continue;
        }
        let (label, tone) = match count {
            0 => ("Sold out".to_string(), BadgeTone::Danger),
            n if n < 5 => (format!("{n} left"), BadgeTone::Warning),
            n => (format!("{n} here"), BadgeTone::Neutral),
        };
        let acts = [
            ("Change", IconKind::Pencil, set(cx.i, 0, k + 1)),
            ("Delete", IconKind::Trash, set(cx.i, 28, k + 3)),
        ];
        kids.push(ui!(arena, t =>
            Container(
                w_full,
                py: 9.0,
                child: Row(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        two_lines(arena, t, name, &format!("LMP-{:03}", 100 + k * 7)),
                        Badge(&label, tone: tone),
                        for (what, icon, act) in acts {
                            Button(
                                "",
                                a11y_label: format!("{what} {name}"),
                                leading_icon: icon,
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                disabled: open > 0,
                                on_click: act,
                            )
                        }
                    ],
                ),
            )
        ));
    }
    if shown.is_empty() {
        kids.push(ui!(arena, t =>
            Container(
                w_full,
                py: 18.0,
                child: heading(arena, t, "Nothing here", "No thing has that in its name.", 15.0),
            )
        ));
    }
    let all = ui!(arena, t =>
        Column(
            w_full,
            gap: 14.0,
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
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
                                    "Stock",
                                    &format!("{} things, {pieces} pieces", there.len()),
                                    21.0,
                                ),
                            ],
                        ),
                        Button(
                            "Add",
                            leading_icon: IconKind::Plus,
                            size: ButtonSize::Sm,
                            // An unnamed row is finished first.
                            disabled: rows == ROWS || open > 0,
                            on_click: set(cx.i, 28, 1),
                        ),
                    ],
                ),
                TextInput(&query, placeholder: "Search the shelf", field_id: key(cx.i, 27)),
                Column(
                    w_full,
                    px: 16.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [..kids],
                ),
                if let Some(k) = last.checked_sub(1) {
                    let s = ui!(arena, t =>
                        Text(
                            &format!("{} is gone", names[k].trim()),
                            color: c.text_muted,
                            size: 12.0,
                        )
                    );
                    let undo = ui!(arena, t =>
                        Button(
                            "Undo",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: set(cx.i, 28, 2),
                        )
                    );
                    Row(w_full, items_center, justify_between, gap: 12.0, children: [s, undo])
                }
            ],
        )
    );
    over_page(arena, cx, 560.0, all)
}

const ORDERS: [(&str, &str, u32, usize); 7] = [
    ("2047", "Nora Lind", 122, 0),
    ("2046", "Tomas Reyes", 64, 0),
    ("2045", "Aiko Sato", 218, 1),
    ("2044", "Paul Brandt", 89, 0),
    ("2043", "Ella Quist", 109, 2),
    ("2042", "Ben Adeyemi", 173, 1),
    ("2041", "Lucia Vega", 64, 2),
];
const STATES: [(&str, BadgeTone); 3] = [
    ("New", BadgeTone::Accent),
    ("Packed", BadgeTone::Warning),
    ("Sent", BadgeTone::Success),
];

fn bulk(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slot 0 has one bit for each selected order, 1.. their states, 10 the filter.
    let mut picked = pick(arena, cx.i, 0, 1 << ORDERS.len(), 0);
    if let Some(to) = asked(arena, cx.i, 9, STATES.len()) {
        for k in (0..ORDERS.len()).filter(|k| picked & (1 << k) != 0) {
            arena.set_auto_int(key(cx.i, 1 + k as u64), to as i64);
        }
        arena.set_auto_int(key(cx.i, 0), 0);
        picked = 0;
    }
    let only = pick(arena, cx.i, 10, STATES.len() + 1, 0);
    let states: Vec<usize> = ORDERS
        .iter()
        .enumerate()
        .map(|(k, o)| pick(arena, cx.i, 1 + k as u64, STATES.len(), o.3))
        .collect();
    let shown: Vec<usize> = (0..ORDERS.len())
        .filter(|k| only == 0 || states[*k] + 1 == only)
        .collect();
    let all: usize = shown.iter().map(|k| 1 << k).sum();
    // What a filter hides is not selected any more.
    if picked & !all != 0 {
        picked &= all;
        arena.set_auto_int(key(cx.i, 0), picked as i64);
    }
    let many = picked.count_ones();

    let title = heading(arena, t, "Orders", "This week", 21.0);
    let filters = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 6.0,
            children: [
                chip(arena, t, "All", only == 0, set(cx.i, 10, 0)),
                for (k, (name, _)) in STATES.iter().enumerate() {
                    let n = states.iter().filter(|s| **s == k).count();
                    let label = format!("{name} {n}");
                    chip(arena, t, &label, only == k + 1, set(cx.i, 10, k + 1))
                }
            ],
        )
    );

    let state = match picked {
        0 => CheckboxState::Unchecked,
        p if p == all => CheckboxState::Checked,
        _ => CheckboxState::Indeterminate,
    };
    let list = ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            clip,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    h: 54.0,
                    items_center,
                    gap: 12.0,
                    px: 16.0,
                    bg: if many > 0 { c.accent_subtle } else { c.elevated.with_alpha(0.5) },
                    children: [
                        Checkbox(
                            state,
                            anim_id: key(cx.i, 11),
                            on_click: set(cx.i, 0, if picked == all { 0 } else { all }),
                        ),
                        if many == 0 {
                            Column(
                                grow: 1.0,
                                basis_0,
                                min_w: 0.0,
                                gap: 0.0,
                                children: [
                                    Text(
                                        "Select all that are shown",
                                        color: c.text_muted,
                                        size: 12.0,
                                    ),
                                ],
                            )
                        } else {
                            let sum: u32 = (0..ORDERS.len())
                                .filter(|k| picked & (1 << k) != 0)
                                .map(|k| ORDERS[k].2)
                                .sum();
                            two_lines(
                                arena,
                                t,
                                &format!("{many} selected"),
                                &format!("€{sum} together"),
                            ),
                            for (k, label) in [(1, "Pack"), (2, "Send")] {
                                let look = if k == 2 {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                };
                                Button(
                                    label,
                                    variant: look,
                                    size: ButtonSize::Sm,
                                    on_click: set(cx.i, 9, k + 1),
                                )
                            }
                        }
                    ],
                ),
                for &k in &shown {
                    let (number, who, sum, _) = ORDERS[k];
                    let on = picked & (1 << k) != 0;
                    let act = set(cx.i, 0, picked ^ (1 << k));
                    let (label, tone) = STATES[states[k]];
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        px: 16.0,
                        py: 10.0,
                        bg: if on { c.accent_subtle } else { c.surface },
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: act,
                        accessible: Accessible::new(AccessRole::Button, who).selected(on),
                        children: [
                            Checkbox::from_bool(on).anim_id(key(cx.i, 12 + k as u64)).on_click(act),
                            two_lines(arena, t, who, &format!("Order {number}")),
                            Badge(label, tone: tone),
                            Row(
                                w: 52.0,
                                justify_end,
                                child: Text(
                                    format!("€{sum}"),
                                    color: c.text,
                                    size: 13.0,
                                    weight: Medium,
                                ),
                            ),
                        ],
                    )
                }
                if shown.is_empty() {
                    Container(
                        w_full,
                        p: 20.0,
                        child: heading(arena, t, "None left", "Every order has moved on.", 15.0),
                    )
                }
            ],
        )
    );
    page(arena, cx, vec![title, filters, list])
}
