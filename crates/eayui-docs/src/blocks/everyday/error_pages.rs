//! Error pages: a lost page and a service that is down.

use super::*;
use eayui_components::TextInput;

pub(super) const FAMILY: Family = Family {
    blocks: &[
        (
            entry(
                (308, "error-lost-page", "Lost Page", "Lost Page (404)"),
                BlockCategory::ErrorPages,
                "Friendly 404 with a search field and three likely destinations.",
                "A dead end becomes a junction: the page says what was missing, offers a search and lists the places people usually wanted.",
                &["text-input"],
            ),
            lost,
        ),
        (
            entry(
                (
                    309,
                    "error-service-down",
                    "Service Down",
                    "Service Down (503)",
                ),
                BlockCategory::ErrorPages,
                "Outage page that names what still works and lets people ask for a notice.",
                "Each service has its own line, so a partial outage does not look like a total one. Retry shows a busy state.",
                &["badge", "button", "separator"],
            ),
            down,
        ),
    ],
    ui: r#"use eayui_components::{Button, ButtonVariant, TextInput, ui};

let lost = ui!(arena, theme => Column(w_full, items_center, gap: 16.0, p: 40.0, bg: theme.colors.canvas, children: [
    Text("404", size: 72.0, weight: SemiBold, color: theme.colors.accent),
    Text("This page wandered off", size: 22.0, weight: SemiBold),
    TextInput("", placeholder: "Search the site"),
    Row(wrap, gap: 8.0, children: [for item in likely_destinations { item }]),
    Button("Back to the start", variant: ButtonVariant::Primary, on_click: Msg::Home),
]));"#,
    builder: r#"let services = [("Bookings", true), ("Payments", false), ("Messages", true)];
let rows: Vec<NodeId> = services
    .iter()
    .map(|(name, up)| {
        let state = if *up {
            Badge::new("Working").tone(BadgeTone::Success)
        } else {
            Badge::new("Down").tone(BadgeTone::Danger)
        };
        div()
            .row()
            .w_full()
            .justify_between()
            .children([text(arena, *name, theme.colors.text, 13.0), state.build(arena, theme)])
            .build(arena)
    })
    .collect();"#,
};

fn lost(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let digit = |arena: &mut UiArena, s: &str| text_semibold(arena, s, c.text, 84.0);
    // The zero is a compass that has lost its north.
    let needle = Icon::new(IconKind::Compass)
        .size(62.0)
        .color(c.accent)
        .build(arena, t);
    let zero = div()
        .row()
        .items_center()
        .justify_center()
        .w(84.0)
        .h(84.0)
        .rounded(42.0)
        .bg(c.accent.with_alpha(0.12))
        .child(needle)
        .build(arena);
    let digits = vec![digit(arena, "4"), zero, digit(arena, "4")];
    let search = TextInput::new("")
        .placeholder("Search the site")
        .build(arena, t);
    let picked = pick(arena, cx.i, 0, 4, 0);
    let places = [
        (IconKind::Home, "Home", "Start again from the front door"),
        (IconKind::Calendar, "Events", "What is on this week"),
        (IconKind::MessageCircle, "Help", "Ask a person"),
    ];
    let cards: Vec<NodeId> = places
        .iter()
        .enumerate()
        .map(|(k, (icon, title, sub))| {
            let on = picked == k + 1;
            let kids = [
                tile(arena, t, *icon, c.accent, 34.0),
                text_medium(arena, *title, c.text, 13.5),
                muted(arena, t, sub),
            ];
            div()
                .col()
                .grow(1.0)
                .basis(170.0)
                .gap(8.0)
                .p(14.0)
                .rounded(t.radius.lg)
                .bg(c.surface)
                .border(1.0, if on { c.accent } else { c.border })
                .hover_bg(c.hover)
                .hover_lift(2.0)
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, k + 1))
                .children(kids)
                .build(arena)
        })
        .collect();
    let title = text_semibold(arena, "This page wandered off", c.text, 22.0);
    let sub = text(
        arena,
        "The address may be old, or have a typo in it. One of these usually helps.",
        c.text_muted,
        13.5,
    );
    let kids = [
        group(arena, 8.0, digits),
        title,
        sub,
        div().w_full().max_w(360.0).child(search).build(arena),
        div()
            .row()
            .wrap()
            .w_full()
            .max_w(640.0)
            .gap(12.0)
            .children(cards)
            .build(arena),
    ];
    let body = div()
        .col()
        .w_full()
        .items_center()
        .gap(16.0)
        .py(18.0)
        .children(kids)
        .build(arena);
    page(arena, cx, vec![body])
}

fn down(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let busy = flag(arena, cx.i, 0, false);
    let notice = flag(arena, cx.i, 1, false);
    let retry = Button::new(if busy { "Trying again" } else { "Try again" })
        .loading(busy)
        .size(ButtonSize::Sm)
        .on_click(toggle(cx.i, 0))
        .build(arena, t);
    let tell = Button::new(if notice {
        "We will write to you"
    } else {
        "Tell me when it is back"
    })
    .variant(ButtonVariant::Outline)
    .size(ButtonSize::Sm)
    .leading_icon(if notice {
        IconKind::Check
    } else {
        IconKind::Bell
    })
    .on_click(toggle(cx.i, 1))
    .build(arena, t);
    let left = vec![
        tile(arena, t, IconKind::Wrench, c.warning, 52.0),
        heading(
            arena,
            t,
            "Payments are taking a break",
            "A card partner is having trouble, so new payments are paused. Bookings you already made are safe.",
            24.0,
        ),
        wrapped(arena, 8.0, vec![retry, tell]),
        mono(arena, t, "Error 503 · reference LN-4471"),
    ];
    let mut lines = vec![text_medium(arena, "Right now", c.text, 14.0)];
    for (name, since, label, tone) in [
        (
            "Bookings",
            "No trouble today",
            "Working",
            BadgeTone::Success,
        ),
        ("Payments", "Since 14:05", "Paused", BadgeTone::Danger),
        ("Messages", "Slower than usual", "Slow", BadgeTone::Warning),
        ("Maps", "No trouble today", "Working", BadgeTone::Success),
    ] {
        let kids = vec![
            two_lines(arena, t, name, since),
            badge(arena, t, label, tone),
        ];
        lines.push(rule(arena, t));
        lines.push(row(arena, 10.0, kids));
    }
    let card = panel(arena, t, 10.0, lines);
    let kids = vec![split(arena, cx, (left, 1.1), (vec![card], 1.0))];
    page(arena, cx, kids)
}
