//! `Navbar -> Two rows` (`indices 220..=224`).

use super::links::{labels, nav_links};
use super::{
    ROUTES, bar, brand, btn, flag, group, icon_btn, key, link, page_stub, pick, set, spread, stage,
    toggle,
};
use crate::DocsApp;
use eayui_components::NavIndicator;
use eayui_components::{ButtonVariant, Icon, IconKind};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

/// Renders Two-rows navbar `index` at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let compact = w < 640.0;
    let kids = match index {
        220 => category_chips(arena, t, index),
        221 => settings_header(arena, t, index, compact),
        222 => stacked(arena, t, index, compact),
        223 => promo(arena, t, index, compact),
        _ => sub_nav(arena, t, index, compact),
    };
    stage(arena, t, kids)
}

/// Bottom hairline under a header row.
fn hairline(t: &EayTheme) -> BorderSides {
    BorderSides::only(0.0, 0.0, 1.0, 0.0, t.colors.border)
}

/// Muted text that never wraps.
fn muted(arena: &mut UiArena, t: &EayTheme, s: &str, size: f32) -> NodeId {
    let n = text(arena, s, t.colors.text_muted, size);
    text_no_wrap(arena, n)
}

fn category_chips(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const CHIPS: [(&str, u32); 8] = [
        ("All", 248),
        ("Design", 42),
        ("Engineering", 67),
        ("Marketing", 31),
        ("Sales", 28),
        ("Support", 19),
        ("Finance", 14),
        ("Remote", 47),
    ];
    let c = &t.colors;
    let active = pick(arena, index, 0, CHIPS.len(), 0);

    let b = brand(arena, t, "Hireloop", IconKind::Briefcase);
    let glass = Icon::new(IconKind::Search)
        .size(14.0)
        .color(c.text_muted)
        .build(arena, t);
    let ph = muted(arena, t, "Search roles, teams or cities", 12.5);
    let kbd = text_mono(arena, "/", c.text_muted, 10.5);
    let kbd = div()
        .row()
        .px(6.0)
        .rounded(4.0)
        .border(1.0, c.border)
        .child(kbd)
        .build(arena);
    let search = div()
        .row()
        .items_center()
        .gap(8.0)
        .grow(1.0)
        .max_w(420.0)
        .px(12.0)
        .py(7.0)
        .rounded(t.radius.full)
        .bg(c.canvas)
        .border(1.0, c.border)
        .children([glass, ph])
        .build(arena);
    let search = div()
        .row()
        .items_center()
        .gap(8.0)
        .grow(1.0)
        .justify_center()
        .children([search, kbd])
        .build(arena);
    let post = btn(arena, t, "Post a job", ButtonVariant::Primary);
    let row1 = div()
        .row()
        .w_full()
        .px(16.0)
        .pt(12.0)
        .pb(8.0)
        .child(spread(arena, vec![b, search, post]))
        .build(arena);

    let chips: Vec<NodeId> = CHIPS
        .iter()
        .enumerate()
        .map(|(i, (label, count))| {
            let on = i == active;
            let lbl = text_medium(arena, *label, if on { c.on_accent } else { c.text }, 12.5);
            let lbl = text_no_wrap(arena, lbl);
            let n = text_mono(
                arena,
                count.to_string(),
                if on { c.on_accent } else { c.text_muted },
                10.5,
            );
            div()
                .row()
                .items_center()
                .shrink_0()
                .gap(6.0)
                .px(12.0)
                .py(5.0)
                .rounded(t.radius.full)
                .bg(if on { c.accent } else { c.surface })
                .border(1.0, if on { c.accent } else { c.border })
                .hover_bg(if on { c.accent_hover } else { c.hover })
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .children([lbl, n])
                .build(arena)
        })
        .collect();
    let strip = div()
        .row()
        .w_full()
        .gap(6.0)
        .px(16.0)
        .pb(10.0)
        .scroll_x(key(index, 30))
        .children(chips)
        .build(arena);
    let header = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border_sides(hairline(t))
        .children([row1, strip])
        .build(arena);
    let label = format!("{} open roles · {}", CHIPS[active].1, CHIPS[active].0);
    let caption = muted(arena, t, &label, 12.0);
    let cap = div().row().px(20.0).pt(14.0).child(caption).build(arena);
    vec![header, cap, page_stub(arena, t, 120.0)]
}

