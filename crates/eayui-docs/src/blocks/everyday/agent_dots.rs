//! Agents at work, drawn with small lamps: a team, a model router, and one run step by step.

use super::super::navbar::{ask, put};
use super::*;
use eayui_components::{DotMatrix, Slider};
use eayui_core::auto_drag_action;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                431,
                "ai-agent-team",
                "Agent Team",
                "Agent Team with One Question",
            ),
            (BlockCategory::Ai, "Agents and pipelines"),
            "Four agents work at once, and the one that is stuck asks you.",
            "The title says how many wait for you. Answer the question and that agent goes on; any of them can be paused.",
            &["dot-matrix", "button"],
        ),
        team,
    ),
    (
        entry(
            (
                432,
                "ai-model-router",
                "Model Router",
                "Model Router with a Price Slider",
            ),
            (BlockCategory::Ai, "Agents and pipelines"),
            "Choose between cheap and careful, and see where the requests go.",
            "The bands show how many requests each model gets. The price and the share of good answers follow the slider.",
            &["dot-matrix", "slider"],
        ),
        router,
    ),
    (
        entry(
            (433, "ai-run-steps", "Run Steps", "Agent Run, Step by Step"),
            (BlockCategory::Ai, "Agents and pipelines"),
            "How long each step of a run took, and which one failed.",
            "Every strip starts when its step started. Choose a step to read what it did, or play the run again.",
            &["dot-matrix", "button"],
        ),
        run_steps,
    ),
];

/// Width inside a card of [`over_page`] with a widest size of `most`.
pub(super) fn inside(cx: &Cx, most: f32) -> f32 {
    (cx.w - 34.0).min(most) - 34.0
}

/// Seconds since the last frame, kept in `slot`.
pub(super) fn since_last(arena: &mut UiArena, cx: &Cx, slot: u64) -> f32 {
    let now = arena.elapsed_secs;
    let last = arena.auto_f32(key(cx.i, slot), now);
    arena.set_auto_f32(key(cx.i, slot), now);
    (now - last).clamp(0.0, 0.25)
}

// ── Team ────────────────────────────────────────────────────────────────────

/// Name, what it does, what it did, icon, where it starts, and its speed per second.
const TEAM: [(&str, &str, &str, IconKind, f32, f32); 4] = [
    (
        "Scout",
        "Reads 240 supplier pages",
        "Read 240 supplier pages",
        IconKind::Search,
        0.58,
        0.03,
    ),
    (
        "Clerk",
        "Merges the two price lists",
        "Merged the two price lists",
        IconKind::ListChecks,
        0.41,
        0.05,
    ),
    (
        "Scribe",
        "Writes the shelf cards",
        "Wrote 86 shelf cards",
        IconKind::Pencil,
        0.22,
        0.04,
    ),
    (
        "Porter",
        "Sorts the photos",
        "Sorted 512 photos",
        IconKind::Image,
        1.0,
        0.0,
    ),
];
/// The agent that has a question.
const STUCK: usize = 1;

