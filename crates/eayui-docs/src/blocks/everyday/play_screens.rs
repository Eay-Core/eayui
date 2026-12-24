//! Device mockups to play with: a TV with its remote, and a puzzle on a handheld console.

use super::carousel::clock;
use super::devices::{finish, finishes, wall};
use super::*;
use eayui_components::{DeviceKind, DeviceMockup, DeviceTilt};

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
        puzzle,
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
    let device = DeviceMockup::new(DeviceKind::Tv, app)
        .id(key(cx.i, 20))
        .screen_width(900.0)
        .screen_bg(Rgba::hex(0x090A0F))
        .finish(finish(1))
        .tilt(DeviceTilt::Flat)
        .scale((room / 736.0).min(1.0))
        .build(arena, cx.t);
    let press = |k: usize| set(cx.i, 0, k + 1);
    let arrow = |arena: &mut UiArena, icon: IconKind, label: &str, k: usize| {
        let c = &cx.t.colors;
        let colors = (c.text, c.elevated);
        super::chat::round(arena, cx.t, (icon, label), colors, press(k))
    };
    let keys = [
        arrow(arena, IconKind::ChevronLeft, "Left", LEFT),
        arrow(arena, IconKind::ChevronUp, "Up", UP),
        arrow(arena, IconKind::ChevronDown, "Down", DOWN),
        arrow(arena, IconKind::ChevronRight, "Right", RIGHT),
        button(arena, cx.t, "OK", ButtonVariant::Primary, press(OK)),
        button(arena, cx.t, "Back", ButtonVariant::Outline, press(5)),
    ];
    let remote = div()
        .row()
        .wrap()
        .items_center()
        .justify_center()
        .gap(8.0)
        .px(14.0)
        .py(10.0)
        .rounded(26.0)
        .bg(cx.t.colors.surface)
        .border(1.0, cx.t.colors.border)
        .children(keys)
        .build(arena);
    let stage = wall(arena, cx, 2, 0.0, vec![device, remote]);
    page(arena, cx, vec![stage])
}

const INK: Rgba = Rgba::rgba8(246, 247, 250, 255);
const DIM: Rgba = Rgba::rgba8(168, 174, 188, 255);

fn shelves(arena: &mut UiArena, cx: &Cx, line: usize, col: usize) -> NodeId {
    let (title, about, minutes) = SHELVES[line].1[col];
    let kids = [
        text_semibold(arena, title, INK, 38.0),
        text(arena, about, DIM, 17.0),
        text_medium(arena, format!("{minutes} min"), DIM, 14.0),
    ];
    let head = div().col().gap(6.0).children(kids).build(arena);
    let mut rows = vec![head];
    let (wide, gap) = (196.0, 16.0);
    for (r, (name, films)) in SHELVES.iter().enumerate() {
        let here = r == line;
        let name = text_semibold(arena, *name, if here { INK } else { DIM }, 16.0);
        // The chosen film stays on the screen.
        let first = if here {
            col.saturating_sub(SEEN - 1)
        } else {
            0
        };
        let moved = arena.animate_spring(key(cx.i, 14 + r as u64), first as f32);
        let mut posters = Vec::new();
        for (k, (title, ..)) in films.iter().enumerate() {
            let on = here && k == col;
            let big = arena.animate_spring(
                key(cx.i, 16) ^ (((r * 6 + k) as u64 + 1) << 40),
                f32::from(on),
            );
            let picture = scenery(arena, r * 6 + k, 104.0, 12.0);
            let label = text_medium(arena, *title, if on { INK } else { DIM }, 14.0);
            let label = text_no_wrap(arena, label);
            let picture = div()
                .w_full()
                .rounded(15.0)
                .p(3.0)
                .border(3.0, INK.with_alpha(big.clamp(0.0, 1.0)))
                .child(picture)
                .build(arena);
            posters.push(
                div()
                    .col()
                    .w(wide)
                    .shrink_0()
                    .gap(5.0)
                    .scale(1.0 + 0.05 * big)
                    .children([picture, label])
                    .build(arena),
            );
        }
        let strip = div()
            .row()
            .gap(gap)
            .translate(-moved * (wide + gap), 0.0)
            .children(posters)
            .build(arena);
        let shelf = [name, strip];
        rows.push(div().col().gap(6.0).children(shelf).build(arena));
    }
    div()
        .col()
        .w_full()
        .h_full()
        .px(40.0)
        .py(26.0)
        .gap(18.0)
        .clip()
        .children(rows)
        .build(arena)
}

