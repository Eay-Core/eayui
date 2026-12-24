//! Web3: a wallet, and a swap that says what it costs. The coins are made up.

use super::carousel::clock;
use super::*;
use eayui_components::{Sparkline, SparklineTone};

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

    let label = muted(arena, t, "Everything together");
    let sum = text_semibold(arena, hide(euro(total)), c.text, 34.0);
    let tone = if change < 0.0 {
        BadgeTone::Danger
    } else {
        BadgeTone::Success
    };
    let change = badge(arena, t, &format!("{change:+.1}% today"), tone);
    let sum = wrapped(arena, 12.0, vec![sum, change]);
    let sum = column(arena, 1.0, 6.0, vec![label, sum]);
    let eye = Button::new("")
        .a11y_label(if hidden {
            "Show amounts"
        } else {
            "Hide amounts"
        })
        .leading_icon(if hidden {
            IconKind::EyeOff
        } else {
            IconKind::Eye
        })
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::IconSm)
        .on_click(toggle(cx.i, 1))
        .build(arena, t);
    let short = format!("{}…{}", &ADDRESS[..6], &ADDRESS[ADDRESS.len() - 4..]);
    let copy = Button::new(if copied { "Copied" } else { short.as_str() })
        .a11y_label("Copy address")
        .leading_icon(if copied {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .on_click(copy_it)
        .build(arena, t);
    let acts = group(arena, 8.0, vec![copy, eye]);
    let top = if cx.narrow() {
        let kids = [sum, acts];
        div().col().w_full().gap(14.0).children(kids).build(arena)
    } else {
        row(arena, 12.0, vec![sum, acts])
    };

    // One strip that shows how the total is made up.
    let parts: Vec<NodeId> = COINS
        .iter()
        .map(|x| {
            div()
                .grow((x.owned * x.price / total) as f32)
                .basis_0()
                .h_full()
                .bg(Rgba::hex(x.color))
                .build(arena)
        })
        .collect();
    let strip = div()
        .row()
        .w_full()
        .h(8.0)
        .gap(2.0)
        .rounded(4.0)
        .clip()
        .children(parts)
        .build(arena);

    let mut list = Vec::new();
    for (k, coin) in COINS.iter().enumerate() {
        let icon = tile(arena, t, coin.icon, Rgba::hex(coin.color), 38.0);
        let own = hide(format!("{} {}", amount(coin.owned), coin.short));
        let words = two_lines(arena, t, coin.name, &own);
        let day = moved(coin);
        let color = if day < 0.0 { c.danger } else { c.success };
        let worth = [
            text_medium(arena, hide(euro(coin.owned * coin.price)), c.text, 13.0),
            text(arena, format!("{day:+.1}%"), color, 11.5),
        ];
        let worth = div()
            .col()
            .shrink_0()
            .items_end()
            .gap(2.0)
            .children(worth)
            .build(arena);
        let kids = vec![icon, words, worth];
        let act = set(cx.i, 0, k);
        list.push(choice(arena, t, (coin.name, k == now), kids, act));
    }
    let list = div().col().w_full().gap(8.0).children(list).build(arena);

    let coin = &COINS[now];
    let icon = tile(arena, t, coin.icon, Rgba::hex(coin.color), 38.0);
    let words = two_lines(arena, t, coin.name, &format!("One is {}", euro(coin.price)));
    let head = row(arena, 12.0, vec![icon, words]);
    let wide = if cx.narrow() {
        cx.w - 64.0
    } else {
        ((cx.w - 82.0) * 0.5 - 32.0).floor()
    };
    let chart = Sparkline::new(&coin.days)
        .size(wide, 150.0)
        .tone(if moved(coin) < 0.0 {
            SparklineTone::Danger
        } else {
            SparklineTone::Success
        })
        .build(arena, t);
    let ends = [muted(arena, t, "Ten days ago"), muted(arena, t, "Now")];
    let ends = spread(arena, ends.to_vec());
    let detail = panel(arena, t, 12.0, vec![head, chart, ends]);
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
        let chips = COINS
            .iter()
            .enumerate()
            .map(|(k, coin)| {
                let on = k == now;
                let color = Rgba::hex(coin.color);
                let icon = Icon::new(coin.icon).size(14.0).color(color).build(arena, t);
                let s = text_medium(arena, coin.short, c.text, 12.0);
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(6.0)
                    .rounded(t.radius.full)
                    .bg(if on {
                        color.with_alpha(0.18)
                    } else {
                        c.surface
                    })
                    .border(1.0, if on { color } else { c.border })
                    .cursor(CursorStyle::Pointer)
                    .on_click(set(cx.i, slot, k))
                    .accessible(
                        Accessible::new(
                            AccessRole::Button,
                            format!("{} {}", ["Give", "Get"][slot as usize], coin.name),
                        )
                        .selected(on),
                    )
                    .children([icon, s])
                    .build(arena)
            })
            .collect();
        wrapped(arena, 6.0, chips)
    };
    let side = |arena: &mut UiArena, kids: Vec<NodeId>| {
        div()
            .col()
            .w_full()
            .p(14.0)
            .gap(12.0)
            .rounded(t.radius.lg)
            .bg(c.elevated.with_alpha(0.6))
            .children(kids)
            .build(arena)
    };
    let own = format!("You own {} {}", amount(a.owned), a.short);
    let input = field(cx, 4, "You give", &asked_for).build(arena, t);
    let own = muted(arena, t, &own);
    let chips = coins(arena, 0, from);
    let first = side(arena, vec![input, own, chips]);
    let label = muted(arena, t, "You get about");
    let shown = text_semibold(arena, amount(get), c.text, 26.0);
    let worth = muted(arena, t, &euro(get * b.price));
    let shown = spread(arena, vec![shown, worth]);
    let chips = coins(arena, 1, to);
    let second = side(arena, vec![label, shown, chips]);
    let turn = Button::new("Turn around")
        .leading_icon(IconKind::ArrowLeftRight)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .on_click(set(cx.i, 2, 1))
        .build(arena, t);
    let turn = div()
        .row()
        .w_full()
        .justify_center()
        .child(turn)
        .build(arena);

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
        let label = text(arena, label, c.text_secondary, 12.5);
        let value = mono(arena, t, value);
        kids.push(spread(arena, vec![label, value]));
    }
    let label = text(arena, "May slip by", c.text_secondary, 12.5);
    let slips = SLIPS
        .iter()
        .enumerate()
        .map(|(k, s)| chip(arena, t, &format!("{s}%"), k == slip, set(cx.i, 3, k)))
        .collect();
    let slips = group(arena, 5.0, slips);
    kids.push(spread(arena, vec![label, slips]));
    let (label, ready) = match give {
        _ if signs => ("Waiting for the network".to_string(), false),
        None => ("Type an amount".to_string(), false),
        Some(x) if x > a.owned => (format!("Not enough {}", a.name), false),
        Some(_) => ("Swap now".to_string(), true),
    };
    kids.push(
        Button::new(label)
            .full_width(true)
            .disabled(!ready)
            .on_click(toggle(cx.i, 5))
            .build(arena, t),
    );
    let card = panel(arena, t, 12.0, kids);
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
