//! Live preview stages for `BentoGrid`, `GlowCard`, `BorderBeam` and `Countdown`.

/// Placeholder action for legacy demo rows that have no handler.
const NO_ACTION: eayui_core::Action = eayui_core::Action::from_id(0);
use crate::catalog::ComponentId;
use eayui_components::{
    AnimatedIcon, Badge, BadgeTone, BentoGrid, BentoItem, BorderBeam, Button, ButtonVariant,
    ControlSize, Countdown, DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt, DockItem,
    GlassPanel, GlowCard, Icon, IconDock, IconKind, IconMotion, LiquidGlass, OrbitingCircles,
    PatternBackground, PatternKind, ProgressBar, PulseRings, Status, StatusKind, WordRotate, ui,
};
use eayui_core::{EayTheme, NodeId, Responsive, UiArena, auto_set_action};

/// Small icon + title + caption block used inside the effect demos.
pub(crate) fn feature_tile(
    arena: &mut UiArena,
    theme: &EayTheme,
    icon: IconKind,
    title: &str,
    body: &str,
) -> NodeId {
    let c = &theme.colors;
    ui!(arena, theme =>
        Column(
            gap: theme.space.xs,
            children: [
                Icon(icon, size: 18.0, color: c.accent),
                Text(title, color: c.text, size: theme.type_scale.label, weight: SemiBold),
                Text(body, color: c.text_muted, size: theme.type_scale.small),
            ],
        )
    )
}