fn film(arena: &mut UiArena, cx: &Cx, line: usize, col: usize) -> NodeId {
    let (title, _, minutes) = SHELVES[line].1[col];
    let length = minutes as f32 * 60.0;
    let at = clock(arena, cx, 10, length);
    let runs = flag(arena, cx.i, 10, false);
    let picture = scenery(arena, line * 6 + col, 560.0, 0.0);
    let picture = div().absolute().inset_all(0.0).child(picture).build(arena);
    let icon = if runs {
        IconKind::Play
    } else {
        IconKind::Pause
    };
    let icon = Icon::new(icon).size(24.0).color(INK).build(arena, cx.t);
    let name = text_semibold(arena, title, INK, 26.0);
    let clock = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
    let time = format!("{} / {}", clock(at), clock(length));
    let time = text_medium(arena, time, INK, 15.0);
    let name = group(arena, 12.0, vec![icon, name]);
    let words = spread(arena, vec![name, time]);
    let done = (at / length).clamp(0.002, 0.998);
    let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
        let part = div().grow(grow).basis_0().h_full().bg(color);
        part.build(arena)
    };
    let parts = [
        part(arena, done, INK),
        part(arena, 1.0 - done, INK.with_alpha(0.3)),
    ];
    let bar = div()
        .row()
        .w_full()
        .h(6.0)
        .rounded(3.0)
        .clip()
        .children(parts)
        .build(arena);
    let dark = Rgba::rgba8(0, 0, 0, 190);
    let foot = div()
        .absolute()
        .inset(None, Some(0.0), Some(0.0), Some(0.0))
        .col()
        .px(40.0)
        .pt(90.0)
        .pb(30.0)
        .gap(14.0)
        .bg_linear(180.0, dark.with_alpha(0.0), dark)
        .children([words, bar])
        .build(arena);
    div()
        .w_full()
        .h_full()
        .children([picture, foot])
        .build(arena)
}

const WIDE: usize = 8;
/// `#` wall, `.` spot, `$` lamp, `@` you.
const ROOMS: [[&str; 6]; 3] = [
    [
        "########", "#   .  #", "# $ #  #", "# @ $ .#", "#      #", "########",
    ],
    [
        "########", "#  .  ##", "# ##$$ #", "#     .#", "# @$.# #", "########",
    ],
    [
        "########", "# $   .#", "#. # # #", "#  $.$ #", "#   ##@#", "########",
    ],
];

/// Where you and the three lamps are, in cells from the top left. A room with two lamps keeps
/// the third outside, at `NOWHERE`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Spots {
    me: usize,
    lamps: [usize; 3],
}

const NOWHERE: usize = 63;

fn cell(room: usize, at: usize) -> u8 {
    ROOMS[room][at / WIDE].as_bytes()[at % WIDE]
}

impl Spots {
    fn start(room: usize) -> Self {
        let mut spots = Self {
            me: 0,
            lamps: [NOWHERE; 3],
        };
        let mut n = 0;
        for at in 0..WIDE * 6 {
            match cell(room, at) {
                b'@' => spots.me = at,
                b'$' => {
                    spots.lamps[n] = at;
                    n += 1;
                }
                _ => {}
            }
        }
        spots
    }

