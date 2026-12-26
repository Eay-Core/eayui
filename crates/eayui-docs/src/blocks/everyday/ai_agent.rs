//! An agent that asks before it does anything that cannot be taken back.

use super::super::navbar::{ask, put};
use super::*;
use eayui_components::{Spinner, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            421,
            "ai-step-approval",
            "Step Approval",
            "Agent That Asks First",
        ),
        (BlockCategory::Ai, "Agents and pipelines"),
        "It reads by itself, and asks before it pays or writes.",
        "Allow a step, change it first, or say no. The steps after it know what you decided: without a refund, the letter does not promise one. The list at the end says what was really done.",
        &["button", "text-input", "spinner"],
    ),
    agent,
)];

/// What a step looks like before it ran, its icon, and whether it needs a yes.
const STEPS: [(&str, IconKind, bool); 5] = [
    ("Read what Nora wrote", IconKind::Mail, false),
    ("Look up order 2047", IconKind::Search, false),
    ("Give money back", IconKind::Banknote, true),
    ("Write to Nora", IconKind::Send, true),
    ("Close the request", IconKind::CircleCheck, true),
];
/// Seconds a step takes.
const TAKES: f32 = 1.1;
/// What the lamp cost: more than this is never paid back.
const PAID: f64 = 122.0;

const WAITS: usize = 0;
const RUNS: usize = 1;
const DONE: usize = 2;
const REFUSED: usize = 3;

/// The amount in `text`, if it is one that can be paid back.
fn amount(text: &str) -> Option<f64> {
    let sum: f64 = text.trim().replace(',', ".").parse().ok()?;
    (sum > 0.0 && sum <= PAID).then_some(sum)
}

fn agent(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0..=4 the steps, 5 when the running one began, 6 the amount, 7 the letter,
    // 8 whether it is being changed, 9 an answer, 10 start again.
    if asked(arena, cx.i, 10, 1).is_some() {
        arena.forget_auto_state(key(cx.i, 0)..key(cx.i, 10));
    }
    let now = arena.elapsed_secs;
    let mut states: [usize; 5] = std::array::from_fn(|k| pick(arena, cx.i, k as u64, 4, WAITS));
    let mut at = states.iter().position(|s| *s < DONE);
    if let (Some(k), Some(yes)) = (at, asked(arena, cx.i, 9, 2)) {
        states[k] = if yes == 1 { RUNS } else { REFUSED };
        put(arena, cx.i, k as u64, states[k]);
        put(arena, cx.i, 8, 0);
        arena.set_auto_f32(key(cx.i, 5), now);
        at = states.iter().position(|s| *s < DONE);
    }
    // A step that needs no yes starts by itself.
    if let Some(k) = at.filter(|k| states[*k] == WAITS && !STEPS[*k].2) {
        states[k] = RUNS;
        put(arena, cx.i, k as u64, RUNS);
        arena.set_auto_f32(key(cx.i, 5), now);
    }
    if let Some(k) = at.filter(|k| states[*k] == RUNS) {
        arena.wants_continuous_frame = true;
        if now - arena.auto_f32(key(cx.i, 5), now) >= TAKES {
            states[k] = DONE;
            put(arena, cx.i, k as u64, DONE);
        }
    }
    let at = states.iter().position(|s| *s < DONE);

    let sum = if states[1] == DONE {
        typed(arena, cx, 6, "48.00")
    } else {
        String::new()
    };
    let pays = amount(&sum);
    // The letter is first written once it is known whether money goes back.
    let letter = if states[2] >= DONE {
        let start = match pays.filter(|_| states[2] == DONE) {
            Some(sum) => format!("Sorry about the scratch! €{sum:.2} is on its way back to you."),
            None => "Sorry about the scratch! We will send you a new shade.".to_string(),
        };
        typed(arena, cx, 7, &start)
    } else {
        String::new()
    };

    let mut rows = Vec::new();
    for (k, (name, icon, _)) in STEPS.iter().enumerate() {
        let state = states[k];
        let result = match (k, state) {
            (0, DONE) => "The shade of her lamp came with a scratch.".to_string(),
            (1, DONE) => "Bell Lamp, clay. Paid €122.00, came on Tuesday.".to_string(),
            (2, DONE) => format!("€{:.2} went back to her card.", pays.unwrap_or_default()),
            (3, DONE) => letter.clone(),
            (4, DONE) => "Request 318 is closed.".to_string(),
            (_, REFUSED) => "You said no.".to_string(),
            (_, RUNS) => "Working on it".to_string(),
            _ if Some(k) == at => "Waits for you".to_string(),
            _ => "Later".to_string(),
        };
        let dim = state == WAITS && Some(k) != at;
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                opacity: if dim { 0.5 } else { 1.0 },
                children: [
                    match state {
                        RUNS => ui!(arena, t =>
                            Row(
                                w: 34.0,
                                h: 34.0,
                                shrink_0,
                                items_center,
                                justify_center,
                                child: Spinner(size: 18.0),
                            )
                        ),
                        DONE => tile(arena, t, IconKind::Check, c.success, 34.0),
                        REFUSED => tile(arena, t, IconKind::Close, c.text_muted, 34.0),
                        _ => tile(arena, t, *icon, c.accent, 34.0),
                    },
                    two_lines(arena, t, name, &result),
                ],
            )
        ));
    }
    let list = card(arena, cx, rows);
    let title = heading(
        arena,
        t,
        "Nora's lamp has a scratch",
        "The agent reads by itself. It asks before it pays or writes.",
        20.0,
    );
    let mut kids = vec![title, list];
    match at {
        Some(k) if states[k] == WAITS => {
            kids.push(question(arena, cx, k, (&sum, &letter)));
        }
        None => {
            let done = states.iter().filter(|s| **s == DONE).count();
            kids.push(ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text(
                            format!("{done} of 5 steps done. Nothing else was touched."),
                            color: c.text_secondary,
                            size: 13.0,
                        ),
                        Button(
                            "Start again",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: ask(cx.i, 10, 0),
                        ),
                    ],
                )
            ));
        }
        _ => {}
    }
    let all = ui!(arena, t => Column(w_full, gap: 16.0, children: [..kids]));
    over_page(arena, cx, 560.0, all)
}

