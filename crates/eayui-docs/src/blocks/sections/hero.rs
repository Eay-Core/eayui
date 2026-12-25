//! `Hero` section blocks (`indices 250..=261`), in four subgroups:
//! `Split and media`, `Centered and editorial`, `Product and app`, `Conversion`.
//! Blocks `256..=261` live in the `hero_more.rs` child module.

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{bar, brand, key, pick, set, toggle};
use eayui_components::{
    Button, ButtonVariant, ControlSize, DeviceKind, DeviceMockup, DeviceTilt, Icon, IconKind,
    Marquee, ui,
};
use eayui_core::{CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena, text_no_wrap};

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
            subgroup: $sub,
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

/// Top bar: brand, three quiet links, sign-in.
fn nav(arena: &mut UiArena, t: &EayTheme, name: &str, icon: IconKind) -> NodeId {
    let c = &t.colors;
    let b = brand(arena, t, name, icon);
    let mid = ui!(arena, t =>
        Row(
            items_center,
            gap: 18.0,
            children: [
                for l in ["Product", "Pricing", "Docs"].iter() {
                    Text(*l, color: c.text_muted, size: 13.0, no_wrap)
                }
            ],
        )
    );
    let sign = ui!(arena, t =>
        Button("Sign in", size: ControlSize::Sm, variant: ButtonVariant::Ghost)
    );
    bar(arena, t, vec![b, mid, sign])
}

/// Small pill label above a headline.
fn eyebrow(arena: &mut UiArena, t: &EayTheme, label: &str) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            px: 10.0,
            py: 3.0,
            rounded: t.radius.full,
            bg: c.accent_subtle,
            child: Text(label, color: c.accent, size: 11.5, weight: Medium, no_wrap),
        )
    )
}

/// Padded column holding hero copy.
fn copy_col(arena: &mut UiArena, kids: Vec<NodeId>, centered: bool) -> NodeId {
    ui!(arena =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 14.0,
            if centered { items_center } else { items_start },
            children: [..kids],
        )
    )
}

