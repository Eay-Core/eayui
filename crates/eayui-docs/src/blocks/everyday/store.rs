//! Store: a product page and a basket.

use super::*;
use eayui_components::{Stepper, TextInput};

pub(super) const FAMILY: Family = Family {
    blocks: &[
        (
            entry(
                (322, "store-product", "Product Page", "Product Page"),
                BlockCategory::Store,
                "Colour, size and amount for one product, with stock shown per size.",
                "The picture takes the chosen colour. A size that is sold out stays visible but cannot be picked.",
                &["stepper", "badge", "button"],
            ),
            product,
        ),
        (
            entry(
                (
                    323,
                    "store-basket",
                    "Basket",
                    "Basket with Free Delivery Meter",
                ),
                BlockCategory::Store,
                "Change amounts, see what is missing for free delivery and get the total.",
                "All sums come from the amounts in the list. The meter turns green when delivery is free.",
                &["stepper", "text-input", "button"],
            ),
            basket,
        ),
    ],
    ui: r#"use eayui_components::{Button, Stepper, ui};

let line = ui!(arena, theme => Row(w_full, items_center, gap: 12.0, children: [
    picture,
    Column(grow: 1.0, basis_0, gap: 2.0, children: [Text(name, weight: SemiBold), Text(variant, color: theme.colors.text_muted)]),
    Stepper(amount, 0, 9, on_decrement: Msg::Less(id), on_increment: Msg::More(id)),
    Text(price, weight: SemiBold),
]));"#,
    builder: r#"let goods: u32 = lines.iter().map(|l| l.price * l.amount).sum();
let delivery = if goods >= FREE_FROM || goods == 0 { 0 } else { DELIVERY };
let missing = FREE_FROM.saturating_sub(goods);
let note = if missing == 0 {
    "Delivery is on us".to_string()
} else {
    format!("€{missing} more for free delivery")
};"#,
};

const COLOURS: [(&str, u32); 4] = [
    ("Moss", 0x5C7A4B),
    ("Clay", 0xB5654A),
    ("Slate", 0x56657A),
    ("Oat", 0xCDB891),
];
/// `(size, how many are left)`.
const SIZES: [(&str, u32); 4] = [("S", 6), ("M", 14), ("L", 2), ("XL", 0)];

fn product(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let colour = pick(arena, cx.i, 0, COLOURS.len(), 0);
    let size = pick(arena, cx.i, 1, SIZES.len(), 1);
    let (name, hex) = COLOURS[colour];
    let left_over = SIZES[size].1;
    let amount = arena.auto_int(key(cx.i, 2), 1, 1, i64::from(left_over.max(1)));
    let added = flag(arena, cx.i, 3, false);

    let picture = blanket(
        arena,
        cx,
        Rgba::hex(hex),
        if cx.narrow() { 230.0 } else { 360.0 },
    );
    let swatches = COLOURS
        .iter()
        .enumerate()
        .map(|(k, (label, hex))| {
            let on = colour == k;
            let dot = div()
                .w(24.0)
                .h(24.0)
                .rounded(12.0)
                .bg(Rgba::hex(*hex))
                .build(arena);
            div()
                .row()
                .p(3.0)
                .rounded(17.0)
                .border(2.0, if on { c.accent } else { c.canvas })
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, k))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    *label,
                ))
                .child(dot)
                .build(arena)
        })
        .collect();
    let sizes = SIZES
        .iter()
        .enumerate()
        .map(|(k, (label, stock))| {
            Button::new(*label)
                .variant(if size == k {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Sm)
                .disabled(*stock == 0)
                .on_click(set(cx.i, 1, k))
                .build(arena, t)
        })
        .collect();
    let stock = if left_over < 5 {
        badge(
            arena,
            t,
            &format!("Only {left_over} left"),
            BadgeTone::Warning,
        )
    } else {
        badge(arena, t, "In stock", BadgeTone::Success)
    };
    let step = key(cx.i, 2);
    let buy = vec![
        Stepper::new(amount, 1, i64::from(left_over.max(1)))
            .on_decrement(Action::from_id(auto_step_action(step, -1)))
            .on_increment(Action::from_id(auto_step_action(step, 1)))
            .build(arena, t),
        Button::new(if added {
            "In your basket".to_string()
        } else {
            format!("Add for €{}", 78 * amount)
        })
        .leading_icon(if added {
            IconKind::Check
        } else {
            IconKind::ShoppingBag
        })
        .on_click(toggle(cx.i, 3))
        .build(arena, t),
    ];
    let price = text_semibold(arena, "€78", c.text, 20.0);
    let right = vec![
        heading(
            arena,
            t,
            "Hillside blanket",
            "Undyed wool from two farms, woven on the same loom since 1962.",
            24.0,
        ),
        group(arena, 12.0, vec![price, stock]),
        muted(arena, t, &format!("Colour: {name}")),
        group(arena, 6.0, swatches),
        muted(arena, t, "Size"),
        group(arena, 8.0, sizes),
        wrapped(arena, 12.0, buy),
        muted(arena, t, "Free returns within 30 days"),
    ];
    let kids = vec![split(arena, cx, (vec![picture], 1.0), (right, 1.0))];
    page(arena, cx, kids)
}

