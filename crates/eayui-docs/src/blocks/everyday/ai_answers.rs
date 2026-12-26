//! Answers from a model: two side by side to judge without knowing whose they are, and one
//! that shows where every sentence comes from.

use super::super::navbar::ask;
use super::*;
use eayui_components::ui;
use eayui_core::TextSpan;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                420,
                "ai-two-answers",
                "Two Answers",
                "Two Answers, One Choice",
            ),
            (BlockCategory::Ai, "Comparisons"),
            "One question, two models, and no names until you have chosen.",
            "Both answers are written at the same time. The choice opens once both are done, and only then it says who wrote what, how long it took and what it cost. After three questions there is a result.",
            &["button", "badge", "icon"],
        ),
        compare,
    ),
    (
        entry(
            (
                426,
                "ai-answer-sources",
                "Answer and Sources",
                "Answer That Shows Its Sources",
            ),
            (BlockCategory::Ai, "Answers"),
            "Tap a sentence to see the words it was taken from.",
            "Leave out a source you do not trust, and every sentence that has nothing else to stand on is crossed out. A sentence with a second source stays.",
            &["button", "badge", "icon"],
        ),
        sources,
    ),
];

const MODELS: [&str; 2] = ["Harbour 2", "Lantern mini"];
/// Letters written in a second.
const SPEED: [f32; 2] = [70.0, 120.0];
/// Votes: for the left answer, the right one, or neither.
const VOTES: [&str; 3] = ["A is better", "B is better", "Just as good"];

struct Round {
    ask: &'static str,
    /// What each model answered, in the order of [`MODELS`].
    answers: [&'static str; 2],
    /// Which model is answer A.
    first: usize,
    /// Seconds and thousandths of a cent for each model.
    cost: [(&'static str, &'static str); 2],
}

const ROUNDS: [Round; 3] = [
    Round {
        ask: "Why does my bread not rise?",
        answers: [
            "Most often the dough is too cold. Yeast works best between 24 and 28 degrees, so give it a warm place and twice the time. If nothing moves after two hours, the yeast is too old: stir a spoon of it into warm water with sugar, and it should foam within ten minutes.",
            "There are many reasons. The yeast can be old, the water too hot or the room too cold. Check the date on the packet, use lukewarm water and wait longer.",
        ],
        first: 0,
        cost: [("3.8 s", "0.4 cents"), ("1.3 s", "0.05 cents")],
    },
    Round {
        ask: "Write a short note: the shop is closed on Friday.",
        answers: [
            "Dear customers, please be advised that our premises will remain closed this coming Friday. We apologise for any inconvenience this may cause and look forward to welcoming you again on Saturday during our regular opening hours.",
            "Closed this Friday. We are back on Saturday at nine. See you then!",
        ],
        first: 1,
        cost: [("3.2 s", "0.3 cents"), ("0.6 s", "0.02 cents")],
    },
    Round {
        ask: "Is 91 a prime number?",
        answers: [
            "No. 91 is 7 times 13. It looks like a prime because it cannot be divided by 2, 3 or 5, which are the ones we usually try first.",
            "Yes, 91 is a prime number, because it can only be divided by 1 and by itself.",
        ],
        first: 1,
        cost: [("1.9 s", "0.2 cents"), ("0.7 s", "0.02 cents")],
    },
];

/// The model a vote is for, if it is for one.
fn winner(round: &Round, vote: usize) -> Option<usize> {
    (vote < 2).then_some(round.first ^ vote)
}

fn compare(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0 the question, 1..=3 the votes plus one, 4..=6 when each question was asked,
    // 7 start again.
    if asked(arena, cx.i, 7, 1).is_some() {
        arena.forget_auto_state(key(cx.i, 0)..key(cx.i, 7));
        for slot in 4..7 {
            arena.take_auto_f32(key(cx.i, slot));
        }
    }
    let at = pick(arena, cx.i, 0, ROUNDS.len() + 1, 0);
    let votes: [Option<usize>; 3] =
        std::array::from_fn(|k| pick(arena, cx.i, 1 + k as u64, VOTES.len() + 1, 0).checked_sub(1));
    if at == ROUNDS.len() {
        return verdict(arena, cx, &votes);
    }
    let round = &ROUNDS[at];
    let vote = votes[at];
    let now = arena.elapsed_secs;
    let since = now - arena.auto_f32(key(cx.i, 4 + at as u64), now);
    let still = arena.reduced_motion || vote.is_some();
    let mut writing = false;
    let mut cards = Vec::new();
    for side in 0..2 {
        let model = round.first ^ side;
        let text = round.answers[model];
        let len = text.chars().count();
        let count = if still {
            len
        } else {
            ((since * SPEED[model]) as usize).min(len)
        };
        writing |= count < len;
        // What is not written yet already takes its room, so nothing jumps.
        let cut = text.char_indices().nth(count).map_or(text.len(), |p| p.0);
        let spans = [
            TextSpan::new(&text[..cut]).color(c.text),
            TextSpan::new(&text[cut..]).color(c.text.with_alpha(0.0)),
        ];
        let best = vote.is_some_and(|v| v == side || v == 2);
        let (time, price) = round.cost[model];
        let letter = ["A", "B"][side];
        cards.push(ui!(arena, t =>
            Column(
                w_full,
                shrink: 1.0,
                min_w: 0.0,
                p: 16.0,
                gap: 12.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, if best { c.accent } else { c.border }),
                children: [
                    Row(
                        w_full,
                        h: 26.0,
                        items_center,
                        justify_between,
                        gap: 10.0,
                        children: [
                            Text(
                                if vote.is_some() {
                                    MODELS[model].to_string()
                                } else {
                                    format!("Answer {letter}")
                                },
                                color: c.text,
                                size: 13.0,
                                weight: SemiBold,
                            ),
                            if best {
                                Badge("Your choice", tone: BadgeTone::Accent)
                            }
                            if vote.is_none() && count < len {
                                Text("writing", color: c.text_muted, size: 11.5)
                            }
                        ],
                    ),
                    Rich(spans, size: 14.0),
                    if vote.is_some() {
                        Text(
                            format!("{time}, {price}"),
                            color: c.text_muted,
                            size: 11.5,
                            family: Mono,
                        )
                    }
                ],
            )
        ));
    }
    if writing {
        arena.wants_continuous_frame = true;
    }
    let count = format!("Question {} of {}", at + 1, ROUNDS.len());
    let title = heading(arena, t, round.ask, &count, 20.0);
    let pair = if cx.narrow() {
        ui!(arena, t => Column(w_full, gap: 12.0, children: [..cards]))
    } else {
        ui!(arena, t => Row(w_full, gap: 14.0, children: [..cards]))
    };
    let last = at + 1 == ROUNDS.len();
    let under = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 8.0,
            children: [
                if vote.is_none() {
                    for (k, label) in VOTES.into_iter().enumerate() {
                        Button(
                            label,
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            disabled: writing,
                            on_click: set(cx.i, 1 + at as u64, k + 1),
                        )
                    }
                }
                if vote.is_some() {
                    Button(
                        if last { "See the result" } else { "Next question" },
                        size: ButtonSize::Sm,
                        trailing_icon: IconKind::ArrowRight,
                        on_click: set(cx.i, 0, at + 1),
                    )
                }
                if vote.is_some() {
                    Button(
                        "Choose again",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: set(cx.i, 1 + at as u64, 0),
                    )
                }
            ],
        )
    );
    page(arena, cx, vec![title, pair, under])
}

