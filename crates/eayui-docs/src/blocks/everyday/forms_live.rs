//! Forms that answer while they are filled in: a checked sign-up, an appointment, an
//! application and details that are edited in place.

use super::*;
use eayui_components::{
    Dropzone, DropzoneFile, ProgressBar, SegmentOption, SegmentedControl, TextArea, ui,
};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                340,
                "form-checked-signup",
                "Checked Sign-Up",
                "Sign-Up Checked While Typing",
            ),
            (BlockCategory::Forms, "Validation"),
            "Each field says what is wrong as soon as it can know.",
            "A message appears once a field has text, never on an empty form. A name that is taken comes with a free one.",
            &["text-input", "button"],
        ),
        signup,
    ),
    (
        entry(
            (
                341,
                "form-appointment",
                "Appointment",
                "Appointment with Free Times",
            ),
            (BlockCategory::Forms, "Dates and times"),
            "Pick a day, see the times that are left and take one.",
            "Days show how full they are. Changing the day keeps the time when it is free there too.",
            &["button", "badge", "segmented-control"],
        ),
        appointment,
    ),
    (
        entry(
            (
                342,
                "form-application",
                "Job Application",
                "Job Application with Progress",
            ),
            (BlockCategory::Forms, "Applications"),
            "A file, a few strengths and one good question.",
            "The bar counts finished parts, so people see how little is left. Nothing has to be done in order.",
            &["dropzone", "chips", "text-area", "progress-bar"],
        ),
        application,
    ),
    (
        entry(
            (
                343,
                "form-edit-in-place",
                "Edit in Place",
                "Details Edited in Place",
            ),
            (BlockCategory::Forms, "Inline editing"),
            "Reads like a page, and each line turns into a field.",
            "Only one line is open at a time. Enter closes it, and the page shows the new text at once.",
            &["text-input", "description-list", "button"],
        ),
        super::forms_in_place::in_place,
    ),
];

/// Whether a field is fine, and what to say about it.
type Verdict = (bool, String);

fn check_name(s: &str) -> Verdict {
    match s.trim().chars().count() {
        0 => (false, String::new()),
        1 => (false, "One letter is a bit short.".into()),
        _ => (true, format!("Nice to meet you, {}.", s.trim())),
    }
}

fn check_mail(s: &str) -> Verdict {
    let s = s.trim();
    let problem = match s.split_once('@') {
        _ if s.is_empty() => "",
        _ if s.contains(' ') => "An address has no spaces.",
        None => "An address needs an @.",
        Some(("", _)) => "Something is missing before the @.",
        Some((_, d)) if !d.contains('.') || d.starts_with('.') || d.ends_with('.') => {
            "The part after the @ is not complete."
        }
        Some(_) => return (true, "We send one message, to check it.".into()),
    };
    (false, problem.into())
}

fn check_handle(s: &str) -> Verdict {
    const TAKEN: [&str; 4] = ["admin", "lantern", "mira", "robin"];
    let low = s.to_lowercase();
    if s.is_empty() {
        (false, String::new())
    } else if !s.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-') {
        (false, "Use letters, digits and dashes.".into())
    } else if s.len() < 3 {
        (false, "Use at least three characters.".into())
    } else if TAKEN.contains(&low.as_str()) {
        (false, format!("{low} is taken. {low}-studio is free."))
    } else {
        (true, format!("lantern.example/{low} is yours."))
    }
}

fn signup(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 5, false) {
        return finished(
            arena,
            cx,
            (IconKind::PartyPopper, c.success),
            (
                "Your account is ready",
                "Check your mail for the link that opens it.",
            ),
            ("Change something", toggle(cx.i, 5)),
        );
    }
    type Check = fn(&str) -> Verdict;
    let rows: [(&str, &str, &str, Check); 3] = [
        ("Your name", "Robin Castel", "", check_name),
        ("Email", "robin@example.com", "robin@example", check_mail),
        ("Name on the site", "robin-castel", "robin", check_handle),
    ];
    let mut kids = vec![heading(
        arena,
        t,
        "Create your account",
        "Three fields, checked as you go.",
        20.0,
    )];
    let mut fine = 0;
    for (k, (label, example, start, check)) in rows.into_iter().enumerate() {
        let value = typed(arena, cx, k as u64, start);
        let (ok, note) = check(&value);
        fine += usize::from(ok);
        kids.push(ui!(arena, t =>
            Column(
                w_full,
                gap: 6.0,
                children: [
                    field(cx, k as u64, label, &value)
                        .placeholder(example)
                        .invalid(!ok && !note.is_empty()),
                    if !note.is_empty() {
                        let (icon, color) = if ok {
                            (IconKind::CircleCheck, c.success)
                        } else {
                            (IconKind::CircleAlert, c.danger)
                        };
                        Row(
                            w_full,
                            items_center,
                            gap: 6.0,
                            children: [
                                Icon(icon, size: 14.0, color: color),
                                Text(
                                    note,
                                    color: if ok { c.text_muted } else { color },
                                    size: 12.0,
                                ),
                            ],
                        )
                    }
                ],
            )
        ));
    }
    let label = match rows.len() - fine {
        0 => "Create account".to_string(),
        1 => "One field to go".to_string(),
        n => format!("{n} fields to go"),
    };
    kids.push(ui!(arena, t =>
        Button(label, full_width: true, disabled: fine < rows.len(), on_click: toggle(cx.i, 5))
    ));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 16.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 420.0, card)
}

