//! Newsletter: letters by topic, and a waiting list with a clock.

use super::*;
use eayui_components::Countdown;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                395,
                "newsletter-topics",
                "Pick Topics",
                "Letters You Choose Yourself",
            ),
            (BlockCategory::Newsletter, "Sign up"),
            "Tick what you want to read and how often it comes.",
            "The line above the button says in words what will arrive, so nobody is surprised by the third mail in a week.",
            &["text-input", "button", "badge"],
        ),
        topics,
    ),
    (
        entry(
            (
                396,
                "newsletter-waitlist",
                "Waiting List",
                "Waiting List with a Countdown",
            ),
            (BlockCategory::Newsletter, "Before launch"),
            "A clock, one field, and your place in the line afterwards.",
            "Each friend you bring moves you up forty places. The place springs to its new number, and the button stops at the front.",
            &["countdown", "text-input", "button"],
        ),
        waitlist,
    ),
];

const LETTERS: [(&str, &str, IconKind); 4] = [
    (
        "Workshop notes",
        "What we made, and what broke",
        IconKind::Hammer,
    ),
    ("New lamps", "Before they reach the shop", IconKind::Lamp),
    (
        "Repairs at home",
        "One small thing you can fix",
        IconKind::Wrench,
    ),
    ("Open days", "When the furnace is on", IconKind::Calendar),
];
const OFTEN: [&str; 3] = ["Every week", "Every month", "Only big news"];

fn topics(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let picks = [0, 1, 2, 3].map(|k| flag(arena, cx.i, k, k == 0 || k == 2));
    let often = pick(arena, cx.i, 4, OFTEN.len(), 1);
    let mail = typed(arena, cx, 5, "");
    let count = picks.iter().filter(|p| **p).count();
    let promise = match (count, often) {
        (0, _) => "Tick at least one letter.".to_string(),
        (_, 2) => "Three or four mails a year.".to_string(),
        (1, _) => format!("One mail {}.", OFTEN[often].to_lowercase()),
        (n, _) => format!("{n} letters in one mail {}.", OFTEN[often].to_lowercase()),
    };
    if flag(arena, cx.i, 6, false) {
        return finished(
            arena,
            cx,
            (IconKind::Mail, c.success),
            (
                "Look in your mail",
                &format!("Tap the link in it to start. {promise}"),
            ),
            ("Change my letters", toggle(cx.i, 6)),
        );
    }

    let mut left = vec![heading(
        arena,
        t,
        "Letters from the workshop",
        "Written by the people who make the lamps. Leave with one tap.",
        26.0,
    )];
    left.push(ui!(arena, t =>
        Row(
            wrap,
            w_full,
            gap: 8.0,
            children: [
                for (k, name) in OFTEN.iter().enumerate() {
                    chip(arena, t, name, k == often, set(cx.i, 4, k))
                }
            ],
        )
    ));
    left.push(
        field(cx, 5, "Email", &mail)
            .placeholder("you@example.com")
            .build(arena, t),
    );
    left.push(ui!(arena, t => Text(promise, color: c.text_muted, size: 12.5)));
    let missing = match count {
        0 => Some("Tick a letter"),
        _ if !is_mail(&mail) => Some("Add your email"),
        _ => None,
    };
    let mut go = Button::new(missing.unwrap_or("Send me these")).disabled(missing.is_some());
    if missing.is_none() {
        go = go.on_click(toggle(cx.i, 6));
    }
    let go = go.build(arena, t);
    left.push(ui!(arena, t => Row(child: go)));

    let mut right = vec![];
    for (k, (name, sub, icon)) in LETTERS.iter().enumerate() {
        let kids = vec![
            tile(arena, t, *icon, c.accent, 36.0),
            two_lines(arena, t, name, sub),
            ui!(arena, t =>
                Icon(
                    if picks[k] { IconKind::CircleCheck } else { IconKind::Plus },
                    size: 16.0,
                    color: if picks[k] { c.accent } else { c.text_muted },
                )
            ),
        ];
        right.push(choice(
            arena,
            t,
            (name, picks[k]),
            kids,
            toggle(cx.i, k as u64),
        ));
    }
    let body = split(arena, cx, (left, 1.0), (right, 1.0));
    page(arena, cx, vec![body])
}

/// Your place in the line when nobody came along, and what one friend is worth.
const PLACE: usize = 212;
const JUMP: usize = 40;
const FRIENDS: usize = PLACE.div_ceil(JUMP);

fn waitlist(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mail = typed(arena, cx, 0, "");
    let joined = flag(arena, cx.i, 1, false);
    let friends = pick(arena, cx.i, 2, FRIENDS + 1, 0);
    let opens = Countdown::new(key(cx.i, 20), 12 * 86_400 + 5 * 3600)
        .show_days(true)
        .size(if cx.narrow() { 26.0 } else { 40.0 })
        .build(arena, t);

    let mut kids = vec![
        ui!(arena, t => Badge("Opens in June", tone: BadgeTone::Accent)),
        ui!(arena, t =>
            Text(
                "A lamp that learns your evenings",
                color: c.text,
                size: if cx.narrow() { 24.0 } else { 34.0 },
                weight: SemiBold,
                align: Center,
            )
        ),
        ui!(arena, t =>
            Text(
                "The first three hundred leave the workshop together.",
                color: c.text_secondary,
                size: 14.0,
                align: Center,
            )
        ),
        opens,
    ];
    if joined {
        let place = PLACE.saturating_sub(friends * JUMP).max(1);
        let shown = arena.animate_spring(key(cx.i, 8), place as f32).round();
        let words = match friends {
            FRIENDS => "Nobody is in front of you.".to_string(),
            _ => format!("Each friend moves you up {JUMP} places."),
        };
        let mut bring = Button::new("I brought a friend")
            .size(ButtonSize::Sm)
            .leading_icon(IconKind::UserPlus)
            .disabled(friends == FRIENDS);
        if friends < FRIENDS {
            bring = bring.on_click(set(cx.i, 2, friends + 1));
        }
        let bring = bring.build(arena, t);
        kids.push(ui!(arena, t =>
            Text(format!("You are number {shown:.0}"), color: c.accent, size: 22.0, weight: SemiBold)
        ));
        kids.push(ui!(arena, t => Text(words, color: c.text_muted, size: 13.0)));
        kids.push(ui!(arena, t =>
            Row(
                wrap,
                justify_center,
                gap: 8.0,
                children: [
                    bring,
                    Button(
                        "Leave the line",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: toggle(cx.i, 1),
                    ),
                ],
            )
        ));
    } else {
        let ready = is_mail(&mail);
        let input = TextInput::new(&mail)
            .field_id(key(cx.i, 0))
            .placeholder("you@example.com")
            .build(arena, t);
        let mut join = Button::new("Join the line").disabled(!ready);
        if ready {
            join = join.on_click(toggle(cx.i, 1));
        }
        let join = join.build(arena, t);
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                max_w: 400.0,
                items_center,
                gap: 8.0,
                children: [Column(grow: 1.0, basis_0, min_w: 0.0, child: input), join],
            )
        ));
        kids.push(ui!(arena, t =>
            Text(format!("{} people are waiting", PLACE - 1), color: c.text_muted, size: 12.0)
        ));
    }
    let body = ui!(arena, t =>
        Column(w_full, items_center, gap: 18.0, py: 16.0, children: [..kids])
    );
    page(arena, cx, vec![body])
}
