//! Notifications: an inbox and a table of what arrives where.

use super::*;
use eayui_components::{Checkbox, SegmentOption, SegmentedControl, SegmentedSize, Switch, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (316, "notifications-inbox", "Notice Inbox", "Notice Inbox"),
            (BlockCategory::Notifications, "Inboxes"),
            "Unread and all, and a click marks a notice read or unread.",
            "Unread notices carry a dot and a stronger surface. The badge on the tab counts them.",
            &["segmented-control"],
        ),
        inbox,
    ),
    (
        entry(
            (
                317,
                "notifications-channels",
                "Notice Channels",
                "Notice Channel Table",
            ),
            (BlockCategory::Notifications, "Preferences"),
            "A grid of topics against channels, with a quiet-hours switch above it.",
            "Quiet hours disable the phone column instead of hiding it, so people see what will come back in the morning.",
            &["checkbox", "switch"],
        ),
        channels,
    ),
];

/// `(who, what, when, icon)`.
const NOTICES: [(&str, &str, &str, IconKind); 5] = [
    (
        "Ama Boateng",
        "asked you to look at the seating plan",
        "4 min",
        IconKind::Eye,
    ),
    (
        "Kitchen",
        "is out of basil until Thursday",
        "26 min",
        IconKind::Leaf,
    ),
    (
        "Rafael Duarte",
        "answered your question about chairs",
        "1 h",
        IconKind::Reply,
    ),
    (
        "Payroll",
        "is ready for your signature",
        "3 h",
        IconKind::Pencil,
    ),
    (
        "Yuki Tanaka",
        "joined the front desk team",
        "Mon",
        IconKind::User,
    ),
];

fn inbox(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let all = pick(arena, cx.i, 0, 2, 0) == 1;
    let read: Vec<bool> = (0..NOTICES.len())
        .map(|k| flag(arena, cx.i, 2 + k as u64, k > 2))
        .collect();
    let unread = read.iter().filter(|r| !**r).count();
    let label = unread.to_string();
    let mut kids = vec![ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text("Notices", color: c.text, size: 18.0, weight: SemiBold),
                SegmentedControl(
                    [
                        SegmentOption::new("Unread", set(cx.i, 0, 0)).badge(&label),
                        SegmentOption::new("All", set(cx.i, 0, 1)),
                    ],
                    usize::from(all),
                    size: SegmentedSize::Sm,
                ),
            ],
        )
    )];
    for (k, (who, what, when, icon)) in NOTICES.iter().enumerate() {
        if read[k] && !all {
            continue;
        }
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                p: 10.0,
                rounded: t.radius.md,
                bg: if read[k] { c.surface } else { c.elevated },
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                layout_key: key(cx.i, 10 + k as u64),
                on_click: toggle(cx.i, 2 + k as u64),
                children: [
                    tile(arena, t, *icon, if read[k] { c.text_muted } else { c.accent }, 36.0),
                    two_lines(arena, t, who, what),
                    Text(*when, color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                    Container(
                        w: 8.0,
                        h: 8.0,
                        shrink_0,
                        rounded: 4.0,
                        bg: if read[k] { c.surface } else { c.accent },
                    ),
                ],
            )
        ));
    }
    if unread == 0 && !all {
        kids.push(ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 8.0,
                py: 28.0,
                children: [
                    tile(arena, t, IconKind::Coffee, c.success, 44.0),
                    Text("All caught up", color: c.text, size: 14.0, weight: Medium),
                    Text("Open All to see earlier notices.", color: c.text_muted, size: 12.0),
                ],
            )
        ));
    }
    kids.push(ui!(arena, t =>
        Text("Click a notice to mark it read or unread.", color: c.text_muted, size: 12.0)
    ));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 8.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 480.0, card)
}

const TOPICS: [(&str, &str); 4] = [
    ("Bookings", "New, changed and cancelled"),
    ("Messages", "When a guest writes"),
    ("Stock", "When something runs low"),
    ("Weekly letter", "Sunday evening"),
];

fn channels(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let quiet = flag(arena, cx.i, 0, true);
    let columns = ["Email", "Phone", "Desk"];
    let cell = |arena: &mut UiArena, kid: NodeId| {
        ui!(arena, t =>
            Row(w: 56.0, shrink_0, justify_center, child: kid)
        )
    };
    let note = if quiet {
        "The phone column is paused while quiet hours are on."
    } else {
        "Phone notices can arrive at any time."
    };
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Switch(
                    "Quiet hours",
                    quiet,
                    description: "No phone notices from 22:00 to 7:00",
                    card: true,
                    full_width: true,
                    on_click: toggle(cx.i, 0),
                ),
                Row(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        Column(
                            grow: 1.0,
                            basis_0,
                            min_w: 0.0,
                            gap: 0.0,
                            children: [
                                Text("Tell me about", color: c.text_muted, size: 12.0),
                            ],
                        ),
                        for name in columns {
                            let label = ui!(arena, t =>
                                Text(name, color: c.text_muted, size: 12.0)
                            );
                            cell(arena, label)
                        }
                    ],
                ),
                for (r, (title, sub)) in TOPICS.iter().enumerate() {
                    rule(arena, t),
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        children: [
                            two_lines(arena, t, title, sub),
                            for col in 0..columns.len() {
                                let slot = (4 + r * columns.len() + col) as u64;
                                let on = flag(arena, cx.i, slot, (r + col) % 2 == 0);
                                let check = Checkbox::from_bool(on)
                                    .disabled(quiet && col == 1)
                                    .on_click(toggle(cx.i, slot))
                                    .build(arena, t);
                                cell(arena, check)
                            }
                        ],
                    ),
                }
                Text(note, color: c.text_muted, size: 12.0),
            ],
        )
    );
    over_page(arena, cx, 540.0, card)
}
