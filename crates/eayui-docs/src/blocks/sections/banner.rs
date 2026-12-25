//! `Banner` section blocks (`indices 288..=295`) in three subgroups:
//! `Promotions`, `System notices`, `Messaging`.
//!
//! Auto-state slot `0` is always "dismissed" (every banner has a restore link);
//! slots `1..` hold per-banner state.

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{ROUTES, bar, brand, flag, key, link, page_stub, pick, set, toggle};
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{CursorStyle, EayTheme, NodeId, Rgba, UiArena};

#[path = "banner_more.rs"]
mod more;

const WIDGETS: &[&str] = &["alert", "button", "badge", "icon"];
const FAQS: &[(&str, &str)] = &[
    (
        "How do dismiss and restore work here?",
        "Each banner keeps a dismissed flag in arena auto-state. Dismissing collapses it to a one-line restore link, so you can bring it back while previewing; in an app, persist that flag per user instead.",
    ),
    STD_FAQ_THEME,
    STD_FAQ_RESPONSIVE,
];

macro_rules! bn {
    ($idx:expr, $slug:expr, $short:expr, $title:expr, $sub:expr, $sum:expr) => {
        BlockEntry {
            index: $idx,
            slug: $slug,
            short_name: $short,
            title: $title,
            category: BlockCategory::Banner,
            subgroup: $sub,
            summary: $sum,
            overview: $sum,
            widgets: WIDGETS,
            faqs: FAQS,
        }
    };
}

/// The 8 banner blocks in subgroup display order.
#[rustfmt::skip]
pub(super) const ENTRIES: &[BlockEntry] = &[
    bn!(288, "banner-countdown-sale", "Countdown Sale", "Countdown Sale Banner", "Promotions",
        "Sale strip with a live days / hours / minutes / seconds countdown."),
    bn!(289, "banner-gradient-launch", "Gradient Launch", "Gradient Launch Banner", "Promotions",
        "Full-bleed gradient launch announcement with a read-more pill."),
    bn!(290, "banner-floating-install", "Floating Install", "Floating Install Banner", "Promotions",
        "Card floating over the page bottom, offering the desktop app."),
    bn!(291, "banner-incident", "Incident Severity", "Incident & Maintenance Banner", "System notices",
        "Status notice that cycles maintenance, degraded, outage and resolved tones."),
    bn!(292, "banner-usage-limit", "Usage Limit", "Usage Limit Banner", "System notices",
        "Storage meter that turns amber then red as uploads approach the plan limit."),
    bn!(293, "banner-region", "Region Suggestion", "Region Suggestion Banner", "System notices",
        "Suggests the local store and currency, and updates the header when accepted."),
    bn!(294, "banner-rotating", "Rotating Messages", "Rotating Messages Banner", "Messaging",
        "Auto-advancing messages with prev / next, dots and pause."),
    bn!(295, "banner-beta-optin", "Beta Opt-in", "Beta Opt-in Banner", "Messaging",
        "Invites users into a beta with an inline switch and a feedback link once enabled."),
];

/// Renders banner `index` at preview width `w` (`None` if not a banner block).
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> Option<NodeId> {
    let t = &app.theme;
    let narrow = w < 640.0;
    let dismissed = flag(arena, index, 0, false);
    let kids: Vec<NodeId> = match index {
        290 => return Some(floating(arena, t, index)),
        288 | 289 | 291 => {
            let top = if dismissed {
                restore(arena, t, index)
            } else if index == 288 {
                countdown(arena, t, index, narrow)
            } else if index == 289 {
                launch(arena, t, index)
            } else {
                incident(arena, t, index)
            };
            vec![
                top,
                header(arena, t, index, None),
                page_stub(arena, t, 120.0),
            ]
        }
        292..=295 => more::render(arena, t, index, narrow, dismissed),
        _ => return None,
    };
    Some(ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [..kids],
        )
    ))
}

// ── Shared pieces ───────────────────────────────────────────────────────────

