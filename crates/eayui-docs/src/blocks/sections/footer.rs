//! `Footer` section blocks (`indices 262..=271`) in three subgroups:
//! `Sitemaps`, `Brand and story`, `Utility`.
//!
//! Auto-state slots: `0` = primary flag/value, `1..=3` = selectors, `4..` = per-column folds
//! or per-card toggles.

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::blocks::navbar::{brand, flag, group, key, page_stub, pick, set, spread, stage, toggle};
use crate::code_syntax::CodeSyntax;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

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
            subgroup: Some($sub),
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
        264 => accordion(arena, t, index, narrow),
        265 => big_wordmark(arena, t, w),
        266 => social_wall(arena, t, index, narrow),
        267..=271 => more::render(arena, t, index, narrow),
        _ => return None,
    };
    let page = page_stub(arena, t, 90.0);
    Some(stage(arena, t, vec![page, foot]))
}

/// Copyable snippet for footer `index`.
pub(super) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    if !(262..=271).contains(&index) {
        return None;
    }
    Some(match syntax {
        CodeSyntax::UiMacro => more::FOOTER_UI,
        CodeSyntax::Builder => more::FOOTER_BUILDER,
    })
}

// ── Shared footer pieces ────────────────────────────────────────────────────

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

/// Column heading.
pub(super) fn heading(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    let h = text_semibold(arena, s, t.colors.text, 12.5);
    text_no_wrap(arena, h)
}

/// Muted footer link with hover brighten.
pub(super) fn foot_link(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    let c = &t.colors;
    let l = text(arena, s, c.text_muted, 12.5);
    let l = text_no_wrap(arena, l);
    div()
        .row()
        .py(2.0)
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .child(l)
        .build(arena)
}

/// Heading + four links.
pub(super) fn link_col(arena: &mut UiArena, t: &EayTheme, title: &str, links: &[&str]) -> NodeId {
    let mut kids = vec![heading(arena, t, title)];
    kids.extend(links.iter().map(|l| foot_link(arena, t, l)));
    div().col().gap(8.0).children(kids).build(arena)
}

/// Lays `kids` out in rows of `n` equal columns.
pub(super) fn grid(arena: &mut UiArena, kids: Vec<NodeId>, n: usize, gap: f32) -> NodeId {
    let n = n.max(1);
    let mut rows = Vec::new();
    let mut it = kids.into_iter().peekable();
    while it.peek().is_some() {
        let cells: Vec<NodeId> = (0..n)
            .map(|_| {
                let cell = div().col().grow(1.0).basis_0().min_w(0.0);
                match it.next() {
                    Some(k) => cell.child(k).build(arena),
                    None => cell.build(arena),
                }
            })
            .collect();
        rows.push(div().row().w_full().gap(gap).children(cells).build(arena));
    }
    div().col().w_full().gap(gap).children(rows).build(arena)
}

/// The four sitemap columns as a responsive grid.
pub(super) fn sitemap(arena: &mut UiArena, t: &EayTheme, narrow: bool) -> NodeId {
    let cols: Vec<NodeId> = COLS.iter().map(|(h, l)| link_col(arena, t, h, l)).collect();
    grid(arena, cols, if narrow { 2 } else { 4 }, 20.0)
}

/// Footer surface with a top hairline.
pub(super) fn shell(arena: &mut UiArena, t: &EayTheme, kids: Vec<NodeId>) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .w_full()
        .p(24.0)
        .gap(22.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
        .children(kids)
        .build(arena)
}

/// Copyright line + right-hand extras, above a hairline.
pub(super) fn bottom(arena: &mut UiArena, t: &EayTheme, right: Vec<NodeId>) -> NodeId {
    let c = &t.colors;
    let copy = text(arena, "© 2026 Northbeam Labs", c.text_muted, 12.0);
    let copy = text_no_wrap(arena, copy);
    let r = group(arena, 10.0, right);
    let row = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(10.0)
        .children([copy, r])
        .build(arena);
    div()
        .col()
        .w_full()
        .pt(14.0)
        .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
        .child(row)
        .build(arena)
}

