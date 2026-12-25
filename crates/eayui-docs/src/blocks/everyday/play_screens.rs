//! Device mockups to play with: a TV with its remote, and a puzzle on a handheld console.

use super::carousel::clock;
use super::devices::{finish, wall};
use super::*;
use eayui_components::{DeviceKind, DeviceMockup, DeviceTilt, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (384, "tv-remote", "TV and Remote", "TV With a Remote"),
            (BlockCategory::DeviceMockups, "Screens"),
            "A film shelf on a TV that you steer with a remote, as on the sofa.",
            "The arrows move the frame, OK plays the film and Back returns to the shelf. The shelf moves along when the frame reaches the edge.",
            &["device-mockup", "button"],
        ),
        tv,
    ),
    (
        entry(
            (
                385,
                "handheld-puzzle",
                "Handheld Puzzle",
                "Puzzle on a Handheld",
            ),
            (BlockCategory::DeviceMockups, "Consoles"),
            "Push the lamps onto their spots with the pad of the console.",
            "Three small rooms. The pad moves you, and the key with the coloured dot starts a room again or opens the next one.",
            &["device-mockup"],
        ),
        super::puzzle::puzzle,
    ),
];

/// Title, a line about it, and minutes.
type Film = (&'static str, &'static str, u32);
const SHELVES: [(&str, [Film; 6]); 2] = [
    (
        "Tonight",
        [
            (
                "The Last Ferry",
                "One boat, one storm, eleven strangers.",
                104,
            ),
            ("Salt and Copper", "Two sisters keep a workshop alive.", 92),
            (
                "Northern Slow",
                "Eight hundred kilometres by night train.",
                71,
            ),
            ("Paper Moons", "A letter arrives forty years late.", 118),
            ("Low Tide", "What the sea gave back to a village.", 88),
            ("Garden 9", "The neighbours, the hedge and the peace.", 95),
        ],
    ),
    (
        "Short ones",
        [
            ("Kiln", "Eighteen hours of fire in twelve minutes.", 12),
            ("The Lamplighter", "His round, one street at a time.", 9),
            ("Bread", "Flour, water, and a lot of waiting.", 14),
            ("Swifts", "They sleep while they fly.", 11),
            ("Knot", "A sailor ties one hand to the other.", 7),
            ("Fog", "A harbour that listens.", 10),
        ],
    ),
];
/// Films next to each other on the screen.
const SEEN: usize = 4;

fn tv(arena: &mut UiArena, cx: &Cx) -> NodeId {
    const UP: usize = 0;
    const RIGHT: usize = 1;
    const DOWN: usize = 2;
    const LEFT: usize = 3;
    const OK: usize = 4;
    let (row_key, col_key) = (key(cx.i, 1), key(cx.i, 2));
    let mut line = pick(arena, cx.i, 1, SHELVES.len(), 0);
    let mut col = pick(arena, cx.i, 2, 6, 0);
    let mut plays = flag(arena, cx.i, 3, false);
    if let Some(k) = asked(arena, cx.i, 0, 6) {
        match k {
            OK if !plays => {
                plays = true;
                arena.set_auto_f32(key(cx.i, 11), 0.0);
                arena.auto_state_action(toggle(cx.i, 3).id());
                if !flag(arena, cx.i, 10, false) {
                    arena.auto_state_action(toggle(cx.i, 10).id());
                }
            }
            OK => {
                arena.auto_state_action(toggle(cx.i, 10).id());
            }
            UP if !plays => line = line.saturating_sub(1),
            DOWN if !plays => line = (line + 1).min(SHELVES.len() - 1),
            RIGHT if !plays => col = (col + 1).min(5),
            LEFT if !plays => col = col.saturating_sub(1),
            UP | DOWN | RIGHT | LEFT => {}
            _ if plays => {
                plays = false;
                arena.auto_state_action(toggle(cx.i, 3).id());
            }
            _ => {}
        }
        arena.set_auto_int(row_key, line as i64);
        arena.set_auto_int(col_key, col as i64);
    }

    let app = if plays {
        film(arena, cx, line, col)
    } else {
        shelves(arena, cx, line, col)
    };
    let room = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    let device = ui!(arena, cx.t =>
        DeviceMockup(
            DeviceKind::Tv,
            app,
            id: key(cx.i, 20),
            screen_width: 900.0,
            screen_bg: Rgba::hex(0x090A0F),
            finish: finish(1),
            tilt: DeviceTilt::Flat,
            scale: (room / 736.0).min(1.0),
        )
    );
    let press = |k: usize| set(cx.i, 0, k + 1);
    let arrow = |arena: &mut UiArena, icon: IconKind, label: &str, k: usize| {
        let c = &cx.t.colors;
        let colors = (c.text, c.elevated);
        super::chat::round(arena, cx.t, (icon, label), colors, press(k))
    };
    let remote = ui!(arena, cx.t =>
        Row(
            wrap,
            items_center,
            justify_center,
            gap: 8.0,
            px: 14.0,
            py: 10.0,
            rounded: 26.0,
            bg: cx.t.colors.surface,
            border: (1.0, cx.t.colors.border),
            children: [
                arrow(arena, IconKind::ChevronLeft, "Left", LEFT),
                arrow(arena, IconKind::ChevronUp, "Up", UP),
                arrow(arena, IconKind::ChevronDown, "Down", DOWN),
                arrow(arena, IconKind::ChevronRight, "Right", RIGHT),
                Button(
                    "OK",
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Sm,
                    on_click: press(OK),
                ),
                Button(
                    "Back",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: press(5),
                ),
            ],
        )
    );
    let stage = wall(arena, cx, 2, 0.0, vec![device, remote]);
    page(arena, cx, vec![stage])
}

