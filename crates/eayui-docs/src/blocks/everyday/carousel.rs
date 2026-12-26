//! Carousels: a fan of cards, and a story player that moves on by itself.

use super::super::navbar::{ask, put};
use super::chat::round;
use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                344,
                "carousel-fan",
                "Card Fan",
                "Carousel with Cards Behind Cards",
            ),
            (BlockCategory::Carousel, "Cards"),
            "The chosen card stands in front, its neighbours wait half hidden.",
            "It turns by itself, waits under the pointer, and stops once you tap a card, a dot or an arrow.",
            &["icon"],
        ),
        fan,
    ),
    (
        entry(
            (
                345,
                "carousel-stories",
                "Story Player",
                "Stories that Play by Themselves",
            ),
            (BlockCategory::Carousel, "Stories"),
            "Full-height pictures with a bar for each one, filling while it plays.",
            "Tap the left or right half to step, or the button to hold. Only a playing story redraws the screen.",
            &["avatar"],
        ),
        stories,
    ),
];

const TRIPS: [(&str, &str, &str, usize); 5] = [
    ("Fjord cabins", "Norway", "3 nights", 3),
    ("Tea hills by train", "Sri Lanka", "6 nights", 5),
    ("Salt flats at dusk", "Bolivia", "4 nights", 2),
    ("Lagoon by kayak", "Palau", "5 nights", 1),
    ("Dune camp", "Morocco", "2 nights", 4),
];

/// Seconds a trip stays in front.
const TURN: f32 = 3.0;

/// The trip in front. The fan goes to the last one and back by itself until somebody chooses.
fn trip(arena: &mut UiArena, cx: &Cx) -> usize {
    let last = TRIPS.len() - 1;
    let now = pick(arena, cx.i, 0, TRIPS.len(), 2);
    if let Some(chosen) = asked(arena, cx.i, 1, TRIPS.len()) {
        put(arena, cx.i, 0, chosen);
        put(arena, cx.i, 2, 1);
        return chosen;
    }
    let seen = arena
        .tracked_bounds(key(cx.i, 5))
        .is_none_or(|r| r.y < arena.viewport_height && r.y + r.height > 0.0);
    if pick(arena, cx.i, 2, 2, 0) == 1 || arena.reduced_motion || !seen {
        return now;
    }
    let (due_key, secs) = (key(cx.i, 3), arena.elapsed_secs);
    let mut due = arena.auto_f32(due_key, secs + TURN);
    let mut next = now;
    if arena.pointer_in(key(cx.i, 5)).is_some() {
        due = secs + TURN;
    } else if secs >= due {
        let back = now == last || (now > 0 && pick(arena, cx.i, 4, 2, 0) == 1);
        next = if back { now - 1 } else { now + 1 };
        put(arena, cx.i, 0, next);
        put(arena, cx.i, 4, usize::from(back));
        due = secs + TURN;
    }
    arena.set_auto_f32(due_key, due);
    arena.redraw_after(std::time::Duration::from_secs_f32(due - secs));
    next
}