fn settings_header(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const TABS: [&str; 5] = ["General", "Members", "Billing", "Security", "Integrations"];
    let c = &t.colors;
    let tabs = if compact { &TABS[..3] } else { &TABS[..] };
    let active = pick(arena, index, 0, tabs.len(), 0);
    // Slot 1: live "email digest" value; slot 2: last saved value. Dirty = they differ.
    let digest = flag(arena, index, 1, true);
    let saved = pick(arena, index, 2, 2, 1) == 1;
    let dirty = digest != saved;

    let b = brand(arena, t, "Ledgerly", IconKind::Settings);
    let slash = text(arena, "/", c.border_strong, 16.0);
    let title = text_semibold(arena, "Workspace settings", c.text, 13.5);
    let title = text_no_wrap(arena, title);
    let left = group(arena, 10.0, vec![b, slash, title]);

    let right = if dirty {
        let dot = div().w(7.0).h(7.0).rounded(99.0).bg(c.warning).build(arena);
        let note = muted(arena, t, "Unsaved changes", 12.0);
        // Discard flips the live value back; Save stores it. Either makes them equal.
        let discard = text_medium(arena, "Discard", c.text, 12.5);
        let discard = div()
            .row()
            .px(10.0)
            .py(5.0)
            .rounded(t.radius.sm)
            .border(1.0, c.border)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, 1))
            .child(discard)
            .build(arena);
        let save = text_medium(arena, "Save", c.on_accent, 12.5);
        let save = div()
            .row()
            .px(12.0)
            .py(5.0)
            .rounded(t.radius.sm)
            .bg(c.accent)
            .hover_bg(c.accent_hover)
            .cursor(CursorStyle::Pointer)
            .on_click(set(index, 2, usize::from(digest)))
            .child(save)
            .build(arena);
        group(arena, 8.0, vec![dot, note, discard, save])
    } else {
        let ok = Icon::new(IconKind::Check)
            .size(13.0)
            .color(c.success)
            .build(arena, t);
        let saved = muted(arena, t, "All changes saved", 12.0);
        group(arena, 6.0, vec![ok, saved])
    };
    let row1 = div()
        .row()
        .w_full()
        .px(16.0)
        .pt(12.0)
        .pb(6.0)
        .bg(if dirty {
            c.warning.with_alpha(0.08)
        } else {
            c.surface
        })
        .child(spread(arena, vec![left, right]))
        .build(arena);

    let strip = nav_links(arena, t, index, labels(tabs), active, NavIndicator::Tab);
    let row2 = div().row().w_full().px(4.0).child(strip).build(arena);
    let header = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border_sides(hairline(t))
        .children([row1, row2])
        .build(arena);

    // The setting that makes the header dirty.
    let knob_x = arena.animate_spring(key(index, 22), if digest { 16.0 } else { 2.0 });
    let knob = div()
        .absolute()
        .inset(Some(2.0), None, None, Some(knob_x))
        .w(16.0)
        .h(16.0)
        .rounded(99.0)
        .bg(c.surface)
        .build(arena);
    let switch = div()
        .w(34.0)
        .h(20.0)
        .shrink_0()
        .rounded(99.0)
        .bg(if digest { c.accent } else { c.border_strong })
        .child(knob)
        .build(arena);
    let s_title = text_medium(arena, "Weekly email digest", c.text, 13.0);
    let s_sub = muted(arena, t, "Toggle it to see the unsaved-changes bar", 12.0);
    let s_text = div().col().gap(2.0).children([s_title, s_sub]).build(arena);
    let s_row = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .p(14.0)
        .rounded(t.radius.md)
        .border(1.0, c.border)
        .bg(c.surface)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .children([s_text, switch])
        .build(arena);
    let body = div().col().w_full().p(16.0).child(s_row).build(arena);
    vec![header, body, page_stub(arena, t, 90.0)]
}