const DAYS: [(&str, &str); 6] = [
    ("Mon", "12"),
    ("Tue", "13"),
    ("Wed", "14"),
    ("Thu", "15"),
    ("Fri", "16"),
    ("Sat", "17"),
];
const TIMES: [&str; 8] = [
    "9:00", "9:45", "10:30", "11:15", "13:30", "14:15", "15:00", "15:45",
];

/// Whether `time` is free on `day`: a fixed pattern, with Friday full.
const fn free(day: usize, time: usize) -> bool {
    day != 4 && !(day * 5 + time * 3).is_multiple_of(4) && (day != 5 || time < 4)
}

fn appointment(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    const KINDS: [(&str, u32); 3] = [("Check-up", 30), ("Repair", 45), ("Fitting", 60)];
    let day = pick(arena, cx.i, 0, DAYS.len(), 1);
    // `0` means no time yet.
    let time = pick(arena, cx.i, 1, TIMES.len() + 1, 0);
    let kind = pick(arena, cx.i, 2, KINDS.len(), 0);
    let time = time.checked_sub(1).filter(|k| free(day, *k));
    let (day_name, date) = DAYS[day];
    if let Some(k) = time.filter(|_| flag(arena, cx.i, 3, false)) {
        return finished(
            arena,
            cx,
            (IconKind::CalendarCheck, c.success),
            (
                &format!("See you {day_name} {date} at {}", TIMES[k]),
                "Bring the bike and, if you have it, the old receipt.",
            ),
            ("Change it", toggle(cx.i, 3)),
        );
    }
    let options = KINDS
        .iter()
        .enumerate()
        .map(|(k, x)| SegmentOption::new(x.0, set(cx.i, 2, k)));
    let kinds = ui!(arena, t => SegmentedControl(options, kind, full_width: true));
    let mut kids = vec![
        heading(
            arena,
            t,
            "Bring your bike in",
            "Pick a day and a time. It takes a minute.",
            20.0,
        ),
        kinds,
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    for (k, (name, date)) in DAYS.iter().enumerate() {
                        let open = (0..TIMES.len()).filter(|x| free(k, *x)).count();
                        let on = k == day;
                        let (fg, sub, bg) = if on {
                            (c.on_accent, c.on_accent, c.accent)
                        } else if open == 0 {
                            (c.text_muted, c.text_muted, c.elevated)
                        } else {
                            (c.text, c.text_muted, c.surface)
                        };
                        let left = if open == 0 {
                            "full".to_string()
                        } else {
                            format!("{open} left")
                        };
                        Column(
                            grow: 1.0,
                            basis: if cx.narrow() { 84.0 } else { 60.0 },
                            items_center,
                            gap: 2.0,
                            py: 9.0,
                            rounded: t.radius.md,
                            bg: bg,
                            border: (1.0, if on { c.accent } else { c.border }),
                            accessible: Accessible::new(AccessRole::Button, format!("{name} {date}"))
                                .selected(on)
                                .disabled(open == 0),
                            if open > 0 {
                                cursor: CursorStyle::Pointer,
                                press_effect: set(cx.i, 0, k),
                                on_click: set(cx.i, 0, k),
                            },
                            children: [
                                Text(*name, color: sub, size: 11.5),
                                Text(*date, color: fg, size: 17.0, weight: SemiBold),
                                Text(left, color: sub, size: 10.5),
                            ],
                        )
                    }
                ],
            )
        ),
    ];
    for (title, range) in [("Morning", 0..4), ("Afternoon", 4..8)] {
        let chips: Vec<NodeId> = range
            .filter(|k| free(day, *k))
            .map(|k| chip(arena, t, TIMES[k], time == Some(k), set(cx.i, 1, k + 1)))
            .collect();
        if chips.is_empty() {
            continue;
        }
        kids.push(ui!(arena, t =>
            Column(
                w_full,
                gap: 8.0,
                children: [
                    Text(title, color: c.text_muted, size: 12.0),
                    Row(wrap, w_full, items_center, gap: 8.0, children: [..chips]),
                ],
            )
        ));
    }
    let (name, minutes) = KINDS[kind];
    let label = match time {
        Some(k) => format!("Book {day_name} {date}, {}", TIMES[k]),
        None => "Choose a time".to_string(),
    };
    kids.push(rule(arena, t));
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                two_lines(arena, t, name, &format!("About {minutes} minutes")),
                Button(label, disabled: time.is_none(), on_click: toggle(cx.i, 3)),
            ],
        )
    ));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 16.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 520.0, card)
}

