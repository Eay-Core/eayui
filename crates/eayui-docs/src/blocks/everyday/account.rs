//! Account: details that are edited where they stand, and a calm way to leave.

use super::*;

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

    let who = face(arena, t, &saved[0], 56.0);
    let name = heading(arena, t, &saved[0], "With us since March 2021", 20.0);
    let name = column(arena, 1.0, 0.0, vec![name]);
    let mut kids = vec![row(arena, 14.0, vec![who, name]), rule(arena, t)];
    for (k, (label, _, wrong)) in DETAILS.iter().enumerate() {
        if open != k + 1 {
            let words = two_lines(arena, t, &saved[k], label);
            let mut line = vec![words];
            if last == k + 1 {
                line.push(badge(arena, t, "Saved", BadgeTone::Success));
            }
            // One line at a time: an open one is saved or left first.
            if open == 0 {
                let edit = set(cx.i, 0, k + 1);
                line.push(
                    Button::new("Edit")
                        .a11y_label(format!("Edit {}", label.to_lowercase()))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(edit)
                        .build(arena, t),
                );
            }
            let line = row(arena, 10.0, line);
            kids.push(div().w_full().min_h(40.0).child(line).build(arena));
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
        let input = field(cx, 1 + k as u64, label, &draft[k]).build(arena, t);
        let note = muted(arena, t, if good { "Enter saves it" } else { wrong });
        let back = button(
            arena,
            t,
            "Cancel",
            ButtonVariant::Ghost,
            set(cx.i, 7, k + 4),
        );
        let save = Button::new("Save")
            .size(ButtonSize::Sm)
            .disabled(!good)
            .on_click(save)
            .build(arena, t);
        let acts = group(arena, 6.0, vec![back, save]);
        let foot = spread(arena, vec![note, acts]);
        kids.push(
            div()
                .col()
                .w_full()
                .p(14.0)
                .gap(12.0)
                .rounded(t.radius.md)
                .bg(c.elevated.with_alpha(0.6))
                .children([input, foot])
                .build(arena),
        );
    }
    let card = panel(arena, t, 14.0, kids);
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

    let mut kids = vec![heading(
        arena,
        t,
        "Close your account",
        "Take your time. Nothing happens before the last button.",
        20.0,
    )];
    for (title, sub, icon) in GOES {
        let icon = tile(arena, t, icon, c.text_secondary, 34.0);
        let words = two_lines(arena, t, title, sub);
        kids.push(row(arena, 12.0, vec![icon, words]));
    }
    kids.push(rule(arena, t));
    let words = two_lines(arena, t, "A copy for you", "Photos and texts, 1.2 GB");
    let copy = if copied {
        badge(arena, t, "Downloaded", BadgeTone::Success)
    } else {
        button(
            arena,
            t,
            "Download",
            ButtonVariant::Outline,
            toggle(cx.i, 1),
        )
    };
    let copy = row(arena, 12.0, vec![words, copy]);
    kids.push(div().w_full().min_h(36.0).child(copy).build(arena));
    let label = format!("Type {SHOP} to go on");
    kids.push(
        field(cx, 2, &label, &name)
            .placeholder(SHOP)
            .build(arena, t),
    );
    let missing = match (copied, same) {
        (false, _) => "Take the copy first",
        (_, false) => "The name does not match yet",
        _ => "You have 14 days to come back",
    };
    let missing = muted(arena, t, missing);
    let go = Button::new("Close account")
        .variant(ButtonVariant::Danger)
        .size(ButtonSize::Sm)
        .disabled(!(copied && same))
        .on_click(toggle(cx.i, 0))
        .build(arena, t);
    kids.push(spread(arena, vec![missing, go]));
    let card = panel(arena, t, 15.0, kids);
    over_page(arena, cx, 460.0, card)
}
