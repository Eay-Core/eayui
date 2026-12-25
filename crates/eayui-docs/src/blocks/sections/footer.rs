//! `Footer` section blocks (`indices 262..=271`) in three subgroups:
//! `Sitemaps`, `Brand and story`, `Utility`.
//!
//! Auto-state slots: `0` = primary flag/value, `1..=3` = selectors, `4..` = per-column folds
//! or per-card toggles.

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{brand, flag, key, page_stub, pick, set, toggle};
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{BorderSides, CursorStyle, EayTheme, NodeId, UiArena};

#[path = "footer_more.rs"]
mod more;

const WIDGETS: &[&str] = &["button", "icon", "badge"];
const FAQS: &[(&str, &str)] = &[
    (
        "How do these footers reflow on small screens?",
        "Each footer reads the preview width and drops its link grid from four columns to two (or to collapsible accordions), and stacks side panels under the links below 640px.",
    ),
    STD_FAQ_THEME,
    STD_FAQ_RESPONSIVE,
];

macro_rules! fb {
    ($idx:expr, $slug:expr, $short:expr, $title:expr, $sub:expr, $sum:expr) => {
        BlockEntry {
            index: $idx,
            slug: $slug,
            short_name: $short,
            title: $title,
            category: BlockCategory::Footer,
            subgroup: $sub,
            summary: $sum,
            overview: $sum,
            widgets: WIDGETS,
            faqs: FAQS,
        }
    };
}

/// The 10 footer blocks in subgroup display order.
#[rustfmt::skip]
pub(super) const ENTRIES: &[BlockEntry] = &[
    fb!(262, "footer-sitemap-newsletter", "Sitemap + Newsletter", "Sitemap Footer with Newsletter", "Sitemaps",
        "Four link columns beside a newsletter sign-up that confirms and can be undone."),
    fb!(263, "footer-locale-currency", "Locale & Currency", "Mega Footer with Locale and Currency", "Sitemaps",
        "Full sitemap with language and currency pickers that open upward from the bottom row."),
    fb!(264, "footer-accordion", "Accordion Columns", "Accordion Footer", "Sitemaps",
        "Link columns that fold into tap-to-expand accordions on narrow screens."),
    fb!(265, "footer-big-wordmark", "Big Wordmark", "Big Wordmark Footer", "Brand and story",
        "Oversized wordmark anchoring a quiet link row and a back-to-top button."),
    fb!(266, "footer-social-wall", "Social Wall", "Social Wall Footer", "Brand and story",
        "Community cards with follower counts and follow toggles."),
    fb!(267, "footer-cta-topped", "CTA Topped", "CTA-Topped Footer", "Brand and story",
        "A closing call-to-action card sitting on top of a compact sitemap."),
    fb!(268, "footer-app-download", "App Download", "App Download Footer", "Brand and story",
        "Store buttons, a scan-to-install code and a rating strip."),
    fb!(269, "footer-status", "Status", "Status Footer", "Utility",
        "Live system status with a 30-day uptime strip and build version."),
    fb!(270, "footer-legal-compact", "Legal Compact", "Compact Legal Footer", "Utility",
        "One-line legal row with a privacy opt-out switch."),
    fb!(271, "footer-dark-contrast", "Dark Contrast", "Dark Contrast Footer", "Utility",
        "High-contrast dark footer that stays dark in light mode, with an invert toggle."),
];

/// Shared sitemap columns.
pub(super) const COLS: [(&str, [&str; 4]); 4] = [
    ("Product", ["Overview", "Pricing", "Changelog", "Roadmap"]),
    ("Developers", ["Docs", "API reference", "SDKs", "Status"]),
    ("Company", ["About", "Careers", "Press", "Contact"]),
    ("Legal", ["Privacy", "Terms", "Security", "Cookies"]),
];

