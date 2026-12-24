//! Account: details that are edited where they stand, and a calm way to leave.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                364,
                "account-details",
                "Details",
                "Account Details, Edited in Place",
            ),
            (BlockCategory::Account, "Details"),
            "Name, email and phone, each opening its own field.",
            "Cancel brings the old text back. Save waits until the text can be right.",
            &["avatar", "text-input", "badge", "button"],
        ),
        details,
    ),
    (
        entry(
            (
                365,
                "account-close",
                "Close Account",
                "Close an Account, with a Way Back",
            ),
            (BlockCategory::Account, "Leaving"),
            "What goes, what stays, and two weeks to change your mind.",
            "The red button waits for the copy of the data and for the typed name.",
            &["text-input", "button", "badge"],
        ),
        close,
    ),
];

/// Label, first value, and what is wrong with a text that cannot be saved.
const DETAILS: [(&str, &str, &str); 3] = [
    ("Full name", "Greta Falk", "A name cannot be empty"),
    ("Email", "greta@harbour.no", "That is not a whole address"),
    ("Phone", "+47 900 11 222", "At least eight digits"),
];

fn details(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Drafts sit in slots 1 to 3, saved texts in 4 to 6.
    let mut draft: Vec<String> = Vec::new();
    let mut saved: Vec<String> = Vec::new();
    for (k, (_, start, _)) in DETAILS.iter().enumerate() {
        draft.push(typed(arena, cx, 1 + k as u64, start));
        saved.push(typed(arena, cx, 4 + k as u64, start));
    }
    // Asked for: 0 to 2 save that line, 3 to 5 put the old text back.
    if let Some(what) = asked(arena, cx.i, 7, 6) {
        let k = what % 3;
        if what < 3 {
            saved[k] = draft[k].trim().to_string();
            arena.set_auto_int(key(cx.i, 8), k as i64 + 1);
        }
        draft[k].clone_from(&saved[k]);
        for slot in [1, 4] {
            arena.set_auto_field_text(key(cx.i, slot + k as u64), &saved[k]);
        }
        arena.set_auto_int(key(cx.i, 0), 0);
    }
    let open = pick(arena, cx.i, 0, 4, 0);
    let last = pick(arena, cx.i, 8, 4, 0);
    let mut kids = vec![
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 14.0,
                children: [
                    Avatar(&saved[0], custom_size: 56.0),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 0.0,
                        children: [
                            heading(arena, t, &saved[0], "With us since March 2021", 20.0),
                        ],
                    ),
                ],
            )
        ),
        rule(arena, t),
    ];
    for (k, (label, _, wrong)) in DETAILS.iter().enumerate() {
        if open != k + 1 {
            let line = ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    children: [
                        two_lines(arena, t, &saved[k], label),
                        if last == k + 1 {
                            Badge("Saved", tone: BadgeTone::Success)
                        }
                        // One line at a time: an open one is saved or left first.
                        if open == 0 {
                            let edit = set(cx.i, 0, k + 1);
                            Button(
                                "Edit",
                                a11y_label: format!("Edit {}", label.to_lowercase()),
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: edit,
                            )
                        }
                    ],
                )
            );
            kids.push(ui!(arena, t => Container(w_full, min_h: 40.0, child: line)));
            continue;
        }
        let text_now = draft[k].trim();
        let good = match k {
            0 => !text_now.is_empty(),
            1 => is_address(text_now),
            _ => text_now.chars().filter(char::is_ascii_digit).count() >= 8,
        };
        let save = set(cx.i, 7, k + 1);
        arena.set_auto_field_submit(key(cx.i, 1 + k as u64), true, good.then(|| save.id()));
        kids.push(ui!(arena, t =>
            Column(
                w_full,
                p: 14.0,
                gap: 12.0,
                rounded: t.radius.md,
                bg: c.elevated.with_alpha(0.6),
                children: [
                    field(cx, 1 + k as u64, label, &draft[k]),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text(
                                if good { "Enter saves it" } else { wrong },
                                color: c.text_muted,
                                size: 12.0,
                            ),
                            Row(
                                items_center,
                                gap: 6.0,
                                children: [
                                    Button(
                                        "Cancel",
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        on_click: set(cx.i, 7, k + 4),
                                    ),
                                    Button(
                                        "Save",
                                        size: ButtonSize::Sm,
                                        disabled: !good,
                                        on_click: save,
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        ));
    }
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
    over_page(arena, cx, 480.0, card)
}

/// Whether `s` looks like a whole email address.
pub(super) fn is_address(s: &str) -> bool {
    s.split_once('@')
        .is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.ends_with('.'))
}

/// The name that has to be typed before the account can go.
const SHOP: &str = "lantern-shop";
const GOES: [(&str, &str, IconKind); 3] = [
    ("214 photos", "Gone after two weeks", IconKind::Image),
    ("Your shop page", "Offline right away", IconKind::Globe),
    (
        "Invoices",
        "Kept for ten years, the law asks for it",
        IconKind::Receipt,
    ),
];

fn close(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 0, false) {
        return finished(
            arena,
            cx,
            (IconKind::Clock, c.warning),
            (
                "Closing in 14 days",
                "Sign in once before then and everything is back as it was.",
            ),
            ("Keep my account", toggle(cx.i, 0)),
        );
    }
    let copied = flag(arena, cx.i, 1, false);
    let name = typed(arena, cx, 2, "");
    let same = name.trim() == SHOP;
    let label = format!("Type {SHOP} to go on");
    let missing = match (copied, same) {
        (false, _) => "Take the copy first",
        (_, false) => "The name does not match yet",
        _ => "You have 14 days to come back",
    };
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 15.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(
                    arena,
                    t,
                    "Close your account",
                    "Take your time. Nothing happens before the last button.",
                    20.0,
                ),
                for (title, sub, icon) in GOES {
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            tile(arena, t, icon, c.text_secondary, 34.0),
                            two_lines(arena, t, title, sub),
                        ],
                    )
                }
                rule(arena, t),
                Container(
                    w_full,
                    min_h: 36.0,
                    child: Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            two_lines(arena, t, "A copy for you", "Photos and texts, 1.2 GB"),
                            if copied {
                                Badge("Downloaded", tone: BadgeTone::Success)
                            } else {
                                Button(
                                    "Download",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    on_click: toggle(cx.i, 1),
                                )
                            }
                        ],
                    ),
                ),
                field(cx, 2, &label, &name).placeholder(SHOP),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text(missing, color: c.text_muted, size: 12.0),
                        Button(
                            "Close account",
                            variant: ButtonVariant::Danger,
                            size: ButtonSize::Sm,
                            disabled: !(copied && same),
                            on_click: toggle(cx.i, 0),
                        ),
                    ],
                ),
            ],
        )
    );
    over_page(arena, cx, 460.0, card)
}
