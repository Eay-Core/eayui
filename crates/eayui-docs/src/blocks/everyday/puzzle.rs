//! Puzzle on a handheld: three small rooms of lamps to push onto their spots.

use super::devices::{finish, finishes, wall};
use super::play_screens::{DIM, INK};
use super::*;
use eayui_components::{DeviceKind, DeviceMockup, DeviceTilt, ui};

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

pub(super) fn puzzle(arena: &mut UiArena, cx: &Cx) -> NodeId {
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
    let device = ui!(arena, cx.t =>
        DeviceMockup(
            DeviceKind::Handheld,
            app,
            id: key(cx.i, 20),
            screen_width: 560.0,
            screen_bg: Rgba::hex(0x14162A),
            finish: finish(metal),
            tilt: DeviceTilt::Flat,
            on_pad: ([0, 1, 2, 3].map(|k| set(cx.i, 0, k + 1)), set(cx.i, 0, 5)),
            scale: (wide / 722.0).min(1.1),
        )
    );
    let stage = wall(arena, cx, 0, 0.0, vec![device]);
    let tools = ui!(arena, cx.t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 12.0,
            children: [
                finishes(arena, cx, 4, metal),
                Text(
                    "The pad moves you, the coloured key starts over",
                    color: cx.t.colors.text_muted,
                    size: 12.0,
                ),
            ],
        )
    );
    page(arena, cx, vec![stage, tools])
}

fn room_view(arena: &mut UiArena, cx: &Cx, room: usize, spots: Spots, steps: i64) -> NodeId {
    const SIDE: f32 = 46.0;
    let (stone, floor) = (Rgba::hex(0x3A3F6B), Rgba::hex(0x20233F));
    let warm = Rgba::hex(0xFFC46B);
    let side = |inset: f32| SIDE - 2.0 * inset;
    let mut kids = Vec::new();
    for at in 0..WIDE * 6 {
        let wall = cell(room, at) == b'#';
        let (x, y) = ((at % WIDE) as f32 * SIDE, (at / WIDE) as f32 * SIDE);
        kids.push(ui!(arena =>
            Container(
                absolute,
                inset: (Some(y + 1.0), None, None, Some(x + 1.0)),
                w: side(1.0),
                h: side(1.0),
                rounded: 6.0,
                bg: if wall { stone } else { floor },
            )
        ));
        if cell(room, at) == b'.' {
            kids.push(ui!(arena =>
                Container(
                    absolute,
                    inset: (Some(y + 13.0), None, None, Some(x + 13.0)),
                    w: side(13.0),
                    h: side(13.0),
                    rounded: 10.0,
                    border: (3.0, warm.with_alpha(0.8)),
                )
            ));
        }
    }
    // Lamps and you glide from cell to cell.
    let glide = |arena: &mut UiArena, n: u64, at: usize| {
        let id = key(cx.i, 5) ^ ((room as u64 * 8 + n + 1) << 40);
        let x = arena.animate_spring(id, (at % WIDE) as f32 * SIDE);
        let y = arena.animate_spring(id ^ 0x5A, (at / WIDE) as f32 * SIDE);
        (x, y)
    };
    for (n, at) in spots.lamps.into_iter().enumerate() {
        if at == NOWHERE {
            continue;
        }
        let lit = cell(room, at) == b'.';
        let (x, y) = glide(arena, n as u64, at);
        kids.push(ui!(arena, cx.t =>
            Row(
                absolute,
                inset: (Some(5.0), None, None, Some(5.0)),
                w: side(5.0),
                h: side(5.0),
                translate: (x, y),
                items_center,
                justify_center,
                rounded: 9.0,
                bg: if lit { warm } else { Rgba::hex(0x8C6A4A) },
                if lit { shadow: (18.0, 0.0, warm.with_alpha(0.55)) },
                child: Icon(IconKind::Lightbulb, size: 20.0, color: Rgba::hex(0x241A10)),
            )
        ));
    }
    let (x, y) = glide(arena, 5, spots.me);
    kids.push(ui!(arena =>
        Row(
            absolute,
            inset: (Some(7.0), None, None, Some(7.0)),
            w: side(7.0),
            h: side(7.0),
            translate: (x, y),
            items_center,
            justify_center,
            gap: 6.0,
            rounded: 16.0,
            bg: Rgba::hex(0x5FD0FF),
            children: [
                for _ in 0..2 {
                    Container(w: 5.0, h: 9.0, rounded: 2.5, bg: Rgba::hex(0x10243A))
                }
            ],
        )
    ));

    let done = spots.done(room);
    let (title, sub) = match (done, room + 1 == ROOMS.len()) {
        (false, _) => ("Lights out", "Push each lamp onto a ring."),
        (true, false) => ("Lit!", "The coloured key opens the next room."),
        (true, true) => ("All lit!", "The coloured key starts from the first room."),
    };
    ui!(arena, cx.t =>
        Row(
            w_full,
            h_full,
            items_center,
            p: 20.0,
            gap: 20.0,
            children: [
                Container(w: SIDE * WIDE as f32, h: SIDE * 6.0, shrink_0, children: [..kids]),
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 10.0,
                    children: [
                        Text(
                            format!("Room {} of 3", room + 1),
                            color: DIM,
                            size: 14.0,
                            weight: Medium,
                        ),
                        Text(
                            title,
                            color: if done { warm } else { INK },
                            size: 24.0,
                            weight: SemiBold,
                        ),
                        Text(sub, color: DIM, size: 14.0),
                        Text(format!("Steps: {steps}"), color: INK, size: 16.0, weight: SemiBold),
                    ],
                ),
            ],
        )
    )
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
