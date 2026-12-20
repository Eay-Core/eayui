//! `Navbar -> Link highlights` (`indices 200..=208`).

use super::{
    ROUTES, bar, brand, btn, flag, group, icon_btn, key, link, page_stub, pick, set, spread, stage,
    toggle,
};
use crate::DocsApp;
use eayui_components::{ButtonVariant, IconKind, NavIndicator, NavLink, NavLinks};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, auto_drag_action, div, text, text_medium,
    text_mono, text_no_wrap, text_semibold,
};

/// [`NavLinks`] row whose link `i` sets slot 0 of block `index` to `i`.
pub(super) fn nav_links(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    links: impl IntoIterator<Item = NavLink<'static>>,
    active: usize,
    indicator: NavIndicator,
) -> NodeId {
    let links = links
        .into_iter()
        .enumerate()
        .map(|(i, l)| l.on_click(set(index, 0, i)));
    NavLinks::new(key(index, 9), links)
        .active(Some(active))
        .indicator(indicator)
        .build(arena, t)
}

/// Plain-label links for [`nav_links`].
pub(super) fn labels(ls: &[&'static str]) -> impl Iterator<Item = NavLink<'static>> {
    ls.iter().map(|l| NavLink::new(*l))
}

/// Renders Link-highlight navbar `index` at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let c = &t.colors;
    let compact = w < 640.0;
    let links = if compact { &ROUTES[..3] } else { &ROUTES[..4] };
    let active = pick(arena, index, 0, 6, 0);

    let kids = match index {
        // Animated Underline / Hover Highlight share the glide row.
        200 | 202 => {
            let ind = if index == 200 {
                NavIndicator::Underline
            } else {
                NavIndicator::Highlight
            };
            let nav = nav_links(arena, t, index, labels(links), active, ind);
            let b = brand(arena, t, "Lumen", IconKind::Zap);
            let sign = btn(arena, t, "Sign in", ButtonVariant::Ghost);
            let go = btn(arena, t, "Start free", ButtonVariant::Primary);
            let right = group(arena, 6.0, vec![sign, go]);
            let top = bar(arena, t, vec![b, nav, right]);
            vec![top, page_stub(arena, t, 140.0)]
        }
        201 => {
            let nav_items: Vec<NodeId> = links
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    if i != active {
                        return link(arena, t, l, false, set(index, 0, i));
                    }
                    let lbl = text_medium(arena, *l, c.text, 13.0);
                    let lbl = text_no_wrap(arena, lbl);
                    let inner = div()
                        .row()
                        .px(12.0)
                        .py(5.0)
                        .rounded(t.radius.full)
                        .bg(c.surface)
                        .child(lbl)
                        .build(arena);
                    div()
                        .row()
                        .p(1.5)
                        .rounded(t.radius.full)
                        .bg_linear(90.0, c.accent, c.info)
                        .child(inner)
                        .build(arena)
                })
                .collect();
            let nav = group(arena, 2.0, nav_items);
            let b = brand(arena, t, "Prism", IconKind::Layers);
            let go = btn(arena, t, "Launch app", ButtonVariant::Primary);
            let row = spread(arena, vec![b, nav, go]);
            let content = div()
                .row()
                .w_full()
                .px(16.0)
                .py(10.0)
                .child(row)
                .build(arena);
            let hair = div()
                .w_full()
                .h(1.5)
                .bg_linear(90.0, c.accent.with_alpha(0.0), c.accent)
                .build(arena);
            let top = div()
                .col()
                .w_full()
                .bg(c.surface)
                .children([content, hair])
                .build(arena);
            vec![top, page_stub(arena, t, 140.0)]
        }
        203 => landing(arena, t, index, links, active),
        204 => {
            let word = text_semibold(arena, "fieldnote.", c.text, 15.0);
            let nav_items: Vec<NodeId> = links
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    let lbl = if i == active {
                        text_semibold(arena, *l, c.text, 13.0)
                    } else {
                        text(arena, *l, c.text_muted, 13.0)
                    };
                    let lbl = text_no_wrap(arena, lbl);
                    div()
                        .row()
                        .px(4.0)
                        .py(4.0)
                        .cursor(CursorStyle::Pointer)
                        .on_click(set(index, 0, i))
                        .child(lbl)
                        .build(arena)
                })
                .collect();
            let nav = group(arena, 18.0, nav_items);
            let contact = text_medium(arena, "Contact →", c.text, 13.0);
            let contact = text_no_wrap(arena, contact);
            let row = spread(arena, vec![word, nav, contact]);
            let top = div()
                .row()
                .w_full()
                .px(24.0)
                .py(18.0)
                .child(row)
                .build(arena);
            vec![top, page_stub(arena, t, 140.0)]
        }
        205 => {
            let tray = nav_links(arena, t, index, labels(links), active, NavIndicator::Pill);
            let b = brand(arena, t, "Tidal", IconKind::Globe);
            let search = icon_btn(arena, t, IconKind::Search, None);
            let avatar = div()
                .w(28.0)
                .h(28.0)
                .rounded(99.0)
                .bg_linear(135.0, c.accent, c.info)
                .build(arena);
            let right = group(arena, 6.0, vec![search, avatar]);
            let top = bar(arena, t, vec![b, tray, right]);
            vec![top, page_stub(arena, t, 140.0)]
        }
        206 => scroll_spy(arena, t, index),
        207 => segmented(arena, t, index, compact),
        _ => tabs_underline(arena, t, index, compact),
    };
    stage(arena, t, kids)
}

