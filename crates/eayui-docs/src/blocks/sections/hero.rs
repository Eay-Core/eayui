//! `Hero` section blocks (`indices 250..=261`), in four subgroups:
//! `Split and media`, `Centered and editorial`, `Product and app`, `Conversion`.
//! Blocks `256..=261` live in the `hero_more.rs` child module.

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{bar, brand, btn, group, key, pick, set, spread, stage, toggle};
use crate::code_syntax::CodeSyntax;
use eayui_components::{
    Button, ButtonVariant, ControlSize, DeviceKind, DeviceMockup, DeviceTilt, Icon, IconKind,
    Marquee,
};
use eayui_core::{
    CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena, div, text, text_bold, text_medium,
    text_mono, text_no_wrap, text_semibold,
};

#[path = "hero_conv.rs"]
mod conv;
#[path = "hero_media.rs"]
mod media;
#[path = "hero_more.rs"]
mod more;

const HERO_WIDGETS: &[&str] = &["button", "badge", "icon", "card"];
const HERO_FAQS: &[(&str, &str)] = &[
    (
        "Where does the hero's interactive state live?",
        "Tabs, toggles, counters and play states use arena auto-state (`arena.auto_int` / `arena.auto_bool` with `auto_set_action` / `auto_toggle_action`), so each hero is clickable without an app state struct. Replace those keys with your own actions when wiring it into a product.",
    ),
    STD_FAQ_THEME,
    STD_FAQ_RESPONSIVE,
];

macro_rules! hb {
    ($idx:expr, $slug:expr, $short:expr, $title:expr, $sub:expr, $sum:expr) => {
        BlockEntry {
            index: $idx,
            slug: $slug,
            short_name: $short,
            title: $title,
            category: BlockCategory::Hero,
            subgroup: Some($sub),
            summary: $sum,
            overview: $sum,
            widgets: HERO_WIDGETS,
            faqs: HERO_FAQS,
        }
    };
}

/// Catalog entries owned by this file.
#[rustfmt::skip]
pub(super) const ENTRIES: &[BlockEntry] = &[
    hb!(250, "hero-product-screenshot", "Product Screenshot", "Product Screenshot Hero", "Split and media",
        "Copy on the left, a live app window on the right; the view tabs switch the window between Board, List and Calendar."),
    hb!(251, "hero-app-download", "App Download", "App Download Hero", "Split and media",
        "Store badges pick the platform and the phone mockup beside them switches between iPhone and Android."),
    hb!(252, "hero-video", "Video", "Video Hero", "Split and media",
        "Gradient poster with a play button; playing shows a running progress bar and timecode that pause where you left them."),
    hb!(253, "hero-editorial", "Editorial", "Editorial Type Hero", "Centered and editorial",
        "Oversized editorial headline over an endless marquee of customer wordmarks."),
    hb!(254, "hero-gradient-mesh", "Gradient Mesh", "Gradient Mesh Hero", "Centered and editorial",
        "Centred message on a soft multi-blob gradient mesh with a palette switcher."),
    hb!(255, "hero-announcement", "Announcement", "Announcement Chip Hero", "Centered and editorial",
        "An announcement chip above the headline cycles through recent releases and can be dismissed."),
    hb!(256, "hero-developer", "Developer", "Developer Hero", "Product and app",
        "Code-first hero with Install / Usage tabs and a copy button that confirms in place."),
    hb!(257, "hero-stats", "Stats", "Stats Counter Hero", "Product and app",
        "Headline backed by counters that roll to new values when you switch the reporting period."),
    hb!(258, "hero-bento", "Bento", "Bento Hero", "Product and app",
        "Headline beside a bento grid of feature tiles; click a tile to feature it."),
    hb!(259, "hero-waitlist", "Waitlist", "Waitlist Hero", "Conversion",
        "Email pill and Join button that confirms your place and bumps the live waitlist count."),
    hb!(260, "hero-testimonial", "Testimonial", "Testimonial-backed Hero", "Conversion",
        "Headline and CTA with a rotating customer quote, dots and arrows."),
    hb!(261, "hero-pricing-teaser", "Pricing Teaser", "Pricing Teaser Hero", "Conversion",
        "Headline with a compact plan card whose monthly / yearly toggle updates the price."),
];

