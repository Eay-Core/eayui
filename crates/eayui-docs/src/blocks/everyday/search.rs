//! Search: words found and marked, and a shelf narrowed step by step.

use super::product_cards::picture;
use super::*;
use eayui_components::Slider;
use eayui_components::ui;
use eayui_core::{TextSpan, auto_drag_action, rich_text};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                376,
                "search-everything",
                "Search Everything",
                "Search with Marked Words",
            ),
            (BlockCategory::Search, "Results"),
            "One field for articles, people and orders.",
            "Every word has to be found somewhere in a result. The counts on the filters follow the words.",
            &["text-input", "badge"],
        ),
        everything,
    ),
    (
        entry(
            (
                377,
                "search-filters",
                "Filtered Shelf",
                "Shelf with Filters",
            ),
            (BlockCategory::Search, "Filters"),
            "Colour, room and price, with the lamps that are left.",
            "Several colours can be on at once. When nothing is left, one button clears the way.",
            &["slider", "button"],
        ),
        filters,
    ),
];

const KINDS: [(&str, IconKind); 3] = [
    ("Articles", IconKind::FileText),
    ("People", IconKind::User),
    ("Orders", IconKind::Package),
];
/// Kind, title and text.
const FOUND: [(usize, &str, &str); 9] = [
    (
        0,
        "How to change a bulb",
        "Switch the lamp off, wait ten minutes, then turn the bulb to the left.",
    ),
    (
        0,
        "Cleaning glazed clay",
        "A damp cloth is enough. Soap leaves a grey film on the glaze.",
    ),
    (
        0,
        "Which light for which room",
        "Warm light for the evening, brighter light for the kitchen and the desk.",
    ),
    (
        0,
        "Sending a lamp to repair",
        "Use the old box. We pay for the post in both directions.",
    ),
    (
        1,
        "Tove Berg",
        "Repairs, in Malmö. Brings a lamp back to life.",
    ),
    (
        1,
        "Marek Dvorak",
        "Potter, in Prague. Knows about glaze and the kiln.",
    ),
    (
        2,
        "Order 2047",
        "Bell Lamp in clay, for Nora Lind. On its way since Thursday.",
    ),
    (
        2,
        "Order 2039",
        "Two spare bulbs and a night lamp, for Aiko Sato. Delivered.",
    ),
    (
        2,
        "Repair 118",
        "Night lamp with a broken shade, for Paul Brandt. Waiting for glass.",
    ),
];

/// `s` cut where one of `words` starts or ends, with whether the piece is one of them.
/// Letters are compared in lower case, and only where that keeps the length.
fn marked<'a>(s: &'a str, words: &[String]) -> Vec<(&'a str, bool)> {
    let low = s.to_lowercase();
    let mut out = Vec::new();
    if low.len() != s.len() {
        return vec![(s, false)];
    }
    let mut from = 0;
    while from < s.len() {
        let next = words
            .iter()
            .filter_map(|w| Some((low.get(from..)?.find(w.as_str())? + from, w.len())))
            .min_by_key(|(at, len)| (*at, usize::MAX - len));
        let Some((at, len)) = next else { break };
        let (Some(before), Some(hit)) = (s.get(from..at), s.get(at..at + len)) else {
            break;
        };
        out.push((before, false));
        out.push((hit, true));
        from = at + len;
    }
    out.push((&s[from..], false));
    out.retain(|(piece, _)| !piece.is_empty());
    out
}

