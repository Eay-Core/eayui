//! Footers `267..=271` (CTA topped, app download, status, legal compact, dark contrast)
//! and the shared footer snippets.

use super::*;
use crate::blocks::navbar::btn;
use eayui_core::Rgba;

pub(super) fn render(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    match index {
        267 => cta_topped(arena, t, narrow),
        268 => app_download(arena, t, index, narrow),
        269 => status(arena, t, index),
        270 => legal_compact(arena, t, index),
        _ => dark_contrast(arena, t, index, narrow),
    }
}

fn cta_topped(arena: &mut UiArena, t: &EayTheme, narrow: bool) -> NodeId {
    let c = &t.colors;
    let h = text_semibold(arena, "Ready to ship calmer releases?", c.on_accent, 20.0);
    let s = text(
        arena,
        "Free for small teams. No credit card.",
        c.on_accent.with_alpha(0.8),
        13.0,
    );
    let copy = div().col().gap(6.0).children([h, s]).build(arena);
    let start = btn(arena, t, "Start free", ButtonVariant::Secondary);
    let sales = btn(arena, t, "Talk to sales", ButtonVariant::Outline);
    let ctas = group(arena, 8.0, vec![start, sales]);
    let mut card = div()
        .w_full()
        .gap(16.0)
        .p(22.0)
        .rounded(t.radius.lg)
        .bg_linear(120.0, c.accent, c.info)
        .children([copy, ctas]);
    card = if narrow {
        card.col()
    } else {
        card.row().items_center().justify_between()
    };
    let card = card.build(arena);
    let links = sitemap(arena, t, narrow);
    let b = bottom(arena, t, vec![]);
    shell(arena, t, vec![card, links, b])
}

fn store_btn(arena: &mut UiArena, t: &EayTheme, icon: IconKind, small: &str, big: &str) -> NodeId {
    let c = &t.colors;
    let ic = Icon::new(icon).size(18.0).color(c.text).build(arena, t);
    let s = text(arena, small, c.text_muted, 10.0);
    let b = text_semibold(arena, big, c.text, 13.0);
    let copy = div().col().children([s, b]).build(arena);
    div()
        .row()
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(6.0)
        .rounded(t.radius.md)
        .border(1.0, c.border_strong)
        .bg(c.canvas)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .children([ic, copy])
        .build(arena)
}

/// Deterministic 9x9 scan code (decorative, not a real QR).
fn scan_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let rows: Vec<NodeId> = (0..9u32)
        .map(|y| {
            let cells: Vec<NodeId> = (0..9u32)
                .map(|x| {
                    let finder = (x < 3 && y < 3) || (x > 5 && y < 3) || (x < 3 && y > 5);
                    let on = finder || (x * 7 + y * 13 + x * y) % 3 == 0;
                    div()
                        .w(7.0)
                        .h(7.0)
                        .rounded(1.5)
                        .bg(if on {
                            c.text
                        } else {
                            c.surface.with_alpha(0.0)
                        })
                        .build(arena)
                })
                .collect();
            div().row().gap(1.0).children(cells).build(arena)
        })
        .collect();
    div()
        .col()
        .gap(1.0)
        .p(8.0)
        .rounded(t.radius.md)
        .bg(c.canvas)
        .border(1.0, c.border)
        .children(rows)
        .build(arena)
}

fn app_download(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let rating = pick(arena, index, 0, 6, 0);
    let h = text_semibold(arena, "Take Northbeam with you", c.text, 16.0);
    let s = text(
        arena,
        "Offline notes, instant sync, widgets on your home screen.",
        c.text_muted,
        12.5,
    );
    let ios = store_btn(arena, t, IconKind::Apple, "Download on", "iOS & iPadOS");
    let android = store_btn(arena, t, IconKind::Smartphone, "Get it for", "Android");
    let stores = group(arena, 8.0, vec![ios, android]);
    let stars: Vec<NodeId> = (1..=5usize)
        .map(|i| {
            let on = i <= rating;
            let st = Icon::new(IconKind::Star)
                .size(15.0)
                .color(if on { c.warning } else { c.border_strong })
                .build(arena, t);
            div()
                .row()
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .child(st)
                .build(arena)
        })
        .collect();
    let star_row = group(arena, 2.0, stars);
    let rate_lbl = if rating == 0 {
        "Tap to rate".to_string()
    } else {
        format!("You rated {rating}/5 · thanks!")
    };
    let rate_t = text(arena, rate_lbl, c.text_muted, 12.0);
    let rate = group(arena, 8.0, vec![star_row, rate_t]);
    let left = div()
        .col()
        .gap(12.0)
        .children([h, s, stores, rate])
        .build(arena);
    let code = scan_code(arena, t);
    let cap = text(arena, "Scan to install", c.text_muted, 11.0);
    let right = div()
        .col()
        .items_center()
        .gap(6.0)
        .children([code, cap])
        .build(arena);
    let mut top = div().w_full().gap(20.0).children([left, right]);
    top = if narrow {
        top.col()
    } else {
        top.row().items_center().justify_between()
    };
    let top = top.build(arena);
    let b = bottom(arena, t, vec![]);
    shell(arena, t, vec![top, b])
}