/// Renders hero block `index` at preview width `w` (`None` if not owned here).
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> Option<NodeId> {
    let t = &app.theme;
    let narrow = w < 640.0;
    let kids = match index {
        250 => product_screenshot(arena, t, index, narrow),
        251 => app_download(arena, t, index, narrow),
        252 => media::video(arena, t, index, narrow),
        253 => media::editorial(arena, t, index, narrow),
        254 => media::gradient_mesh(arena, t, index),
        255 => media::announcement(arena, t, index),
        256..=261 => more::render(arena, t, index, narrow),
        _ => return None,
    };
    Some(stage(arena, t, kids))
}

/// Copyable snippet for hero block `index` (`None` if not owned here).
pub(super) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    if !(250..=261).contains(&index) {
        return None;
    }
    Some(match syntax {
        CodeSyntax::UiMacro => HERO_UI,
        CodeSyntax::Builder => HERO_BUILDER,
    })
}

// ── Shared pieces ───────────────────────────────────────────────────────────

/// Top bar: brand, three quiet links, sign-in.
fn nav(arena: &mut UiArena, t: &EayTheme, name: &str, icon: IconKind) -> NodeId {
    let c = &t.colors;
    let b = brand(arena, t, name, icon);
    let links: Vec<NodeId> = ["Product", "Pricing", "Docs"]
        .iter()
        .map(|l| {
            let n = text(arena, *l, c.text_muted, 13.0);
            text_no_wrap(arena, n)
        })
        .collect();
    let mid = group(arena, 18.0, links);
    let sign = btn(arena, t, "Sign in", ButtonVariant::Ghost);
    bar(arena, t, vec![b, mid, sign])
}

/// Small pill label above a headline.
fn eyebrow(arena: &mut UiArena, t: &EayTheme, label: &str) -> NodeId {
    let c = &t.colors;
    let l = text_medium(arena, label, c.accent, 11.5);
    let l = text_no_wrap(arena, l);
    div()
        .row()
        .px(10.0)
        .py(3.0)
        .rounded(t.radius.full)
        .bg(c.accent_subtle)
        .child(l)
        .build(arena)
}

fn headline(arena: &mut UiArena, t: &EayTheme, s: &str, size: f32) -> NodeId {
    text_bold(arena, s, t.colors.text, size)
}

fn lede(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    text(arena, s, t.colors.text_muted, 14.0)
}

