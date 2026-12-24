//! Skeletons: a list that keeps its shape while it loads, and a page that arrives in parts.

use super::carousel::clock;
use super::*;
use eayui_components::{Skeleton, Sparkline, Switch};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                378,
                "skeleton-feed",
                "Loading Feed",
                "Feed that Keeps Its Shape",
            ),
            (BlockCategory::Skeleton, "Lists"),
            "Grey shapes exactly where the words will stand.",
            "Nothing jumps when the content arrives, because both are built from the same sizes.",
            &["skeleton", "avatar", "button"],
        ),
        feed,
    ),
    (
        entry(
            (
                379,
                "skeleton-in-parts",
                "Arriving in Parts",
                "Page that Arrives in Parts",
            ),
            (BlockCategory::Skeleton, "Pages"),
            "Each part shows as soon as it is there, not when all are.",
            "The bar below shows who was slow. Switch to a slow connection and the order stays the same.",
            &["skeleton", "sparkline", "switch"],
        ),
        in_parts,
    ),
];

const POSTS: [(&str, &str, &str, usize); 3] = [
    (
        "Marek Dvorak",
        "12 minutes ago",
        "The kiln is open again. Number 114 survived, 113 did not.",
        0,
    ),
    (
        "Lucia Vega",
        "1 hour ago",
        "Took the new photos on the roof. The wind helped, mostly.",
        5,
    ),
    (
        "Tove Berg",
        "Yesterday",
        "A lamp from 1962 came in today. It only wanted a new cable.",
        4,
    ),
];

/// A grey bar as tall as a line of text of `size`, with the bar in its middle.
fn line(arena: &mut UiArena, t: &EayTheme, (width, size): (f32, f32), moves: bool) -> NodeId {
    let bar = Skeleton::line(width)
        .height(size * 0.72)
        .animate(moves)
        .build(arena, t);
    div()
        .row()
        .h(size * t.font.line_height)
        .items_center()
        .child(bar)
        .build(arena)
}

fn feed(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let length = 2.2;
    // It loads once by itself.
    flag(arena, cx.i, 0, true);
    let at = clock(arena, cx, 0, length);
    let runs = flag(arena, cx.i, 0, false);
    let there = at >= length;
    let shown = arena.animate_spring(key(cx.i, 3), f32::from(there));
    let shown = if there { shown.clamp(0.0, 1.0) } else { 1.0 };

    let title = heading(arena, t, "From the workshop", "Three new posts", 20.0);
    let title = column(arena, 1.0, 0.0, vec![title]);
    let label = if runs { "Loading" } else { "Load again" };
    let load = Button::new(label)
        .leading_icon(IconKind::RefreshCw)
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .disabled(runs)
        .on_click(toggle(cx.i, 0))
        .build(arena, t);
    let mut kids = vec![row(arena, 12.0, vec![title, load])];
    for (name, when, words, seed) in POSTS {
        let (who, lines, art, body) = if there {
            let words = text(arena, words, c.text_secondary, 13.0);
            (
                face(arena, t, name, 38.0),
                [
                    text_medium(arena, name, c.text, 13.0),
                    text(arena, when, c.text_muted, 11.5),
                ],
                scenery(arena, seed, 150.0, t.radius.md),
                vec![words],
            )
        } else {
            let mut art = Skeleton::block(100.0, 150.0)
                .full_width()
                .radius(t.radius.md);
            art = art.animate(runs);
            // Two lines where the text takes two.
            let mut body = vec![line(
                arena,
                t,
                (if cx.narrow() { 236.0 } else { 372.0 }, 13.0),
                runs,
            )];
            if cx.narrow() {
                body.push(line(arena, t, (128.0, 13.0), runs));
            }
            (
                Skeleton::circle(38.0).animate(runs).build(arena, t),
                [
                    line(arena, t, (104.0, 13.0), runs),
                    line(arena, t, (78.0, 11.5), runs),
                ],
                art.build(arena, t),
                body,
            )
        };
        let lines = div().col().grow(1.0).gap(2.0).children(lines).build(arena);
        let head = row(arena, 12.0, vec![who, lines]);
        let body = div().col().w_full().children(body).build(arena);
        let post = panel(arena, t, 12.0, vec![head, art, body]);
        kids.push(div().w_full().opacity(shown).child(post).build(arena));
    }
    let list = div().col().w_full().gap(16.0).children(kids).build(arena);
    over_page(arena, cx, 480.0, list)
}

/// The parts of the page and the seconds each one takes.
const PARTS: [(&str, f32); 4] = [
    ("Name", 0.5),
    ("Numbers", 1.1),
    ("Chart", 2.0),
    ("Orders", 2.8),
];
const NUMBERS: [(&str, &str); 3] = [
    ("Sold today", "€1,284"),
    ("Orders", "17"),
    ("Visitors", "904"),
];
const WEEK: [f32; 12] = [
    4.0, 5.5, 5.0, 7.2, 6.4, 8.0, 7.6, 9.1, 8.2, 10.4, 11.0, 12.2,
];
const SALES: [(&str, &str, &str); 3] = [
    ("Nora Lind", "Bell Lamp, clay", "€109"),
    ("Paul Brandt", "Reading Lamp", "€89"),
    ("Aiko Sato", "Night Lamp", "€64"),
];