fn stacked(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const LOCALES: [&str; 3] = ["EN", "DE", "JA"];
    let c = &t.colors;
    let locale = pick(arena, index, 1, LOCALES.len(), 0);
    let active = pick(arena, index, 0, 4, 0);

    let globe = Icon::new(IconKind::Globe)
        .size(12.0)
        .color(c.text_muted)
        .build(arena, t);
    let loc = text_mono(arena, LOCALES[locale], c.text_secondary, 11.0);
    let loc = div()
        .row()
        .items_center()
        .gap(5.0)
        .cursor(CursorStyle::Pointer)
        .on_click(set(index, 1, (locale + 1) % LOCALES.len()))
        .children([globe, loc])
        .build(arena);
    let help = muted(arena, t, "Support", 11.5);
    let phone = muted(arena, t, "+1 555 0142", 11.5);
    let mut util_left = vec![loc, help];
    if !compact {
        util_left.push(phone);
    }
    let util_left = group(arena, 16.0, util_left);
    let dot = div().w(6.0).h(6.0).rounded(99.0).bg(c.success).build(arena);
    let status = muted(arena, t, "All systems normal", 11.5);
    let status = group(arena, 6.0, vec![dot, status]);
    let util = div()
        .row()
        .w_full()
        .px(16.0)
        .py(6.0)
        .bg(c.elevated)
        .child(spread(arena, vec![util_left, status]))
        .build(arena);

    let nav_items: Vec<NodeId> = ROUTES[..if compact { 3 } else { 4 }]
        .iter()
        .enumerate()
        .map(|(i, l)| link(arena, t, l, i == active, set(index, 0, i)))
        .collect();
    let nav = group(arena, 2.0, nav_items);
    let b = brand(arena, t, "Harbor", IconKind::Shield);
    let go = btn(arena, t, "Get a quote", ButtonVariant::Primary);
    let main = bar(arena, t, vec![b, nav, go]);
    vec![util, main, page_stub(arena, t, 140.0)]
}

fn promo(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const CODE: &str = "FIRSTLIGHT";
    let c = &t.colors;
    let dismissed = flag(arena, index, 1, false);
    let copied = pick(arena, index, 2, 2, 0) == 1;
    let active = pick(arena, index, 0, 4, 0);
    let mut kids = Vec::with_capacity(3);

    if dismissed {
        let restore = text_medium(arena, "Show promo again", c.accent, 12.0);
        kids.push(
            div()
                .row()
                .w_full()
                .justify_center()
                .py(6.0)
                .bg(c.elevated)
                .cursor(CursorStyle::Pointer)
                .on_click(toggle(index, 1))
                .child(restore)
                .build(arena),
        );
    } else {
        let gift = Icon::new(IconKind::Gift)
            .size(13.0)
            .color(c.on_accent)
            .build(arena, t);
        let msg = text_medium(arena, "20% off your first order with", c.on_accent, 12.5);
        let msg = text_no_wrap(arena, msg);
        let copy_it = set(index, 2, 1);
        arena.copy_on_action(copy_it.id(), CODE);
        let code = text_mono(arena, CODE, c.on_accent, 11.5);
        let code = div()
            .row()
            .px(8.0)
            .py(2.0)
            .rounded(4.0)
            .border(1.0, c.on_accent.with_alpha(0.5))
            .child(code)
            .build(arena);
        let copy_icon = Icon::new(if copied {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .size(12.0)
        .color(c.on_accent)
        .build(arena, t);
        let copy_lbl = text_medium(
            arena,
            if copied { "Copied" } else { "Copy" },
            c.on_accent,
            12.0,
        );
        let copy = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(8.0)
            .py(2.0)
            .rounded(4.0)
            .bg(c.on_accent.with_alpha(0.15))
            .cursor(CursorStyle::Pointer)
            .on_click(copy_it)
            .children([copy_icon, copy_lbl])
            .build(arena);
        let mut mid = vec![gift];
        if !compact {
            mid.push(msg);
        }
        mid.extend([code, copy]);
        let mid = group(arena, 8.0, mid);
        let close = Icon::new(IconKind::Close)
            .size(13.0)
            .color(c.on_accent)
            .build(arena, t);
        let close = div()
            .row()
            .p(4.0)
            .rounded(4.0)
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, 1))
            .child(close)
            .build(arena);
        let spacer = div().w(22.0).build(arena);
        kids.push(
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(12.0)
                .py(6.0)
                .bg_linear(90.0, c.accent, c.info)
                .children([spacer, mid, close])
                .build(arena),
        );
    }

    let nav_items: Vec<NodeId> = ["New in", "Women", "Men", "Home"][..if compact { 2 } else { 4 }]
        .iter()
        .enumerate()
        .map(|(i, l)| link(arena, t, l, i == active, set(index, 0, i)))
        .collect();
    let nav = group(arena, 2.0, nav_items);
    let b = brand(arena, t, "Marlow", IconKind::Store);
    let search = icon_btn(arena, t, IconKind::Search, None);
    let heart = icon_btn(arena, t, IconKind::Heart, None);
    let cart = icon_btn(arena, t, IconKind::ShoppingCart, None);
    let right = group(arena, 2.0, vec![search, heart, cart]);
    kids.push(bar(arena, t, vec![b, nav, right]));
    kids.push(page_stub(arena, t, 140.0));
    kids
}

