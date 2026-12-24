//! Scroll-down "Examples & Variants" for `BentoGrid`, `GlowCard`, `BorderBeam`
//! and `Countdown`.

use crate::DocsApp;
use crate::catalog::ComponentId;
use crate::previews::feature_tile;
use eayui_components::{
    AnimatedIcon, BentoGrid, BentoItem, BorderBeam, Countdown, DeviceFinish, DeviceKind,
    DeviceMockup, DeviceTilt, DockItem, GlassPanel, GlowCard, Icon, IconDock, IconKind, IconMotion,
    LiquidGlass, OrbitingCircles, PatternKind, PulseRings, WordRotate, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    pub(super) fn examples_effects(&self, arena: &mut UiArena, id: ComponentId) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        match id {
            ComponentId::BentoGrid => {
                let tile = |arena: &mut UiArena, label: &str| {
                    ui!(arena, t =>
                        Container(
                            w_full,
                            h_full,
                            p: t.space.sm,
                            bg: c.elevated,
                            rounded: t.radius.md,
                            child: feature_tile(arena, t, IconKind::Grid, label, "Fixed 3 columns."),
                        )
                    )
                };
                let items = vec![
                    BentoItem::new(tile(arena, "Wide")).span(2).height(110.0),
                    BentoItem::new(tile(arena, "Tall")).height(230.0),
                    BentoItem::new(tile(arena, "Full row")).span(3).height(90.0),
                ];
                let ex = ui!(arena, t =>
                    Container(
                        w_full,
                        max_w: 520.0,
                        child: BentoGrid(3, gap: 8.0, items: items),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Fixed column count",
                    "Pass a plain `usize` when the grid should not react to breakpoints; mixed tile heights stretch each row to its tallest tile.",
                    ex,
                )]
            }
            ComponentId::GlowCard => {
                let body = feature_tile(
                    arena,
                    t,
                    IconKind::Heart,
                    "Success glow",
                    "Any colour works.",
                );
                let ex = ui!(arena, t =>
                    Container(
                        w: 260.0,
                        child: GlowCard(0x0E_FF10, body, color: c.success, size: 0.9),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Custom colour & larger glow",
                    "`.color(theme.colors.success).size(0.9)` widens the spotlight.",
                    ex,
                )]
            }
            ComponentId::BorderBeam => {
                let body = feature_tile(arena, t, IconKind::Flame, "Hot path", "Warm, fast beam.");
                let ex = ui!(arena, t =>
                    Container(
                        w: 280.0,
                        child: BorderBeam(
                            body,
                            width: 2.0,
                            period_secs: 2.0,
                            colors: (c.warning, c.danger),
                        ),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Faster, warmer beam",
                    "Two-second orbit with `warning` → `danger` colours and a 2px stroke.",
                    ex,
                )]
            }
            ComponentId::Countdown => {
                let ex = ui!(arena, t =>
                    Countdown(
                        0x0C_0E,
                        2 * 3_600 + 5 * 60 + 9,
                        show_days: false,
                        labels: false,
                        size: 20.0,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Compact, no days or labels",
                    "`.show_days(false).labels(false).size(20.0)` for inline timers.",
                    ex,
                )]
            }
            ComponentId::IconDock => {
                let ex = ui!(arena, t =>
                    IconDock(
                        0x0D0D,
                        [
                            DockItem::new(IconKind::Mail, "Mail", eayui_core::Action::from_id(0)),
                            DockItem::new(
                                IconKind::Calendar,
                                "Calendar",
                                eayui_core::Action::from_id(0),
                            )
                            .active(true),
                            DockItem::new(IconKind::Music, "Music", eayui_core::Action::from_id(0)),
                        ],
                        sizes: (32.0, 52.0),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Smaller dock",
                    "`.sizes(32.0, 52.0)` for compact toolbars; the magnified height is reserved so the page never jumps.",
                    ex,
                )]
            }
            ComponentId::OrbitingCircles => {
                let dot = |arena: &mut UiArena| {
                    ui!(arena, t =>
                        Container(w: 10.0, h: 10.0, rounded: 5.0, bg: c.accent)
                    )
                };
                let dots: Vec<NodeId> = (0..6).map(|_| dot(arena)).collect();
                let ex = ui!(arena, t =>
                    OrbitingCircles(
                        Container(w: 20.0, h: 20.0, rounded: 10.0, bg: c.text),
                        orbit: (48.0, 6.0, dots),
                        item_size: 14.0,
                        show_paths: false,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Loader-style, no paths",
                    "Six dots on one fast ring with `.show_paths(false)`.",
                    ex,
                )]
            }
            ComponentId::PulseRings => {
                let ex = ui!(arena, t =>
                    PulseRings(
                        Container(w: 12.0, h: 12.0, rounded: 6.0, bg: c.on_accent),
                        size: 28.0,
                        rings: 2,
                        period_secs: 1.6,
                        color: c.danger,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Recording indicator",
                    "A small `danger` beacon with two quick rings.",
                    ex,
                )]
            }
            ComponentId::WordRotate => {
                let ex = ui!(arena, t =>
                    WordRotate(
                        0x0E0E,
                        ["fast", "native", "tiny"],
                        interval_secs: 1.2,
                        size: 18.0,
                        color: c.success,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Inline, faster, custom colour",
                    "`.interval_secs(1.2).size(18.0).color(theme.colors.success)`.",
                    ex,
                )]
            }
            ComponentId::AnimatedIcon => {
                let hover = ui!(arena, t =>
                    Row(
                        gap: 24.0,
                        children: [
                            for (key, kind, motion) in [
                                (1, IconKind::Settings, IconMotion::Spin),
                                (2, IconKind::BellRing, IconMotion::Wiggle),
                                (3, IconKind::Heart, IconMotion::Beat),
                                (4, IconKind::ArrowDown, IconMotion::Bounce),
                            ]
                            .into_iter() {
                                AnimatedIcon(
                                    kind,
                                    size: 24.0,
                                    motion: motion,
                                    on_hover: 0xD0C5_0000 + key,
                                )
                            }
                        ],
                    )
                );
                let styled = Icon::filled(IconKind::Heart).size(32.0).color(c.danger);
                let styled = AnimatedIcon::from_icon(styled, 32.0)
                    .motion(IconMotion::Beat)
                    .period(1.4)
                    .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "Animate on hover",
                        "`.on_hover(key)` rests until the pointer is over the icon.",
                        hover,
                    ),
                    self.example_frame(
                        arena,
                        "Styled icon",
                        "`AnimatedIcon::from_icon(Icon::filled(..).color(..), 32.0)` keeps fill, duotone and gradients.",
                        styled,
                    ),
                ]
            }
            ComponentId::GlassPanel => {
                let tinted = |arena: &mut UiArena, label: &str, mat: LiquidGlass| {
                    ui!(arena, t =>
                        GlassPanel(
                            Text(label, color: c.text, size: 14.0, weight: SemiBold),
                            material: mat,
                            radius: 18.0,
                        )
                    )
                };
                let ex = ui!(arena, t =>
                    Container(
                        w: 520.0,
                        h: 200.0,
                        rounded: 16.0,
                        clip,
                        children: [
                            crate::previews::glass_backdrop(arena, t),
                            Row(
                                absolute,
                                inset_all: 0.0,
                                items_center,
                                justify_center,
                                gap: 120.0,
                                children: [
                                    tinted(arena, "Thick", LiquidGlass::THICK),
                                    tinted(
                                        arena,
                                        "Tinted",
                                        LiquidGlass::REGULAR.tinted(c.accent.with_alpha(0.35)),
                                    ),
                                ],
                            ),
                        ],
                    )
                );
                let showcase = crate::previews::glass_showcase(arena, t);
                let btn_stage = ui!(arena, t =>
                    Container(
                        w: 420.0,
                        h: 140.0,
                        rounded: 16.0,
                        clip,
                        children: [
                            crate::previews::glass_backdrop(arena, t),
                            Row(
                                absolute,
                                inset_all: 0.0,
                                items_center,
                                justify_center,
                                child: eayui_components::Button::new("Glass button").decoration(
                                    eayui_core::BoxDecoration::new()
                                        .liquid_glass(LiquidGlass::CLEAR)
                                        .border_radius(eayui_core::BorderRadius::all(22.0)),
                                ),
                            ),
                        ],
                    )
                );
                let mut frames = vec![
                    self.example_frame(
                        arena,
                        "Presets",
                        "Regular panel, clear capsule and a drifting `LENS` over a busy backdrop.",
                        showcase,
                    ),
                    self.example_frame(
                        arena,
                        "On any component",
                        "`Button::new(..).decoration(BoxDecoration::new().liquid_glass(LiquidGlass::CLEAR))`. Works on every component with `.decoration` and on any `NodeId` via `.decorate(arena, ..)`; the component's own fill is dropped so the glass shows.",
                        btn_stage,
                    ),
                    self.example_frame(
                    arena,
                    "Thick and tinted",
                    "`LiquidGlass::THICK` blurs more; `.tinted(color)` colours the glass while keeping it lit.",
                    ex,
                ),
                ];
                frames.extend(self.examples_glass_controls(arena));
                frames
            }
            ComponentId::PatternBackground => {
                let grid =
                    crate::previews::pattern_stage(arena, t, PatternKind::Grid, 0x9A77_1000, 240.0);
                let plus =
                    crate::previews::pattern_stage(arena, t, PatternKind::Plus, 0x9A77_2000, 240.0);
                vec![
                    self.example_frame(
                        arena,
                        "Grid",
                        "`.kind(PatternKind::Grid)` draws hairlines; crossings near the pointer light up.",
                        grid,
                    ),
                    self.example_frame(
                        arena,
                        "Plus marks",
                        "`.kind(PatternKind::Plus)` for a drafting-board look.",
                        plus,
                    ),
                ]
            }
            ComponentId::DeviceMockup => {
                let duo = ui!(arena, t =>
                    Row(
                        wrap,
                        justify_center,
                        items_center,
                        gap: 20.0,
                        children: [
                            DeviceMockup(
                                DeviceKind::Iphone,
                                Column(
                                    p: 12.0,
                                    child: feature_tile(
                                        arena,
                                        t,
                                        IconKind::Smartphone,
                                        "iPhone · Desert Gold",
                                        "Dynamic Island + AngleRight 3D extrusion.",
                                    ),
                                ),
                                id: 0xDE41_E001,
                                finish: DeviceFinish::DesertGold,
                                tilt: DeviceTilt::AngleRight,
                                scale: 0.62,
                            ),
                            DeviceMockup(
                                DeviceKind::Android,
                                Column(
                                    p: 12.0,
                                    child: feature_tile(
                                        arena,
                                        t,
                                        IconKind::Smartphone,
                                        "Android · Space Black",
                                        "Punch-hole lens + AngleLeft 3D depth.",
                                    ),
                                ),
                                id: 0xDE41_E002,
                                finish: DeviceFinish::SpaceBlack,
                                tilt: DeviceTilt::AngleLeft,
                                scale: 0.62,
                            ),
                        ],
                    )
                );
                let laptop = ui!(arena, t =>
                    DeviceMockup(
                        DeviceKind::Laptop,
                        Column(
                            p: 16.0,
                            child: feature_tile(
                                arena,
                                t,
                                IconKind::Laptop,
                                "Laptop · Silver",
                                "Camera notch, recessed hinge cylinder, keyboard deck & thumb-scoop lip.",
                            ),
                        ),
                        id: 0xDE41_E003,
                        finish: DeviceFinish::Silver,
                        tilt: DeviceTilt::Interactive3d,
                        scale: 0.76,
                    )
                );

                let watches = [
                    (DeviceKind::Watch, 0xF0674F, "Coral strap"),
                    (DeviceKind::RoundWatch, 0x5F7A4C, "Moss strap"),
                ]
                .map(|(kind, band, name)| {
                    ui!(arena, t =>
                        DeviceMockup(
                            kind,
                            Column(
                                h_full,
                                items_center,
                                justify_center,
                                children: [
                                    Text("10:09", color: c.text, size: 52.0, weight: SemiBold),
                                    Text(name, color: c.text_muted, size: 15.0),
                                ],
                            ),
                            id: 0xDE41_E004 + u64::from(band),
                            screen_width: 190.0,
                            band: Rgba::hex(band),
                            scale: 0.8,
                        )
                    )
                });
                let watches = ui!(arena, t => Row(wrap, justify_center, children: [..watches]));

                vec![
                    self.example_frame(
                        arena,
                        "iPhone vs Android (3D Hero Angles)",
                        "Pair `DeviceTilt::AngleRight` and `DeviceTilt::AngleLeft` for symmetric product launches.",
                        duo,
                    ),
                    self.example_frame(
                        arena,
                        "Sculpted 3D Laptop",
                        "Full display lid, camera notch, metallic hinge spine, keyboard well, and front aluminum lip.",
                        laptop,
                    ),
                    self.example_frame(
                        arena,
                        "Watches",
                        "`.screen_width(190.0)` lays the face out at the size of a real watch, `.band(..)` colours the strap.",
                        watches,
                    ),
                ]
            }
            _ => Vec::new(),
        }
    }
}
