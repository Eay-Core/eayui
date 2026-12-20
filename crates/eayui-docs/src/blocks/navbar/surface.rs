//! `Navbar -> Surface and theme` (`indices 209..=213`).

use super::{
    ROUTES, bar, brand, btn, flag, group, icon_btn, key, link, page_stub, pick, set, spread, stage,
    toggle,
};
use crate::DocsApp;
use eayui_components::{ButtonVariant, Icon, IconKind};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, Gradient, LiquidGlass, NodeId, Rgba, UiArena,
    auto_drag_action, div, text, text_medium, text_no_wrap, text_semibold,
};

const WHITE: Rgba = Rgba::rgba8(255, 255, 255, 255);

/// Renders Surface-and-theme navbar `index` at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let links = if w < 640.0 {
        &ROUTES[..3]
    } else {
        &ROUTES[..4]
    };
    let kids = match index {
        209 => appearance(arena, t, index, links),
        210 => glassmorphism(arena, t, index, links),
        211 => sticky_blur(arena, t, index, links),
        212 => theme_toggle(arena, index, links),
        _ => transparent_hero(arena, t, index, links),
    };
    stage(arena, t, kids)
}

/// Link row bound to slot 0.
fn nav(arena: &mut UiArena, t: &EayTheme, index: usize, links: &[&str]) -> NodeId {
    let active = pick(arena, index, 0, links.len(), 0);
    let items: Vec<NodeId> = links
        .iter()
        .enumerate()
        .map(|(i, l)| link(arena, t, l, i == active, set(index, 0, i)))
        .collect();
    group(arena, 2.0, items)
}

/// Bar + page painted with `lt` (a theme local to the preview).
fn themed_preview(arena: &mut UiArena, lt: &EayTheme, bar_node: NodeId) -> NodeId {
    let page = page_stub(arena, lt, 150.0);
    div()
        .col()
        .w_full()
        .bg(lt.colors.canvas)
        .children([bar_node, page])
        .build(arena)
}

fn appearance(arena: &mut UiArena, t: &EayTheme, index: usize, links: &[&str]) -> Vec<NodeId> {
    const MODES: [(&str, IconKind); 3] = [
        ("Light", IconKind::Sun),
        ("Dark", IconKind::Moon),
        ("System", IconKind::Monitor),
    ];
    let mode = pick(arena, index, 1, 3, 2);
    let open = flag(arena, index, 2, false);
    let lt = match mode {
        0 => EayTheme::light(),
        1 => EayTheme::dark(),
        _ => *t,
    };
    let lc = &lt.colors;

    let b = brand(arena, &lt, "Marlin", IconKind::Compass);
    let n = nav(arena, &lt, index, links);
    let icon = Icon::new(MODES[mode].1)
        .size(14.0)
        .color(lc.text_secondary)
        .build(arena, &lt);
    let lbl = text_medium(arena, "Appearance", lc.text, 12.5);
    let lbl = text_no_wrap(arena, lbl);
    let chev = Icon::new(IconKind::ChevronDown)
        .size(12.0)
        .color(lc.text_muted)
        .build(arena, &lt);
    let trigger = div()
        .row()
        .items_center()
        .gap(6.0)
        .px(10.0)
        .py(6.0)
        .rounded(lt.radius.sm)
        .border(1.0, if open { lc.border_strong } else { lc.border })
        .hover_bg(lc.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 2))
        .children([icon, lbl, chev])
        .build(arena);
    let top = bar(arena, &lt, vec![b, n, trigger]);
    let mut preview_kids = vec![themed_preview(arena, &lt, top)];

    if open {
        let rows: Vec<NodeId> = MODES
            .iter()
            .enumerate()
            .map(|(i, (label, ic))| {
                let on = i == mode;
                let g = Icon::new(*ic)
                    .size(14.0)
                    .color(lc.text_secondary)
                    .build(arena, &lt);
                let l = text(arena, *label, lc.text, 13.0);
                let l = text_no_wrap(arena, l);
                let left = group(arena, 8.0, vec![g, l]);
                let mut kids = vec![left];
                if on {
                    kids.push(
                        Icon::new(IconKind::Check)
                            .size(13.0)
                            .color(lc.accent)
                            .build(arena, &lt),
                    );
                }
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(10.0)
                    .py(7.0)
                    .rounded(lt.radius.sm)
                    .bg(if on {
                        lc.hover
                    } else {
                        lc.surface.with_alpha(0.0)
                    })
                    .hover_bg(lc.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(set(index, 1, i))
                    .children(kids)
                    .build(arena)
            })
            .collect();
        let head = text_medium(arena, "Theme", lc.text_muted, 11.0);
        let mut pop_kids = vec![div().row().px(10.0).py(4.0).child(head).build(arena)];
        pop_kids.extend(rows);
        preview_kids.push(
            div()
                .absolute()
                .inset(Some(50.0), Some(16.0), None, None)
                .col()
                .w(180.0)
                .p(4.0)
                .rounded(lt.radius.md)
                .bg(lc.elevated)
                .border(1.0, lc.border)
                .shadow_lg()
                .z_index(40)
                .children(pop_kids)
                .build(arena),
        );
    }
    vec![div().col().w_full().children(preview_kids).build(arena)]
}

