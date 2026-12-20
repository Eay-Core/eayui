//! `CTA` section blocks (`indices 272..=279`):
//! - `Cards` — Gradient Card, Social Proof, Two Paths
//! - `Developers and apps` — Install Command, App Badges
//! - `Conversion` — Checklist, Sticky Bar, Demo Booking

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{flag, group, key, pick, set, stage, toggle};
use crate::code_syntax::CodeSyntax;
use eayui_components::{Icon, IconKind};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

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
            subgroup: Some($sub),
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
        "Terminal card with cargo / git / template tabs and a Copy button that flips to Copied."),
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
    Some(stage(arena, t, vec![body]))
}

/// Copyable snippet for CTA block `index` (`None` if not owned here).
pub(super) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    if !(272..=279).contains(&index) {
        return None;
    }
    Some(match syntax {
        CodeSyntax::UiMacro => CTA_UI,
        CodeSyntax::Builder => CTA_BUILDER,
    })
}

// ── Shared helpers ──────────────────────────────────────────────────────────

/// Padded section wrapper.
fn section(arena: &mut UiArena, kids: Vec<NodeId>, center: bool) -> NodeId {
    let mut s = div().col().w_full().p(24.0).gap(14.0).children(kids);
    if center {
        s = s.items_center();
    }
    s.build(arena)
}

/// Clickable pill button: `fg` on `bg`, optional `border`.
fn pill(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    (fg, bg, border): (Rgba, Rgba, Option<Rgba>),
    action: Option<eayui_core::Action>,
) -> NodeId {
    let l = text_medium(arena, label, fg, 13.0);
    let l = text_no_wrap(arena, l);
    let mut b = div()
        .row()
        .items_center()
        .justify_center()
        .shrink_0()
        .px(16.0)
        .py(8.0)
        .rounded(t.radius.full)
        .bg(bg)
        .child(l);
    if let Some(bc) = border {
        b = b.border(1.0, bc);
    }
    if let Some(a) = action {
        b = b.cursor(CursorStyle::Pointer).press_scale(0.97).on_click(a);
    }
    b.build(arena)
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
        text_semibold(arena, title, c.text, size),
        text(arena, sub, c.text_muted, 13.5),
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
    let h = text_semibold(
        arena,
        "Turn your backlog into a launch plan",
        white,
        if narrow { 20.0 } else { 26.0 },
    );
    let sub = text(
        arena,
        "Import issues, group them into milestones and share a roadmap in one afternoon.",
        white.with_alpha(0.85),
        13.5,
    );
    let start = pill(
        arena,
        t,
        "Start free",
        (from.lerp(Rgba::rgba8(0, 0, 0, 255), 0.35), white, None),
        Some(set(index, 1, 1)),
    );
    let how = pill(
        arena,
        t,
        "See how it works",
        (white, white.with_alpha(0.0), Some(white.with_alpha(0.6))),
        Some(set(index, 1, 2)),
    );
    let actions = group(arena, 10.0, vec![start, how]);
    let card = div()
        .col()
        .w_full()
        .gap(14.0)
        .p(if narrow { 22.0 } else { 36.0 })
        .rounded(t.radius.xl())
        .bg_linear(135.0, from, to)
        .shadow_lg()
        .children([h, sub, actions])
        .build(arena);
    let chips: Vec<NodeId> = PALETTES
        .iter()
        .enumerate()
        .map(|(i, l)| chip(arena, t, l, i == p, set(index, 0, i)))
        .collect();
    let switcher = group(arena, 6.0, chips);
    section(arena, vec![switcher, card], false)
}

