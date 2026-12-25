//! `CTA` section blocks (`indices 272..=279`):
//! - `Cards` — Gradient Card, Social Proof, Two Paths
//! - `Developers and apps` — Install Command, App Badges
//! - `Conversion` — Checklist, Sticky Bar, Demo Booking

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{flag, key, pick, set, toggle};
use eayui_components::{Icon, IconKind, ui};
use eayui_core::{CursorStyle, EayTheme, NodeId, Rgba, UiArena};

#[path = "cta_more.rs"]
mod more;

const WIDGETS: &[&str] = &["button", "badge", "card", "icon"];
const FAQS: &[(&str, &str)] = &[
    (
        "Where is the state of these CTA blocks stored?",
        "In arena auto-state (`arena.auto_int` / `arena.auto_bool` + `auto_set_action`), so every toggle, chip and copy flip works without an app state struct. Swap the actions for your own handlers when you ship it.",
    ),
    STD_FAQ_THEME,
    STD_FAQ_RESPONSIVE,
];

macro_rules! cta {
    ($idx:expr, $slug:expr, $short:expr, $title:expr, $sub:expr, $sum:expr) => {
        BlockEntry {
            index: $idx,
            slug: $slug,
            short_name: $short,
            title: $title,
            category: BlockCategory::Cta,
            subgroup: $sub,
            summary: $sum,
            overview: $sum,
            widgets: WIDGETS,
            faqs: FAQS,
        }
    };
}

/// Catalog entries owned by this file.
#[rustfmt::skip]
pub(super) const ENTRIES: &[BlockEntry] = &[
    cta!(272, "cta-gradient-card", "Gradient Card", "Gradient Card CTA", "Cards",
        "A bold gradient card with two actions and a palette switcher (Sunrise, Ocean, Forest)."),
    cta!(273, "cta-social-proof", "Social Proof", "Social Proof CTA", "Cards",
        "Overlapping avatars, a star rating and a join button that confirms in place."),
    cta!(274, "cta-two-paths", "Two Paths", "Two Paths CTA", "Cards",
        "Self-serve or talk to sales: pick a path and the footer action follows your choice."),
    cta!(275, "cta-install-command", "Install Command", "Install Command CTA", "Developers and apps",
        "Terminal card with cargo / git / example tabs and a Copy button that flips to Copied."),
    cta!(276, "cta-app-badges", "App Badges", "App Store Badges CTA", "Developers and apps",
        "Store badges for iOS and Android with a scan-to-install QR toggle."),
    cta!(277, "cta-checklist", "Checklist", "Checklist CTA", "Conversion",
        "Tick the launch checklist; the publish button unlocks when every step is done."),
    cta!(278, "cta-sticky-bar", "Sticky Bar", "Sticky Bottom CTA Bar", "Conversion",
        "Offer bar pinned to the bottom of the page that slides away on dismiss and back on restore."),
    cta!(279, "cta-demo-booking", "Demo Booking", "Demo Booking CTA", "Conversion",
        "Pick a day and a time slot, then confirm a demo without leaving the page."),
];

/// Renders CTA block `index` at preview width `w` (`None` if not owned here).
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> Option<NodeId> {
    let t = &app.theme;
    let narrow = w < 640.0;
    let body = match index {
        272 => gradient_card(arena, t, index, narrow),
        273 => social_proof(arena, t, index),
        274 => two_paths(arena, t, index, narrow),
        275 => install(arena, t, index),
        276 => more::app_badges(arena, t, index, narrow),
        277 => more::checklist(arena, t, index, narrow),
        278 => more::sticky_bar(arena, t, index),
        279 => more::demo_booking(arena, t, index),
        _ => return None,
    };
    Some(ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [body],
        )
    ))
}

// ── Shared helpers ──────────────────────────────────────────────────────────

/// Padded section wrapper.
fn section(arena: &mut UiArena, kids: Vec<NodeId>, center: bool) -> NodeId {
    ui!(arena =>
        Column(w_full, p: 24.0, gap: 14.0, if center { items_center }, children: [..kids])
    )
}

/// Clickable pill button: `fg` on `bg`, optional `border`.
fn pill(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    (fg, bg, border): (Rgba, Rgba, Option<Rgba>),
    action: Option<eayui_core::Action>,
) -> NodeId {
    ui!(arena, t =>
        Row(
            items_center,
            justify_center,
            shrink_0,
            px: 16.0,
            py: 8.0,
            rounded: t.radius.full,
            bg: bg,
            if let Some(bc) = border { border: (1.0, bc) },
            if let Some(a) = action {
                cursor: CursorStyle::Pointer,
                press_scale: 0.97,
                on_click: a,
            },
            child: Text(label, color: fg, size: 13.0, weight: Medium, no_wrap),
        )
    )
}

/// Primary accent pill.
fn primary(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    action: Option<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    pill(arena, t, label, (c.on_accent, c.accent, None), action)
}

