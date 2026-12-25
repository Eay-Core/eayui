//! A drum machine: four rows of sixteen steps and a light that runs along them.

use super::super::navbar::{ask, put};
use super::carousel::clock;
use super::music::play_button;
use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            416,
            "music-beats",
            "Drum Machine",
            "Drum Machine with Sixteen Steps",
        ),
        (BlockCategory::Music, "Making"),
        "Four drums, sixteen steps, three speeds.",
        "Tap the steps to write a beat and press play to see it run. Start from one of the three patterns or from nothing. It shows the beat and makes no sound: hook your own player to the step that lights up.",
        &["button", "icon"],
    ),
    machine,
)];

const STEPS: usize = 16;
const DRUMS: [&str; 4] = ["Kick", "Snare", "Hat", "Clap"];
/// Name and one mask for each drum. The lowest bit is the first step.
const PATTERNS: [(&str, [usize; 4]); 4] = [
    ("Straight", [0x1111, 0x1010, 0x5555, 0x0000]),
    ("Broken", [0x0425, 0x1010, 0x5555, 0x8000]),
    ("Busy", [0x2449, 0x9010, 0xFFFF, 0x1010]),
    ("Nothing", [0; 4]),
];
/// Beats in a minute.
const SPEEDS: [usize; 3] = [84, 104, 126];

fn machine(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if let Some(p) = asked(arena, cx.i, 8, PATTERNS.len()) {
        for (k, mask) in PATTERNS[p].1.iter().enumerate() {
            put(arena, cx.i, k as u64, *mask);
        }
    }
    let start = PATTERNS[0].1;
    let masks: [usize; 4] =
        std::array::from_fn(|k| pick(arena, cx.i, k as u64, 1 << STEPS, start[k]));
    let speed = pick(arena, cx.i, 4, SPEEDS.len(), 1);
    // It plays until somebody stops it, four steps to a beat.
    let at = clock(arena, cx, 5, f32::MAX);
    let playing = flag(arena, cx.i, 5, false);
    let now = (at * SPEEDS[speed] as f32 / 15.0) as usize % STEPS;

    let narrow = cx.narrow();
    let high = if narrow { 34.0 } else { 44.0 };
    // A phone gets the sixteen steps in two halves.
    let (starts, wide): (&[usize], usize) = if narrow { (&[0, 8], 8) } else { (&[0], STEPS) };
    let mut rows = Vec::new();
    for &first in starts {
        for (k, drum) in DRUMS.iter().enumerate() {
            let color = c.chart[k];
            let mut pads = Vec::new();
            for s in first..first + wide {
                let on = masks[k] >> s & 1 == 1;
                let lit = playing && s == now;
                let bg = match (on, lit) {
                    (true, true) => color.lerp(Rgba::hex(0xFFFFFF), 0.45),
                    (true, false) => color,
                    (false, true) => c.border_strong,
                    // Every other beat is a little darker, to count by.
                    _ if s / 4 % 2 == 0 => c.elevated,
                    _ => c.hover,
                };
                let act = set(cx.i, k as u64, masks[k] ^ (1 << s));
                let label = format!("{drum}, step {}", s + 1);
                pads.push(ui!(arena, t =>
                    Container(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        h: high,
                        rounded: t.radius.sm,
                        bg: bg,
                        border: (1.0, if on { color } else { c.border }),
                        cursor: CursorStyle::Pointer,
                        press_effect: act,
                        on_click: act,
                        accessible: Accessible::new(AccessRole::Button, label).selected(on),
                    )
                ));
            }
            rows.push(ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: if narrow { 4.0 } else { 5.0 },
                    children: [
                        Container(
                            w: if narrow { 44.0 } else { 58.0 },
                            shrink_0,
                            child: Text(*drum, color: c.text_secondary, size: 12.5, weight: Medium),
                        ),
                        ..pads,
                    ],
                )
            ));
        }
        if narrow && first == 0 {
            rows.push(rule(arena, t));
        }
    }
    let pads = card(arena, cx, rows);

    let mut speeds = Vec::new();
    for (k, bpm) in SPEEDS.iter().enumerate() {
        speeds.push(chip(
            arena,
            t,
            &format!("{bpm} bpm"),
            k == speed,
            set(cx.i, 4, k),
        ));
    }
    let mut patterns = Vec::new();
    for (k, (name, want)) in PATTERNS.iter().enumerate() {
        patterns.push(chip(arena, t, name, masks == *want, ask(cx.i, 8, k)));
    }
    let hits: u32 = masks.iter().map(|m| m.count_ones()).sum();
    let sub = match (playing, hits) {
        (_, 0) => "Tap a step to begin.".to_string(),
        (true, _) => format!("Step {} of {STEPS}", now + 1),
        (_, 1) => "1 hit in a bar".to_string(),
        (_, n) => format!("{n} hits in a bar"),
    };
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 14.0,
            children: [
                play_button(arena, cx, 5),
                heading(arena, t, "Night shift", &sub, 20.0),
            ],
        )
    );
    let under = ui!(arena, t =>
        Row(
            w_full,
            wrap,
            justify_between,
            gap: 14.0,
            children: [
                Row(wrap, gap: 8.0, children: [..patterns]),
                Row(wrap, gap: 8.0, children: [..speeds]),
            ],
        )
    );
    page(arena, cx, vec![top, pads, under])
}