/// Site header shown under each banner; `store` replaces the CTA with a store chip.
pub(super) fn header(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    store: Option<&str>,
) -> NodeId {
    let logo = brand(arena, t, "Ledgerly", IconKind::Layers);
    let active = pick(arena, index, 31, 3, 0);
    let nav = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (i, l) in ROUTES[..3].iter().enumerate() {
                    link(arena, t, l, i == active, set(index, 31, i))
                }
            ],
        )
    );
    let right = match store {
        Some(s) => {
            let c = &t.colors;
            ui!(arena, t =>
                Row(
                    items_center,
                    gap: 6.0,
                    px: 10.0,
                    py: 5.0,
                    rounded: t.radius.full,
                    border: (1.0, c.border),
                    children: [
                        Icon(IconKind::Globe, size: 13.0, color: c.text_muted),
                        Text(s, color: c.text, size: 12.0, weight: Medium),
                    ],
                )
            )
        }
        None => ui!(arena, t =>
            Button("Sign in", size: ControlSize::Sm, variant: ButtonVariant::Ghost)
        ),
    };
    bar(arena, t, vec![logo, nav, right])
}

/// Dismiss `×` for banner `index` in `color`.
pub(super) fn close(arena: &mut UiArena, t: &EayTheme, index: usize, color: Rgba) -> NodeId {
    ui!(arena, t =>
        Row(
            items_center,
            justify_center,
            w: 26.0,
            h: 26.0,
            rounded: t.radius.sm,
            hover_bg: t.colors.hover,
            cursor: CursorStyle::Pointer,
            on_click: toggle(index, 0),
            child: Icon(IconKind::Close, size: 14.0, color: color),
        )
    )
}

/// One-line placeholder left after dismissing, with a restore link.
pub(super) fn restore(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            w_full,
            justify_center,
            py: 8.0,
            bg: c.elevated,
            child: Row(
                items_center,
                gap: 8.0,
                children: [
                    Text("Banner dismissed.", color: c.text_muted, size: 12.0),
                    Row(
                        cursor: CursorStyle::Pointer,
                        on_click: toggle(index, 0),
                        child: Text("Show it again", color: c.accent, size: 12.0, weight: Medium),
                    ),
                ],
            ),
        )
    )
}

/// Icon + message group.
pub(super) fn message(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    msg: &str,
    color: Rgba,
) -> NodeId {
    ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            shrink: 1.0,
            min_w: 0.0,
            children: [
                Icon(icon, size: 15.0, color: color),
                Text(msg, color: color, size: 12.5, weight: Medium),
            ],
        )
    )
}

// ── 288..=291 ───────────────────────────────────────────────────────────────

fn countdown(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    // Ticks once a second while visible; frozen under reduced motion.
    if !arena.reduced_motion {
        arena.loop_phase(1.0);
    }
    let start = 2 * 86_400 + 14 * 3_600 + 32 * 60 + 10;
    let left = (start - arena.elapsed_secs as i64).max(0);
    let parts = [
        (left / 86_400, "d"),
        (left / 3_600 % 24, "h"),
        (left / 60 % 60, "m"),
        (left % 60, "s"),
    ];
    let fg = c.canvas;
    let msg_s = if narrow {
        "Winter sale · 30% off"
    } else {
        "Winter sale · 30% off annual plans ends in"
    };
    ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_between,
            gap: 10.0,
            px: 16.0,
            py: 9.0,
            bg: c.text,
            children: [
                Row(
                    wrap,
                    items_center,
                    gap: 12.0,
                    children: [
                        message(arena, t, IconKind::Tag, msg_s, fg),
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                for (v, u) in parts.iter() {
                                    Row(
                                        items_center,
                                        gap: 3.0,
                                        children: [
                                            Row(
                                                px: 5.0,
                                                py: 2.0,
                                                rounded: 4.0,
                                                bg: fg.with_alpha(0.14),
                                                child: Text(
                                                    format!("{v:02}"),
                                                    color: fg,
                                                    size: 13.0,
                                                    family: Mono,
                                                ),
                                            ),
                                            Text(*u, color: fg.with_alpha(0.7), size: 11.0),
                                        ],
                                    )
                                }
                            ],
                        ),
                    ],
                ),
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        Button(
                            "Shop the sale",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Secondary,
                        ),
                        close(arena, t, index, fg.with_alpha(0.7)),
                    ],
                ),
            ],
        )
    )
}