fn team(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0..=3 how far each is, 4..=7 whether it is paused, 8 the answer, 9 the clock,
    // 10 start again.
    if asked(arena, cx.i, 10, 1).is_some() {
        arena.forget_auto_state(key(cx.i, 4)..key(cx.i, 9));
        for (k, agent) in TEAM.iter().enumerate() {
            arena.set_auto_f32(key(cx.i, k as u64), agent.4);
        }
    }
    let answer = pick(arena, cx.i, 8, 3, 0);
    let dt = since_last(arena, cx, 9);
    let wide = inside(cx, 560.0) - 20.0;

    let mut rows = Vec::new();
    let (mut busy, mut done) = (0, 0);
    for (k, (name, does, did, icon, start, speed)) in TEAM.iter().enumerate() {
        let paused = flag(arena, cx.i, 4 + k as u64, false);
        let asks = k == STUCK && answer == 0;
        let mut far = arena.auto_f32(key(cx.i, k as u64), *start);
        let works = far < 1.0 && !paused && !asks;
        if works {
            arena.wants_continuous_frame = true;
            far = (far + dt * speed).min(1.0);
            arena.set_auto_f32(key(cx.i, k as u64), far);
        }
        let over = far >= 1.0;
        busy += usize::from(works);
        done += usize::from(over);

        let color = if asks {
            c.warning
        } else if over {
            c.success
        } else if paused {
            c.text_muted
        } else {
            c.accent
        };
        let line = if asks {
            "Has a question"
        } else if over {
            did
        } else if paused {
            "Paused"
        } else {
            does
        };
        let lit = (far * 100.0) as usize;
        let strip: [f32; 100] = std::array::from_fn(|x| if x < lit { 1.0 } else { 0.0 });
        rows.push(ui!(arena, t =>
            Column(
                w_full,
                p: 10.0,
                gap: 10.0,
                rounded: t.radius.md,
                bg: if asks { c.warning.with_alpha(0.08) } else { c.surface },
                border: (1.0, if asks { c.warning.with_alpha(0.5) } else { c.border }),
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            tile(arena, t, *icon, color, 30.0),
                            two_lines(arena, t, name, line),
                            if over {
                                Icon(IconKind::CircleCheck, size: 18.0, color: c.success)
                            } else {
                                Text(format!("{lit}%"), color: c.text_muted, size: 12.0, family: Mono, no_wrap)
                            }
                            if !over && !asks {
                                Button(
                                    "",
                                    a11y_label: format!("{} {name}", if paused { "Resume" } else { "Pause" }),
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    leading_icon: if paused { IconKind::Play } else { IconKind::Pause },
                                    on_click: toggle(cx.i, 4 + k as u64),
                                )
                            }
                        ],
                    ),
                    DotMatrix(
                        &strip,
                        size: (wide, 14.0),
                        color: color,
                        paused: !works && !asks,
                        label: format!("{name}: {lit}% done"),
                    ),
                    if asks {
                        Column(
                            w_full,
                            gap: 10.0,
                            children: [
                                Text(
                                    "The lists have different prices for 14 lamps. Which one is right?",
                                    color: c.text,
                                    size: 13.0,
                                ),
                                Row(
                                    wrap,
                                    gap: 8.0,
                                    children: [
                                        Button("The newer list", size: ButtonSize::Sm, on_click: set(cx.i, 8, 1)),
                                        Button(
                                            "The lower price",
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Sm,
                                            on_click: set(cx.i, 8, 2),
                                        ),
                                    ],
                                ),
                            ],
                        )
                    }
                ],
            )
        ));
    }

    let title = match (answer, done) {
        (_, 4) => "The spring catalogue is ready",
        (0, _) => "One agent waits for you",
        _ => "Nobody waits for you",
    };
    let took = match answer {
        1 => " Clerk uses the newer list.",
        2 => " Clerk uses the lower price.",
        _ => "",
    };
    let sub = format!("{busy} at work, {done} done.{took}");
    let mut kids = vec![heading(arena, t, title, &sub, 20.0)];
    kids.extend(rows);
    if done == TEAM.len() {
        kids.push(ui!(arena, t =>
            Button(
                "Start again",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                on_click: ask(cx.i, 10, 0),
            )
        ));
    }
    let all = ui!(arena, t => Column(w_full, gap: 12.0, children: [..kids]));
    let body = card(arena, cx, vec![all]);
    over_page(arena, cx, 560.0, body)
}

// ── Router ──────────────────────────────────────────────────────────────────

/// Name, euros for a thousand requests, and good answers out of a hundred.
const MODELS: [(&str, f32, f32); 3] = [
    ("Swift", 0.6, 84.0),
    ("Even", 3.0, 93.0),
    ("Deep", 14.0, 98.0),
];
/// Thousands of requests in a month.
const REQUESTS: f32 = 90.0;

/// The share of requests each model gets, from cheap (`0.0`) to careful (`1.0`).
fn shares(care: f32) -> [f32; 3] {
    let deep = 0.02 + 0.58 * care * care;
    let swift = (0.86 * (1.0 - care)).max(0.04);
    [swift, 1.0 - deep - swift, deep]
}

