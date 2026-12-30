//! The assistant of a bike workshop: what it may open, and what it remembers.

use super::super::navbar::ask;
use super::agent_dots::inside;
use super::*;
use eayui_components::{DotMatrix, SegmentOption, SegmentedControl, SegmentedSize, Slider};
use eayui_core::auto_drag_action;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                435,
                "ai-tool-access",
                "Tool Access",
                "What an Agent May Open and Change",
            ),
            (BlockCategory::Ai, "Memory and access"),
            "Off, read, or change, for every tool the agent can reach.",
            "The title says in words what the agent can change. The lamps show how often it used a tool in the last four weeks, so one it does not need stands out.",
            &["dot-matrix", "segmented-control", "button"],
        ),
        access,
    ),
    (
        entry(
            (
                436,
                "ai-agent-memory",
                "Agent Memory",
                "Agent Memory with a Match for Each Note",
            ),
            (BlockCategory::Ai, "Memory and access"),
            "Which notes an agent uses for a question, and how well they fit.",
            "Choose a question and the best notes come first. The slider sets how well a note has to fit, and any note can be forgotten.",
            &["dot-matrix", "slider", "button"],
        ),
        memory,
    ),
];

// ── Access ──────────────────────────────────────────────────────────────────

/// Name, what it reads, what it changes, icon, how far it may go, and its uses in each of
/// the last 28 days.
type Tool = (
    &'static str,
    &'static str,
    &'static str,
    IconKind,
    usize,
    [u8; 28],
);

const TOOLS: [Tool; 4] = [
    (
        "Calendar",
        "Sees which places are free",
        "Books and moves repairs",
        IconKind::Calendar,
        2,
        [
            5, 7, 6, 8, 9, 3, 0, 6, 8, 7, 9, 10, 4, 0, 7, 8, 8, 9, 10, 5, 0, 8, 9, 7, 10, 10, 6, 1,
        ],
    ),
    (
        "Mail",
        "Reads what customers write",
        "Answers customers by itself",
        IconKind::Mail,
        1,
        [
            2, 3, 5, 4, 6, 1, 1, 3, 4, 4, 6, 7, 2, 0, 3, 5, 5, 6, 8, 2, 1, 4, 5, 6, 7, 8, 3, 1,
        ],
    ),
    (
        "Parts shelf",
        "Counts what is left",
        "Orders new parts",
        IconKind::Package,
        1,
        [
            0, 1, 0, 2, 1, 0, 0, 1, 0, 3, 1, 0, 0, 0, 2, 1, 0, 2, 1, 0, 0, 1, 3, 0, 1, 2, 0, 0,
        ],
    ),
    (
        "Till",
        "Sees what was paid",
        "Gives money back",
        IconKind::Banknote,
        2,
        [0; 28],
    ),
];
const LEVELS: [&str; 3] = ["Off", "Read", "Change"];

