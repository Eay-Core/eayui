//! Search: words found and marked, and a shelf narrowed step by step.

use super::product_cards::picture;
use super::*;
use eayui_components::Slider;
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

    let input = TextInput::new(&query)
        .placeholder("Search articles, people and orders")
        .field_id(key(cx.i, 0))
        .build(arena, t);
    let all = format!("All {}", hits.len());
    let mut kinds = vec![chip(arena, t, &all, only == 0, set(cx.i, 1, 0))];
    for (k, (name, _)) in KINDS.iter().enumerate() {
        let n = hits.iter().filter(|h| h.0 == k).count();
        let label = format!("{name} {n}");
        kinds.push(chip(arena, t, &label, only == k + 1, set(cx.i, 1, k + 1)));
    }
    let kinds = wrapped(arena, 6.0, kinds);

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
        let icon = tile(arena, t, KINDS[*kind].1, c.text_secondary, 34.0);
        let lines = vec![
            paint(arena, title, c.text, 14.5),
            paint(arena, body, c.text_secondary, 13.0),
        ];
        let lines = column(arena, 1.0, 4.0, lines);
        rows.push(
            div()
                .row()
                .w_full()
                .items_start()
                .gap(14.0)
                .py(12.0)
                .children([icon, lines])
                .build(arena),
        );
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
        let ideas = IDEAS
            .iter()
            .enumerate()
            .map(|(k, s)| chip(arena, t, s, false, set(cx.i, 2, k + 1)))
            .collect();
        let ideas = wrapped(arena, 6.0, ideas);
        rows.push(div().w_full().pt(12.0).child(ideas).build(arena));
    }
    let rows = div()
        .col()
        .w_full()
        .min_h(330.0)
        .children(rows)
        .build(arena);
    let title = heading(
        arena,
        t,
        "How can we help?",
        "Everything we know, in one place",
        22.0,
    );
    let all = [title, input, kinds, rows];
    let all = div().col().w_full().gap(14.0).children(all).build(arena);
    let all = div().w_full().max_w(680.0).child(all).build(arena);
    let all = div()
        .row()
        .w_full()
        .justify_center()
        .child(all)
        .build(arena);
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

    let mut side = vec![text_semibold(arena, "Colour", c.text, 13.5)];
    let dots = COLORS
        .iter()
        .enumerate()
        .map(|(k, (name, hex))| {
            let on = colors & (1 << k) != 0;
            let dot = div().w(24.0).h(24.0).rounded(12.0).bg(Rgba::hex(*hex));
            let dot = dot.build(arena);
            div()
                .p(3.0)
                .rounded(17.0)
                .border(2.0, if on { c.text } else { c.text.with_alpha(0.0) })
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, colors ^ (1 << k)))
                .accessible(Accessible::new(AccessRole::Button, *name).selected(on))
                .child(dot)
                .build(arena)
        })
        .collect();
    side.push(wrapped(arena, 4.0, dots));
    side.push(text_semibold(arena, "Room", c.text, 13.5));
    let rooms = ROOMS
        .iter()
        .enumerate()
        .map(|(k, s)| chip(arena, t, s, k == room, set(cx.i, 1, k)))
        .collect();
    side.push(wrapped(arena, 6.0, rooms));
    let label = text_semibold(arena, "Price", c.text, 13.5);
    let upto = mono(arena, t, format!("up to €{most:.0}"));
    side.push(spread(arena, vec![label, upto]));
    let wide = if cx.narrow() { cx.w - 64.0 } else { 196.0 };
    side.push(
        Slider::new(most, PRICES.0, PRICES.1)
            .width(wide)
            .show_value(false)
            .on_change(Action::from_id(auto_drag_action(price_key)))
            .build(arena, t),
    );
    let clear = set(cx.i, 3, 1);
    if narrowed {
        side.push(button(
            arena,
            t,
            "Clear filters",
            ButtonVariant::Ghost,
            clear,
        ));
    }
    let side = panel(arena, t, 14.0, side);

    let mut shelf = Vec::new();
    let columns = if cx.narrow() { 2 } else { 3 };
    for line in left.chunks(columns) {
        let mut cells = Vec::new();
        for (name, color, _, price) in line {
            let (tint, hex) = COLORS[*color];
            let view = picture(arena, t, Rgba::hex(hex), 128.0, 0.0);
            let words = two_lines(arena, t, name, tint);
            let price = text_semibold(arena, format!("€{price}"), c.text, 14.0);
            let words = row(arena, 8.0, vec![words, price]);
            cells.push(column(arena, 1.0, 10.0, vec![view, words]));
        }
        while cells.len() < columns {
            cells.push(column(arena, 1.0, 0.0, Vec::new()));
        }
        shelf.push(row(arena, 14.0, cells));
    }
    if left.is_empty() {
        let icon = tile(arena, t, IconKind::Search, c.text_muted, 44.0);
        let words = heading(
            arena,
            t,
            "No lamp is all of that",
            "Try one colour more, or a little more money.",
            17.0,
        );
        let act = button(arena, t, "Start over", ButtonVariant::Primary, clear);
        let act = div().row().child(act).build(arena);
        shelf.push(panel(arena, t, 14.0, vec![icon, words, act]));
    }
    let shelf = div().col().w_full().gap(18.0).children(shelf).build(arena);
    let sub = format!("{} of {} lamps", left.len(), LAMPS.len());
    let title = heading(arena, t, "All lamps", &sub, 21.0);
    let body = if cx.narrow() {
        let kids = [side, shelf];
        div().col().w_full().gap(18.0).children(kids).build(arena)
    } else {
        let side = div().w(230.0).shrink_0().child(side).build(arena);
        let shelf = column(arena, 1.0, 0.0, vec![shelf]);
        div()
            .row()
            .w_full()
            .min_h(420.0)
            .items_start()
            .gap(24.0)
            .children([side, shelf])
            .build(arena)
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
