//! Players and clocks, App toolbars, Shops and services, Calls to action (`241..=244`).

use super::super::{
    bar, brand, btn, flag, group, icon_btn, key, link, page_stub, pick, set, toggle,
};
use super::{dropdown, menu_row, meter};
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, UiArena, auto_drag_action, auto_step_action, div, text,
    text_medium, text_mono, text_no_wrap, text_semibold,
};

/// Formats seconds as `m:ss`.
fn clock(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// Round 30px control; `primary` fills it with the accent.
fn round_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    primary: bool,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    let col = if primary {
        c.on_accent
    } else {
        c.text_secondary
    };
    let glyph = Icon::new(icon).size(14.0).color(col).build(arena, t);
    let mut b = div()
        .row()
        .items_center()
        .justify_center()
        .w(30.0)
        .h(30.0)
        .rounded(99.0)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .child(glyph);
    b = if primary {
        b.bg(c.accent)
    } else {
        b.hover_bg(c.hover)
    };
    b.build(arena)
}

pub(super) fn player(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    compact: bool,
) -> Vec<NodeId> {
    const TRACKS: [(&str, &str, u32); 3] = [
        ("Low Tide", "Marrow Coast", 214),
        ("Paper Lanterns", "Ostra", 187),
        ("Night Bus", "Vela & June", 243),
    ];
    let c = &t.colors;
    let playing = flag(arena, index, 0, true);
    let rk = key(index, 1);
    let mut ratio = arena.auto_ratio(rk, 0.34);
    let mut cur = pick(arena, index, 2, TRACKS.len(), 0);
    let n = TRACKS.len();

    // Playback clock: advance the scrubber in real time and roll into the next track.
    let now = arena.elapsed_secs;
    let last = arena.auto_f32(key(index, 3), now);
    arena.set_auto_f32(key(index, 3), now);
    if playing && !arena.reduced_motion {
        arena.wants_continuous_frame = true;
        let dt = (now - last).clamp(0.0, 0.25);
        ratio += dt / TRACKS[cur].2 as f32;
        if ratio >= 1.0 {
            ratio = 0.0;
            cur = (cur + 1) % n;
            arena.set_auto_int(key(index, 2), cur as i64);
        }
        arena.set_auto_ratio(rk, ratio);
    }
    let (title, artist, len) = TRACKS[cur];

    let note = Icon::new(IconKind::Music)
        .size(16.0)
        .color(c.on_accent)
        .build(arena, t);
    let art = div()
        .row()
        .items_center()
        .justify_center()
        .w(38.0)
        .h(38.0)
        .shrink_0()
        .rounded(t.radius.sm)
        .bg_linear(135.0, c.accent, c.danger)
        .child(note)
        .build(arena);
    let tt = text_semibold(arena, title, c.text, 13.0);
    let at = text(arena, artist, c.text_muted, 11.5);
    let meta = div()
        .col()
        .gap(2.0)
        .children([text_no_wrap(arena, tt), text_no_wrap(arena, at)])
        .build(arena);
    let now = group(arena, 10.0, vec![art, meta]);

    let prev = round_btn(
        arena,
        t,
        IconKind::SkipBack,
        false,
        set(index, 2, (cur + n - 1) % n),
    );
    let pp = round_btn(
        arena,
        t,
        if playing {
            IconKind::Pause
        } else {
            IconKind::Play
        },
        true,
        toggle(index, 0),
    );
    let next = round_btn(
        arena,
        t,
        IconKind::SkipForward,
        false,
        set(index, 2, (cur + 1) % n),
    );
    let controls = group(arena, 6.0, vec![prev, pp, next]);

    // Scrubber: drag anywhere on the track to seek.
    let fill = div()
        .h(4.0)
        .grow(ratio.max(0.001))
        .rounded(2.0)
        .bg(c.accent)
        .build(arena);
    let knob = div().w(10.0).h(10.0).rounded(99.0).bg(c.text).build(arena);
    let rest = div()
        .h(4.0)
        .grow((1.0 - ratio).max(0.001))
        .rounded(2.0)
        .bg(c.elevated)
        .build(arena);
    let track = div()
        .row()
        .items_center()
        .grow(1.0)
        .h(14.0)
        .cursor(CursorStyle::Pointer)
        .on_drag(eayui_core::Action::from_id(auto_drag_action(rk)))
        .children([fill, knob, rest])
        .build(arena);
    let el = text_mono(
        arena,
        clock((ratio * len as f32) as u32),
        c.text_muted,
        10.5,
    );
    let total = text_mono(arena, clock(len), c.text_muted, 10.5);
    let scrub = div()
        .row()
        .items_center()
        .gap(8.0)
        .w(if compact { 150.0 } else { 300.0 })
        .children([el, track, total])
        .build(arena);
    let center = div()
        .col()
        .items_center()
        .gap(4.0)
        .children([controls, scrub])
        .build(arena);

    let mut kids = vec![now, center];
    if !compact {
        let vol = icon_btn(arena, t, IconKind::Volume2, None);
        let fav = icon_btn(arena, t, IconKind::Heart, None);
        kids.push(group(arena, 2.0, vec![fav, vol]));
    }
    let top = bar(arena, t, kids);
    vec![top, page_stub(arena, t, 140.0)]
}

