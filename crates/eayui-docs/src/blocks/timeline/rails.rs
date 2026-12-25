//! Subgroup 1: Rails and connectors (14 distinct timeline rail styles, `indices 100..=113`).

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Status, StatusKind, ui,
};
use eayui_core::{CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena, auto_set_action};

#[path = "rails_connector.rs"]
mod connector;
use connector::build_connector;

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

    let gap = match index {
        100 | 101 | 110 => 2.0,
        _ => 0.0,
    };

    let body = ui!(arena, t =>
        Column(
            w_full,
            gap: 12.0,
            p: 16.0,
            children: [
                Row(
                    wrap,
                    w_full,
                    items_center,
                    justify_between,
                    gap: 8.0,
                    children: [
                        Row(
                            wrap,
                            gap: 4.0,
                            p: 3.0,
                            rounded: t.radius.md,
                            bg: c.elevated,
                            border: (1.0, c.border),
                            children: [
                                // Interactive step / highlight bar at top so every rail variant is live & playable.
                                for (i, ev) in EVENTS.iter().enumerate() {
                                    Button(
                                        format!("{} · {}", i + 1, ev.tag),
                                        size: ControlSize::Sm,
                                        variant: if i == active {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        on_click: eayui_core::Action::from_id(auto_set_action(
                                            sel_key, i as u16,
                                        )),
                                    )
                                }
                            ],
                        ),
                        Badge(entry.short_name, tone: BadgeTone::Accent),
                    ],
                ),
                Column(
                    w_full,
                    gap: gap,
                    p: 16.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [
                        for (i, ev) in EVENTS.iter().enumerate() {
                            let is_last = i + 1 == EVENTS.len();
                            let is_done = i <= active;
                            let is_cur = i == active;
                            render_rail_row(
                                arena, t, index, i, *ev, is_last, is_done, is_cur, sel_key,
                            )
                        }
                    ],
                ),
            ],
        )
    );

    app.block_card(arena, index, entry.slug, entry.title, body, max_w, order)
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
        return ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                px: 12.0,
                py: 9.0,
                rounded: t.radius.md,
                bg: if is_cur { c.elevated } else { Rgba::rgba8(0, 0, 0, 0) },
                border: (
                    1.0,
                    if is_cur {
                        c.accent.with_alpha(0.4)
                    } else {
                        c.border.with_alpha(0.5)
                    },
                ),
                hover_bg: c.elevated,
                cursor: CursorStyle::Pointer,
                on_click: eayui_core::Action::from_id(auto_set_action(sel_key, idx as u16)),
                children: [
                    Row(
                        items_center,
                        gap: 10.0,
                        children: [
                            Container(
                                w: 8.0,
                                h: 8.0,
                                rounded: 99.0,
                                bg: if is_cur {
                                    c.accent
                                } else if is_done {
                                    c.success
                                } else {
                                    c.border_strong
                                },
                            ),
                            Text(ev.title, color: c.text, size: 12.5, weight: SemiBold),
                            Badge(ev.tag, tone: ev.tone),
                        ],
                    ),
                    Text(ev.time, color: c.text_muted, size: 11.0, family: Mono),
                ],
            )
        );
    }
    let connector = if is_last {
        None
    } else {
        Some(build_connector(arena, t, variant, rail_col, is_done))
    };
    let rail_col_w = match variant {
        106 | 109 => 32.0,
        111 => 26.0,
        _ => 22.0,
    };

    // Content column tailored to density & variant.
    let pad_b = match variant {
        100 | 101 => 10.0,
        _ => 18.0,
    };
    let show_desc = variant != 100 || is_cur;

    ui!(arena, t =>
        Row(
            w_full,
            items_stretch,
            gap: 10.0,
            children: [
                // Left Aligned (107) puts a dedicated timestamp gutter to the left of the rail.
                if variant == 107 {
                    Container(
                        w: 54.0,
                        pt: 4.0,
                        shrink_0,
                        child: Text(
                            ev.time,
                            color: if is_cur { c.accent } else { c.text_muted },
                            size: 11.5,
                            family: Mono,
                        ),
                    )
                }
                Column(
                    w: rail_col_w,
                    items_center,
                    shrink_0,
                    children: [
                        build_marker(arena, t, variant, idx, ev, is_done, is_cur),
                        if let Some(conn) = connector {
                            conn
                        }
                    ],
                ),
                Column(
                    grow: 1.0,
                    min_w: 0.0,
                    gap: 4.0,
                    px: 10.0,
                    pt: 2.0,
                    pb: pad_b,
                    rounded: t.radius.md,
                    bg: if is_cur { c.elevated.with_alpha(0.65) } else { Rgba::rgba8(0, 0, 0, 0) },
                    hover_bg: c.elevated.with_alpha(0.45),
                    cursor: CursorStyle::Pointer,
                    on_click: eayui_core::Action::from_id(auto_set_action(sel_key, idx as u16)),
                    children: [
                        Row(
                            wrap,
                            w_full,
                            items_center,
                            justify_between,
                            gap: 8.0,
                            children: [
                                Row(
                                    wrap,
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Text(
                                            ev.title,
                                            color: c.text,
                                            size: if variant == 100 { 12.5 } else { 13.5 },
                                            weight: SemiBold,
                                        ),
                                        if variant == 111 {
                                            Status(ev.tag, ev.status)
                                        } else if variant != 108 {
                                            Badge(ev.tag, tone: ev.tone)
                                        }
                                    ],
                                ),
                                if variant == 107 {
                                    Container()
                                } else {
                                    Text(ev.time, color: c.text_muted, size: 11.0, family: Mono)
                                }
                            ],
                        ),
                        if show_desc {
                            Text(ev.desc, color: c.text_muted, size: 12.0)
                        }
                        if is_cur && variant == 101 {
                            Row(
                                gap: 6.0,
                                pt: 2.0,
                                children: [
                                    Badge("Active focus", tone: BadgeTone::Accent),
                                    Text(
                                        "Click any milestone to focus",
                                        color: c.text_secondary,
                                        size: 11.0,
                                        weight: Medium,
                                    ),
                                ],
                            )
                        }
                    ],
                ),
            ],
        )
    )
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
        106 => ui!(arena, t =>
            Row(
                w: 28.0,
                h: 28.0,
                items_center,
                justify_center,
                rounded: 99.0,
                bg: if is_cur { c.accent } else if is_done { c.elevated } else { c.canvas },
                border: (1.5, if is_done { c.accent } else { c.border_strong }),
                child: Icon(
                    ev.icon,
                    size: 13.0,
                    color: if is_cur {
                        c.on_accent
                    } else if is_done {
                        c.accent
                    } else {
                        c.text_muted
                    },
                ),
            )
        ),
        // Numbered Steps (109)
        109 => ui!(arena, t =>
            Row(
                w: 26.0,
                h: 26.0,
                items_center,
                justify_center,
                rounded: 99.0,
                bg: if is_cur {
                    c.accent
                } else if is_done {
                    c.accent.with_alpha(0.18)
                } else {
                    c.elevated
                },
                border: (1.5, if is_done { c.accent } else { c.border_strong }),
                child: Text(
                    format!("{}", idx + 1),
                    color: if is_cur {
                        c.on_accent
                    } else if is_done {
                        c.accent
                    } else {
                        c.text_muted
                    },
                    size: 11.5,
                    weight: SemiBold,
                ),
            )
        ),
        // Status Indicators (111): halo ring around semantic color core
        111 => {
            let dot_col = match ev.status {
                StatusKind::Online => c.success,
                StatusKind::Building => c.warning,
                StatusKind::Degraded => c.danger,
                StatusKind::Offline => c.text_muted,
            };
            ui!(arena, t =>
                Row(
                    w: 20.0,
                    h: 20.0,
                    items_center,
                    justify_center,
                    rounded: 99.0,
                    bg: dot_col.with_alpha(0.20),
                    child: Container(w: 9.0, h: 9.0, rounded: 99.0, bg: dot_col),
                )
            )
        }
        // Thick Rail (112): wide pill marker matching 5px rail
        112 => ui!(arena, t =>
            Container(
                w: 15.0,
                h: 15.0,
                rounded: 99.0,
                bg: if is_cur { c.accent } else if is_done { c.surface } else { c.canvas },
                border: (3.0, if is_done { c.accent } else { c.border_strong }),
            )
        ),
        // Minimal Line (108) or Compact (100)
        100 | 108 => ui!(arena, t =>
            Container(
                w: 8.0,
                h: 8.0,
                mt: 6.0,
                rounded: 99.0,
                bg: if is_cur {
                    c.accent
                } else if is_done {
                    c.text_secondary
                } else {
                    c.border_strong
                },
            )
        ),
        // Default crisp ring dot
        _ => ui!(arena, t =>
            Container(
                w: 12.0,
                h: 12.0,
                mt: 4.0,
                rounded: 99.0,
                bg: if is_cur {
                    c.accent
                } else if is_done {
                    c.accent.with_alpha(0.25)
                } else {
                    c.canvas
                },
                border: (2.0, if is_done { c.accent } else { c.border_strong }),
            )
        ),
    }
}
