//! The board of a railway station, and where the chosen train goes.

use super::*;
use eayui_components::{FlipBoard, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            407,
            "map-departures",
            "Departures",
            "Departure Board with Every Stop",
        ),
        (BlockCategory::Map, "Departures"),
        "The next five trains on flaps, and the stops of the one you choose.",
        "Let five minutes pass and the board moves up: only the letters that change fall over. A late train stays on the board until it is really gone.",
        &["flip-board", "badge", "button"],
    ),
    board,
)];

/// Minute after two o'clock, place, platform, minutes late, and the stops with their minutes.
type Train = (
    usize,
    &'static str,
    &'static str,
    usize,
    &'static [(&'static str, usize)],
);

const TRAINS: [Train; 8] = [
    (
        4,
        "SALTMARSH",
        "3",
        0,
        &[("Mill Lane", 6), ("Fernhill", 14), ("Saltmarsh", 31)],
    ),
    (
        7,
        "OLD BRIDGE",
        "1",
        6,
        &[("Northgate", 5), ("Old Bridge", 18)],
    ),
    (
        15,
        "LAKESIDE",
        "4",
        0,
        &[
            ("Fernhill", 9),
            ("Quarry", 21),
            ("Pinewood", 34),
            ("Lakeside", 47),
        ],
    ),
    (
        19,
        "HARBOUR",
        "2",
        0,
        &[("Fish Market", 4), ("Harbour", 11)],
    ),
    (
        26,
        "NORTHGATE",
        "1",
        3,
        &[("Mill Lane", 6), ("Northgate", 13)],
    ),
    (
        34,
        "SALTMARSH",
        "3",
        0,
        &[("Mill Lane", 6), ("Fernhill", 14), ("Saltmarsh", 31)],
    ),
    (
        41,
        "OLD BRIDGE",
        "1",
        0,
        &[("Northgate", 5), ("Old Bridge", 18)],
    ),
    (
        52,
        "HARBOUR",
        "2",
        0,
        &[("Fish Market", 4), ("Harbour", 11)],
    ),
];
/// Times the clock can be moved on before the last train is gone.
const STEPS: usize = 12;

/// A minute after two o'clock as a time of day.
fn hour(minute: usize) -> String {
    format!("{}:{:02}", 14 + minute / 60, minute % 60)
}

fn board(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let step = pick(arena, cx.i, 0, STEPS, 0);
    let chosen = pick(arena, cx.i, 1, TRAINS.len(), 0);
    let now = 1 + step * 5;
    let gone = |k: usize| TRAINS[k].0 + TRAINS[k].3 < now;
    let next: Vec<usize> = (0..TRAINS.len()).filter(|&k| !gone(k)).take(5).collect();
    // The flaps are about 12 times as wide as they are high, and the words need their room.
    let size = if cx.narrow() {
        20.0
    } else {
        (((cx.w - 82.0) * 0.63 - 95.0) / 12.0).clamp(18.0, 25.0)
    };

    let mut left = Vec::new();
    for &k in &next {
        let (minute, place, platform, late, _) = TRAINS[k];
        let wait = minute + late - now;
        let (words, color) = match (wait, late) {
            (0..=3, _) => ("Boarding".to_string(), c.success),
            (_, 0) => ("On time".to_string(), c.text_muted),
            _ => (format!("{late} min late"), c.warning),
        };
        let words = ui!(arena, t =>
            Text(words, color: color, size: 12.0, weight: Medium, no_wrap)
        );
        let flaps = ui!(arena, t =>
            Row(
                items_center,
                shrink_0,
                gap: 10.0,
                children: [
                    FlipBoard(hour(minute), size: size),
                    FlipBoard(place, size: size, places: 10),
                    FlipBoard(platform, size: size),
                ],
            )
        );
        let row = if cx.narrow() {
            ui!(arena, t => Column(gap: 6.0, children: [flaps, words]))
        } else {
            ui!(arena, t =>
                Row(w_full, items_center, justify_between, gap: 12.0, children: [flaps, words])
            )
        };
        let label = format!("{} to {place}, platform {platform}", hour(minute));
        left.push(choice(
            arena,
            t,
            (&label, k == chosen),
            vec![row],
            set(cx.i, 1, k),
        ));
    }
    if next.is_empty() {
        left.push(ui!(arena, t =>
            Text("That was the last train.", color: c.text_muted, size: 13.0)
        ));
    }

    let (minute, place, platform, late, stops) = TRAINS[chosen];
    let leaves = minute + late;
    let sub = if gone(chosen) {
        format!("Left at {}", hour(leaves))
    } else {
        format!(
            "Platform {platform}, leaves in {} min",
            (leaves - now).max(1)
        )
    };
    let title = stops.last().map_or(place, |s| s.0);
    let mut right = vec![heading(arena, t, title, &sub, 18.0)];
    for (n, (stop, after)) in [("Central", 0)].iter().chain(stops).enumerate() {
        let at = leaves + after;
        let passed = at < now;
        let ink = if passed { c.text_muted } else { c.text };
        let dot = if passed { c.border_strong } else { c.accent };
        right.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Column(
                        w: 12.0,
                        shrink_0,
                        items_center,
                        children: [
                            if n > 0 {
                                Container(
                                    absolute,
                                    inset: (Some(-24.0), None, None, Some(5.0)),
                                    w: 2.0,
                                    h: 24.0,
                                    bg: c.border_strong,
                                )
                            }
                            Container(w: 12.0, h: 12.0, rounded: 6.0, bg: dot),
                        ],
                    ),
                    Row(
                        grow: 1.0,
                        child: Text(*stop, color: ink, size: 13.5, weight: Medium),
                    ),
                    Text(hour(at), color: ink, size: 12.0, family: Mono, no_wrap),
                ],
            )
        ));
    }
    if late > 0 {
        right.push(ui!(arena, t =>
            Row(child: Badge(format!("{late} minutes late"), tone: BadgeTone::Warning))
        ));
    }

    let last = step + 1 == STEPS;
    let (label, icon, act) = if last {
        ("Start again", IconKind::RotateCcw, set(cx.i, 0, 0))
    } else {
        (
            "Five minutes later",
            IconKind::Clock,
            set(cx.i, 0, step + 1),
        )
    };
    let top = ui!(arena, t =>
        Row(
            w_full,
            wrap,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Row(
                    items_center,
                    gap: 12.0,
                    children: [
                        tile(arena, t, IconKind::Train, c.accent, 40.0),
                        Column(
                            gap: 2.0,
                            children: [
                                Text("Central Station", color: c.text, size: 20.0, weight: SemiBold),
                                Text(
                                    format!("Departures, it is {}", hour(now)),
                                    color: c.text_muted,
                                    size: 13.0,
                                ),
                            ],
                        ),
                    ],
                ),
                Button(
                    label,
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    leading_icon: icon,
                    on_click: act,
                ),
            ],
        )
    );
    let right = card(arena, cx, right);
    let body = split(arena, cx, (left, 1.7), (vec![right], 1.0));
    page(arena, cx, vec![top, body])
}
