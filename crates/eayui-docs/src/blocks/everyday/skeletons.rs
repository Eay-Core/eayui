//! Skeletons: a list that keeps its shape while it loads, and a page that arrives in parts.

use super::carousel::clock;
use super::*;
use eayui_components::{Skeleton, Sparkline, Switch, ui};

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
    ui!(arena, t =>
        Row(
            h: size * t.font.line_height,
            items_center,
            child: Skeleton::line(width).height(size * 0.72).animate(moves),
        )
    )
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
    let label = if runs { "Loading" } else { "Load again" };
    let list = ui!(arena, t =>
        Column(
            w_full,
            gap: 16.0,
            children: [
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
                                heading(arena, t, "From the workshop", "Three new posts", 20.0),
                            ],
                        ),
                        Button(
                            label,
                            leading_icon: IconKind::RefreshCw,
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            disabled: runs,
                            on_click: toggle(cx.i, 0),
                        ),
                    ],
                ),
                for (name, when, words, seed) in POSTS {
                    let (who, lines, art, body) = if there {
                        let words = ui!(arena, t =>
                            Text(words, color: c.text_secondary, size: 13.0)
                        );
                        (
                            ui!(arena, t => Avatar(name, custom_size: 38.0)),
                            [
                                ui!(arena, t =>
                                    Text(name, color: c.text, size: 13.0, weight: Medium)
                                ),
                                ui!(arena, t => Text(when, color: c.text_muted, size: 11.5)),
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
                    Container(
                        w_full,
                        opacity: shown,
                        child: Column(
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
                                        who,
                                        Column(grow: 1.0, gap: 2.0, children: [..lines]),
                                    ],
                                ),
                                art,
                                Column(w_full, children: [..body]),
                            ],
                        ),
                    )
                }
            ],
        )
    );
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
            ui!(arena, t => Text("Good morning, Ida", color: c.text, size: 21.0, weight: SemiBold)),
            ui!(arena, t =>
                Text("Thursday, and the kiln is warm", color: c.text_muted, size: 13.0)
            ),
        ]
    } else {
        vec![
            line(arena, t, (190.0, 21.0), runs),
            line(arena, t, (200.0, 13.0), runs),
        ]
    };
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                Column(grow: 1.0, basis_0, min_w: 0.0, gap: 5.0, children: [..name]),
                Button(
                    if runs { "Loading" } else { "Load again" },
                    leading_icon: IconKind::RefreshCw,
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: runs,
                    on_click: toggle(cx.i, 0),
                ),
            ],
        )
    );
    let tiles = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: if cx.narrow() { 8.0 } else { 14.0 },
            children: [
                for (label, value) in NUMBERS {
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 0.0,
                        children: [
                            Column(
                                w_full,
                                p: 16.0,
                                gap: 4.0,
                                rounded: t.radius.lg,
                                bg: c.surface,
                                border: (1.0, c.border),
                                children: [
                                    Text(label, color: c.text_muted, size: 12.0),
                                    if there(1) {
                                        Text(value, color: c.text, size: 19.0, weight: SemiBold)
                                    } else {
                                        line(arena, t, (60.0, 19.0), runs)
                                    }
                                ],
                            ),
                        ],
                    )
                }
            ],
        )
    );

    let wide = if cx.narrow() {
        cx.w - 64.0
    } else {
        ((cx.w - 82.0) * 1.25 / 2.25 - 34.0).floor()
    };
    let label = ui!(arena, t =>
        Text("Last twelve days", color: c.text, size: 13.0, weight: Medium)
    );
    let chart = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                label,
                if there(2) {
                    Sparkline(&WEEK, size: (wide, 132.0))
                } else {
                    Skeleton::block(wide, 132.0).animate(runs)
                }
            ],
        )
    );
    let rows = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text("Newest orders", color: c.text, size: 13.0, weight: Medium),
                for (who, what, sum) in SALES {
                    let kids = if there(3) {
                        let who_face = ui!(arena, t => Avatar(who, custom_size: 32.0));
                        let words = two_lines(arena, t, who, what);
                        vec![
                            who_face,
                            words,
                            ui!(arena, t =>
                                Text(sum, color: c.text_muted, size: 11.0, family: Mono, no_wrap)
                            ),
                        ]
                    } else {
                        vec![
                            Skeleton::circle(32.0).animate(runs).build(arena, t),
                            ui!(arena, t =>
                                Column(
                                    grow: 1.0,
                                    basis_0,
                                    min_w: 0.0,
                                    gap: 2.0,
                                    children: [
                                        line(arena, t, (92.0, 13.0), runs),
                                        line(arena, t, (76.0, 11.5), runs),
                                    ],
                                )
                            ),
                            line(arena, t, (30.0, 11.0), runs),
                        ]
                    };
                    Row(w_full, items_center, gap: 12.0, children: [..kids])
                }
            ],
        )
    );
    let body = split(arena, cx, (vec![chart], 1.25), (vec![rows], 1.0));
    let bars = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 10.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                // One bar for each part, as long as the part took.
                for (k, (label, secs)) in PARTS.iter().enumerate() {
                    let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
                        ui!(arena, t => Container(grow: grow, basis_0, h_full, bg: color))
                    };
                    let far = at.min(*secs) / end;
                    let color = if there(k) { c.success } else { c.accent };
                    let took = if there(k) {
                        format!("{:.1} s", secs * factor)
                    } else {
                        "…".to_string()
                    };
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            Container(
                                w: 62.0,
                                shrink_0,
                                child: Text(*label, color: c.text_muted, size: 12.0),
                            ),
                            Row(
                                grow: 1.0,
                                basis_0,
                                h: 5.0,
                                rounded: 2.5,
                                clip,
                                children: [
                                    part(arena, far, color),
                                    part(arena, 1.0 - far, c.elevated),
                                ],
                            ),
                            Row(
                                w: 38.0,
                                shrink_0,
                                justify_end,
                                child: Text(
                                    took,
                                    color: c.text_muted,
                                    size: 11.0,
                                    family: Mono,
                                    no_wrap,
                                ),
                            ),
                        ],
                    )
                }
                Row(
                    child: Switch("Slow connection", slow, on_click: toggle(cx.i, 3)),
                ),
            ],
        )
    );
    page(arena, cx, vec![top, tiles, body, bars])
}