/// Renders footer `index` at preview width `w` (`None` if not a footer block).
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> Option<NodeId> {
    let t = &app.theme;
    let narrow = w < 640.0;
    let foot = match index {
        262 => sitemap_newsletter(arena, t, index, narrow),
        263 => locale_currency(arena, t, index, narrow),
        264 => more::accordion(arena, t, index, narrow),
        265 => big_wordmark(arena, t, w),
        266 => social_wall(arena, t, index, narrow),
        267..=271 => more::render(arena, t, index, narrow),
        _ => return None,
    };
    Some(ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [page_stub(arena, t, 90.0), foot],
        )
    ))
}

// ── Shared footer pieces ────────────────────────────────────────────────────

/// Muted footer link with hover brighten.
pub(super) fn foot_link(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            py: 2.0,
            rounded: t.radius.sm,
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            child: Text(s, color: c.text_muted, size: 12.5, no_wrap),
        )
    )
}

/// Heading + four links.
pub(super) fn link_col(arena: &mut UiArena, t: &EayTheme, title: &str, links: &[&str]) -> NodeId {
    ui!(arena, t =>
        Column(
            gap: 8.0,
            children: [
                Text(title, color: t.colors.text, size: 12.5, weight: SemiBold, no_wrap),
                for l in links.iter() {
                    foot_link(arena, t, l)
                }
            ],
        )
    )
}

/// Lays `kids` out in rows of `n` equal columns.
pub(super) fn grid(arena: &mut UiArena, kids: Vec<NodeId>, n: usize, gap: f32) -> NodeId {
    let n = n.max(1);
    let mut rows = Vec::new();
    let mut it = kids.into_iter().peekable();
    while it.peek().is_some() {
        rows.push(ui!(arena =>
            Row(
                w_full,
                gap: gap,
                children: [
                    for _ in 0..n {
                        Column(grow: 1.0, basis_0, min_w: 0.0, children: [..it.next()])
                    }
                ],
            )
        ));
    }
    ui!(arena => Column(w_full, gap: gap, children: [..rows]))
}

/// The four sitemap columns as a responsive grid.
pub(super) fn sitemap(arena: &mut UiArena, t: &EayTheme, narrow: bool) -> NodeId {
    let cols: Vec<NodeId> = COLS.iter().map(|(h, l)| link_col(arena, t, h, l)).collect();
    grid(arena, cols, if narrow { 2 } else { 4 }, 20.0)
}

/// Copyright line + right-hand extras, above a hairline.
pub(super) fn bottom(arena: &mut UiArena, t: &EayTheme, right: Vec<NodeId>) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Column(
            w_full,
            pt: 14.0,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            child: Row(
                wrap,
                w_full,
                items_center,
                justify_between,
                gap: 10.0,
                children: [
                    Text("© 2026 Northbeam Labs", color: c.text_muted, size: 12.0, no_wrap),
                    Row(items_center, gap: 10.0, children: [..right]),
                ],
            ),
        )
    )
}

/// Side-by-side on wide screens, stacked when `narrow`.
pub(super) fn split(arena: &mut UiArena, narrow: bool, a: NodeId, b: NodeId) -> NodeId {
    ui!(arena =>
        Container(
            w_full,
            gap: 28.0,
            if narrow { col } else { row },
            children: [
                Column(
                    grow: if narrow { 0.0 } else { 1.0 },
                    basis_0,
                    min_w: 0.0,
                    child: a,
                ),
                Column(
                    grow: if narrow { 0.0 } else { 2.0 },
                    basis_0,
                    min_w: 0.0,
                    child: b,
                ),
            ],
        )
    )
}

// ── 262..=266 ───────────────────────────────────────────────────────────────