/// Selectable chip: accent-tinted when `on`.
fn chip(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    on: bool,
    action: eayui_core::Action,
) -> NodeId {
    let c = &t.colors;
    let colors = if on {
        (c.accent, c.accent_subtle, Some(c.accent))
    } else {
        (c.text_secondary, c.surface, Some(c.border))
    };
    pill(arena, t, label, colors, Some(action))
}

/// Heading + muted subline.
fn heading(arena: &mut UiArena, t: &EayTheme, title: &str, sub: &str, size: f32) -> Vec<NodeId> {
    let c = &t.colors;
    vec![
        ui!(arena, t => Text(title, color: c.text, size: size, weight: SemiBold)),
        ui!(arena, t =>
            Text(sub, color: c.text_muted, size: 13.5)
        ),
    ]
}

// ── Cards ───────────────────────────────────────────────────────────────────

fn gradient_card(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    const PALETTES: [&str; 3] = ["Sunrise", "Ocean", "Forest"];
    let c = &t.colors;
    let p = pick(arena, index, 0, 3, 1);
    let (from, to) = match p {
        0 => (c.warning, c.danger),
        1 => (c.accent, c.info),
        _ => (c.success, c.info),
    };
    let white = Rgba::rgba8(255, 255, 255, 255);
    let card = ui!(arena, t =>
        Column(
            w_full,
            gap: 14.0,
            p: if narrow { 22.0 } else { 36.0 },
            rounded: t.radius.xl(),
            bg_linear: (135.0, from, to),
            shadow_lg,
            children: [
                Text(
                    "Turn your backlog into a launch plan",
                    color: white,
                    size: if narrow { 20.0 } else { 26.0 },
                    weight: SemiBold,
                ),
                Text(
                    "Import issues, group them into milestones and share a roadmap in one afternoon.",
                    color: white.with_alpha(0.85),
                    size: 13.5,
                ),
                Row(
                    items_center,
                    gap: 10.0,
                    children: [
                        pill(
                            arena,
                            t,
                            "Start free",
                            (from.lerp(Rgba::rgba8(0, 0, 0, 255), 0.35), white, None),
                            Some(set(index, 1, 1)),
                        ),
                        pill(
                            arena,
                            t,
                            "See how it works",
                            (white, white.with_alpha(0.0), Some(white.with_alpha(0.6))),
                            Some(set(index, 1, 2)),
                        ),
                    ],
                ),
            ],
        )
    );
    let switcher = ui!(arena, t =>
        Row(
            items_center,
            gap: 6.0,
            children: [
                for (i, l) in PALETTES.iter().enumerate() {
                    chip(arena, t, l, i == p, set(index, 0, i))
                }
            ],
        )
    );
    section(arena, vec![switcher, card], false)
}

fn social_proof(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let joined = flag(arena, index, 0, false);
    let tones = [c.accent, c.info, c.success, c.warning, c.danger];
    let stack = ui!(arena, t =>
        Container(
            w: 32.0 + 4.0 * 22.0,
            h: 32.0,
            children: [
                for (i, &tone) in tones.iter().enumerate() {
                    Container(
                        absolute,
                        inset: (Some(0.0), None, None, Some(i as f32 * 22.0)),
                        w: 32.0,
                        h: 32.0,
                        rounded: 99.0,
                        border: (2.0, c.surface),
                        bg_linear: (135.0, tone, tone.lerp(c.surface, 0.45)),
                    )
                }
            ],
        )
    );
    let rating = ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            children: [
                Row(
                    items_center,
                    gap: 2.0,
                    children: [
                        for _ in 0..5 {
                            Icon(IconKind::Star, size: 14.0, color: c.warning)
                        }
                    ],
                ),
                Text("4.9 from 2,180 reviews", color: c.text_secondary, size: 12.5, weight: Medium),
            ],
        )
    );
    let mut kids = heading(
        arena,
        t,
        "Loved by 12,400 product teams",
        "Join the teams who ship their changelog every Friday.",
        22.0,
    );
    kids.insert(0, stack);
    kids.push(rating);
    kids.push(if joined {
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                children: [
                    Icon(IconKind::CircleCheck, size: 16.0, color: c.success),
                    Text(
                        "You're on the list — check your inbox",
                        color: c.success,
                        size: 13.0,
                        weight: Medium,
                    ),
                    pill(
                        arena,
                        t,
                        "Undo",
                        (c.text_muted, c.surface, Some(c.border)),
                        Some(toggle(index, 0)),
                    ),
                ],
            )
        )
    } else {
        primary(arena, t, "Join them — it's free", Some(toggle(index, 0)))
    });
    section(arena, kids, true)
}

