//! Maps: shops on a town map, and a parcel on its way. The map is drawn, not downloaded.

use super::carousel::clock;
use super::*;
use eayui_components::ui;
use eayui_core::Canvas;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                348,
                "map-shop-finder",
                "Shop Finder",
                "Shop Finder with a Map",
            ),
            (BlockCategory::Map, "Places"),
            "A list of shops and a map that glides to the one you choose.",
            "Choose in the list or tap a pin. Open now hides the shops that are closed, on both sides.",
            &["canvas", "badge"],
        ),
        shops,
    ),
    (
        entry(
            (
                349,
                "map-live-delivery",
                "Live Delivery",
                "Live Delivery on a Map",
            ),
            (BlockCategory::Map, "Routes"),
            "A courier follows the streets while the minutes count down.",
            "Watch the ride moves the courier along the route. The steps and the time follow from where it is.",
            &["canvas", "avatar", "badge", "button"],
        ),
        delivery,
    ),
];

/// Size of the drawn town; coordinates below are in it.
const TOWN: (f32, f32) = (760.0, 520.0);

/// The town with its river, park and streets, and `route` on top as far as `done`.
fn town(arena: &mut UiArena, t: &EayTheme, route: &[(f32, f32)], done: f32) -> NodeId {
    let c = &t.colors;
    let land = c.elevated.lerp(c.canvas, 0.25);
    let street = c.border_strong.with_alpha(0.55);
    // Opaque, so that the joints of the river and the route do not show.
    let water = land.lerp(c.info, 0.30);
    ui!(arena, t =>
        Canvas(
            TOWN.0,
            TOWN.1,
            paint: |p| {
                p.fill_rounded_rect([0.0, 0.0, TOWN.0, TOWN.1], 0.0, land);
                for (rect, r) in [
                    ([60.0, 40.0, 150.0, 110.0], 26.0),
                    ([470.0, 330.0, 200.0, 130.0], 34.0),
                ] {
                    p.fill_rounded_rect(rect, r, c.success.with_alpha(0.20));
                }
                let river = [
                    (-20.0, 250.0),
                    (150.0, 262.0),
                    (300.0, 215.0),
                    (460.0, 205.0),
                    (600.0, 245.0),
                    (790.0, 200.0),
                ];
                for w in river.windows(2) {
                    p.line(w[0], w[1], 34.0, water);
                }
                for x in [40.0, 235.0, 330.0, 440.0, 560.0, 700.0] {
                    p.line((x, -10.0), (x + 18.0, 530.0), 7.0, street);
                }
                for y in [25.0, 100.0, 165.0, 310.0, 385.0, 480.0] {
                    p.line((-10.0, y), (770.0, y + 14.0), 7.0, street);
                }
                let mut left = done;
                for w in route.windows(2) {
                    p.line(w[0], w[1], 5.0, land.lerp(c.accent, 0.45));
                    let far = length(w[0], w[1]);
                    let part = (left / far).clamp(0.0, 1.0);
                    if part > 0.0 {
                        p.line(w[0], between(w[0], w[1], part), 5.0, c.accent);
                    }
                    left -= far;
                }
            },
        )
    )
}

fn length(a: (f32, f32), b: (f32, f32)) -> f32 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