fn sitemap_newsletter(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let subscribed = flag(arena, index, 0, false);
    let left = ui!(arena, t =>
        Column(
            gap: 12.0,
            children: [
                brand(arena, t, "Northbeam", IconKind::Compass),
                Text(
                    "Field notes on building calm software. Once a month, no noise.",
                    color: c.text_muted,
                    size: 12.5,
                ),
                if subscribed {
                    Row(
                        items_center,
                        gap: 8.0,
                        children: [
                            Icon(IconKind::CircleCheck, size: 15.0, color: c.success),
                            Text("You're on the list.", color: c.text, size: 12.5, weight: Medium),
                            Row(
                                cursor: CursorStyle::Pointer,
                                on_click: toggle(index, 0),
                                child: Text("Undo", color: c.accent, size: 12.5),
                            ),
                        ],
                    )
                } else {
                    Row(
                        w_full,
                        gap: 8.0,
                        children: [
                            Row(
                                grow: 1.0,
                                min_w: 0.0,
                                items_center,
                                px: 10.0,
                                h: 32.0,
                                rounded: t.radius.md,
                                bg: c.canvas,
                                border: (1.0, c.border),
                                child: Text("you@company.com", color: c.text_muted, size: 12.5),
                            ),
                            Button(
                                "Subscribe",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Primary,
                                on_click: toggle(index, 0),
                            ),
                        ],
                    )
                }
            ],
        )
    );
    let links = sitemap(arena, t, narrow);
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                split(arena, narrow, left, links),
                bottom(arena, t, vec![]),
            ],
        )
    )
}

const LANGS: [&str; 4] = ["English", "Deutsch", "日本語", "Español"];
const CURRENCIES: [&str; 4] = ["USD $", "EUR €", "JPY ¥", "IDR Rp"];

/// Picker chip whose state packs value + open flag in one int (`+10` = open), so a single
/// click can both choose an option and close the list.
fn picker(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    slot: u64,
    icon: IconKind,
    opts: &[&str],
) -> NodeId {
    let c = &t.colors;
    let s = pick(arena, index, slot, 20, 0);
    let (open, val) = (s >= 10, (s % 10).min(opts.len() - 1));
    ui!(arena, t =>
        Column(
            children: [
                Row(
                    items_center,
                    gap: 6.0,
                    px: 10.0,
                    h: 30.0,
                    rounded: t.radius.md,
                    border: (1.0, if open { c.accent } else { c.border }),
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: set(index, slot, if open { val } else { val + 10 }),
                    children: [
                        Icon(icon, size: 13.0, color: c.text_muted),
                        Text(opts[val], color: c.text, size: 12.0, weight: Medium, no_wrap),
                        Row(
                            rotate: if open { 180.0 } else { 0.0 },
                            child: Icon(IconKind::ChevronDown, size: 11.0, color: c.text_muted),
                        ),
                    ],
                ),
                if open {
                    Column(
                        absolute,
                        inset: (None, None, Some(36.0), Some(0.0)),
                        z_index: 20,
                        w: 150.0,
                        p: 4.0,
                        rounded: t.radius.md,
                        bg: c.elevated,
                        border: (1.0, c.border),
                        shadow_md,
                        children: [
                            for (i, o) in opts.iter().enumerate() {
                                let on = i == val;
                                Row(
                                    items_center,
                                    justify_between,
                                    gap: 12.0,
                                    px: 8.0,
                                    py: 5.0,
                                    rounded: t.radius.sm,
                                    hover_bg: c.hover,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(index, slot, i),
                                    children: [
                                        Text(
                                            *o,
                                            color: if on { c.text } else { c.text_secondary },
                                            size: 12.0,
                                            no_wrap,
                                        ),
                                        Icon(
                                            IconKind::Check,
                                            size: 12.0,
                                            color: if on {
                                                c.accent
                                            } else {
                                                c.surface.with_alpha(0.0)
                                            },
                                        ),
                                    ],
                                )
                            }
                        ],
                    )
                }
            ],
        )
    )
}

