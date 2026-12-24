//! Chat: a help bubble and a poll in a group.

use super::chat::{bubble, composer, round, said};
use super::*;
use eayui_components::{ChatBubble, ChatRole, ui};

const HELP: [(&str, &str); 4] = [
    (
        "Where is my parcel?",
        "It left our shop this morning. The link in your email shows where it is.",
    ),
    (
        "Can I return a lamp?",
        "Yes, within 60 days, even if you have used it. We send you a label.",
    ),
    (
        "Do you repair?",
        "Everything we ever sold. Most repairs take a week.",
    ),
    (
        "Which bulb fits?",
        "All our lamps take a normal E27 bulb, 8 watts or less.",
    ),
];

pub(super) fn help(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let open = flag(arena, cx.i, 0, true);
    let asked = pick(arena, cx.i, 1, HELP.len() + 1, 0);
    let person = flag(arena, cx.i, 2, false);
    let mut kids = Vec::new();
    if open {
        let talk = if person {
            "Leave the queue"
        } else {
            "Talk to a person"
        };
        kids.push(ui!(arena, t =>
            Container(
                w: (cx.w - 34.0).min(350.0),
                shrink_0,
                child: Column(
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
                            gap: 12.0,
                            children: [
                                tile(arena, t, IconKind::LifeBuoy, c.accent, 38.0),
                                two_lines(
                                    arena,
                                    t,
                                    "Lantern help",
                                    "Answers now, people until 18:00",
                                ),
                                round(
                                    arena,
                                    t,
                                    (IconKind::Close, "Close help"),
                                    (c.text_muted, c.elevated),
                                    toggle(cx.i, 0),
                                ),
                            ],
                        ),
                        rule(arena, t),
                        bubble(
                            arena,
                            ChatBubble::new("Hello! What can we do for you?", ChatRole::Assistant),
                            t,
                            false,
                        ),
                        if let Some((question, answer)) = asked.checked_sub(1).map(|k| HELP[k]) {
                            let id = key(cx.i, 10 + asked as u64);
                            bubble(
                                arena,
                                ChatBubble::new(question, ChatRole::User).id(id),
                                t,
                                true,
                            ),
                            bubble(
                                arena,
                                ChatBubble::new(answer, ChatRole::Assistant).id(id + 8),
                                t,
                                false,
                            ),
                        }
                        if person {
                            Row(
                                w_full,
                                items_center,
                                gap: 10.0,
                                children: [
                                    Avatar("Pieter Vos", custom_size: 32.0),
                                    two_lines(
                                        arena,
                                        t,
                                        "Pieter is joining",
                                        "He has read the messages above",
                                    ),
                                ],
                            )
                        }
                        Row(
                            wrap,
                            w_full,
                            items_center,
                            gap: 6.0,
                            children: [
                                for (k, (q, _)) in HELP.iter().enumerate().filter(|(k, _)| k + 1 != asked) {
                                    chip(arena, t, q, false, set(cx.i, 1, k + 1))
                                }
                            ],
                        ),
                        Button(
                            talk,
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            full_width: true,
                            on_click: toggle(cx.i, 2),
                        ),
                    ],
                ),
            )
        ));
    }
    let bubble = ui!(arena, t =>
        Button(
            if open { "Hide" } else { "Need help?" },
            leading_icon: IconKind::MessageCircle,
            on_click: toggle(cx.i, 0),
        )
    );
    kids.push(bubble);
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.canvas,
            clip,
            children: [
                Column(
                    w_full,
                    h: 560.0,
                    clip,
                    p: 20.0,
                    gap: 16.0,
                    children: [
                        // A quiet shop page behind the bubble.
                        heading(
                            arena,
                            t,
                            "Lamps for long evenings",
                            "Made by hand, repaired for life.",
                            24.0,
                        ),
                        scenery(arena, 4, 150.0, t.radius.lg),
                        scenery(arena, 1, 150.0, t.radius.lg),
                        scenery(arena, 6, 110.0, t.radius.lg),
                        Column(
                            absolute,
                            inset: (None, Some(16.0), Some(16.0), Some(16.0)),
                            items_end,
                            gap: 12.0,
                            children: [..kids],
                        ),
                    ],
                ),
            ],
        )
    )
}

