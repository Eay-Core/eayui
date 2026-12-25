//! `Navbar -> Surface and theme` (`indices 209..=213`).

use super::{ROUTES, bar, brand, flag, icon_btn, key, link, page_stub, pick, set, toggle};
use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, Gradient, LiquidGlass, NodeId, Rgba, UiArena,
    auto_drag_action, text_no_wrap,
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
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [..kids],
        )
    )
}

/// Link row bound to slot 0.
fn nav(arena: &mut UiArena, t: &EayTheme, index: usize, links: &[&str]) -> NodeId {
    let active = pick(arena, index, 0, links.len(), 0);
    ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (i, l) in links.iter().enumerate() {
                    link(arena, t, l, i == active, set(index, 0, i))
                }
            ],
        )
    )
}

/// Bar + page painted with `lt` (a theme local to the preview).
fn themed_preview(arena: &mut UiArena, lt: &EayTheme, bar_node: NodeId) -> NodeId {
    ui!(arena, lt =>
        Column(w_full, bg: lt.colors.canvas, children: [bar_node, page_stub(arena, lt, 150.0)])
    )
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
    let trigger = ui!(arena, t =>
        Row(
            items_center,
            gap: 6.0,
            px: 10.0,
            py: 6.0,
            rounded: lt.radius.sm,
            border: (1.0, if open { lc.border_strong } else { lc.border }),
            hover_bg: lc.hover,
            cursor: CursorStyle::Pointer,
            on_click: toggle(index, 2),
            children: [
                Icon(MODES[mode].1, size: 14.0, color: lc.text_secondary),
                Text("Appearance", color: lc.text, size: 12.5, weight: Medium, no_wrap),
                Icon(IconKind::ChevronDown, size: 12.0, color: lc.text_muted),
            ],
        )
    );
    let top = bar(arena, &lt, vec![b, n, trigger]);
    vec![ui!(arena, t =>
        Column(
            w_full,
            children: [
                themed_preview(arena, &lt, top),
                if open {
                    Column(
                        absolute,
                        inset: (Some(50.0), Some(16.0), None, None),
                        w: 180.0,
                        p: 4.0,
                        rounded: lt.radius.md,
                        bg: lc.elevated,
                        border: (1.0, lc.border),
                        shadow_lg,
                        z_index: 40,
                        children: [
                            Row(
                                px: 10.0,
                                py: 4.0,
                                child: Text(
                                    "Theme",
                                    color: lc.text_muted,
                                    size: 11.0,
                                    weight: Medium,
                                ),
                            ),
                            for (i, (label, ic)) in MODES.iter().enumerate() {
                                let on = i == mode;
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    px: 10.0,
                                    py: 7.0,
                                    rounded: lt.radius.sm,
                                    bg: if on { lc.hover } else { lc.surface.with_alpha(0.0) },
                                    hover_bg: lc.hover,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(index, 1, i),
                                    children: [
                                        Row(
                                            items_center,
                                            gap: 8.0,
                                            children: [
                                                Icon(*ic, size: 14.0, color: lc.text_secondary),
                                                Text(*label, color: lc.text, size: 13.0, no_wrap),
                                            ],
                                        ),
                                        if on {
                                            Icon(IconKind::Check, size: 13.0, color: lc.accent)
                                        }
                                    ],
                                )
                            }
                        ],
                    )
                }
            ],
        )
    )]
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
        ui!(arena, t =>
            Container(
                absolute,
                inset: (Some(10.0 + drift(1.3) * 0.4), None, None, Some(40.0 + drift(0.0))),
                w: 200.0,
                h: 200.0,
                bg_gradient: Gradient::radial_stops(
                    [0.5, 0.5],
                    0.5,
                    &[c.accent.with_alpha(0.85), c.accent.with_alpha(0.0)],
                ),
            )
        ),
        ui!(arena, t =>
            Container(
                absolute,
                inset: (Some(60.0 + drift(0.7) * 0.5), None, None, Some(260.0 + drift(2.1))),
                w: 220.0,
                h: 220.0,
                bg_gradient: Gradient::radial_stops(
                    [0.5, 0.5],
                    0.5,
                    &[c.info.with_alpha(0.85), c.info.with_alpha(0.0)],
                ),
            )
        ),
        ui!(arena, t =>
            Container(
                absolute,
                inset: (Some(-20.0 + drift(3.2) * 0.4), None, None, Some(480.0 + drift(4.0))),
                w: 180.0,
                h: 180.0,
                bg_gradient: Gradient::radial_stops(
                    [0.5, 0.5],
                    0.5,
                    &[c.success.with_alpha(0.85), c.success.with_alpha(0.0)],
                ),
            )
        ),
        ui!(arena, t =>
            Container(
                absolute,
                inset: (Some(150.0 + drift(2.6) * 0.3), None, None, Some(150.0 + drift(5.1))),
                w: 170.0,
                h: 170.0,
                bg_gradient: Gradient::radial_stops(
                    [0.5, 0.5],
                    0.5,
                    &[c.warning.with_alpha(0.85), c.warning.with_alpha(0.0)],
                ),
            )
        ),
    ];
    let glass = ui!(arena, t =>
        Row(
            absolute,
            inset: (Some(14.0), Some(14.0), None, Some(14.0)),
            px: 14.0,
            py: 8.0,
            rounded: t.radius.full,
            liquid_glass: LiquidGlass::REGULAR,
            border: (1.0, WHITE.with_alpha(0.18)),
            child: Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    brand(arena, t, "Aurelia", IconKind::Sparkles),
                    nav(arena, t, index, links),
                    Button("Join beta", size: ControlSize::Sm, variant: ButtonVariant::Primary),
                ],
            ),
        )
    );
    let copy = ui!(arena, t =>
        Column(
            absolute,
            inset: (None, None, Some(28.0), Some(28.0)),
            gap: 6.0,
            children: [
                Text("Frosted, not flat", color: c.text, size: 24.0, weight: SemiBold),
                Text(
                    "The bar refracts whatever drifts behind it.",
                    color: c.text_secondary,
                    size: 13.0,
                ),
            ],
        )
    );

    let mut kids = blobs.to_vec();
    kids.push(copy);
    kids.push(glass);
    vec![ui!(arena, t => Column(w_full, h: 260.0, clip, bg: c.canvas, children: [..kids]))]
}