fn between(a: (f32, f32), b: (f32, f32), k: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

/// A round marker with its middle at `at`.
fn marker(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    at: (f32, f32),
    (side, fg, bg): (f32, Rgba, Rgba),
    action: Option<(Action, &str)>,
) -> NodeId {
    ui!(arena, t =>
        Row(
            absolute,
            inset: (Some(at.1 - side / 2.0), None, None, Some(at.0 - side / 2.0)),
            w: side,
            h: side,
            items_center,
            justify_center,
            rounded: side / 2.0,
            bg: bg,
            border: (2.0, t.colors.canvas),
            shadow_md,
            if let Some((action, label)) = action {
                cursor: CursorStyle::Pointer,
                on_click: action,
                accessible: Accessible::new(AccessRole::Button, label),
            },
            child: Icon(icon, size: side * 0.5, color: fg),
        )
    )
}

/// The map seen through a window of `w` by `h` with the point `at` as near the middle as it goes.
fn window(
    arena: &mut UiArena,
    cx: &Cx,
    (w, h): (f32, f32),
    at: (f32, f32),
    kids: Vec<NodeId>,
) -> NodeId {
    let side = |at: f32, view: f32, all: f32| (at - view / 2.0).clamp(0.0, (all - view).max(0.0));
    let (x, y) = (side(at.0, w, TOWN.0), side(at.1, h, TOWN.1));
    ui!(arena, cx.t =>
        Container(
            w_full,
            h: h,
            rounded: cx.t.radius.lg,
            clip,
            border: (1.0, cx.t.colors.border),
            child: Container(
                absolute,
                inset: (Some(-y), None, None, Some(-x)),
                w: TOWN.0,
                h: TOWN.1,
                children: [..kids],
            ),
        )
    )
}

/// Name, street, hours, whether it is open now, place on the map.
type Shop = (&'static str, &'static str, &'static str, bool, (f32, f32));
const SHOPS: [Shop; 5] = [
    (
        "Harbour Street",
        "Harbour Street 4",
        "Until 20:00",
        true,
        (245.0, 108.0),
    ),
    (
        "Old Mill",
        "Mill Lane 22",
        "Until 18:30",
        true,
        (445.0, 322.0),
    ),
    (
        "Station",
        "Platform 1",
        "Opens at 6:00",
        false,
        (565.0, 172.0),
    ),
    (
        "Park Gate",
        "Garden Road 9",
        "Until 19:00",
        true,
        (135.0, 392.0),
    ),
    (
        "North Side",
        "Hill Street 51",
        "Closed today",
        false,
        (640.0, 60.0),
    ),
];

fn shops(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let only_open = flag(arena, cx.i, 0, false);
    let mut now = pick(arena, cx.i, 1, SHOPS.len(), 1);
    if only_open && !SHOPS[now].3 {
        now = 0;
    }
    let shown: Vec<usize> = (0..SHOPS.len())
        .filter(|k| !only_open || SHOPS[*k].3)
        .collect();

    let title = heading(
        arena,
        t,
        "Find a shop",
        "Lamps to touch, and somebody who repairs them.",
        21.0,
    );
    let filters = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 6.0,
            children: [
                chip(arena, t, "All shops", !only_open, set_flag(cx, only_open, false)),
                chip(arena, t, "Open now", only_open, set_flag(cx, only_open, true)),
            ],
        )
    );
    let mut left = vec![title, filters];
    for &k in &shown {
        let (name, street, hours, open, _) = SHOPS[k];
        let icon = tile(
            arena,
            t,
            IconKind::Store,
            if open { c.accent } else { c.text_muted },
            36.0,
        );
        let words = two_lines(arena, t, name, street);
        let tone = if open {
            BadgeTone::Success
        } else {
            BadgeTone::Neutral
        };
        let hours = ui!(arena, t => Badge(hours, tone: tone));
        left.push(choice(
            arena,
            t,
            (name, k == now),
            vec![icon, words, hours],
            set(cx.i, 1, k),
        ));
    }

    let at = SHOPS[now].4;
    let x = arena.animate_spring(key(cx.i, 8), at.0);
    let y = arena.animate_spring(key(cx.i, 9), at.1);
    let mut kids = vec![town(arena, t, &[], 0.0)];
    for &k in &shown {
        let on = k == now;
        let grown = arena.animate_spring(key(cx.i, 10 + k as u64), f32::from(on));
        let look = if on {
            (30.0 + 14.0 * grown, c.on_accent, c.accent)
        } else {
            (30.0 + 14.0 * grown, c.text, c.surface)
        };
        let (name, .., place) = SHOPS[k];
        let act = Some((set(cx.i, 1, k), name));
        kids.push(marker(arena, t, IconKind::MapPin, place, look, act));
    }
    let view = if cx.narrow() {
        (cx.w - 34.0, 260.0)
    } else {
        ((cx.w - 82.0) * 0.55, 440.0)
    };
    let map = window(arena, cx, view, (x, y), kids);
    let body = split(arena, cx, (left, 1.0), (vec![map], 1.22));
    page(arena, cx, vec![body])
}