fn launch(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let fg = c.on_accent;
    ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_between,
            gap: 10.0,
            px: 16.0,
            py: 10.0,
            bg_linear: (100.0, c.accent, c.info),
            children: [
                Row(
                    items_center,
                    gap: 8.0,
                    shrink: 1.0,
                    min_w: 0.0,
                    children: [
                        Row(
                            px: 6.0,
                            py: 1.0,
                            rounded: t.radius.full,
                            bg: fg,
                            child: Text("NEW", color: c.accent, size: 10.5, weight: SemiBold),
                        ),
                        Text(
                            "Ledgerly 2 is here: realtime sync for every table.",
                            color: fg,
                            size: 12.5,
                            weight: Medium,
                        ),
                    ],
                ),
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        Row(
                            px: 10.0,
                            py: 4.0,
                            rounded: t.radius.full,
                            border: (1.0, fg.with_alpha(0.5)),
                            hover_bg: fg.with_alpha(0.12),
                            cursor: CursorStyle::Pointer,
                            child: Text(
                                "Read the launch post  →",
                                color: fg,
                                size: 12.0,
                                weight: Medium,
                                no_wrap,
                            ),
                        ),
                        close(arena, t, index, fg.with_alpha(0.8)),
                    ],
                ),
            ],
        )
    )
}

fn floating(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let dismissed = flag(arena, index, 0, false);
    let installed = flag(arena, index, 1, false);
    let mut kids = vec![header(arena, t, index, None), page_stub(arena, t, 230.0)];
    if dismissed {
        kids.insert(0, restore(arena, t, index));
        return ui!(arena, t =>
            Column(
                w_full,
                rounded: t.radius.lg,
                border: (1.0, c.border),
                bg: c.canvas,
                clip,
                children: [..kids],
            )
        );
    }
    let rise = arena.animate_spring(key(index, 2), 1.0);
    let (h, s) = if installed {
        ("Desktop app installed", "Open it from your dock any time.")
    } else {
        (
            "Get the desktop app",
            "Faster search, offline notes, native shortcuts.",
        )
    };
    let card = ui!(arena, t =>
        Row(
            absolute,
            inset: (None, Some(16.0), Some(16.0), Some(16.0)),
            z_index: 10,
            wrap,
            items_center,
            gap: 12.0,
            p: 12.0,
            rounded: t.radius.lg,
            bg: c.elevated,
            border: (1.0, c.border),
            shadow_lg,
            opacity: rise.clamp(0.0, 1.0),
            translate: (0.0, (1.0 - rise) * 16.0),
            children: [
                Row(
                    items_center,
                    justify_center,
                    w: 38.0,
                    h: 38.0,
                    shrink_0,
                    rounded: t.radius.md,
                    bg: c.accent_subtle,
                    child: Icon(
                        if installed { IconKind::CircleCheck } else { IconKind::Download },
                        size: 18.0,
                        color: if installed { c.success } else { c.accent },
                    ),
                ),
                Column(
                    grow: 1.0,
                    min_w: 0.0,
                    gap: 2.0,
                    children: [
                        Text(h, color: c.text, size: 13.0, weight: SemiBold),
                        Text(s, color: c.text_muted, size: 12.0),
                    ],
                ),
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        Button(
                            "Not now",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Ghost,
                            on_click: toggle(index, 0),
                        ),
                        Button(
                            if installed { "Undo" } else { "Install" },
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                            on_click: toggle(index, 1),
                        ),
                    ],
                ),
            ],
        )
    );
    kids.push(card);
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.canvas,
            clip,
            children: [..kids],
        )
    )
}

const SEV: [(&str, IconKind); 4] = [
    (
        "Scheduled maintenance · Sat 02:00–04:00 UTC",
        IconKind::Wrench,
    ),
    (
        "Elevated error rates on the public API",
        IconKind::AlertTriangle,
    ),
    (
        "Major outage · dashboard unavailable",
        IconKind::AlertTriangle,
    ),
    ("Resolved · all systems normal", IconKind::CircleCheck),
];

fn incident(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let sev = pick(arena, index, 1, SEV.len(), 0);
    let tone = [c.info, c.warning, c.danger, c.success][sev];
    ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_between,
            gap: 10.0,
            px: 16.0,
            py: 9.0,
            bg: tone.with_alpha(0.12),
            children: [
                Row(
                    items_center,
                    gap: 8.0,
                    shrink: 1.0,
                    min_w: 0.0,
                    children: [
                        Container(w: 3.0, h: 18.0, rounded: 2.0, bg: tone),
                        message(arena, t, SEV[sev].1, SEV[sev].0, c.text),
                    ],
                ),
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Button(
                            "Cycle severity",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Ghost,
                            on_click: set(index, 1, (sev + 1) % SEV.len()),
                        ),
                        Text("Status page →", color: tone, size: 12.0, weight: Medium, no_wrap),
                        close(arena, t, index, c.text_muted),
                    ],
                ),
            ],
        )
    )
}
