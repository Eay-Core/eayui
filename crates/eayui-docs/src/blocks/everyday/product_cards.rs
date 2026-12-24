//! Product cards: one lamp in every colour, and a shelf that fills a basket.

use super::chat::round;
use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                352,
                "product-card-lamp",
                "Colour Card",
                "Product Card with Colours",
            ),
            (BlockCategory::ProductCards, "Single"),
            "One lamp, five colours, and a switch to see it lit.",
            "The picture is drawn from the chosen colour. Price and delivery change with the size.",
            &["button"],
        ),
        lamp_card,
    ),
    (
        entry(
            (353, "product-card-shelf", "Shelf", "Shelf of Product Cards"),
            (BlockCategory::ProductCards, "Rows"),
            "Three cards with a heart, a price and a button that counts.",
            "The total at the top follows the cards. Hearts and counts belong to each card.",
            &["badge", "button"],
        ),
        shelf,
    ),
];

const COLORS: [(&str, u32); 5] = [
    ("Clay", 0xD0694A),
    ("Moss", 0x6E8F55),
    ("Sea", 0x3F83B5),
    ("Plum", 0x8E5A9C),
    ("Sand", 0xD9B26A),
];

/// A table lamp in `color`; `lit` runs from 0 to 1.
fn lamp(arena: &mut UiArena, color: Rgba, height: f32, lit: f32) -> NodeId {
    let warm = Rgba::hex(0xFFD98A);
    let dark = color.lerp(Rgba::hex(0x14141A), 0.45);
    let u = height / 100.0;
    let part = |arena: &mut UiArena, w: f32, h: f32, r: f32, top: Rgba, low: Rgba| {
        ui!(arena =>
            Container(
                w: w * u,
                h: h * u,
                shrink_0,
                rounded: r * u,
                bg_gradient: Gradient::linear_stops(180.0, &[top, low]),
            )
        )
    };
    ui!(arena =>
        Container(
            w: 48.0 * u,
            shrink_0,
            children: [
                Container(
                    absolute,
                    inset: (Some(-14.0 * u), None, None, Some(-24.0 * u)),
                    w: 96.0 * u,
                    h: 96.0 * u,
                    rounded: 48.0 * u,
                    bg_gradient: Gradient::radial_at(
                        [0.5, 0.5],
                        0.5,
                        warm.with_alpha(0.5 * lit),
                        warm.with_alpha(0.0),
                    ),
                ),
                Column(
                    items_center,
                    children: [
                        part(
                            arena,
                            48.0,
                            30.0,
                            13.0,
                            color.lerp(warm, 0.35 * lit),
                            color.lerp(warm, 0.85 * lit),
                        ),
                        part(arena, 22.0, 4.0, 2.0, dark.lerp(warm, lit), dark.lerp(warm, lit)),
                        part(arena, 5.0, 26.0, 1.0, dark, color),
                        part(arena, 34.0, 8.0, 4.0, color, dark),
                    ],
                ),
            ],
        )
    )
}

/// The lamp in the middle of a soft field of its own colour.
pub(super) fn picture(
    arena: &mut UiArena,
    t: &EayTheme,
    color: Rgba,
    tall: f32,
    lit: f32,
) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            w_full,
            h: tall,
            items_center,
            justify_center,
            rounded: t.radius.lg,
            clip,
            bg_gradient: Gradient::linear_stops(
                160.0,
                &[
                    c.elevated.lerp(color, 0.12),
                    c.elevated.lerp(color, 0.42 - 0.2 * lit),
                ],
            ),
            child: lamp(arena, color, tall * 0.8, lit),
        )
    )
}

const SIZES: [(&str, u32, &str); 3] = [
    ("Small", 79, "Leaves today"),
    ("Medium", 109, "Leaves today"),
    ("Tall", 149, "Made for you in 6 days"),
];

fn lamp_card(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let color = pick(arena, cx.i, 0, COLORS.len(), 0);
    let size = pick(arena, cx.i, 1, SIZES.len(), 1);
    let on = flag(arena, cx.i, 2, true);
    let bought = flag(arena, cx.i, 3, false);
    let lit = arena
        .animate_spring(key(cx.i, 8), f32::from(on))
        .clamp(0.0, 1.0);
    let (name, hex) = COLORS[color];
    let (_, price, leaves) = SIZES[size];
    let view = ui!(arena, t =>
        Container(
            w_full,
            children: [
                picture(arena, t, Rgba::hex(hex), 300.0, lit),
                Container(
                    absolute,
                    inset: (Some(12.0), Some(12.0), None, None),
                    child: round(
                        arena,
                        t,
                        (
                            IconKind::Lightbulb,
                            if on { "Turn it off" } else { "Turn it on" },
                        ),
                        if on {
                            (Rgba::hex(0x3A2A05), Rgba::hex(0xFFD98A))
                        } else {
                            (c.text_muted, c.surface)
                        },
                        toggle(cx.i, 2),
                    ),
                ),
            ],
        )
    );
    let words = ui!(arena, t =>
        Column(
            w_full,
            gap: 14.0,
            children: [
                heading(arena, t, "Bell Lamp", "Glazed clay, turned by hand", 22.0),
                Text(&format!("Colour: {name}"), color: c.text_muted, size: 12.0),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 5.0,
                    children: [
                        for (k, (name, hex)) in COLORS.iter().enumerate() {
                            Container(
                                p: 3.0,
                                rounded: 17.0,
                                border: (
                                    2.0,
                                    if k == color {
                                        c.text
                                    } else {
                                        c.text.with_alpha(0.0)
                                    },
                                ),
                                cursor: CursorStyle::Pointer,
                                on_click: set(cx.i, 0, k),
                                accessible: Accessible::new(AccessRole::Button, *name).selected(k == color),
                                child: Container(
                                    w: 24.0,
                                    h: 24.0,
                                    rounded: 12.0,
                                    bg: Rgba::hex(*hex),
                                ),
                            )
                        }
                    ],
                ),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 6.0,
                    children: [
                        for (k, (s, ..)) in SIZES.iter().enumerate() {
                            chip(arena, t, s, k == size, set(cx.i, 1, k))
                        }
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text(format!("€{price}"), color: c.text, size: 26.0, weight: SemiBold),
                        Text(leaves, color: c.text_muted, size: 12.0),
                    ],
                ),
                Button(
                    if bought { "In your basket" } else { "Add to basket" },
                    leading_icon: if bought { IconKind::Check } else { IconKind::ShoppingBag },
                    variant: if bought { ButtonVariant::Outline } else { ButtonVariant::Primary },
                    full_width: true,
                    on_click: toggle(cx.i, 3),
                ),
            ],
        )
    );
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 0.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                split(arena, cx, (vec![view], 1.05), (vec![words], 1.0)),
            ],
        )
    );
    over_page(arena, cx, 760.0, card)
}

