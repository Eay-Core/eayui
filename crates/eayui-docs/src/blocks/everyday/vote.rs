//! A question for everybody who holds tokens, with the count as it stands.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (418, "web3-vote", "Vote", "Vote on a Proposal"),
        (BlockCategory::Web3, "Voting"),
        "What is asked, how it stands, and what your votes change.",
        "Pick an answer and the bars move at once. The vote only counts when enough people take part, and yours are what is missing. You can change your mind until it closes.",
        &["badge", "button"],
    ),
    vote,
)];

const YOURS: u32 = 1_250;
/// Votes it takes to count at all.
const ENOUGH: u32 = 100_000;
/// The answers and the votes they have without yours.
const ANSWERS: [(&str, IconKind, u32); 3] = [
    ("For", IconKind::ThumbsUp, 61_400),
    ("Against", IconKind::ThumbsDown, 36_200),
    ("No opinion", IconKind::Minus, 1_900),
];

fn grouped(n: u32) -> String {
    if n < 1_000 {
        n.to_string()
    } else {
        format!("{},{:03}", n / 1_000, n % 1_000)
    }
}

fn vote(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let chosen = pick(arena, cx.i, 0, 3, 0);
    // 0 is not voted, then the answer that was sent.
    let sent = pick(arena, cx.i, 1, 4, 0);
    let mut votes = ANSWERS.map(|a| a.2);
    if sent > 0 {
        votes[sent - 1] += YOURS;
    }
    let sum: u32 = votes.iter().sum();
    let missing = ENOUGH.saturating_sub(sum);
    let colors = [c.success, c.danger, c.text_muted];

    let mut left = vec![
        ui!(arena, t =>
            Row(
                wrap,
                gap: 8.0,
                children: [
                    Badge("Proposal 27", tone: BadgeTone::Neutral),
                    Badge("Closes in 2 days", tone: BadgeTone::Warning),
                ],
            )
        ),
        heading(
            arena,
            t,
            "Buy a second kiln for the workshop",
            "40,000 from the shared purse. The first one is booked until April, and eleven people are waiting for it.",
            22.0,
        ),
    ];
    for (k, (name, _, _)) in ANSWERS.iter().enumerate() {
        let share = votes[k] as f32 / sum as f32;
        let shown = arena.animate_spring(key(cx.i, 4 + k as u64), share);
        let label = format!("{:.1} %", share * 100.0);
        left.push(ui!(arena, t =>
            Column(
                w_full,
                gap: 7.0,
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            Row(
                                grow: 1.0,
                                child: Text(*name, color: c.text, size: 13.5, weight: Medium),
                            ),
                            Text(grouped(votes[k]), color: c.text_muted, size: 12.0, family: Mono),
                            Text(label, color: c.text, size: 13.0, weight: Medium, no_wrap),
                        ],
                    ),
                    Row(
                        w_full,
                        h: 8.0,
                        rounded: 4.0,
                        clip,
                        bg: c.elevated,
                        children: [
                            Container(grow: shown.max(0.0), basis_0, h_full, rounded: 4.0, bg: colors[k]),
                            Container(grow: (1.0 - shown).max(0.0), basis_0),
                        ],
                    ),
                ],
            )
        ));
    }
    let (icon, color, words) = if missing > 0 {
        let words = format!("{} more votes until it counts", grouped(missing));
        (IconKind::Clock, c.warning, words)
    } else {
        let words = "Enough people have voted. It counts.".to_string();
        (IconKind::CircleCheck, c.success, words)
    };
    left.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 9.0,
            children: [
                Icon(icon, size: 16.0, color: color),
                Text(words, color: c.text_secondary, size: 13.0),
            ],
        )
    ));

    let sub = match sent {
        0 => format!("You have {} votes.", grouped(YOURS)),
        n => format!("You voted: {}.", ANSWERS[n - 1].0.to_lowercase()),
    };
    let mut right = vec![heading(arena, t, "Your answer", &sub, 17.0)];
    for (k, (name, icon, _)) in ANSWERS.iter().enumerate() {
        let on = k == chosen;
        let kids = vec![
            ui!(arena, t => Icon(*icon, size: 17.0, color: colors[k])),
            ui!(arena, t =>
                Row(
                    grow: 1.0,
                    child: Text(*name, color: c.text, size: 13.5, weight: Medium),
                )
            ),
            mark(arena, t, on),
        ];
        let label = format!("My answer: {name}");
        right.push(choice(arena, t, (&label, on), kids, set(cx.i, 0, k)));
    }
    let label = match sent {
        0 => "Vote",
        n if n == chosen + 1 => "This is your vote",
        _ => "Change my vote",
    };
    right.push(ui!(arena, t =>
        Button(
            label,
            full_width: true,
            disabled: sent == chosen + 1,
            on_click: set(cx.i, 1, chosen + 1),
        )
    ));
    if sent > 0 {
        right.push(ui!(arena, t =>
            Button(
                "Take it back",
                full_width: true,
                variant: ButtonVariant::Ghost,
                on_click: set(cx.i, 1, 0),
            )
        ));
    }
    let left = card(arena, cx, left);
    let right = card(arena, cx, right);
    let body = split(arena, cx, (vec![left], 1.6), (vec![right], 1.0));
    page(arena, cx, vec![body])
}
