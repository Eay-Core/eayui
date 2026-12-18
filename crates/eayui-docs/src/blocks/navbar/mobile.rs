//! `Navbar -> Mobile and drawers` (`indices 225..=228`), each inside a phone-sized frame.

use super::{brand, btn, flag, group, key, page_stub, pick, set, spread, stage, toggle};
use crate::DocsApp;
use eayui_components::{ButtonVariant, Icon, IconKind};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_no_wrap,
    text_semibold,
};

const PHONE_W: f32 = 360.0;
const PHONE_H: f32 = 560.0;
const DRAWER_W: f32 = 284.0;

/// Renders Mobile navbar `index`; the phone frame ignores preview width.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, _w: f32) -> NodeId {
    let t = &app.theme;
    let c = &t.colors;
    // Slot 1: menu open. Starts open so the drawer is visible on first view.
    let open = flag(arena, index, 1, true);
    let slide = arena
        .animate_spring(key(index, 20), if open { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);

    let (name, icon) = match index {
        225 => ("Kestrel", IconKind::Compass),
        226 => ("Pantry", IconKind::Package),
        227 => ("Studio Vale", IconKind::Palette),
        _ => ("Meridian", IconKind::Layers),
    };
    let b = brand(arena, t, name, icon);
    let burger = round_btn(arena, t, IconKind::Menu, index);
    let top = div()
        .row()
        .w_full()
        .px(16.0)
        .pt(18.0)
        .pb(10.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
        .child(spread(arena, vec![b, burger]))
        .build(arena);
    let mut layers = vec![top, page_stub(arena, t, 200.0)];

    if slide > 0.01 {
        if index != 227 {
            layers.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(10)
                    .bg(c.canvas.with_alpha(0.68 * slide))
                    .cursor(CursorStyle::Pointer)
                    .on_click(toggle(index, 1))
                    .build(arena),
            );
        }
        let panel = match index {
            225 => slide_drawer(arena, t, index, slide),
            226 => bottom_sheet(arena, t, index, slide),
            227 => fullscreen(arena, t, index, slide),
            _ => accordion(arena, t, index, slide),
        };
        layers.push(panel);
    }

    let phone = div()
        .col()
        .w(PHONE_W)
        .h(PHONE_H)
        .shrink_0()
        .rounded(30.0)
        .border(6.0, c.border_strong)
        .bg(c.canvas)
        .clip()
        .shadow_lg()
        .children(layers)
        .build(arena);
    let holder = div()
        .row()
        .w_full()
        .justify_center()
        .py(24.0)
        .child(phone)
        .build(arena);
    stage(arena, t, vec![holder])
}

/// 32px rounded icon button that flips the menu-open flag.
fn round_btn(arena: &mut UiArena, t: &EayTheme, icon: IconKind, index: usize) -> NodeId {
    let c = &t.colors;
    let glyph = Icon::new(icon).size(16.0).color(c.text).build(arena, t);
    div()
        .row()
        .items_center()
        .justify_center()
        .w(32.0)
        .h(32.0)
        .shrink_0()
        .rounded(t.radius.full)
        .border(1.0, c.border)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .child(glyph)
        .build(arena)
}

/// Icon + label row; active rows get the accent wash. Clicking sets slot 0 to `i`.
fn nav_row(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    i: usize,
    (label, icon): (&str, IconKind),
    active: bool,
) -> NodeId {
    let c = &t.colors;
    let col = if active { c.accent } else { c.text_secondary };
    let glyph = Icon::new(icon).size(15.0).color(col).build(arena, t);
    let lbl = if active {
        text_medium(arena, label, c.text, 13.5)
    } else {
        text(arena, label, c.text_secondary, 13.5)
    };
    div()
        .row()
        .w_full()
        .items_center()
        .gap(10.0)
        .px(10.0)
        .py(8.0)
        .rounded(t.radius.sm)
        .bg(if active {
            c.accent_subtle
        } else {
            c.surface.with_alpha(0.0)
        })
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(set(index, 0, i))
        .children([glyph, lbl])
        .build(arena)
}

/// Small uppercase section caption.
fn caption(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    let n = text_medium(arena, s, t.colors.text_muted, 11.0);
    div().row().px(10.0).pt(10.0).pb(4.0).child(n).build(arena)
}

/// Drawer header: brand + close button.
fn drawer_head(arena: &mut UiArena, t: &EayTheme, index: usize, name: &str) -> NodeId {
    let b = brand(arena, t, name, IconKind::Compass);
    let close = round_btn(arena, t, IconKind::Close, index);
    let row = spread(arena, vec![b, close]);
    div().row().w_full().px(6.0).pb(6.0).child(row).build(arena)
}