/// Builds the live preview for the 4 effect components, `None` for any other id.
pub(crate) fn build_effects_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    let node = match id {
        ComponentId::BentoGrid => {
            let tiles = [
                (
                    IconKind::Zap,
                    "GPU-first",
                    "Every tile is SDF on wgpu.",
                    2,
                    150.0,
                ),
                (IconKind::Globe, "Web + native", "One codebase.", 1, 150.0),
                (IconKind::Code, "Pure Rust", "No webview.", 1, 150.0),
                (
                    IconKind::LayoutDashboard,
                    "Breakpoints",
                    "4 → 2 → 1 columns.",
                    1,
                    120.0,
                ),
                (
                    IconKind::Sparkles,
                    "Motion",
                    "Springs, FLIP, stagger.",
                    3,
                    120.0,
                ),
            ];
            let items: Vec<BentoItem> = tiles
                .into_iter()
                .map(|(icon, title, body, span, h)| {
                    let card = ui!(arena, theme =>
                        Column(
                            w_full,
                            h_full,
                            p: theme.space.md,
                            bg: theme.colors.surface,
                            border: (1.0, theme.colors.border),
                            rounded: theme.radius.lg,
                            child: feature_tile(arena, theme, icon, title, body),
                        )
                    );
                    BentoItem::new(card).span(span).height(h)
                })
                .collect();
            ui!(arena, theme =>
                Container(
                    w_full,
                    max_w: 640.0,
                    child: BentoGrid(Responsive::new(1).md(2).lg(4), items: items),
                )
            )
        }
        ComponentId::GlowCard => ui!(arena, theme =>
            Row(
                wrap,
                gap: theme.space.md,
                children: [
                    for (i, (icon, title, body)) in [
                        (
                            IconKind::Sparkles,
                            "Hover me",
                            "The glow tracks your pointer.",
                        ),
                        (
                            IconKind::Zap,
                            "Instant",
                            "Redraws only while the pointer moves.",
                        ),
                    ]
                    .into_iter()
                    .enumerate() {
                        let inner = feature_tile(arena, theme, icon, title, body);
                        Container(
                            w: 240.0,
                            child: GlowCard(0x0E_FF00 + i as u64, inner),
                        )
                    }
                ],
            )
        ),
        ComponentId::BorderBeam => ui!(arena, theme =>
            Container(
                w: 320.0,
                child: BorderBeam(
                    Column(
                        gap: theme.space.sm,
                        children: [
                            Badge("New", tone: BadgeTone::Accent),
                            Text(
                                "eayui Pro",
                                color: theme.colors.text,
                                size: theme.type_scale.heading,
                                weight: SemiBold,
                            ),
                            Text(
                                "A conic gradient rotates behind a 1.5px gap to draw the beam.",
                                color: theme.colors.text_muted,
                                size: theme.type_scale.small,
                            ),
                        ],
                    ),
                ),
            )
        ),
        ComponentId::Countdown => {
            // shortcut: the demo ticks off the arena clock at full frame rate; a real
            // app passes its own remaining seconds and redraws once per second.
            arena.wants_continuous_frame = true;
            let remaining = (3.0 * 86_400.0 + 4_321.0 - arena.elapsed_secs).max(0.0) as u64;
            ui!(arena, theme => Countdown(0x0C_0D, remaining))
        }
        ComponentId::IconDock => ui!(arena, theme =>
            IconDock(
                0x0D0C,
                [
                    DockItem::new(IconKind::Home, "Home", NO_ACTION).active(true),
                    DockItem::new(IconKind::Search, "Search", NO_ACTION),
                    DockItem::new(IconKind::Code, "Editor", NO_ACTION).active(true),
                    DockItem::new(IconKind::Terminal, "Terminal", NO_ACTION),
                    DockItem::new(IconKind::Image, "Photos", NO_ACTION),
                    DockItem::new(IconKind::Settings, "Settings", NO_ACTION),
                ],
            )
        ),
        ComponentId::OrbitingCircles => {
            let c = &theme.colors;
            let chip = |arena: &mut UiArena, icon: IconKind| {
                ui!(arena, theme =>
                    Row(
                        w: 32.0,
                        h: 32.0,
                        items_center,
                        justify_center,
                        rounded: 16.0,
                        bg: c.elevated,
                        border: (1.0, c.border),
                        child: Icon(icon, size: 15.0, color: c.text),
                    )
                )
            };
            let center = chip(arena, IconKind::Zap);
            let inner: Vec<NodeId> = [IconKind::Code, IconKind::Globe, IconKind::Layers]
                .into_iter()
                .map(|k| chip(arena, k))
                .collect();
            let outer: Vec<NodeId> = [
                IconKind::Monitor,
                IconKind::Laptop,
                IconKind::Image,
                IconKind::Terminal,
                IconKind::Palette,
            ]
            .into_iter()
            .map(|k| chip(arena, k))
            .collect();
            ui!(arena, theme =>
                OrbitingCircles(center, orbit: (56.0, 12.0, inner), orbit: (104.0, 22.0, outer))
            )
        }
        ComponentId::PulseRings => ui!(arena, theme =>
            PulseRings(
                Icon(IconKind::RadioTower, size: 20.0, color: theme.colors.on_accent),
            )
        ),
        ComponentId::WordRotate => {
            let c = &theme.colors;
            ui!(arena, theme =>
                Row(
                    items_center,
                    gap: 10.0,
                    h: 48.0,
                    clip,
                    children: [
                        Text("Build UIs for", color: c.text, size: 28.0, weight: SemiBold),
                        WordRotate(0x0E0D, ["web", "desktop", "mobile", "kiosks"], size: 28.0),
                    ],
                )
            )
        }
        ComponentId::AnimatedIcon => {
            let c = &theme.colors;
            let motions = [
                (IconKind::Settings, IconMotion::Spin, "Spin"),
                (IconKind::BellRing, IconMotion::Wiggle, "Wiggle"),
                (IconKind::Heart, IconMotion::Beat, "Beat"),
                (IconKind::Download, IconMotion::Bounce, "Bounce"),
                (IconKind::Bell, IconMotion::Pulse, "Pulse"),
                (IconKind::RefreshCw, IconMotion::Fade, "Fade"),
            ];
            ui!(arena, theme =>
                Row(
                    wrap,
                    justify_center,
                    gap: 12.0,
                    children: [
                        for (kind, motion, label) in motions.into_iter() {
                            Column(
                                items_center,
                                gap: 10.0,
                                w: 72.0,
                                children: [
                                    AnimatedIcon(
                                        kind,
                                        size: 28.0,
                                        motion: motion,
                                        period: if motion == IconMotion::Wiggle {
                                            1.6
                                        } else {
                                            1.0
                                        },
                                    ),
                                    Text(label, color: c.text_muted, size: 12.0),
                                ],
                            )
                        }
                    ],
                )
            )
        }
        ComponentId::GlassPanel => super::glass_playground::glass_playground(arena, theme),
        ComponentId::PatternBackground => {
            pattern_stage(arena, theme, PatternKind::Dots, 0x9A77_0000, 320.0)
        }
        ComponentId::DeviceMockup => device_mockup_preview(arena, theme),
        _ => return None,
    };
    Some(node)
}