fn social_proof(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let joined = flag(arena, index, 0, false);
    let tones = [c.accent, c.info, c.success, c.warning, c.danger];
    let avatars: Vec<NodeId> = tones
        .iter()
        .enumerate()
        .map(|(i, &tone)| {
            div()
                .absolute()
                .inset(Some(0.0), None, None, Some(i as f32 * 22.0))
                .w(32.0)
                .h(32.0)
                .rounded(99.0)
                .border(2.0, c.surface)
                .bg_linear(135.0, tone, tone.lerp(c.surface, 0.45))
                .build(arena)
        })
        .collect();
    let stack = div()
        .w(32.0 + 4.0 * 22.0)
        .h(32.0)
        .children(avatars)
        .build(arena);
    let stars: Vec<NodeId> = (0..5)
        .map(|_| {
            Icon::new(IconKind::Star)
                .size(14.0)
                .color(c.warning)
                .build(arena, t)
        })
        .collect();
    let star_row = group(arena, 2.0, stars);
    let score = text_medium(arena, "4.9 from 2,180 reviews", c.text_secondary, 12.5);
    let rating = group(arena, 8.0, vec![star_row, score]);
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
        let ok = Icon::new(IconKind::CircleCheck)
            .size(16.0)
            .color(c.success)
            .build(arena, t);
        let l = text_medium(
            arena,
            "You're on the list — check your inbox",
            c.success,
            13.0,
        );
        let undo = pill(
            arena,
            t,
            "Undo",
            (c.text_muted, c.surface, Some(c.border)),
            Some(toggle(index, 0)),
        );
        group(arena, 8.0, vec![ok, l, undo])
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
    let cards: Vec<NodeId> = PATHS
        .iter()
        .enumerate()
        .map(|(i, (name, icon, tag, points))| {
            let on = i == sel;
            let ic = Icon::new(*icon)
                .size(18.0)
                .color(if on { c.accent } else { c.text_muted })
                .build(arena, t);
            let n = text_semibold(arena, *name, c.text, 15.0);
            let tg = text(arena, *tag, c.text_muted, 12.5);
            let mut kids = vec![ic, n, tg];
            for p in points {
                let chk = Icon::new(IconKind::Check)
                    .size(13.0)
                    .color(c.success)
                    .build(arena, t);
                let l = text(arena, *p, c.text_secondary, 12.5);
                kids.push(group(arena, 6.0, vec![chk, l]));
            }
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .gap(8.0)
                .p(18.0)
                .rounded(t.radius.lg)
                .bg(if on { c.accent_subtle } else { c.surface })
                .border(
                    if on { 1.5 } else { 1.0 },
                    if on { c.accent } else { c.border },
                )
                .hover_lift(2.0)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .children(kids)
                .build(arena)
        })
        .collect();
    let mut row = div().w_full().gap(12.0).children(cards);
    row = if narrow { row.col() } else { row.row() };
    let row = row.build(arena);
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
        ("template", "cargo generate eay-core/eayui-template"),
    ];
    let c = &t.colors;
    let tab = pick(arena, index, 0, TABS.len(), 0);
    // Slot 1 remembers which tab was copied (`tab + 1`), so switching tabs resets the flip.
    // Demo only: never touches the real clipboard.
    let copied = pick(arena, index, 1, TABS.len() + 1, 0) == tab + 1;
    let term_bg = Rgba::rgba8(14, 15, 19, 255);
    let tabs: Vec<NodeId> = TABS
        .iter()
        .enumerate()
        .map(|(i, (l, _))| {
            let on = i == tab;
            let lbl = text_mono(
                arena,
                *l,
                if on {
                    Rgba::rgba8(240, 240, 245, 255)
                } else {
                    Rgba::rgba8(140, 142, 150, 255)
                },
                11.5,
            );
            let mut b = div()
                .row()
                .px(10.0)
                .py(4.0)
                .rounded(6.0)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .child(lbl);
            if on {
                b = b.bg(Rgba::rgba8(255, 255, 255, 22));
            }
            b.build(arena)
        })
        .collect();
    let tab_row = group(arena, 4.0, tabs);
    let prompt = text_mono(arena, "$", c.success, 13.0);
    let cmd = text_mono(arena, TABS[tab].1, Rgba::rgba8(235, 236, 240, 255), 13.0);
    let cmd = text_no_wrap(arena, cmd);
    let line = div()
        .row()
        .items_center()
        .gap(8.0)
        .grow(1.0)
        .min_w(0.0)
        .clip()
        .children([prompt, cmd])
        .build(arena);
    let (icon, lbl, col) = if copied {
        (IconKind::Check, "Copied", c.success)
    } else {
        (IconKind::Copy, "Copy", Rgba::rgba8(200, 202, 210, 255))
    };
    let ic = Icon::new(icon).size(13.0).color(col).build(arena, t);
    let l = text_medium(arena, lbl, col, 12.0);
    let copy = div()
        .row()
        .items_center()
        .gap(5.0)
        .shrink_0()
        .px(10.0)
        .py(5.0)
        .rounded(6.0)
        .border(1.0, Rgba::rgba8(255, 255, 255, 30))
        .cursor(CursorStyle::Pointer)
        .on_click(set(index, 1, tab + 1))
        .children([ic, l])
        .build(arena);
    let cmd_row = div()
        .row()
        .w_full()
        .items_center()
        .gap(10.0)
        .children([line, copy])
        .build(arena);
    let term = div()
        .col()
        .w_full()
        .gap(12.0)
        .p(16.0)
        .rounded(t.radius.lg)
        .bg(term_bg)
        .border(1.0, Rgba::rgba8(255, 255, 255, 18))
        .children([tab_row, cmd_row])
        .build(arena);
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

const CTA_UI: &str = r#"use eayui_components::{Button, ButtonVariant, ui};

let cta = ui!(arena, theme =>
    Column(
        w_full, gap: 14.0, p: 36.0,
        rounded: theme.radius.xl,
        bg_linear: (135.0, theme.colors.accent, theme.colors.info),
        children: [
            Text("Turn your backlog into a launch plan", weight: SemiBold, size: 26.0),
            Text("Import issues and share a roadmap in one afternoon."),
            Row(gap: 10.0, children: [
                Button("Start free", variant: ButtonVariant::Secondary),
                Button("See how it works", variant: ButtonVariant::Outline),
            ]),
        ],
    )
);"#;

const CTA_BUILDER: &str = r#"use eayui_components::{Button, ButtonVariant, ControlSize};
use eayui_core::{div, text, text_semibold};

let c = &theme.colors;
let title = text_semibold(arena, "Turn your backlog into a launch plan", c.on_accent, 26.0);
let sub = text(arena, "Import issues and share a roadmap in one afternoon.", c.on_accent, 13.5);
let start = Button::new("Start free")
    .size(ControlSize::Sm)
    .variant(ButtonVariant::Secondary)
    .build(arena, theme);
let actions = div().row().gap(10.0).child(start).build(arena);
let cta = div()
    .col()
    .w_full()
    .gap(14.0)
    .p(36.0)
    .rounded(theme.radius.xl)
    .bg_linear(135.0, c.accent, c.info)
    .children([title, sub, actions])
    .build(arena);"#;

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