fn locale_currency(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let left = ui!(arena, t =>
        Column(
            gap: 10.0,
            children: [
                brand(arena, t, "Northbeam", IconKind::Compass),
                Text("Ships to 40 countries.", color: c.text_muted, size: 12.5),
            ],
        )
    );
    let links = sitemap(arena, t, narrow);
    let lang = picker(arena, t, index, 1, IconKind::Globe, &LANGS);
    let cur = picker(arena, t, index, 2, IconKind::DollarSign, &CURRENCIES);
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                split(arena, narrow, left, links),
                bottom(arena, t, vec![lang, cur]),
            ],
        )
    )
}

fn big_wordmark(arena: &mut UiArena, t: &EayTheme, w: f32) -> NodeId {
    let c = &t.colors;
    let size = (w / 5.2).clamp(48.0, 150.0);
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Row(
                            items_center,
                            gap: 18.0,
                            children: [
                                for l in ["Work", "Studio", "Journal", "Contact"].iter() {
                                    foot_link(arena, t, l)
                                }
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 6.0,
                            px: 10.0,
                            py: 6.0,
                            rounded: t.radius.full,
                            border: (1.0, c.border),
                            hover_bg: c.hover,
                            cursor: CursorStyle::Pointer,
                            children: [
                                Icon(IconKind::ArrowUp, size: 13.0, color: c.text),
                                Text("Back to top", color: c.text, size: 12.0, weight: Medium),
                            ],
                        ),
                    ],
                ),
                Text(
                    "northbeam",
                    color: c.text.with_alpha(0.92),
                    size: size,
                    weight: SemiBold,
                    no_wrap,
                ),
                bottom(arena, t, vec![]),
            ],
        )
    )
}

const SOCIALS: [(IconKind, &str, &str, u32); 4] = [
    (
        IconKind::Discord,
        "Community",
        "Chat with 12k builders",
        12_480,
    ),
    (
        IconKind::Instagram,
        "Studio feed",
        "Behind the scenes",
        8_210,
    ),
    (IconKind::Video, "Video", "Weekly walkthroughs", 23_900),
    (IconKind::Mail, "Newsletter", "Monthly field notes", 41_050),
];

fn social_wall(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let cards: Vec<NodeId> = SOCIALS
        .iter()
        .enumerate()
        .map(|(i, (icon, name, desc, count))| {
            let slot = 4 + i as u64;
            let on = flag(arena, index, slot, false);
            let variant = if on {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Outline
            };
            ui!(arena, t =>
                Column(
                    gap: 6.0,
                    p: 14.0,
                    rounded: t.radius.lg,
                    border: (1.0, if on { c.accent } else { c.border }),
                    bg: c.canvas,
                    children: [
                        Icon(*icon, size: 16.0, color: c.accent),
                        Text(*name, color: c.text, size: 13.0, weight: SemiBold),
                        Text(*desc, color: c.text_muted, size: 12.0),
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: 12.0,
                            children: [
                                Text(
                                    format!("{} followers", count + u32::from(on)),
                                    color: c.text_secondary,
                                    size: 11.0,
                                    family: Mono,
                                ),
                                Button(
                                    if on { "Following" } else { "Follow" },
                                    size: ControlSize::Sm,
                                    variant: variant,
                                    on_click: toggle(index, slot),
                                ),
                            ],
                        ),
                    ],
                )
            )
        })
        .collect();
    ui!(arena, t =>
        Column(
            w_full,
            p: 24.0,
            gap: 22.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                Text(
                    "Find us around the web",
                    color: c.text,
                    size: 12.5,
                    weight: SemiBold,
                    no_wrap,
                ),
                grid(arena, cards, if narrow { 1 } else { 4 }, 12.0),
                bottom(arena, t, vec![]),
            ],
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_and_banner_blocks_render_wide_and_narrow() {
        let app = DocsApp::default();
        for w in [1100.0, 360.0] {
            for e in ENTRIES.iter().chain(super::super::banner::ENTRIES) {
                let mut arena = UiArena::default();
                let node = render(&app, &mut arena, e.index, w)
                    .or_else(|| super::super::banner::render(&app, &mut arena, e.index, w));
                assert!(node.is_some(), "{}", e.slug);
            }
        }
    }
}