fn sub_nav(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const SECTIONS: [(&str, [&str; 4]); 4] = [
        (
            "Platform",
            ["Overview", "Runtime", "Storage", "Edge network"],
        ),
        (
            "Developers",
            ["Guides", "API reference", "SDKs", "Changelog"],
        ),
        (
            "Customers",
            ["Stories", "Case studies", "Partners", "Events"],
        ),
        ("Company", ["About", "Careers", "Press", "Contact"]),
    ];
    let c = &t.colors;
    let sec = pick(arena, index, 0, SECTIONS.len(), 0);
    let page = pick(arena, index, 1, 4, 0);

    let sec_items: Vec<NodeId> = SECTIONS[..if compact { 3 } else { 4 }]
        .iter()
        .enumerate()
        .map(|(i, (l, _))| link(arena, t, l, i == sec, set(index, 0, i)))
        .collect();
    let nav = group(arena, 2.0, sec_items);
    let b = brand(arena, t, "Northbeam", IconKind::Activity);
    let go = btn(arena, t, "Sign up", ButtonVariant::Primary);
    let row1 = bar(arena, t, vec![b, nav, go]);

    let heading = text_semibold(arena, SECTIONS[sec].0, c.text, 12.5);
    let heading = text_no_wrap(arena, heading);
    let chev = Icon::new(IconKind::ChevronRight)
        .size(12.0)
        .color(c.text_muted)
        .build(arena, t);
    let pages: Vec<NodeId> = SECTIONS[sec]
        .1
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let on = i == page;
            let lbl = if on {
                text_medium(arena, *p, c.accent, 12.5)
            } else {
                text(arena, *p, c.text_muted, 12.5)
            };
            let lbl = text_no_wrap(arena, lbl);
            div()
                .row()
                .shrink_0()
                .px(8.0)
                .py(4.0)
                .rounded(t.radius.sm)
                .bg(if on {
                    c.accent_subtle
                } else {
                    c.canvas.with_alpha(0.0)
                })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 1, i))
                .child(lbl)
                .build(arena)
        })
        .collect();
    let pages = div()
        .row()
        .items_center()
        .gap(2.0)
        .scroll_x(key(index, 30))
        .children(pages)
        .build(arena);
    let row2 = div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(16.0)
        .py(6.0)
        .bg(c.canvas)
        .border_sides(hairline(t))
        .children([heading, chev, pages])
        .build(arena);
    vec![row1, row2, page_stub(arena, t, 140.0)]
}
