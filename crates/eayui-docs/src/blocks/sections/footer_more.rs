//! Footers `267..=271` (CTA topped, app download, status, legal compact, dark contrast)
//! and the shared footer snippets.

use super::*;
use eayui_components::ui;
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
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                Container(
                    w_full,
                    gap: 16.0,
                    p: 22.0,
                    rounded: t.radius.lg,
                    bg_linear: (120.0, c.accent, c.info),
                    if narrow { col } else { row, items_center, justify_between },
                    children: [
                        Column(
                            gap: 6.0,
                            children: [
                                Text(
                                    "Ready to ship calmer releases?",
                                    color: c.on_accent,
                                    size: 20.0,
                                    weight: SemiBold,
                                ),
                                Text(
                                    "Free for small teams. No credit card.",
                                    color: c.on_accent.with_alpha(0.8),
                                    size: 13.0,
                                ),
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Button(
                                    "Start free",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                ),
                                Button(
                                    "Talk to sales",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Outline,
                                ),
                            ],
                        ),
                    ],
                ),
                sitemap(arena, t, narrow),
                bottom(arena, t, vec![]),
            ],
        )
    )
}

fn store_btn(arena: &mut UiArena, t: &EayTheme, icon: IconKind, small: &str, big: &str) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            px: 12.0,
            py: 6.0,
            rounded: t.radius.md,
            border: (1.0, c.border_strong),
            bg: c.canvas,
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            children: [
                Icon(icon, size: 18.0, color: c.text),
                Column(
                    children: [
                        Text(small, color: c.text_muted, size: 10.0),
                        Text(big, color: c.text, size: 13.0, weight: SemiBold),
                    ],
                ),
            ],
        )
    )
}

/// Deterministic 9x9 scan code (decorative, not a real QR).
fn scan_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Column(
            gap: 1.0,
            p: 8.0,
            rounded: t.radius.md,
            bg: c.canvas,
            border: (1.0, c.border),
            children: [
                for y in 0..9u32 {
                    Row(
                        gap: 1.0,
                        children: [
                            for x in 0..9u32 {
                                let finder =
                                    (x < 3 && y < 3) || (x > 5 && y < 3) || (x < 3 && y > 5);
                                let on = finder || (x * 7 + y * 13 + x * y) % 3 == 0;
                                Container(
                                    w: 7.0,
                                    h: 7.0,
                                    rounded: 1.5,
                                    bg: if on { c.text } else { c.surface.with_alpha(0.0) },
                                )
                            }
                        ],
                    )
                }
            ],
        )
    )
}

fn app_download(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let rating = pick(arena, index, 0, 6, 0);
    let rate_lbl = if rating == 0 {
        "Tap to rate".to_string()
    } else {
        format!("You rated {rating}/5 · thanks!")
    };
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                Container(
                    w_full,
                    gap: 20.0,
                    if narrow { col } else { row, items_center, justify_between },
                    children: [
                        Column(
                            gap: 12.0,
                            children: [
                                Text(
                                    "Take Northbeam with you",
                                    color: c.text,
                                    size: 16.0,
                                    weight: SemiBold,
                                ),
                                Text(
                                    "Offline notes, instant sync, widgets on your home screen.",
                                    color: c.text_muted,
                                    size: 12.5,
                                ),
                                Row(
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        store_btn(
                                            arena,
                                            t,
                                            IconKind::Apple,
                                            "Download on",
                                            "iOS & iPadOS",
                                        ),
                                        store_btn(
                                            arena,
                                            t,
                                            IconKind::Smartphone,
                                            "Get it for",
                                            "Android",
                                        ),
                                    ],
                                ),
                                Row(
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Row(
                                            items_center,
                                            gap: 2.0,
                                            children: [
                                                for i in 1..=5usize {
                                                    let on = i <= rating;
                                                    Row(
                                                        cursor: CursorStyle::Pointer,
                                                        on_click: set(index, 0, i),
                                                        child: Icon(
                                                            IconKind::Star,
                                                            size: 15.0,
                                                            color: if on {
                                                                c.warning
                                                            } else {
                                                                c.border_strong
                                                            },
                                                        ),
                                                    )
                                                }
                                            ],
                                        ),
                                        Text(rate_lbl, color: c.text_muted, size: 12.0),
                                    ],
                                ),
                            ],
                        ),
                        Column(
                            items_center,
                            gap: 6.0,
                            children: [
                                scan_code(arena, t),
                                Text("Scan to install", color: c.text_muted, size: 11.0),
                            ],
                        ),
                    ],
                ),
                bottom(arena, t, vec![]),
            ],
        )
    )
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
    let ver = ui!(arena, t =>
        Text("v0.18.0 · build 4f2a9c", color: c.text_muted, size: 11.0, family: Mono)
    );
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                Row(
                    items_center,
                    gap: 10.0,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            px: 10.0,
                            py: 5.0,
                            rounded: t.radius.full,
                            border: (1.0, tone.with_alpha(0.5)),
                            bg: tone.with_alpha(0.08),
                            cursor: CursorStyle::Pointer,
                            on_click: set(index, 0, (st + 1) % STATES.len()),
                            children: [
                                Container(w: 8.0, h: 8.0, rounded: 99.0, bg: tone),
                                Text(label, color: c.text, size: 12.5, weight: Medium, no_wrap),
                            ],
                        ),
                        Text("Click the status to cycle it", color: c.text_muted, size: 11.5),
                    ],
                ),
                Row(
                    w_full,
                    gap: 2.0,
                    children: [
                        // 30 days of uptime; today's bar follows the current state.
                        for d in 0..30u32 {
                            let col = if d == 29 {
                                tone
                            } else if d == 11 || d == 23 {
                                c.warning
                            } else {
                                c.success
                            };
                            Container(grow: 1.0, h: 22.0, rounded: 2.0, bg: col.with_alpha(0.85))
                        }
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("30 days ago", color: c.text_muted, size: 11.0),
                        Text("99.97% uptime", color: c.text_secondary, size: 11.0, family: Mono),
                        Text("Today", color: c.text_muted, size: 11.0),
                    ],
                ),
                bottom(arena, t, vec![ver]),
            ],
        )
    )
}

