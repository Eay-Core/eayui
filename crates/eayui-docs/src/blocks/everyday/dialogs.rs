//! Dialogs: a careful delete and an invite sheet.

use super::*;
use eayui_components::{Checkbox, TextInput};

pub(super) const FAMILY: Family = Family {
    blocks: &[
        (
            entry(
                (
                    304,
                    "dialog-careful-delete",
                    "Careful Delete",
                    "Careful Delete Dialog",
                ),
                BlockCategory::Dialogs,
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
                BlockCategory::Dialogs,
                "Invite by address, change each person's role and copy a join link.",
                "Roles step through Viewer, Editor and Owner on click. The link button confirms the copy in place.",
                &["text-input", "avatar", "button"],
            ),
            invite,
        ),
    ],
    ui: r#"use eayui_components::{Button, ButtonVariant, Checkbox, ui};

let dialog = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.surface, rounded: theme.radius.lg, children: [
    Text("Delete “Harbour plans”?", size: 17.0, weight: SemiBold),
    Column(gap: 10.0, children: [for item in consequence_checkboxes { item }]),
    Row(justify_end, gap: 8.0, children: [
        Button("Keep it", variant: ButtonVariant::Outline, on_click: Msg::Close),
        Button("Delete for good", variant: ButtonVariant::Danger, disabled: !all_ticked, on_click: Msg::Delete),
    ]),
]));"#,
    builder: r#"let all_ticked = ticked.iter().all(|t| *t);
let actions = div()
    .row()
    .justify_end()
    .gap(8.0)
    .children([
        Button::new("Keep it")
            .variant(ButtonVariant::Outline)
            .on_click(Msg::Close)
            .build(arena, theme),
        Button::new("Delete for good")
            .variant(ButtonVariant::Danger)
            .disabled(!all_ticked)
            .on_click(Msg::Delete)
            .build(arena, theme),
    ])
    .build(arena);"#,
};

fn careful_delete(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 9, false) {
        let kids = vec![
            tile(arena, t, IconKind::Trash, c.text_muted, 44.0),
            heading(
                arena,
                t,
                "“Harbour plans” is gone",
                "This is a demo, so you can bring it back.",
                17.0,
            ),
            button(arena, t, "Restore", ButtonVariant::Outline, toggle(cx.i, 9)),
        ];
        let card = panel(arena, t, 14.0, kids);
        return over_page(arena, cx, 420.0, card);
    }
    let points = [
        ("248 drawings", "Including the 12 you shared last week"),
        ("Comments from 6 people", "They will not be told"),
        ("The public link", "Visitors will see an error page"),
    ];
    let head = vec![
        tile(arena, t, IconKind::AlertTriangle, c.danger, 40.0),
        two_lines(
            arena,
            t,
            "Delete “Harbour plans”?",
            "Tick each line to show you have seen it. There is no undo.",
        ),
    ];
    let mut kids = vec![row(arena, 12.0, head)];
    let mut left = points.len();
    for (k, (title, sub)) in points.iter().enumerate() {
        let on = flag(arena, cx.i, k as u64, false);
        left -= usize::from(on);
        kids.push(
            Checkbox::from_bool(on)
                .label(*title)
                .description(*sub)
                .card(true)
                .full_width(true)
                .on_click(toggle(cx.i, k as u64))
                .build(arena, t),
        );
    }
    let delete = Button::new(if left == 0 {
        "Delete for good".to_string()
    } else {
        format!("{left} left to tick")
    })
    .variant(ButtonVariant::Danger)
    .size(ButtonSize::Sm)
    .disabled(left > 0)
    .on_click(toggle(cx.i, 9))
    .build(arena, t);
    let keep = Button::new("Keep it")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .build(arena, t);
    kids.push(
        div()
            .row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .children([keep, delete])
            .build(arena),
    );
    let card = panel(arena, t, 12.0, kids);
    over_page(arena, cx, 440.0, card)
}

const ROLES: [&str; 3] = ["Viewer", "Editor", "Owner"];

fn invite(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let sent = flag(arena, cx.i, 0, false);
    let copied = flag(arena, cx.i, 1, false);
    let field = TextInput::new("")
        .placeholder("name@example.com")
        .build(arena, t);
    let add = vec![
        div()
            .row()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .child(field)
            .build(arena),
        button(
            arena,
            t,
            if sent { "Sent" } else { "Invite" },
            ButtonVariant::Primary,
            toggle(cx.i, 0),
        ),
    ];
    let mut kids = vec![
        heading(
            arena,
            t,
            "Share “Autumn menu”",
            "People you add can open it straight away.",
            17.0,
        ),
        row(arena, 8.0, add),
        rule(arena, t),
    ];
    for (k, (name, mail)) in [
        ("Priya Nambiar", "priya@example.com"),
        ("Oskar Lind", "oskar@example.com"),
        ("Lucia Ferro", "lucia@example.com"),
    ]
    .iter()
    .enumerate()
    {
        let slot = 4 + k as u64;
        let role = pick(arena, cx.i, slot, ROLES.len(), 2 - k);
        let next = set(cx.i, slot, (role + 1) % ROLES.len());
        let line = vec![
            face(arena, t, name, 32.0),
            two_lines(arena, t, name, mail),
            Button::new(ROLES[role])
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .trailing_icon(IconKind::ChevronDown)
                .on_click(next)
                .build(arena, t),
        ];
        kids.push(row(arena, 10.0, line));
    }
    let link = vec![
        Icon::new(IconKind::Link)
            .size(14.0)
            .color(c.text_muted)
            .build(arena, t),
        two_lines(arena, t, "Anyone with the link", "Can view, not edit"),
        button(
            arena,
            t,
            if copied { "Copied" } else { "Copy link" },
            ButtonVariant::Outline,
            toggle(cx.i, 1),
        ),
    ];
    kids.push(rule(arena, t));
    kids.push(row(arena, 10.0, link));
    let card = panel(arena, t, 14.0, kids);
    over_page(arena, cx, 460.0, card)
}