fn verdict(arena: &mut UiArena, cx: &Cx, votes: &[Option<usize>; 3]) -> NodeId {
    let c = &cx.t.colors;
    let won = |model: usize| {
        let each = ROUNDS.iter().zip(votes);
        each.filter(|(r, v)| v.and_then(|v| winner(r, v)) == Some(model))
            .count()
    };
    let (one, two) = (won(0), won(1));
    let title = match one.cmp(&two) {
        std::cmp::Ordering::Greater => format!("You prefer {}", MODELS[0]),
        std::cmp::Ordering::Less => format!("You prefer {}", MODELS[1]),
        std::cmp::Ordering::Equal => "It is a draw".to_string(),
    };
    let same = 3 - one - two;
    let sub = format!(
        "{} was better {one} times, {} {two} times, and {same} times they were just as good.",
        MODELS[0], MODELS[1]
    );
    finished(
        arena,
        cx,
        (IconKind::Scale, c.accent),
        (&title, &sub),
        ("Ask again", ask(cx.i, 7, 0)),
    )
}

/// Who wrote it, where it stands, and the words that count.
const SOURCES: [(&str, &str, &str); 4] = [
    (
        "City of Lindholm, harbour office",
        "Opening hours, 2026 season",
        "The swimming area is open daily from 1 May to 30 September, 7 am to 8 pm.",
    ),
    (
        "Water quality report",
        "Regional health board, June 2026",
        "All four samples were rated excellent. The mean water temperature was 17.4 degrees.",
    ),
    (
        "Lindholm for families",
        "A private travel blog",
        "We loved it! There is a kiosk with waffles, and the lifeguard is there all day.",
    ),
    (
        "Harbour rules",
        "Notice at the pier, 2026",
        "Lifeguards are on duty from 10 am to 6 pm. Dogs are not allowed on the jetty.",
    ),
];
/// A sentence, and the sources that say so.
const CLAIMS: [(&str, &[usize]); 5] = [
    (
        "You can swim in the harbour from May to September, between seven and eight.",
        &[0],
    ),
    (
        "The water is clean: all samples this June were excellent.",
        &[1],
    ),
    ("There is a kiosk that sells waffles.", &[2]),
    ("A lifeguard is there during the day.", &[2, 3]),
    ("Dogs have to stay off the jetty.", &[3]),
];