/// Small button wired to `action`.
fn action_btn(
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

/// Padded column holding hero copy.
fn copy_col(arena: &mut UiArena, kids: Vec<NodeId>, centered: bool) -> NodeId {
    let mut d = div().col().grow(1.0).basis_0().min_w(0.0).gap(14.0);
    if centered {
        d = d.items_center();
    } else {
        d = d.items_start();
    }
    d.children(kids).build(arena)
}

/// Two halves side by side, stacked when `narrow`.
fn split(arena: &mut UiArena, narrow: bool, left: NodeId, right: NodeId) -> NodeId {
    let d = if narrow {
        div().col().gap(24.0)
    } else {
        div().row().items_center().gap(32.0)
    };
    d.w_full()
        .p(if narrow { 20.0 } else { 32.0 })
        .children([left, right])
        .build(arena)
}

/// Rounded rectangle placeholder.
fn block(arena: &mut UiArena, w: f32, h: f32, col: Rgba) -> NodeId {
    div().w(w).h(h).rounded(4.0).bg(col).build(arena)
}

// ── 250..=255 ───────────────────────────────────────────────────────────────

fn product_screenshot(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    narrow: bool,
) -> Vec<NodeId> {
    const VIEWS: [&str; 3] = ["Board", "List", "Calendar"];
    let c = &t.colors;
    let view = pick(arena, index, 0, VIEWS.len(), 0);

    let tabs: Vec<NodeId> = VIEWS
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let on = i == view;
            let l = text_medium(arena, *v, if on { c.text } else { c.text_muted }, 12.0);
            let l = text_no_wrap(arena, l);
            let mut b = div()
                .row()
                .px(10.0)
                .py(4.0)
                .rounded(t.radius.full)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .child(l);
            if on {
                b = b.bg(c.surface).border(1.0, c.border).shadow_sm();
            }
            b.build(arena)
        })
        .collect();
    let tray = div()
        .row()
        .p(3.0)
        .rounded(t.radius.full)
        .bg(c.elevated)
        .children(tabs)
        .build(arena);
    let start = btn(arena, t, "Start free", ButtonVariant::Primary);
    let live = btn(arena, t, "See it live", ButtonVariant::Outline);
    let ctas = group(arena, 8.0, vec![start, live]);
    let kids = vec![
        eyebrow(arena, t, "Planning for small teams"),
        headline(arena, t, "Plans that keep up with the work", 28.0),
        lede(
            arena,
            t,
            "One workspace for roadmaps, sprints and launch dates. Switch the view, keep the plan.",
        ),
        ctas,
        tray,
    ];
    let left = copy_col(arena, kids, false);

    // App window mock whose body follows the selected view.
    let dots: Vec<NodeId> = [c.danger, c.warning, c.success]
        .iter()
        .map(|col| div().w(8.0).h(8.0).rounded(99.0).bg(*col).build(arena))
        .collect();
    let dots = group(arena, 5.0, dots);
    let title = text_mono(
        arena,
        format!("tidewater / {}", VIEWS[view].to_lowercase()),
        c.text_muted,
        10.5,
    );
    let titlebar = div()
        .row()
        .items_center()
        .gap(10.0)
        .px(12.0)
        .py(8.0)
        .bg(c.elevated)
        .children([dots, title])
        .build(arena);
    let body = match view {
        0 => {
            let cols: Vec<NodeId> = [3usize, 2, 4]
                .iter()
                .enumerate()
                .map(|(ci, &n)| {
                    let mut cards = vec![block(arena, 46.0, 6.0, c.border_strong)];
                    for k in 0..n {
                        let accent = (ci + k) % 3 == 0;
                        let bar_c = if accent { c.accent } else { c.border };
                        let line = block(arena, 52.0, 5.0, bar_c);
                        let line2 = block(arena, 34.0, 5.0, c.elevated);
                        cards.push(
                            div()
                                .col()
                                .w_full()
                                .gap(5.0)
                                .p(8.0)
                                .rounded(t.radius.sm)
                                .bg(c.surface)
                                .border(1.0, c.border)
                                .children([line, line2])
                                .build(arena),
                        );
                    }
                    div()
                        .col()
                        .grow(1.0)
                        .basis_0()
                        .gap(6.0)
                        .p(6.0)
                        .rounded(t.radius.md)
                        .bg(c.canvas)
                        .children(cards)
                        .build(arena)
                })
                .collect();
            div()
                .row()
                .w_full()
                .gap(8.0)
                .p(10.0)
                .children(cols)
                .build(arena)
        }
        1 => {
            let rows: Vec<NodeId> = (0..5)
                .map(|i| {
                    let done = i < 2;
                    let check = div()
                        .w(12.0)
                        .h(12.0)
                        .rounded(3.0)
                        .bg(if done { c.accent } else { c.surface })
                        .border(1.0, if done { c.accent } else { c.border_strong })
                        .build(arena);
                    let line = div()
                        .grow(1.0)
                        .h(6.0)
                        .rounded(3.0)
                        .bg(c.border)
                        .build(arena);
                    let tag = block(
                        arena,
                        30.0,
                        12.0,
                        if i % 2 == 0 {
                            c.accent_subtle
                        } else {
                            c.elevated
                        },
                    );
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(10.0)
                        .px(12.0)
                        .py(9.0)
                        .children([check, line, tag])
                        .build(arena)
                })
                .collect();
            div().col().w_full().py(4.0).children(rows).build(arena)
        }
        _ => {
            let weeks: Vec<NodeId> = (0..4)
                .map(|wk| {
                    let days: Vec<NodeId> = (0..7)
                        .map(|d| {
                            let busy = (wk * 7 + d) % 5 == 1;
                            let mut cell = div()
                                .col()
                                .grow(1.0)
                                .basis_0()
                                .h(30.0)
                                .p(4.0)
                                .rounded(3.0)
                                .border(1.0, c.border);
                            if busy {
                                cell = cell.child(block(arena, 18.0, 5.0, c.accent));
                            }
                            cell.build(arena)
                        })
                        .collect();
                    div().row().w_full().gap(4.0).children(days).build(arena)
                })
                .collect();
            div()
                .col()
                .w_full()
                .gap(4.0)
                .p(10.0)
                .children(weeks)
                .build(arena)
        }
    };
    let window = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .w_full()
        .rounded(t.radius.lg)
        .border(1.0, c.border)
        .bg(c.surface)
        .shadow_lg()
        .clip()
        .children([titlebar, body])
        .build(arena);
    let top = nav(arena, t, "Tidewater", IconKind::Layers);
    vec![top, split(arena, narrow, left, window)]
}

