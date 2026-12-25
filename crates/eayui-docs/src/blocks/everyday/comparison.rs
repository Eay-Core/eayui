//! Comparison: us next to two others, and what a move would cost.

use super::*;
use eayui_components::{Slider, Switch};
use eayui_core::auto_drag_action;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                389,
                "comparison-table",
                "Side by Side",
                "Three Products Side by Side",
            ),
            (BlockCategory::Comparison, "Feature tables"),
            "What each one can do, with a switch for only the differences.",
            "The totals under the names count the rows on screen. Rows where everybody has the same answer fold away with one switch.",
            &["switch", "badge", "separator"],
        ),
        table,
    ),
    (
        entry(
            (
                390,
                "comparison-costs",
                "Cost of Moving",
                "What You Save by Moving",
            ),
            (BlockCategory::Comparison, "Calculators"),
            "Choose what you use now, set the number of people, and read the difference.",
            "The bars share one scale, so their lengths can be compared. When staying is cheaper, the block says that too.",
            &["slider", "button"],
        ),
        costs,
    ),
];

const NAMES: [&str; 3] = ["Lantern", "Bigbox", "Spreadsheet"];
const ROWS: [(&str, [bool; 3]); 8] = [
    ("Counts stock in two places", [true, true, false]),
    ("Prints labels", [true, true, false]),
    ("Works without the internet", [true, false, true]),
    ("Undo for a whole day", [true, false, false]),
    ("Prices in several currencies", [true, true, true]),
    ("Till for the shop", [false, true, false]),
    ("Export everything", [true, true, true]),
    ("Answers from a person", [true, false, false]),
];

fn table(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let only = flag(arena, cx.i, 0, false);
    let rows: Vec<_> = ROWS
        .iter()
        .filter(|(_, has)| !only || has.iter().any(|h| *h != has[0]))
        .collect();
    let cell = if cx.narrow() { 62.0 } else { 128.0 };
    let mut kids = vec![];
    let head = ui!(arena, t =>
        Row(
            w_full,
            items_end,
            children: [
                Container(grow: 1.0, basis_0, min_w: 0.0),
                for (k, name) in NAMES.iter().enumerate() {
                    let has = rows.iter().filter(|(_, has)| has[k]).count();
                    Column(
                        w: cell,
                        shrink_0,
                        items_center,
                        gap: 3.0,
                        py: 10.0,
                        rounded_t: t.radius.md,
                        bg: if k == 0 { c.accent_subtle } else { c.accent_subtle.with_alpha(0.0) },
                        children: [
                            Text(
                                *name,
                                color: if k == 0 { c.accent } else { c.text },
                                size: if cx.narrow() { 11.0 } else { 14.0 },
                                weight: SemiBold,
                                no_wrap,
                            ),
                            Text(format!("{has} of {}", rows.len()), color: c.text_muted, size: 11.0),
                        ],
                    )
                }
            ],
        )
    );
    kids.push(head);
    for (what, has) in rows {
        kids.push(rule(arena, t));
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_stretch,
                children: [
                    Row(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        items_center,
                        py: 11.0,
                        child: Text(*what, color: c.text, size: 13.0),
                    ),
                    for (k, yes) in has.iter().enumerate() {
                        let word = format!("{}: {}", NAMES[k], if *yes { "yes" } else { "no" });
                        Row(
                            w: cell,
                            shrink_0,
                            items_center,
                            justify_center,
                            bg: if k == 0 { c.accent_subtle } else { c.accent_subtle.with_alpha(0.0) },
                            accessible: Accessible::new(AccessRole::Image, word),
                            child: Icon(
                                if *yes { IconKind::Check } else { IconKind::Minus },
                                size: 15.0,
                                color: match (*yes, k) {
                                    (true, 0) => c.accent,
                                    (true, _) => c.text,
                                    _ => c.text_muted.with_alpha(0.5),
                                },
                            ),
                        )
                    }
                ],
            )
        ));
    }
    let title = heading(
        arena,
        t,
        "How Lantern compares",
        "Checked in May. Bigbox has a till, and we do not.",
        24.0,
    );
    let switch = ui!(arena, t =>
        Row(child: Switch("Only the differences", only, on_click: toggle(cx.i, 0)))
    );
    let rows = ui!(arena, t => Column(w_full, children: [..kids]));
    page(arena, cx, vec![title, switch, rows])
}

