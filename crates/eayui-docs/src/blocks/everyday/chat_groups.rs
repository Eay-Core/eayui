//! Chat: a help bubble and a poll in a group.

use super::chat::{bubble, composer, round, said};
use super::*;
use eayui_components::{ChatBubble, ChatRole};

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
        let top = vec![
            tile(arena, t, IconKind::LifeBuoy, c.accent, 38.0),
            two_lines(arena, t, "Lantern help", "Answers now, people until 18:00"),
            round(
                arena,
                t,
                (IconKind::Close, "Close help"),
                (c.text_muted, c.elevated),
                toggle(cx.i, 0),
            ),
        ];
        let mut lines = vec![
            row(arena, 12.0, top),
            rule(arena, t),
            bubble(
                arena,
                ChatBubble::new("Hello! What can we do for you?", ChatRole::Assistant),
                t,
                false,
            ),
        ];
        if let Some((question, answer)) = asked.checked_sub(1).map(|k| HELP[k]) {
            let id = key(cx.i, 10 + asked as u64);
            lines.push(bubble(
                arena,
                ChatBubble::new(question, ChatRole::User).id(id),
                t,
                true,
            ));
            lines.push(bubble(
                arena,
                ChatBubble::new(answer, ChatRole::Assistant).id(id + 8),
                t,
                false,
            ));
        }
        if person {
            let who = vec![
                face(arena, t, "Pieter Vos", 32.0),
                two_lines(
                    arena,
                    t,
                    "Pieter is joining",
                    "He has read the messages above",
                ),
            ];
            lines.push(row(arena, 10.0, who));
        }
        let chips = HELP
            .iter()
            .enumerate()
            .filter(|(k, _)| k + 1 != asked)
            .map(|(k, (q, _))| chip(arena, t, q, false, set(cx.i, 1, k + 1)))
            .collect();
        lines.push(wrapped(arena, 6.0, chips));
        let talk = if person {
            "Leave the queue"
        } else {
            "Talk to a person"
        };
        lines.push(
            Button::new(talk)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .full_width(true)
                .on_click(toggle(cx.i, 2))
                .build(arena, t),
        );
        let card = panel(arena, t, 12.0, lines);
        kids.push(
            div()
                .w((cx.w - 34.0).min(350.0))
                .shrink_0()
                .child(card)
                .build(arena),
        );
    }
    let bubble = Button::new(if open { "Hide" } else { "Need help?" })
        .leading_icon(IconKind::MessageCircle)
        .on_click(toggle(cx.i, 0))
        .build(arena, t);
    kids.push(bubble);
    let corner = div()
        .col()
        .absolute()
        .inset(None, Some(16.0), Some(16.0), Some(16.0))
        .items_end()
        .gap(12.0)
        .children(kids)
        .build(arena);
    // A quiet shop page behind the bubble.
    let back = vec![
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
    ];
    let back = div()
        .col()
        .w_full()
        .h(560.0)
        .clip()
        .p(20.0)
        .gap(16.0)
        .children(back)
        .child(corner)
        .build(arena);
    stage(arena, t, vec![back])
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

    let mut kids = vec![heading(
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
    )];
    for (k, (place, _)) in PLACES.iter().enumerate() {
        let mine = vote == k + 1;
        let share = votes[k] as f32 / total as f32;
        let share = arena.animate_spring(key(cx.i, 8 + k as u64), share);
        let strong = mine || (closed && k == best);
        let part = |arena: &mut UiArena, grow: f32, alpha: f32| {
            div()
                .grow(grow)
                .basis_0()
                .bg(c.accent.with_alpha(alpha))
                .build(arena)
        };
        let parts = [
            part(arena, share, if strong { 0.28 } else { 0.12 }),
            part(arena, 1.0 - share, 0.0),
        ];
        let fill = div()
            .row()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .children(parts)
            .build(arena);
        let label = text_medium(arena, *place, c.text, 13.0);
        let mut left = Vec::new();
        if mine {
            left.push(
                Icon::new(IconKind::CircleCheck)
                    .size(15.0)
                    .color(c.accent)
                    .build(arena, t),
            );
        }
        left.push(label);
        let left = group(arena, 8.0, left);
        let count = mono(arena, t, votes[k].to_string());
        let line = spread(arena, vec![left, count]);
        let mut option = div()
            .w_full()
            .px(12.0)
            .py(11.0)
            .rounded(t.radius.md)
            .clip()
            .border(1.0, if strong { c.accent } else { c.border })
            .children([fill, line]);
        if !closed {
            option = option
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, if mine { 0 } else { k + 1 }))
                .accessible(Accessible::new(AccessRole::Button, *place).selected(mine));
        }
        kids.push(option.build(arena));
    }
    let faces = ["Hana Mori", "Luis Prado", "Amara Obi"]
        .iter()
        .map(|n| face(arena, t, n, 22.0))
        .collect();
    let faces = group(arena, 4.0, faces);
    let end = button(
        arena,
        t,
        if closed {
            "Open again"
        } else {
            "Close the poll"
        },
        ButtonVariant::Ghost,
        toggle(cx.i, 1),
    );
    kids.push(spread(arena, vec![faces, end]));
    let poll = panel(arena, t, 10.0, kids);

    let mut thread = vec![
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
    ];
    if closed {
        thread.push(said(
            arena,
            t,
            ("Hana Mori", "now"),
            &format!("That settles it: {}.", PLACES[best].0.to_lowercase()),
            None,
        ));
    }
    let (mine, input) = composer(arena, cx, 16, "Write to the group");
    for words in &mine {
        thread.push(said(arena, t, ("You", "now"), words, None));
    }
    thread.push(input);
    let card = panel(arena, t, 14.0, thread);
    over_page(arena, cx, 480.0, card)
}