fn app_download(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    let c = &t.colors;
    let platform = pick(arena, index, 0, 2, 0);
    let badge = |arena: &mut UiArena, i: usize, small: &str, big: &str, icon: IconKind| {
        let on = i == platform;
        let ic = Icon::new(icon)
            .size(18.0)
            .color(Rgba::rgba8(255, 255, 255, 255))
            .build(arena, t);
        let s = text(arena, small, Rgba::rgba8(255, 255, 255, 170), 9.5);
        let b = text_semibold(arena, big, Rgba::rgba8(255, 255, 255, 255), 13.0);
        let words = div().col().children([s, b]).build(arena);
        div()
            .row()
            .items_center()
            .gap(8.0)
            .px(12.0)
            .py(6.0)
            .rounded(t.radius.md)
            .bg(Rgba::rgba8(14, 15, 18, 255))
            .border(
                if on { 2.0 } else { 1.0 },
                if on {
                    c.accent
                } else {
                    Rgba::rgba8(70, 72, 80, 255)
                },
            )
            .cursor(CursorStyle::Pointer)
            .on_click(set(index, 0, i))
            .children([ic, words])
            .build(arena)
    };
    let ios = badge(arena, 0, "Download on", "iPhone", IconKind::Smartphone);
    let android = badge(arena, 1, "Get it for", "Android", IconKind::Download);
    let stores = group(arena, 10.0, vec![ios, android]);
    let stars: Vec<NodeId> = (0..5)
        .map(|_| {
            Icon::new(IconKind::Star)
                .size(13.0)
                .color(c.warning)
                .build(arena, t)
        })
        .collect();
    let stars = group(arena, 2.0, stars);
    let rating = text(arena, "4.9 · 12k ratings", c.text_muted, 12.0);
    let rating = group(arena, 8.0, vec![stars, rating]);
    let kids = vec![
        eyebrow(arena, t, "New · offline mode"),
        headline(arena, t, "Your habits, in every pocket", 28.0),
        lede(
            arena,
            t,
            "Streaks, reminders and a calm daily check-in. Pick your phone to preview it.",
        ),
        stores,
        rating,
    ];
    let left = copy_col(arena, kids, false);

    // Phone screen content.
    let today = text_semibold(arena, "Today", c.text, 15.0);
    let habits: Vec<NodeId> = [
        ("Morning walk", true),
        ("Read 20 pages", true),
        ("No phone after 10", false),
    ]
    .iter()
    .map(|(h, done)| {
        let dot = div()
            .w(14.0)
            .h(14.0)
            .rounded(99.0)
            .bg(if *done { c.success } else { c.surface })
            .border(1.0, if *done { c.success } else { c.border_strong })
            .build(arena);
        let l = text(arena, *h, c.text, 11.5);
        div()
            .row()
            .w_full()
            .items_center()
            .gap(8.0)
            .p(8.0)
            .rounded(t.radius.md)
            .bg(c.elevated)
            .children([dot, l])
            .build(arena)
    })
    .collect();
    let mut screen_kids = vec![today];
    screen_kids.extend(habits);
    let screen = div()
        .col()
        .w_full()
        .h_full()
        .gap(8.0)
        .p(12.0)
        .bg(c.surface)
        .children(screen_kids)
        .build(arena);
    let kind = if platform == 0 {
        DeviceKind::Iphone
    } else {
        DeviceKind::Android
    };
    let phone = DeviceMockup::new(kind, screen)
        .id(key(index, 1))
        .tilt(DeviceTilt::Interactive3d)
        .scale(if narrow { 0.5 } else { 0.56 })
        .build(arena, t);
    let right = div()
        .row()
        .grow(1.0)
        .basis_0()
        .justify_center()
        .child(phone)
        .build(arena);
    let top = nav(arena, t, "Streakly", IconKind::Flame);
    vec![top, split(arena, narrow, left, right)]
}

