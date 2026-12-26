//! Reading a change piece by piece, and taking only what is good.

use super::super::navbar::{ask, put};
use super::*;
use eayui_components::{DiffKind, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            423,
            "devtools-change-review",
            "Change Review",
            "Change Taken Piece by Piece",
        ),
        (BlockCategory::DevTools, "Code review"),
        "Three pieces of a change: keep the new lines or the old ones.",
        "Decide on every piece, or take them all at once. The other tab shows the file as it comes out of what you chose, with the lines counted again.",
        &["button", "badge", "icon"],
    ),
    review,
)];

use DiffKind::{Add, Context, Remove};

/// Lines between the pieces have piece 0, the pieces count from 1.
const LINES: [(usize, DiffKind, &str); 22] = [
    (0, Context, "const FREE: u32 = 80;"),
    (0, Context, ""),
    (1, Remove, "fn price(n: u32) -> u32 {"),
    (1, Remove, "    n * 64"),
    (1, Remove, "}"),
    (1, Add, "/// Price of `n` lamps."),
    (1, Add, "fn price(n: u32) -> u32 {"),
    (1, Add, "    let each = if n < 5 { 64 }"),
    (1, Add, "        else { 58 };"),
    (1, Add, "    n * each"),
    (1, Add, "}"),
    (0, Context, ""),
    (0, Context, "fn sending(sum: u32) -> u32 {"),
    (2, Remove, "    if sum > FREE { 0 } else { 6 }"),
    (2, Add, "    if sum >= FREE { 0 } else { 6 }"),
    (0, Context, "}"),
    (0, Context, ""),
    (0, Context, "fn total(n: u32) -> u32 {"),
    (0, Context, "    let sum = price(n);"),
    (3, Add, "    println!(\"{sum}\");"),
    (0, Context, "    sum + sending(sum)"),
    (0, Context, "}"),
];
/// What each piece is about.
const PIECES: [&str; 3] = [
    "Five lamps are cheaper",
    "Free sending from 80, not above it",
    "Print the sum",
];

const OPEN: usize = 0;
const NEW: usize = 1;
const OLD: usize = 2;

/// Whether a line is in the file, with the pieces decided like this.
fn stays(kind: DiffKind, decided: usize) -> bool {
    match kind {
        Context => true,
        Add => decided == NEW,
        // What is not decided yet stays as it was.
        Remove => decided != NEW,
    }
}

