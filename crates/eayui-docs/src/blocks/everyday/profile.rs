//! Profile: a public page and the devices signed in to an account.

use super::*;
use eayui_components::{SegmentOption, SegmentedControl, Switch, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (318, "profile-maker", "Maker Page", "Maker Profile Page"),
            (BlockCategory::Profile, "Public pages"),
            "Cover, follow button, numbers and tabs for work, notes and about.",
            "Following changes the count right away. The three tabs share the space below the header.",
            &["avatar", "segmented-control", "button"],
        ),
        maker,
    ),
    (
        entry(
            (
                319,
                "profile-signed-in",
                "Signed-in Devices",
                "Signed-in Devices",
            ),
            (BlockCategory::Profile, "Security"),
            "Account safety with a score, two switches and a list of devices to sign out.",
            "The score is worked out from the switches and the number of devices, so each step visibly helps.",
            &["switch", "badge", "button"],
        ),
        devices,
    ),
];

fn maker(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let following = flag(arena, cx.i, 0, false);
    let tab = pick(arena, cx.i, 1, 3, 0);
    let tabs = ["Work", "Notes", "About"]
        .iter()
        .enumerate()
        .map(|(k, l)| SegmentOption::new(l, set(cx.i, 1, k)));
    let kids = vec![
        scenery(arena, 6, 120.0, t.radius.lg),
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 14.0,
                children: [
                    Avatar("Selma Quist", custom_size: 60.0),
                    heading_in_row(arena, t, "Selma Quist", "Paper, ink and one stubborn press"),
                    Button(
                        if following { "Following" } else { "Follow" },
                        variant: if following {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Primary
                        },
                        size: ButtonSize::Sm,
                        leading_icon: if following { IconKind::Check } else { IconKind::Plus },
                        on_click: toggle(cx.i, 0),
                    ),
                ],
            )
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 22.0,
                children: [
                    for (value, label) in [
                        ("48".to_string(), "prints"),
                        (format!("{}", 1_204 + i32::from(following)), "followers"),
                        ("Malmö".to_string(), "studio"),
                    ] {
                        let value = ui!(arena, t =>
                            Text(value, color: c.text, size: 15.0, weight: SemiBold)
                        );
                        let label = ui!(arena, t => Text(label, color: c.text_muted, size: 12.0));
                        Row(items_center, gap: 6.0, children: [value, label])
                    }
                ],
            )
        ),
        ui!(arena, t => Row(child: SegmentedControl(tabs, tab))),
        ui!(arena, t =>
            Column(
                w_full,
                min_h: 136.0,
                child: match tab {
                    0 => Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            for k in 0..if cx.narrow() { 2 } else { 4 } {
                                let name = ["Tide", "Orchard", "Dusk", "Kiln"][k];
                                Column(
                                    grow: 1.0,
                                    basis_0,
                                    min_w: 0.0,
                                    gap: 6.0,
                                    children: [
                                        scenery(arena, k + 4, 110.0, t.radius.md),
                                        Text(name, color: c.text, size: 12.5, weight: Medium),
                                    ],
                                )
                            }
                        ],
                    ),
                    1 => Column(
                        w_full,
                        gap: 10.0,
                        children: [
                            for (title, sub) in [
                                (
                                    "New ink arrived",
                                    "It smells like rain on a hot road. Prints on Friday.",
                                ),
                                ("Open studio", "The door is open this Saturday from eleven."),
                            ] {
                                Column(
                                    w_full,
                                    p: 16.0,
                                    gap: 0.0,
                                    rounded: t.radius.lg,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [
                                        Row(
                                            w_full,
                                            items_center,
                                            gap: 0.0,
                                            children: [
                                                two_lines(arena, t, title, sub),
                                            ],
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                    _ => Text(
                        "Selma prints small runs by hand on a press from 1931. Most of the pictures begin as a walk, and all of them end with blue fingers.",
                        color: c.text_secondary,
                        size: 14.0,
                    ),
                },
            )
        ),
    ];
    page(arena, cx, kids)
}

/// [`heading`] that fills the space left in a row.
fn heading_in_row(arena: &mut UiArena, t: &EayTheme, title: &str, sub: &str) -> NodeId {
    ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 0.0,
            children: [heading(arena, t, title, sub, 20.0)],
        )
    )
}

