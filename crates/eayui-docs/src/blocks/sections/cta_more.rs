//! CTA blocks 276..=279: App Badges, Checklist, Sticky Bar, Demo Booking.

use super::*;
use crate::blocks::navbar::page_stub;
use eayui_components::ui;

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
    ui!(arena, t =>
        Row(
            items_center,
            gap: 10.0,
            shrink_0,
            px: 14.0,
            py: 8.0,
            rounded: t.radius.md,
            bg: Rgba::rgba8(12, 12, 14, 255),
            border: (
                if on { 2.0 } else { 1.0 },
                if on {
                    c.accent
                } else {
                    Rgba::rgba8(255, 255, 255, 40)
                },
            ),
            cursor: CursorStyle::Pointer,
            press_scale: 0.97,
            on_click: action,
            children: [
                Icon(icon, size: 20.0, color: white),
                Column(
                    children: [
                        Text(small, color: white.with_alpha(0.75), size: 10.0),
                        Text(big, color: white, size: 14.0, weight: SemiBold, no_wrap),
                    ],
                ),
            ],
        )
    )
}

pub(super) fn app_badges(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let platform = pick(arena, index, 0, 2, 0);
    let show_qr = flag(arena, index, 1, false);
    let badges = ui!(arena, t =>
        Row(
            items_center,
            gap: 10.0,
            children: [
                store_badge(
                    arena,
                    t,
                    IconKind::Apple,
                    ("Download on the", "App Store"),
                    platform == 0,
                    set(index, 0, 0),
                ),
                store_badge(
                    arena,
                    t,
                    IconKind::Play,
                    ("Get it on", "Google Play"),
                    platform == 1,
                    set(index, 0, 1),
                ),
            ],
        )
    );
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

    // Deterministic pseudo-QR: a fixed bit pattern per platform, not a real code.
    let seed: u32 = if platform == 0 {
        0x9E37_79B9
    } else {
        0x85EB_CA6B
    };
    let side = if show_qr { 132.0 } else { 0.0 };
    let row = ui!(arena, t =>
        Container(
            w_full,
            gap: 20.0,
            items_center,
            if narrow { col } else { row },
            children: [
                Column(grow: 1.0, basis_0, min_w: 0.0, gap: 12.0, children: [..copy]),
                Column(
                    items_center,
                    justify_center,
                    shrink_0,
                    if show_qr { gap: 6.0, w: side },
                    children: [
                        if show_qr {
                            Column(
                                p: 6.0,
                                rounded: t.radius.sm,
                                bg: Rgba::rgba8(255, 255, 255, 255),
                                children: [
                                    for r in 0..11 {
                                        Row(
                                            children: [
                                                for col in 0..11 {
                                                    let finder = (r < 3 && col < 3)
                                                        || (r < 3 && col > 7)
                                                        || (r > 7 && col < 3);
                                                    let bit = finder
                                                        || (seed.rotate_left(r * 3 + col)
                                                            ^ (r * col))
                                                            & 1
                                                            == 1;
                                                    Container(
                                                        w: 10.0,
                                                        h: 10.0,
                                                        bg: if bit {
                                                            Rgba::rgba8(12, 12, 14, 255)
                                                        } else {
                                                            Rgba::rgba8(255, 255, 255, 255)
                                                        },
                                                    )
                                                }
                                            ],
                                        )
                                    }
                                ],
                            ),
                            Text(
                                if platform == 0 { "iOS 16+" } else { "Android 10+" },
                                color: c.text_muted,
                                size: 11.0,
                            ),
                        }
                    ],
                ),
            ],
        )
    );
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
            ui!(arena, t =>
                Row(
                    items_center,
                    gap: 10.0,
                    w_full,
                    px: 12.0,
                    py: 9.0,
                    rounded: t.radius.md,
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: toggle(index, 1 + i as u64),
                    children: [
                        Row(
                            items_center,
                            justify_center,
                            w: 18.0,
                            h: 18.0,
                            shrink_0,
                            rounded: 5.0,
                            if on { bg: c.accent } else { border: (1.5, c.border_strong) },
                            children: [
                                if on {
                                    Icon(IconKind::Check, size: 12.0, color: c.on_accent)
                                }
                            ],
                        ),
                        Text(*s, color: if on { c.text_muted } else { c.text }, size: 13.0),
                    ],
                )
            )
        })
        .collect();
    let progress = arena.animate_spring(key(index, 20), count as f32 / STEPS.len() as f32);
    let meter = ui!(arena, t =>
        Row(
            w_full,
            h: 4.0,
            rounded: 2.0,
            bg: c.elevated,
            clip,
            children: [
                Row(
                    w: 0.0,
                    grow: progress.max(0.001),
                    child: Container(h: 4.0, w_full, rounded: 2.0, bg: c.accent),
                ),
                Container(grow: (1.0 - progress).max(0.001)),
            ],
        )
    );
    let status = ui!(arena, t =>
        Text(
            format!("{count} of {} done", STEPS.len()),
            color: c.text_muted,
            size: 11.5,
            family: Mono,
        )
    );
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
    let row = ui!(arena, t =>
        Container(
            w_full,
            gap: 20.0,
            if narrow { col } else { row, items_center },
            children: [
                Column(grow: 1.0, basis_0, min_w: 0.0, gap: 12.0, children: [..copy]),
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 4.0,
                    p: 12.0,
                    rounded: t.radius.lg,
                    border: (1.0, c.border),
                    bg: c.surface,
                    children: [..rows.into_iter().chain([meter, status])],
                ),
            ],
        )
    );
    section(arena, vec![row], false)
}

