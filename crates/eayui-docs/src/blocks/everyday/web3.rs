//! Web3: a wallet, and a swap that says what it costs. The coins are made up.

use super::carousel::clock;
use super::*;
use eayui_components::{Sparkline, SparklineTone, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (380, "web3-wallet", "Wallet", "Wallet with Four Coins"),
            (BlockCategory::Web3, "Wallets"),
            "What you own, how it moved, and an address to copy.",
            "The total is counted from the coins. One button hides every amount, for the train.",
            &["sparkline", "badge", "button"],
        ),
        wallet,
    ),
    (
        entry(
            (381, "web3-swap", "Swap", "Swap with the Cost in View"),
            (BlockCategory::Web3, "Trading"),
            "One coin for another, with rate, fee and the least you get.",
            "The fee is in the numbers before you agree. More than you own cannot be swapped.",
            &["text-input", "button", "badge"],
        ),
        swap,
    ),
];

struct Coin {
    name: &'static str,
    short: &'static str,
    owned: f64,
    /// Price in euro.
    price: f64,
    color: u32,
    icon: IconKind,
    /// The last days, the newest at the end.
    days: [f32; 10],
}

const COINS: [Coin; 4] = [
    Coin {
        name: "Ember",
        short: "EMB",
        owned: 2.4,
        price: 1_840.0,
        color: 0xE0703A,
        icon: IconKind::Flame,
        days: [61.0, 63.0, 60.0, 66.0, 70.0, 68.0, 73.0, 75.0, 74.0, 78.0],
    },
    Coin {
        name: "Tide",
        short: "TID",
        owned: 310.0,
        price: 4.2,
        color: 0x3B82C4,
        icon: IconKind::Waves,
        days: [48.0, 47.0, 49.0, 46.0, 44.0, 45.0, 43.0, 42.0, 42.5, 41.0],
    },
    Coin {
        name: "Sprout",
        short: "SPR",
        owned: 1_250.0,
        price: 0.62,
        color: 0x4C9A5B,
        icon: IconKind::Sprout,
        days: [20.0, 21.0, 21.5, 21.0, 23.0, 24.0, 23.5, 25.0, 25.5, 26.0],
    },
    Coin {
        name: "Feather",
        short: "FTR",
        owned: 88.0,
        price: 9.75,
        color: 0x9268C9,
        icon: IconKind::Feather,
        days: [33.0, 34.0, 33.5, 35.0, 34.0, 34.5, 35.5, 35.0, 36.0, 36.2],
    },
];
const ADDRESS: &str = "0x71c4000000000000000000000000000000009e2b";