/// Soft radial colour blob behind the glass bar.
fn blob(arena: &mut UiArena, col: Rgba, x: f32, y: f32, size: f32) -> NodeId {
    div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(size)
        .h(size)
        .bg_gradient(Gradient::radial_stops(
            [0.5, 0.5],
            0.5,
            &[col.with_alpha(0.85), col.with_alpha(0.0)],
        ))
        .build(arena)
}

fn glassmorphism(arena: &mut UiArena, t: &EayTheme, index: usize, links: &[&str]) -> Vec<NodeId> {
    let c = &t.colors;
    let phase = if arena.reduced_motion {
        0.0
    } else {
        arena.loop_phase(14.0) * std::f32::consts::TAU
    };
    let drift = |k: f32| (phase + k).sin() * 40.0;
    let blobs = [
        blob(
            arena,
            c.accent,
            40.0 + drift(0.0),
            10.0 + drift(1.3) * 0.4,
            200.0,
        ),
        blob(
            arena,
            c.info,
            260.0 + drift(2.1),
            60.0 + drift(0.7) * 0.5,
            220.0,
        ),
        blob(
            arena,
            c.success,
            480.0 + drift(4.0),
            -20.0 + drift(3.2) * 0.4,
            180.0,
        ),
        blob(
            arena,
            c.warning,
            150.0 + drift(5.1),
            150.0 + drift(2.6) * 0.3,
            170.0,
        ),
    ];

    let b = brand(arena, t, "Aurelia", IconKind::Sparkles);
    let n = nav(arena, t, index, links);
    let go = btn(arena, t, "Join beta", ButtonVariant::Primary);
    let row = spread(arena, vec![b, n, go]);
    let glass = div()
        .absolute()
        .inset(Some(14.0), Some(14.0), None, Some(14.0))
        .row()
        .px(14.0)
        .py(8.0)
        .rounded(t.radius.full)
        .liquid_glass(LiquidGlass::REGULAR)
        .border(1.0, WHITE.with_alpha(0.18))
        .child(row)
        .build(arena);

    let h1 = text_semibold(arena, "Frosted, not flat", c.text, 24.0);
    let sub = text(
        arena,
        "The bar refracts whatever drifts behind it.",
        c.text_secondary,
        13.0,
    );
    let copy = div()
        .absolute()
        .inset(None, None, Some(28.0), Some(28.0))
        .col()
        .gap(6.0)
        .children([h1, sub])
        .build(arena);

    let mut kids = blobs.to_vec();
    kids.push(copy);
    kids.push(glass);
    vec![
        div()
            .col()
            .w_full()
            .h(260.0)
            .clip()
            .bg(c.canvas)
            .children(kids)
            .build(arena),
    ]
}

