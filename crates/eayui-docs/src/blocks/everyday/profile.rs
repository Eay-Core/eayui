//! Profile: a public page and the devices signed in to an account.

use super::*;
use eayui_components::{SegmentOption, SegmentedControl, Switch};

pub(super) const FAMILY: Family = Family {
    blocks: &[
        (
            entry(
                (318, "profile-maker", "Maker Page", "Maker Profile Page"),
                BlockCategory::Profile,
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
                BlockCategory::Profile,
                "Account safety with a score, two switches and a list of devices to sign out.",
                "The score is worked out from the switches and the number of devices, so each step visibly helps.",
                &["switch", "badge", "button"],
            ),
            devices,
        ),
    ],
    ui: r#"use eayui_components::{Avatar, Button, SegmentedControl, ui};

let profile = ui!(arena, theme => Column(w_full, gap: 16.0, p: 24.0, children: [
    cover_art,
    Row(items_center, gap: 14.0, children: [
        Avatar("Selma Quist", custom_size: 64.0),
        Column(grow: 1.0, gap: 2.0, children: [Text("Selma Quist", size: 20.0, weight: SemiBold), Text("Paper and ink")]),
        Button(follow_label, on_click: Msg::Follow),
    ]),
    SegmentedControl(tabs, tab),
    tab_body,
]));"#,
    builder: r#"let score = 40 + 25 * two_step as u32 + 20 * alerts as u32 + 15 * (devices.len() < 3) as u32;
let bar = ProgressBar::new(width, score as f32 / 100.0)
    .animated(KEY_SCORE)
    .build(arena, theme);"#,
};

fn maker(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let following = flag(arena, cx.i, 0, false);
    let tab = pick(arena, cx.i, 1, 3, 0);
    let follow = Button::new(if following { "Following" } else { "Follow" })
        .variant(if following {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Primary
        })
        .size(ButtonSize::Sm)
        .leading_icon(if following {
            IconKind::Check
        } else {
            IconKind::Plus
        })
        .on_click(toggle(cx.i, 0))
        .build(arena, t);
    let head = vec![
        face(arena, t, "Selma Quist", 60.0),
        heading_in_row(arena, t, "Selma Quist", "Paper, ink and one stubborn press"),
        follow,
    ];
    let mut numbers = Vec::new();
    for (value, label) in [
        ("48".to_string(), "prints"),
        (format!("{}", 1_204 + i32::from(following)), "followers"),
        ("Malmö".to_string(), "studio"),
    ] {
        let value = text_semibold(arena, value, c.text, 15.0);
        let label = muted(arena, t, label);
        numbers.push(group(arena, 6.0, vec![value, label]));
    }
    let tabs = ["Work", "Notes", "About"]
        .iter()
        .enumerate()
        .map(|(k, l)| SegmentOption::new(l, set(cx.i, 1, k)));
    let tabs = SegmentedControl::new(tabs, tab).build(arena, t);
    let body = match tab {
        0 => {
            let cards = (0..if cx.narrow() { 2 } else { 4 })
                .map(|k| {
                    let art = scenery(arena, k + 4, 110.0, t.radius.md);
                    let name = ["Tide", "Orchard", "Dusk", "Kiln"][k];
                    let label = text_medium(arena, name, c.text, 12.5);
                    column(arena, 1.0, 6.0, vec![art, label])
                })
                .collect();
            row(arena, 12.0, cards)
        }
        1 => {
            let mut lines = Vec::new();
            for (title, sub) in [
                (
                    "New ink arrived",
                    "It smells like rain on a hot road. Prints on Friday.",
                ),
                ("Open studio", "The door is open this Saturday from eleven."),
            ] {
                let line = two_lines(arena, t, title, sub);
                let line = row(arena, 0.0, vec![line]);
                lines.push(panel(arena, t, 0.0, vec![line]));
            }
            div().col().w_full().gap(10.0).children(lines).build(arena)
        }
        _ => text(
            arena,
            "Selma prints small runs by hand on a press from 1931. Most of the pictures begin as a walk, and all of them end with blue fingers.",
            c.text_secondary,
            14.0,
        ),
    };
    let kids = vec![
        scenery(arena, 6, 120.0, t.radius.lg),
        row(arena, 14.0, head),
        wrapped(arena, 22.0, numbers),
        div().row().child(tabs).build(arena),
        div().col().w_full().min_h(136.0).child(body).build(arena),
    ];
    page(arena, cx, kids)
}

/// [`heading`] that fills the space left in a row.
fn heading_in_row(arena: &mut UiArena, t: &EayTheme, title: &str, sub: &str) -> NodeId {
    let kids = vec![heading(arena, t, title, sub, 20.0)];
    column(arena, 1.0, 0.0, kids)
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
    let value = text_semibold(arena, format!("{score}"), c.text, 34.0);
    let of = muted(arena, t, "of 100");
    let word = text_medium(arena, word, tone, 13.0);
    let fill = arena.animate_spring(key(cx.i, 20), score as f32 / 100.0);
    let bar = div().w_full().h(8.0).rounded(4.0).bg(tone).build(arena);
    let fill = div().row().grow(fill).basis_0().child(bar).build(arena);
    let rest = div().grow((1.0 - score as f32 / 100.0).max(0.0)).basis_0();
    let rest = rest.build(arena);
    let track = div()
        .row()
        .w_full()
        .h(8.0)
        .rounded(4.0)
        .bg(c.elevated)
        .children([fill, rest])
        .build(arena);
    let numbers = group(arena, 8.0, vec![value, of]);
    let score_card = vec![spread(arena, vec![numbers, word]), track];
    let left = vec![
        heading(
            arena,
            t,
            "Account safety",
            "Three small things make a big difference.",
            20.0,
        ),
        panel(arena, t, 12.0, score_card),
        Switch::new("Two-step sign-in", two_step)
            .description("Ask for a code on new devices")
            .card(true)
            .full_width(true)
            .on_click(toggle(cx.i, 0))
            .build(arena, t),
        Switch::new("Sign-in letters", alerts)
            .description("Write to me when a new device signs in")
            .card(true)
            .full_width(true)
            .on_click(toggle(cx.i, 1))
            .build(arena, t),
    ];
    let mut right = vec![text_medium(arena, "Signed in on", c.text_muted, 12.0)];
    for (k, (name, sub, icon)) in DEVICES.iter().enumerate() {
        let mut line = vec![
            tile(arena, t, *icon, c.text_secondary, 36.0),
            two_lines(arena, t, name, if out[k] { "Signed out" } else { sub }),
        ];
        line.push(if k == 0 {
            badge(arena, t, "Here", BadgeTone::Success)
        } else {
            Button::new(if out[k] { "Undo" } else { "Sign out" })
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .on_click(toggle(cx.i, 3 + k as u64))
                .build(arena, t)
        });
        let line = row(arena, 12.0, line);
        let card = panel(arena, t, 0.0, vec![line]);
        right.push(
            div()
                .w_full()
                .opacity(if out[k] { 0.55 } else { 1.0 })
                .child(card)
                .build(arena),
        );
    }
    let kids = vec![split(arena, cx, (left, 1.0), (right, 1.0))];
    page(arena, cx, kids)
}