fn sticky_blur(arena: &mut UiArena, t: &EayTheme, index: usize, links: &[&str]) -> Vec<NodeId> {
    let c = &t.colors;
    let rk = key(index, 1);
    let ratio = arena.auto_ratio(rk, 0.0);
    let s = arena
        .animate_spring(key(index, 2), if ratio > 0.04 { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);
    let viewport = ui!(arena, t =>
        Column(
            w_full,
            h: 240.0,
            clip,
            children: [
                Column(
                    w_full,
                    pt: 72.0,
                    translate: (0.0, -ratio * 220.0),
                    children: [
                        // Page content scrolls underneath the bar.
                        page_stub(arena, t, 300.0),
                        page_stub(arena, t, 200.0),
                    ],
                ),
                Row(
                    absolute,
                    inset: (Some(0.0), Some(0.0), None, Some(0.0)),
                    px: 16.0,
                    py: 18.0 - 9.0 * s,
                    bg: c.surface.with_alpha(0.72 * s),
                    backdrop_blur: 16.0 * s,
                    border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border.with_alpha(s)),
                    z_index: 10,
                    child: Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            brand(arena, t, "Harbor", IconKind::Layers),
                            nav(arena, t, index, links),
                            Button(
                                "Sign up",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Primary,
                            ),
                        ],
                    ),
                ),
            ],
        )
    );
    let scrub = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            px: 16.0,
            py: 10.0,
            bg: c.surface,
            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
            children: [
                // Scrubber standing in for page scroll.
                Text("Scroll", color: c.text_muted, size: 11.5, weight: Medium),
                Row(
                    items_center,
                    grow: 1.0,
                    h: 16.0,
                    cursor: CursorStyle::Pointer,
                    on_drag: eayui_core::Action::from_id(auto_drag_action(rk)),
                    children: [
                        Container(
                            w: 0.0,
                            grow: ratio.max(0.001),
                            h: 4.0,
                            rounded: 2.0,
                            bg: c.accent,
                        ),
                        Container(grow: (1.0 - ratio).max(0.001)),
                    ],
                ),
                Text(
                    if s > 0.5 { "Frosted" } else { "Transparent" },
                    color: c.text_secondary,
                    size: 11.5,
                ),
            ],
        )
    );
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

    let b = brand(arena, &lt, "Ember", IconKind::Flame);
    let n = nav(arena, &lt, index, links);
    let right = ui!(arena, &lt =>
        Row(
            items_center,
            gap: 8.0,
            children: [
                icon_btn(arena, &lt, IconKind::Search, None),
                Row(
                    w: 44.0,
                    h: 24.0,
                    shrink_0,
                    rounded: 99.0,
                    bg: if dark { lc.accent } else { lc.elevated },
                    border: (1.0, lc.border),
                    cursor: CursorStyle::Pointer,
                    on_click: toggle(index, 1),
                    child: Row(
                        absolute,
                        inset: (Some(2.0), None, None, Some(x)),
                        items_center,
                        justify_center,
                        w: 20.0,
                        h: 20.0,
                        rounded: 99.0,
                        bg: lc.surface,
                        shadow_md,
                        child: Icon(
                            if dark { IconKind::Moon } else { IconKind::Sun },
                            size: 11.0,
                            color: if dark { lc.text } else { lc.warning },
                        ),
                    ),
                ),
            ],
        )
    );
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
    vec![ui!(arena, t =>
        Column(
            w_full,
            min_h: 280.0,
            bg_linear_3: (
                160.0,
                Rgba::rgba8(18, 52, 86, 255),
                Rgba::rgba8(40, 96, 120, 255),
                Rgba::rgba8(214, 120, 72, 255),
            ),
            children: [
                Row(
                    w_full,
                    px: 20.0,
                    py: 14.0,
                    child: Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text("Solstice", color: WHITE, size: 15.0, weight: SemiBold, no_wrap),
                            Row(
                                items_center,
                                gap: 2.0,
                                children: [
                                    for (i, l) in links.iter().enumerate() {
                                        let on = i == active;
                                        let lbl = if on {
                                            ui!(arena, t =>
                                                Text(*l, color: WHITE, size: 13.0, weight: Medium)
                                            )
                                        } else {
                                            ui!(arena, t =>
                                                Text(*l, color: WHITE.with_alpha(0.7), size: 13.0)
                                            )
                                        };
                                        Row(
                                            px: 10.0,
                                            py: 6.0,
                                            rounded: t.radius.sm,
                                            hover_bg: WHITE.with_alpha(0.12),
                                            cursor: CursorStyle::Pointer,
                                            on_click: set(index, 0, i),
                                            child: text_no_wrap(arena, lbl),
                                        )
                                    }
                                ],
                            ),
                            Row(
                                px: 14.0,
                                py: 7.0,
                                rounded: t.radius.full,
                                bg: WHITE,
                                cursor: CursorStyle::Pointer,
                                child: Text(
                                    "Reserve",
                                    color: Rgba::rgba8(20, 24, 40, 255),
                                    size: 12.5,
                                    weight: Medium,
                                    no_wrap,
                                ),
                            ),
                        ],
                    ),
                ),
                Column(
                    w_full,
                    gap: 8.0,
                    px: 24.0,
                    pt: 60.0,
                    pb: 36.0,
                    children: [
                        Text("Evenings on the coast", color: WHITE, size: 28.0, weight: SemiBold),
                        Text(
                            "Twelve rooms, one long table, and the sea at the end of the garden.",
                            color: WHITE.with_alpha(0.78),
                            size: 13.5,
                        ),
                    ],
                ),
            ],
        )
    )]
}