    /// One step up, right, down or left. A lamp in the way moves along if the cell behind it
    /// is free. `None` when the way is blocked.
    fn step(mut self, room: usize, way: usize) -> Option<Self> {
        let by = [-(WIDE as isize), 1, WIDE as isize, -1][way];
        let next = |at: usize| at.wrapping_add_signed(by);
        // The walls around a room keep every step inside it.
        let to = next(self.me);
        if cell(room, to) == b'#' {
            return None;
        }
        if let Some(k) = self.lamps.iter().position(|l| *l == to) {
            let behind = next(to);
            if cell(room, behind) == b'#' || self.lamps.contains(&behind) {
                return None;
            }
            self.lamps[k] = behind;
        }
        self.me = to;
        Some(self)
    }

    fn done(self, room: usize) -> bool {
        self.lamps
            .iter()
            .all(|l| *l == NOWHERE || cell(room, *l) == b'.')
    }

    /// Six bits for each place, plus one so that `0` means a room that was not entered yet.
    fn pack(self) -> i64 {
        let [a, b, c] = self.lamps;
        ((self.me | a << 6 | b << 12 | c << 18) + 1) as i64
    }

    fn unpack(n: i64) -> Option<Self> {
        let n = usize::try_from(n).ok()?.checked_sub(1)?;
        let part = |k: usize| n >> (6 * k) & 63;
        Some(Self {
            me: part(0),
            lamps: [part(1), part(2), part(3)],
        })
    }
}

fn puzzle(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (spots_key, steps_key) = (key(cx.i, 2), key(cx.i, 3));
    let mut room = pick(arena, cx.i, 1, ROOMS.len(), 0);
    let kept = arena.auto_int(spots_key, 0, 0, i64::MAX);
    let mut spots = Spots::unpack(kept).unwrap_or_else(|| Spots::start(room));
    let mut steps = arena.auto_int(steps_key, 0, 0, i64::MAX);
    match asked(arena, cx.i, 0, 5) {
        Some(4) => {
            if spots.done(room) {
                room = (room + 1) % ROOMS.len();
                arena.set_auto_int(key(cx.i, 1), room as i64);
            }
            spots = Spots::start(room);
            steps = 0;
        }
        Some(way) if !spots.done(room) => {
            if let Some(next) = spots.step(room, way) {
                spots = next;
                steps += 1;
            }
        }
        _ => {}
    }
    arena.set_auto_int(spots_key, spots.pack());
    arena.set_auto_int(steps_key, steps);

    let metal = pick(arena, cx.i, 4, 4, 3);
    let app = room_view(arena, cx, room, spots, steps);
    let wide = cx.w - if cx.narrow() { 48.0 } else { 104.0 };
    let device = DeviceMockup::new(DeviceKind::Handheld, app)
        .id(key(cx.i, 20))
        .screen_width(560.0)
        .screen_bg(Rgba::hex(0x14162A))
        .finish(finish(metal))
        .tilt(DeviceTilt::Flat)
        .on_pad([0, 1, 2, 3].map(|k| set(cx.i, 0, k + 1)), set(cx.i, 0, 5))
        .scale((wide / 722.0).min(1.1))
        .build(arena, cx.t);
    let stage = wall(arena, cx, 0, 0.0, vec![device]);
    let hint = muted(
        arena,
        cx.t,
        "The pad moves you, the coloured key starts over",
    );
    let metals = finishes(arena, cx, 4, metal);
    let tools = wrapped(arena, 12.0, vec![metals, hint]);
    page(arena, cx, vec![stage, tools])
}

