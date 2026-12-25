//! Release notes: a filtered stream and a page for one version.

use super::*;
use eayui_components::{Checkbox, SegmentOption, SegmentedControl, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (320, "releases-stream", "Release Stream", "Release Stream"),
            (BlockCategory::ReleaseNotes, "Release feeds"),
            "Versions on a rail with filters for new, better and fixed.",
            "Filters hide single lines, and a version disappears once none of its lines match.",
            &["badge"],
        ),
        stream,
    ),
    (
        entry(
            (321, "releases-upgrade", "Upgrade Guide", "Upgrade Guide"),
            (BlockCategory::ReleaseNotes, "Upgrade guides"),
            "Pick a version and tick off what has to change before you move.",
            "The checklist belongs to the chosen version, and the button unlocks when every step is done.",
            &["segmented-control", "checkbox", "button"],
        ),
        upgrade,
    ),
];

const KINDS: [(&str, BadgeTone); 3] = [
    ("New", BadgeTone::Accent),
    ("Better", BadgeTone::Info),
    ("Fixed", BadgeTone::Success),
];

/// `(version, date, headline, [(kind, line)])`.
type Release = (
    &'static str,
    &'static str,
    &'static str,
    &'static [(usize, &'static str)],
);

const RELEASES: [Release; 3] = [
    (
        "4.2",
        "12 Dec",
        "Recipes you can share",
        &[
            (0, "Send a recipe as a link, with or without your notes."),
            (1, "Shopping lists group things by aisle."),
            (2, "Timers keep counting when the screen locks."),
        ],
    ),
    (
        "4.1",
        "21 Nov",
        "A calmer cooking mode",
        &[
            (1, "Steps are larger and stay on one line each."),
            (2, "Fractions no longer turn into decimals."),
        ],
    ),
    (
        "4.0",
        "30 Oct",
        "Your whole kitchen, offline",
        &[
            (0, "Every saved recipe opens without a connection."),
            (0, "Scan a handwritten card into a recipe."),
            (2, "Metric and cup sizes agree with each other."),
        ],
    ),
];

fn stream(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let shown: Vec<bool> = (0..KINDS.len())
        .map(|k| flag(arena, cx.i, k as u64, true))
        .collect();
    let mut kids = vec![
        heading(
            arena,
            t,
            "What changed",
            "Larder, the recipe box that remembers.",
            24.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    for k in 0..KINDS.len() {
                        chip(arena, t, KINDS[k].0, shown[k], toggle(cx.i, k as u64))
                    }
                ],
            )
        ),
    ];
    for (version, date, headline, lines) in RELEASES {
        let mut body = vec![ui!(arena, t =>
            Text(headline, color: c.text, size: 16.0, weight: SemiBold)
        )];
        for (kind, line) in lines.iter().filter(|(kind, _)| shown[*kind]) {
            let (label, tone) = KINDS[*kind];
            body.push(ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        Row(w: 62.0, shrink_0, child: Badge(label, tone: tone)),
                        Column(
                            grow: 1.0,
                            basis_0,
                            min_w: 0.0,
                            gap: 0.0,
                            children: [
                                Text(*line, color: c.text_secondary, size: 13.5),
                            ],
                        ),
                    ],
                )
            ));
        }
        if body.len() == 1 {
            continue;
        }
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_stretch,
                gap: 12.0,
                children: [
                    Column(
                        w: 56.0,
                        shrink_0,
                        gap: 2.0,
                        children: [
                            Text(version, color: c.text, size: 15.0, weight: SemiBold),
                            Text(date, color: c.text_muted, size: 12.0),
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 10.0,
                        pl: 18.0,
                        pb: 8.0,
                        border_sides: eayui_core::BorderSides::only(0.0, 0.0, 0.0, 2.0, c.border),
                        children: [..body],
                    ),
                ],
            )
        ));
    }
    if shown.iter().all(|s| !s) {
        kids.push(ui!(arena, t =>
            Text("Turn on a filter to see changes.", color: c.text_muted, size: 12.0)
        ));
    }
    page(arena, cx, kids)
}

/// `(version, note, steps)`.
type Upgrade = (
    &'static str,
    &'static str,
    [(&'static str, &'static str); 3],
);

const UPGRADES: [Upgrade; 2] = [
    (
        "4.x",
        "Small step. About five minutes.",
        [
            ("Back up your recipe box", "Settings, then Export"),
            ("Update every device", "Older ones can read but not write"),
            (
                "Open the app once online",
                "It fetches pictures for offline use",
            ),
        ],
    ),
    (
        "5 beta",
        "Bigger step. Try it on a copy first.",
        [
            (
                "Make a copy of your box",
                "The beta changes how it is stored",
            ),
            (
                "Remove old plug-ins",
                "They stop the new search from starting",
            ),
            ("Join the beta letter", "Known problems arrive there first"),
        ],
    ),
];

fn upgrade(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let at = pick(arena, cx.i, 0, UPGRADES.len(), 0);
    let (version, note, steps) = UPGRADES[at];
    let tabs = UPGRADES
        .iter()
        .enumerate()
        .map(|(k, u)| SegmentOption::new(u.0, set(cx.i, 0, k)));
    let mut left = 0;
    let mut kids = vec![
        heading(arena, t, &format!("Move to Larder {version}"), note, 20.0),
        ui!(arena, t => Row(child: SegmentedControl(tabs, at))),
    ];
    for (k, (title, sub)) in steps.iter().enumerate() {
        let slot = (4 + at * 4 + k) as u64;
        let on = flag(arena, cx.i, slot, k == 0);
        left += usize::from(!on);
        kids.push(ui!(arena, t =>
            Checkbox::from_bool(on)
                .label(*title)
                .description(*sub)
                .card(true)
                .full_width(true)
                .on_click(toggle(cx.i, slot))
        ));
    }
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            p: 12.0,
            rounded: t.radius.md,
            bg: c.elevated,
            child: Text(
                format!("larder upgrade --to {}", version.replace(' ', "-")),
                color: c.text,
                size: 12.5,
                family: Mono,
            ),
        )
    ));
    let label = match left {
        0 => "Ready to upgrade".to_string(),
        1 => "One step left".to_string(),
        n => format!("{n} steps left"),
    };
    kids.push(ui!(arena, t => Button(label, full_width: true, disabled: left > 0)));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 500.0, card)
}