const SHELF: [(&str, &str, u32, f32, u32); 3] = [
    ("Bell Lamp", "Glazed clay", 109, 4.8, 0xD0694A),
    ("Reading Lamp", "Moss green steel", 89, 4.6, 0x6E8F55),
    ("Night Lamp", "Blown glass", 64, 4.9, 0x3F83B5),
];

fn shelf(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let counts: Vec<usize> = (0..SHELF.len())
        .map(|k| pick(arena, cx.i, k as u64, 10, usize::from(k == 1)))
        .collect();
    let pieces: usize = counts.iter().sum();
    let total: usize = counts
        .iter()
        .zip(SHELF)
        .map(|(n, s)| n * s.2 as usize)
        .sum();
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                Container(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    child: heading(
                        arena,
                        t,
                        "Made this month",
                        "Small runs, numbered underneath",
                        21.0,
                    ),
                ),
                Row(
                    items_center,
                    shrink_0,
                    gap: 8.0,
                    px: 14.0,
                    py: 9.0,
                    rounded: t.radius.full,
                    bg: c.elevated,
                    children: [
                        Icon(IconKind::ShoppingBag, size: 16.0, color: c.text),
                        Text(
                            format!("{pieces} for €{total}"),
                            color: c.text,
                            size: 13.0,
                            weight: Medium,
                            no_wrap,
                        ),
                    ],
                ),
            ],
        )
    );

    let mut cards = Vec::new();
    for (k, (name, made, price, stars, hex)) in SHELF.iter().enumerate() {
        let loved = flag(arena, cx.i, 8 + k as u64, k == 2);
        let lit = f32::from(counts[k] > 0);
        let lit = arena.animate_spring(key(cx.i, 12 + k as u64), lit);
        let card = ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Container(
                        w_full,
                        children: [
                            picture(arena, t, Rgba::hex(*hex), 190.0, lit.clamp(0.0, 1.0)),
                            Container(
                                absolute,
                                inset: (Some(10.0), Some(10.0), None, None),
                                child: round(
                                    arena,
                                    t,
                                    (IconKind::Heart, "Keep for later"),
                                    if loved {
                                        (Rgba::hex(0xFFFFFF), c.danger)
                                    } else {
                                        (c.text_muted, c.surface)
                                    },
                                    toggle(cx.i, 8 + k as u64),
                                ),
                            ),
                        ],
                    ),
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        children: [
                            two_lines(arena, t, name, made),
                            Badge(&format!("★ {stars}"), tone: BadgeTone::Neutral),
                        ],
                    ),
                    Row(
                        w_full,
                        h: 36.0,
                        items_center,
                        child: Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: 12.0,
                            children: [
                                Text(
                                    format!("€{price}"),
                                    color: c.text,
                                    size: 18.0,
                                    weight: SemiBold,
                                ),
                                if counts[k] == 0 {
                                    let add = set(cx.i, k as u64, 1);
                                    Button(
                                        "Add",
                                        variant: ButtonVariant::Primary,
                                        size: ButtonSize::Sm,
                                        on_click: add,
                                    )
                                } else {
                                    let look = (c.text, c.elevated);
                                    let less = set(cx.i, k as u64, counts[k] - 1);
                                    let more = set(cx.i, k as u64, (counts[k] + 1).min(9));
                                    Row(
                                        items_center,
                                        gap: 9.0,
                                        children: [
                                            round(
                                                arena,
                                                t,
                                                (IconKind::Minus, "One less"),
                                                look,
                                                less,
                                            ),
                                            Text(
                                                counts[k].to_string(),
                                                color: c.text,
                                                size: 14.0,
                                                weight: SemiBold,
                                            ),
                                            round(
                                                arena,
                                                t,
                                                (IconKind::Plus, "One more"),
                                                look,
                                                more,
                                            ),
                                        ],
                                    )
                                }
                            ],
                        ),
                    ),
                ],
            )
        );
        cards.push(if cx.narrow() {
            card
        } else {
            ui!(arena, t =>
                Column(grow: 1.0, basis_0, min_w: 0.0, gap: 0.0, children: [card])
            )
        });
    }
    let cards = if cx.narrow() {
        ui!(arena, t => Column(w_full, gap: 14.0, children: [..cards]))
    } else {
        ui!(arena, t => Row(w_full, items_center, gap: 16.0, children: [..cards]))
    };
    page(arena, cx, vec![top, cards])
}