/// A full-width box filled with a [`PatternBackground`] and a centred caption.
/// Width comes from last frame's tracked bounds (720 on the first frame).
pub(crate) fn pattern_stage(
    arena: &mut UiArena,
    theme: &EayTheme,
    kind: PatternKind,
    key: u64,
    h: f32,
) -> NodeId {
    let c = &theme.colors;
    let w = arena.tracked_bounds(key).map_or(720.0, |r| r.width);
    ui!(arena, theme =>
        Container(
            w_full,
            h: h,
            items_center,
            justify_center,
            clip,
            track_bounds: key,
            children: [
                PatternBackground(
                    w,
                    h,
                    kind: kind,
                    gap: if kind == PatternKind::Dots { 22.0 } else { 28.0 },
                    size: if kind == PatternKind::Dots { 1.4 } else { 1.0 },
                    focus: (0.5, 0.5),
                    interactive: key ^ 1,
                ),
                Container(
                    z_index: 1,
                    child: Text(
                        "Move your pointer over the pattern",
                        color: c.text,
                        size: 15.0,
                        weight: SemiBold,
                    ),
                ),
            ],
        )
    )
}

/// Backdrop for the glass demos: soft colour light for the glass to tint,
/// and fine rings and type for its edge to bend.
pub(crate) fn glass_backdrop(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let [blue, _, warm, violet, rose] = c.chart;
    // Glows: (colour, strength, diameter, top, right, bottom, left).
    let glows = [
        (violet, 0.70, 420.0, Some(-190.0), None, None, Some(-110.0)),
        (blue, 0.75, 480.0, None, Some(-150.0), Some(-260.0), None),
        (rose, 0.45, 240.0, Some(-90.0), Some(40.0), None, None),
        (warm, 0.30, 200.0, None, None, Some(-110.0), Some(60.0)),
    ];
    // Concentric hairline rings, nested so each centres the next.
    let mut rings = None;
    for (i, d) in [96.0_f32, 176.0, 256.0, 336.0, 416.0, 496.0]
        .into_iter()
        .enumerate()
    {
        let line = c.text.with_alpha(0.16 - 0.02 * i as f32);
        rings = Some(ui!(arena, theme =>
            Row(
                items_center,
                justify_center,
                w: d,
                h: d,
                shrink_0,
                rounded: d * 0.5,
                border: (1.0, line),
                children: [
                    if let Some(inner) = rings {
                        inner
                    }
                ],
            )
        ));
    }
    let word = ui!(arena, theme => Text("eayui", color: c.text, size: 54.0, weight: SemiBold));
    let caption = ui!(arena, theme =>
        Text("L I Q U I D   G L A S S", color: c.text.with_alpha(0.55), size: 10.0, family: Mono)
    );
    ui!(arena, theme =>
        Container(
            absolute,
            inset_all: 0.0,
            clip,
            bg_gradient: eayui_core::Gradient::linear(
                155.0,
                c.canvas.lerp(violet, 0.10),
                c.canvas.lerp(blue, 0.16),
            ),
            children: [
                for (col, strength, d, top, right, bottom, left) in glows {
                    // Eased falloff that reaches zero at the rim, so no disc edge shows.
                    let fade = [1.0, 0.62, 0.26, 0.07, 0.0].map(|k| col.with_alpha(strength * k));
                    let glow = eayui_core::Gradient::radial_stops([0.5, 0.5], 0.5, &fade);
                    Container(
                        absolute,
                        inset: (top, right, bottom, left),
                        w: d,
                        h: d,
                        rounded: d * 0.5,
                        bg_gradient: glow,
                    )
                }
                if let Some(r) = rings {
                    Row(
                        absolute,
                        inset_all: 0.0,
                        items_center,
                        justify_center,
                        child: r,
                    )
                }
                Column(
                    absolute,
                    inset_all: 0.0,
                    items_center,
                    justify_center,
                    gap: 2.0,
                    children: [word, caption],
                ),
            ],
        )
    )
}

/// Regular panel, clear capsule and a drifting lens over a busy backdrop.
pub(crate) fn glass_showcase(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    // A drifting lens shows the refraction moving over the backdrop.
    let phase = if arena.reduced_motion {
        0.0
    } else {
        arena.loop_phase(9.0)
    };
    let dx = 120.0 * (std::f32::consts::TAU * phase).sin();
    ui!(arena, theme =>
        Container(
            w: 560.0,
            h: 280.0,
            rounded: 20.0,
            clip,
            children: [
                glass_backdrop(arena, theme),
                Container(
                    absolute,
                    inset: (Some(36.0), None, None, Some(28.0)),
                    w: 230.0,
                    child: GlassPanel(
                        Column(
                            gap: 4.0,
                            children: [
                                Text("Regular", color: c.text, size: 16.0, weight: SemiBold),
                                Text(
                                    "Bends the rings at its edge.",
                                    color: c.text_muted,
                                    size: 12.0,
                                ),
                            ],
                        ),
                    ),
                ),
                Row(
                    absolute,
                    inset: (Some(44.0), Some(28.0), None, None),
                    w: 190.0,
                    h: 52.0,
                    rounded: 26.0,
                    liquid_glass: LiquidGlass::CLEAR,
                    items_center,
                    justify_center,
                    child: Text("Clear capsule", color: c.text, size: 14.0, weight: SemiBold),
                ),
                Container(
                    absolute,
                    inset: (None, None, Some(34.0), Some(236.0)),
                    w: 88.0,
                    h: 88.0,
                    rounded: 44.0,
                    translate: (dx, 0.0),
                    liquid_glass: LiquidGlass::LENS,
                ),
            ],
        )
    )
}

