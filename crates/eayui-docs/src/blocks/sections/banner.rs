//! `Banner` section blocks (`indices 288..=295`) in three subgroups:
//! `Promotions`, `System notices`, `Messaging`.
//!
//! Auto-state slot `0` is always "dismissed" (every banner has a restore link);
//! slots `1..` hold per-banner state.

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{
    ROUTES, bar, brand, flag, group, key, link, page_stub, pick, set, stage, toggle,
};
use crate::code_syntax::CodeSyntax;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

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
            subgroup: Some($sub),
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
    let kids = match index {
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
    Some(stage(arena, t, kids))
}

/// Copyable snippet for banner `index`.
pub(super) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    if !(288..=295).contains(&index) {
        return None;
    }
    Some(match syntax {
        CodeSyntax::UiMacro => more::BANNER_UI,
        CodeSyntax::Builder => more::BANNER_BUILDER,
    })
}

// ── Shared pieces ───────────────────────────────────────────────────────────

/// Small button wired to `action`.
pub(super) fn act_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    variant: ButtonVariant,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    Button::new(label)
        .size(ControlSize::Sm)
        .variant(variant)
        .on_click(action)
        .build(arena, t)
}

/// Site header shown under each banner; `store` replaces the CTA with a store chip.
pub(super) fn header(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    store: Option<&str>,
) -> NodeId {
    let logo = brand(arena, t, "Ledgerly", IconKind::Layers);
    let active = pick(arena, index, 31, 3, 0);
    let links: Vec<NodeId> = ROUTES[..3]
        .iter()
        .enumerate()
        .map(|(i, l)| link(arena, t, l, i == active, set(index, 31, i)))
        .collect();
    let nav = group(arena, 2.0, links);
    let right = match store {
        Some(s) => {
            let c = &t.colors;
            let ic = Icon::new(IconKind::Globe)
                .size(13.0)
                .color(c.text_muted)
                .build(arena, t);
            let l = text_medium(arena, s, c.text, 12.0);
            div()
                .row()
                .items_center()
                .gap(6.0)
                .px(10.0)
                .py(5.0)
                .rounded(t.radius.full)
                .border(1.0, c.border)
                .children([ic, l])
                .build(arena)
        }
        None => Button::new("Sign in")
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Ghost)
            .build(arena, t),
    };
    bar(arena, t, vec![logo, nav, right])
}

/// Banner strip: wraps on narrow widths, content left, actions right.
pub(super) fn strip(arena: &mut UiArena, bg: Rgba, kids: Vec<NodeId>) -> NodeId {
    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(10.0)
        .px(16.0)
        .py(9.0)
        .bg(bg)
        .children(kids)
        .build(arena)
}

/// Dismiss `×` for banner `index` in `color`.
pub(super) fn close(arena: &mut UiArena, t: &EayTheme, index: usize, color: Rgba) -> NodeId {
    let ic = Icon::new(IconKind::Close)
        .size(14.0)
        .color(color)
        .build(arena, t);
    div()
        .row()
        .items_center()
        .justify_center()
        .w(26.0)
        .h(26.0)
        .rounded(t.radius.sm)
        .hover_bg(t.colors.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 0))
        .child(ic)
        .build(arena)
}

/// One-line placeholder left after dismissing, with a restore link.
pub(super) fn restore(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let l = text(arena, "Banner dismissed.", c.text_muted, 12.0);
    let r = text_medium(arena, "Show it again", c.accent, 12.0);
    let r = div()
        .row()
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 0))
        .child(r)
        .build(arena);
    let row = group(arena, 8.0, vec![l, r]);
    div()
        .row()
        .w_full()
        .justify_center()
        .py(8.0)
        .bg(c.elevated)
        .child(row)
        .build(arena)
}

/// Icon + message group.
pub(super) fn message(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    msg: &str,
    color: Rgba,
) -> NodeId {
    let ic = Icon::new(icon).size(15.0).color(color).build(arena, t);
    let m = text_medium(arena, msg, color, 12.5);
    div()
        .row()
        .items_center()
        .gap(8.0)
        .shrink(1.0)
        .min_w(0.0)
        .children([ic, m])
        .build(arena)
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
    let cells: Vec<NodeId> = parts
        .iter()
        .map(|(v, u)| {
            let n = text_mono(arena, format!("{v:02}"), fg, 13.0);
            let tile = div()
                .row()
                .px(5.0)
                .py(2.0)
                .rounded(4.0)
                .bg(fg.with_alpha(0.14))
                .child(n)
                .build(arena);
            let unit = text(arena, *u, fg.with_alpha(0.7), 11.0);
            group(arena, 3.0, vec![tile, unit])
        })
        .collect();
    let clock = group(arena, 6.0, cells);
    let msg_s = if narrow {
        "Winter sale · 30% off"
    } else {
        "Winter sale · 30% off annual plans ends in"
    };
    let msg = message(arena, t, IconKind::Tag, msg_s, fg);
    let left_g = div()
        .row()
        .wrap()
        .items_center()
        .gap(12.0)
        .children([msg, clock])
        .build(arena);
    let shop = Button::new("Shop the sale")
        .size(ControlSize::Sm)
        .variant(ButtonVariant::Secondary)
        .build(arena, t);
    let x = close(arena, t, index, fg.with_alpha(0.7));
    let right = group(arena, 6.0, vec![shop, x]);
    strip(arena, c.text, vec![left_g, right])
}

