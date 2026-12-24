//! Logos: a wall that talks back, and two strips that pass by. The marks are drawn.

use super::*;
use eayui_components::Marquee;
use eayui_components::ui;
use eayui_core::{Canvas, CanvasPainter};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (374, "logos-wall", "Logo Wall", "Logo Wall with Voices"),
            (BlockCategory::Logos, "Walls"),
            "Eight marks in one grey, and a sentence behind each.",
            "The chosen mark gets its colour, and the words change below without moving the page.",
            &["canvas"],
        ),
        wall,
    ),
    (
        entry(
            (375, "logos-strip", "Logo Strip", "Logo Strips that Pass By"),
            (BlockCategory::Logos, "Strips"),
            "Two rows of marks, moving against each other.",
            "They can be held with a button and stand still for people who asked for less motion.",
            &["canvas", "button"],
        ),
        strip,
    ),
];

/// Name, colour, somebody there, and what they say.
const FIRMS: [(&str, u32, &str, &str); 8] = [
    (
        "Halvard",
        0x3B7BC2,
        "Ida Holm, workshop lead",
        "We hung forty of them and nobody has asked for the old light since.",
    ),
    (
        "Orbita",
        0x8A5CC7,
        "Lucia Vega, studio",
        "The only lamp our photographers do not switch off.",
    ),
    (
        "Tern & Co",
        0xD0694A,
        "Paul Brandt, buyer",
        "Two broken in shipping, two replaced by Friday. That was it.",
    ),
    (
        "Kiln Eight",
        0xC98A2E,
        "Marek Dvorak, potter",
        "I tried to find the seam and gave up.",
    ),
    (
        "Mossline",
        0x3E8E5A,
        "Tove Berg, repairs",
        "Everything comes apart with one screwdriver.",
    ),
    (
        "Fold",
        0x2F9C9C,
        "Kenji Mori, packaging",
        "Their box is better than ours, and boxes are what we do.",
    ),
    (
        "Nightferry",
        0x4C5FD0,
        "Greta Falk, captain",
        "Warm enough to read by, dark enough to see the coast.",
    ),
    (
        "Petal",
        0xC74F86,
        "Sofia Conti, florist",
        "It makes the tulips look like they were painted.",
    ),
];

/// The mark of firm `k`, drawn in `color`.
fn mark(arena: &mut UiArena, k: usize, side: f32, color: Rgba) -> NodeId {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let u = side / 24.0;
    let soft = color.with_alpha(color.a * 0.5);
    Canvas::new(side, side)
        .paint(|p| {
            let at = |x: f32, y: f32| (x * u, y * u);
            let bar = |p: &mut CanvasPainter, [x, y, w, h]: [f32; 4], r: f32, c: Rgba| {
                p.fill_rounded_rect([x * u, y * u, w * u, h * u], r * u, c);
            };
            match k {
                0 => {
                    bar(p, [3.0, 3.0, 5.0, 18.0], 1.0, color);
                    bar(p, [16.0, 3.0, 5.0, 18.0], 1.0, color);
                    bar(p, [8.0, 9.5, 8.0, 5.0], 0.0, soft);
                }
                1 => {
                    p.arc(at(12.0, 12.0), 10.0 * u, 7.0 * u, 0.6, TAU - 1.3, color);
                    p.arc(at(12.0, 12.0), 3.5 * u, 0.0, 0.0, TAU, color);
                    p.arc(at(19.5, 13.2), 2.4 * u, 0.0, 0.0, TAU, color);
                }
                2 => {
                    p.triangle(at(2.0, 6.0), at(13.0, 9.0), at(11.0, 19.0), color);
                    p.triangle(at(22.0, 4.0), at(13.0, 9.0), at(11.0, 19.0), soft);
                }
                3 => {
                    p.arc(at(12.0, 7.6), 5.0 * u, 2.0 * u, 0.0, TAU, color);
                    p.arc(at(12.0, 16.2), 5.8 * u, 2.4 * u, 0.0, TAU, color);
                }
                4 => {
                    for (x, h) in [(3.0, 8.0), (8.0, 14.0), (13.0, 18.0), (18.0, 11.0)] {
                        bar(
                            p,
                            [x, 21.0 - h, 3.5, h],
                            1.7,
                            if h > 12.0 { color } else { soft },
                        );
                    }
                }
                5 => {
                    p.triangle(at(3.0, 3.0), at(21.0, 3.0), at(3.0, 21.0), color);
                    p.triangle(at(21.0, 9.0), at(21.0, 21.0), at(9.0, 21.0), soft);
                }
                6 => {
                    p.arc(at(12.0, 11.0), 9.0 * u, 0.0, PI, PI, color);
                    bar(p, [3.0, 13.5, 18.0, 2.6], 1.3, color);
                    bar(p, [6.0, 18.4, 12.0, 2.6], 1.3, soft);
                }
                _ => {
                    for q in 0..4 {
                        let a = q as f32 * FRAC_PI_2;
                        let mid = at(12.0 + 5.2 * a.cos(), 12.0 + 5.2 * a.sin());
                        let c = if q % 2 == 0 { color } else { soft };
                        p.arc(mid, 5.0 * u, 0.0, 0.0, TAU, c);
                    }
                }
            }
        })
        .build(arena)
}

