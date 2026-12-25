//! Store: a product page and a basket.

use super::*;
use eayui_components::Stepper;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (322, "store-product", "Product Page", "Product Page"),
            (BlockCategory::Store, "Product pages"),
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
            (BlockCategory::Store, "Baskets"),
            "Change amounts, see what is missing for free delivery and get the total.",
            "All sums come from the amounts in the list. The meter turns green when delivery is free.",
            &["stepper", "text-input", "button"],
        ),
        basket,
    ),
];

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
    let step = key(cx.i, 2);
    let right = vec![
        heading(
            arena,
            t,
            "Hillside blanket",
            "Undyed wool from two farms, woven on the same loom since 1962.",
            24.0,
        ),
        ui!(arena, t =>
            Row(
                items_center,
                gap: 12.0,
                children: [
                    Text("€78", color: c.text, size: 20.0, weight: SemiBold),
                    if left_over < 5 {
                        Badge(&format!("Only {left_over} left"), tone: BadgeTone::Warning)
                    } else {
                        Badge("In stock", tone: BadgeTone::Success)
                    }
                ],
            )
        ),
        ui!(arena, t => Text(&format!("Colour: {name}"), color: c.text_muted, size: 12.0)),
        ui!(arena, t =>
            Row(
                items_center,
                gap: 6.0,
                children: [
                    for (k, (label, hex)) in COLOURS.iter().enumerate() {
                        let on = colour == k;
                        Row(
                            p: 3.0,
                            rounded: 17.0,
                            border: (2.0, if on { c.accent } else { c.canvas }),
                            cursor: CursorStyle::Pointer,
                            on_click: set(cx.i, 0, k),
                            accessible: eayui_core::Accessible::new(eayui_core::AccessRole::Button, *label),
                            child: Container(w: 24.0, h: 24.0, rounded: 12.0, bg: Rgba::hex(*hex)),
                        )
                    }
                ],
            )
        ),
        ui!(arena, t => Text("Size", color: c.text_muted, size: 12.0)),
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                children: [
                    for (k, (label, stock)) in SIZES.iter().enumerate() {
                        Button(
                            *label,
                            variant: if size == k {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            size: ButtonSize::Sm,
                            disabled: *stock == 0,
                            on_click: set(cx.i, 1, k),
                        )
                    }
                ],
            )
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    Stepper(
                        amount,
                        1,
                        i64::from(left_over.max(1)),
                        on_decrement: Action::from_id(auto_step_action(step, -1)),
                        on_increment: Action::from_id(auto_step_action(step, 1)),
                    ),
                    Button(
                        if added {
                            "In your basket".to_string()
                        } else {
                            format!("Add for €{}", 78 * amount)
                        },
                        leading_icon: if added { IconKind::Check } else { IconKind::ShoppingBag },
                        on_click: toggle(cx.i, 3),
                    ),
                ],
            )
        ),
        ui!(arena, t => Text("Free returns within 30 days", color: c.text_muted, size: 12.0)),
    ];
    let kids = vec![split(arena, cx, (vec![picture], 1.0), (right, 1.0))];
    page(arena, cx, kids)
}

/// A folded striped blanket in `colour`.
fn blanket(arena: &mut UiArena, cx: &Cx, colour: Rgba, h: f32) -> NodeId {
    let light = Rgba::hex(0xFFFFFF);
    let dark = Rgba::hex(0x000000);
    ui!(arena, cx.t =>
        Row(
            w_full,
            h: h,
            items_center,
            justify_center,
            rounded: cx.t.radius.lg,
            bg: colour.lerp(cx.t.colors.surface, 0.78),
            child: Column(
                w: h * 0.8,
                gap: 2.0,
                children: [
                    for k in 0..4 {
                        let base = colour.lerp(dark, 0.07 * k as f32);
                        Container(
                            w_full,
                            h: h * 0.15,
                            rounded: h * 0.06,
                            clip,
                            bg_gradient: Gradient::linear_stops(
                                180.0,
                                &[base.lerp(light, 0.16), base, base.lerp(dark, 0.18)],
                            ),
                            children: [
                                for x in [0.62, 0.76].iter() {
                                    let w = if *x < 0.7 { 14.0 } else { 6.0 };
                                    Row(
                                        absolute,
                                        inset_all: 0.0,
                                        children: [
                                            Container(grow: *x, basis_0),
                                            Container(w: w, h_full, bg: colour.lerp(light, 0.55)),
                                            Container(grow: 1.0 - x, basis_0),
                                        ],
                                    )
                                }
                            ],
                        )
                    }
                ],
            ),
        )
    )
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
        left.push(ui!(arena, t =>
            Container(
                w_full,
                opacity: if amounts[k] == 0 { 0.5 } else { 1.0 },
                child: Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        tile(arena, t, *icon, Rgba::hex(*colour), 44.0),
                        two_lines(arena, t, name, variant),
                        Stepper(
                            amounts[k],
                            0,
                            9,
                            on_decrement: Action::from_id(auto_step_action(slot, -1)),
                            on_increment: Action::from_id(auto_step_action(slot, 1)),
                        ),
                        Row(
                            w: 44.0,
                            shrink_0,
                            justify_end,
                            child: Text(sum, color: c.text, size: 13.5, weight: SemiBold),
                        ),
                    ],
                ),
            )
        ));
        left.push(rule(arena, t));
    }

    let free = missing == 0;
    let ratio = (goods as f32 / FREE_FROM as f32).min(1.0);
    let ratio = arena.animate_spring(key(cx.i, 20), ratio).clamp(0.0, 1.0);
    let tone = if free { c.success } else { c.accent };
    let note = if free {
        "Delivery is on us".to_string()
    } else {
        format!("€{missing} more for free delivery")
    };
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text(note, color: c.text, size: 13.0, weight: Medium),
                Row(
                    w_full,
                    h: 6.0,
                    rounded: 3.0,
                    bg: c.elevated,
                    children: [
                        Container(grow: ratio, basis_0, h: 6.0, rounded: 3.0, bg: tone),
                        Container(grow: 1.0 - ratio, basis_0),
                    ],
                ),
                for (label, value) in [("Goods", goods), ("Delivery", delivery)] {
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text(label, color: c.text_muted, size: 13.0),
                            Text(format!("€{value}"), color: c.text, size: 13.0),
                        ],
                    )
                }
                TextInput("", placeholder: "Gift code"),
                rule(arena, t),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("Total", color: c.text, size: 15.0, weight: SemiBold),
                        Text(
                            format!("€{}", goods + delivery),
                            color: c.text,
                            size: 18.0,
                            weight: SemiBold,
                        ),
                    ],
                ),
                Button("Check out", full_width: true, disabled: goods == 0),
            ],
        )
    );
    let kids = vec![split(arena, cx, (left, 1.35), (vec![card], 1.0))];
    page(arena, cx, kids)
}
