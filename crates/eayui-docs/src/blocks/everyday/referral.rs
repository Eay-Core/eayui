//! Referral: a link to share, and what it brings.

use super::*;
use eayui_components::{CopyButton, Slider};
use eayui_core::auto_drag_action;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                399,
                "referral-invite",
                "Invite",
                "Invite Friends by Mail or Link",
            ),
            (BlockCategory::Referral, "Inviting"),
            "A link to copy, a field for addresses, and who has come so far.",
            "An address is taken once, and only when it is whole. Friends who have ordered count for the next reward, invited ones do not.",
            &["text-input", "copy-button", "avatar"],
        ),
        invite,
    ),
    (
        entry(
            (
                400,
                "referral-rewards",
                "Rewards",
                "What Your Friends Bring You",
            ),
            (BlockCategory::Referral, "Rewards"),
            "Drag the number of friends and see which rewards open.",
            "The rewards stand on the same line as the slider, so the next one is always in sight.",
            &["slider", "badge"],
        ),
        rewards,
    ),
];

const LINK: &str = "lantern.shop/with/nora";
const CAME: [(&str, &str, bool); 3] = [
    ("Tomas Reyes", "Ordered in April", true),
    ("Aiko Sato", "Ordered last week", true),
    ("Ella Quist", "Has the link", false),
];
/// Friends you can add in the demo.
const MOST: usize = 3;

fn invite(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let copied = flag(arena, cx.i, 0, false);
    let mut draft = typed(arena, cx, 1, "");
    let mut sent = pick(arena, cx.i, 2, MOST + 1, 0);
    let mut mails: Vec<String> = (0..MOST)
        .map(|k| typed(arena, cx, 4 + k as u64, ""))
        .collect();
    mails.truncate(sent);
    let mut ready = is_mail(&draft) && sent < MOST && !mails.iter().any(|m| m == draft.trim());
    if asked(arena, cx.i, 3, 1).is_some() && ready {
        arena.set_auto_field_text(key(cx.i, 4 + sent as u64), draft.trim());
        arena.set_auto_field_text(key(cx.i, 1), "");
        mails.push(draft.trim().to_string());
        draft.clear();
        ready = false;
        sent += 1;
        super::super::navbar::put(arena, cx.i, 2, sent);
    }

    let link = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 8.0,
            pl: 12.0,
            pr: 6.0,
            py: 6.0,
            rounded: t.radius.md,
            bg: c.elevated,
            border: (1.0, c.border),
            children: [
                Row(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    clip,
                    child: Text(LINK, color: c.text, size: 13.0, family: Mono, no_wrap),
                ),
                CopyButton("Copy", toggle(cx.i, 0), copied: copied),
            ],
        )
    );
    let input = TextInput::new(&draft)
        .field_id(key(cx.i, 1))
        .placeholder("friend@example.com")
        .build(arena, t);
    let mut send = Button::new("Invite").disabled(!ready);
    if ready {
        send = send.on_click(super::super::navbar::ask(cx.i, 3, 0));
    }
    let send = send.build(arena, t);
    let left = vec![
        heading(
            arena,
            t,
            "Ten for you, ten for them",
            "When a friend orders a first lamp, you both get €10.",
            24.0,
        ),
        link,
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 8.0,
                children: [Column(grow: 1.0, basis_0, min_w: 0.0, child: input), send],
            )
        ),
        ui!(arena, t =>
            Text(
                match MOST - sent {
                    0 => "That is all for today.".to_string(),
                    1 => "One more mail today.".to_string(),
                    n => format!("{n} more mails today."),
                },
                color: c.text_muted,
                size: 12.0,
            )
        ),
    ];

    let mut right = vec![ui!(arena, t =>
        Text("2 friends came, €20 for you", color: c.text, size: 15.0, weight: SemiBold)
    )];
    for (name, sub, ordered) in CAME {
        right.push(friend(arena, cx, name, sub, ordered));
    }
    for mail in &mails {
        right.push(friend(arena, cx, mail, "Invited just now", false));
    }
    let right = card(arena, cx, right);
    let body = split(arena, cx, (left, 1.1), (vec![right], 1.0));
    page(arena, cx, vec![body])
}

fn friend(arena: &mut UiArena, cx: &Cx, name: &str, sub: &str, ordered: bool) -> NodeId {
    let t = cx.t;
    ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 10.0,
            children: [
                Avatar(name, custom_size: 30.0),
                two_lines(arena, t, name, sub),
                if ordered {
                    Badge("€10", tone: BadgeTone::Success)
                }
            ],
        )
    )
}

/// `(friends, reward, more about it, icon)`.
const GIFTS: [(usize, &str, &str, IconKind); 4] = [
    (1, "€10 off", "On your next lamp", IconKind::Tag),
    (3, "Free repair", "Any lamp, any age", IconKind::Wrench),
    (6, "Night Lamp", "Blown glass, your colour", IconKind::Lamp),
    (
        10,
        "A day at the furnace",
        "You make one, we help",
        IconKind::Flame,
    ),
];
const TOP: f32 = 12.0;

fn rewards(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let slide = key(cx.i, 0);
    let friends = (arena.auto_ratio(slide, 4.0 / TOP) * TOP).round() as usize;
    let next = GIFTS.iter().find(|g| g.0 > friends);
    let words = match next {
        Some((n, gift, ..)) => format!("{} more for: {gift}", n - friends),
        None => "Everything is yours. Thank you.".to_string(),
    };
    let slider = Slider::new(friends as f32, 0.0, TOP)
        .width((cx.w - 90.0).clamp(200.0, 640.0))
        .show_value(false)
        .on_change(Action::from_id(auto_drag_action(slide)))
        .build(arena, t);
    let kids = vec![
        heading(
            arena,
            t,
            "Every friend counts",
            "Rewards add up. You keep the earlier ones.",
            24.0,
        ),
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Text(friends.to_string(), color: c.accent, size: 40.0, weight: SemiBold),
                    two_lines(
                        arena,
                        t,
                        if friends == 1 { "friend ordered" } else { "friends ordered" },
                        &words,
                    ),
                ],
            )
        ),
        slider,
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                gap: 12.0,
                children: [
                    for (n, gift, sub, icon) in GIFTS {
                        let open = friends >= n;
                        let color = if open { c.accent } else { c.text_muted };
                        Column(
                            grow: 1.0,
                            basis_0,
                            min_w: 150.0,
                            p: 14.0,
                            gap: 12.0,
                            rounded: t.radius.lg,
                            bg: if open { c.accent_subtle } else { c.surface },
                            border: (1.0, if open { c.accent } else { c.border }),
                            children: [
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    children: [
                                        tile(arena, t, icon, color, 36.0),
                                        Icon(
                                            if open { IconKind::Check } else { IconKind::Lock },
                                            size: 15.0,
                                            color: color,
                                        ),
                                    ],
                                ),
                                Row(w_full, child: two_lines(arena, t, gift, sub)),
                                Text(
                                    if n == 1 { "1 friend".to_string() } else { format!("{n} friends") },
                                    color: c.text_muted,
                                    size: 11.5,
                                ),
                            ],
                        )
                    }
                ],
            )
        ),
    ];
    page(arena, cx, kids)
}