fn slide_drawer(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const WORK: [(&str, IconKind); 3] = [
        ("Home", IconKind::Home),
        ("Inbox", IconKind::Inbox),
        ("Calendar", IconKind::Calendar),
    ];
    const LIB: [(&str, IconKind); 2] = [
        ("Projects", IconKind::Folder),
        ("Saved", IconKind::Bookmark),
    ];
    let c = &t.colors;
    let active = pick(arena, index, 0, WORK.len() + LIB.len(), 0);

    let mut kids = vec![drawer_head(arena, t, index, "Kestrel")];
    kids.push(caption(arena, t, "WORKSPACE"));
    for (i, item) in WORK.iter().enumerate() {
        kids.push(nav_row(arena, t, index, i, *item, i == active));
    }
    kids.push(caption(arena, t, "LIBRARY"));
    for (j, item) in LIB.iter().enumerate() {
        let i = WORK.len() + j;
        kids.push(nav_row(arena, t, index, i, *item, i == active));
    }
    kids.push(div().grow(1.0).build(arena));

    // Account footer.
    let avatar = div()
        .w(32.0)
        .h(32.0)
        .shrink_0()
        .rounded(99.0)
        .bg_linear(135.0, c.accent, c.info)
        .build(arena);
    let who = text_medium(arena, "Rin Okafor", c.text, 13.0);
    let mail = text(arena, "rin@kestrel.app", c.text_muted, 11.5);
    let who = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .children([who, mail])
        .build(arena);
    let out = Icon::new(IconKind::LogOut)
        .size(15.0)
        .color(c.text_muted)
        .build(arena, t);
    kids.push(
        div()
            .row()
            .w_full()
            .items_center()
            .gap(10.0)
            .p(10.0)
            .rounded(t.radius.md)
            .border(1.0, c.border)
            .children([avatar, who, out])
            .build(arena),
    );

    div()
        .absolute()
        .inset(Some(0.0), None, Some(0.0), Some(-DRAWER_W * (1.0 - slide)))
        .z_index(20)
        .col()
        .w(DRAWER_W)
        .p(12.0)
        .pt(18.0)
        .gap(2.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
        .shadow_lg()
        .children(kids)
        .build(arena)
}

fn bottom_sheet(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const QUICK: [(&str, IconKind); 3] = [
        ("New list", IconKind::Plus),
        ("Search", IconKind::Search),
        ("Deals", IconKind::Percent),
    ];
    const LINKS: [(&str, IconKind); 6] = [
        ("Home", IconKind::Home),
        ("Orders", IconKind::Package),
        ("Favourites", IconKind::Heart),
        ("Stores", IconKind::MapPin),
        ("Rewards", IconKind::Gift),
        ("Settings", IconKind::Settings),
    ];
    const SHEET_H: f32 = 360.0;
    let c = &t.colors;
    let active = pick(arena, index, 0, LINKS.len(), 0);

    let handle = div()
        .w(40.0)
        .h(4.0)
        .rounded(2.0)
        .bg(c.border_strong)
        .build(arena);
    let handle = div()
        .row()
        .w_full()
        .justify_center()
        .pb(6.0)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .child(handle)
        .build(arena);
    let title = text_semibold(arena, "Menu", c.text, 15.0);
    let close = round_btn(arena, t, IconKind::Close, index);
    let head = spread(arena, vec![title, close]);

    let quick: Vec<NodeId> = QUICK
        .iter()
        .map(|(label, icon)| {
            let g = Icon::new(*icon)
                .size(16.0)
                .color(c.on_accent)
                .build(arena, t);
            let l = text_medium(arena, *label, c.on_accent, 12.0);
            let l = text_no_wrap(arena, l);
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .items_center()
                .gap(6.0)
                .py(10.0)
                .rounded(t.radius.md)
                .bg(c.accent)
                .hover_bg(c.accent_hover)
                .cursor(CursorStyle::Pointer)
                .children([g, l])
                .build(arena)
        })
        .collect();
    let quick = div().row().w_full().gap(8.0).children(quick).build(arena);

    let tiles: Vec<NodeId> = LINKS
        .iter()
        .enumerate()
        .map(|(i, (label, icon))| {
            let on = i == active;
            let g = Icon::new(*icon)
                .size(18.0)
                .color(if on { c.accent } else { c.text_secondary })
                .build(arena, t);
            let l = text(arena, *label, if on { c.text } else { c.text_muted }, 11.5);
            let l = text_no_wrap(arena, l);
            div()
                .col()
                .w(98.0)
                .items_center()
                .gap(6.0)
                .py(12.0)
                .rounded(t.radius.md)
                .border(1.0, if on { c.accent } else { c.border })
                .bg(if on { c.accent_subtle } else { c.surface })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .children([g, l])
                .build(arena)
        })
        .collect();
    let grid = div()
        .row()
        .wrap()
        .w_full()
        .gap(8.0)
        .justify_between()
        .children(tiles)
        .build(arena);

    div()
        .absolute()
        .inset(None, Some(0.0), Some(-SHEET_H * (1.0 - slide)), Some(0.0))
        .z_index(20)
        .col()
        .h(SHEET_H)
        .px(16.0)
        .pt(10.0)
        .pb(16.0)
        .gap(12.0)
        .rounded_t(22.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
        .shadow_lg()
        .children([handle, head, quick, grid])
        .build(arena)
}

fn fullscreen(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const LINKS: [&str; 5] = ["Work", "Studio", "Journal", "Shop", "Contact"];
    let c = &t.colors;
    let active = pick(arena, index, 0, LINKS.len(), 0);

    let b = brand(arena, t, "Studio Vale", IconKind::Palette);
    let close = round_btn(arena, t, IconKind::Close, index);
    let head = spread(arena, vec![b, close]);

    let mut kids = vec![head, div().h(18.0).build(arena)];
    for (i, l) in LINKS.iter().enumerate() {
        // Each link lands a little after the previous one.
        let ti = (slide * 1.6 - i as f32 * 0.14).clamp(0.0, 1.0);
        let on = i == active;
        let num = text(arena, format!("0{}", i + 1), c.text_muted, 12.0);
        let lbl = text_semibold(arena, *l, if on { c.accent } else { c.text }, 30.0);
        let lbl = text_no_wrap(arena, lbl);
        kids.push(
            div()
                .row()
                .w_full()
                .items_center()
                .gap(14.0)
                .py(6.0)
                .opacity(ti)
                .translate(0.0, (1.0 - ti) * 18.0)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .children([num, lbl])
                .build(arena),
        );
    }
    kids.push(div().grow(1.0).build(arena));
    let mail = text(arena, "hello@studiovale.co", c.text_muted, 12.5);
    let cta = btn(arena, t, "Start a project", ButtonVariant::Primary);
    kids.push(spread(arena, vec![mail, cta]));

    div()
        .absolute()
        .inset_all(0.0)
        .z_index(20)
        .col()
        .px(20.0)
        .pt(18.0)
        .pb(20.0)
        .bg(c.surface)
        .opacity(slide)
        .children(kids)
        .build(arena)
}

fn accordion(arena: &mut UiArena, t: &EayTheme, index: usize, slide: f32) -> NodeId {
    const SECTIONS: [(&str, IconKind, [&str; 3]); 4] = [
        (
            "Products",
            IconKind::Layers,
            ["Analytics", "Pipelines", "Warehouse"],
        ),
        (
            "Solutions",
            IconKind::Briefcase,
            ["Retail", "Fintech", "Healthcare"],
        ),
        (
            "Resources",
            IconKind::BookOpen,
            ["Docs", "Guides", "Webinars"],
        ),
        ("Company", IconKind::Users, ["About", "Careers", "Press"]),
    ];
    let c = &t.colors;
    // Slot 2: expanded section + 1 (0 = all collapsed); slot 0: active leaf.
    let open_sec = pick(arena, index, 2, SECTIONS.len() + 1, 1);
    let leaf = pick(arena, index, 0, SECTIONS.len() * 3, 0);

    let mut kids = vec![drawer_head(arena, t, index, "Meridian")];
    for (s, (label, icon, pages)) in SECTIONS.iter().enumerate() {
        let is_open = open_sec == s + 1;
        let g = Icon::new(*icon)
            .size(15.0)
            .color(c.text_secondary)
            .build(arena, t);
        let l = text_medium(arena, *label, c.text, 13.5);
        let lead = group(arena, 10.0, vec![g, l]);
        let chev = Icon::new(if is_open {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        })
        .size(14.0)
        .color(c.text_muted)
        .build(arena, t);
        let row = spread(arena, vec![lead, chev]);
        kids.push(
            div()
                .row()
                .w_full()
                .px(10.0)
                .py(10.0)
                .rounded(t.radius.sm)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 2, if is_open { 0 } else { s + 1 }))
                .child(row)
                .build(arena),
        );
        if is_open {
            let leaves: Vec<NodeId> = pages
                .iter()
                .enumerate()
                .map(|(p, page)| {
                    let i = s * 3 + p;
                    let on = i == leaf;
                    let lbl = if on {
                        text_medium(arena, *page, c.accent, 13.0)
                    } else {
                        text(arena, *page, c.text_muted, 13.0)
                    };
                    div()
                        .row()
                        .w_full()
                        .px(10.0)
                        .py(7.0)
                        .rounded(t.radius.sm)
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(set(index, 0, i))
                        .child(lbl)
                        .build(arena)
                })
                .collect();
            kids.push(
                div()
                    .col()
                    .w_full()
                    .ml(20.0)
                    .pl(8.0)
                    .border_sides(BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border))
                    .children(leaves)
                    .build(arena),
            );
        }
    }
    kids.push(div().grow(1.0).build(arena));
    let sign = btn(arena, t, "Sign in", ButtonVariant::Outline);
    let demo = btn(arena, t, "Get a demo", ButtonVariant::Primary);
    kids.push(group(arena, 8.0, vec![sign, demo]));

    div()
        .absolute()
        .inset(Some(0.0), Some(-DRAWER_W * (1.0 - slide)), Some(0.0), None)
        .z_index(20)
        .col()
        .w(DRAWER_W)
        .p(12.0)
        .pt(18.0)
        .gap(2.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border))
        .shadow_lg()
        .children(kids)
        .build(arena)
}