fn room_view(arena: &mut UiArena, cx: &Cx, room: usize, spots: Spots, steps: i64) -> NodeId {
    const SIDE: f32 = 46.0;
    let (stone, floor) = (Rgba::hex(0x3A3F6B), Rgba::hex(0x20233F));
    let warm = Rgba::hex(0xFFC46B);
    let place = |at: usize, inset: f32| {
        let (x, y) = ((at % WIDE) as f32 * SIDE, (at / WIDE) as f32 * SIDE);
        let side = SIDE - 2.0 * inset;
        div()
            .absolute()
            .inset(Some(y + inset), None, None, Some(x + inset))
            .w(side)
            .h(side)
    };
    let mut kids = Vec::new();
    for at in 0..WIDE * 6 {
        let wall = cell(room, at) == b'#';
        let color = if wall { stone } else { floor };
        kids.push(place(at, 1.0).rounded(6.0).bg(color).build(arena));
        if cell(room, at) == b'.' {
            let ring = place(at, 13.0).rounded(10.0);
            kids.push(ring.border(3.0, warm.with_alpha(0.8)).build(arena));
        }
    }
    // Lamps and you glide from cell to cell.
    let piece = |arena: &mut UiArena, n: u64, at: usize, inset: f32| {
        let id = key(cx.i, 5) ^ ((room as u64 * 8 + n + 1) << 40);
        let x = arena.animate_spring(id, (at % WIDE) as f32 * SIDE);
        let y = arena.animate_spring(id ^ 0x5A, (at / WIDE) as f32 * SIDE);
        place(0, inset).translate(x, y)
    };
    for (n, at) in spots.lamps.into_iter().enumerate() {
        if at == NOWHERE {
            continue;
        }
        let lit = cell(room, at) == b'.';
        let color = if lit { warm } else { Rgba::hex(0x8C6A4A) };
        let glyph = Icon::new(IconKind::Lightbulb).size(20.0);
        let glyph = glyph.color(Rgba::hex(0x241A10)).build(arena, cx.t);
        let mut lamp = piece(arena, n as u64, at, 5.0)
            .row()
            .items_center()
            .justify_center()
            .rounded(9.0)
            .bg(color)
            .child(glyph);
        if lit {
            lamp = lamp.shadow(18.0, 0.0, warm.with_alpha(0.55));
        }
        kids.push(lamp.build(arena));
    }
    let eyes = [0, 1].map(|_| div().w(5.0).h(9.0).rounded(2.5).bg(Rgba::hex(0x10243A)));
    let eyes = eyes.map(|e| e.build(arena));
    let me = piece(arena, 5, spots.me, 7.0)
        .row()
        .items_center()
        .justify_center()
        .gap(6.0)
        .rounded(16.0)
        .bg(Rgba::hex(0x5FD0FF))
        .children(eyes);
    kids.push(me.build(arena));
    let board = div()
        .w(SIDE * WIDE as f32)
        .h(SIDE * 6.0)
        .shrink_0()
        .children(kids)
        .build(arena);

    let done = spots.done(room);
    let (title, sub) = match (done, room + 1 == ROOMS.len()) {
        (false, _) => ("Lights out", "Push each lamp onto a ring."),
        (true, false) => ("Lit!", "The coloured key opens the next room."),
        (true, true) => ("All lit!", "The coloured key starts from the first room."),
    };
    let words = [
        text_medium(arena, format!("Room {} of 3", room + 1), DIM, 14.0),
        text_semibold(arena, title, if done { warm } else { INK }, 24.0),
        text(arena, sub, DIM, 14.0),
        text_semibold(arena, format!("Steps: {steps}"), INK, 16.0),
    ];
    let words = column(arena, 1.0, 10.0, words.to_vec());
    div()
        .row()
        .w_full()
        .h_full()
        .items_center()
        .p(20.0)
        .gap(20.0)
        .children([board, words])
        .build(arena)
}

#[cfg(test)]
mod room_checks {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_room_can_be_lit() {
        for room in 0..ROOMS.len() {
            let start = Spots::start(room);
            let lamps = start.lamps.iter().filter(|l| **l != NOWHERE).count();
            let rings = (0..WIDE * 6).filter(|at| cell(room, *at) == b'.').count();
            assert_eq!(lamps, rings, "room {room}");
            assert_eq!(Spots::unpack(start.pack()), Some(start));
            let mut seen = HashSet::from([start]);
            let mut edge = vec![start];
            let mut steps = 0;
            while !edge.iter().any(|s| s.done(room)) {
                assert!(!edge.is_empty(), "room {room} has no solution");
                let next = edge
                    .iter()
                    .flat_map(|s| (0..4).filter_map(|w| s.step(room, w)));
                edge = next.filter(|s| seen.insert(*s)).collect();
                steps += 1;
            }
            assert!(steps >= 8, "room {room} takes only {steps} steps");
        }
    }
}