fn everything(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    const IDEAS: [&str; 3] = ["night lamp", "repair", "glaze"];
    typed(arena, cx, 0, "lamp");
    if let Some(k) = asked(arena, cx.i, 2, IDEAS.len()) {
        arena.set_auto_field_text(key(cx.i, 0), IDEAS[k]);
        arena.set_auto_int(key(cx.i, 1), 0);
    }
    let query = typed(arena, cx, 0, "lamp");
    let only = pick(arena, cx.i, 1, KINDS.len() + 1, 0);
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let hits: Vec<&(usize, &str, &str)> = FOUND
        .iter()
        .filter(|(_, title, body)| {
            let all = format!("{title} {body}").to_lowercase();
            words.iter().all(|w| all.contains(w.as_str()))
        })
        .collect();
    let all = format!("All {}", hits.len());

    let paint = |arena: &mut UiArena, s: &str, color: Rgba, size: f32| {
        let spans = marked(s, &words).into_iter().map(|(piece, hit)| {
            let span = TextSpan::new(piece);
            if hit {
                span.bold().color(c.warning)
            } else {
                span
            }
        });
        let spans: Vec<TextSpan> = spans.collect();
        rich_text(arena, spans, color, size)
    };
    let mut rows = Vec::new();
    for (kind, title, body) in hits.iter().filter(|h| only == 0 || h.0 + 1 == only) {
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_start,
                gap: 14.0,
                py: 12.0,
                children: [
                    tile(arena, t, KINDS[*kind].1, c.text_secondary, 34.0),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 4.0,
                        children: [
                            paint(arena, title, c.text, 14.5),
                            paint(arena, body, c.text_secondary, 13.0),
                        ],
                    ),
                ],
            )
        ));
        rows.push(rule(arena, t));
    }
    rows.pop();
    if rows.is_empty() {
        let sub = if hits.is_empty() {
            "No result has all of these words. These have some:"
        } else {
            "The words are found elsewhere. Look at all results, or try these:"
        };
        rows.push(heading(arena, t, "Nothing found", sub, 16.0));
        rows.push(ui!(arena, t =>
            Container(
                w_full,
                pt: 12.0,
                child: Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 6.0,
                    children: [
                        for (k, s) in IDEAS.iter().enumerate() {
                            chip(arena, t, s, false, set(cx.i, 2, k + 1))
                        }
                    ],
                ),
            )
        ));
    }
    let all = ui!(arena, t =>
        Row(
            w_full,
            justify_center,
            child: Container(
                w_full,
                max_w: 680.0,
                child: Column(
                    w_full,
                    gap: 14.0,
                    children: [
                        heading(
                            arena,
                            t,
                            "How can we help?",
                            "Everything we know, in one place",
                            22.0,
                        ),
                        TextInput(
                            &query,
                            placeholder: "Search articles, people and orders",
                            field_id: key(cx.i, 0),
                        ),
                        Row(
                            wrap,
                            w_full,
                            items_center,
                            gap: 6.0,
                            children: [
                                chip(arena, t, &all, only == 0, set(cx.i, 1, 0)),
                                for (k, (name, _)) in KINDS.iter().enumerate() {
                                    let n = hits.iter().filter(|h| h.0 == k).count();
                                    let label = format!("{name} {n}");
                                    chip(arena, t, &label, only == k + 1, set(cx.i, 1, k + 1))
                                }
                            ],
                        ),
                        Column(w_full, min_h: 330.0, children: [..rows]),
                    ],
                ),
            ),
        )
    );
    page(arena, cx, vec![all])
}

const COLORS: [(&str, u32); 5] = [
    ("Clay", 0xD0694A),
    ("Moss", 0x6E8F55),
    ("Sea", 0x3F83B5),
    ("Plum", 0x8E5A9C),
    ("Sand", 0xD9B26A),
];
const ROOMS: [&str; 4] = ["Any room", "Desk", "Table", "Bedside"];
/// Name, colour, room and price.
const LAMPS: [(&str, usize, usize, u32); 9] = [
    ("Bell", 0, 2, 109),
    ("Bell", 1, 2, 109),
    ("Reader", 1, 1, 89),
    ("Reader", 4, 1, 89),
    ("Night", 2, 3, 64),
    ("Night", 3, 3, 64),
    ("Bell Tall", 0, 2, 149),
    ("Crane", 2, 1, 175),
    ("Pebble", 4, 3, 42),
];
const PRICES: (f32, f32) = (40.0, 180.0);