fn wall(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, FIRMS.len(), 0);
    let title = heading(
        arena,
        t,
        "In good rooms",
        "Eight places that switched. Tap one to hear why.",
        21.0,
    );
    let all: Vec<usize> = (0..FIRMS.len()).collect();
    let lines = ui!(arena, t =>
        Column(
            w_full,
            gap: 12.0,
            children: [
                for line in all.chunks(if cx.narrow() { 2 } else { 4 }) {
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            for &k in line {
                                let on = k == now;
                                let lit =
                                    arena.animate_spring(key(cx.i, 1 + k as u64), f32::from(on));
                                let lit = lit.clamp(0.0, 1.0);
                                let color = c.text_muted.lerp(Rgba::hex(FIRMS[k].1), lit);
                                Row(
                                    grow: 1.0,
                                    basis_0,
                                    min_w: 0.0,
                                    h: 84.0,
                                    items_center,
                                    justify_center,
                                    gap: 10.0,
                                    rounded: t.radius.lg,
                                    bg: c.surface,
                                    border: (1.0, c.border.lerp(Rgba::hex(FIRMS[k].1), lit)),
                                    hover_bg: c.hover,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(cx.i, 0, k),
                                    accessible: Accessible::new(AccessRole::Button, FIRMS[k].0).selected(on),
                                    children: [
                                        mark(arena, k, 26.0, color),
                                        Text(
                                            FIRMS[k].0,
                                            color: c.text_muted.lerp(c.text, lit),
                                            size: 15.0,
                                            weight: SemiBold,
                                            no_wrap,
                                        ),
                                    ],
                                )
                            }
                        ],
                    )
                }
            ],
        )
    );
    let (firm, _, who, words) = FIRMS[now];
    let name = who.split(',').next().unwrap_or(who);
    let voice = ui!(arena, t =>
        Column(
            w_full,
            min_h: if cx.narrow() { 170.0 } else { 104.0 },
            justify_between,
            gap: 16.0,
            children: [
                Text(format!("“{words}”"), color: c.text, size: 18.0, weight: Medium),
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        Avatar(name, custom_size: 34.0),
                        two_lines(arena, t, who, firm),
                    ],
                ),
            ],
        )
    );
    page(arena, cx, vec![title, lines, voice])
}

fn strip(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let held = flag(arena, cx.i, 0, false);
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 0.0,
                    children: [
                        heading(
                            arena,
                            t,
                            "Lit by the same hands",
                            "Shops, ferries, studios and one flower stall",
                            21.0,
                        ),
                    ],
                ),
                Button(
                    if held { "Go on" } else { "Hold" },
                    leading_icon: if held { IconKind::Play } else { IconKind::Pause },
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: toggle(cx.i, 0),
                ),
            ],
        )
    );
    let line = |arena: &mut UiArena, slot: u64, from: usize, back: bool| {
        ui!(arena, t =>
            Marquee(
                key(cx.i, slot),
                move |arena: &mut UiArena, t: &EayTheme| {
                    let c = &t.colors;
                    let firms: Vec<NodeId> = (0..FIRMS.len())
                        .map(|k| {
                            let k = (k + from) % FIRMS.len();
                            let sign = mark(arena, k, 24.0, Rgba::hex(FIRMS[k].1));
                            let name = ui!(arena, t =>
                                Text(FIRMS[k].0, color: c.text, size: 15.0, weight: SemiBold)
                            );
                            let name = text_no_wrap(arena, name);
                            ui!(arena, t =>
                                Row(
                                    shrink_0,
                                    h: 64.0,
                                    px: 22.0,
                                    items_center,
                                    gap: 10.0,
                                    rounded: t.radius.full,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [sign, name],
                                )
                            )
                        })
                        .collect();
                    ui!(arena, t => Row(items_center, gap: 12.0, children: [..firms]))
                },
                gap: 12.0,
                speed: 34.0,
                reverse: back,
                paused: held,
            )
        )
    };
    // The ends fade into the page.
    let fade = |arena: &mut UiArena, left: bool| {
        let (clear, full) = (c.canvas.with_alpha(0.0), c.canvas);
        let stops = if left { [full, clear] } else { [clear, full] };
        let (l, r) = if left {
            (Some(0.0), None)
        } else {
            (None, Some(0.0))
        };
        ui!(arena, t =>
            Container(
                absolute,
                inset: (Some(0.0), r, Some(0.0), l),
                w: if cx.narrow() { 36.0 } else { 90.0 },
                bg_gradient: Gradient::linear_stops(90.0, &stops),
            )
        )
    };
    let lines = ui!(arena, t =>
        Container(
            w_full,
            children: [
                Column(
                    w_full,
                    gap: 12.0,
                    children: [
                        line(arena, 1, 0, false),
                        line(arena, 2, 4, true),
                    ],
                ),
                fade(arena, true),
                fade(arena, false),
            ],
        )
    );
    page(arena, cx, vec![top, lines])
}