pub(super) fn app_toolbar(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    compact: bool,
) -> Vec<NodeId> {
    const MENUS: [&str; 4] = ["File", "Edit", "View", "Insert"];
    const FILE_ITEMS: [(&str, IconKind); 3] = [
        ("New document", IconKind::FileText),
        ("Open recent", IconKind::Clock),
        ("Export PDF", IconKind::Download),
    ];
    let c = &t.colors;
    let open = flag(arena, index, 0, false);
    let zk = key(index, 4);
    let zoom = arena.auto_int(zk, 100, 50, 200);

    let doc_icon = Icon::new(IconKind::FileText)
        .size(16.0)
        .color(c.accent)
        .build(arena, t);
    let name = text_semibold(arena, "Q3 Roadmap", c.text, 13.0);
    let name = text_no_wrap(arena, name);
    let title = group(arena, 8.0, vec![doc_icon, name]);

    // Only "File" opens a menu; the others are plain links in this demo.
    let mut menus = Vec::new();
    for (i, m) in MENUS.iter().enumerate().take(if compact { 2 } else { 4 }) {
        if i == 0 {
            let trig = link(arena, t, m, open, toggle(index, 0));
            let items: Vec<NodeId> = FILE_ITEMS
                .iter()
                .map(|(l, ic)| menu_row(arena, t, l, Some(*ic), false, toggle(index, 0)))
                .collect();
            menus.push(dropdown(arena, t, trig, open, items, 180.0));
        } else {
            menus.push(link(arena, t, m, false, toggle(index, 0)));
        }
    }
    let menus = group(arena, 0.0, menus);
    let left = group(arena, 10.0, vec![title, menus]);

    let mut fmt = Vec::new();
    for (slot, ic) in [
        (1u64, IconKind::Bold),
        (2, IconKind::Italic),
        (3, IconKind::Underline),
    ] {
        let on = flag(arena, index, slot, slot == 1);
        let g = Icon::new(ic)
            .size(14.0)
            .color(if on { c.accent } else { c.text_secondary })
            .build(arena, t);
        fmt.push(
            div()
                .row()
                .items_center()
                .justify_center()
                .w(28.0)
                .h(28.0)
                .rounded(t.radius.sm)
                .bg(if on {
                    c.accent_subtle
                } else {
                    c.surface.with_alpha(0.0)
                })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(toggle(index, slot))
                .child(g)
                .build(arena),
        );
    }
    let fmt = div()
        .row()
        .gap(2.0)
        .p(2.0)
        .rounded(t.radius.md)
        .border(1.0, c.border)
        .children(fmt)
        .build(arena);

    let minus = icon_btn(
        arena,
        t,
        IconKind::Minus,
        Some(eayui_core::Action::from_id(auto_step_action(zk, -10))),
    );
    let pct = text_mono(arena, format!("{zoom}%"), c.text_secondary, 11.0);
    let pct = div().row().w(38.0).justify_center().child(pct).build(arena);
    let plus = icon_btn(
        arena,
        t,
        IconKind::Plus,
        Some(eayui_core::Action::from_id(auto_step_action(zk, 10))),
    );
    let zoom_ctl = group(arena, 0.0, vec![minus, pct, plus]);
    let share = btn(arena, t, "Share", ButtonVariant::Primary);
    let mut right = vec![fmt];
    if !compact {
        right.push(zoom_ctl);
    }
    right.push(share);
    let right = group(arena, 8.0, right);
    let top = bar(arena, t, vec![left, right]);
    vec![top, page_stub(arena, t, 160.0)]
}

