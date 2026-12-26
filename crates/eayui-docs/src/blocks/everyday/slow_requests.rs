//! What a page loads, on one line of time, and which waits it could do without.

use super::*;
use eayui_components::{Switch, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            424,
            "devtools-slow-requests",
            "Slow Requests",
            "Finding What Holds a Page Up",
        ),
        (BlockCategory::DevTools, "Network"),
        "Eight requests on one line of time. Tap one to see what it waited for.",
        "Two of them wait for something they do not need. Let them go ahead, and everything behind them moves forward and the page is ready sooner.",
        &["switch", "badge", "icon"],
    ),
    requests,
)];

struct Request {
    name: &'static str,
    /// The request that has to be done before this one starts.
    after: Option<usize>,
    /// What it could wait for instead, if that wait is not needed.
    instead: Option<usize>,
    /// Milliseconds on the server and on the way.
    server: usize,
    down: usize,
    size: &'static str,
    note: &'static str,
}

const fn request(
    name: &'static str,
    (after, instead): (Option<usize>, Option<usize>),
    (server, down): (usize, usize),
    (size, note): (&'static str, &'static str),
) -> Request {
    Request {
        name,
        after,
        instead,
        server,
        down,
        size,
        note,
    }
}

const REQUESTS: [Request; 8] = [
    request(
        "shop.html",
        (None, None),
        (90, 40),
        ("14 KB", "The page itself. Everything else is named in it."),
    ),
    request(
        "app.js",
        (Some(0), None),
        (40, 160),
        ("212 KB", "Nothing can be asked for before it is here."),
    ),
    request(
        "inter.woff2",
        (Some(0), None),
        (30, 90),
        ("96 KB", "Words show in another font until it is here."),
    ),
    request(
        "api/me",
        (Some(1), None),
        (120, 10),
        ("1 KB", "Who is looking. The orders need the answer."),
    ),
    request(
        "api/orders",
        (Some(3), None),
        (480, 30),
        (
            "38 KB",
            "The server looks through every order. An index would help.",
        ),
    ),
    request(
        "api/prices",
        (Some(4), Some(1)),
        (210, 20),
        (
            "9 KB",
            "It waits for the orders, but it never looks at them.",
        ),
    ),
    request(
        "api/stock",
        (Some(5), Some(1)),
        (150, 15),
        (
            "6 KB",
            "It waits for the prices, but it never looks at them.",
        ),
    ),
    request(
        "lamp.webp",
        (Some(3), None),
        (60, 240),
        ("320 KB", "A smaller picture would do on a phone."),
    ),
];
/// A server that takes this long is worth a look.
const SLOW: usize = 300;

/// When every request starts and ends, with the waits in `free` left out.
fn times(free: &[bool; 8]) -> [(usize, usize); 8] {
    let mut out = [(0, 0); 8];
    for (k, r) in REQUESTS.iter().enumerate() {
        let after = r.instead.filter(|_| free[k]).or(r.after);
        let start = after.map_or(0, |a| out[a].1);
        out[k] = (start, start + r.server + r.down);
    }
    out
}

fn ready(times: &[(usize, usize); 8]) -> usize {
    times.iter().map(|x| x.1).max().unwrap_or(0)
}

/// `1365` as `1,365 ms`.
fn ms(n: usize) -> String {
    if n < 1000 {
        return format!("{n} ms");
    }
    format!("{},{:03} ms", n / 1000, n % 1000)
}

