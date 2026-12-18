//! Subgroup 1: Rails and connectors (14 distinct timeline rail styles, `indices 100..=113`).

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Status, StatusKind,
};
use eayui_core::{
    CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena, auto_set_action, div, text, text_medium,
    text_mono, text_semibold,
};

#[derive(Clone, Copy)]
struct RailEvent {
    time: &'static str,
    title: &'static str,
    desc: &'static str,
    tag: &'static str,
    icon: IconKind,
    tone: BadgeTone,
    status: StatusKind,
}

const EVENTS: [RailEvent; 4] = [
    RailEvent {
        time: "09:15",
        title: "Design tokens published",
        desc: "Shipped monochrome surface scale and spring motion defaults to v0.52.",
        tag: "Design",
        icon: IconKind::Palette,
        tone: BadgeTone::Accent,
        status: StatusKind::Online,
    },
    RailEvent {
        time: "11:40",
        title: "GPU SDF pipeline verified",
        desc: "Zero-DOM rounded rect and gradient instancing passed 120Hz frame budget.",
        tag: "Engine",
        icon: IconKind::Cpu,
        tone: BadgeTone::Info,
        status: StatusKind::Online,
    },
    RailEvent {
        time: "14:20",
        title: "Canary rollout at 25%",
        desc: "Monitoring p99 frame time across WebGPU and WebGL2 fallbacks.",
        tag: "Rollout",
        icon: IconKind::Activity,
        tone: BadgeTone::Warning,
        status: StatusKind::Building,
    },
    RailEvent {
        time: "16:05",
        title: "Global release promoted",
        desc: "WASM bundle cached at edge with automated visual regression sign-off.",
        tag: "Release",
        icon: IconKind::Rocket,
        tone: BadgeTone::Success,
        status: StatusKind::Online,
    },
];