const DEVICES: [(&str, &str, IconKind); 3] = [
    ("Studio laptop", "This device · Malmö", IconKind::Laptop),
    ("Phone", "2 h ago · Malmö", IconKind::Smartphone),
    ("Library computer", "9 days ago · Lund", IconKind::Globe),
];

fn devices(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let two_step = flag(arena, cx.i, 0, false);
    let alerts = flag(arena, cx.i, 1, true);
    let out: Vec<bool> = (0..DEVICES.len())
        .map(|k| k > 0 && flag(arena, cx.i, 3 + k as u64, false))
        .collect();
    let old_gone = out[2];
    let score = 40 + 25 * u32::from(two_step) + 20 * u32::from(alerts) + 15 * u32::from(old_gone);
    let (word, tone) = match score {
        100 => ("Excellent", c.success),
        75.. => ("Good", c.success),
        _ => ("Could be better", c.warning),
    };
    let fill = arena.animate_spring(key(cx.i, 20), score as f32 / 100.0);
    let left = vec![
        heading(
            arena,
            t,
            "Account safety",
            "Three small things make a big difference.",
            20.0,
        ),
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 12.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Text(
                                        format!("{score}"),
                                        color: c.text,
                                        size: 34.0,
                                        weight: SemiBold,
                                    ),
                                    Text("of 100", color: c.text_muted, size: 12.0),
                                ],
                            ),
                            Text(word, color: tone, size: 13.0, weight: Medium),
                        ],
                    ),
                    Row(
                        w_full,
                        h: 8.0,
                        rounded: 4.0,
                        bg: c.elevated,
                        children: [
                            Row(
                                grow: fill,
                                basis_0,
                                child: Container(w_full, h: 8.0, rounded: 4.0, bg: tone),
                            ),
                            Container(grow: (1.0 - score as f32 / 100.0).max(0.0), basis_0),
                        ],
                    ),
                ],
            )
        ),
        ui!(arena, t =>
            Switch(
                "Two-step sign-in",
                two_step,
                description: "Ask for a code on new devices",
                card: true,
                full_width: true,
                on_click: toggle(cx.i, 0),
            )
        ),
        ui!(arena, t =>
            Switch(
                "Sign-in letters",
                alerts,
                description: "Write to me when a new device signs in",
                card: true,
                full_width: true,
                on_click: toggle(cx.i, 1),
            )
        ),
    ];
    let mut right = vec![ui!(arena, t =>
        Text("Signed in on", color: c.text_muted, size: 12.0, weight: Medium)
    )];
    for (k, (name, sub, icon)) in DEVICES.iter().enumerate() {
        right.push(ui!(arena, t =>
            Container(
                w_full,
                opacity: if out[k] { 0.55 } else { 1.0 },
                child: Column(
                    w_full,
                    p: 16.0,
                    gap: 0.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [
                        Row(
                            w_full,
                            items_center,
                            gap: 12.0,
                            children: [
                                tile(arena, t, *icon, c.text_secondary, 36.0),
                                two_lines(arena, t, name, if out[k] { "Signed out" } else { sub }),
                                if k == 0 {
                                    Badge("Here", tone: BadgeTone::Success)
                                } else {
                                    Button(
                                        if out[k] { "Undo" } else { "Sign out" },
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Xs,
                                        on_click: toggle(cx.i, 3 + k as u64),
                                    )
                                }
                            ],
                        ),
                    ],
                ),
            )
        ));
    }
    let kids = vec![split(arena, cx, (left, 1.0), (right, 1.0))];
    page(arena, cx, kids)
}
