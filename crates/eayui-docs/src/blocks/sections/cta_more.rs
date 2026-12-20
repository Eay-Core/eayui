//! CTA blocks 276..=279: App Badges, Checklist, Sticky Bar, Demo Booking.

use super::*;
use crate::blocks::navbar::page_stub;

/// Dark two-line store badge; `on` adds an accent ring.
fn store_badge(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    (small, big): (&str, &str),
    on: bool,
    action: eayui_core::Action,
) -> NodeId {
    let c = &t.colors;
    let white = Rgba::rgba8(255, 255, 255, 255);
    let ic = Icon::new(icon).size(20.0).color(white).build(arena, t);
    let s = text(arena, small, white.with_alpha(0.75), 10.0);
    let b = text_semibold(arena, big, white, 14.0);
    let b = text_no_wrap(arena, b);
    let copy = div().col().children([s, b]).build(arena);
    div()
        .row()
        .items_center()
        .gap(10.0)
        .shrink_0()
        .px(14.0)
        .py(8.0)
        .rounded(t.radius.md)
        .bg(Rgba::rgba8(12, 12, 14, 255))
        .border(
            if on { 2.0 } else { 1.0 },
            if on {
                c.accent
            } else {
                Rgba::rgba8(255, 255, 255, 40)
            },
        )
        .cursor(CursorStyle::Pointer)
        .press_scale(0.97)
        .on_click(action)
        .children([ic, copy])
        .build(arena)
}

pub(super) fn app_badges(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let platform = pick(arena, index, 0, 2, 0);
    let show_qr = flag(arena, index, 1, false);
    let ios = store_badge(
        arena,
        t,
        IconKind::Apple,
        ("Download on the", "App Store"),
        platform == 0,
        set(index, 0, 0),
    );
    let android = store_badge(
        arena,
        t,
        IconKind::Play,
        ("Get it on", "Google Play"),
        platform == 1,
        set(index, 0, 1),
    );
    let badges = group(arena, 10.0, vec![ios, android]);
    let qr_lbl = if show_qr {
        "Hide QR code"
    } else {
        "Scan to install"
    };
    let qr_btn = pill(
        arena,
        t,
        qr_lbl,
        (c.text_secondary, c.surface, Some(c.border)),
        Some(toggle(index, 1)),
    );
    let mut copy = heading(
        arena,
        t,
        "Your inbox, in your pocket",
        "Triage on the train, reply from the queue. Syncs instantly with desktop.",
        22.0,
    );
    copy.extend([badges, qr_btn]);
    let left = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(12.0)
        .children(copy)
        .build(arena);

    // Deterministic pseudo-QR: a fixed bit pattern per platform, not a real code.
    let seed: u32 = if platform == 0 {
        0x9E37_79B9
    } else {
        0x85EB_CA6B
    };
    let side = if show_qr { 132.0 } else { 0.0 };
    let mut right = div().col().items_center().justify_center().shrink_0();
    if show_qr {
        let cells: Vec<NodeId> = (0..11)
            .map(|r| {
                let row: Vec<NodeId> = (0..11)
                    .map(|col| {
                        let finder = (r < 3 && col < 3) || (r < 3 && col > 7) || (r > 7 && col < 3);
                        let bit = finder || (seed.rotate_left(r * 3 + col) ^ (r * col)) & 1 == 1;
                        div()
                            .w(10.0)
                            .h(10.0)
                            .bg(if bit {
                                Rgba::rgba8(12, 12, 14, 255)
                            } else {
                                Rgba::rgba8(255, 255, 255, 255)
                            })
                            .build(arena)
                    })
                    .collect();
                div().row().children(row).build(arena)
            })
            .collect();
        let grid = div()
            .col()
            .p(6.0)
            .rounded(t.radius.sm)
            .bg(Rgba::rgba8(255, 255, 255, 255))
            .children(cells)
            .build(arena);
        let cap = text(
            arena,
            if platform == 0 {
                "iOS 16+"
            } else {
                "Android 10+"
            },
            c.text_muted,
            11.0,
        );
        right = right.gap(6.0).w(side).children([grid, cap]);
    }
    let right = right.build(arena);
    let mut row = div()
        .w_full()
        .gap(20.0)
        .items_center()
        .children([left, right]);
    row = if narrow { row.col() } else { row.row() };
    let row = row.build(arena);
    section(arena, vec![row], false)
}