fn launch(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let fg = c.on_accent;
    let tag = text_semibold(arena, "NEW", c.accent, 10.5);
    let tag = div()
        .row()
        .px(6.0)
        .py(1.0)
        .rounded(t.radius.full)
        .bg(fg)
        .child(tag)
        .build(arena);
    let m = text_medium(
        arena,
        "Ledgerly 2 is here: realtime sync for every table.",
        fg,
        12.5,
    );
    let msg = div()
        .row()
        .items_center()
        .gap(8.0)
        .shrink(1.0)
        .min_w(0.0)
        .children([tag, m])
        .build(arena);
    let more_l = text_medium(arena, "Read the launch post  →", fg, 12.0);
    let more_l = text_no_wrap(arena, more_l);
    let more = div()
        .row()
        .px(10.0)
        .py(4.0)
        .rounded(t.radius.full)
        .border(1.0, fg.with_alpha(0.5))
        .hover_bg(fg.with_alpha(0.12))
        .cursor(CursorStyle::Pointer)
        .child(more_l)
        .build(arena);
    let x = close(arena, t, index, fg.with_alpha(0.8));
    let right = group(arena, 6.0, vec![more, x]);
    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(10.0)
        .px(16.0)
        .py(10.0)
        .bg_linear(100.0, c.accent, c.info)
        .children([msg, right])
        .build(arena)
}

fn floating(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let dismissed = flag(arena, index, 0, false);
    let installed = flag(arena, index, 1, false);
    let mut kids = vec![header(arena, t, index, None), page_stub(arena, t, 230.0)];
    if dismissed {
        kids.insert(0, restore(arena, t, index));
        return stage(arena, t, kids);
    }
    let rise = arena.animate_spring(key(index, 2), 1.0);
    let ic = Icon::new(if installed {
        IconKind::CircleCheck
    } else {
        IconKind::Download
    })
    .size(18.0)
    .color(if installed { c.success } else { c.accent })
    .build(arena, t);
    let tile = div()
        .row()
        .items_center()
        .justify_center()
        .w(38.0)
        .h(38.0)
        .shrink_0()
        .rounded(t.radius.md)
        .bg(c.accent_subtle)
        .child(ic)
        .build(arena);
    let (h, s) = if installed {
        ("Desktop app installed", "Open it from your dock any time.")
    } else {
        (
            "Get the desktop app",
            "Faster search, offline notes, native shortcuts.",
        )
    };
    let h = text_semibold(arena, h, c.text, 13.0);
    let s = text(arena, s, c.text_muted, 12.0);
    let copy = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .children([h, s])
        .build(arena);
    let install = act_btn(
        arena,
        t,
        if installed { "Undo" } else { "Install" },
        ButtonVariant::Primary,
        toggle(index, 1),
    );
    let later = act_btn(arena, t, "Not now", ButtonVariant::Ghost, toggle(index, 0));
    let acts = group(arena, 6.0, vec![later, install]);
    let card = div()
        .absolute()
        .inset(None, Some(16.0), Some(16.0), Some(16.0))
        .z_index(10)
        .row()
        .wrap()
        .items_center()
        .gap(12.0)
        .p(12.0)
        .rounded(t.radius.lg)
        .bg(c.elevated)
        .border(1.0, c.border)
        .shadow_lg()
        .opacity(rise.clamp(0.0, 1.0))
        .translate(0.0, (1.0 - rise) * 16.0)
        .children([tile, copy, acts])
        .build(arena);
    kids.push(card);
    stage(arena, t, kids)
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
    let msg = message(arena, t, SEV[sev].1, SEV[sev].0, c.text);
    let msg = div()
        .row()
        .items_center()
        .gap(8.0)
        .shrink(1.0)
        .min_w(0.0)
        .children([div().w(3.0).h(18.0).rounded(2.0).bg(tone).build(arena), msg])
        .build(arena);
    let cycle = act_btn(
        arena,
        t,
        "Cycle severity",
        ButtonVariant::Ghost,
        set(index, 1, (sev + 1) % SEV.len()),
    );
    let page = text_medium(arena, "Status page →", tone, 12.0);
    let page = text_no_wrap(arena, page);
    let x = close(arena, t, index, c.text_muted);
    let right = group(arena, 8.0, vec![cycle, page, x]);
    strip(arena, tone.with_alpha(0.12), vec![msg, right])
}