fn fan(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = trip(arena, cx);
    let at = arena.animate_spring(key(cx.i, 8), now as f32);
    let (stage_w, tall) = (cx.w.min(760.0) - 34.0, 300.0);
    let front = (stage_w * 0.52).clamp(190.0, 270.0);
    // The farthest card is drawn first.
    let mut order: Vec<usize> = (0..TRIPS.len()).collect();
    order.sort_by(|a, b| (*b as f32 - at).abs().total_cmp(&(*a as f32 - at).abs()));
    let deck = ui!(arena, t =>
        Container(
            w: stage_w,
            h: tall + 16.0,
            track_bounds: key(cx.i, 5),
            if cx.narrow() { clip },
            children: [
                for k in order.into_iter() {
                    let off = k as f32 - at;
                    let far = off.abs().min(3.0);
                    let (w, h) = (front * (1.0 - 0.13 * far), tall * (1.0 - 0.13 * far));
                    // Each step out moves the card less than the one before.
                    let shift = off.signum() * (1.0 - (-far * 0.75).exp()) * stage_w * 0.42;
                    let (title, place, length, seed) = TRIPS[k];
                    Container(
                        absolute,
                        inset: (
                            Some((tall - h) / 2.0),
                            None,
                            None,
                            Some((stage_w - w) / 2.0 + shift),
                        ),
                        w: w,
                        h: h,
                        rounded: t.radius.lg,
                        clip,
                        box_shadow: t.shadow.md,
                        cursor: CursorStyle::Pointer,
                        on_click: ask(cx.i, 1, k),
                        accessible: Accessible::new(AccessRole::Button, title).selected(k == now),
                        children: [
                            scenery(arena, seed, h, t.radius.lg),
                            Container(
                                absolute,
                                inset_all: 0.0,
                                bg: c.canvas.with_alpha((far * 0.32).min(0.75)),
                            ),
                            Column(
                                absolute,
                                inset: (None, Some(0.0), Some(0.0), Some(0.0)),
                                p: 14.0,
                                gap: 2.0,
                                bg_gradient: Gradient::linear_stops(
                                    180.0,
                                    &[Rgba::hex(0).with_alpha(0.0), Rgba::hex(0).with_alpha(0.62)],
                                ),
                                // Text lies over all cards of a layer: only one title may show at a time.
                                opacity: (1.0 - 2.0 * far).max(0.0),
                                children: [
                                    Text(
                                        title,
                                        color: Rgba::hex(0xFFFFFF),
                                        size: 16.0,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        format!("{place}, {length}"),
                                        color: Rgba::hex(0xE8E8EE),
                                        size: 12.0,
                                    ),
                                ],
                            ),
                        ],
                    )
                }
            ],
        )
    );
    let step = |arena: &mut UiArena, icon, label, to: usize| {
        let live = to != now;
        let look = if live {
            (c.text, c.elevated)
        } else {
            (c.text_muted.with_alpha(0.4), c.surface)
        };
        round(arena, t, (icon, label), look, ask(cx.i, 1, to))
    };
    let bar = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_center,
            gap: 18.0,
            children: [
                step(arena, IconKind::ChevronLeft, "Previous trip", now.saturating_sub(1)),
                Row(
                    items_center,
                    gap: 7.0,
                    children: [
                        for k in 0..TRIPS.len() {
                            let near = 1.0 - (k as f32 - at).abs().min(1.0);
                            Row(
                                h: 24.0,
                                items_center,
                                cursor: CursorStyle::Pointer,
                                on_click: ask(cx.i, 1, k),
                                tab_stop: (false,),
                                child: Container(
                                    w: 7.0 + 15.0 * near,
                                    h: 7.0,
                                    rounded: 3.5,
                                    bg: c.border_strong.lerp(c.accent, near),
                                ),
                            )
                        }
                    ],
                ),
                step(arena, IconKind::ChevronRight, "Next trip", (now + 1).min(TRIPS.len() - 1)),
            ],
        )
    );
    let title = heading(
        arena,
        t,
        "Where the light is good in March",
        "Five short trips, picked by people who went.",
        21.0,
    );
    let deck = ui!(arena, t => Row(w_full, justify_center, child: deck));
    page(arena, cx, vec![title, deck, bar])
}

const STORIES: [(&str, &str, usize); 4] = [
    ("First light", "We left the harbour at five.", 0),
    ("The crossing", "Four hours of nothing but blue.", 1),
    ("Lunch on deck", "Bread, olives and a lot of wind.", 4),
    ("Home again", "Same harbour, other sky.", 2),
];
/// Seconds one picture stays.
const STAY: f32 = 4.0;

/// Seconds played so far, up to `length`. The play flag sits in `slot`, the two slots after
/// it keep the place. It stops at the end, and playing from there starts over.
pub(super) fn clock(arena: &mut UiArena, cx: &Cx, slot: u64, length: f32) -> f32 {
    let (at_key, seen_key) = (key(cx.i, slot + 1), key(cx.i, slot + 2));
    let now = arena.elapsed_secs;
    let seen = arena.auto_f32(seen_key, now);
    let mut at = arena.auto_f32(at_key, 0.0);
    if flag(arena, cx.i, slot, false) {
        // A page that was hidden does not skip ahead.
        let step = (now - seen).clamp(0.0, 0.25);
        if at >= length {
            at = 0.0;
        }
        at = (at + step).min(length);
        if at >= length {
            arena.auto_state_action(toggle(cx.i, slot).id());
        } else {
            arena.wants_continuous_frame = true;
        }
    }
    arena.set_auto_f32(seen_key, now);
    arena.set_auto_f32(at_key, at);
    at
}