pub(super) fn checklist(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    const STEPS: [&str; 4] = [
        "Connect your domain",
        "Pick a theme",
        "Add a first post",
        "Invite an editor",
    ];
    let c = &t.colors;
    let done: Vec<bool> = (0..STEPS.len())
        .map(|i| flag(arena, index, 1 + i as u64, i == 0))
        .collect();
    let count = done.iter().filter(|d| **d).count();
    let all = count == STEPS.len();
    let rows: Vec<NodeId> = STEPS
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = done[i];
            let mut box_ = div()
                .row()
                .items_center()
                .justify_center()
                .w(18.0)
                .h(18.0)
                .shrink_0()
                .rounded(5.0);
            box_ = if on {
                let ck = Icon::new(IconKind::Check)
                    .size(12.0)
                    .color(c.on_accent)
                    .build(arena, t);
                box_.bg(c.accent).child(ck)
            } else {
                box_.border(1.5, c.border_strong)
            };
            let bx = box_.build(arena);
            let l = text(arena, *s, if on { c.text_muted } else { c.text }, 13.0);
            div()
                .row()
                .items_center()
                .gap(10.0)
                .w_full()
                .px(12.0)
                .py(9.0)
                .rounded(t.radius.md)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(toggle(index, 1 + i as u64))
                .children([bx, l])
                .build(arena)
        })
        .collect();
    let progress = arena.animate_spring(key(index, 20), count as f32 / STEPS.len() as f32);
    let fill = div().h(4.0).w_full().rounded(2.0).bg(c.accent).build(arena);
    let fill = div()
        .row()
        .w(0.0)
        .grow(progress.max(0.001))
        .child(fill)
        .build(arena);
    let rest = div().grow((1.0 - progress).max(0.001)).build(arena);
    let meter = div()
        .row()
        .w_full()
        .h(4.0)
        .rounded(2.0)
        .bg(c.elevated)
        .clip()
        .children([fill, rest])
        .build(arena);
    let status = text_mono(
        arena,
        format!("{count} of {} done", STEPS.len()),
        c.text_muted,
        11.5,
    );
    let list = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(4.0)
        .p(12.0)
        .rounded(t.radius.lg)
        .border(1.0, c.border)
        .bg(c.surface)
        .children(rows.into_iter().chain([meter, status]))
        .build(arena);
    let mut copy = heading(
        arena,
        t,
        "Almost ready to publish",
        "Finish these four steps and your site goes live.",
        22.0,
    );
    copy.push(if all {
        primary(arena, t, "Publish your site", Some(set(index, 0, 1)))
    } else {
        pill(
            arena,
            t,
            "Publish your site",
            (c.text_muted, c.elevated, Some(c.border)),
            None,
        )
    });
    let left = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(12.0)
        .children(copy)
        .build(arena);
    let mut row = div().w_full().gap(20.0).children([left, list]);
    row = if narrow {
        row.col()
    } else {
        row.row().items_center()
    };
    let row = row.build(arena);
    section(arena, vec![row], false)
}