/// Side-by-side on wide screens, stacked when `narrow`.
pub(super) fn split(arena: &mut UiArena, narrow: bool, a: NodeId, b: NodeId) -> NodeId {
    let wrap_a = div()
        .col()
        .grow(if narrow { 0.0 } else { 1.0 })
        .basis_0()
        .min_w(0.0);
    let a = wrap_a.child(a).build(arena);
    let b = div()
        .col()
        .grow(if narrow { 0.0 } else { 2.0 })
        .basis_0()
        .min_w(0.0)
        .child(b)
        .build(arena);
    let mut d = div().w_full().gap(28.0).children([a, b]);
    d = if narrow { d.col() } else { d.row() };
    d.build(arena)
}

// ── 262..=266 ───────────────────────────────────────────────────────────────

fn sitemap_newsletter(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let subscribed = flag(arena, index, 0, false);
    let logo = brand(arena, t, "Northbeam", IconKind::Compass);
    let blurb = text(
        arena,
        "Field notes on building calm software. Once a month, no noise.",
        c.text_muted,
        12.5,
    );
    let signup = if subscribed {
        let ok = Icon::new(IconKind::CircleCheck)
            .size(15.0)
            .color(c.success)
            .build(arena, t);
        let msg = text_medium(arena, "You're on the list.", c.text, 12.5);
        let undo = text(arena, "Undo", c.accent, 12.5);
        let undo = div()
            .row()
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, 0))
            .child(undo)
            .build(arena);
        group(arena, 8.0, vec![ok, msg, undo])
    } else {
        let ph = text(arena, "you@company.com", c.text_muted, 12.5);
        let field = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .px(10.0)
            .h(32.0)
            .rounded(t.radius.md)
            .bg(c.canvas)
            .border(1.0, c.border)
            .child(ph)
            .build(arena);
        let go = act_btn(
            arena,
            t,
            "Subscribe",
            ButtonVariant::Primary,
            toggle(index, 0),
        );
        div()
            .row()
            .w_full()
            .gap(8.0)
            .children([field, go])
            .build(arena)
    };
    let left = div()
        .col()
        .gap(12.0)
        .children([logo, blurb, signup])
        .build(arena);
    let links = sitemap(arena, t, narrow);
    let top = split(arena, narrow, left, links);
    let b = bottom(arena, t, vec![]);
    shell(arena, t, vec![top, b])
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
    let ic = Icon::new(icon)
        .size(13.0)
        .color(c.text_muted)
        .build(arena, t);
    let lbl = text_medium(arena, opts[val], c.text, 12.0);
    let lbl = text_no_wrap(arena, lbl);
    let chev = Icon::new(IconKind::ChevronDown)
        .size(11.0)
        .color(c.text_muted)
        .build(arena, t);
    let chev = div()
        .row()
        .rotate(if open { 180.0 } else { 0.0 })
        .child(chev)
        .build(arena);
    let chip = div()
        .row()
        .items_center()
        .gap(6.0)
        .px(10.0)
        .h(30.0)
        .rounded(t.radius.md)
        .border(1.0, if open { c.accent } else { c.border })
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(set(index, slot, if open { val } else { val + 10 }))
        .children([ic, lbl, chev])
        .build(arena);
    let mut kids = vec![chip];
    if open {
        let rows: Vec<NodeId> = opts
            .iter()
            .enumerate()
            .map(|(i, o)| {
                let on = i == val;
                let l = text(arena, *o, if on { c.text } else { c.text_secondary }, 12.0);
                let l = text_no_wrap(arena, l);
                let tick = Icon::new(IconKind::Check)
                    .size(12.0)
                    .color(if on {
                        c.accent
                    } else {
                        c.surface.with_alpha(0.0)
                    })
                    .build(arena, t);
                div()
                    .row()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .px(8.0)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(set(index, slot, i))
                    .children([l, tick])
                    .build(arena)
            })
            .collect();
        kids.push(
            div()
                .absolute()
                .inset(None, None, Some(36.0), Some(0.0))
                .z_index(20)
                .col()
                .w(150.0)
                .p(4.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .shadow_md()
                .children(rows)
                .build(arena),
        );
    }
    div().col().children(kids).build(arena)
}