fn application(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 3, false) {
        return finished(
            arena,
            cx,
            (IconKind::Send, c.success),
            (
                "We have your application",
                "Two of us read it this week, and you hear back either way.",
            ),
            ("Look at it again", toggle(cx.i, 3)),
        );
    }
    let file = flag(arena, cx.i, 0, false);
    let start = pick(arena, cx.i, 1, 4, 0);
    let answer = typed(arena, cx, 2, "");
    const STRENGTHS: [&str; 7] = [
        "Drawing",
        "Writing",
        "Listening",
        "Woodwork",
        "Numbers",
        "Lighting",
        "Teaching",
    ];
    let mut picked = 0;
    let mut chips = Vec::new();
    for (k, s) in STRENGTHS.iter().enumerate() {
        let slot = 8 + k as u64;
        let on = flag(arena, cx.i, slot, k == 0);
        picked += usize::from(on);
        chips.push(chip(arena, t, s, on, toggle(cx.i, slot)));
    }
    let words = answer.split_whitespace().count();
    let parts = [file, picked >= 3, words >= 5, start > 0];
    let done = parts.iter().filter(|p| **p).count();

    let mut drawing = DropzoneFile::new("lamps-and-lights.pdf", "4.2 MB");
    drawing.on_remove = Some(toggle(cx.i, 0).id());
    let drop = ui!(arena, t =>
        Dropzone(
            "Drop your drawings here",
            toggle(cx.i, 0),
            subtitle: "One PDF, up to 20 MB",
            if file { files: [drawing] },
        )
    );
    let bar_w = (cx.w - 68.0).clamp(120.0, 486.0);
    let strengths = ui!(arena, t => Row(wrap, w_full, items_center, gap: 8.0, children: [..chips]));
    let starts = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 8.0,
            children: [
                for (k, s) in ["Now", "In a month", "After summer"].iter().enumerate() {
                    chip(arena, t, s, start == k + 1, set(cx.i, 1, k + 1))
                }
            ],
        )
    );
    let area = ui!(arena, t =>
        TextArea(
            &answer,
            placeholder: "The lamp in my grandmother's kitchen, because…",
            field_id: key(cx.i, 2),
            min_rows: 3,
        )
    );
    let notes = [
        if file {
            "Got it".to_string()
        } else {
            "Nothing yet".to_string()
        },
        format!("{picked} of 3"),
        format!("{words} words"),
        if start > 0 {
            "Noted".to_string()
        } else {
            "Open".to_string()
        },
    ];
    let titles = [
        "Your work",
        "Three things you are good at",
        "Which lamp do you remember, and why?",
        "When can you start?",
    ];
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 18.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(arena, t, "Lamp maker, part time", "Four short parts, in any order.", 20.0),
                ProgressBar(bar_w, done as f32 / 4.0, animated: key(cx.i, 20)),
                for (k, body) in [drop, strengths, area, starts].into_iter().enumerate() {
                    let mark = ui!(arena, t =>
                        Icon(
                            if parts[k] { IconKind::CircleCheck } else { IconKind::CircleDot },
                            size: 15.0,
                            color: if parts[k] { c.success } else { c.text_muted },
                        )
                    );
                    let title = ui!(arena, t =>
                        Text(titles[k], color: c.text, size: 13.5, weight: Medium)
                    );
                    let left = ui!(arena, t =>
                        Row(items_center, gap: 8.0, children: [mark, title])
                    );
                    let note = ui!(arena, t =>
                        Text(&notes[k], color: c.text_muted, size: 12.0, no_wrap)
                    );
                    Column(
                        w_full,
                        gap: 10.0,
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                gap: 12.0,
                                children: [left, note],
                            ),
                            body,
                        ],
                    )
                }
                Button(
                    if done == 4 {
                        "Send application".to_string()
                    } else {
                        format!("{done} of 4 parts done")
                    },
                    full_width: true,
                    disabled: done < 4,
                    on_click: toggle(cx.i, 3),
                ),
            ],
        )
    );
    over_page(arena, cx, 520.0, card)
}