const STATES: [(&str, u8); 3] = [
    ("All systems operational", 0),
    ("Degraded API latency", 1),
    ("Partial outage in eu-west", 2),
];

fn status(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let st = pick(arena, index, 0, STATES.len(), 0);
    let (label, sev) = STATES[st];
    let tone = match sev {
        0 => c.success,
        1 => c.warning,
        _ => c.danger,
    };
    let dot = div().w(8.0).h(8.0).rounded(99.0).bg(tone).build(arena);
    let l = text_medium(arena, label, c.text, 12.5);
    let l = text_no_wrap(arena, l);
    let pill = div()
        .row()
        .items_center()
        .gap(8.0)
        .px(10.0)
        .py(5.0)
        .rounded(t.radius.full)
        .border(1.0, tone.with_alpha(0.5))
        .bg(tone.with_alpha(0.08))
        .cursor(CursorStyle::Pointer)
        .on_click(set(index, 0, (st + 1) % STATES.len()))
        .children([dot, l])
        .build(arena);
    let hint = text(arena, "Click the status to cycle it", c.text_muted, 11.5);
    let head = group(arena, 10.0, vec![pill, hint]);
    // 30 days of uptime; today's bar follows the current state.
    let bars: Vec<NodeId> = (0..30u32)
        .map(|d| {
            let col = if d == 29 {
                tone
            } else if d == 11 || d == 23 {
                c.warning
            } else {
                c.success
            };
            div()
                .grow(1.0)
                .h(22.0)
                .rounded(2.0)
                .bg(col.with_alpha(0.85))
                .build(arena)
        })
        .collect();
    let strip = div().row().w_full().gap(2.0).children(bars).build(arena);
    let up = text(arena, "30 days ago", c.text_muted, 11.0);
    let pct = text_mono(arena, "99.97% uptime", c.text_secondary, 11.0);
    let today = text(arena, "Today", c.text_muted, 11.0);
    let axis = spread(arena, vec![up, pct, today]);
    let ver = text_mono(arena, "v0.18.0 · build 4f2a9c", c.text_muted, 11.0);
    let b = bottom(arena, t, vec![ver]);
    shell(arena, t, vec![head, strip, axis, b])
}

fn legal_compact(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let opted_out = flag(arena, index, 0, false);
    let links: Vec<NodeId> = ["Privacy", "Terms", "Cookies", "Accessibility"]
        .iter()
        .map(|l| foot_link(arena, t, l))
        .collect();
    let nav = group(arena, 14.0, links);
    let knob_x = arena.animate_spring(key(index, 1), if opted_out { 14.0 } else { 0.0 });
    let knob = div()
        .w(14.0)
        .h(14.0)
        .rounded(99.0)
        .bg(c.on_accent)
        .translate(knob_x, 0.0)
        .build(arena);
    let track = div()
        .row()
        .items_center()
        .w(32.0)
        .h(18.0)
        .p(2.0)
        .rounded(99.0)
        .bg(if opted_out { c.accent } else { c.border_strong })
        .child(knob)
        .build(arena);
    let lbl = text(
        arena,
        "Do not sell or share my data",
        c.text_secondary,
        12.0,
    );
    let lbl = text_no_wrap(arena, lbl);
    let switch = div()
        .row()
        .items_center()
        .gap(8.0)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 0))
        .children([track, lbl])
        .build(arena);
    let copy = text(arena, "© 2026 Northbeam Labs", c.text_muted, 12.0);
    let copy = text_no_wrap(arena, copy);
    let left = group(arena, 16.0, vec![copy, nav]);
    let row = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(12.0)
        .children([left, switch])
        .build(arena);
    div()
        .col()
        .w_full()
        .px(24.0)
        .py(14.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
        .child(row)
        .build(arena)
}