/// `a`, `a and b`, or `a, b and c`, in small letters.
fn listed(names: &[&str]) -> String {
    let small: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
    match small.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

fn access(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0..=3 how far each tool goes, 4 whether everything is off.
    let locked = flag(arena, cx.i, 4, false);
    let levels: [usize; 4] = std::array::from_fn(|k| {
        let level = pick(arena, cx.i, k as u64, LEVELS.len(), TOOLS[k].4);
        if locked { 0 } else { level }
    });
    let with = |level: usize| -> Vec<&str> {
        let tools = TOOLS.iter().zip(levels);
        tools
            .filter(|(_, l)| *l == level)
            .map(|(tool, _)| tool.0)
            .collect()
    };
    let (reads, changes) = (with(1), with(2));
    let title = if !changes.is_empty() {
        format!("It can change the {}", listed(&changes))
    } else if reads.is_empty() {
        "It cannot open anything".to_string()
    } else {
        "It can look, but not change".to_string()
    };
    let sub = if locked {
        "Everything is off. What you chose is kept.".to_string()
    } else if reads.is_empty() {
        "A change counts at once.".to_string()
    } else {
        format!("It only reads the {}.", listed(&reads))
    };

    let wide = inside(cx, 600.0) - 26.0;
    let mut kids = vec![heading(arena, t, &title, &sub, 20.0)];
    for (k, (name, reads, changes, icon, _, uses)) in TOOLS.iter().enumerate() {
        let level = levels[k];
        let color = [c.text_muted, c.accent, c.warning][level];
        let does = ["It cannot open this", reads, changes][level];
        let total: u32 = uses.iter().map(|n| u32::from(*n)).sum();
        let days = uses.map(|n| f32::from(n) / 10.0);
        let idle = total == 0 && level > 0;
        let used = if total == 0 {
            "Not used in four weeks".to_string()
        } else {
            format!("Used {total} times in four weeks")
        };
        let options = LEVELS
            .iter()
            .enumerate()
            .map(|(l, label)| SegmentOption::new(label, set(cx.i, k as u64, l)));
        let switch = ui!(arena, t =>
            SegmentedControl(options, level, size: SegmentedSize::Sm, disabled: locked)
        );
        let words = ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    tile(arena, t, *icon, color, 34.0),
                    two_lines(arena, t, name, does),
                    if !cx.narrow() { switch }
                ],
            )
        );
        kids.push(ui!(arena, t =>
            Column(
                w_full,
                p: 12.0,
                gap: 10.0,
                rounded: t.radius.md,
                border: (1.0, if idle { c.warning.with_alpha(0.5) } else { c.border }),
                children: [
                    words,
                    if cx.narrow() { Row(child: switch) }
                    DotMatrix(&days, size: (wide, 22.0), color: color, paused: true, label: used.clone()),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text(used, color: if idle { c.warning } else { c.text_muted }, size: 11.5),
                            if idle {
                                Button(
                                    "Turn it off",
                                    a11y_label: format!("Turn off {name}"),
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    on_click: set(cx.i, k as u64, 0),
                                )
                            }
                        ],
                    ),
                ],
            )
        ));
    }
    kids.push(ui!(arena, t =>
        Row(
            child: Button(
                if locked { "Let it in again" } else { "Turn everything off" },
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                on_click: toggle(cx.i, 4),
            ),
        )
    ));
    let body = card(arena, cx, kids);
    over_page(arena, cx, 600.0, body)
}

// ── Memory ──────────────────────────────────────────────────────────────────

const QUESTIONS: [&str; 3] = [
    "When can Nora come?",
    "Which chain fits?",
    "What did we promise?",
];
/// A note, where it is from, and how well it fits each question.
const NOTES: [(&str, &str, [f32; 3]); 6] = [
    (
        "Nora works late on weekdays",
        "Call, 4 May",
        [0.94, 0.08, 0.31],
    ),
    (
        "Her bike has eleven gears",
        "Repair, 12 March",
        [0.12, 0.96, 0.22],
    ),
    (
        "The last chain wore out in a year",
        "Repair, 12 March",
        [0.09, 0.81, 0.44],
    ),
    (
        "She gets the next service for half",
        "Mail, 2 April",
        [0.27, 0.14, 0.97],
    ),
    (
        "Saturday mornings suit her best",
        "Call, 9 June",
        [0.88, 0.05, 0.18],
    ),
    (
        "We said we would call before noon",
        "Call, 9 June",
        [0.63, 0.07, 0.86],
    ),
];