fn requests(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let narrow = cx.narrow();
    // Slots: 0..=7 waits left out, 8 the chosen request.
    let free: [bool; 8] = std::array::from_fn(|k| flag(arena, cx.i, k as u64, false));
    let now = pick(arena, cx.i, 8, REQUESTS.len(), 5);
    let before = ready(&times(&[false; 8]));
    let times = times(&free);
    let all = ready(&times);

    let mut rows = Vec::new();
    for (k, r) in REQUESTS.iter().enumerate() {
        let (start, end) = times[k];
        let on = k == now;
        let slow = r.server >= SLOW;
        let part = |arena: &mut UiArena, n: usize, color: Rgba| ui!(arena, t => Container(grow: n as f32, basis_0, h_full, bg: color));
        let tone = if slow { c.warning } else { c.accent };
        let name = ui!(arena, t =>
            Row(
                w: if narrow { 92.0 } else { 120.0 },
                shrink_0,
                child: Text(
                    r.name,
                    color: if on { c.text } else { c.text_secondary },
                    size: 12.0,
                    family: Mono,
                    no_wrap,
                ),
            )
        );
        let rail = ui!(arena, t =>
            Row(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                h: 12.0,
                children: [
                    part(arena, start, c.surface.with_alpha(0.0)),
                    Row(
                        grow: (end - start) as f32,
                        basis_0,
                        h_full,
                        rounded: 4.0,
                        clip,
                        children: [
                            part(arena, r.server, tone.with_alpha(0.45)),
                            part(arena, r.down, tone),
                        ],
                    ),
                    part(arena, before - end, c.surface.with_alpha(0.0)),
                ],
            )
        );
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                h: 34.0,
                items_center,
                gap: 10.0,
                px: 10.0,
                rounded: t.radius.sm,
                bg: if on { c.accent_subtle } else { c.surface },
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 8, k),
                accessible: Accessible::new(
                    AccessRole::Button,
                    format!("{}, from {} to {}", r.name, ms(start), ms(end)),
                )
                .selected(on),
                children: [
                    name,
                    rail,
                    Row(
                        w: 54.0,
                        shrink_0,
                        justify_end,
                        child: Text(
                            ms(end - start),
                            color: if slow { c.warning } else { c.text_muted },
                            size: 11.5,
                            family: Mono,
                            no_wrap,
                        ),
                    ),
                ],
            )
        ));
    }
    let sub = if all < before {
        format!("{} sooner than before.", ms(before - all))
    } else {
        "Tap a request to see what it waited for.".to_string()
    };
    let title = heading(arena, t, &format!("Ready after {}", ms(all)), &sub, 22.0);
    let legend = ui!(arena, t =>
        Row(
            items_center,
            gap: 14.0,
            px: 10.0,
            children: [
                for (name, color) in [
                    ("On the server", c.accent.with_alpha(0.45)),
                    ("On the way", c.accent),
                    ("Slow server", c.warning),
                ] {
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            Container(w: 9.0, h: 9.0, rounded: 3.0, bg: color),
                            Text(name, color: c.text_muted, size: 11.5, no_wrap),
                        ],
                    )
                }
            ],
        )
    );
    let lanes = ui!(arena, t =>
        Column(
            w_full,
            p: 6.0,
            gap: 1.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..rows],
        )
    );
    let detail = detail(arena, cx, now, times[now], free[now]);
    page(arena, cx, vec![title, lanes, legend, detail])
}

/// What request `k` waited for, and the switch that spares it the wait.
fn detail(
    arena: &mut UiArena,
    cx: &Cx,
    k: usize,
    (start, _): (usize, usize),
    free: bool,
) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let r = &REQUESTS[k];
    let after = r.instead.filter(|_| free).or(r.after);
    let waited = match after {
        Some(a) => format!("Waited {} for {}", ms(start), REQUESTS[a].name),
        None => "Started at once".to_string(),
    };
    let facts = [
        ("Before", waited),
        ("On the server", ms(r.server)),
        ("On the way", format!("{}, {}", ms(r.down), r.size)),
    ];
    let head = heading(arena, t, r.name, r.note, 15.0);
    let facts = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            gap: 20.0,
            children: [
                for (name, value) in facts {
                    Column(
                        gap: 3.0,
                        children: [
                            Text(name, color: c.text_muted, size: 11.5, no_wrap),
                            Text(value, color: c.text, size: 13.0, weight: Medium, no_wrap),
                        ],
                    )
                }
            ],
        )
    );
    let mut kids = vec![head, facts];
    if let (Some(a), Some(_)) = (r.after, r.instead) {
        let label = format!("Do not wait for {}", REQUESTS[a].name);
        kids.push(rule(arena, t));
        kids.push(ui!(arena, t =>
            Switch(label, free, on_click: toggle(cx.i, k as u64))
        ));
    }
    card(arena, cx, kids)
}