fn landing(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    links: &[&str],
    active: usize,
) -> Vec<NodeId> {
    let c = &t.colors;
    let nav_items: Vec<NodeId> = links
        .iter()
        .enumerate()
        .map(|(i, l)| link(arena, t, l, i == active, set(index, 0, i)))
        .collect();
    let nav = group(arena, 2.0, nav_items);
    let b = brand(arena, t, "Halcyon", IconKind::Sparkles);
    let login = btn(arena, t, "Log in", ButtonVariant::Ghost);
    let demo = btn(arena, t, "Book a demo", ButtonVariant::Primary);
    let right = group(arena, 6.0, vec![login, demo]);
    let top = div()
        .row()
        .w_full()
        .px(20.0)
        .py(12.0)
        .child(spread(arena, vec![b, nav, right]))
        .build(arena);

    // Hero below the bar, with the announcement chip the bar links to.
    let dot = div().w(6.0).h(6.0).rounded(99.0).bg(c.success).build(arena);
    let chip_t = text_medium(
        arena,
        "New · Workflows 2.4 is live  →",
        c.text_secondary,
        11.5,
    );
    let chip_t = text_no_wrap(arena, chip_t);
    let chip = div()
        .row()
        .items_center()
        .gap(6.0)
        .px(10.0)
        .py(4.0)
        .rounded(t.radius.full)
        .border(1.0, c.border)
        .bg(c.surface)
        .children([dot, chip_t])
        .build(arena);
    let h1 = text_semibold(arena, "Ship calmer releases", c.text, 26.0);
    let sub = text(
        arena,
        "Plan, review and roll out in one place — no spreadsheets.",
        c.text_muted,
        13.5,
    );
    let start = btn(arena, t, "Start free", ButtonVariant::Primary);
    let tour = btn(arena, t, "Take the tour", ButtonVariant::Outline);
    let ctas = group(arena, 8.0, vec![start, tour]);
    let hero = div()
        .col()
        .w_full()
        .items_center()
        .gap(12.0)
        .px(20.0)
        .pt(34.0)
        .pb(40.0)
        .children([chip, h1, sub, ctas])
        .build(arena);
    vec![top, hero]
}

