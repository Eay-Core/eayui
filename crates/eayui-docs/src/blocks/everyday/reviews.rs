//! Reviews: the stars taken apart, and a place to write one.

use super::*;
use eayui_components::{ControlSize, Rating, TextArea, ui};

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

/// One review: who, how many stars, and the words.
fn review(
    arena: &mut UiArena,
    cx: &Cx,
    (name, n, title, words): (&str, usize, &str, &str),
    foot: Option<NodeId>,
) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let given = ui!(arena, t =>
        Rating(n, 5, size: ControlSize::Sm, show_value: false, read_only: true)
    );
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 9.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    children: [
                        Avatar(name, custom_size: 32.0),
                        two_lines(arena, t, name, "Bought this lamp"),
                        if !cx.narrow() {
                            given
                        }
                    ],
                ),
                if cx.narrow() {
                    given
                }
                Text(title, color: c.text, size: 14.0, weight: SemiBold),
                Text(words, color: c.text_secondary, size: 13.0),
                ..foot,
            ],
        )
    )
}

fn breakdown(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Zero shows every review.
    let only = pick(arena, cx.i, 0, 6, 0);
    let all: u32 = SPREAD.iter().sum();
    let sum: u32 = SPREAD.iter().zip(1..).map(|(n, s)| n * s).sum();
    let average = sum as f32 / all as f32;
    let mut left = vec![ui!(arena, t =>
        Row(
            items_center,
            gap: 14.0,
            children: [
                Text(format!("{average:.1}"), color: c.text, size: 46.0, weight: SemiBold),
                Column(
                    gap: 4.0,
                    children: [
                        Rating(5, 5, value_f32: average, show_value: false, read_only: true),
                        Text(&format!("{all} reviews"), color: c.text_muted, size: 12.0),
                    ],
                ),
            ],
        )
    )];
    left.push(ui!(arena, t =>
        Column(
            w_full,
            gap: 2.0,
            children: [
                for n in (1..=5).rev() {
                    let share = SPREAD[n - 1] as f32 / all as f32;
                    let on = only == n;
                    let part = |arena: &mut UiArena, grow: f32, color: Rgba| { ui!(arena, t =>
                        Container(grow: grow, basis_0, h_full, bg: color)
                    ) };
                    let strong = only == 0 || on;
                    let gold = Rgba::hex(0xE9A23B).with_alpha(if strong { 1.0 } else { 0.35 });
                    let act = set(cx.i, 0, if on { 0 } else { n });
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        px: 8.0,
                        py: 6.0,
                        rounded: t.radius.md,
                        bg: if on { c.accent_subtle } else { c.surface.with_alpha(0.0) },
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: act,
                        accessible: Accessible::new(AccessRole::Button, format!("Only {n} stars"))
                            .selected(on),
                        children: [
                            Container(
                                w: 30.0,
                                shrink_0,
                                child: Text(
                                    format!("{n} ★"),
                                    color: c.text,
                                    size: 12.5,
                                    weight: Medium,
                                ),
                            ),
                            Row(
                                grow: 1.0,
                                basis_0,
                                h: 8.0,
                                rounded: 4.0,
                                clip,
                                children: [
                                    part(arena, share, gold),
                                    part(arena, 1.0 - share, c.elevated),
                                ],
                            ),
                            Row(
                                w: 28.0,
                                shrink_0,
                                justify_end,
                                child: Text(
                                    SPREAD[n - 1].to_string(),
                                    color: c.text_muted,
                                    size: 11.0,
                                    family: Mono,
                                    no_wrap,
                                ),
                            ),
                        ],
                    )
                }
            ],
        )
    ));
    if only > 0 {
        let every = set(cx.i, 0, 0);
        left.push(ui!(arena, t =>
            Button(
                "Show all reviews",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                on_click: every,
            )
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
        let help = ui!(arena, t => Row(child: chip(arena, t, &label, mine, act)));
        right.push(review(arena, cx, (name, *n, title, words), Some(help)));
    }
    if right.is_empty() {
        right.push(ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 0.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    heading(
                        arena,
                        t,
                        "Only stars here",
                        "Nobody who gave this many wrote a word.",
                        15.0,
                    ),
                ],
            )
        ));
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
        let (name, stars, head, text, _) = REVIEWS[0];
        let list = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            tile(arena, t, IconKind::CircleCheck, c.success, 38.0),
                            two_lines(
                                arena,
                                t,
                                "Thank you",
                                "Your review is the first one on the page now",
                            ),
                            Button(
                                "Change it",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                on_click: toggle(cx.i, 2),
                            ),
                        ],
                    ),
                    review(arena, cx, ("You", n, title, words.trim()), None),
                    review(arena, cx, (name, stars, head, text), None),
                ],
            )
        );
        return over_page(arena, cx, 520.0, list);
    }
    let ask = match n {
        0 => "How is the lamp?",
        1 | 2 => "What went wrong? We read every one of these.",
        3 => "What would make it better?",
        _ => "What do you like about it?",
    };
    let ready = n > 0 && words.trim().chars().count() >= 10;
    let missing = match (n, ready) {
        (0, _) => "Stars first",
        (_, false) => "A few more words",
        _ => "Shown with your first name",
    };
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 16.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(arena, t, title, "The Bell Lamp, bought in October", 20.0),
                Row(
                    items_center,
                    gap: 2.0,
                    children: [
                        for k in 1..=5 {
                            let star = if k <= n {
                                Icon::filled(IconKind::Star).color(Rgba::hex(0xE9A23B))
                            } else {
                                Icon::new(IconKind::Star).color(c.border_strong)
                            };
                            Container(
                                p: 4.0,
                                cursor: CursorStyle::Pointer,
                                on_click: set(cx.i, 0, k),
                                accessible: Accessible::new(AccessRole::Button, format!("{k} stars"))
                                    .selected(k == n),
                                child: star.size(30.0),
                            )
                        }
                    ],
                ),
                TextArea(
                    &words,
                    label: ask,
                    placeholder: "A sentence is enough",
                    field_id: key(cx.i, 1),
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text(missing, color: c.text_muted, size: 12.0),
                        Button(
                            "Post review",
                            size: ButtonSize::Sm,
                            disabled: !ready,
                            on_click: toggle(cx.i, 2),
                        ),
                    ],
                ),
            ],
        )
    );
    over_page(arena, cx, 480.0, card)
}