fn sources(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, CLAIMS.len(), 0);
    let used: [bool; 4] = std::array::from_fn(|k| flag(arena, cx.i, 1 + k as u64, true));
    let holds = |claim: usize| CLAIMS[claim].1.iter().any(|s| used[*s]);
    let lost = (0..CLAIMS.len()).filter(|k| !holds(*k)).count();

    let mut lines = Vec::new();
    for (k, (text, from)) in CLAIMS.iter().enumerate() {
        let (on, good) = (k == now, holds(k));
        lines.push(ui!(arena, t =>
            Row(
                w_full,
                items_start,
                gap: 10.0,
                px: 12.0,
                py: 9.0,
                rounded: t.radius.md,
                bg: if on { c.accent_subtle } else { c.surface },
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 0, k),
                accessible: Accessible::new(
                    AccessRole::Button,
                    if good { text.to_string() } else { format!("{text} No source left.") },
                )
                .selected(on),
                children: [
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        child: Text(
                            *text,
                            color: if good { c.text } else { c.text_muted },
                            size: 15.0,
                            strikethrough: !good,
                        ),
                    ),
                    Row(
                        gap: 4.0,
                        shrink_0,
                        pt: 2.0,
                        children: [
                            for s in from.iter().filter(|s| used[**s]) {
                                number(arena, t, *s, on)
                            }
                        ],
                    ),
                ],
            )
        ));
    }
    let note = match lost {
        0 => "Every sentence has a source.".to_string(),
        1 => "1 sentence has no source left.".to_string(),
        n => format!("{n} sentences have no source left."),
    };
    let left = vec![
        heading(
            arena,
            t,
            "Can we swim in the harbour?",
            "Tap a sentence to see where it comes from.",
            20.0,
        ),
        ui!(arena, t => Column(w_full, gap: 2.0, children: [..lines])),
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                children: [
                    Icon(
                        if lost == 0 { IconKind::CircleCheck } else { IconKind::AlertTriangle },
                        size: 16.0,
                        color: if lost == 0 { c.success } else { c.warning },
                    ),
                    Text(note, color: c.text_secondary, size: 12.5),
                ],
            )
        ),
    ];

    let mut right = Vec::new();
    for (k, (name, place, words)) in SOURCES.iter().enumerate() {
        let on = used[k];
        let lit = on && CLAIMS[now].1.contains(&k);
        let what = if on { "Leave out" } else { "Use again" };
        right.push(ui!(arena, t =>
            Column(
                w_full,
                p: 12.0,
                gap: 10.0,
                rounded: t.radius.md,
                bg: c.surface,
                border: (1.0, if lit { c.accent } else { c.border }),
                opacity: if on { 1.0 } else { 0.55 },
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            number(arena, t, k, lit),
                            two_lines(arena, t, name, place),
                            Button(
                                what,
                                a11y_label: format!("{what}: {name}"),
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: toggle(cx.i, 1 + k as u64),
                            ),
                        ],
                    ),
                    if lit {
                        Text(format!("“{words}”"), color: c.text_secondary, size: 13.0, italic)
                    }
                ],
            )
        ));
    }
    let both = split(arena, cx, (left, 1.25), (right, 1.0));
    page(arena, cx, vec![both])
}

/// The number of source `k` in a small square.
fn number(arena: &mut UiArena, t: &EayTheme, k: usize, on: bool) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            w: 20.0,
            h: 20.0,
            shrink_0,
            items_center,
            justify_center,
            rounded: 6.0,
            bg: if on { c.accent } else { c.elevated },
            child: Text(
                (k + 1).to_string(),
                color: if on { c.on_accent } else { c.text_secondary },
                size: 11.0,
                weight: SemiBold,
            ),
        )
    )
}