/// Euro with thousands marked.
fn euro(x: f64) -> String {
    let cents = (x * 100.0).round() as u64;
    let whole = (cents / 100).to_string();
    let mut out = String::from("€");
    for (k, d) in whole.chars().enumerate() {
        if k > 0 && (whole.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    format!("{out}.{:02}", cents % 100)
}

/// An amount of a coin, without zeros at the end.
fn amount(x: f64) -> String {
    let s = format!("{x:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// How much a coin moved since the day before, in percent.
fn moved(coin: &Coin) -> f64 {
    let [.., before, now] = coin.days;
    f64::from(now / before - 1.0) * 100.0
}

fn wallet(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, COINS.len(), 0);
    let hidden = flag(arena, cx.i, 1, false);
    let copied = pick(arena, cx.i, 2, 2, 0) == 1;
    let copy_it = set(cx.i, 2, 1);
    arena.copy_on_action(copy_it.id(), ADDRESS);
    let hide = |s: String| {
        if hidden {
            "••••".to_string()
        } else {
            s
        }
    };
    let total: f64 = COINS.iter().map(|x| x.owned * x.price).sum();
    let before: f64 = COINS
        .iter()
        .map(|x| x.owned * x.price / (1.0 + moved(x) / 100.0))
        .sum();
    let change = (total / before - 1.0) * 100.0;

    let tone = if change < 0.0 {
        BadgeTone::Danger
    } else {
        BadgeTone::Success
    };
    let sum = ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 6.0,
            children: [
                Text("Everything together", color: c.text_muted, size: 12.0),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        Text(hide(euro(total)), color: c.text, size: 34.0, weight: SemiBold),
                        Badge(format!("{change:+.1}% today"), tone: tone),
                    ],
                ),
            ],
        )
    );
    let short = format!("{}…{}", &ADDRESS[..6], &ADDRESS[ADDRESS.len() - 4..]);
    let actions = ui!(arena, t =>
        Row(
            items_center,
            shrink_0,
            gap: 8.0,
            children: [
                Button(
                    if copied { "Copied" } else { short.as_str() },
                    a11y_label: "Copy address",
                    leading_icon: if copied { IconKind::Check } else { IconKind::Copy },
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: copy_it,
                ),
                Button(
                    "",
                    a11y_label: if hidden { "Show amounts" } else { "Hide amounts" },
                    leading_icon: if hidden { IconKind::EyeOff } else { IconKind::Eye },
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    on_click: toggle(cx.i, 1),
                ),
            ],
        )
    );
    let top = ui!(arena, t =>
        if cx.narrow() {
            Column(w_full, gap: 14.0, children: [sum, actions])
        } else {
            Row(w_full, items_center, gap: 12.0, children: [sum, actions])
        }
    );

    // One strip that shows how the total is made up.
    let strip = ui!(arena, t =>
        Row(
            w_full,
            h: 8.0,
            gap: 2.0,
            rounded: 4.0,
            clip,
            children: [
                for x in &COINS {
                    Container(
                        grow: (x.owned * x.price / total) as f32,
                        basis_0,
                        h_full,
                        bg: Rgba::hex(x.color),
                    )
                }
            ],
        )
    );

    let mut list = Vec::new();
    for (k, coin) in COINS.iter().enumerate() {
        let day = moved(coin);
        let own = hide(format!("{} {}", amount(coin.owned), coin.short));
        let kids = vec![
            tile(arena, t, coin.icon, Rgba::hex(coin.color), 38.0),
            two_lines(arena, t, coin.name, &own),
            ui!(arena, t =>
                Column(
                    shrink_0,
                    items_end,
                    gap: 2.0,
                    children: [
                        Text(
                            hide(euro(coin.owned * coin.price)),
                            color: c.text,
                            size: 13.0,
                            weight: Medium,
                        ),
                        Text(
                            format!("{day:+.1}%"),
                            color: if day < 0.0 { c.danger } else { c.success },
                            size: 11.5,
                        ),
                    ],
                )
            ),
        ];
        let act = set(cx.i, 0, k);
        list.push(choice(arena, t, (coin.name, k == now), kids, act));
    }
    let list = ui!(arena, t =>
        Column(
            w_full,
            gap: 8.0,
            children: [
                for coin in list {
                    coin
                }
            ],
        )
    );

    let coin = &COINS[now];
    let wide = if cx.narrow() {
        cx.w - 64.0
    } else {
        ((cx.w - 82.0) * 0.5 - 32.0).floor()
    };
    let down = moved(coin) < 0.0;
    let detail = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        tile(arena, t, coin.icon, Rgba::hex(coin.color), 38.0),
                        two_lines(arena, t, coin.name, &format!("One is {}", euro(coin.price))),
                    ],
                ),
                Sparkline(
                    &coin.days,
                    size: (wide, 150.0),
                    tone: if down { SparklineTone::Danger } else { SparklineTone::Success },
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Text("Ten days ago", color: c.text_muted, size: 12.0),
                        Text("Now", color: c.text_muted, size: 12.0),
                    ],
                ),
            ],
        )
    );
    let body = split(arena, cx, (vec![list], 1.0), (vec![detail], 1.0));
    page(arena, cx, vec![top, strip, body])
}

/// Part of the amount that goes to the exchange.
const FEE: f64 = 0.003;
/// How far the price may slip, in percent.
const SLIPS: [f64; 3] = [0.1, 0.5, 1.0];