fn two_paths(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    const PATHS: [(&str, IconKind, &str, [&str; 3]); 2] = [
        (
            "Self-serve",
            IconKind::Rocket,
            "Start in two minutes",
            ["No credit card", "Free for 3 editors", "Import from CSV"],
        ),
        (
            "With our team",
            IconKind::Headset,
            "Plan a rollout together",
            [
                "SSO and SCIM",
                "99.95% uptime SLA",
                "Dedicated success lead",
            ],
        ),
    ];
    let c = &t.colors;
    let sel = pick(arena, index, 0, 2, 0);
    let row = ui!(arena, t =>
        Container(
            w_full,
            gap: 12.0,
            if narrow { col } else { row },
            children: [
                for (i, (name, icon, tag, points)) in PATHS.iter().enumerate() {
                    let on = i == sel;
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 8.0,
                        p: 18.0,
                        rounded: t.radius.lg,
                        bg: if on { c.accent_subtle } else { c.surface },
                        border: (if on { 1.5 } else { 1.0 }, if on { c.accent } else { c.border }),
                        hover_lift: 2.0,
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, 0, i),
                        children: [
                            Icon(
                                *icon,
                                size: 18.0,
                                color: if on { c.accent } else { c.text_muted },
                            ),
                            Text(*name, color: c.text, size: 15.0, weight: SemiBold),
                            Text(*tag, color: c.text_muted, size: 12.5),
                            for p in points {
                                Row(
                                    items_center,
                                    gap: 6.0,
                                    children: [
                                        Icon(IconKind::Check, size: 13.0, color: c.success),
                                        Text(*p, color: c.text_secondary, size: 12.5),
                                    ],
                                )
                            }
                        ],
                    )
                }
            ],
        )
    );
    let label = if sel == 0 {
        "Create a workspace  →"
    } else {
        "Talk to sales  →"
    };
    let go = primary(arena, t, label, Some(set(index, 1, 1)));
    let mut kids = heading(
        arena,
        t,
        "Two ways to get started",
        "Pick the path that fits your team.",
        22.0,
    );
    kids.extend([row, go]);
    section(arena, kids, false)
}

// ── Developers ──────────────────────────────────────────────────────────────

fn install(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    const TABS: [(&str, &str); 3] = [
        ("cargo", "cargo add eayui"),
        ("git", "git clone https://github.com/eay-core/eayui"),
        ("example", "cargo run -p eayui-minimal"),
    ];
    let c = &t.colors;
    let tab = pick(arena, index, 0, TABS.len(), 0);
    // Slot 1 remembers which tab was copied (`tab + 1`), so switching tabs resets the flip.
    let copied = pick(arena, index, 1, TABS.len() + 1, 0) == tab + 1;
    let copy_it = set(index, 1, tab + 1);
    arena.copy_on_action(copy_it.id(), TABS[tab].1);
    let term_bg = Rgba::rgba8(14, 15, 19, 255);
    let (icon, lbl, col) = if copied {
        (IconKind::Check, "Copied", c.success)
    } else {
        (IconKind::Copy, "Copy", Rgba::rgba8(200, 202, 210, 255))
    };
    let term = ui!(arena, t =>
        Column(
            w_full,
            gap: 12.0,
            p: 16.0,
            rounded: t.radius.lg,
            bg: term_bg,
            border: (1.0, Rgba::rgba8(255, 255, 255, 18)),
            children: [
                Row(
                    items_center,
                    gap: 4.0,
                    children: [
                        for (i, (l, _)) in TABS.iter().enumerate() {
                            let on = i == tab;
                            Row(
                                px: 10.0,
                                py: 4.0,
                                rounded: 6.0,
                                cursor: CursorStyle::Pointer,
                                on_click: set(index, 0, i),
                                if on { bg: Rgba::rgba8(255, 255, 255, 22) },
                                child: Text(
                                    *l,
                                    color: if on {
                                        Rgba::rgba8(240, 240, 245, 255)
                                    } else {
                                        Rgba::rgba8(140, 142, 150, 255)
                                    },
                                    size: 11.5,
                                    family: Mono,
                                ),
                            )
                        }
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    gap: 10.0,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            grow: 1.0,
                            min_w: 0.0,
                            clip,
                            children: [
                                Text("$", color: c.success, size: 13.0, family: Mono),
                                Text(
                                    TABS[tab].1,
                                    color: Rgba::rgba8(235, 236, 240, 255),
                                    size: 13.0,
                                    family: Mono,
                                    no_wrap,
                                ),
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 5.0,
                            shrink_0,
                            px: 10.0,
                            py: 5.0,
                            rounded: 6.0,
                            border: (1.0, Rgba::rgba8(255, 255, 255, 30)),
                            cursor: CursorStyle::Pointer,
                            on_click: copy_it,
                            children: [
                                Icon(icon, size: 13.0, color: col),
                                Text(lbl, color: col, size: 12.0, weight: Medium),
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    let mut kids = heading(
        arena,
        t,
        "Ship your first window in 60 seconds",
        "One crate, native and WebAssembly from the same code.",
        22.0,
    );
    kids.push(term);
    section(arena, kids, false)
}

#[cfg(test)]
mod tests {
    #[test]
    fn entries_stay_in_owned_range() {
        assert!(
            super::ENTRIES
                .iter()
                .all(|e| (272..=279).contains(&e.index))
        );
        assert_eq!(super::ENTRIES.len(), 8);
    }
}
