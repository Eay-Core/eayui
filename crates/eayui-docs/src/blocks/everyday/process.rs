//! Process: how something is made, step by step.

use super::*;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                397,
                "process-steps",
                "Four Steps",
                "Four Steps with a Picture",
            ),
            (BlockCategory::Process, "How it works"),
            "Tap a step and the picture and the words follow.",
            "The line fills up to the chosen step. On a phone the steps stack, and the words open under the one you tap.",
            &["button", "icon"],
        ),
        steps,
    ),
    (
        entry(
            (
                398,
                "process-pace",
                "Choose the Pace",
                "One Job at Two Speeds",
            ),
            (BlockCategory::Process, "Plans and phases"),
            "The same five phases, planned at an easy pace or a fast one.",
            "Phases that run side by side overlap on the bars, and the total is the end of the last one, not the sum of all.",
            &["badge", "button"],
        ),
        pace,
    ),
];

const STEPS: [(&str, &str, &str, IconKind, usize); 4] = [
    (
        "Tell us",
        "A photo is enough",
        "Send a picture of the lamp and say what is wrong. We answer the same day, and we say so when it is not worth it.",
        IconKind::MessageCircle,
        3,
    ),
    (
        "We fetch it",
        "By bike, inside the city",
        "Tomas comes by between four and seven. Leave the shade on, he brings a box that fits.",
        IconKind::Bike,
        1,
    ),
    (
        "We repair it",
        "Three days on the bench",
        "You see every part we change. If the price moves by more than ten euros, we ask first.",
        IconKind::Wrench,
        4,
    ),
    (
        "It comes home",
        "With two years on the clock",
        "We hang it, switch it on, and take the old parts with us. Two years long, a repair of the repair is free.",
        IconKind::Home,
        0,
    ),
];

fn steps(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, STEPS.len(), 0);
    let detail = |arena: &mut UiArena| {
        let (title, _, words, _, seed) = STEPS[now];
        let last = now + 1 == STEPS.len();
        let next = if last { 0 } else { now + 1 };
        let body = vec![
            ui!(arena, t => Text(title, color: c.text, size: 20.0, weight: SemiBold)),
            ui!(arena, t => Text(words, color: c.text_secondary, size: 14.0)),
            ui!(arena, t =>
                Row(
                    child: Button(
                        if last { "From the start" } else { "And then?" },
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: set(cx.i, 0, next),
                    ),
                )
            ),
        ];
        let picture = scenery(arena, seed, 190.0, t.radius.lg);
        split(arena, cx, (vec![picture], 1.2), (body, 1.0))
    };

    let mut kids = vec![heading(
        arena,
        t,
        "From broken to burning",
        "Most lamps are back within a week.",
        26.0,
    )];
    let mut tabs = vec![];
    for (k, (title, sub, _, icon, _)) in STEPS.iter().enumerate() {
        let reached = arena.animate_spring(key(cx.i, 8 + k as u64), f32::from(k <= now));
        let head = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                gap: 12.0,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 0, k),
                accessible: Accessible::new(AccessRole::Button, *title).selected(k == now),
                children: [
                    Row(
                        w_full,
                        h: 4.0,
                        rounded: 2.0,
                        clip,
                        bg: c.border,
                        children: [
                            Container(grow: reached.clamp(0.0, 1.0), basis_0, h_full, bg: c.accent),
                            Container(grow: 1.0 - reached.clamp(0.0, 1.0), basis_0),
                        ],
                    ),
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            tile(
                                arena,
                                t,
                                *icon,
                                if k <= now { c.accent } else { c.text_muted },
                                34.0,
                            ),
                            two_lines(arena, t, title, sub),
                        ],
                    ),
                ],
            )
        );
        if cx.narrow() {
            kids.push(ui!(arena, t => Row(w_full, child: head)));
            if k == now {
                kids.push(detail(arena));
            }
        } else {
            tabs.push(head);
        }
    }
    if !cx.narrow() {
        kids.push(ui!(arena, t => Row(w_full, items_start, gap: 14.0, children: [..tabs])));
        kids.push(detail(arena));
    }
    page(arena, cx, kids)
}

/// `(name, what comes out, easy start and end, fast start and end)`, in weeks.
type Phase = (&'static str, &'static str, (f32, f32), (f32, f32));
const PHASES: [Phase; 5] = [
    ("Listen", "Notes from twelve talks", (0.0, 2.0), (0.0, 1.0)),
    ("Sketch", "Three ways, on paper", (2.0, 4.0), (0.5, 2.0)),
    ("Build", "One that works", (4.0, 9.0), (1.5, 5.0)),
    ("Try", "Six homes, two weeks", (8.0, 10.0), (4.0, 6.0)),
    ("Open", "In the shop window", (10.0, 11.0), (6.0, 6.5)),
];
const WEEKS: f32 = 11.0;

fn pace(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let fast = pick(arena, cx.i, 0, 2, 0) == 1;
    let span = |p: &Phase| if fast { p.3 } else { p.2 };
    let end = PHASES.iter().map(|p| span(p).1).fold(0.0, f32::max);
    let mut rows = vec![];
    for (k, phase) in PHASES.iter().enumerate() {
        let (from, to) = span(phase);
        let slot = 8 + 2 * k as u64;
        let from_at = arena.animate_spring(key(cx.i, slot), from / WEEKS).max(0.0);
        let to_at = arena
            .animate_spring(key(cx.i, slot + 1), to / WEEKS)
            .max(from_at);
        let label = ui!(arena, t =>
            Row(
                w: if cx.narrow() { 118.0 } else { 190.0 },
                shrink_0,
                child: two_lines(arena, t, phase.0, phase.1),
            )
        );
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    label,
                    Row(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        h: 26.0,
                        rounded: t.radius.md,
                        bg: c.elevated,
                        clip,
                        accessible: Accessible::new(
                            AccessRole::Image,
                            format!("{}: week {from} to {to}", phase.0),
                        ),
                        children: [
                            Container(grow: from_at, basis_0),
                            Container(
                                grow: to_at - from_at,
                                basis_0,
                                h_full,
                                rounded: t.radius.md,
                                bg: c.chart[k],
                            ),
                            Container(grow: (1.0 - to_at).max(0.0), basis_0),
                        ],
                    ),
                ],
            )
        ));
    }
    let rows = card(arena, cx, rows);
    let note = if fast {
        "Four people on it, and phases that overlap."
    } else {
        "Two people on it, one phase after the other."
    };
    let foot = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                two_lines(arena, t, &format!("Ready after {end} weeks"), note),
                Badge(
                    if fast { "€48,000" } else { "€36,000" },
                    tone: if fast { BadgeTone::Warning } else { BadgeTone::Success },
                ),
            ],
        )
    );
    let title = heading(
        arena,
        t,
        "How a lamp gets made",
        "Choose how soon you need it.",
        24.0,
    );
    let speeds = ui!(arena, t =>
        Row(
            gap: 8.0,
            children: [
                for (k, name) in ["Easy", "Fast"].iter().enumerate() {
                    chip(arena, t, name, usize::from(fast) == k, set(cx.i, 0, k))
                }
            ],
        )
    );
    page(arena, cx, vec![title, speeds, rows, foot])
}
