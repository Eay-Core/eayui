//! Articles: a journal front page and a reading view.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                300,
                "articles-journal",
                "Journal Front",
                "Journal Front Page",
            ),
            (BlockCategory::Articles, "Fronts and lists"),
            "Lead story with artwork, topic filters and a list of short reads.",
            "The lead story follows the chosen topic, and the list below shows what else matches. Save marks stay with each story while you filter.",
            &["badge", "button", "avatar"],
        ),
        journal,
    ),
    (
        entry(
            (
                301,
                "articles-reader",
                "Reading View",
                "Article Reading View",
            ),
            (BlockCategory::Articles, "Reading views"),
            "Long-form page with a text size control, a contents list and an author card.",
            "Contents and text size are ordinary state, so the same page works as a help centre, a changelog post or an essay.",
            &["segmented-control", "avatar", "separator"],
        ),
        reader,
    ),
];

const TOPICS: [&str; 4] = ["Everything", "Craft", "Travel", "Kitchen"];

/// `(topic, title, summary, author, minutes)`.
const STORIES: [(usize, &str, &str, &str, u8); 6] = [
    (
        2,
        "Three days along the salt road",
        "A slow walk between fishing villages, with stops for tea, tide tables and a borrowed map.",
        "Mira Halden",
        9,
    ),
    (
        1,
        "How a bell founder tunes by ear",
        "The last adjustment takes four strokes of a file and most of an afternoon.",
        "Tobias Wren",
        6,
    ),
    (
        3,
        "Bread for people in a hurry",
        "One bowl, no kneading, and a crust that still crackles on the second day.",
        "Anjali Rao",
        4,
    ),
    (
        1,
        "Repairing a chair you did not make",
        "Old joints tell you what the maker was thinking, if you take them apart kindly.",
        "Ines Fournier",
        7,
    ),
    (
        2,
        "Night train, window seat",
        "What you notice when the lights go down somewhere past the border.",
        "Mira Halden",
        5,
    ),
    (
        3,
        "A pantry that survives winter",
        "Eleven jars, two shelves and one rule about labels.",
        "Anjali Rao",
        8,
    ),
];

fn journal(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let topic = pick(arena, cx.i, 0, TOPICS.len(), 0);
    let mut found = (0..STORIES.len()).filter(|&k| topic == 0 || STORIES[k].0 == topic);
    let lead = found.next().unwrap_or(0);
    let rest: Vec<usize> = found.take(4).collect();

    let (kind, title, summary, author, minutes) = STORIES[lead];
    let left = vec![
        scenery(
            arena,
            lead,
            if cx.narrow() { 170.0 } else { 236.0 },
            t.radius.lg,
        ),
        ui!(arena, t => Badge(TOPICS[kind], tone: BadgeTone::Accent)),
        ui!(arena, t => Text(title, color: c.text, size: 22.0, weight: SemiBold)),
        ui!(arena, t => Text(summary, color: c.text_secondary, size: 13.5)),
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    Avatar(author, custom_size: 26.0),
                    two_lines(arena, t, author, &format!("{minutes} min read")),
                    save(arena, cx, lead),
                ],
            )
        ),
    ];
    let mut right = vec![ui!(arena, t =>
        Text("More to read", color: c.text_muted, size: 12.0, weight: Medium)
    )];
    for k in rest {
        let (_, title, _, author, minutes) = STORIES[k];
        right.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Container(
                        w: 72.0,
                        shrink_0,
                        child: scenery(arena, k, 54.0, t.radius.md),
                    ),
                    two_lines(arena, t, title, &format!("{author} · {minutes} min")),
                    save(arena, cx, k),
                ],
            )
        ));
        right.push(rule(arena, t));
    }
    let kids = vec![
        heading(
            arena,
            t,
            "Field Notes",
            "Stories about making, moving and eating well. New on Thursdays.",
            26.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    for k in 0..TOPICS.len() {
                        chip(arena, t, TOPICS[k], topic == k, set(cx.i, 0, k))
                    }
                ],
            )
        ),
        split(arena, cx, (left, 1.25), (right, 1.0)),
    ];
    page(arena, cx, kids)
}

/// Bookmark toggle of story `k`.
fn save(arena: &mut UiArena, cx: &Cx, k: usize) -> NodeId {
    let on = flag(arena, cx.i, 8 + k as u64, k == 1);
    ui!(arena, cx.t =>
        Button(
            if on { "Saved" } else { "Save" },
            variant: if on { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
            size: ButtonSize::Xs,
            leading_icon: IconKind::Bookmark,
            on_click: toggle(cx.i, 8 + k as u64),
        )
    )
}

const PARTS: [(&str, &str); 3] = [
    (
        "The first cut",
        "Every bell leaves the mould a little sharp. That is on purpose: metal can be taken away, never put back. The founder strikes it once with a wooden mallet and listens for the note under the note.",
    ),
    (
        "Listening, not measuring",
        "There is a tuner on the bench, and it is used at the very end to confirm what has already been decided. Two bells with the same reading can still quarrel when they ring together.",
    ),
    (
        "Four strokes",
        "The final change is made inside the rim. Four strokes, a wipe with a cloth, and another strike. On a good day the room goes quiet at the same moment the bell does.",
    ),
];

fn reader(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let size = pick(arena, cx.i, 0, 3, 1);
    let part = pick(arena, cx.i, 1, PARTS.len(), 0);
    let body = [13.5, 15.0, 17.5][size];
    let left = vec![
        ui!(arena, t =>
            Column(
                gap: 4.0,
                children: [
                    Text("In this story", color: c.text_muted, size: 12.0, weight: Medium),
                    for (k, (name, _)) in PARTS.iter().enumerate() {
                        super::super::navbar::link(arena, t, name, part == k, set(cx.i, 1, k))
                    }
                ],
            )
        ),
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 10.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            Avatar("Tobias Wren", custom_size: 34.0),
                            two_lines(arena, t, "Tobias Wren", "Writes about tools and sound"),
                        ],
                    ),
                ],
            )
        ),
        ui!(arena, t => Text("Text size", color: c.text_muted, size: 12.0)),
        ui!(arena, t =>
            Row(
                child: eayui_components::SegmentedControl::new(
                    ["Small", "Normal", "Large"]
                        .iter()
                        .enumerate()
                        .map(|(k, l)| eayui_components::SegmentOption::new(l, set(cx.i, 0, k))),
                    size,
                )
                .size(eayui_components::SegmentedSize::Sm),
            )
        ),
    ];

    let mut right = vec![
        ui!(arena, t => Badge("Craft", tone: BadgeTone::Accent)),
        ui!(arena, t =>
            Text(
                "How a bell founder tunes by ear",
                color: c.text,
                size: body + 11.0,
                weight: SemiBold,
            )
        ),
        scenery(arena, 4, 150.0, t.radius.lg),
    ];
    for (k, (name, copy)) in PARTS.iter().enumerate() {
        let on = part == k;
        let ink = if on { c.text } else { c.text_secondary };
        right.push(ui!(arena, t => Text(*name, color: c.text, size: body + 2.0, weight: SemiBold)));
        right.push(ui!(arena, t => Text(*copy, color: ink, size: body)));
    }
    let kids = vec![split(arena, cx, (left, 0.5), (right, 1.2))];
    page(arena, cx, kids)
}