/// Interactive `/docs/components/device-mockup` preview with live form-factor & finish toggles.
fn device_mockup_preview(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    const KIND_KEY: u64 = 0xDE41_0001;
    const FINISH_KEY: u64 = 0xDE41_0002;
    let c = &theme.colors;
    let kind_idx = arena.auto_int(KIND_KEY, 0, 0, 9) as usize;
    let fin_idx = arena.auto_int(FINISH_KEY, 0, 0, 3) as usize;
    let kinds = DeviceKind::ALL;
    let finishes = [
        DeviceFinish::Titanium,
        DeviceFinish::SpaceBlack,
        DeviceFinish::Silver,
        DeviceFinish::DesertGold,
    ];
    let kind = kinds[kind_idx];
    let finish = finishes[fin_idx];

    // Width of the page inside, and the size of the device.
    let (page, scale) = match kind {
        DeviceKind::Iphone | DeviceKind::Android => (300.0, 0.78),
        DeviceKind::Tablet => (560.0, 0.82),
        DeviceKind::Foldable => (480.0, 0.84),
        DeviceKind::Laptop | DeviceKind::Monitor => (640.0, 0.84),
        DeviceKind::Tv => (640.0, 0.74),
        DeviceKind::Watch | DeviceKind::RoundWatch => (250.0, 1.0),
        DeviceKind::Handheld => (440.0, 0.78),
    };

    ui!(arena, theme =>
        Column(
            w_full,
            items_center,
            gap: 16.0,
            children: [
                Row(
                    wrap,
                    justify_center,
                    gap: 8.0,
                    children: [
                        Row(
                            wrap,
                            justify_center,
                            gap: 4.0,
                            p: 3.0,
                            rounded: theme.radius.md,
                            bg: c.elevated,
                            border: (1.0, c.border),
                            children: [
                                for (i, k) in kinds.iter().enumerate() {
                                    Button(
                                        k.label(),
                                        size: ControlSize::Sm,
                                        variant: if i == kind_idx {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        on_click: eayui_core::Action::from_id(auto_set_action(
                                            KIND_KEY, i as u16,
                                        )),
                                    )
                                }
                            ],
                        ),
                        Row(
                            gap: 4.0,
                            p: 3.0,
                            rounded: theme.radius.md,
                            bg: c.elevated,
                            border: (1.0, c.border),
                            children: [
                                for (i, f) in finishes.iter().enumerate() {
                                    Button(
                                        f.label(),
                                        size: ControlSize::Sm,
                                        variant: if i == fin_idx {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        on_click: eayui_core::Action::from_id(auto_set_action(
                                            FINISH_KEY, i as u16,
                                        )),
                                    )
                                }
                            ],
                        ),
                    ],
                ),
                DeviceMockup(
                    kind,
                    Column(
                        w_full,
                        h_full,
                        p: 14.0,
                        gap: 10.0,
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                children: [
                                    Badge(kind.label(), tone: BadgeTone::Accent),
                                    Status("120Hz GPU", StatusKind::Online),
                                ],
                            ),
                            Text("eayui 3D Hardware", color: c.text, size: 15.0, weight: SemiBold),
                            Text(
                                "Move your pointer over the device to tilt the extruded 3D chassis and slide the glass reflection.",
                                color: c.text_muted,
                                size: 11.0,
                            ),
                            Column(
                                w_full,
                                p: 10.0,
                                gap: 6.0,
                                rounded: 10.0,
                                bg: c.surface,
                                border: (1.0, c.border),
                                children: [
                                    Text(
                                        "Frame Budget · 1.4ms",
                                        color: c.text,
                                        size: 12.0,
                                        weight: SemiBold,
                                    ),
                                    ProgressBar(160.0, 0.84),
                                ],
                            ),
                        ],
                    ),
                    id: 0xDE41_CAFE,
                    finish: finish,
                    screen_width: page,
                    tilt: DeviceTilt::Interactive3d,
                    scale: scale,
                ),
            ],
        )
    )
}
