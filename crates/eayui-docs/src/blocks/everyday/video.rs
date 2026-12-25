//! Video: a film with chapters, and a course with a place to go on.

use super::carousel::clock;
use super::chat::round;
use super::music::{line, play_button, time};
use super::*;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (401, "video-chapters", "Chapters", "Film with Chapters"),
            (BlockCategory::Video, "Players"),
            "One film, four chapters, and a line under the picture that follows.",
            "A chapter starts where you tap it. Each has a bar of its own, so you see how far into it you are.",
            &["button", "icon"],
        ),
        chapters,
    ),
    (
        entry(
            (
                402,
                "video-course",
                "Course",
                "Course That Knows Where You Were",
            ),
            (BlockCategory::Video, "Lessons"),
            "Six lessons with marks for the ones you have seen.",
            "The big button always opens the first lesson without a mark. Marks can be taken back, and the bar follows.",
            &["badge", "button", "checkbox"],
        ),
        course,
    ),
];

const FILM: f32 = 48.0;
/// `(start in seconds, title, what is said, picture)`.
const PARTS: [(f32, &str, &str, usize); 4] = [
    (
        0.0,
        "Sand",
        "Three kinds of sand, and only one of them is any good.",
        4,
    ),
    (
        10.0,
        "Fire",
        "At eleven hundred degrees you stop looking at the clock.",
        7,
    ),
    (24.0, "Breath", "Slow, and never all of it.", 2),
    (
        36.0,
        "Light",
        "The first evening is always a little too bright.",
        0,
    ),
];

fn chapters(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if let Some(k) = asked(arena, cx.i, 3, PARTS.len()) {
        arena.set_auto_f32(key(cx.i, 1), PARTS[k].0);
    }
    let at = clock(arena, cx, 0, FILM);
    let now = PARTS.iter().rposition(|p| p.0 <= at).unwrap_or(0);
    let white = Rgba::hex(0xFFFFFF);
    let high = if cx.narrow() { 200.0 } else { 300.0 };

    let picture = ui!(arena, t =>
        Column(
            w_full,
            h: high,
            rounded: t.radius.lg,
            clip,
            children: [
                scenery(arena, PARTS[now].3, high, t.radius.lg),
                Column(
                    absolute,
                    inset: (None, Some(0.0), Some(0.0), Some(0.0)),
                    p: 14.0,
                    gap: 10.0,
                    bg: Rgba::hex(0x000000).with_alpha(0.55),
                    children: [
                        Text(PARTS[now].2, color: white, size: 14.0, weight: Medium),
                        Row(
                            w_full,
                            items_center,
                            gap: 10.0,
                            children: [
                                play_button(arena, cx, 0),
                                Row(grow: 1.0, basis_0, min_w: 0.0, child: line(arena, t, at / FILM)),
                                Text(
                                    format!("{} of {}", time(at), time(FILM)),
                                    color: white,
                                    size: 11.0,
                                    family: Mono,
                                    no_wrap,
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    let mut list = vec![];
    for (k, (from, title, ..)) in PARTS.iter().enumerate() {
        let to = PARTS.get(k + 1).map_or(FILM, |p| p.0);
        let seen = ((at - from) / (to - from)).clamp(0.0, 1.0);
        let words = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                gap: 8.0,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        gap: 10.0,
                        children: [
                            Text(*title, color: c.text, size: 13.5, weight: Medium),
                            Text(time(*from), color: c.text_muted, size: 11.5, family: Mono),
                        ],
                    ),
                    line(arena, t, seen),
                ],
            )
        );
        let act = super::super::navbar::ask(cx.i, 3, k);
        list.push(choice(arena, t, (title, k == now), vec![words], act));
    }
    let kids = vec![
        heading(
            arena,
            t,
            "How a glass lamp is made",
            "Forty-eight seconds in the workshop in Bergen.",
            24.0,
        ),
        split(arena, cx, (vec![picture], 1.7), (list, 1.0)),
    ];
    page(arena, cx, kids)
}

const LESSONS: [(&str, &str); 6] = [
    ("What you need", "4 min"),
    ("Cutting the bottle", "11 min"),
    ("Edges that do not cut you", "7 min"),
    ("The holder and the cable", "14 min"),
    ("First light", "5 min"),
    ("When it flickers", "8 min"),
];

fn course(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let seen: Vec<bool> = (0..LESSONS.len())
        .map(|k| flag(arena, cx.i, 8 + k as u64, k < 2))
        .collect();
    let done = seen.iter().filter(|s| **s).count();
    let next = seen.iter().position(|s| !s);
    let part = arena.animate_spring(key(cx.i, 7), done as f32 / LESSONS.len() as f32);

    let mut left = vec![scenery(arena, next.unwrap_or(5) + 1, 210.0, t.radius.lg)];
    match next {
        Some(k) => {
            left.push(heading(
                arena,
                t,
                LESSONS[k].0,
                &format!("Lesson {} of {}, {}", k + 1, LESSONS.len(), LESSONS[k].1),
                20.0,
            ));
            left.push(ui!(arena, t =>
                Row(
                    child: Button(
                        "I have seen it",
                        leading_icon: IconKind::Check,
                        on_click: toggle(cx.i, 8 + k as u64),
                    ),
                )
            ));
        }
        None => left.push(heading(
            arena,
            t,
            "Your lamp is on",
            "All six lessons are done. Send us a picture of it.",
            20.0,
        )),
    }

    let mut right = vec![
        ui!(arena, t =>
            Text(
                format!("{done} of {} lessons", LESSONS.len()),
                color: c.text,
                size: 15.0,
                weight: SemiBold,
            )
        ),
        line(arena, t, part.clamp(0.0, 1.0)),
    ];
    for (k, (title, long)) in LESSONS.iter().enumerate() {
        let look = if seen[k] {
            (c.on_accent, c.accent)
        } else {
            (c.text_muted, c.elevated)
        };
        let label = if seen[k] {
            format!("Not seen yet: {title}")
        } else {
            format!("Seen: {title}")
        };
        let icon = if seen[k] {
            IconKind::Check
        } else {
            IconKind::Play
        };
        right.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    round(arena, t, (icon, &label), look, toggle(cx.i, 8 + k as u64)),
                    two_lines(arena, t, title, long),
                    if next == Some(k) {
                        Badge("Next", tone: BadgeTone::Accent)
                    }
                ],
            )
        ));
    }
    let right = card(arena, cx, right);
    let title = heading(
        arena,
        t,
        "A lamp from a bottle",
        "Forty-nine minutes in all.",
        24.0,
    );
    let body = split(arena, cx, (left, 1.2), (vec![right], 1.0));
    page(arena, cx, vec![title, body])
}