pub(super) fn sticky_bar(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let open = flag(arena, index, 0, true);
    let slide = arena.animate_spring(key(index, 20), if open { 1.0 } else { 0.0 });
    ui!(arena, t =>
        Column(
            w_full,
            children: [
                Row(
                    px: 20.0,
                    pt: 16.0,
                    child: if open {
                        Text(
                            "Scroll the page — the offer stays pinned to the bottom.",
                            color: c.text_muted,
                            size: 12.0,
                        )
                    } else {
                        pill(
                            arena,
                            t,
                            "Show offer bar again",
                            (c.accent, c.accent_subtle, None),
                            Some(toggle(index, 0)),
                        )
                    },
                ),
                page_stub(arena, t, 220.0),
                if slide > 0.01 {
                    let claim = primary(arena, t, "Claim offer", Some(set(index, 1, 1)));
                    let close = ui!(arena, t =>
                        Row(
                            p: 6.0,
                            rounded: t.radius.sm,
                            hover_bg: c.hover,
                            cursor: CursorStyle::Pointer,
                            on_click: toggle(index, 0),
                            child: Icon(IconKind::Close, size: 14.0, color: c.text_muted),
                        )
                    );
                    Row(
                        absolute,
                        inset: (None, Some(12.0), Some(12.0), Some(12.0)),
                        items_center,
                        gap: 12.0,
                        px: 14.0,
                        py: 10.0,
                        rounded: t.radius.lg,
                        bg: c.surface,
                        border: (1.0, c.border),
                        shadow_lg,
                        opacity: slide.clamp(0.0, 1.0),
                        translate: (0.0, (1.0 - slide) * 70.0),
                        children: [
                            Row(
                                items_center,
                                gap: 10.0,
                                grow: 1.0,
                                min_w: 0.0,
                                children: [
                                    Icon(IconKind::Gift, size: 16.0, color: c.accent),
                                    Text(
                                        "Spring sale: 30% off annual plans until Friday",
                                        color: c.text,
                                        size: 13.0,
                                        weight: Medium,
                                    ),
                                ],
                            ),
                            Row(items_center, gap: 6.0, children: [claim, close]),
                        ],
                    )
                }
            ],
        )
    )
}

pub(super) fn demo_booking(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    const DAYS: [&str; 5] = ["Mon 12", "Tue 13", "Wed 14", "Thu 15", "Fri 16"];
    const SLOTS: [&str; 6] = ["09:00", "10:30", "11:15", "13:00", "14:45", "16:30"];
    let c = &t.colors;
    let day = pick(arena, index, 0, DAYS.len(), 1);
    let slot = pick(arena, index, 1, SLOTS.len(), 1);
    let booked = flag(arena, index, 2, false);
    let days = ui!(arena, t =>
        Row(
            wrap,
            gap: 6.0,
            children: [
                for (i, d) in DAYS.iter().enumerate() {
                    chip(arena, t, d, i == day, set(index, 0, i))
                }
            ],
        )
    );
    let slots = ui!(arena, t =>
        Row(
            wrap,
            gap: 6.0,
            children: [
                // Wednesday is fully booked to show a disabled state.
                for (i, s) in SLOTS.iter().enumerate() {
                    if day == 2 && i < 4 {
                        pill(arena, t, s, (c.text_muted.with_alpha(0.5), c.elevated, None), None)
                    } else {
                        chip(arena, t, s, i == slot, set(index, 1, i))
                    }
                }
            ],
        )
    );
    let summary_txt = format!(
        "{} · {} · 30 min with Priya from Solutions",
        DAYS[day], SLOTS[slot]
    );
    let summary = ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            children: [
                Icon(IconKind::Calendar, size: 15.0, color: c.accent),
                Text(summary_txt, color: c.text, size: 13.0, weight: Medium),
            ],
        )
    );
    let action = if booked {
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                children: [
                    Icon(IconKind::CircleCheck, size: 16.0, color: c.success),
                    Text(
                        "Booked — invite sent to your calendar",
                        color: c.success,
                        size: 13.0,
                        weight: Medium,
                    ),
                    pill(
                        arena,
                        t,
                        "Change",
                        (c.text_muted, c.surface, Some(c.border)),
                        Some(toggle(index, 2)),
                    ),
                ],
            )
        )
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
    let day_lbl = ui!(arena, t => Text("Day", color: c.text_muted, size: 11.5, weight: Medium));
    let slot_lbl = ui!(arena, t =>
        Text("Time (CET)", color: c.text_muted, size: 11.5, weight: Medium)
    );
    kids.extend([day_lbl, days, slot_lbl, slots, summary, action]);
    section(arena, kids, false)
}