pub(super) fn sticky_bar(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let open = flag(arena, index, 0, true);
    let slide = arena.animate_spring(key(index, 20), if open { 1.0 } else { 0.0 });
    let restore = if open {
        text(
            arena,
            "Scroll the page — the offer stays pinned to the bottom.",
            c.text_muted,
            12.0,
        )
    } else {
        pill(
            arena,
            t,
            "Show offer bar again",
            (c.accent, c.accent_subtle, None),
            Some(toggle(index, 0)),
        )
    };
    let page = page_stub(arena, t, 220.0);
    let mut kids = vec![
        div().row().px(20.0).pt(16.0).child(restore).build(arena),
        page,
    ];
    if slide > 0.01 {
        let gift = Icon::new(IconKind::Gift)
            .size(16.0)
            .color(c.accent)
            .build(arena, t);
        let msg = text_medium(
            arena,
            "Spring sale: 30% off annual plans until Friday",
            c.text,
            13.0,
        );
        let left = div()
            .row()
            .items_center()
            .gap(10.0)
            .grow(1.0)
            .min_w(0.0)
            .children([gift, msg])
            .build(arena);
        let claim = primary(arena, t, "Claim offer", Some(set(index, 1, 1)));
        let close = Icon::new(IconKind::Close)
            .size(14.0)
            .color(c.text_muted)
            .build(arena, t);
        let close = div()
            .row()
            .p(6.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, 0))
            .child(close)
            .build(arena);
        let right = group(arena, 6.0, vec![claim, close]);
        kids.push(
            div()
                .absolute()
                .inset(None, Some(12.0), Some(12.0), Some(12.0))
                .row()
                .items_center()
                .gap(12.0)
                .px(14.0)
                .py(10.0)
                .rounded(t.radius.lg)
                .bg(c.surface)
                .border(1.0, c.border)
                .shadow_lg()
                .opacity(slide.clamp(0.0, 1.0))
                .translate(0.0, (1.0 - slide) * 70.0)
                .children([left, right])
                .build(arena),
        );
    }
    div().col().w_full().children(kids).build(arena)
}

pub(super) fn demo_booking(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    const DAYS: [&str; 5] = ["Mon 12", "Tue 13", "Wed 14", "Thu 15", "Fri 16"];
    const SLOTS: [&str; 6] = ["09:00", "10:30", "11:15", "13:00", "14:45", "16:30"];
    let c = &t.colors;
    let day = pick(arena, index, 0, DAYS.len(), 1);
    let slot = pick(arena, index, 1, SLOTS.len(), 1);
    let booked = flag(arena, index, 2, false);
    let day_chips: Vec<NodeId> = DAYS
        .iter()
        .enumerate()
        .map(|(i, d)| chip(arena, t, d, i == day, set(index, 0, i)))
        .collect();
    // Wednesday is fully booked to show a disabled state.
    let slot_chips: Vec<NodeId> = SLOTS
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if day == 2 && i < 4 {
                pill(
                    arena,
                    t,
                    s,
                    (c.text_muted.with_alpha(0.5), c.elevated, None),
                    None,
                )
            } else {
                chip(arena, t, s, i == slot, set(index, 1, i))
            }
        })
        .collect();
    let days = div().row().wrap().gap(6.0).children(day_chips).build(arena);
    let slots = div()
        .row()
        .wrap()
        .gap(6.0)
        .children(slot_chips)
        .build(arena);
    let summary_txt = format!(
        "{} · {} · 30 min with Priya from Solutions",
        DAYS[day], SLOTS[slot]
    );
    let cal = Icon::new(IconKind::Calendar)
        .size(15.0)
        .color(c.accent)
        .build(arena, t);
    let summary = text_medium(arena, summary_txt, c.text, 13.0);
    let summary = group(arena, 8.0, vec![cal, summary]);
    let action = if booked {
        let ok = Icon::new(IconKind::CircleCheck)
            .size(16.0)
            .color(c.success)
            .build(arena, t);
        let l = text_medium(
            arena,
            "Booked — invite sent to your calendar",
            c.success,
            13.0,
        );
        let change = pill(
            arena,
            t,
            "Change",
            (c.text_muted, c.surface, Some(c.border)),
            Some(toggle(index, 2)),
        );
        group(arena, 8.0, vec![ok, l, change])
    } else {
        primary(arena, t, "Confirm booking", Some(toggle(index, 2)))
    };
    let mut kids = heading(
        arena,
        t,
        "See it with your own data",
        "Book a 30-minute walkthrough with a product specialist.",
        22.0,
    );
    let day_lbl = text_medium(arena, "Day", c.text_muted, 11.5);
    let slot_lbl = text_medium(arena, "Time (CET)", c.text_muted, 11.5);
    kids.extend([day_lbl, days, slot_lbl, slots, summary, action]);
    section(arena, kids, false)
}
