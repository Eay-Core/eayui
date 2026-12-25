//! Dialogs: a careful delete and an invite sheet.

use super::*;
use eayui_components::Checkbox;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                304,
                "dialog-careful-delete",
                "Careful Delete",
                "Careful Delete Dialog",
            ),
            (BlockCategory::Dialogs, "Confirmations"),
            "Lists what disappears and unlocks the red button once each point is ticked.",
            "Ticking the consequences one by one is slower than typing a name, and it says what is lost. The button stays disabled until all are ticked.",
            &["checkbox", "button"],
        ),
        careful_delete,
    ),
    (
        entry(
            (
                305,
                "dialog-invite",
                "Invite People",
                "Invite People Dialog",
            ),
            (BlockCategory::Dialogs, "People and access"),
            "Invite by address, change each person's role and copy a join link.",
            "Roles step through Viewer, Editor and Owner on click. The link button confirms the copy in place.",
            &["text-input", "avatar", "button"],
        ),
        invite,
    ),
];

fn careful_delete(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 9, false) {
        let card = ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    tile(arena, t, IconKind::Trash, c.text_muted, 44.0),
                    heading(
                        arena,
                        t,
                        "“Harbour plans” is gone",
                        "This is a demo, so you can bring it back.",
                        17.0,
                    ),
                    Button(
                        "Restore",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: toggle(cx.i, 9),
                    ),
                ],
            )
        );
        return over_page(arena, cx, 420.0, card);
    }
    let points = [
        ("248 drawings", "Including the 12 you shared last week"),
        ("Comments from 6 people", "They will not be told"),
        ("The public link", "Visitors will see an error page"),
    ];
    let mut kids = vec![ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                tile(arena, t, IconKind::AlertTriangle, c.danger, 40.0),
                two_lines(
                    arena,
                    t,
                    "Delete “Harbour plans”?",
                    "Tick each line to show you have seen it. There is no undo.",
                ),
            ],
        )
    )];
    let mut left = points.len();
    for (k, (title, sub)) in points.iter().enumerate() {
        let on = flag(arena, cx.i, k as u64, false);
        left -= usize::from(on);
        kids.push(ui!(arena, t =>
            Checkbox::from_bool(on)
                .label(*title)
                .description(*sub)
                .card(true)
                .full_width(true)
                .on_click(toggle(cx.i, k as u64))
        ));
    }
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            justify_end,
            gap: 8.0,
            children: [
                Button("Keep it", variant: ButtonVariant::Outline, size: ButtonSize::Sm),
                Button(
                    if left == 0 {
                        "Delete for good".to_string()
                    } else {
                        format!("{left} left to tick")
                    },
                    variant: ButtonVariant::Danger,
                    size: ButtonSize::Sm,
                    disabled: left > 0,
                    on_click: toggle(cx.i, 9),
                ),
            ],
        )
    ));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 440.0, card)
}

const ROLES: [&str; 3] = ["Viewer", "Editor", "Owner"];

fn invite(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let sent = flag(arena, cx.i, 0, false);
    let copied = pick(arena, cx.i, 1, 2, 0) == 1;
    let copy = set(cx.i, 1, 1);
    arena.copy_on_action(copy.id(), "https://example.com/share/autumn-menu");
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                heading(
                    arena,
                    t,
                    "Share “Autumn menu”",
                    "People you add can open it straight away.",
                    17.0,
                ),
                Row(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        Row(
                            grow: 1.0,
                            basis_0,
                            min_w: 0.0,
                            child: TextInput("", placeholder: "name@example.com"),
                        ),
                        Button(
                            if sent { "Sent" } else { "Invite" },
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            on_click: toggle(cx.i, 0),
                        ),
                    ],
                ),
                rule(arena, t),
                for (k, (name, mail)) in [
                    ("Priya Nambiar", "priya@example.com"),
                    ("Oskar Lind", "oskar@example.com"),
                    ("Lucia Ferro", "lucia@example.com"),
                ]
                .iter()
                .enumerate() {
                    let slot = 4 + k as u64;
                    let role = pick(arena, cx.i, slot, ROLES.len(), 2 - k);
                    let next = set(cx.i, slot, (role + 1) % ROLES.len());
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            Avatar(*name, custom_size: 32.0),
                            two_lines(arena, t, name, mail),
                            Button(
                                ROLES[role],
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Xs,
                                trailing_icon: IconKind::ChevronDown,
                                on_click: next,
                            ),
                        ],
                    )
                }
                rule(arena, t),
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    children: [
                        Icon(IconKind::Link, size: 14.0, color: c.text_muted),
                        two_lines(arena, t, "Anyone with the link", "Can view, not edit"),
                        Button(
                            if copied { "Copied" } else { "Copy link" },
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: copy,
                        ),
                    ],
                ),
            ],
        )
    );
    over_page(arena, cx, 460.0, card)
}
