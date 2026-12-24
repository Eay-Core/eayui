//! Monitoring: a public status page, and servers that share their load.

use super::*;
use eayui_components::{Sparkline, SparklineTone};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                350,
                "monitoring-status",
                "Status Page",
                "Status Page with Daily Bars",
            ),
            (BlockCategory::Monitoring, "Status"),
            "One bar a day for every service, and what happened on the bad ones.",
            "Tap a bar to read that day. The share of good days is counted from the bars themselves.",
            &["icon"],
        ),
        status,
    ),
    (
        entry(
            (
                351,
                "monitoring-servers",
                "Servers",
                "Servers that Share the Load",
            ),
            (BlockCategory::Monitoring, "Servers"),
            "Eight machines at a glance, one of them in detail.",
            "Take a machine out and its work moves to the others, which you can watch getting warmer.",
            &["sparkline", "badge", "button"],
        ),
        servers,
    ),
];

const DAYS: usize = 45;
/// Name, and its bad days as `(days ago, minutes, what happened)`.
type Service = (&'static str, &'static [(usize, u32, &'static str)]);
const SERVICES: [Service; 4] = [
    (
        "Shop",
        &[(31, 12, "Payments were slow after a bank update.")],
    ),
    (
        "Orders",
        &[
            (8, 47, "A full disk held back new orders. Nothing was lost."),
            (9, 6, "First signs of the full disk."),
        ],
    ),
    ("Sign in", &[]),
    ("Photos", &[(20, 95, "Uploads failed in one region.")]),
];

fn status(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Row and day of the bar that was tapped.
    let chosen = pick(arena, cx.i, 0, SERVICES.len() * DAYS, DAYS + 8);
    let days = if cx.narrow() { 30 } else { DAYS };

    let top = vec![
        tile(arena, t, IconKind::CircleCheck, c.success, 44.0),
        heading(
            arena,
            t,
            "Everything works",
            "Checked a minute ago from six cities",
            20.0,
        ),
    ];
    let top = row(arena, 14.0, top);
    let mut rows = Vec::new();
    for (k, (name, bad)) in SERVICES.iter().enumerate() {
        let lost: u32 = bad.iter().filter(|b| b.0 < days).map(|b| b.1).sum();
        let good = 100.0 - lost as f32 / (days as f32 * 1440.0) * 100.0;
        let label = text_medium(arena, *name, c.text, 13.5);
        let share = mono(arena, t, format!("{good:.2}%"));
        let head = spread(arena, vec![label, share]);
        let bars = (0..days)
            .rev()
            .map(|ago| {
                let minutes = bad.iter().find(|b| b.0 == ago).map_or(0, |b| b.1);
                let color = match minutes {
                    0 => c.success,
                    1..=30 => c.warning,
                    _ => c.danger,
                };
                let on = chosen == k * DAYS + ago;
                div()
                    .grow(1.0)
                    .basis_0()
                    .h(if on { 36.0 } else { 28.0 })
                    .rounded(2.0)
                    .bg(color.with_alpha(if on || minutes > 0 { 1.0 } else { 0.55 }))
                    .cursor(CursorStyle::Pointer)
                    .on_click(set(cx.i, 0, k * DAYS + ago))
                    .tab_stop(false)
                    .build(arena)
            })
            .collect();
        let bars = row(arena, if cx.narrow() { 2.0 } else { 3.0 }, bars);
        let bars = div()
            .row()
            .w_full()
            .h(38.0)
            .items_center()
            .child(bars)
            .build(arena);
        let mut kids = vec![head, bars];
        if chosen / DAYS == k {
            let ago = chosen % DAYS;
            let when = match ago {
                0 => "Today".to_string(),
                1 => "Yesterday".to_string(),
                n => format!("{n} days ago"),
            };
            let (color, words) = match bad.iter().find(|b| b.0 == ago) {
                Some((_, m, what)) => (
                    if *m > 30 { c.danger } else { c.warning },
                    format!("{when}, {m} minutes. {what}"),
                ),
                None => (c.success, format!("{when}. A good day, no trouble.")),
            };
            let dot = div().w(8.0).h(8.0).shrink_0().rounded(4.0).bg(color);
            let dot = dot.build(arena);
            let words = text(arena, words, c.text_secondary, 12.5);
            let words = div().grow(1.0).basis_0().min_w(0.0).child(words);
            let words = words.build(arena);
            kids.push(row(arena, 9.0, vec![dot, words]));
        }
        rows.push(div().col().w_full().gap(8.0).children(kids).build(arena));
    }
    let old = muted(arena, t, &format!("{days} days ago"));
    let new = muted(arena, t, "Today");
    rows.push(spread(arena, vec![old, new]));
    let card = panel(arena, t, 20.0, rows);
    page(arena, cx, vec![top, card])
}

/// City, and the share of all requests each machine takes.
const MACHINES: [(&str, f32); 8] = [
    ("Oslo 1", 0.14),
    ("Oslo 2", 0.11),
    ("Lyon 1", 0.16),
    ("Lyon 2", 0.09),
    ("Turin 1", 0.13),
    ("Turin 2", 0.15),
    ("Porto 1", 0.12),
    ("Porto 2", 0.10),
];
/// All requests in a second.
const TRAFFIC: f32 = 4_200.0;
/// What one machine can take.
const ROOM: f32 = 900.0;

fn servers(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, MACHINES.len(), 2);
    let out: Vec<bool> = (0..MACHINES.len())
        .map(|k| flag(arena, cx.i, 1 + k as u64, false))
        .collect();
    let working: f32 = (0..MACHINES.len())
        .filter(|k| !out[*k])
        .map(|k| MACHINES[k].1)
        .sum();
    let load = |k: usize| {
        if out[k] {
            0.0
        } else {
            MACHINES[k].1 / working * TRAFFIC / ROOM
        }
    };
    let color = |x: f32| match x {
        x if x > 0.95 => c.danger,
        x if x > 0.75 => c.warning,
        _ => c.success,
    };
    let left_in = out.iter().filter(|o| !**o).count();
    let hottest = (0..MACHINES.len()).map(load).fold(0.0, f32::max);

    let title = heading(
        arena,
        t,
        "Servers",
        &format!("{TRAFFIC:.0} requests a second on {left_in} machines"),
        21.0,
    );
    let state = match hottest {
        x if x > 0.95 => badge(arena, t, "Too hot", BadgeTone::Danger),
        x if x > 0.75 => badge(arena, t, "Warm", BadgeTone::Warning),
        _ => badge(arena, t, "Room to spare", BadgeTone::Success),
    };
    let title = div()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .child(title)
        .build(arena);
    let top = row(arena, 12.0, vec![title, state]);

    let columns = if cx.narrow() { 2 } else { 4 };
    let mut grid = Vec::new();
    for line in (0..MACHINES.len()).collect::<Vec<_>>().chunks(columns) {
        let mut tiles = Vec::new();
        for &k in line {
            let x = arena.animate_spring(key(cx.i, 12 + k as u64), load(k));
            let on = k == now;
            let tint = if out[k] { c.text_muted } else { color(load(k)) };
            let name = text_medium(arena, MACHINES[k].0, c.text, 12.5);
            let share = if out[k] {
                "Out".to_string()
            } else {
                format!("{:.0}%", x * 100.0)
            };
            let share = text_semibold(arena, share, tint, 20.0);
            let level = div()
                .absolute()
                .inset(None, Some(0.0), Some(0.0), Some(0.0))
                .h(78.0 * x.clamp(0.0, 1.0))
                .bg(tint.with_alpha(0.16))
                .build(arena);
            tiles.push(
                div()
                    .col()
                    .grow(1.0)
                    .basis_0()
                    .min_w(0.0)
                    .h(78.0)
                    .p(12.0)
                    .justify_between()
                    .rounded(t.radius.md)
                    .clip()
                    .bg(c.surface)
                    .border(1.0, if on { c.accent } else { c.border })
                    .cursor(CursorStyle::Pointer)
                    .on_click(set(cx.i, 0, k))
                    .accessible(Accessible::new(AccessRole::Button, MACHINES[k].0).selected(on))
                    .children([level, name, share])
                    .build(arena),
            );
        }
        grid.push(row(arena, 10.0, tiles));
    }
    let grid = div().col().w_full().gap(10.0).children(grid).build(arena);

    let (name, share) = MACHINES[now];
    let x = load(now);
    let hour: Vec<f32> = (0..32)
        .map(|k| {
            let k = k as f32;
            // The last few minutes lead to the load it has now.
            let wave = 0.5 + 0.09 * (k * 0.7 + share * 40.0).sin() + 0.05 * (k * 1.9).cos();
            wave + (x - wave) * ((k - 23.0) / 8.0).clamp(0.0, 1.0)
        })
        .collect();
    let tone = match x {
        x if x > 0.95 => SparklineTone::Danger,
        x if x > 0.75 => SparklineTone::Warning,
        _ => SparklineTone::Success,
    };
    let chart_w = cx.w - if cx.narrow() { 68.0 } else { 90.0 };
    let chart = Sparkline::new(&hour)
        .size(chart_w, 74.0)
        .tone(tone)
        .build(arena, t);
    let words = if out[now] {
        "Taken out. Its work moved to the others.".to_string()
    } else {
        format!("{:.0} requests a second, the last hour", x * ROOM)
    };
    let words = two_lines(arena, t, name, &words);
    let act = button(
        arena,
        t,
        if out[now] { "Put back" } else { "Take out" },
        if out[now] {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Outline
        },
        // The last machine stays.
        if !out[now] && left_in == 1 {
            set(cx.i, 0, now)
        } else {
            toggle(cx.i, 1 + now as u64)
        },
    );
    let icon = tile(arena, t, IconKind::Server, color(x), 38.0);
    let head = row(arena, 12.0, vec![icon, words, act]);
    let detail = panel(arena, t, 14.0, vec![head, chart]);
    page(arena, cx, vec![top, grid, detail])
}
