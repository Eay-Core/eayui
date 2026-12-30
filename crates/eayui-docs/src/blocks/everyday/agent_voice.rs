//! A voice agent that answers the phone of a bike workshop.

use super::super::navbar::{ask, put};
use super::agent_dots::{inside, since_last};
use super::*;
use eayui_components::DotMatrix;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            434,
            "ai-voice-desk",
            "Voice Desk",
            "Voice Agent That Answers Calls",
        ),
        (BlockCategory::Ai, "Voice"),
        "Ask something and see the voice while it answers.",
        "The wave is tall while the agent talks and low while it listens. The words appear as they are said, so a call can also be read.",
        &["dot-matrix", "button"],
    ),
    voice,
)];

/// What a caller asks, and what the agent says.
const TALK: [(&str, &str); 3] = [
    (
        "Is my bike ready?",
        "Yes, the blue one is ready. The new chain is on, and you can pick it up until six.",
    ),
    (
        "What does a service cost?",
        "A full service is 65 euros. If we find something else, we call you before we fix it.",
    ),
    (
        "Can I come on Saturday?",
        "Saturday is open from ten to two. There is a free place at half past eleven.",
    ),
];
/// Words the agent says in a second.
const WORDS: f32 = 3.2;

/// Half the height of the wave at `x` (`0..1`) and time `now`.
fn wave(x: f32, now: f32, talks: bool) -> f32 {
    let edge = (x * std::f32::consts::PI).sin();
    let (tall, pace) = if talks { (0.44, 5.0) } else { (0.09, 1.6) };
    let shape = (x * 31.0 + now * pace).sin() * 0.45
        + (x * 13.0 - now * pace * 0.7).sin() * 0.35
        + (x * 57.0 + now * pace * 1.3).sin() * 0.2;
    (tall * edge * shape.abs()).max(0.015)
}

fn voice(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0 the question (1..=3) or none, 1 how long it has talked, 2 the clock, 3 muted,
    // 4 ended, 5 how long the call is, 6 a new question, 7 call again.
    if asked(arena, cx.i, 7, 1).is_some() {
        arena.forget_auto_state(key(cx.i, 0)..key(cx.i, 5));
        arena.set_auto_f32(key(cx.i, 5), 0.0);
    }
    let dt = since_last(arena, cx, 2);
    let mut call = arena.auto_f32(key(cx.i, 5), 0.0);
    let clock = |secs: f32| format!("{}:{:02}", secs as u32 / 60, secs as u32 % 60);
    if flag(arena, cx.i, 4, false) {
        let done = finished(
            arena,
            cx,
            (IconKind::Phone, c.success),
            (
                &format!("The call took {}", clock(call)),
                "Vera put a note about it in the workshop book.",
            ),
            ("Call again", ask(cx.i, 7, 0)),
        );
        return page(arena, cx, vec![done]);
    }
    arena.wants_continuous_frame = true;
    call += dt;
    arena.set_auto_f32(key(cx.i, 5), call);

    if let Some(k) = asked(arena, cx.i, 6, TALK.len()) {
        put(arena, cx.i, 0, k + 1);
        arena.set_auto_f32(key(cx.i, 1), 0.0);
    }
    let muted = flag(arena, cx.i, 3, false);
    let about = pick(arena, cx.i, 0, TALK.len() + 1, 0);
    let said = arena.auto_f32(key(cx.i, 1), 0.0) + dt;
    arena.set_auto_f32(key(cx.i, 1), said);
    let words: Vec<&str> = match about {
        0 => Vec::new(),
        k => TALK[k - 1].1.split(' ').collect(),
    };
    let heard = ((said * WORDS) as usize + 1).min(words.len());
    let talks = said * WORDS < words.len() as f32;
    let (state, color) = if talks {
        ("Talking", c.accent)
    } else if muted {
        ("Muted", c.text_muted)
    } else {
        ("Listening", c.info)
    };
    let line = if about == 0 {
        "Hello, this is Vera at the bike workshop.".to_string()
    } else {
        words[..heard].join(" ")
    };

    let now = if arena.reduced_motion {
        0.0
    } else {
        arena.elapsed_secs
    };
    const COLUMNS: usize = 120;
    let half: [f32; COLUMNS] = std::array::from_fn(|x| {
        if muted && !talks {
            0.015
        } else {
            wave(x as f32 / COLUMNS as f32, now, talks)
        }
    });
    let floors = half.map(|h| 0.5 - h);
    let tops = half.map(|h| 0.5 + h);
    let wide = inside(cx, 480.0);
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 10.0,
            children: [
                tile(arena, t, IconKind::Phone, color, 34.0),
                two_lines(arena, t, state, &clock(call)),
                Button(
                    if muted { "Unmute" } else { "Mute" },
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    leading_icon: if muted { IconKind::MicOff } else { IconKind::Mic },
                    on_click: toggle(cx.i, 3),
                ),
                Button(
                    "End",
                    a11y_label: "End the call",
                    variant: ButtonVariant::Danger,
                    size: ButtonSize::Sm,
                    on_click: toggle(cx.i, 4),
                ),
            ],
        )
    );
    let picture = ui!(arena, t =>
        DotMatrix(&tops, floors: &floors, size: (wide, 118.0), color: color, label: state)
    );
    // Room for the longest answer, so the questions stay where they are.
    let caption = ui!(arena, t =>
        Column(
            w_full,
            min_h: if cx.narrow() { 72.0 } else { 48.0 },
            child: Text(line, color: c.text, size: 15.0),
        )
    );
    let hint = if muted {
        "Unmute to ask something."
    } else {
        "Say one of these:"
    };
    let questions = ui!(arena, t =>
        Column(
            w_full,
            gap: 8.0,
            children: [
                Text(hint, color: c.text_muted, size: 12.0),
                for (k, (question, _)) in TALK.iter().enumerate() {
                    Button(
                        *question,
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        full_width: true,
                        disabled: muted,
                        on_click: ask(cx.i, 6, k),
                    )
                }
            ],
        )
    );
    let body = card(arena, cx, vec![top, picture, caption, questions]);
    over_page(arena, cx, 480.0, body)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{begins, open, shows, tap};
    use super::*;

    #[test]
    fn an_answer_is_said_word_by_word_and_then_vera_listens() {
        let mut h = open(434);
        assert!(shows(&h, "Listening"));
        tap(&mut h, "Is my bike ready?");
        assert!(shows(&h, "Talking") && !begins(&h, "Yes, the blue one is ready."));
        for _ in 0..40 {
            h.advance(0.2);
        }
        assert!(shows(&h, TALK[0].1) && shows(&h, "Listening"));
        tap(&mut h, "End the call");
        assert!(begins(&h, "The call took 0:0"));
        tap(&mut h, "Call again");
        assert!(begins(&h, "Hello, this is Vera") && shows(&h, "0:00"));
    }

    #[test]
    fn nothing_is_asked_while_muted() {
        let mut h = open(434);
        tap(&mut h, "Mute");
        assert!(shows(&h, "Muted"));
        h.click("Is my bike ready?");
        h.advance(0.1);
        assert!(shows(&h, "Muted"));
    }
}