const PLACES: [(&str, usize); 3] = [
    ("Lake, with a fire", 4),
    ("Old town and museums", 2),
    ("Stay home, cook together", 3),
];

pub(super) fn poll(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let vote = pick(arena, cx.i, 0, PLACES.len() + 1, 0);
    let closed = flag(arena, cx.i, 1, false);
    let votes: Vec<usize> = PLACES
        .iter()
        .enumerate()
        .map(|(k, p)| p.1 + usize::from(vote == k + 1))
        .collect();
    let total: usize = votes.iter().sum();
    let best = (0..votes.len()).max_by_key(|k| votes[*k]).unwrap_or(0);
    let poll = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 10.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(
                    arena,
                    t,
                    "Where do we go on Saturday?",
                    &format!(
                        "{total} votes, {}",
                        if closed {
                            "closed"
                        } else {
                            "open until Friday"
                        }
                    ),
                    15.0,
                ),
                for (k, (place, _)) in PLACES.iter().enumerate() {
                    let mine = vote == k + 1;
                    let share = votes[k] as f32 / total as f32;
                    let share = arena.animate_spring(key(cx.i, 8 + k as u64), share);
                    let strong = mine || (closed && k == best);
                    let part = |arena: &mut UiArena, grow: f32, alpha: f32| {
                        ui!(arena, t =>
                            Container(grow: grow, basis_0, bg: c.accent.with_alpha(alpha))
                        )
                    };
                    Container(
                        w_full,
                        px: 12.0,
                        py: 11.0,
                        rounded: t.radius.md,
                        clip,
                        border: (1.0, if strong { c.accent } else { c.border }),
                        if !closed {
                            cursor: CursorStyle::Pointer,
                            on_click: set(cx.i, 0, if mine { 0 } else { k + 1 }),
                            accessible: Accessible::new(AccessRole::Button, *place).selected(mine),
                        },
                        children: [
                            Row(
                                absolute,
                                inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0)),
                                children: [
                                    part(arena, share, if strong { 0.28 } else { 0.12 }),
                                    part(arena, 1.0 - share, 0.0),
                                ],
                            ),
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                gap: 12.0,
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            if mine {
                                                Icon(
                                                    IconKind::CircleCheck,
                                                    size: 15.0,
                                                    color: c.accent,
                                                )
                                            }
                                            Text(*place, color: c.text, size: 13.0, weight: Medium),
                                        ],
                                    ),
                                    Text(
                                        votes[k].to_string(),
                                        color: c.text_muted,
                                        size: 11.0,
                                        family: Mono,
                                        no_wrap,
                                    ),
                                ],
                            ),
                        ],
                    )
                }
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
                                for n in ["Hana Mori", "Luis Prado", "Amara Obi"].iter() {
                                    Avatar(*n, custom_size: 22.0)
                                }
                            ],
                        ),
                        Button(
                            if closed { "Open again" } else { "Close the poll" },
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            on_click: toggle(cx.i, 1),
                        ),
                    ],
                ),
            ],
        )
    );
    let (mine, input) = composer(arena, cx, 16, "Write to the group");
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(arena, t, "Saturday people", "9 members", 17.0),
                rule(arena, t),
                said(
                    arena,
                    t,
                    ("Hana Mori", "18:04"),
                    "The weather looks good. Let us decide before Friday.",
                    Some(poll),
                ),
                said(
                    arena,
                    t,
                    ("Luis Prado", "18:09"),
                    "I can bring the big pot, whatever wins.",
                    None,
                ),
                if closed {
                    said(
                        arena,
                        t,
                        ("Hana Mori", "now"),
                        &format!("That settles it: {}.", PLACES[best].0.to_lowercase()),
                        None,
                    )
                }
                for words in &mine {
                    said(arena, t, ("You", "now"), words, None)
                }
                input,
            ],
        )
    );
    over_page(arena, cx, 480.0, card)
}