fn in_parts(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let slow = flag(arena, cx.i, 3, false);
    let factor = if slow { 2.5 } else { 1.0 };
    let end = PARTS[PARTS.len() - 1].1;
    // It loads once by itself, counted in seconds of the fast connection.
    flag(arena, cx.i, 0, true);
    let at = clock(arena, cx, 0, end * factor) / factor;
    let runs = flag(arena, cx.i, 0, false);
    let there = |k: usize| at >= PARTS[k].1 - 0.001;

    let name = if there(0) {
        vec![
            text_semibold(arena, "Good morning, Ida", c.text, 21.0),
            text(arena, "Thursday, and the kiln is warm", c.text_muted, 13.0),
        ]
    } else {
        vec![
            line(arena, t, (190.0, 21.0), runs),
            line(arena, t, (200.0, 13.0), runs),
        ]
    };
    let name = column(arena, 1.0, 5.0, name);
    let load = Button::new(if runs { "Loading" } else { "Load again" })
        .leading_icon(IconKind::RefreshCw)
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .disabled(runs)
        .on_click(toggle(cx.i, 0))
        .build(arena, t);
    let top = row(arena, 12.0, vec![name, load]);

    let mut tiles = Vec::new();
    for (label, value) in NUMBERS {
        let label = muted(arena, t, label);
        let value = if there(1) {
            text_semibold(arena, value, c.text, 19.0)
        } else {
            line(arena, t, (60.0, 19.0), runs)
        };
        let tile = panel(arena, t, 4.0, vec![label, value]);
        tiles.push(column(arena, 1.0, 0.0, vec![tile]));
    }
    let tiles = row(arena, if cx.narrow() { 8.0 } else { 14.0 }, tiles);

    let wide = if cx.narrow() {
        cx.w - 64.0
    } else {
        ((cx.w - 82.0) * 1.25 / 2.25 - 34.0).floor()
    };
    let label = text_medium(arena, "Last twelve days", c.text, 13.0);
    let chart = if there(2) {
        Sparkline::new(&WEEK).size(wide, 132.0).build(arena, t)
    } else {
        Skeleton::block(wide, 132.0).animate(runs).build(arena, t)
    };
    let chart = panel(arena, t, 12.0, vec![label, chart]);

    let mut rows = vec![text_medium(arena, "Newest orders", c.text, 13.0)];
    for (who, what, sum) in SALES {
        let kids = if there(3) {
            let who_face = face(arena, t, who, 32.0);
            let words = two_lines(arena, t, who, what);
            vec![who_face, words, mono(arena, t, sum)]
        } else {
            let lines = vec![
                line(arena, t, (92.0, 13.0), runs),
                line(arena, t, (76.0, 11.5), runs),
            ];
            vec![
                Skeleton::circle(32.0).animate(runs).build(arena, t),
                column(arena, 1.0, 2.0, lines),
                line(arena, t, (30.0, 11.0), runs),
            ]
        };
        rows.push(row(arena, 12.0, kids));
    }
    let rows = panel(arena, t, 12.0, rows);
    let body = split(arena, cx, (vec![chart], 1.25), (vec![rows], 1.0));

    // One bar for each part, as long as the part took.
    let mut bars = Vec::new();
    for (k, (label, secs)) in PARTS.iter().enumerate() {
        let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
            let part = div().grow(grow).basis_0().h_full().bg(color);
            part.build(arena)
        };
        let far = at.min(*secs) / end;
        let color = if there(k) { c.success } else { c.accent };
        let parts = [part(arena, far, color), part(arena, 1.0 - far, c.elevated)];
        let label = muted(arena, t, label);
        let label = div().w(62.0).shrink_0().child(label).build(arena);
        let bar = div()
            .row()
            .grow(1.0)
            .basis_0()
            .h(5.0)
            .rounded(2.5)
            .clip()
            .children(parts)
            .build(arena);
        let took = if there(k) {
            format!("{:.1} s", secs * factor)
        } else {
            "…".to_string()
        };
        let took = mono(arena, t, took);
        let took = div()
            .row()
            .w(38.0)
            .shrink_0()
            .justify_end()
            .child(took)
            .build(arena);
        bars.push(row(arena, 12.0, vec![label, bar, took]));
    }
    let switch = Switch::new("Slow connection", slow)
        .on_click(toggle(cx.i, 3))
        .build(arena, t);
    bars.push(div().row().child(switch).build(arena));
    let bars = panel(arena, t, 10.0, bars);
    page(arena, cx, vec![top, tiles, body, bars])
}