pub(super) const INK: Rgba = Rgba::rgba8(246, 247, 250, 255);
pub(super) const DIM: Rgba = Rgba::rgba8(168, 174, 188, 255);

fn shelves(arena: &mut UiArena, cx: &Cx, line: usize, col: usize) -> NodeId {
    let (title, about, minutes) = SHELVES[line].1[col];
    let (wide, gap) = (196.0, 16.0);
    ui!(arena, cx.t =>
        Column(
            w_full,
            h_full,
            px: 40.0,
            py: 26.0,
            gap: 18.0,
            clip,
            children: [
                Column(
                    gap: 6.0,
                    children: [
                        Text(title, color: INK, size: 38.0, weight: SemiBold),
                        Text(about, color: DIM, size: 17.0),
                        Text(format!("{minutes} min"), color: DIM, size: 14.0, weight: Medium),
                    ],
                ),
                for (r, (name, films)) in SHELVES.iter().enumerate() {
                    let here = r == line;
                    // The chosen film stays on the screen.
                    let first = if here { col.saturating_sub(SEEN - 1) } else { 0 };
                    let moved = arena.animate_spring(key(cx.i, 14 + r as u64), first as f32);
                    Column(
                        gap: 6.0,
                        children: [
                            Text(
                                *name,
                                color: if here { INK } else { DIM },
                                size: 16.0,
                                weight: SemiBold,
                            ),
                            Row(
                                gap: gap,
                                translate: (-moved * (wide + gap), 0.0),
                                children: [
                                    for (k, (title, ..)) in films.iter().enumerate() {
                                        let on = here && k == col;
                                        let big = arena.animate_spring(
                                            key(cx.i, 16) ^ (((r * 6 + k) as u64 + 1) << 40),
                                            f32::from(on),
                                        );
                                        Column(
                                            w: wide,
                                            shrink_0,
                                            gap: 5.0,
                                            scale: 1.0 + 0.05 * big,
                                            children: [
                                                Container(
                                                    w_full,
                                                    rounded: 15.0,
                                                    p: 3.0,
                                                    border: (3.0, INK.with_alpha(big.clamp(0.0, 1.0))),
                                                    child: scenery(arena, r * 6 + k, 104.0, 12.0),
                                                ),
                                                Text(
                                                    *title,
                                                    color: if on { INK } else { DIM },
                                                    size: 14.0,
                                                    weight: Medium,
                                                    no_wrap,
                                                ),
                                            ],
                                        )
                                    }
                                ],
                            ),
                        ],
                    )
                }
            ],
        )
    )
}

fn film(arena: &mut UiArena, cx: &Cx, line: usize, col: usize) -> NodeId {
    let (title, _, minutes) = SHELVES[line].1[col];
    let length = minutes as f32 * 60.0;
    let at = clock(arena, cx, 10, length);
    let runs = flag(arena, cx.i, 10, false);
    let icon = if runs {
        IconKind::Play
    } else {
        IconKind::Pause
    };
    let clock = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
    let time = format!("{} / {}", clock(at), clock(length));
    let done = (at / length).clamp(0.002, 0.998);
    let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
        ui!(arena, cx.t =>
            Container(grow: grow, basis_0, h_full, bg: color)
        )
    };
    let dark = Rgba::rgba8(0, 0, 0, 190);
    ui!(arena, cx.t =>
        Container(
            w_full,
            h_full,
            children: [
                Container(
                    absolute,
                    inset_all: 0.0,
                    child: scenery(arena, line * 6 + col, 560.0, 0.0),
                ),
                Column(
                    absolute,
                    inset: (None, Some(0.0), Some(0.0), Some(0.0)),
                    px: 40.0,
                    pt: 90.0,
                    pb: 30.0,
                    gap: 14.0,
                    bg_linear: (180.0, dark.with_alpha(0.0), dark),
                    children: [
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: 12.0,
                            children: [
                                Row(
                                    items_center,
                                    gap: 12.0,
                                    children: [
                                        Icon(icon, size: 24.0, color: INK),
                                        Text(title, color: INK, size: 26.0, weight: SemiBold),
                                    ],
                                ),
                                Text(time, color: INK, size: 15.0, weight: Medium),
                            ],
                        ),
                        Row(
                            w_full,
                            h: 6.0,
                            rounded: 3.0,
                            clip,
                            children: [
                                part(arena, done, INK),
                                part(arena, 1.0 - done, INK.with_alpha(0.3)),
                            ],
                        ),
                    ],
                ),
            ],
        )
    )
}