const HERO_UI: &str = r#"use eayui_components::{Button, ButtonVariant, ui};
use eayui_core::auto_set_action;

const VIEW_KEY: u64 = 0x4845_0001;
let view = arena.auto_int(VIEW_KEY, 0, 0, 2) as usize;

let hero = ui!(arena, theme =>
    Row(w_full, items_center, gap: 32.0, p: 32.0, children: [
        Column(grow: 1.0, gap: 14.0, children: [
            Text("Plans that keep up with the work", weight: Bold, size: 28.0),
            Text("One workspace for roadmaps and launches.", color: theme.colors.text_muted),
            Row(gap: 8.0, children: [
                Button("Start free", variant: ButtonVariant::Primary),
                Button("See it live", variant: ButtonVariant::Outline),
            ]),
            Row(gap: 4.0, children: [
                for (i, v) in ["Board", "List", "Calendar"].iter().enumerate() {
                    Button(*v,
                        variant: if i == view { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        on_click: auto_set_action(VIEW_KEY, i as u16))
                }
            ]),
        ]),
        Container(grow: 1.0, rounded: theme.radius.lg, bg: theme.colors.surface,
            child: app_window(view)),
    ])
);"#;

const HERO_BUILDER: &str = r#"use eayui_components::{Button, ButtonVariant, ControlSize};
use eayui_core::{auto_set_action, div, text, text_bold};

const VIEW_KEY: u64 = 0x4845_0001;
let view = arena.auto_int(VIEW_KEY, 0, 0, 2) as usize;
let c = &theme.colors;

let h1 = text_bold(arena, "Plans that keep up with the work", c.text, 28.0);
let sub = text(arena, "One workspace for roadmaps and launches.", c.text_muted, 14.0);
let start = Button::new("Start free")
    .size(ControlSize::Sm)
    .variant(ButtonVariant::Primary)
    .build(arena, theme);
let tabs: Vec<_> = ["Board", "List", "Calendar"]
    .iter()
    .enumerate()
    .map(|(i, v)| {
        Button::new(*v)
            .size(ControlSize::Sm)
            .variant(if i == view { ButtonVariant::Secondary } else { ButtonVariant::Ghost })
            .on_click(auto_set_action(VIEW_KEY, i as u16))
            .build(arena, theme)
    })
    .collect();
let tabs = div().row().gap(4.0).children(tabs).build(arena);
let copy = div().col().grow(1.0).gap(14.0).children([h1, sub, start, tabs]).build(arena);
let window = app_window(arena, theme, view);
let hero = div()
    .row()
    .w_full()
    .items_center()
    .gap(32.0)
    .p(32.0)
    .children([copy, window])
    .build(arena);"#;