/// Action that brings the flag in slot 0 to `to`; nothing when it is there already.
fn set_flag(cx: &Cx, now: bool, to: bool) -> Action {
    if now == to {
        set(cx.i, 31, 0)
    } else {
        toggle(cx.i, 0)
    }
}

const ROUTE: [(f32, f32); 6] = [
    (45.0, 101.0),
    (238.0, 104.0),
    (247.0, 314.0),
    (450.0, 318.0),
    (453.0, 393.0),
    (697.0, 398.0),
];
/// Seconds the whole ride takes in the demo.
const RIDE: f32 = 24.0;
const STOPS: [(&str, &str); 4] = [
    ("Packed", "Workshop, 13:40"),
    ("On the bike", "With Jonas, left at 14:05"),
    ("Across the bridge", "Two streets away"),
    ("At your door", "Garden Road 9"),
];

fn delivery(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let share = clock(arena, cx, 0, RIDE) / RIDE;
    let rides = flag(arena, cx.i, 0, false);
    let whole: f32 = ROUTE.windows(2).map(|w| length(w[0], w[1])).sum();
    let mut left = share * whole;
    let mut at = ROUTE[ROUTE.len() - 1];
    for w in ROUTE.windows(2) {
        let far = length(w[0], w[1]);
        if left <= far {
            at = between(w[0], w[1], left / far);
            break;
        }
        left -= far;
    }
    let here = share >= 1.0;
    let mut kids = vec![town(arena, t, &ROUTE, share * whole)];
    let home = (34.0, c.canvas, c.text);
    kids.push(marker(
        arena,
        t,
        IconKind::Home,
        ROUTE[ROUTE.len() - 1],
        home,
        None,
    ));
    let bike = (40.0, c.on_accent, c.accent);
    kids.push(marker(arena, t, IconKind::Bike, at, bike, None));
    let view = if cx.narrow() {
        (cx.w - 34.0, 280.0)
    } else {
        ((cx.w - 82.0) * 0.58, 430.0)
    };
    let map = window(arena, cx, view, at, kids);

    let minutes = ((1.0 - share) * 18.0).ceil() as u32;
    let (big, sub) = if here {
        (
            "It is at your door".to_string(),
            "Jonas rang the bell once.",
        )
    } else {
        (
            format!("{minutes} minutes away"),
            "One lamp, one spare bulb",
        )
    };
    let title = heading(arena, t, &big, sub, 24.0);
    let step = match share {
        s if s >= 1.0 => 3,
        s if s > 0.45 => 2,
        _ => 1,
    };
    let mut side = vec![title];
    side.push(ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                for (k, (name, note)) in STOPS.iter().enumerate() {
                    let done = k < step || here;
                    let color = if done || k == step {
                        c.accent
                    } else {
                        c.text_muted.with_alpha(0.5)
                    };
                    let icon = if done { IconKind::CircleCheck } else { IconKind::CircleDot };
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            Icon(icon, size: 18.0, color: color),
                            two_lines(arena, t, name, note),
                        ],
                    )
                }
            ],
        )
    ));
    side.push(ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 0.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        Avatar("Jonas Weil", custom_size: 36.0),
                        two_lines(arena, t, "Jonas Weil", "Rides for us since 2019"),
                        Badge("4.9", tone: BadgeTone::Success),
                    ],
                ),
            ],
        )
    ));
    let label = match (rides, here) {
        (true, _) => "Pause",
        (_, true) => "Ride again",
        _ => "Watch the ride",
    };
    side.push(ui!(arena, t =>
        Button(
            label,
            variant: ButtonVariant::Primary,
            size: ButtonSize::Sm,
            on_click: toggle(cx.i, 0),
        )
    ));
    let body = split(arena, cx, (side, 1.0), (vec![map], 1.38));
    page(arena, cx, vec![body])
}