fn scroll_spy(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const SECTIONS: [&str; 4] = ["Overview", "Features", "Pricing", "FAQ"];
    let c = &t.colors;
    let rk = key(index, 1);
    let ratio = arena.auto_ratio(rk, 0.18);
    let cur = ((ratio * SECTIONS.len() as f32) as usize).min(SECTIONS.len() - 1);

    let nav_items: Vec<NodeId> = SECTIONS
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = i == cur;
            let dot = div()
                .w(6.0)
                .h(6.0)
                .rounded(99.0)
                .bg(if on { c.accent } else { c.border_strong })
                .build(arena);
            let lbl = if on {
                text_medium(arena, *s, c.text, 13.0)
            } else {
                text(arena, *s, c.text_muted, 13.0)
            };
            let lbl = text_no_wrap(arena, lbl);
            div()
                .row()
                .items_center()
                .gap(6.0)
                .px(8.0)
                .py(6.0)
                .rounded(t.radius.sm)
                .bg(if on {
                    c.accent_subtle
                } else {
                    c.surface.with_alpha(0.0)
                })
                .children([dot, lbl])
                .build(arena)
        })
        .collect();
    let nav = group(arena, 2.0, nav_items);
    let b = brand(arena, t, "Atlas", IconKind::Compass);
    let pct = text_mono(
        arena,
        format!("{:>3}%", (ratio * 100.0) as u32),
        c.text_muted,
        11.0,
    );
    let top = bar(arena, t, vec![b, nav, pct]);

    // The progress rail doubles as a scrubber standing in for page scroll.
    let fill = div().w_full().h(2.0).bg(c.accent).build(arena);
    let fill_wrap = div()
        .row()
        .w(0.0)
        .grow(ratio.max(0.001))
        .child(fill)
        .build(arena);
    let rest = div().grow((1.0 - ratio).max(0.001)).build(arena);
    let rail = div()
        .row()
        .w_full()
        .h(10.0)
        .items_start()
        .cursor(CursorStyle::Pointer)
        .on_drag(eayui_core::Action::from_id(auto_drag_action(rk)))
        .children([fill_wrap, rest])
        .build(arena);

    let hint = text(
        arena,
        "Drag the rail under the bar to scroll the page",
        c.text_muted,
        12.0,
    );
    let sections: Vec<NodeId> = SECTIONS
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = i == cur;
            let h = text_semibold(arena, *s, if on { c.text } else { c.text_muted }, 13.0);
            let line = div()
                .w_full()
                .h(6.0)
                .rounded(3.0)
                .bg(if on { c.accent_subtle } else { c.elevated })
                .build(arena);
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .gap(8.0)
                .p(12.0)
                .rounded(t.radius.md)
                .border(1.0, if on { c.accent } else { c.border })
                .children([h, line])
                .build(arena)
        })
        .collect();
    let grid = div()
        .row()
        .w_full()
        .gap(8.0)
        .children(sections)
        .build(arena);
    let page = div()
        .col()
        .w_full()
        .p(16.0)
        .gap(12.0)
        .children([hint, grid])
        .build(arena);
    vec![top, rail, page]
}

fn segmented(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const SEGS: [(&str, IconKind, u32); 4] = [
        ("Inbox", IconKind::Inbox, 12),
        ("Mentions", IconKind::AtSign, 3),
        ("Assigned", IconKind::User, 5),
        ("Archive", IconKind::Folder, 0),
    ];
    let active = pick(arena, index, 0, SEGS.len(), 0);
    let segs = SEGS
        .iter()
        .map(|(l, icon, n)| NavLink::new(*l).icon(*icon).count(*n));
    let seg = NavLinks::new(
        key(index, 9),
        segs.enumerate().map(|(i, l)| l.on_click(set(index, 0, i))),
    )
    .active(Some(active))
    .indicator(NavIndicator::Pill)
    .icons_only(compact)
    .build(arena, t);
    let b = brand(arena, t, "Relay", IconKind::Mail);
    let compose = btn(arena, t, "Compose", ButtonVariant::Primary);
    let top = bar(arena, t, vec![b, seg, compose]);
    vec![top, page_stub(arena, t, 140.0)]
}

fn tabs_underline(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const TABS: [&str; 5] = ["Overview", "Deployments", "Logs", "Analytics", "Settings"];
    let c = &t.colors;
    let tabs = if compact { &TABS[..3] } else { &TABS[..] };
    let active = pick(arena, index, 0, tabs.len(), 0);
    let bell_on = flag(arena, index, 2, true);

    let b = brand(arena, t, "Kiln", IconKind::Flame);
    let slash = text(arena, "/", c.border_strong, 16.0);
    let proj = text_medium(arena, "marketing-site", c.text, 13.0);
    let proj = text_no_wrap(arena, proj);
    let left = group(arena, 10.0, vec![b, slash, proj]);
    let bell = icon_btn(arena, t, IconKind::Bell, Some(toggle(index, 2)));
    let bell = if bell_on {
        let dot = div()
            .absolute()
            .inset(Some(6.0), Some(6.0), None, None)
            .w(6.0)
            .h(6.0)
            .rounded(99.0)
            .bg(c.danger)
            .build(arena);
        div().row().children([bell, dot]).build(arena)
    } else {
        bell
    };
    let avatar = div()
        .w(26.0)
        .h(26.0)
        .rounded(99.0)
        .bg_linear(135.0, c.warning, c.danger)
        .build(arena);
    let right = group(arena, 6.0, vec![bell, avatar]);
    let row1 = div()
        .row()
        .w_full()
        .px(16.0)
        .pt(12.0)
        .pb(6.0)
        .child(spread(arena, vec![left, right]))
        .build(arena);

    let strip = nav_links(arena, t, index, labels(tabs), active, NavIndicator::Tab);
    let row2 = div().row().w_full().px(4.0).child(strip).build(arena);
    let header = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
        .children([row1, row2])
        .build(arena);
    vec![header, page_stub(arena, t, 140.0)]
}