fn stories(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let t = cx.t;
    let white = Rgba::hex(0xFFFFFF);
    if let Some(k) = asked(arena, cx.i, 6, STORIES.len()) {
        arena.set_auto_f32(key(cx.i, 1), k as f32 * STAY);
    }
    let length = STAY * STORIES.len() as f32;
    let at = clock(arena, cx, 0, length);
    let playing = flag(arena, cx.i, 0, false);
    let now = ((at / STAY) as usize).min(STORIES.len() - 1);
    let (title, words, seed) = STORIES[now];
    let tall = 520.0;
    let half = |arena: &mut UiArena, label, to: usize| {
        ui!(arena, t =>
            Container(
                grow: 1.0,
                h_full,
                on_click: set(cx.i, 6, to + 1),
                accessible: Accessible::new(AccessRole::Button, label),
            )
        )
    };
    let phone = ui!(arena, t =>
        Container(
            w_full,
            h: tall,
            rounded: 24.0,
            clip,
            children: [
                scenery(arena, seed, tall, 0.0),
                Column(
                    absolute,
                    inset: (None, Some(0.0), Some(0.0), Some(0.0)),
                    p: 20.0,
                    pt: 60.0,
                    gap: 6.0,
                    bg_gradient: Gradient::linear_stops(
                        180.0,
                        &[Rgba::hex(0).with_alpha(0.0), Rgba::hex(0).with_alpha(0.66)],
                    ),
                    children: [
                        Text(title, color: white, size: 24.0, weight: SemiBold),
                        Text(words, color: white.with_alpha(0.85), size: 14.0),
                    ],
                ),
                Row(
                    absolute,
                    inset: (Some(70.0), Some(0.0), Some(0.0), Some(0.0)),
                    children: [
                        half(arena, "Picture before", now.saturating_sub(1)),
                        half(arena, "Next picture", (now + 1).min(STORIES.len() - 1)),
                    ],
                ),
                Column(
                    absolute,
                    inset: (Some(0.0), Some(0.0), None, Some(0.0)),
                    p: 14.0,
                    gap: 12.0,
                    children: [
                        Row(
                            w_full,
                            items_center,
                            gap: 4.0,
                            children: [
                                for k in 0..STORIES.len() {
                                    let full = (at / STAY - k as f32).clamp(0.0, 1.0);
                                    let part =
                                        |arena: &mut UiArena, grow: f32, alpha: f32| ui!(arena, t =>
                                            Container(
                                                grow: grow,
                                                basis_0,
                                                h_full,
                                                bg: white.with_alpha(alpha),
                                            )
                                        );
                                    Row(
                                        grow: 1.0,
                                        basis_0,
                                        h: 3.0,
                                        rounded: 1.5,
                                        clip,
                                        children: [
                                            part(arena, full, 0.95),
                                            part(arena, 1.0 - full, 0.28),
                                        ],
                                    )
                                }
                            ],
                        ),
                        Row(
                            w_full,
                            items_center,
                            gap: 10.0,
                            children: [
                                Avatar("Greta Falk", custom_size: 34.0),
                                Column(
                                    grow: 1.0,
                                    children: [
                                        Text(
                                            "Greta Falk",
                                            color: white,
                                            size: 13.0,
                                            weight: Medium,
                                        ),
                                        Text(
                                            format!("{} of {}", now + 1, STORIES.len()),
                                            color: white.with_alpha(0.75),
                                            size: 11.0,
                                        ),
                                    ],
                                ),
                                round(
                                    arena,
                                    t,
                                    if playing {
                                        (IconKind::Pause, "Hold")
                                    } else {
                                        (IconKind::Play, "Play")
                                    },
                                    (white, Rgba::hex(0).with_alpha(0.35)),
                                    toggle(cx.i, 0),
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    over_page(arena, cx, 330.0, phone)
}