/// A folded striped blanket in `colour`.
fn blanket(arena: &mut UiArena, cx: &Cx, colour: Rgba, h: f32) -> NodeId {
    let light = Rgba::hex(0xFFFFFF);
    let dark = Rgba::hex(0x000000);
    let folds = (0..4)
        .map(|k| {
            let base = colour.lerp(dark, 0.07 * k as f32);
            let stripes: Vec<NodeId> = [0.62, 0.76]
                .iter()
                .map(|x| {
                    let w = if *x < 0.7 { 14.0 } else { 6.0 };
                    let lead = div().grow(*x).basis_0().build(arena);
                    let stripe = div()
                        .w(w)
                        .h_full()
                        .bg(colour.lerp(light, 0.55))
                        .build(arena);
                    let tail = div().grow(1.0 - x).basis_0().build(arena);
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .row()
                        .children([lead, stripe, tail])
                        .build(arena)
                })
                .collect();
            div()
                .w_full()
                .h(h * 0.15)
                .rounded(h * 0.06)
                .clip()
                .bg_gradient(Gradient::linear_stops(
                    180.0,
                    &[base.lerp(light, 0.16), base, base.lerp(dark, 0.18)],
                ))
                .children(stripes)
                .build(arena)
        })
        .collect::<Vec<_>>();
    let pile = div().col().w(h * 0.8).gap(2.0).children(folds).build(arena);
    div()
        .row()
        .w_full()
        .h(h)
        .items_center()
        .justify_center()
        .rounded(cx.t.radius.lg)
        .bg(colour.lerp(cx.t.colors.surface, 0.78))
        .child(pile)
        .build(arena)
}

/// `(name, variant, price, amount at first, icon, colour)`.
const LINES: [(&str, &str, u32, i64, IconKind, u32); 3] = [
    (
        "Hillside blanket",
        "Moss, M",
        78,
        1,
        IconKind::Layers,
        0x5C7A4B,
    ),
    (
        "Beeswax candle",
        "Set of three",
        14,
        2,
        IconKind::Flame,
        0xD99A3D,
    ),
    ("Enamel mug", "Slate", 9, 1, IconKind::Coffee, 0x7388A6),
];
const FREE_FROM: u32 = 150;
const DELIVERY: u32 = 7;

fn basket(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let amounts: Vec<i64> = LINES
        .iter()
        .enumerate()
        .map(|(k, l)| arena.auto_int(key(cx.i, k as u64), l.3, 0, 9))
        .collect();
    let goods: u32 = LINES
        .iter()
        .zip(&amounts)
        .map(|(l, n)| l.2 * *n as u32)
        .sum();
    let missing = FREE_FROM.saturating_sub(goods);
    let delivery = if missing == 0 || goods == 0 {
        0
    } else {
        DELIVERY
    };

    let mut left = vec![heading(
        arena,
        t,
        "Your basket",
        &format!("{} things", amounts.iter().sum::<i64>()),
        22.0,
    )];
    for (k, (name, variant, price, _, icon, colour)) in LINES.iter().enumerate() {
        let slot = key(cx.i, k as u64);
        let sum = format!("€{}", price * amounts[k] as u32);
        let sum = text_semibold(arena, sum, c.text, 13.5);
        let sum = div()
            .row()
            .w(44.0)
            .shrink_0()
            .justify_end()
            .child(sum)
            .build(arena);
        let kids = vec![
            tile(arena, t, *icon, Rgba::hex(*colour), 44.0),
            two_lines(arena, t, name, variant),
            Stepper::new(amounts[k], 0, 9)
                .on_decrement(Action::from_id(auto_step_action(slot, -1)))
                .on_increment(Action::from_id(auto_step_action(slot, 1)))
                .build(arena, t),
            sum,
        ];
        let line = row(arena, 12.0, kids);
        left.push(
            div()
                .w_full()
                .opacity(if amounts[k] == 0 { 0.5 } else { 1.0 })
                .child(line)
                .build(arena),
        );
        left.push(rule(arena, t));
    }

    let free = missing == 0;
    let ratio = (goods as f32 / FREE_FROM as f32).min(1.0);
    let ratio = arena.animate_spring(key(cx.i, 20), ratio).clamp(0.0, 1.0);
    let tone = if free { c.success } else { c.accent };
    let fill = div().grow(ratio).basis_0().h(6.0).rounded(3.0).bg(tone);
    let fill = fill.build(arena);
    let rest = div().grow(1.0 - ratio).basis_0().build(arena);
    let meter = div()
        .row()
        .w_full()
        .h(6.0)
        .rounded(3.0)
        .bg(c.elevated)
        .children([fill, rest])
        .build(arena);
    let note = if free {
        "Delivery is on us".to_string()
    } else {
        format!("€{missing} more for free delivery")
    };
    let mut sums = vec![text_medium(arena, note, c.text, 13.0), meter];
    for (label, value) in [("Goods", goods), ("Delivery", delivery)] {
        let label = text(arena, label, c.text_muted, 13.0);
        let value = text(arena, format!("€{value}"), c.text, 13.0);
        sums.push(spread(arena, vec![label, value]));
    }
    sums.push(TextInput::new("").placeholder("Gift code").build(arena, t));
    sums.push(rule(arena, t));
    let label = text_semibold(arena, "Total", c.text, 15.0);
    let value = text_semibold(arena, format!("€{}", goods + delivery), c.text, 18.0);
    sums.push(spread(arena, vec![label, value]));
    sums.push(
        Button::new("Check out")
            .full_width(true)
            .disabled(goods == 0)
            .build(arena, t),
    );
    let card = panel(arena, t, 12.0, sums);
    let kids = vec![split(arena, cx, (left, 1.35), (vec![card], 1.0))];
    page(arena, cx, kids)
}