fn filters(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let price_key = key(cx.i, 2);
    if asked(arena, cx.i, 3, 1).is_some() {
        arena.set_auto_int(key(cx.i, 0), 0);
        arena.set_auto_int(key(cx.i, 1), 0);
        arena.set_auto_ratio(price_key, 1.0);
    }
    // One bit for each colour; none means all of them.
    let colors = pick(arena, cx.i, 0, 1 << COLORS.len(), 0);
    let room = pick(arena, cx.i, 1, ROOMS.len(), 0);
    let ratio = arena.auto_ratio(price_key, 1.0);
    let most = PRICES.0 + ratio * (PRICES.1 - PRICES.0);
    let most = (most / 5.0).round() * 5.0;
    let left: Vec<_> = LAMPS
        .iter()
        .filter(|l| colors == 0 || colors & (1 << l.1) != 0)
        .filter(|l| room == 0 || l.2 == room)
        .filter(|l| l.3 as f32 <= most)
        .collect();
    let narrowed = colors != 0 || room != 0 || most < PRICES.1;
    let wide = if cx.narrow() { cx.w - 64.0 } else { 196.0 };
    let clear = set(cx.i, 3, 1);
    let side = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text("Colour", color: c.text, size: 13.5, weight: SemiBold),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 4.0,
                    children: [
                        for (k, (name, hex)) in COLORS.iter().enumerate() {
                            let on = colors & (1 << k) != 0;
                            Container(
                                p: 3.0,
                                rounded: 17.0,
                                border: (2.0, if on { c.text } else { c.text.with_alpha(0.0) }),
                                cursor: CursorStyle::Pointer,
                                on_click: set(cx.i, 0, colors ^ (1 << k)),
                                accessible: Accessible::new(AccessRole::Button, *name).selected(on),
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
                Text("Room", color: c.text, size: 13.5, weight: SemiBold),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 6.0,
                    children: [
                        for (k, s) in ROOMS.iter().enumerate() {
                            chip(arena, t, s, k == room, set(cx.i, 1, k))
                        }
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("Price", color: c.text, size: 13.5, weight: SemiBold),
                        Text(
                            format!("up to €{most:.0}"),
                            color: c.text_muted,
                            size: 11.0,
                            family: Mono,
                            no_wrap,
                        ),
                    ],
                ),
                Slider(
                    most,
                    PRICES.0,
                    PRICES.1,
                    width: wide,
                    show_value: false,
                    on_change: Action::from_id(auto_drag_action(price_key)),
                ),
                if narrowed {
                    Button(
                        "Clear filters",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: clear,
                    )
                }
            ],
        )
    );

    let mut shelf = Vec::new();
    let columns = if cx.narrow() { 2 } else { 3 };
    for line in left.chunks(columns) {
        let mut cells = Vec::new();
        for (name, color, _, price) in line {
            let (tint, hex) = COLORS[*color];
            cells.push(ui!(arena, t =>
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 10.0,
                    children: [
                        picture(arena, t, Rgba::hex(hex), 128.0, 0.0),
                        Row(
                            w_full,
                            items_center,
                            gap: 8.0,
                            children: [
                                two_lines(arena, t, name, tint),
                                Text(
                                    format!("€{price}"),
                                    color: c.text,
                                    size: 14.0,
                                    weight: SemiBold,
                                ),
                            ],
                        ),
                    ],
                )
            ));
        }
        while cells.len() < columns {
            cells.push(ui!(arena, t => Column(grow: 1.0, basis_0, min_w: 0.0, gap: 0.0)));
        }
        shelf.push(ui!(arena, t => Row(w_full, items_center, gap: 14.0, children: [..cells])));
    }
    if left.is_empty() {
        shelf.push(ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    tile(arena, t, IconKind::Search, c.text_muted, 44.0),
                    heading(
                        arena,
                        t,
                        "No lamp is all of that",
                        "Try one colour more, or a little more money.",
                        17.0,
                    ),
                    Row(
                        child: Button(
                            "Start over",
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            on_click: clear,
                        ),
                    ),
                ],
            )
        ));
    }
    let shelf = ui!(arena, t => Column(w_full, gap: 18.0, children: [..shelf]));
    let sub = format!("{} of {} lamps", left.len(), LAMPS.len());
    let title = heading(arena, t, "All lamps", &sub, 21.0);
    let body = if cx.narrow() {
        ui!(arena, t => Column(w_full, gap: 18.0, children: [side, shelf]))
    } else {
        ui!(arena, t =>
            Row(
                w_full,
                min_h: 420.0,
                items_start,
                gap: 24.0,
                children: [
                    Container(w: 230.0, shrink_0, child: side),
                    Column(grow: 1.0, basis_0, min_w: 0.0, gap: 0.0, children: [shelf]),
                ],
            )
        )
    };
    page(arena, cx, vec![title, body])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found_words_are_cut_out_without_losing_a_letter() {
        let words = |s: &str| s.split(' ').map(str::to_string).collect::<Vec<_>>();
        assert_eq!(
            marked("Night Lamp, lamps", &words("lamp")),
            [
                ("Night ", false),
                ("Lamp", true),
                (", ", false),
                ("lamp", true),
                ("s", false)
            ]
        );
        // The longer of two words that start together wins.
        assert_eq!(
            marked("repairs", &words("re repair")),
            [("repair", true), ("s", false)]
        );
        for s in ["Malmö, İstanbul", "ß and ö", ""] {
            let all: String = marked(s, &words("ö i")).iter().map(|p| p.0).collect();
            assert_eq!(all, s);
        }
    }
}