pub(super) fn storefront(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    compact: bool,
) -> Vec<NodeId> {
    const CATS: [&str; 4] = ["Pantry", "Bakery", "Produce", "Gifts"];
    const ITEMS: [(&str, &str); 3] = [
        ("Olive oil 500ml", "€12"),
        ("Sourdough loaf", "€6"),
        ("Fig jam", "€8"),
    ];
    let c = &t.colors;
    let cat = pick(arena, index, 0, CATS.len(), 0);
    let liked = flag(arena, index, 1, false);
    let ck = key(index, 2);
    let cart = arena.auto_int(ck, 2, 0, 99);

    // Utility strip with the delivery location.
    let pin = Icon::new(IconKind::MapPin)
        .size(12.0)
        .color(c.text_muted)
        .build(arena, t);
    let loc = text(arena, "Deliver to · Lisbon 1100", c.text_muted, 11.5);
    let promo = text(arena, "Free delivery over €40", c.text_muted, 11.5);
    let loc = text_no_wrap(arena, loc);
    let strip_l = group(arena, 6.0, vec![pin, loc]);
    let strip = div()
        .row()
        .w_full()
        .justify_between()
        .px(16.0)
        .py(5.0)
        .bg(c.elevated)
        .children([strip_l, text_no_wrap(arena, promo)])
        .build(arena);

    let b = brand(arena, t, "Basil & Co", IconKind::Store);
    let cats: Vec<NodeId> = CATS
        .iter()
        .enumerate()
        .take(if compact { 2 } else { 4 })
        .map(|(i, l)| link(arena, t, l, i == cat, set(index, 0, i)))
        .collect();
    let cats = group(arena, 2.0, cats);
    let search = icon_btn(arena, t, IconKind::Search, None);
    let heart = Icon::new(IconKind::Heart)
        .size(15.0)
        .color(if liked { c.danger } else { c.text_secondary })
        .build(arena, t);
    let heart = div()
        .row()
        .items_center()
        .justify_center()
        .w(30.0)
        .h(30.0)
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .child(heart)
        .build(arena);
    let cart_icon = Icon::new(IconKind::ShoppingCart)
        .size(14.0)
        .color(c.on_accent)
        .build(arena, t);
    let count = text_mono(arena, cart.to_string(), c.on_accent, 11.0);
    let cart_btn = div()
        .row()
        .items_center()
        .gap(6.0)
        .px(10.0)
        .py(6.0)
        .rounded(t.radius.full)
        .bg(c.accent)
        .children([cart_icon, count])
        .build(arena);
    let right = group(arena, 4.0, vec![search, heart, cart_btn]);
    let left = group(arena, 14.0, vec![b, cats]);
    let main = bar(arena, t, vec![left, right]);

    // Products: "Add" bumps the cart counter in the header.
    let cards: Vec<NodeId> = ITEMS
        .iter()
        .map(|(name, price)| {
            let img = div()
                .w_full()
                .h(54.0)
                .rounded(t.radius.sm)
                .bg(c.elevated)
                .build(arena);
            let n = text_medium(arena, *name, c.text, 12.5);
            let p = text_mono(arena, *price, c.text_muted, 11.5);
            let add = Button::new("Add to cart")
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Outline)
                .on_click(eayui_core::Action::from_id(auto_step_action(ck, 1)))
                .build(arena, t);
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .gap(6.0)
                .p(10.0)
                .rounded(t.radius.md)
                .border(1.0, c.border)
                .bg(c.surface)
                .children([img, text_no_wrap(arena, n), p, add])
                .build(arena)
        })
        .collect();
    let grid = div()
        .row()
        .w_full()
        .gap(10.0)
        .p(16.0)
        .children(cards)
        .build(arena);
    vec![strip, main, grid]
}

pub(super) fn cta(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    let c = &t.colors;
    let hidden = flag(arena, index, 0, false);
    let b = brand(arena, t, "Larkspur", IconKind::Rocket);
    let mut right = Vec::new();
    if hidden {
        right.push(link(arena, t, "Show trial", false, toggle(index, 0)));
    } else {
        let clock_i = Icon::new(IconKind::Clock)
            .size(13.0)
            .color(c.warning)
            .build(arena, t);
        let days = text_medium(arena, "9 days left", c.text, 12.5);
        let days = text_no_wrap(arena, days);
        let head = group(arena, 6.0, vec![clock_i, days]);
        let m = meter(
            arena,
            t,
            if compact { 80.0 } else { 120.0 },
            5.0 / 14.0,
            c.warning,
        );
        let trial = div().col().gap(4.0).children([head, m]).build(arena);
        let up = btn(arena, t, "Upgrade", ButtonVariant::Primary);
        let close = icon_btn(arena, t, IconKind::Close, Some(toggle(index, 0)));
        let panel = div()
            .row()
            .items_center()
            .gap(12.0)
            .pl(12.0)
            .pr(4.0)
            .py(4.0)
            .rounded(t.radius.full)
            .bg(c.warning.with_alpha(0.08))
            .border(1.0, c.warning.with_alpha(0.35))
            .children([trial, up, close])
            .build(arena);
        right.push(panel);
    }
    let mut kids = vec![b];
    if !compact {
        let links: Vec<NodeId> = ["Dashboard", "Reports", "Team"]
            .iter()
            .enumerate()
            .map(|(i, l)| link(arena, t, l, i == 0, toggle(index, 1)))
            .collect();
        kids.push(group(arena, 2.0, links));
    }
    kids.push(group(arena, 6.0, right));
    let top = bar(arena, t, kids);
    vec![top, page_stub(arena, t, 150.0)]
}