fn locale_currency(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let logo = brand(arena, t, "Northbeam", IconKind::Compass);
    let tag = text(arena, "Ships to 40 countries.", c.text_muted, 12.5);
    let left = div().col().gap(10.0).children([logo, tag]).build(arena);
    let links = sitemap(arena, t, narrow);
    let top = split(arena, narrow, left, links);
    let lang = picker(arena, t, index, 1, IconKind::Globe, &LANGS);
    let cur = picker(arena, t, index, 2, IconKind::DollarSign, &CURRENCIES);
    let b = bottom(arena, t, vec![lang, cur]);
    shell(arena, t, vec![top, b])
}

fn accordion(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let logo = brand(arena, t, "Northbeam", IconKind::Compass);
    if !narrow {
        let hint = text(
            arena,
            "Switch the preview to Mobile to fold these columns.",
            c.text_muted,
            12.0,
        );
        let links = sitemap(arena, t, false);
        let b = bottom(arena, t, vec![]);
        return shell(arena, t, vec![logo, links, hint, b]);
    }
    let mut kids = vec![logo];
    for (i, (h, links)) in COLS.iter().enumerate() {
        let slot = 4 + i as u64;
        let open = flag(arena, index, slot, i == 0);
        let title = heading(arena, t, h);
        let chev = Icon::new(IconKind::ChevronDown)
            .size(13.0)
            .color(c.text_muted)
            .build(arena, t);
        let spin = arena.animate_spring(key(index, 12 + i as u64), if open { 180.0 } else { 0.0 });
        let chev = div().row().rotate(spin).child(chev).build(arena);
        let head = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .py(10.0)
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, slot))
            .children([title, chev])
            .build(arena);
        let body = arena.collapsible_box(key(index, 20 + i as u64), open, |a| {
            let items: Vec<NodeId> = links.iter().map(|l| foot_link(a, t, l)).collect();
            div().col().gap(8.0).pb(10.0).children(items).build(a)
        });
        let mut sec = vec![head];
        sec.extend(body);
        kids.push(
            div()
                .col()
                .w_full()
                .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                .children(sec)
                .build(arena),
        );
    }
    kids.push(bottom(arena, t, vec![]));
    shell(arena, t, kids)
}

fn big_wordmark(arena: &mut UiArena, t: &EayTheme, w: f32) -> NodeId {
    let c = &t.colors;
    let links: Vec<NodeId> = ["Work", "Studio", "Journal", "Contact"]
        .iter()
        .map(|l| foot_link(arena, t, l))
        .collect();
    let nav = group(arena, 18.0, links);
    let up = Icon::new(IconKind::ArrowUp)
        .size(13.0)
        .color(c.text)
        .build(arena, t);
    let up_l = text_medium(arena, "Back to top", c.text, 12.0);
    let top_btn = div()
        .row()
        .items_center()
        .gap(6.0)
        .px(10.0)
        .py(6.0)
        .rounded(t.radius.full)
        .border(1.0, c.border)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .children([up, up_l])
        .build(arena);
    let row = spread(arena, vec![nav, top_btn]);
    let size = (w / 5.2).clamp(48.0, 150.0);
    let mark = text_semibold(arena, "northbeam", c.text.with_alpha(0.92), size);
    let mark = text_no_wrap(arena, mark);
    let b = bottom(arena, t, vec![]);
    shell(arena, t, vec![row, mark, b])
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
            let ic = Icon::new(*icon).size(16.0).color(c.accent).build(arena, t);
            let n = text_semibold(arena, *name, c.text, 13.0);
            let d = text(arena, *desc, c.text_muted, 12.0);
            let cnt = text_mono(
                arena,
                format!("{} followers", count + u32::from(on)),
                c.text_secondary,
                11.0,
            );
            let variant = if on {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Outline
            };
            let f = act_btn(
                arena,
                t,
                if on { "Following" } else { "Follow" },
                variant,
                toggle(index, slot),
            );
            let foot = spread(arena, vec![cnt, f]);
            div()
                .col()
                .gap(6.0)
                .p(14.0)
                .rounded(t.radius.lg)
                .border(1.0, if on { c.accent } else { c.border })
                .bg(c.canvas)
                .children([ic, n, d, foot])
                .build(arena)
        })
        .collect();
    let wall = grid(arena, cards, if narrow { 1 } else { 4 }, 12.0);
    let h = heading(arena, t, "Find us around the web");
    let b = bottom(arena, t, vec![]);
    shell(arena, t, vec![h, wall, b])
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