fn swap(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mut from = pick(arena, cx.i, 0, COINS.len(), 1);
    let mut to = pick(arena, cx.i, 1, COINS.len(), 2);
    let mut turn = asked(arena, cx.i, 2, 1).is_some();
    // The same coin on both sides also means the other way round.
    let last = pick(arena, cx.i, 9, 16, from * 4 + to);
    if from == to {
        (from, to) = (last / 4, last % 4);
        turn = true;
    }
    if turn {
        (from, to) = (to, from);
        arena.set_auto_int(key(cx.i, 0), from as i64);
        arena.set_auto_int(key(cx.i, 1), to as i64);
    }
    arena.set_auto_int(key(cx.i, 9), (from * 4 + to) as i64);
    let slip = pick(arena, cx.i, 3, SLIPS.len(), 1);
    let asked_for = typed(arena, cx, 4, "100");
    // A comma is as good as a point.
    let give = asked_for.trim().replace(',', ".").parse::<f64>();
    let give = give.ok().filter(|x| x.is_finite() && *x > 0.0);
    let (a, b) = (&COINS[from], &COINS[to]);
    let rate = a.price / b.price;
    let fee = give.unwrap_or(0.0) * FEE;
    let get = (give.unwrap_or(0.0) - fee) * rate;

    let at = clock(arena, cx, 5, 2.0);
    let signs = flag(arena, cx.i, 5, false);
    if at >= 2.0 && !signs {
        let sub = format!("{} {} arrived in your wallet.", amount(get), b.name);
        // Slot 8 puts the clock back to its start.
        if asked(arena, cx.i, 8, 1).is_some() {
            arena.set_auto_f32(key(cx.i, 6), 0.0);
        } else {
            return finished(
                arena,
                cx,
                (IconKind::CircleCheck, c.success),
                ("Swapped", &sub),
                ("Swap again", set(cx.i, 8, 1)),
            );
        }
    }

    let coins = |arena: &mut UiArena, slot: u64, now: usize| {
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 6.0,
                children: [
                    for (k, coin) in COINS.iter().enumerate() {
                        let on = k == now;
                        let color = Rgba::hex(coin.color);
                        Row(
                            items_center,
                            gap: 6.0,
                            px: 10.0,
                            py: 6.0,
                            rounded: t.radius.full,
                            bg: if on { color.with_alpha(0.18) } else { c.surface },
                            border: (1.0, if on { color } else { c.border }),
                            cursor: CursorStyle::Pointer,
                            on_click: set(cx.i, slot, k),
                            accessible: Accessible::new(
                                AccessRole::Button,
                                format!("{} {}", ["Give", "Get"][slot as usize], coin.name),
                            )
                            .selected(on),
                            children: [
                                Icon(coin.icon, size: 14.0, color: color),
                                Text(coin.short, color: c.text, size: 12.0, weight: Medium),
                            ],
                        )
                    }
                ],
            )
        )
    };
    let side = |arena: &mut UiArena, kids: Vec<NodeId>| {
        ui!(arena, t =>
            Column(
                w_full,
                p: 14.0,
                gap: 12.0,
                rounded: t.radius.lg,
                bg: c.elevated.with_alpha(0.6),
                children: [..kids],
            )
        )
    };
    let own = format!("You own {} {}", amount(a.owned), a.short);
    let input = field(cx, 4, "You give", &asked_for).build(arena, t);
    let own = ui!(arena, t => Text(&own, color: c.text_muted, size: 12.0));
    let chips = coins(arena, 0, from);
    let first = side(arena, vec![input, own, chips]);
    let label = ui!(arena, t => Text("You get about", color: c.text_muted, size: 12.0));
    let shown = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text(amount(get), color: c.text, size: 26.0, weight: SemiBold),
                Text(&euro(get * b.price), color: c.text_muted, size: 12.0),
            ],
        )
    );
    let chips = coins(arena, 1, to);
    let second = side(arena, vec![label, shown, chips]);
    let turn = ui!(arena, t =>
        Row(
            w_full,
            justify_center,
            child: Button(
                "Turn around",
                leading_icon: IconKind::ArrowLeftRight,
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                on_click: set(cx.i, 2, 1),
            ),
        )
    );

    let mut kids = vec![heading(
        arena,
        t,
        "Swap",
        "Made-up coins, real arithmetic",
        20.0,
    )];
    kids.extend([first, turn, second]);
    let least = get * (1.0 - SLIPS[slip] / 100.0);
    for (label, value) in [
        (
            "Rate",
            format!("1 {} = {} {}", a.short, amount(rate), b.short),
        ),
        ("Fee, 0.3%", format!("{} {}", amount(fee), a.short)),
        ("At least", format!("{} {}", amount(least), b.short)),
    ] {
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Text(label, color: c.text_secondary, size: 12.5),
                    Text(value, color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                ],
            )
        ));
    }
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text("May slip by", color: c.text_secondary, size: 12.5),
                Row(
                    items_center,
                    gap: 5.0,
                    children: [
                        for (k, s) in SLIPS.iter().enumerate() {
                            chip(arena, t, &format!("{s}%"), k == slip, set(cx.i, 3, k))
                        }
                    ],
                ),
            ],
        )
    ));
    let (label, ready) = match give {
        _ if signs => ("Waiting for the network".to_string(), false),
        None => ("Type an amount".to_string(), false),
        Some(x) if x > a.owned => (format!("Not enough {}", a.name), false),
        Some(_) => ("Swap now".to_string(), true),
    };
    kids.push(ui!(arena, t =>
        Button(label, full_width: true, disabled: !ready, on_click: toggle(cx.i, 5))
    ));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 420.0, card)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_are_written_without_spare_zeros() {
        assert_eq!(euro(1_234_567.891), "€1,234,567.89");
        assert_eq!(euro(0.5), "€0.50");
        assert_eq!(amount(100.0), "100");
        assert_eq!(amount(0.25), "0.25");
    }
}