/// Two halves side by side, stacked when `narrow`.
fn split(arena: &mut UiArena, narrow: bool, left: NodeId, right: NodeId) -> NodeId {
    ui!(arena =>
        Container(
            if narrow { col, gap: 24.0 } else { row, items_center, gap: 32.0 },
            w_full,
            p: if narrow { 20.0 } else { 32.0 },
            children: [left, right],
        )
    )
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
    let tray = ui!(arena, t =>
        Row(
            p: 3.0,
            rounded: t.radius.full,
            bg: c.elevated,
            children: [
                for (i, v) in VIEWS.iter().enumerate() {
                    let on = i == view;
                    Row(
                        px: 10.0,
                        py: 4.0,
                        rounded: t.radius.full,
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, 0, i),
                        if on { bg: c.surface, border: (1.0, c.border), shadow_sm },
                        child: Text(
                            *v,
                            color: if on { c.text } else { c.text_muted },
                            size: 12.0,
                            weight: Medium,
                            no_wrap,
                        ),
                    )
                }
            ],
        )
    );
    let ctas = ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            children: [
                Button("Start free", size: ControlSize::Sm, variant: ButtonVariant::Primary),
                Button("See it live", size: ControlSize::Sm, variant: ButtonVariant::Outline),
            ],
        )
    );
    let kids = vec![
        eyebrow(arena, t, "Planning for small teams"),
        ui!(arena, t =>
            Text("Plans that keep up with the work", color: c.text, size: 28.0, weight: Bold)
        ),
        ui!(arena, t =>
            Text(
                "One workspace for roadmaps, sprints and launch dates. Switch the view, keep the plan.",
                color: c.text_muted,
                size: 14.0,
            )
        ),
        ctas,
        tray,
    ];
    let left = copy_col(arena, kids, false);
    let window = ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.surface,
            shadow_lg,
            clip,
            children: [
                Row(
                    items_center,
                    gap: 10.0,
                    px: 12.0,
                    py: 8.0,
                    bg: c.elevated,
                    children: [
                        Row(
                            items_center,
                            gap: 5.0,
                            children: [
                                // App window mock whose body follows the selected view.
                                for col in [c.danger, c.warning, c.success].iter() {
                                    Container(w: 8.0, h: 8.0, rounded: 99.0, bg: *col)
                                }
                            ],
                        ),
                        Text(
                            format!("tidewater / {}", VIEWS[view].to_lowercase()),
                            color: c.text_muted,
                            size: 10.5,
                            family: Mono,
                        ),
                    ],
                ),
                match view {
                    0 => Row(
                        w_full,
                        gap: 8.0,
                        p: 10.0,
                        children: [
                            for (ci, &n) in [3usize, 2, 4].iter().enumerate() {
                                Column(
                                    grow: 1.0,
                                    basis_0,
                                    gap: 6.0,
                                    p: 6.0,
                                    rounded: t.radius.md,
                                    bg: c.canvas,
                                    children: [
                                        Container(
                                            w: 46.0,
                                            h: 6.0,
                                            rounded: 4.0,
                                            bg: c.border_strong,
                                        ),
                                        for k in 0..n {
                                            let accent = (ci + k) % 3 == 0;
                                            let bar_c = if accent { c.accent } else { c.border };
                                            Column(
                                                w_full,
                                                gap: 5.0,
                                                p: 8.0,
                                                rounded: t.radius.sm,
                                                bg: c.surface,
                                                border: (1.0, c.border),
                                                children: [
                                                    Container(
                                                        w: 52.0,
                                                        h: 5.0,
                                                        rounded: 4.0,
                                                        bg: bar_c,
                                                    ),
                                                    Container(
                                                        w: 34.0,
                                                        h: 5.0,
                                                        rounded: 4.0,
                                                        bg: c.elevated,
                                                    ),
                                                ],
                                            )
                                        }
                                    ],
                                )
                            }
                        ],
                    ),
                    1 => Column(
                        w_full,
                        py: 4.0,
                        children: [
                            for i in 0..5 {
                                let done = i < 2;
                                Row(
                                    w_full,
                                    items_center,
                                    gap: 10.0,
                                    px: 12.0,
                                    py: 9.0,
                                    children: [
                                        Container(
                                            w: 12.0,
                                            h: 12.0,
                                            rounded: 3.0,
                                            bg: if done { c.accent } else { c.surface },
                                            border: (1.0, if done { c.accent } else { c.border_strong }),
                                        ),
                                        Container(grow: 1.0, h: 6.0, rounded: 3.0, bg: c.border),
                                        Container(
                                            w: 30.0,
                                            h: 12.0,
                                            rounded: 4.0,
                                            bg: if i % 2 == 0 {
                                                c.accent_subtle
                                            } else {
                                                c.elevated
                                            },
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                    _ => Column(
                        w_full,
                        gap: 4.0,
                        p: 10.0,
                        children: [
                            for wk in 0..4 {
                                Row(
                                    w_full,
                                    gap: 4.0,
                                    children: [
                                        for d in 0..7 {
                                            let busy = (wk * 7 + d) % 5 == 1;
                                            Column(
                                                grow: 1.0,
                                                basis_0,
                                                h: 30.0,
                                                p: 4.0,
                                                rounded: 3.0,
                                                border: (1.0, c.border),
                                                children: [
                                                    if busy {
                                                        Container(
                                                            w: 18.0,
                                                            h: 5.0,
                                                            rounded: 4.0,
                                                            bg: c.accent,
                                                        )
                                                    }
                                                ],
                                            )
                                        }
                                    ],
                                )
                            }
                        ],
                    ),
                }
            ],
        )
    );
    let top = nav(arena, t, "Tidewater", IconKind::Layers);
    vec![top, split(arena, narrow, left, window)]
}

fn app_download(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    let c = &t.colors;
    let platform = pick(arena, index, 0, 2, 0);
    let badge = |arena: &mut UiArena, i: usize, small: &str, big: &str, icon: IconKind| {
        let on = i == platform;
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                px: 12.0,
                py: 6.0,
                rounded: t.radius.md,
                bg: Rgba::rgba8(14, 15, 18, 255),
                border: (
                    if on { 2.0 } else { 1.0 },
                    if on {
                        c.accent
                    } else {
                        Rgba::rgba8(70, 72, 80, 255)
                    },
                ),
                cursor: CursorStyle::Pointer,
                on_click: set(index, 0, i),
                children: [
                    Icon(icon, size: 18.0, color: Rgba::rgba8(255, 255, 255, 255)),
                    Column(
                        children: [
                            Text(small, color: Rgba::rgba8(255, 255, 255, 170), size: 9.5),
                            Text(
                                big,
                                color: Rgba::rgba8(255, 255, 255, 255),
                                size: 13.0,
                                weight: SemiBold,
                            ),
                        ],
                    ),
                ],
            )
        )
    };
    let stores = ui!(arena, t =>
        Row(
            items_center,
            gap: 10.0,
            children: [
                badge(arena, 0, "Download on", "iPhone", IconKind::Smartphone),
                badge(arena, 1, "Get it for", "Android", IconKind::Download),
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
                            Icon(IconKind::Star, size: 13.0, color: c.warning)
                        }
                    ],
                ),
                Text("4.9 · 12k ratings", color: c.text_muted, size: 12.0),
            ],
        )
    );
    let kids = vec![
        eyebrow(arena, t, "New · offline mode"),
        ui!(arena, t =>
            Text("Your habits, in every pocket", color: c.text, size: 28.0, weight: Bold)
        ),
        ui!(arena, t =>
            Text(
                "Streaks, reminders and a calm daily check-in. Pick your phone to preview it.",
                color: c.text_muted,
                size: 14.0,
            )
        ),
        stores,
        rating,
    ];
    let left = copy_col(arena, kids, false);
    let screen = ui!(arena, t =>
        Column(
            w_full,
            h_full,
            gap: 8.0,
            p: 12.0,
            bg: c.surface,
            children: [
                // Phone screen content.
                Text("Today", color: c.text, size: 15.0, weight: SemiBold),
                for (h, done) in [
                    ("Morning walk", true),
                    ("Read 20 pages", true),
                    ("No phone after 10", false),
                ]
                .iter() {
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        p: 8.0,
                        rounded: t.radius.md,
                        bg: c.elevated,
                        children: [
                            Container(
                                w: 14.0,
                                h: 14.0,
                                rounded: 99.0,
                                bg: if *done { c.success } else { c.surface },
                                border: (1.0, if *done { c.success } else { c.border_strong }),
                            ),
                            Text(*h, color: c.text, size: 11.5),
                        ],
                    )
                }
            ],
        )
    );
    let kind = if platform == 0 {
        DeviceKind::Iphone
    } else {
        DeviceKind::Android
    };
    let right = ui!(arena, t =>
        Row(
            grow: 1.0,
            basis_0,
            justify_center,
            child: DeviceMockup(
                kind,
                screen,
                id: key(index, 1),
                tilt: DeviceTilt::Interactive3d,
                scale: if narrow { 0.5 } else { 0.56 },
            ),
        )
    );
    let top = nav(arena, t, "Streakly", IconKind::Flame);
    vec![top, split(arena, narrow, left, right)]
}
