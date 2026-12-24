//! Reviews: the stars taken apart, and a place to write one.

use super::*;
use eayui_components::{ControlSize, Rating, TextArea};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                354,
                "reviews-breakdown",
                "Star Breakdown",
                "Reviews by Stars",
            ),
            (BlockCategory::Reviews, "Lists"),
            "The average, how the stars are spread, and the words behind them.",
            "Tap a bar to read only those reviews. Finding one helpful counts it right away.",
            &["rating", "avatar", "button"],
        ),
        breakdown,
    ),
    (
        entry(
            (
                355,
                "reviews-write",
                "Write a Review",
                "Write a Review and See It",
            ),
            (BlockCategory::Reviews, "Forms"),
            "Stars first, words second, and a preview that is already the review.",
            "The question changes with the stars. The button waits for both, then the review joins the list.",
            &["rating", "text-area", "button"],
        ),
        write,
    ),
];

/// Reviews with one star up to five.
const SPREAD: [u32; 5] = [3, 2, 9, 41, 128];
const REVIEWS: [(&str, usize, &str, &str, usize); 5] = [
    (
        "Nora Lind",
        5,
        "Warm light, no flicker",
        "It hangs over our table and everybody asks about it.",
        14,
    ),
    (
        "Tomas Reyes",
        4,
        "Lovely, short cable",
        "The glaze is even nicer than in the pictures. The cable could be longer.",
        9,
    ),
    (
        "Aiko Sato",
        5,
        "Repaired for free",
        "The shade broke in a move. They sent a new one within a week.",
        22,
    ),
    (
        "Paul Brandt",
        3,
        "Good, but heavy",
        "My shelf needed a second screw. After that it was fine.",
        4,
    ),
    (
        "Ella Quist",
        1,
        "Came in the wrong colour",
        "Exchanged without a word, still two weeks of waiting.",
        2,
    ),
];

fn stars(arena: &mut UiArena, t: &EayTheme, n: usize) -> NodeId {
    Rating::new(n, 5)
        .size(ControlSize::Sm)
        .show_value(false)
        .read_only(true)
        .build(arena, t)
}

/// One review: who, how many stars, and the words.
fn review(
    arena: &mut UiArena,
    cx: &Cx,
    (name, n, title, words): (&str, usize, &str, &str),
    foot: Option<NodeId>,
) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mut who = vec![
        face(arena, t, name, 32.0),
        two_lines(arena, t, name, "Bought this lamp"),
    ];
    let given = stars(arena, t, n);
    if !cx.narrow() {
        who.push(given);
    }
    let mut kids = vec![row(arena, 10.0, who)];
    if cx.narrow() {
        kids.push(given);
    }
    kids.extend([
        text_semibold(arena, title, c.text, 14.0),
        text(arena, words, c.text_secondary, 13.0),
    ]);
    kids.extend(foot);
    panel(arena, t, 9.0, kids)
}