fn review(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0..=2 the pieces, 3 the tab, 4 whether it is saved, 5 all at once.
    if let Some(all) = asked(arena, cx.i, 5, 3) {
        for k in 0..3 {
            put(arena, cx.i, k, all);
        }
        put(arena, cx.i, 4, 0);
    }
    let decided: [usize; 3] = std::array::from_fn(|k| pick(arena, cx.i, k as u64, 3, OPEN));
    let of = |piece: usize| piece.checked_sub(1).map_or(NEW, |k| decided[k]);
    let taken = |kind: DiffKind| {
        LINES
            .iter()
            .filter(|(p, k, _)| *k == kind && *p > 0 && of(*p) == NEW)
            .count()
    };
    let (plus, minus) = (taken(Add), taken(Remove));
    if pick(arena, cx.i, 4, 2, 0) == 1 {
        let news = decided.iter().filter(|d| **d == NEW).count();
        return finished(
            arena,
            cx,
            (IconKind::GitCommit, c.success),
            (
                "price.rs is saved",
                &format!("{news} of 3 pieces taken: {plus} lines more, {minus} lines less."),
            ),
            ("Read it again", ask(cx.i, 5, OPEN)),
        );
    }
    let result = pick(arena, cx.i, 3, 2, 0) == 1;
    let left = decided.iter().filter(|d| **d == OPEN).count();

    let mut rows = Vec::new();
    let (mut old_at, mut new_at, mut last) = (0, 0, 0);
    for (piece, kind, text) in LINES {
        let mine = of(piece);
        if result {
            if stays(kind, mine) {
                new_at += 1;
                let from = piece > 0 && kind == Add;
                rows.push(line(arena, cx, (new_at, None), (Context, from), text));
            }
            continue;
        }
        if piece > 0 && piece != last {
            rows.push(bar(arena, cx, piece - 1, mine));
        }
        last = piece;
        old_at += usize::from(kind != Add);
        new_at += usize::from(kind != Remove);
        let no = if kind == Remove { old_at } else { new_at };
        let gone = piece > 0 && mine != OPEN && !stays(kind, mine);
        let row = line(arena, cx, (no, Some(kind)), (kind, false), text);
        rows.push(ui!(arena, t =>
            Column(w_full, opacity: if gone { 0.35 } else { 1.0 }, child: row)
        ));
    }
    let tabs = ui!(arena, t =>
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
                        for (k, name) in ["Change", "Result"].into_iter().enumerate() {
                            chip(arena, t, name, usize::from(result) == k, set(cx.i, 3, k))
                        }
                    ],
                ),
                Row(
                    items_center,
                    gap: 10.0,
                    children: [
                        Text(format!("+{plus}"), color: c.success, size: 12.5, family: Mono),
                        Text(format!("−{minus}"), color: c.danger, size: 12.5, family: Mono),
                    ],
                ),
            ],
        )
    );
    let sub = match left {
        0 => "Everything is decided.".to_string(),
        1 => "1 piece is still open.".to_string(),
        n => format!("{n} pieces are still open."),
    };
    let title = heading(arena, t, "price.rs", &sub, 20.0);
    let file = ui!(arena, t =>
        Column(
            w_full,
            py: 6.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            clip,
            children: [..rows],
        )
    );
    let under = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            gap: 8.0,
            children: [
                Button(
                    "Save the file",
                    size: ButtonSize::Sm,
                    leading_icon: IconKind::Save,
                    disabled: left > 0,
                    on_click: set(cx.i, 4, 1),
                ),
                if left > 0 {
                    Button(
                        "Take everything",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: ask(cx.i, 5, NEW),
                    )
                }
                if left < 3 {
                    Button(
                        "Start over",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: ask(cx.i, 5, OPEN),
                    )
                }
            ],
        )
    );
    page(arena, cx, vec![title, tabs, file, under])
}

/// The bar over a piece, with its two buttons.
fn bar(arena: &mut UiArena, cx: &Cx, k: usize, decided: usize) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mut picks = Vec::new();
    for (value, name) in [(NEW, "New"), (OLD, "Old")] {
        let on = decided == value;
        picks.push(ui!(arena, t =>
            Button(
                name,
                a11y_label: format!("{}: {}", PIECES[k], name.to_lowercase()),
                variant: if on { ButtonVariant::Primary } else { ButtonVariant::Outline },
                size: ButtonSize::Xs,
                on_click: set(cx.i, k as u64, if on { OPEN } else { value }),
            )
        ));
    }
    ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 10.0,
            px: 12.0,
            py: 6.0,
            my: 4.0,
            bg: c.elevated,
            children: [
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    child: Text(PIECES[k], color: c.text_secondary, size: 12.5, weight: Medium),
                ),
                Row(gap: 6.0, shrink_0, children: [..picks]),
            ],
        )
    )
}

/// One line of code. `mark` is there while the change is shown, `new` tints a line that came in.
fn line(
    arena: &mut UiArena,
    cx: &Cx,
    (no, mark): (usize, Option<DiffKind>),
    (kind, new): (DiffKind, bool),
    text: &str,
) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let size = if cx.narrow() { 10.5 } else { 12.5 };
    let (sign, bg, fg) = match kind {
        Add => ("+", c.success.with_alpha(0.13), c.success),
        Remove => ("−", c.danger.with_alpha(0.13), c.danger),
        Context if new => (" ", c.success.with_alpha(0.07), c.text_muted),
        Context => (" ", c.surface, c.text_muted),
    };
    ui!(arena, t =>
        Row(
            w_full,
            h: size + 9.0,
            items_center,
            gap: 8.0,
            px: 10.0,
            bg: bg,
            children: [
                Row(
                    w: 20.0,
                    shrink_0,
                    justify_end,
                    child: Text(no.to_string(), color: c.text_muted, size: size, family: Mono),
                ),
                if mark.is_some() {
                    Text(sign, color: fg, size: size, family: Mono)
                }
                Text(text, color: c.text, size: size, family: Mono, no_wrap),
            ],
        )
    )
}
