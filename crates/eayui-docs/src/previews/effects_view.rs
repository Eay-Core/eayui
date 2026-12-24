//! Live preview stages for `BentoGrid`, `GlowCard`, `BorderBeam` and `Countdown`.

/// Placeholder action for legacy demo rows that have no handler.
const NO_ACTION: eayui_core::Action = eayui_core::Action::from_id(0);
use crate::catalog::ComponentId;
use eayui_components::{
    AnimatedIcon, Badge, BadgeTone, BentoGrid, BentoItem, BorderBeam, Button, ButtonVariant,
    ControlSize, Countdown, DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt, DockItem,
    GlassPanel, GlowCard, Icon, IconDock, IconKind, IconMotion, LiquidGlass, OrbitingCircles,
    PatternBackground, PatternKind, ProgressBar, PulseRings, Status, StatusKind, WordRotate,
};
use eayui_core::{
    EayTheme, NodeId, Responsive, UiArena, auto_set_action, div, text, text_semibold,
};

/// Small icon + title + caption block used inside the effect demos.
pub(crate) fn feature_tile(
    arena: &mut UiArena,
    theme: &EayTheme,
    icon: IconKind,
    title: &str,
    body: &str,
) -> NodeId {
    let c = &theme.colors;
    div()
        .col()
        .gap(theme.space.xs)
        .children([
            Icon::new(icon)
                .size(18.0)
                .color(c.accent)
                .build(arena, theme),
            text_semibold(arena, title, c.text, theme.type_scale.label),
            text(arena, body, c.text_muted, theme.type_scale.small),
        ])
        .build(arena)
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
                    let inner = feature_tile(arena, theme, icon, title, body);
                    let card = div()
                        .col()
                        .w_full()
                        .h_full()
                        .p(theme.space.md)
                        .bg(theme.colors.surface)
                        .border(1.0, theme.colors.border)
                        .rounded(theme.radius.lg)
                        .child(inner)
                        .build(arena);
                    BentoItem::new(card).span(span).height(h)
                })
                .collect();
            div()
                .w_full()
                .max_w(640.0)
                .child(
                    BentoGrid::new(Responsive::new(1).md(2).lg(4))
                        .items(items)
                        .build(arena, theme),
                )
                .build(arena)
        }
        ComponentId::GlowCard => {
            let cards: Vec<NodeId> = [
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
            .enumerate()
            .map(|(i, (icon, title, body))| {
                let inner = feature_tile(arena, theme, icon, title, body);
                let card = GlowCard::new(0x0E_FF00 + i as u64, inner).build(arena, theme);
                div().w(240.0).child(card).build(arena)
            })
            .collect();
            div()
                .row()
                .wrap()
                .gap(theme.space.md)
                .children(cards)
                .build(arena)
        }
        ComponentId::BorderBeam => {
            let inner = div()
                .col()
                .gap(theme.space.sm)
                .children([
                    Badge::new("New")
                        .tone(BadgeTone::Accent)
                        .build(arena, theme),
                    text_semibold(
                        arena,
                        "eayui Pro",
                        theme.colors.text,
                        theme.type_scale.heading,
                    ),
                    text(
                        arena,
                        "A conic gradient rotates behind a 1.5px gap to draw the beam.",
                        theme.colors.text_muted,
                        theme.type_scale.small,
                    ),
                ])
                .build(arena);
            div()
                .w(320.0)
                .child(BorderBeam::new(inner).build(arena, theme))
                .build(arena)
        }
        ComponentId::Countdown => {
            // shortcut: the demo ticks off the arena clock at full frame rate; a real
            // app passes its own remaining seconds and redraws once per second.
            arena.wants_continuous_frame = true;
            let remaining = (3.0 * 86_400.0 + 4_321.0 - arena.elapsed_secs).max(0.0) as u64;
            Countdown::new(0x0C_0D, remaining).build(arena, theme)
        }
        ComponentId::IconDock => IconDock::new(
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
        .build(arena, theme),
        ComponentId::OrbitingCircles => {
            let c = &theme.colors;
            let chip = |arena: &mut UiArena, icon: IconKind| {
                div()
                    .row()
                    .w(32.0)
                    .h(32.0)
                    .items_center()
                    .justify_center()
                    .rounded(16.0)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .child(Icon::new(icon).size(15.0).color(c.text).build(arena, theme))
                    .build(arena)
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
            OrbitingCircles::new(center)
                .orbit(56.0, 12.0, inner)
                .orbit(104.0, 22.0, outer)
                .build(arena, theme)
        }
        ComponentId::PulseRings => {
            let icon = Icon::new(IconKind::RadioTower)
                .size(20.0)
                .color(theme.colors.on_accent)
                .build(arena, theme);
            PulseRings::new(icon).build(arena, theme)
        }
        ComponentId::WordRotate => {
            let c = &theme.colors;
            let lead = text_semibold(arena, "Build UIs for", c.text, 28.0);
            let word = WordRotate::new(0x0E0D, ["web", "desktop", "mobile", "kiosks"])
                .size(28.0)
                .build(arena, theme);
            div()
                .row()
                .items_center()
                .gap(10.0)
                .h(48.0)
                .clip()
                .children([lead, word])
                .build(arena)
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
            let cells: Vec<NodeId> = motions
                .into_iter()
                .map(|(kind, motion, label)| {
                    let icon = AnimatedIcon::new(kind)
                        .size(28.0)
                        .motion(motion)
                        .period(if motion == IconMotion::Wiggle {
                            1.6
                        } else {
                            1.0
                        })
                        .build(arena, theme);
                    let lbl = text(arena, label, c.text_muted, 12.0);
                    div()
                        .col()
                        .items_center()
                        .gap(10.0)
                        .w(72.0)
                        .children([icon, lbl])
                        .build(arena)
                })
                .collect();
            div()
                .row()
                .wrap()
                .justify_center()
                .gap(12.0)
                .children(cells)
                .build(arena)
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
    let pattern = PatternBackground::new(w, h)
        .kind(kind)
        .gap(if kind == PatternKind::Dots {
            22.0
        } else {
            28.0
        })
        .size(if kind == PatternKind::Dots { 1.4 } else { 1.0 })
        .focus(0.5, 0.5)
        .interactive(key ^ 1)
        .build(arena, theme);
    let caption = text_semibold(arena, "Move your pointer over the pattern", c.text, 15.0);
    let caption = div().z_index(1).child(caption).build(arena);
    div()
        .w_full()
        .h(h)
        .items_center()
        .justify_center()
        .clip()
        .track_bounds(key)
        .children([pattern, caption])
        .build(arena)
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
    let mut kids = Vec::with_capacity(glows.len() + 2);
    for (col, strength, d, top, right, bottom, left) in glows {
        // Eased falloff that reaches zero at the rim, so no disc edge shows.
        let fade = [1.0, 0.62, 0.26, 0.07, 0.0].map(|k| col.with_alpha(strength * k));
        let glow = eayui_core::Gradient::radial_stops([0.5, 0.5], 0.5, &fade);
        kids.push(
            div()
                .absolute()
                .inset(top, right, bottom, left)
                .w(d)
                .h(d)
                .rounded(d * 0.5)
                .bg_gradient(glow)
                .build(arena),
        );
    }
    // Concentric hairline rings, nested so each centres the next.
    let mut rings = None;
    for (i, d) in [96.0_f32, 176.0, 256.0, 336.0, 416.0, 496.0]
        .into_iter()
        .enumerate()
    {
        let line = c.text.with_alpha(0.16 - 0.02 * i as f32);
        let mut ring = div()
            .row()
            .items_center()
            .justify_center()
            .w(d)
            .h(d)
            .shrink_0()
            .rounded(d * 0.5)
            .border(1.0, line);
        if let Some(inner) = rings {
            ring = ring.child(inner);
        }
        rings = Some(ring.build(arena));
    }
    let centred = || {
        div()
            .absolute()
            .inset_all(0.0)
            .items_center()
            .justify_center()
    };
    kids.extend(rings.map(|r| centred().row().child(r).build(arena)));
    let word = text_semibold(arena, "eayui", c.text, 54.0);
    let caption = eayui_core::text_mono(
        arena,
        "L I Q U I D   G L A S S",
        c.text.with_alpha(0.55),
        10.0,
    );
    kids.push(
        centred()
            .col()
            .gap(2.0)
            .children([word, caption])
            .build(arena),
    );
    div()
        .absolute()
        .inset_all(0.0)
        .clip()
        .bg_gradient(eayui_core::Gradient::linear(
            155.0,
            c.canvas.lerp(violet, 0.10),
            c.canvas.lerp(blue, 0.16),
        ))
        .children(kids)
        .build(arena)
}

/// Regular panel, clear capsule and a drifting lens over a busy backdrop.
pub(crate) fn glass_showcase(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let backdrop = glass_backdrop(arena, theme);
    let title = text_semibold(arena, "Regular", c.text, 16.0);
    let body = text(arena, "Bends the rings at its edge.", c.text_muted, 12.0);
    let content = div().col().gap(4.0).children([title, body]).build(arena);
    let panel = GlassPanel::new(content).build(arena, theme);
    let panel = div()
        .absolute()
        .inset(Some(36.0), None, None, Some(28.0))
        .w(230.0)
        .child(panel)
        .build(arena);
    let pill_lbl = text_semibold(arena, "Clear capsule", c.text, 14.0);
    let pill = div()
        .absolute()
        .inset(Some(44.0), Some(28.0), None, None)
        .w(190.0)
        .h(52.0)
        .rounded(26.0)
        .liquid_glass(LiquidGlass::CLEAR)
        .row()
        .items_center()
        .justify_center()
        .child(pill_lbl)
        .build(arena);
    // A drifting lens shows the refraction moving over the backdrop.
    let phase = if arena.reduced_motion {
        0.0
    } else {
        arena.loop_phase(9.0)
    };
    let dx = 120.0 * (std::f32::consts::TAU * phase).sin();
    let lens = div()
        .absolute()
        .inset(None, None, Some(34.0), Some(236.0))
        .w(88.0)
        .h(88.0)
        .rounded(44.0)
        .translate(dx, 0.0)
        .liquid_glass(LiquidGlass::LENS)
        .build(arena);
    div()
        .w(560.0)
        .h(280.0)
        .rounded(20.0)
        .clip()
        .children([backdrop, panel, pill, lens])
        .build(arena)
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

    let kind_bar: Vec<NodeId> = kinds
        .iter()
        .enumerate()
        .map(|(i, k)| {
            Button::new(k.label())
                .size(ControlSize::Sm)
                .variant(if i == kind_idx {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    KIND_KEY, i as u16,
                )))
                .build(arena, theme)
        })
        .collect();
    let finish_bar: Vec<NodeId> = finishes
        .iter()
        .enumerate()
        .map(|(i, f)| {
            Button::new(f.label())
                .size(ControlSize::Sm)
                .variant(if i == fin_idx {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    FINISH_KEY, i as u16,
                )))
                .build(arena, theme)
        })
        .collect();

    let screen = div()
        .col()
        .w_full()
        .h_full()
        .p(14.0)
        .gap(10.0)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    Badge::new(kind.label())
                        .tone(BadgeTone::Accent)
                        .build(arena, theme),
                    Status::new("120Hz GPU", StatusKind::Online)
                        .build(arena, theme),
                ])
                .build(arena),
            text_semibold(arena, "eayui 3D Hardware", c.text, 15.0),
            text(
                arena,
                "Move your pointer over the device to tilt the extruded 3D chassis and slide the glass reflection.",
                c.text_muted,
                11.0,
            ),
            div()
                .col()
                .w_full()
                .p(10.0)
                .gap(6.0)
                .rounded(10.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    text_semibold(arena, "Frame Budget · 1.4ms", c.text, 12.0),
                    ProgressBar::new(160.0, 0.84).build(arena, theme),
                ])
                .build(arena),
        ])
        .build(arena);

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
    let device = DeviceMockup::new(kind, screen)
        .id(0xDE41_CAFE)
        .finish(finish)
        .screen_width(page)
        .tilt(DeviceTilt::Interactive3d)
        .scale(scale)
        .build(arena, theme);

    let controls = div()
        .row()
        .wrap()
        .justify_center()
        .gap(8.0)
        .children([
            div()
                .row()
                .wrap()
                .justify_center()
                .gap(4.0)
                .p(3.0)
                .rounded(theme.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(kind_bar)
                .build(arena),
            div()
                .row()
                .gap(4.0)
                .p(3.0)
                .rounded(theme.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(finish_bar)
                .build(arena),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .items_center()
        .gap(16.0)
        .children([controls, device])
        .build(arena)
}