fn breakdown(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Zero shows every review.
    let only = pick(arena, cx.i, 0, 6, 0);
    let all: u32 = SPREAD.iter().sum();
    let sum: u32 = SPREAD.iter().zip(1..).map(|(n, s)| n * s).sum();
    let average = sum as f32 / all as f32;

    let big = text_semibold(arena, format!("{average:.1}"), c.text, 46.0);
    let row_of = Rating::new(5, 5)
        .value_f32(average)
        .show_value(false)
        .read_only(true)
        .build(arena, t);
    let count = muted(arena, t, &format!("{all} reviews"));
    let beside = div().col().gap(4.0).children([row_of, count]);
    let beside = beside.build(arena);
    let mut left = vec![group(arena, 14.0, vec![big, beside])];
    let mut bars = Vec::new();
    for n in (1..=5).rev() {
        let share = SPREAD[n - 1] as f32 / all as f32;
        let on = only == n;
        let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
            div().grow(grow).basis_0().h_full().bg(color).build(arena)
        };
        let strong = only == 0 || on;
        let gold = Rgba::hex(0xE9A23B).with_alpha(if strong { 1.0 } else { 0.35 });
        let parts = [
            part(arena, share, gold),
            part(arena, 1.0 - share, c.elevated),
        ];
        let bar = div()
            .row()
            .grow(1.0)
            .basis_0()
            .h(8.0)
            .rounded(4.0)
            .clip()
            .children(parts)
            .build(arena);
        let name = text_medium(arena, format!("{n} ★"), c.text, 12.5);
        let name = div().w(30.0).shrink_0().child(name).build(arena);
        let count = mono(arena, t, SPREAD[n - 1].to_string());
        let count = div().row().w(28.0).shrink_0().justify_end().child(count);
        let count = count.build(arena);
        let act = set(cx.i, 0, if on { 0 } else { n });
        bars.push(
            div()
                .row()
                .w_full()
                .items_center()
                .gap(10.0)
                .px(8.0)
                .py(6.0)
                .rounded(t.radius.md)
                .bg(if on {
                    c.accent_subtle
                } else {
                    c.surface.with_alpha(0.0)
                })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(act)
                .accessible(
                    Accessible::new(AccessRole::Button, format!("Only {n} stars")).selected(on),
                )
                .children([name, bar, count])
                .build(arena),
        );
    }
    left.push(div().col().w_full().gap(2.0).children(bars).build(arena));
    if only > 0 {
        let every = set(cx.i, 0, 0);
        left.push(button(
            arena,
            t,
            "Show all reviews",
            ButtonVariant::Ghost,
            every,
        ));
    }

    let mut right = Vec::new();
    for (k, (name, n, title, words, helped)) in REVIEWS.iter().enumerate() {
        if only != 0 && only != *n {
            continue;
        }
        let mine = flag(arena, cx.i, 1 + k as u64, false);
        let label = format!("Helpful, {}", helped + usize::from(mine));
        let act = toggle(cx.i, 1 + k as u64);
        let help = chip(arena, t, &label, mine, act);
        let help = div().row().child(help).build(arena);
        right.push(review(arena, cx, (name, *n, title, words), Some(help)));
    }
    if right.is_empty() {
        let none = heading(
            arena,
            t,
            "Only stars here",
            "Nobody who gave this many wrote a word.",
            15.0,
        );
        right.push(panel(arena, t, 0.0, vec![none]));
    }
    let title = heading(
        arena,
        t,
        "What people say",
        "From people who bought the lamp",
        21.0,
    );
    let body = split(arena, cx, (left, 1.0), (right, 1.7));
    page(arena, cx, vec![title, body])
}

fn write(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let n = pick(arena, cx.i, 0, 6, 0);
    let words = typed(arena, cx, 1, "");
    let sent = flag(arena, cx.i, 2, false);
    let title = match n {
        0 => "Pick your stars",
        1 | 2 => "Sorry to hear that",
        3 => "It is all right",
        4 => "Really good",
        _ => "I love it",
    };
    if sent {
        let done = vec![
            tile(arena, t, IconKind::CircleCheck, c.success, 38.0),
            two_lines(
                arena,
                t,
                "Thank you",
                "Your review is the first one on the page now",
            ),
            button(
                arena,
                t,
                "Change it",
                ButtonVariant::Outline,
                toggle(cx.i, 2),
            ),
        ];
        let done = row(arena, 12.0, done);
        let mine = review(arena, cx, ("You", n, title, words.trim()), None);
        let (name, stars, head, text, _) = REVIEWS[0];
        let next = review(arena, cx, (name, stars, head, text), None);
        let kids = [done, mine, next];
        let list = div().col().w_full().gap(14.0).children(kids).build(arena);
        return over_page(arena, cx, 520.0, list);
    }
    let ask = match n {
        0 => "How is the lamp?",
        1 | 2 => "What went wrong? We read every one of these.",
        3 => "What would make it better?",
        _ => "What do you like about it?",
    };
    let head = heading(arena, t, title, "The Bell Lamp, bought in October", 20.0);
    let rating = (1..=5)
        .map(|k| {
            let star = if k <= n {
                Icon::filled(IconKind::Star).color(Rgba::hex(0xE9A23B))
            } else {
                Icon::new(IconKind::Star).color(c.border_strong)
            };
            let star = star.size(30.0).build(arena, t);
            div()
                .p(4.0)
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, k))
                .accessible(
                    Accessible::new(AccessRole::Button, format!("{k} stars")).selected(k == n),
                )
                .child(star)
                .build(arena)
        })
        .collect();
    let rating = group(arena, 2.0, rating);
    let area = TextArea::new(&words)
        .label(ask)
        .placeholder("A sentence is enough")
        .field_id(key(cx.i, 1))
        .build(arena, t);
    let ready = n > 0 && words.trim().chars().count() >= 10;
    let missing = match (n, ready) {
        (0, _) => "Stars first",
        (_, false) => "A few more words",
        _ => "Shown with your first name",
    };
    let missing = muted(arena, t, missing);
    let send = Button::new("Post review")
        .size(ButtonSize::Sm)
        .disabled(!ready)
        .on_click(toggle(cx.i, 2))
        .build(arena, t);
    let foot = spread(arena, vec![missing, send]);
    let card = panel(arena, t, 16.0, vec![head, rating, area, foot]);
    over_page(arena, cx, 480.0, card)
}