fn legal_compact(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let opted_out = flag(arena, index, 0, false);
    let knob_x = arena.animate_spring(key(index, 1), if opted_out { 14.0 } else { 0.0 });
    ui!(arena, t =>
        Column(
            w_full,
            px: 24.0,
            py: 14.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            child: Row(
                wrap,
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Row(
                        items_center,
                        gap: 16.0,
                        children: [
                            Text("© 2026 Northbeam Labs", color: c.text_muted, size: 12.0, no_wrap),
                            Row(
                                items_center,
                                gap: 14.0,
                                children: [
                                    for l in ["Privacy", "Terms", "Cookies", "Accessibility"].iter() {
                                        foot_link(arena, t, l)
                                    }
                                ],
                            ),
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 8.0,
                        cursor: CursorStyle::Pointer,
                        on_click: toggle(index, 0),
                        children: [
                            Row(
                                items_center,
                                w: 32.0,
                                h: 18.0,
                                p: 2.0,
                                rounded: 99.0,
                                bg: if opted_out { c.accent } else { c.border_strong },
                                child: Container(
                                    w: 14.0,
                                    h: 14.0,
                                    rounded: 99.0,
                                    bg: c.on_accent,
                                    translate: (knob_x, 0.0),
                                ),
                            ),
                            Text(
                                "Do not sell or share my data",
                                color: c.text_secondary,
                                size: 12.0,
                                no_wrap,
                            ),
                        ],
                    ),
                ],
            ),
        )
    )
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
    let left = ui!(arena, t =>
        Column(
            gap: 8.0,
            children: [
                Text("NORTHBEAM", color: fg, size: 15.0, weight: SemiBold),
                Text("Infrastructure for quiet teams.", color: muted, size: 12.5),
            ],
        )
    );
    let cols: Vec<NodeId> = COLS
        .iter()
        .map(|(h, links)| {
            ui!(arena, t =>
                Column(
                    gap: 8.0,
                    children: [
                        Text(*h, color: fg, size: 12.5, weight: SemiBold),
                        for l in links.iter() {
                            Text(*l, color: muted, size: 12.5)
                        }
                    ],
                )
            )
        })
        .collect();
    let links = grid(arena, cols, if narrow { 2 } else { 4 }, 20.0);
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: bg,
            children: [
                split(arena, narrow, left, links),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    pt: 14.0,
                    border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, line),
                    children: [
                        Text("© 2026 Northbeam Labs", color: muted, size: 12.0),
                        Row(
                            px: 10.0,
                            py: 4.0,
                            rounded: t.radius.full,
                            border: (1.0, accent),
                            cursor: CursorStyle::Pointer,
                            on_click: toggle(index, 0),
                            child: Text(
                                if inverted { "Back to dark" } else { "Invert" },
                                color: accent,
                                size: 12.0,
                                weight: Medium,
                            ),
                        ),
                    ],
                ),
            ],
        )
    )
}

pub(super) fn accordion(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let logo = brand(arena, t, "Northbeam", IconKind::Compass);
    if !narrow {
        return ui!(arena, t =>
            Column(
                w_full,
                p: 24.0,
                gap: 22.0,
                bg: c.surface,
                border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
                children: [
                    logo,
                    sitemap(arena, t, false),
                    Text(
                        "Switch the preview to Mobile to fold these columns.",
                        color: c.text_muted,
                        size: 12.0,
                    ),
                    bottom(arena, t, vec![]),
                ],
            )
        );
    }
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                logo,
                for (i, (h, links)) in COLS.iter().enumerate() {
                    let slot = 4 + i as u64;
                    let open = flag(arena, index, slot, i == 0);
                    let spin = arena
                        .animate_spring(key(index, 12 + i as u64), if open { 180.0 } else { 0.0 });
                    let body =
                        arena.collapsible_box(key(index, 20 + i as u64), open, |a| ui!(a, t =>
                            Column(
                                gap: 8.0,
                                pb: 10.0,
                                children: [
                                    for l in links.iter() {
                                        foot_link(a, t, l)
                                    }
                                ],
                            )
                        ));
                    Column(
                        w_full,
                        border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                py: 10.0,
                                cursor: CursorStyle::Pointer,
                                on_click: toggle(index, slot),
                                children: [
                                    Text(*h, color: c.text, size: 12.5, weight: SemiBold, no_wrap),
                                    Row(
                                        rotate: spin,
                                        child: Icon(
                                            IconKind::ChevronDown,
                                            size: 13.0,
                                            color: c.text_muted,
                                        ),
                                    ),
                                ],
                            ),
                            ..body,
                        ],
                    )
                }
                bottom(arena, t, vec![]),
            ],
        )
    )
}