fn router(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let care_key = key(cx.i, 0);
    let care = arena.auto_ratio(care_key, 0.4);
    let part = shares(care);
    let cost = |k: usize| part[k] * REQUESTS * MODELS[k].1;
    let total: f32 = (0..3).map(cost).sum();
    let good: f32 = (0..3).map(|k| part[k] * MODELS[k].2).sum();
    let less = 100.0 * (1.0 - total / (REQUESTS * MODELS[2].1));
    let colors = [c.chart[0], c.chart[1], c.chart[2]];

    let wide = inside(cx, 620.0);
    let flow_w = if cx.narrow() { wide } else { wide - 176.0 };
    let high = 150.0;
    // On the left the bands lie on each other; on the right each has a third of the room.
    let mut flows = Vec::new();
    let mut under = 0.0;
    for k in 0..3 {
        const STEPS: usize = 120;
        let row = (2 - k) as f32 / 3.0;
        let to = row + 0.165 - part[k] * 0.15;
        let bottom = 0.14 + (1.0 - under - part[k]) * 0.72;
        let mut floors = [0.0; STEPS];
        let mut tops = [0.0; STEPS];
        for x in 0..STEPS {
            let at = ((x as f32 / STEPS as f32 - 0.25) / 0.5).clamp(0.0, 1.0);
            let ease = at * at * (3.0 - 2.0 * at);
            floors[x] = bottom + (to - bottom) * ease;
            tops[x] = floors[x] + part[k] * (0.72 - 0.42 * ease);
        }
        under += part[k];
        let band = ui!(arena, t =>
            DotMatrix(&tops, floors: &floors, size: (flow_w, high), color: colors[k], track: k == 0)
        );
        flows.push(ui!(arena => Container(absolute, inset: (Some(0.0), None, None, Some(0.0)), child: band)));
    }
    let told = format!(
        "Swift gets {:.0}%, Even {:.0}%, Deep {:.0}% of the requests",
        part[0] * 100.0,
        part[1] * 100.0,
        part[2] * 100.0
    );
    let chart = ui!(arena, t =>
        Container(
            shrink_0,
            w: flow_w,
            h: high,
            accessible: Accessible::new(AccessRole::Image, told),
            children: [..flows],
        )
    );

    let mut names = Vec::new();
    for (k, (name, _, _)) in MODELS.iter().enumerate() {
        names.push(ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                justify_center,
                gap: 2.0,
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        children: [
                            Container(w: 8.0, h: 8.0, shrink_0, rounded: 2.0, bg: colors[k]),
                            Text(*name, color: c.text, size: 13.0, weight: Medium, no_wrap),
                            Text(format!("{:.0}%", part[k] * 100.0), color: c.text, size: 13.0, family: Mono, no_wrap),
                        ],
                    ),
                    Text(format!("€{:.0} a month", cost(k)), color: c.text_muted, size: 11.5, no_wrap),
                ],
            )
        ));
    }
    let picture = if cx.narrow() {
        ui!(arena, t =>
            Column(w_full, gap: 14.0, children: [chart, Row(w_full, gap: 8.0, children: [..names])])
        )
    } else {
        ui!(arena, t =>
            Row(w_full, gap: 20.0, children: [chart, Column(grow: 1.0, h: high, children: [..names])])
        )
    };
    let title = heading(
        arena,
        t,
        &format!("€{total:.0} a month, {less:.0}% less than Deep alone"),
        &format!("{good:.0} of 100 answers are good. 90,000 requests a month."),
        20.0,
    );
    let ends = ui!(arena, t =>
        Row(
            w_full,
            justify_between,
            gap: 12.0,
            children: [
                Text("Cheap", color: c.text_muted, size: 12.0),
                Text("Careful", color: c.text_muted, size: 12.0),
            ],
        )
    );
    let slider = ui!(arena, t =>
        Slider(
            care,
            0.0,
            1.0,
            width: wide,
            show_value: false,
            on_change: Action::from_id(auto_drag_action(care_key)),
        )
    );
    let body = card(arena, cx, vec![title, picture, ends, slider]);
    over_page(arena, cx, 620.0, body)
}

// ── Run ─────────────────────────────────────────────────────────────────────

/// Name, when it began, how long it took, and what it did.
const RUN: [(&str, f32, f32, &str); 7] = [
    (
        "Read the ticket",
        0.0,
        1.1,
        "The export drops the last row when a note has a line break.",
    ),
    (
        "Find the export",
        1.1,
        1.6,
        "Looked at 31 files. The writer lives in one of them.",
    ),
    (
        "Write a test",
        2.7,
        2.4,
        "One note with a line break, one without.",
    ),
    (
        "Change the writer",
        5.1,
        3.2,
        "Notes are now quoted before they are written.",
    ),
    (
        "Run the tests",
        8.3,
        2.9,
        "41 passed, 1 failed: a quote inside a note was not doubled.",
    ),
    (
        "Double the quotes",
        11.2,
        1.5,
        "One more line in the writer.",
    ),
    ("Run them again", 12.7, 2.8, "All 42 passed."),
];
/// The step that failed.
const FAILED: usize = 4;
/// Seconds the whole run took.
const WHOLE: f32 = 15.5;
/// How much faster than the real run it plays.
const PACE: f32 = 3.0;