fn sticky_blur(arena: &mut UiArena, t: &EayTheme, index: usize, links: &[&str]) -> Vec<NodeId> {
    let c = &t.colors;
    let rk = key(index, 1);
    let ratio = arena.auto_ratio(rk, 0.0);
    let s = arena
        .animate_spring(key(index, 2), if ratio > 0.04 { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);

    // Page content scrolls underneath the bar.
    let page = page_stub(arena, t, 300.0);
    let page2 = page_stub(arena, t, 200.0);
    let content = div()
        .col()
        .w_full()
        .pt(72.0)
        .translate(0.0, -ratio * 220.0)
        .children([page, page2])
        .build(arena);

    let b = brand(arena, t, "Harbor", IconKind::Layers);
    let n = nav(arena, t, index, links);
    let go = btn(arena, t, "Sign up", ButtonVariant::Primary);
    let row = spread(arena, vec![b, n, go]);
    let header = div()
        .absolute()
        .inset(Some(0.0), Some(0.0), None, Some(0.0))
        .row()
        .px(16.0)
        .py(18.0 - 9.0 * s)
        .bg(c.surface.with_alpha(0.72 * s))
        .backdrop_blur(16.0 * s)
        .border_sides(BorderSides::only(
            0.0,
            0.0,
            1.0,
            0.0,
            c.border.with_alpha(s),
        ))
        .z_index(10)
        .child(row)
        .build(arena);
    let viewport = div()
        .col()
        .w_full()
        .h(240.0)
        .clip()
        .children([content, header])
        .build(arena);

    // Scrubber standing in for page scroll.
    let lbl = text_medium(arena, "Scroll", c.text_muted, 11.5);
    let fill = div()
        .w(0.0)
        .grow(ratio.max(0.001))
        .h(4.0)
        .rounded(2.0)
        .bg(c.accent)
        .build(arena);
    let rest = div().grow((1.0 - ratio).max(0.001)).build(arena);
    let track = div()
        .row()
        .items_center()
        .grow(1.0)
        .h(16.0)
        .cursor(CursorStyle::Pointer)
        .on_drag(eayui_core::Action::from_id(auto_drag_action(rk)))
        .children([fill, rest])
        .build(arena);
    let state = text(
        arena,
        if s > 0.5 { "Frosted" } else { "Transparent" },
        c.text_secondary,
        11.5,
    );
    let scrub = div()
        .row()
        .w_full()
        .items_center()
        .gap(12.0)
        .px(16.0)
        .py(10.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
        .children([lbl, track, state])
        .build(arena);
    vec![viewport, scrub]
}

fn theme_toggle(arena: &mut UiArena, index: usize, links: &[&str]) -> Vec<NodeId> {
    let dark = flag(arena, index, 1, false);
    let lt = if dark {
        EayTheme::dark()
    } else {
        EayTheme::light()
    };
    let lc = &lt.colors;
    let x = arena.animate_spring(key(index, 3), if dark { 22.0 } else { 2.0 });

    let glyph = Icon::new(if dark { IconKind::Moon } else { IconKind::Sun })
        .size(11.0)
        .color(if dark { lc.text } else { lc.warning })
        .build(arena, &lt);
    let knob = div()
        .absolute()
        .inset(Some(2.0), None, None, Some(x))
        .row()
        .items_center()
        .justify_center()
        .w(20.0)
        .h(20.0)
        .rounded(99.0)
        .bg(lc.surface)
        .shadow_md()
        .child(glyph)
        .build(arena);
    let switch = div()
        .row()
        .w(44.0)
        .h(24.0)
        .shrink_0()
        .rounded(99.0)
        .bg(if dark { lc.accent } else { lc.elevated })
        .border(1.0, lc.border)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .child(knob)
        .build(arena);

    let b = brand(arena, &lt, "Ember", IconKind::Flame);
    let n = nav(arena, &lt, index, links);
    let gh = icon_btn(arena, &lt, IconKind::Search, None);
    let right = group(arena, 8.0, vec![gh, switch]);
    let top = bar(arena, &lt, vec![b, n, right]);
    vec![themed_preview(arena, &lt, top)]
}

fn transparent_hero(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    links: &[&str],
) -> Vec<NodeId> {
    let active = pick(arena, index, 0, links.len(), 0);
    let items: Vec<NodeId> = links
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let on = i == active;
            let lbl = if on {
                text_medium(arena, *l, WHITE, 13.0)
            } else {
                text(arena, *l, WHITE.with_alpha(0.7), 13.0)
            };
            let lbl = text_no_wrap(arena, lbl);
            div()
                .row()
                .px(10.0)
                .py(6.0)
                .rounded(t.radius.sm)
                .hover_bg(WHITE.with_alpha(0.12))
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .child(lbl)
                .build(arena)
        })
        .collect();
    let n = group(arena, 2.0, items);
    let word = text_semibold(arena, "Solstice", WHITE, 15.0);
    let word = text_no_wrap(arena, word);
    let cta_l = text_medium(arena, "Reserve", Rgba::rgba8(20, 24, 40, 255), 12.5);
    let cta_l = text_no_wrap(arena, cta_l);
    let cta = div()
        .row()
        .px(14.0)
        .py(7.0)
        .rounded(t.radius.full)
        .bg(WHITE)
        .cursor(CursorStyle::Pointer)
        .child(cta_l)
        .build(arena);
    let row = spread(arena, vec![word, n, cta]);
    let nav_row = div()
        .row()
        .w_full()
        .px(20.0)
        .py(14.0)
        .child(row)
        .build(arena);

    let h1 = text_semibold(arena, "Evenings on the coast", WHITE, 28.0);
    let sub = text(
        arena,
        "Twelve rooms, one long table, and the sea at the end of the garden.",
        WHITE.with_alpha(0.78),
        13.5,
    );
    let hero = div()
        .col()
        .w_full()
        .gap(8.0)
        .px(24.0)
        .pt(60.0)
        .pb(36.0)
        .children([h1, sub])
        .build(arena);
    vec![
        div()
            .col()
            .w_full()
            .min_h(280.0)
            .bg_linear_3(
                160.0,
                Rgba::rgba8(18, 52, 86, 255),
                Rgba::rgba8(40, 96, 120, 255),
                Rgba::rgba8(214, 120, 72, 255),
            )
            .children([nav_row, hero])
            .build(arena),
    ]
}