fn dark_contrast(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let inverted = flag(arena, index, 0, false);
    // Fixed palette so the footer stays dark (or light) whatever the app theme is.
    let (bg, fg, muted, line) = if inverted {
        (
            Rgba::rgba8(250, 250, 249, 255),
            Rgba::rgba8(17, 17, 19, 255),
            Rgba::rgba8(90, 90, 98, 255),
            Rgba::rgba8(226, 226, 230, 255),
        )
    } else {
        (
            Rgba::rgba8(11, 11, 13, 255),
            Rgba::rgba8(244, 244, 246, 255),
            Rgba::rgba8(150, 150, 160, 255),
            Rgba::rgba8(38, 38, 44, 255),
        )
    };
    let accent = t.colors.accent;
    let word = text_semibold(arena, "NORTHBEAM", fg, 15.0);
    let tag = text(arena, "Infrastructure for quiet teams.", muted, 12.5);
    let left = div().col().gap(8.0).children([word, tag]).build(arena);
    let cols: Vec<NodeId> = COLS
        .iter()
        .map(|(h, links)| {
            let mut kids = vec![text_semibold(arena, *h, fg, 12.5)];
            kids.extend(links.iter().map(|l| text(arena, *l, muted, 12.5)));
            div().col().gap(8.0).children(kids).build(arena)
        })
        .collect();
    let links = grid(arena, cols, if narrow { 2 } else { 4 }, 20.0);
    let top = split(arena, narrow, left, links);
    let copy = text(arena, "© 2026 Northbeam Labs", muted, 12.0);
    let inv_l = text_medium(
        arena,
        if inverted { "Back to dark" } else { "Invert" },
        accent,
        12.0,
    );
    let inv = div()
        .row()
        .px(10.0)
        .py(4.0)
        .rounded(t.radius.full)
        .border(1.0, accent)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 0))
        .child(inv_l)
        .build(arena);
    let row = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .pt(14.0)
        .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, line))
        .children([copy, inv])
        .build(arena);
    div()
        .col()
        .w_full()
        .p(24.0)
        .gap(22.0)
        .bg(bg)
        .children([top, row])
        .build(arena)
}

pub(super) const FOOTER_UI: &str = r#"use eayui_components::ui;

let footer = ui!(arena, theme =>
    Column(w_full, p: 24.0, gap: 22.0, bg: theme.colors.surface, children: [
        Row(w_full, gap: 20.0, children: [
            for (title, links) in COLS.iter() {
                Column(grow: 1.0, gap: 8.0, children: [
                    Text(*title, weight: SemiBold, size: 12.5),
                    for l in links.iter() {
                        Text(*l, color: theme.colors.text_muted, size: 12.5)
                    }
                ])
            }
        ]),
        Row(w_full, justify_between, children: [
            Text("© 2026 Northbeam Labs", color: theme.colors.text_muted),
        ]),
    ])
);"#;

pub(super) const FOOTER_BUILDER: &str = r#"use eayui_core::{div, text, text_semibold, BorderSides};

let c = &theme.colors;
let narrow = arena.viewport_width < 640.0;
let cols: Vec<_> = COLS
    .iter()
    .map(|(title, links)| {
        let mut kids = vec![text_semibold(arena, *title, c.text, 12.5)];
        kids.extend(links.iter().map(|l| text(arena, *l, c.text_muted, 12.5)));
        div().col().grow(1.0).basis_0().gap(8.0).children(kids).build(arena)
    })
    .collect();
// Two columns per row when narrow, four otherwise.
let rows: Vec<_> = cols
    .chunks(if narrow { 2 } else { 4 })
    .map(|r| div().row().w_full().gap(20.0).children(r.to_vec()).build(arena))
    .collect();
let footer = div()
    .col()
    .w_full()
    .p(24.0)
    .gap(22.0)
    .bg(c.surface)
    .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
    .children(rows)
    .build(arena);"#;