/// `(name, euros a month for the shop, euros a month for each person)`.
const NOW: [(&str, u32, u32); 3] = [
    ("Bigbox", 90, 18),
    ("Three small tools", 45, 26),
    ("A spreadsheet", 0, 4),
];
const OURS: (u32, u32) = (30, 9);

fn costs(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, NOW.len(), 0);
    let slide = key(cx.i, 1);
    let people = (1.0 + arena.auto_ratio(slide, 11.0 / 59.0) * 59.0).round();
    let year = |(shop, each): (u32, u32)| (shop + each * people as u32) * 12;
    let (theirs, ours) = (year((NOW[now].1, NOW[now].2)), year(OURS));
    let most = theirs.max(ours) as f32;
    let wide = (cx.w - 90.0).clamp(200.0, 380.0);

    let mut left = vec![ui!(arena, t =>
        Text("What do you use now?", color: c.text, size: 15.0, weight: SemiBold)
    )];
    for (k, (name, shop, each)) in NOW.iter().enumerate() {
        let words = two_lines(
            arena,
            t,
            name,
            &format!("€{shop} a month and €{each} a person"),
        );
        left.push(choice(
            arena,
            t,
            (name, k == now),
            vec![words],
            set(cx.i, 0, k),
        ));
    }
    left.push(ui!(arena, t =>
        Text(format!("{people:.0} people"), color: c.text, size: 15.0, weight: SemiBold)
    ));
    left.push(
        Slider::new(people, 1.0, 60.0)
            .width(wide)
            .show_value(false)
            .on_change(Action::from_id(auto_drag_action(slide)))
            .build(arena, t),
    );

    let (title, color) = match theirs.checked_sub(ours) {
        Some(saved) => (format!("€{saved} less a year"), c.success),
        None => (format!("€{} more a year", ours - theirs), c.warning),
    };
    let sub = if theirs >= ours {
        "And one bill in place of several."
    } else {
        "Stay where you are, until the sheet starts to hurt."
    };
    let mut right = vec![
        ui!(arena, t => Text(title, color: color, size: 26.0, weight: SemiBold)),
        ui!(arena, t => Text(sub, color: c.text_secondary, size: 13.5)),
    ];
    for (slot, (name, cost, color)) in [
        (NOW[now].0, theirs, c.text_muted),
        ("Lantern", ours, c.accent),
    ]
    .into_iter()
    .enumerate()
    {
        let part = arena.animate_spring(key(cx.i, 4 + slot as u64), cost as f32 / most);
        right.push(ui!(arena, t =>
            Column(
                w_full,
                gap: 6.0,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text(name, color: c.text, size: 13.0, weight: Medium),
                            Text(format!("€{cost}"), color: c.text_muted, size: 12.0, family: Mono),
                        ],
                    ),
                    Row(
                        w_full,
                        children: [
                            Container(
                                h: 14.0,
                                grow: part.max(0.01),
                                basis_0,
                                rounded: 5.0,
                                bg: color,
                            ),
                            Container(grow: (1.0 - part).max(0.0), basis_0),
                        ],
                    ),
                ],
            )
        ));
    }
    let right = card(arena, cx, right);
    let kids = vec![
        heading(
            arena,
            t,
            "Is it worth the move?",
            "Prices without tax, paid by the month.",
            24.0,
        ),
        split(arena, cx, (left, 1.0), (vec![right], 1.0)),
    ];
    page(arena, cx, kids)
}
