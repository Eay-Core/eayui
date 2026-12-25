//! Hero blocks `252..=255`: Video, Editorial, Gradient Mesh, Announcement.

use super::*;
use eayui_components::ui;

pub(super) fn video(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    const LEN: f32 = 84.0;
    let c = &t.colors;
    let playing = arena.auto_bool(key(index, 1), false);
    // Progress advances only while playing, so pause/resume continues from the same spot.
    let pos_k = key(index, 2);
    let last_k = key(index, 3);
    let pos = arena.auto_f32(pos_k, 0.0);
    let now = arena.elapsed_secs;
    let last = arena.auto_f32(last_k, now);
    let pos = if playing {
        (pos + (now - last).clamp(0.0, 0.25)) % LEN
    } else {
        pos
    };
    arena.set_auto_f32(pos_k, pos);
    arena.set_auto_f32(last_k, now);
    if playing {
        arena.wants_continuous_frame = true;
    }
    let ratio = pos / LEN;
    let fmt = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
    let watch = ui!(arena, t =>
        Button(
            if playing { "Pause tour" } else { "Watch the tour" },
            size: ControlSize::Sm,
            variant: ButtonVariant::Primary,
            on_click: toggle(index, 1),
        )
    );
    let kids = vec![
        eyebrow(arena, t, "84-second tour"),
        ui!(arena, t =>
            Text("See a launch go from draft to done", color: c.text, size: 28.0, weight: Bold)
        ),
        ui!(arena, t =>
            Text(
                "No sign-up, no sales call. Press play and watch a real team ship.",
                color: c.text_muted,
                size: 14.0,
            )
        ),
        watch,
    ];
    let left = copy_col(arena, kids, false);
    let right = ui!(arena, t =>
        Column(
            grow: 1.4,
            basis_0,
            min_w: 0.0,
            child: Column(
                w_full,
                h: if narrow { 200.0 } else { 260.0 },
                p: 14.0,
                rounded: t.radius.lg,
                bg_linear_3: (135.0, c.accent, c.info, Rgba::rgba8(20, 20, 30, 255)),
                shadow_lg,
                children: [
                    Row(
                        w_full,
                        grow: 1.0,
                        items_center,
                        justify_center,
                        child: Row(
                            items_center,
                            justify_center,
                            w: 62.0,
                            h: 62.0,
                            rounded: 99.0,
                            bg: Rgba::rgba8(255, 255, 255, 46),
                            border: (1.0, Rgba::rgba8(255, 255, 255, 90)),
                            cursor: CursorStyle::Pointer,
                            on_click: toggle(index, 1),
                            child: Icon(
                                if playing { IconKind::Pause } else { IconKind::Play },
                                size: 22.0,
                                color: Rgba::rgba8(255, 255, 255, 255),
                            ),
                        ),
                    ),
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            Text(
                                format!("{} / {}", fmt(pos), fmt(LEN)),
                                color: Rgba::rgba8(255, 255, 255, 220),
                                size: 10.5,
                                family: Mono,
                            ),
                            Row(
                                w_full,
                                children: [
                                    Row(
                                        w: 0.0,
                                        grow: ratio.max(0.001),
                                        child: Container(
                                            w_full,
                                            h: 3.0,
                                            bg: Rgba::rgba8(255, 255, 255, 230),
                                        ),
                                    ),
                                    Container(
                                        h: 3.0,
                                        grow: (1.0 - ratio).max(0.001),
                                        bg: Rgba::rgba8(255, 255, 255, 60),
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        )
    );
    let top = nav(arena, t, "Launchpad", IconKind::Rocket);
    vec![top, split(arena, narrow, left, right)]
}

pub(super) fn editorial(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    narrow: bool,
) -> Vec<NodeId> {
    let c = &t.colors;
    let copy = ui!(arena, t =>
        Column(
            w_full,
            gap: 10.0,
            px: if narrow { 20.0 } else { 40.0 },
            pt: 36.0,
            pb: 24.0,
            children: [
                Text(
                    "ISSUE 14 — THE QUIET SOFTWARE ISSUE",
                    color: c.text_muted,
                    size: 11.0,
                    family: Mono,
                ),
                Text(
                    "Tools that get out",
                    color: c.text,
                    size: if narrow { 34.0 } else { 52.0 },
                    weight: Bold,
                ),
                Text(
                    "of the way.",
                    color: c.accent,
                    size: if narrow { 34.0 } else { 52.0 },
                    weight: Bold,
                ),
                Text(
                    "Essays and interviews on building software people forget they are using.",
                    color: c.text_muted,
                    size: 14.0,
                ),
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Button(
                            "Read the issue",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                        ),
                        Button("Subscribe", size: ControlSize::Sm, variant: ButtonVariant::Ghost),
                    ],
                ),
            ],
        )
    );
    let label = ui!(arena, t =>
        Row(
            w_full,
            px: if narrow { 20.0 } else { 40.0 },
            child: Text("Read by teams at", color: c.text_muted, size: 11.5),
        )
    );
    let strip = ui!(arena, t =>
        Column(
            w_full,
            py: 18.0,
            child: Marquee(
                key(index, 1),
                |arena, t| {
                    let names = [
                        "Northbeam",
                        "Kettle & Co",
                        "Orrery",
                        "Halftone",
                        "Fernway",
                        "Pebble Labs",
                        "Corvid",
                    ];
                    let kids: Vec<NodeId> = names
                        .iter()
                        .map(|n| {
                            let l = ui!(arena, t =>
                                Text(
                                    *n,
                                    color: t.colors.text_secondary,
                                    size: 16.0,
                                    weight: SemiBold,
                                )
                            );
                            text_no_wrap(arena, l)
                        })
                        .collect();
                    ui!(arena, t => Row(items_center, gap: 36.0, children: [..kids]))
                },
                speed: 36.0,
            ),
        )
    );
    let top = nav(arena, t, "Margin", IconKind::Feather);
    vec![top, copy, label, strip]
}

pub(super) fn gradient_mesh(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const PALETTES: [(&str, [u8; 9]); 3] = [
        ("Dusk", [124, 92, 255, 255, 122, 162, 64, 196, 255]),
        ("Lagoon", [32, 201, 151, 56, 132, 255, 160, 236, 208]),
        ("Ember", [255, 138, 76, 240, 70, 110, 255, 201, 87]),
    ];
    let c = &t.colors;
    let p = pick(arena, index, 0, PALETTES.len(), 0);
    let v = PALETTES[p].1;
    let col = |i: usize, a: u8| Rgba::rgba8(v[i * 3], v[i * 3 + 1], v[i * 3 + 2], a);
    let blob = |arena: &mut UiArena, center: [f32; 2], col: Rgba| {
        ui!(arena, t =>
            Container(
                absolute,
                inset_all: 0.0,
                bg_gradient: Gradient::radial_stops(center, 0.62, &[col, col.with_alpha(0.0)]),
            )
        )
    };
    let mesh = ui!(arena, t =>
        Column(
            w_full,
            clip,
            children: [
                blob(arena, [0.2, 0.25], col(0, 150)),
                blob(arena, [0.82, 0.3], col(1, 130)),
                blob(arena, [0.5, 0.95], col(2, 140)),
                Column(
                    w_full,
                    items_center,
                    gap: 14.0,
                    px: 24.0,
                    py: 56.0,
                    children: [
                        eyebrow(arena, t, "Realtime by default"),
                        Text(
                            "Data that moves as fast as you do",
                            color: c.text,
                            size: 32.0,
                            weight: Bold,
                        ),
                        Text(
                            "Sync state across every client in under 50 ms. No sockets to babysit.",
                            color: c.text_muted,
                            size: 14.0,
                        ),
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Button(
                                    "Start building",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Primary,
                                ),
                                Button(
                                    "Read the docs",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Outline,
                                ),
                            ],
                        ),
                        Row(
                            p: 3.0,
                            rounded: t.radius.full,
                            bg: c.surface.with_alpha(0.6),
                            children: [
                                for (i, (name, _)) in PALETTES.iter().enumerate() {
                                    let on = i == p;
                                    Row(
                                        px: 10.0,
                                        py: 3.0,
                                        rounded: t.radius.full,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(index, 0, i),
                                        if on { bg: c.surface, border: (1.0, c.border) },
                                        child: Text(
                                            *name,
                                            color: if on { c.text } else { c.text_muted },
                                            size: 11.5,
                                            weight: Medium,
                                            no_wrap,
                                        ),
                                    )
                                }
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    let top = nav(arena, t, "Currents", IconKind::Activity);
    vec![top, mesh]
}

pub(super) fn announcement(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const NEWS: [(&str, &str); 3] = [
        ("v3.2", "Branch previews for every pull request"),
        ("New", "Audit log export to your warehouse"),
        ("Beta", "Edge functions in 30 regions"),
    ];
    let c = &t.colors;
    let cur = pick(arena, index, 0, NEWS.len(), 0);
    let hidden = arena.auto_bool(key(index, 1), false);
    let content = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 14.0,
            px: 24.0,
            py: 52.0,
            children: [
                if hidden {
                    Row(
                        cursor: CursorStyle::Pointer,
                        on_click: toggle(index, 1),
                        child: Text("Show what's new", color: c.accent, size: 12.0, weight: Medium),
                    )
                } else {
                    let (tag, msg) = NEWS[cur];
                    Row(
                        items_center,
                        gap: 10.0,
                        pl: 4.0,
                        pr: 6.0,
                        py: 4.0,
                        rounded: t.radius.full,
                        border: (1.0, c.border),
                        bg: c.surface,
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                cursor: CursorStyle::Pointer,
                                on_click: set(index, 0, (cur + 1) % NEWS.len()),
                                children: [
                                    Row(
                                        px: 7.0,
                                        py: 1.0,
                                        rounded: t.radius.full,
                                        bg: c.accent,
                                        child: Text(
                                            tag,
                                            color: c.on_accent,
                                            size: 10.5,
                                            weight: SemiBold,
                                        ),
                                    ),
                                    Text(msg, color: c.text_secondary, size: 12.0, no_wrap),
                                    Icon(IconKind::ArrowRight, size: 12.0, color: c.text_muted),
                                ],
                            ),
                            Row(
                                p: 3.0,
                                rounded: 99.0,
                                hover_bg: c.hover,
                                cursor: CursorStyle::Pointer,
                                on_click: toggle(index, 1),
                                child: Icon(IconKind::Close, size: 11.0, color: c.text_muted),
                            ),
                        ],
                    )
                }
                Text("Ship previews, not screenshots", color: c.text, size: 32.0, weight: Bold),
                Text(
                    "Every branch gets its own URL, data and logs — reviewed before it merges.",
                    color: c.text_muted,
                    size: 14.0,
                ),
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Button(
                            "Deploy a project",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                        ),
                        Button(
                            "Talk to us",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Outline,
                        ),
                    ],
                ),
                Text(
                    format!("{} / {} · click the chip for the next update", cur + 1, NEWS.len()),
                    color: c.text_muted,
                    size: 10.5,
                    family: Mono,
                ),
            ],
        )
    );
    let top = nav(arena, t, "Forkline", IconKind::Workflow);
    vec![top, content]
}
