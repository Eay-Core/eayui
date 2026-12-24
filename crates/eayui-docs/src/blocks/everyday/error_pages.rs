//! Error pages: a lost page and a service that is down.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (308, "error-lost-page", "Lost Page", "Lost Page (404)"),
            (BlockCategory::ErrorPages, "Missing pages"),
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
            (BlockCategory::ErrorPages, "Outages"),
            "Outage page that names what still works and lets people ask for a notice.",
            "Each service has its own line, so a partial outage does not look like a total one. Retry shows a busy state.",
            &["badge", "button", "separator"],
        ),
        down,
    ),
];

fn lost(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let digit = |arena: &mut UiArena, s: &str| {
        ui!(arena, t =>
            Text(s, color: c.text, size: 84.0, weight: SemiBold)
        )
    };
    // The zero is a compass that has lost its north.
    let needle = ui!(arena, t => Icon(IconKind::Compass, size: 62.0, color: c.accent));
    let picked = pick(arena, cx.i, 0, 4, 0);
    let places = [
        (IconKind::Home, "Home", "Start again from the front door"),
        (IconKind::Calendar, "Events", "What is on this week"),
        (IconKind::MessageCircle, "Help", "Ask a person"),
    ];
    let body = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 16.0,
            py: 18.0,
            children: [
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        digit(arena, "4"),
                        Row(
                            items_center,
                            justify_center,
                            w: 84.0,
                            h: 84.0,
                            rounded: 42.0,
                            bg: c.accent.with_alpha(0.12),
                            child: needle,
                        ),
                        digit(arena, "4"),
                    ],
                ),
                Text("This page wandered off", color: c.text, size: 22.0, weight: SemiBold),
                Text(
                    "The address may be old, or have a typo in it. One of these usually helps.",
                    color: c.text_muted,
                    size: 13.5,
                ),
                Container(
                    w_full,
                    max_w: 360.0,
                    child: TextInput("", placeholder: "Search the site"),
                ),
                Row(
                    wrap,
                    w_full,
                    max_w: 640.0,
                    gap: 12.0,
                    children: [
                        for (k, (icon, title, sub)) in places.iter().enumerate() {
                            let on = picked == k + 1;
                            Column(
                                grow: 1.0,
                                basis: 170.0,
                                gap: 8.0,
                                p: 14.0,
                                rounded: t.radius.lg,
                                bg: c.surface,
                                border: (1.0, if on { c.accent } else { c.border }),
                                hover_bg: c.hover,
                                hover_lift: 2.0,
                                cursor: CursorStyle::Pointer,
                                on_click: set(cx.i, 0, k + 1),
                                children: [
                                    tile(arena, t, *icon, c.accent, 34.0),
                                    Text(*title, color: c.text, size: 13.5, weight: Medium),
                                    Text(*sub, color: c.text_muted, size: 12.0),
                                ],
                            )
                        }
                    ],
                ),
            ],
        )
    );
    page(arena, cx, vec![body])
}

fn down(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let busy = flag(arena, cx.i, 0, false);
    let notice = flag(arena, cx.i, 1, false);
    let left = vec![
        tile(arena, t, IconKind::Wrench, c.warning, 52.0),
        heading(
            arena,
            t,
            "Payments are taking a break",
            "A card partner is having trouble, so new payments are paused. Bookings you already made are safe.",
            24.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    Button(
                        if busy { "Trying again" } else { "Try again" },
                        loading: busy,
                        size: ButtonSize::Sm,
                        on_click: toggle(cx.i, 0),
                    ),
                    Button(
                        if notice { "We will write to you" } else { "Tell me when it is back" },
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        leading_icon: if notice { IconKind::Check } else { IconKind::Bell },
                        on_click: toggle(cx.i, 1),
                    ),
                ],
            )
        ),
        ui!(arena, t =>
            Text(
                "Error 503 · reference LN-4471",
                color: c.text_muted,
                size: 11.0,
                family: Mono,
                no_wrap,
            )
        ),
    ];
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 10.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text("Right now", color: c.text, size: 14.0, weight: Medium),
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
                    rule(arena, t),
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            two_lines(arena, t, name, since),
                            Badge(label, tone: tone),
                        ],
                    ),
                }
            ],
        )
    );
    let kids = vec![split(arena, cx, (left, 1.1), (vec![card], 1.0))];
    page(arena, cx, kids)
}