/// The card that asks for step `k`, with what it is about to do.
fn question(arena: &mut UiArena, cx: &Cx, k: usize, (sum, letter): (&str, &str)) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let changes = k < 4 && pick(arena, cx.i, 8, 2, 0) == 1;
    let (ask_for, about, fine) = match k {
        2 => {
            let pays = amount(sum);
            let shown = pays.map_or_else(|| "that".to_string(), |s| format!("€{s:.2}"));
            (
                format!("Give {shown} back to Nora Lind?"),
                "To the card ending in 4471. It cannot be called back.".to_string(),
                pays.is_some(),
            )
        }
        3 => (
            "Send this letter to Nora?".to_string(),
            format!("“{letter}”"),
            !letter.trim().is_empty(),
        ),
        _ => (
            "Close request 318?".to_string(),
            "Nora can open it again by answering.".to_string(),
            true,
        ),
    };
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.accent),
            children: [
                heading(arena, t, &ask_for, &about, 15.0),
                if changes && k == 2 {
                    TextInput(
                        sum,
                        label: "Amount in euros",
                        field_id: key(cx.i, 6),
                        hint: "Between 0.01 and 122.00",
                        invalid: !fine,
                    )
                }
                if changes && k == 3 {
                    TextInput(letter, label: "The letter", field_id: key(cx.i, 7))
                }
                Row(
                    wrap,
                    w_full,
                    gap: 8.0,
                    children: [
                        Button(
                            "Allow",
                            size: ButtonSize::Sm,
                            leading_icon: IconKind::Check,
                            disabled: !fine,
                            on_click: ask(cx.i, 9, 1),
                        ),
                        if k < 4 && !changes {
                            Button(
                                "Change it",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                on_click: set(cx.i, 8, 1),
                            )
                        }
                        Button(
                            "No",
                            a11y_label: format!("No: {}", STEPS[k].0),
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            on_click: ask(cx.i, 9, 0),
                        ),
                    ],
                ),
            ],
        )
    )
}