/// Renders any of the 14 Rails & Connectors Timeline blocks (`100..=113`).
pub(super) fn render_rail_block(
    app: &DocsApp,
    arena: &mut UiArena,
    index: usize,
    max_w: f32,
    order: usize,
) -> NodeId {
    let entry = super::find_entry(index);
    let t = &app.theme;
    let c = &t.colors;
    let sel_key = 0x711E_0100u64 + index as u64;
    let active = arena.auto_int(sel_key, 1, 0, 3) as usize;

    // Interactive step / highlight bar at top so every rail variant is live & playable.
    let step_btns: Vec<NodeId> = EVENTS
        .iter()
        .enumerate()
        .map(|(i, ev)| {
            Button::new(format!("{} · {}", i + 1, ev.tag))
                .size(ControlSize::Sm)
                .variant(if i == active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(auto_set_action(sel_key, i as u16))
                .build(arena, t)
        })
        .collect();

    let header = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .children([
            div()
                .row()
                .wrap()
                .gap(4.0)
                .p(3.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(step_btns)
                .build(arena),
            Badge::new(entry.short_name)
                .tone(BadgeTone::Accent)
                .build(arena, t),
        ])
        .build(arena);

    let rows: Vec<NodeId> = EVENTS
        .iter()
        .enumerate()
        .map(|(i, ev)| {
            let is_last = i + 1 == EVENTS.len();
            let is_done = i <= active;
            let is_cur = i == active;
            render_rail_row(arena, t, index, i, *ev, is_last, is_done, is_cur, sel_key)
        })
        .collect();

    let gap = match index {
        100 | 101 | 110 => 2.0,
        _ => 0.0,
    };
    let list = div()
        .col()
        .w_full()
        .gap(gap)
        .p(16.0)
        .rounded(t.radius.lg)
        .bg(c.surface)
        .border(1.0, c.border)
        .children(rows)
        .build(arena);

    let body = div()
        .col()
        .w_full()
        .gap(12.0)
        .p(16.0)
        .children([header, list])
        .build(arena);

    app.block_card(
        arena,
        index,
        entry.slug,
        entry.title,
        entry.summary,
        body,
        max_w,
        order,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_rail_row(
    arena: &mut UiArena,
    t: &EayTheme,
    variant: usize,
    idx: usize,
    ev: RailEvent,
    is_last: bool,
    is_done: bool,
    is_cur: bool,
    sel_key: u64,
) -> NodeId {
    let c = &t.colors;
    let rail_col = if is_done { c.accent } else { c.border_strong };

    // Single-line compact strip (110) has its own ultra-flat horizontal layout.
    if variant == 110 {
        let dot = div()
            .w(8.0)
            .h(8.0)
            .rounded(99.0)
            .bg(if is_cur { c.accent } else if is_done { c.success } else { c.border_strong })
            .build(arena);
        let row_left = div()
            .row()
            .items_center()
            .gap(10.0)
            .children([
                dot,
                text_semibold(arena, ev.title, c.text, 12.5),
                Badge::new(ev.tag).tone(ev.tone).build(arena, t),
            ])
            .build(arena);
        return div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(9.0)
            .rounded(t.radius.md)
            .bg(if is_cur { c.elevated } else { Rgba::rgba8(0, 0, 0, 0) })
            .border(1.0, if is_cur { c.accent.with_alpha(0.4) } else { c.border.with_alpha(0.5) })
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Pointer)
            .on_click(auto_set_action(sel_key, idx as u16))
            .children([row_left, text_mono(arena, ev.time, c.text_muted, 11.0)])
            .build(arena);
    }

    let marker = build_marker(arena, t, variant, idx, ev, is_done, is_cur);
    let connector = if is_last {
        None
    } else {
        Some(build_connector(arena, t, variant, rail_col, is_done))
    };

    let mut rail_kids = vec![marker];
    if let Some(conn) = connector {
        rail_kids.push(conn);
    }
    let rail_col_w = match variant {
        106 | 109 => 32.0,
        111 => 26.0,
        _ => 22.0,
    };
    let rail_track = div()
        .col()
        .w(rail_col_w)
        .items_center()
        .shrink_0()
        .children(rail_kids)
        .build(arena);

    // Content column tailored to density & variant.
    let pad_b = match variant {
        100 | 101 => 10.0,
        _ => 18.0,
    };
    let show_desc = variant != 100 || is_cur;
    let mut content_kids = Vec::with_capacity(3);
    let mut top_row_kids = vec![text_semibold(arena, ev.title, c.text, if variant == 100 { 12.5 } else { 13.5 })];
    if variant == 111 {
        top_row_kids.push(Status::new(ev.tag, ev.status).build(arena, t));
    } else if variant != 108 {
        top_row_kids.push(Badge::new(ev.tag).tone(ev.tone).build(arena, t));
    }
    let top_bar = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .children([
            div()
                .row()
                .wrap()
                .items_center()
                .gap(8.0)
                .children(top_row_kids)
                .build(arena),
            if variant == 107 {
                div().build(arena)
            } else {
                text_mono(arena, ev.time, c.text_muted, 11.0)
            },
        ])
        .build(arena);
    content_kids.push(top_bar);
    if show_desc {
        content_kids.push(text(arena, ev.desc, c.text_muted, 12.0));
    }
    if is_cur && variant == 101 {
        content_kids.push(
            div()
                .row()
                .gap(6.0)
                .pt(2.0)
                .children([
                    Badge::new("Active focus").tone(BadgeTone::Accent).build(arena, t),
                    text_medium(arena, "Click any milestone to focus", c.text_secondary, 11.0),
                ])
                .build(arena),
        );
    }

    let content = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .px(10.0)
        .pt(2.0)
        .pb(pad_b)
        .rounded(t.radius.md)
        .bg(if is_cur { c.elevated.with_alpha(0.65) } else { Rgba::rgba8(0, 0, 0, 0) })
        .hover_bg(c.elevated.with_alpha(0.45))
        .cursor(CursorStyle::Pointer)
        .on_click(auto_set_action(sel_key, idx as u16))
        .children(content_kids)
        .build(arena);

    let mut row_kids = Vec::with_capacity(3);
    // Left Aligned (107) puts a dedicated timestamp gutter to the left of the rail.
    if variant == 107 {
        row_kids.push(
            div()
                .w(54.0)
                .pt(4.0)
                .shrink_0()
                .child(text_mono(arena, ev.time, if is_cur { c.accent } else { c.text_muted }, 11.5))
                .build(arena),
        );
    }
    row_kids.push(rail_track);
    row_kids.push(content);

    div()
        .row()
        .w_full()
        .items_stretch()
        .gap(10.0)
        .children(row_kids)
        .build(arena)
}

fn build_marker(
    arena: &mut UiArena,
    t: &EayTheme,
    variant: usize,
    idx: usize,
    ev: RailEvent,
    is_done: bool,
    is_cur: bool,
) -> NodeId {
    let c = &t.colors;
    match variant {
        // Icon Markers (106)
        106 => div()
            .row()
            .w(28.0)
            .h(28.0)
            .items_center()
            .justify_center()
            .rounded(99.0)
            .bg(if is_cur { c.accent } else if is_done { c.elevated } else { c.canvas })
            .border(1.5, if is_done { c.accent } else { c.border_strong })
            .child(
                Icon::new(ev.icon)
                    .size(13.0)
                    .color(if is_cur { c.on_accent } else if is_done { c.accent } else { c.text_muted })
                    .build(arena, t),
            )
            .build(arena),
        // Numbered Steps (109)
        109 => div()
            .row()
            .w(26.0)
            .h(26.0)
            .items_center()
            .justify_center()
            .rounded(99.0)
            .bg(if is_cur { c.accent } else if is_done { c.accent.with_alpha(0.18) } else { c.elevated })
            .border(1.5, if is_done { c.accent } else { c.border_strong })
            .child(text_semibold(
                arena,
                format!("{}", idx + 1),
                if is_cur { c.on_accent } else if is_done { c.accent } else { c.text_muted },
                11.5,
            ))
            .build(arena),
        // Status Indicators (111): halo ring around semantic color core
        111 => {
            let dot_col = match ev.status {
                StatusKind::Online => c.success,
                StatusKind::Building => c.warning,
                StatusKind::Degraded => c.danger,
                StatusKind::Offline => c.text_muted,
            };
            div()
                .row()
                .w(20.0)
                .h(20.0)
                .items_center()
                .justify_center()
                .rounded(99.0)
                .bg(dot_col.with_alpha(0.20))
                .child(div().w(9.0).h(9.0).rounded(99.0).bg(dot_col).build(arena))
                .build(arena)
        }
        // Thick Rail (112): wide pill marker matching 5px rail
        112 => div()
            .w(15.0)
            .h(15.0)
            .rounded(99.0)
            .bg(if is_cur { c.accent } else if is_done { c.surface } else { c.canvas })
            .border(3.0, if is_done { c.accent } else { c.border_strong })
            .build(arena),
        // Minimal Line (108) or Compact (100)
        100 | 108 => div()
            .w(8.0)
            .h(8.0)
            .mt(6.0)
            .rounded(99.0)
            .bg(if is_cur { c.accent } else if is_done { c.text_secondary } else { c.border_strong })
            .build(arena),
        // Default crisp ring dot
        _ => div()
            .w(12.0)
            .h(12.0)
            .mt(4.0)
            .rounded(99.0)
            .bg(if is_cur { c.accent } else if is_done { c.accent.with_alpha(0.25) } else { c.canvas })
            .border(2.0, if is_done { c.accent } else { c.border_strong })
            .build(arena),
    }
}

fn build_connector(
    arena: &mut UiArena,
    t: &EayTheme,
    variant: usize,
    rail_col: Rgba,
    is_done: bool,
) -> NodeId {
    let c = &t.colors;
    match variant {
        // Dashed Line (102): vertical dash segments
        102 => {
            let segs: Vec<NodeId> = (0..5)
                .map(|_| div().w(2.0).h(5.0).rounded(1.0).bg(rail_col).build(arena))
                .collect();
            div()
                .col()
                .grow(1.0)
                .items_center()
                .justify_center()
                .gap(4.0)
                .py(4.0)
                .children(segs)
                .build(arena)
        }
        // Dotted Path (103) & Vertical Dots (113)
        103 | 113 => {
            let count = if variant == 113 { 4 } else { 6 };
            let sz = if variant == 113 { 4.5 } else { 3.0 };
            let dots: Vec<NodeId> = (0..count)
                .map(|_| div().w(sz).h(sz).rounded(99.0).bg(rail_col.with_alpha(0.85)).build(arena))
                .collect();
            div()
                .col()
                .grow(1.0)
                .items_center()
                .justify_center()
                .gap(if variant == 113 { 6.0 } else { 4.0 })
                .py(4.0)
                .children(dots)
                .build(arena)
        }
        // Double Line (104): twin parallel tracks
        104 => div()
            .row()
            .grow(1.0)
            .min_h(26.0)
            .gap(3.0)
            .py(3.0)
            .children([
                div().w(1.5).h_full().bg(rail_col).build(arena),
                div().w(1.5).h_full().bg(rail_col.with_alpha(0.45)).build(arena),
            ])
            .build(arena),
        // Gradient Connector (105)
        105 => div()
            .w(3.0)
            .grow(1.0)
            .min_h(28.0)
            .rounded(99.0)
            .bg_gradient(Gradient::linear_stops(
                180.0,
                &[c.accent, c.info, c.success],
            ))
            .build(arena),
        // Minimal Line (108): 1px hairline
        108 => div()
            .w(1.0)
            .grow(1.0)
            .min_h(24.0)
            .bg(if is_done { c.text_muted.with_alpha(0.5) } else { c.border })
            .build(arena),
        // Thick Rail (112): bold 5px spine
        112 => div()
            .w(5.0)
            .grow(1.0)
            .min_h(28.0)
            .rounded(99.0)
            .bg(if is_done { c.accent } else { c.border })
            .build(arena),
        // Standard crisp 2px rail
        _ => div()
            .w(2.0)
            .grow(1.0)
            .min_h(24.0)
            .bg(rail_col.with_alpha(if is_done { 0.85 } else { 0.45 }))
            .build(arena),
    }
}
