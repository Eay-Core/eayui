//! An old picture that gets clean: three steps, and a line to pull between then and now.

use super::*;
use eayui_components::{ImageCompare, Switch, ui};
use eayui_core::{ImageId, auto_drag_action};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            414,
            "gallery-before-after",
            "Before and After",
            "Old Picture Before and After",
        ),
        (BlockCategory::Gallery, "Before and after"),
        "Pull the line across a picture that has been in a drawer for sixty years.",
        "Three steps can be switched on and off: the scratches, the colour and the light. The right side is painted again for every combination, and the left one stays as it was found.",
        &["image-compare", "switch"],
    ),
    restore,
)];

/// Steps of the work: name and what it does.
const STEPS: [(&str, &str); 3] = [
    ("Scratches", "Dust, folds and fingerprints"),
    ("Colour", "Back from brown"),
    ("Light", "Dark is dark again"),
];
const CLEAN: usize = 1;
const COLOUR: usize = 2;
const LIGHT: usize = 4;
const W: usize = 640;
const H: usize = 360;
const IMAGE: u64 = 0xB7_0000;

/// The picture after `steps`, painted when it is first needed.
fn picture(arena: &mut UiArena, steps: usize) -> ImageId {
    let id = ImageId(IMAGE + steps as u64);
    arena.images.ensure_with(id, || {
        let mut out = Vec::with_capacity(W * H * 4);
        for y in 0..H {
            for x in 0..W {
                let mut p = lake(x as f32 / W as f32, y as f32 / H as f32);
                if steps & COLOUR == 0 {
                    let grey = p[0] * 0.3 + p[1] * 0.59 + p[2] * 0.11;
                    p = [grey * 1.04, grey * 0.9, grey * 0.7];
                }
                if steps & LIGHT == 0 {
                    p = p.map(|v| 0.3 + v * 0.42);
                }
                if steps & CLEAN == 0 {
                    let worn = wear(x, y);
                    p = p.map(|v| v + (0.92 - v) * worn);
                }
                out.extend(p.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
                out.push(255);
            }
        }
        (W as u32, H as u32, out)
    });
    id
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

/// A lake between hills in the evening, `u` and `v` in `0.0..1.0`.
fn lake(u: f32, v: f32) -> [f32; 3] {
    const SHORE: f32 = 0.62;
    let water = v > SHORE;
    // The water shows the same evening upside down, in ripples.
    let ripple = if water {
        ((v - SHORE) * 260.0 + (u * 23.0).sin() * 1.6).sin() * 0.006
    } else {
        0.0
    };
    let (u, h) = if water {
        (u + ripple, SHORE - (v - SHORE) * 1.35)
    } else {
        (u, v)
    };
    let mut p = mix([0.13, 0.22, 0.45], [0.98, 0.66, 0.42], h / 0.58);
    let from_sun = ((u - 0.66) * 1.78).hypot(h - 0.4);
    p = mix(p, [1.0, 0.86, 0.62], 0.55 * (1.0 - from_sun / 0.42));
    p = mix(p, [1.0, 0.97, 0.86], (0.066 - from_sun) * 220.0);
    let hills = [
        (0.44, 0.05, 5.0, 0.4, [0.55, 0.42, 0.56]),
        (0.52, 0.045, 8.0, 2.1, [0.3, 0.3, 0.46]),
        (0.585, 0.03, 13.0, 4.4, [0.09, 0.17, 0.24]),
    ];
    for (top, tall, wide, from, color) in hills {
        let ridge = top - tall * ((u * wide + from).sin() + 0.4 * (u * wide * 2.7).sin());
        p = mix(p, color, (h - ridge) * 260.0);
    }
    if water {
        let deep = 0.22 + (v - SHORE) * 0.9;
        p = mix(p, [0.07, 0.16, 0.27], deep);
    }
    p
}

/// How much of the picture is rubbed off at a pixel.
fn wear(x: usize, y: usize) -> f32 {
    let dice = |a: usize, b: usize| {
        let n = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
        let n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
        ((n ^ (n >> 13)) & 0xFFFF) as f32 / 65_535.0
    };
    let mut worn = 0.08 * dice(x, y);
    // Specks of dust, one in some of the squares.
    let (cx, cy) = (x / 32, y / 32);
    if dice(cx, cy + 90) > 0.62 {
        let at = |d: f32| 6.0 + 20.0 * d;
        let dx = (x % 32) as f32 - at(dice(cx + 7, cy));
        let dy = (y % 32) as f32 - at(dice(cx, cy + 7));
        let r = 0.8 + 2.4 * dice(cx + 3, cy + 5);
        worn = worn.max((r - dx.hypot(dy) + 0.5).clamp(0.0, 0.85));
    }
    let (fx, fy) = (x as f32, y as f32);
    // Scratches, each a little askew and not the same along the way.
    for (from, lean, start, end) in [
        (92.0, 0.05, 0.0, 230.0),
        (214.0, -0.09, 70.0, 360.0),
        (391.0, 0.03, 0.0, 360.0),
        (408.0, 0.04, 120.0, 300.0),
        (566.0, -0.06, 0.0, 190.0),
    ] {
        if fy >= start && fy <= end {
            let off = (fx - from - lean * fy - (fy * 0.045).sin() * 1.5).abs();
            let faint = 0.35 + 0.5 * dice(from as usize, y / 9);
            worn = worn.max((1.2 - off).clamp(0.0, 1.0) * faint);
        }
    }
    // It was folded once.
    let fold = (fy - 206.0 - fx * 0.012).abs();
    worn.max((2.0 - fold).clamp(0.0, 1.0) * (0.45 + 0.4 * dice(x / 5, 3)))
}

fn restore(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let on = [0, 1, 2].map(|k| flag(arena, cx.i, 1 + k, true));
    let steps: usize = on
        .iter()
        .enumerate()
        .map(|(k, on)| usize::from(*on) << k)
        .sum();
    let at = arena.auto_ratio(key(cx.i, 0), 0.5);
    let (old, new) = (picture(arena, 0), picture(arena, steps));
    let wide = cx.w - if cx.narrow() { 34.0 } else { 58.0 };
    let high = (wide * H as f32 / W as f32).min(440.0);
    let compare = ui!(arena, t =>
        ImageCompare(
            old,
            new,
            size: (wide, high),
            labels: ("1964", "Today"),
            split: at,
            on_drag: Action::from_id(auto_drag_action(key(cx.i, 0))),
        )
    );
    let mut row = Vec::new();
    for (k, (name, sub)) in STEPS.iter().enumerate() {
        row.push(ui!(arena, t =>
            Row(
                grow: 1.0,
                basis: if cx.narrow() { wide } else { 0.0 },
                min_w: 0.0,
                items_center,
                gap: 12.0,
                p: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    two_lines(arena, t, name, sub),
                    Switch("", on[k], on_click: toggle(cx.i, 1 + k as u64)),
                ],
            )
        ));
    }
    let sub = match on.iter().filter(|on| **on).count() {
        0 => "Nothing done yet. Both sides are the same.".to_string(),
        3 => "All three steps are done.".to_string(),
        n => format!("{n} of 3 steps are done."),
    };
    let title = heading(arena, t, "The lake behind the workshop", &sub, 22.0);
    let row = ui!(arena, t => Row(w_full, wrap, gap: 12.0, children: [..row]));
    page(arena, cx, vec![title, compare, row])
}