fn run_steps(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0 the chosen step, 1 where the replay is, 2 the clock, 3 play again.
    if asked(arena, cx.i, 3, 1).is_some() {
        arena.set_auto_f32(key(cx.i, 1), 0.0);
    }
    let dt = since_last(arena, cx, 2);
    let mut at = arena.auto_f32(key(cx.i, 1), WHOLE);
    let plays = at < WHOLE;
    if plays {
        arena.wants_continuous_frame = true;
        at = (at + dt * PACE).min(WHOLE);
        arena.set_auto_f32(key(cx.i, 1), at);
        // The step being played is the one shown.
        let now = RUN.iter().rposition(|step| step.1 <= at).unwrap_or(0);
        put(arena, cx.i, 0, now);
    }
    let chosen = pick(arena, cx.i, 0, RUN.len(), FAILED);

    let wide = inside(cx, 620.0) - 22.0;
    let strip_w = if cx.narrow() { wide } else { wide - 220.0 };
    let mut rows = Vec::new();
    for (k, (name, start, took, _)) in RUN.iter().enumerate() {
        const STEPS: usize = 120;
        let strip: [f32; STEPS] = std::array::from_fn(|x| {
            let when = (x as f32 + 0.5) / STEPS as f32 * WHOLE;
            let lit = when >= *start && when < start + took && when <= at;
            f32::from(u8::from(lit))
        });
        let color = if k == FAILED { c.warning } else { c.accent };
        let words = ui!(arena, t =>
            Text(*name, color: if k == FAILED { c.warning } else { c.text }, size: 13.0, weight: Medium, no_wrap)
        );
        let secs = ui!(arena, t =>
            Text(format!("{took:.1} s"), color: c.text_muted, size: 12.0, family: Mono, no_wrap)
        );
        let dots = ui!(arena, t =>
            DotMatrix(&strip, size: (strip_w, 10.0), color: color, paused: k != chosen)
        );
        let line = if cx.narrow() {
            ui!(arena, t =>
                Column(
                    w_full,
                    gap: 8.0,
                    children: [
                        Row(w_full, items_center, justify_between, gap: 12.0, children: [words, secs]),
                        dots,
                    ],
                )
            )
        } else {
            ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [Container(w: 140.0, shrink_0, child: words), dots, secs],
                )
            )
        };
        let failed = if k == FAILED { ", failed" } else { "" };
        let label = format!("{name}, {took:.1} seconds{failed}");
        rows.push(choice(
            arena,
            t,
            (&label, k == chosen),
            vec![line],
            set(cx.i, 0, k),
        ));
    }

    let (name, _, _, did) = RUN[chosen];
    let title = heading(
        arena,
        t,
        "Done after one failed step",
        "The export keeps every row again. 15.5 s, 9,120 tokens, €0.04.",
        20.0,
    );
    let list = ui!(arena, t => Column(w_full, gap: 6.0, children: [..rows]));
    let foot = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                two_lines(arena, t, name, did),
                Button(
                    "Play again",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    leading_icon: IconKind::Play,
                    disabled: plays,
                    on_click: ask(cx.i, 3, 0),
                ),
            ],
        )
    );
    let body = card(arena, cx, vec![title, list, foot]);
    over_page(arena, cx, 620.0, body)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{begins, open, shows, tap};
    use super::*;
    use eayui_core::TestHarness;

    #[test]
    fn every_request_goes_to_one_model_wherever_the_slider_is() {
        for k in 0..=20 {
            let part = shares(k as f32 / 20.0);
            assert!((part.iter().sum::<f32>() - 1.0).abs() < 1e-5);
            assert!(part.iter().all(|p| *p > 0.0), "{part:?}");
        }
    }

    #[test]
    fn the_stuck_agent_only_goes_on_after_an_answer() {
        let mut h = open(431);
        h.advance(2.0);
        assert!(shows(&h, "One agent waits for you") && shows(&h, "41%"));
        tap(&mut h, "The lower price");
        assert!(shows(&h, "Nobody waits for you"));
        for _ in 0..200 {
            h.advance(0.2);
        }
        assert!(shows(&h, "The spring catalogue is ready"));
        tap(&mut h, "Start again");
        assert!(shows(&h, "One agent waits for you"));
    }

    #[test]
    fn a_paused_agent_stands_still() {
        let mut h = open(431);
        tap(&mut h, "Pause Scribe");
        let far = |h: &TestHarness<_>| {
            let texts = h.texts();
            let at = texts.iter().position(|t| t == "Paused").expect("paused");
            texts[at + 1].clone()
        };
        let before = far(&h);
        assert!(before.ends_with('%'));
        h.advance(3.0);
        assert_eq!(far(&h), before);
    }

    #[test]
    fn playing_a_run_again_ends_on_its_last_step() {
        let mut h = open(433);
        assert!(begins(&h, "41 passed, 1 failed"));
        tap(&mut h, "Read the ticket, 1.1 seconds");
        assert!(begins(&h, "The export drops"));
        tap(&mut h, "Play again");
        for _ in 0..40 {
            h.advance(0.2);
        }
        assert!(shows(&h, "All 42 passed."));
    }
}
