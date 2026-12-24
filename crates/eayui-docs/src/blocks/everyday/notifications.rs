//! Notifications: an inbox and a table of what arrives where.

use super::*;
use eayui_components::{Checkbox, SegmentOption, SegmentedControl, SegmentedSize, Switch};

pub(super) const FAMILY: Family = Family {
    blocks: &[
        (
            entry(
                (316, "notifications-inbox", "Notice Inbox", "Notice Inbox"),
                BlockCategory::Notifications,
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
                BlockCategory::Notifications,
                "A grid of topics against channels, with a quiet-hours switch above it.",
                "Quiet hours disable the phone column instead of hiding it, so people see what will come back in the morning.",
                &["checkbox", "switch"],
            ),
            channels,
        ),
    ],
    ui: r#"use eayui_components::{SegmentedControl, Switch, ui};

let inbox = ui!(arena, theme => Column(w_full, gap: 12.0, p: 16.0, children: [
    Row(justify_between, items_center, children: [
        Text("Notices", size: 18.0, weight: SemiBold),
        SegmentedControl([unread_tab, all_tab], tab),
    ]),
    Column(w_full, gap: 6.0, children: [for item in notice_rows { item }]),
]));"#,
    builder: r#"let unread = notices.iter().filter(|n| !n.read).count().to_string();
let tabs = SegmentedControl::new(
    [
        SegmentOption::new("Unread", Msg::Tab(0)).badge(&unread),
        SegmentOption::new("All", Msg::Tab(1)),
    ],
    tab,
)
.build(arena, theme);"#,
};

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
    let tabs = SegmentedControl::new(
        [
            SegmentOption::new("Unread", set(cx.i, 0, 0)).badge(&label),
            SegmentOption::new("All", set(cx.i, 0, 1)),
        ],
        usize::from(all),
    )
    .size(SegmentedSize::Sm)
    .build(arena, t);
    let title = text_semibold(arena, "Notices", c.text, 18.0);
    let mut kids = vec![spread(arena, vec![title, tabs])];
    for (k, (who, what, when, icon)) in NOTICES.iter().enumerate() {
        if read[k] && !all {
            continue;
        }
        let dot = div().w(8.0).h(8.0).shrink_0().rounded(4.0).bg(if read[k] {
            c.surface
        } else {
            c.accent
        });
        let line = vec![
            tile(
                arena,
                t,
                *icon,
                if read[k] { c.text_muted } else { c.accent },
                36.0,
            ),
            two_lines(arena, t, who, what),
            mono(arena, t, *when),
            dot.build(arena),
        ];
        kids.push(
            div()
                .row()
                .w_full()
                .items_center()
                .gap(12.0)
                .p(10.0)
                .rounded(t.radius.md)
                .bg(if read[k] { c.surface } else { c.elevated })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .layout_key(key(cx.i, 10 + k as u64))
                .on_click(toggle(cx.i, 2 + k as u64))
                .children(line)
                .build(arena),
        );
    }
    if unread == 0 && !all {
        let kids_empty = [
            tile(arena, t, IconKind::Coffee, c.success, 44.0),
            text_medium(arena, "All caught up", c.text, 14.0),
            muted(arena, t, "Open All to see earlier notices."),
        ];
        kids.push(
            div()
                .col()
                .w_full()
                .items_center()
                .gap(8.0)
                .py(28.0)
                .children(kids_empty)
                .build(arena),
        );
    }
    kids.push(muted(arena, t, "Click a notice to mark it read or unread."));
    let card = panel(arena, t, 8.0, kids);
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
        div()
            .row()
            .w(56.0)
            .shrink_0()
            .justify_center()
            .child(kid)
            .build(arena)
    };
    let topic = muted(arena, t, "Tell me about");
    let mut head = vec![column(arena, 1.0, 0.0, vec![topic])];
    for name in columns {
        let label = muted(arena, t, name);
        head.push(cell(arena, label));
    }
    let mut kids = vec![
        Switch::new("Quiet hours", quiet)
            .description("No phone notices from 22:00 to 7:00")
            .card(true)
            .full_width(true)
            .on_click(toggle(cx.i, 0))
            .build(arena, t),
        row(arena, 8.0, head),
    ];
    for (r, (title, sub)) in TOPICS.iter().enumerate() {
        let mut line = vec![two_lines(arena, t, title, sub)];
        for col in 0..columns.len() {
            let slot = (4 + r * columns.len() + col) as u64;
            let on = flag(arena, cx.i, slot, (r + col) % 2 == 0);
            let check = Checkbox::from_bool(on)
                .disabled(quiet && col == 1)
                .on_click(toggle(cx.i, slot))
                .build(arena, t);
            line.push(cell(arena, check));
        }
        kids.push(rule(arena, t));
        kids.push(row(arena, 8.0, line));
    }
    let note = if quiet {
        "The phone column is paused while quiet hours are on."
    } else {
        "Phone notices can arrive at any time."
    };
    kids.push(text(arena, note, c.text_muted, 12.0));
    let card = panel(arena, t, 12.0, kids);
    over_page(arena, cx, 540.0, card)
}