fn memory(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0 the question, 1 how well a note has to fit, 2..=7 forgotten notes, 8 bring back.
    if asked(arena, cx.i, 8, 1).is_some() {
        arena.forget_auto_state(key(cx.i, 2)..key(cx.i, 8));
    }
    let question = pick(arena, cx.i, 0, QUESTIONS.len(), 0);
    let least_key = key(cx.i, 1);
    let least = arena.auto_ratio(least_key, 0.6);
    let mut notes: Vec<usize> = (0..NOTES.len())
        .filter(|k| !flag(arena, cx.i, 2 + *k as u64, false))
        .collect();
    notes.sort_by(|a, b| NOTES[*b].2[question].total_cmp(&NOTES[*a].2[question]));
    let used = notes
        .iter()
        .filter(|k| NOTES[**k].2[question] >= least)
        .count();
    let forgotten = NOTES.len() - notes.len();

    let title = match used {
        0 => "No note fits well enough".to_string(),
        1 => "One note goes into the answer".to_string(),
        n => format!("{n} notes go into the answer"),
    };
    let sub = format!("The agent remembers {} notes about Nora.", notes.len());
    let wide = inside(cx, 600.0);
    let chips = ui!(arena, t =>
        Row(
            wrap,
            gap: 8.0,
            children: [
                for (k, label) in QUESTIONS.iter().enumerate() {
                    chip(arena, t, label, question == k, set(cx.i, 0, k))
                }
            ],
        )
    );
    let mut kids = vec![heading(arena, t, &title, &sub, 20.0), chips];
    for k in notes {
        let (note, source, fits) = NOTES[k];
        let fit = fits[question];
        let goes = fit >= least;
        let color = if goes { c.accent } else { c.text_muted };
        let strip: [f32; 100] =
            std::array::from_fn(|x| f32::from(u8::from(x as f32 / 100.0 < fit)));
        kids.push(ui!(arena, t =>
            Column(
                w_full,
                gap: 8.0,
                opacity: if goes { 1.0 } else { 0.55 },
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            two_lines(arena, t, note, source),
                            Text(format!("{:.0}%", fit * 100.0), color: color, size: 12.0, family: Mono, no_wrap),
                            Button(
                                "",
                                a11y_label: format!("Forget: {note}"),
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                leading_icon: IconKind::Trash2,
                                on_click: toggle(cx.i, 2 + k as u64),
                            ),
                        ],
                    ),
                    DotMatrix(
                        &strip,
                        size: (wide, 10.0),
                        color: color,
                        paused: !goes,
                        label: format!("Fits {:.0}%", fit * 100.0),
                    ),
                ],
            )
        ));
    }
    kids.push(rule(arena, t));
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text(format!("A note has to fit at least {:.0}%", least * 100.0), color: c.text_muted, size: 12.0),
                if forgotten > 0 {
                    Button(
                        format!("Bring back {forgotten}"),
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: ask(cx.i, 8, 0),
                    )
                }
            ],
        )
    ));
    kids.push(ui!(arena, t =>
        Slider(
            least,
            0.0,
            1.0,
            width: wide,
            show_value: false,
            on_change: Action::from_id(auto_drag_action(least_key)),
        )
    ));
    let body = card(arena, cx, kids);
    over_page(arena, cx, 600.0, body)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{open, shows, tap};
    use super::*;

    #[test]
    fn the_title_says_what_the_agent_can_change() {
        let mut h = open(435);
        assert!(shows(&h, "It can change the calendar and till"));
        tap(&mut h, "Turn off Till");
        assert!(shows(&h, "It can change the calendar"));
        tap(&mut h, "Turn everything off");
        assert!(shows(&h, "It cannot open anything"));
        tap(&mut h, "Let it in again");
        assert!(
            shows(&h, "It can change the calendar"),
            "the choice is kept"
        );
        assert_eq!(listed(&["A", "B", "C"]), "a, b and c");
    }

    #[test]
    fn a_forgotten_note_leaves_the_answer_until_it_is_brought_back() {
        let mut h = open(436);
        assert!(shows(&h, "3 notes go into the answer"));
        tap(&mut h, "Forget: Nora works late on weekdays");
        assert!(shows(&h, "2 notes go into the answer"));
        tap(&mut h, "Which chain fits?");
        assert!(shows(&h, "2 notes go into the answer"));
        tap(&mut h, "When can Nora come?");
        tap(&mut h, "Bring back 1");
        assert!(shows(&h, "3 notes go into the answer"));
    }
}
