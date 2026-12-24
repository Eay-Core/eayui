//! Product cards: one lamp in every colour, and a shelf that fills a basket.

use super::chat::round;
use super::*;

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
        div()
            .w(w * u)
            .h(h * u)
            .shrink_0()
            .rounded(r * u)
            .bg_gradient(Gradient::linear_stops(180.0, &[top, low]))
            .build(arena)
    };
    let shade = part(
        arena,
        48.0,
        30.0,
        13.0,
        color.lerp(warm, 0.35 * lit),
        color.lerp(warm, 0.85 * lit),
    );
    let bulb = part(
        arena,
        22.0,
        4.0,
        2.0,
        dark.lerp(warm, lit),
        dark.lerp(warm, lit),
    );
    let stem = part(arena, 5.0, 26.0, 1.0, dark, color);
    let foot = part(arena, 34.0, 8.0, 4.0, color, dark);
    let body = div()
        .col()
        .items_center()
        .children([shade, bulb, stem, foot])
        .build(arena);
    let glow = div()
        .absolute()
        .inset(Some(-14.0 * u), None, None, Some(-24.0 * u))
        .w(96.0 * u)
        .h(96.0 * u)
        .rounded(48.0 * u)
        .bg_gradient(Gradient::radial_at(
            [0.5, 0.5],
            0.5,
            warm.with_alpha(0.5 * lit),
            warm.with_alpha(0.0),
        ))
        .build(arena);
    div()
        .w(48.0 * u)
        .shrink_0()
        .children([glow, body])
        .build(arena)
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
    let lamp = lamp(arena, color, tall * 0.8, lit);
    div()
        .row()
        .w_full()
        .h(tall)
        .items_center()
        .justify_center()
        .rounded(t.radius.lg)
        .clip()
        .bg_gradient(Gradient::linear_stops(
            160.0,
            &[
                c.elevated.lerp(color, 0.12),
                c.elevated.lerp(color, 0.42 - 0.2 * lit),
            ],
        ))
        .child(lamp)
        .build(arena)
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

    let view = picture(arena, t, Rgba::hex(hex), 300.0, lit);
    let switch = round(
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
    );
    let switch = div()
        .absolute()
        .inset(Some(12.0), Some(12.0), None, None)
        .child(switch)
        .build(arena);
    let view = div().w_full().children([view, switch]).build(arena);

    let title = heading(arena, t, "Bell Lamp", "Glazed clay, turned by hand", 22.0);
    let label = muted(arena, t, &format!("Colour: {name}"));
    let dots = COLORS
        .iter()
        .enumerate()
        .map(|(k, (name, hex))| {
            let dot = div().w(24.0).h(24.0).rounded(12.0).bg(Rgba::hex(*hex));
            let dot = dot.build(arena);
            div()
                .p(3.0)
                .rounded(17.0)
                .border(
                    2.0,
                    if k == color {
                        c.text
                    } else {
                        c.text.with_alpha(0.0)
                    },
                )
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, k))
                .accessible(Accessible::new(AccessRole::Button, *name).selected(k == color))
                .child(dot)
                .build(arena)
        })
        .collect();
    let dots = wrapped(arena, 5.0, dots);
    let sizes = SIZES
        .iter()
        .enumerate()
        .map(|(k, (s, ..))| chip(arena, t, s, k == size, set(cx.i, 1, k)))
        .collect();
    let sizes = wrapped(arena, 6.0, sizes);
    let price = text_semibold(arena, format!("€{price}"), c.text, 26.0);
    let leaves = muted(arena, t, leaves);
    let price = spread(arena, vec![price, leaves]);
    let buy = Button::new(if bought {
        "In your basket"
    } else {
        "Add to basket"
    })
    .leading_icon(if bought {
        IconKind::Check
    } else {
        IconKind::ShoppingBag
    })
    .variant(if bought {
        ButtonVariant::Outline
    } else {
        ButtonVariant::Primary
    })
    .full_width(true)
    .on_click(toggle(cx.i, 3))
    .build(arena, t);
    let words = div()
        .col()
        .w_full()
        .gap(14.0)
        .children([title, label, dots, sizes, price, buy])
        .build(arena);
    let body = split(arena, cx, (vec![view], 1.05), (vec![words], 1.0));
    let card = panel(arena, t, 0.0, vec![body]);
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
    let title = heading(
        arena,
        t,
        "Made this month",
        "Small runs, numbered underneath",
        21.0,
    );
    let title = div()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .child(title)
        .build(arena);
    let bag = Icon::new(IconKind::ShoppingBag)
        .size(16.0)
        .color(c.text)
        .build(arena, t);
    let sum = text_medium(arena, format!("{pieces} for €{total}"), c.text, 13.0);
    let sum = text_no_wrap(arena, sum);
    let basket = div()
        .row()
        .items_center()
        .shrink_0()
        .gap(8.0)
        .px(14.0)
        .py(9.0)
        .rounded(t.radius.full)
        .bg(c.elevated)
        .children([bag, sum])
        .build(arena);
    let top = row(arena, 12.0, vec![title, basket]);

    let mut cards = Vec::new();
    for (k, (name, made, price, stars, hex)) in SHELF.iter().enumerate() {
        let loved = flag(arena, cx.i, 8 + k as u64, k == 2);
        let lit = f32::from(counts[k] > 0);
        let lit = arena.animate_spring(key(cx.i, 12 + k as u64), lit);
        let view = picture(arena, t, Rgba::hex(*hex), 190.0, lit.clamp(0.0, 1.0));
        let heart = round(
            arena,
            t,
            (IconKind::Heart, "Keep for later"),
            if loved {
                (Rgba::hex(0xFFFFFF), c.danger)
            } else {
                (c.text_muted, c.surface)
            },
            toggle(cx.i, 8 + k as u64),
        );
        let heart = div()
            .absolute()
            .inset(Some(10.0), Some(10.0), None, None)
            .child(heart)
            .build(arena);
        let view = div().w_full().children([view, heart]).build(arena);
        let words = two_lines(arena, t, name, made);
        let stars = badge(arena, t, &format!("★ {stars}"), BadgeTone::Neutral);
        let words = row(arena, 8.0, vec![words, stars]);
        let price = text_semibold(arena, format!("€{price}"), c.text, 18.0);
        let act = if counts[k] == 0 {
            let add = set(cx.i, k as u64, 1);
            button(arena, t, "Add", ButtonVariant::Primary, add)
        } else {
            let look = (c.text, c.elevated);
            let less = set(cx.i, k as u64, counts[k] - 1);
            let more = set(cx.i, k as u64, (counts[k] + 1).min(9));
            let kids = vec![
                round(arena, t, (IconKind::Minus, "One less"), look, less),
                text_semibold(arena, counts[k].to_string(), c.text, 14.0),
                round(arena, t, (IconKind::Plus, "One more"), look, more),
            ];
            group(arena, 9.0, kids)
        };
        let foot = spread(arena, vec![price, act]);
        let foot = div()
            .row()
            .w_full()
            .h(36.0)
            .items_center()
            .child(foot)
            .build(arena);
        let card = panel(arena, t, 14.0, vec![view, words, foot]);
        cards.push(if cx.narrow() {
            card
        } else {
            column(arena, 1.0, 0.0, vec![card])
        });
    }
    let cards = if cx.narrow() {
        div().col().w_full().gap(14.0).children(cards).build(arena)
    } else {
        row(arena, 16.0, cards)
    };
    page(arena, cx, vec![top, cards])
}
