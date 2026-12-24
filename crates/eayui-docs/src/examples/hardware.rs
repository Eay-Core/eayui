//! Scroll-down "Examples & Variants" for `HardwareKnob` and `HardwareSwitch`.

use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::{
    DeviceFinish, DeviceTilt, HardwareKnob, HardwareStyle, HardwareSwitch, KnobKind, KnobScale,
    SwitchKind, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

const FINISHES: [DeviceFinish; 4] = [
    DeviceFinish::Titanium,
    DeviceFinish::SpaceBlack,
    DeviceFinish::Silver,
    DeviceFinish::DesertGold,
];

/// A paint and the lamp that goes with it.
fn paint(body: u32, glow: u32) -> HardwareStyle {
    HardwareStyle {
        body: Some(Rgba::hex(body)),
        glow: Some(Rgba::hex(glow)),
        ..Default::default()
    }
}

impl DocsApp {
    pub(super) fn examples_hardware(&self, arena: &mut UiArena, id: ComponentId) -> Vec<NodeId> {
        let t = &self.theme;
        let row = |arena: &mut UiArena, kids: Vec<NodeId>| {
            ui!(arena, t =>
                Row(
                    w_full,
                    wrap,
                    items_center,
                    justify_center,
                    gap: 36.0,
                    children: [..kids],
                )
            )
        };
        match id {
            ComponentId::HardwareKnob => {
                let selectors = ui!(arena, t =>
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: 28.0,
                        children: [
                            HardwareKnob(
                                1.0,
                                range: (0.0, 3.0),
                                steps: 3,
                                sweep: 180.0,
                                kind: KnobKind::Pointer,
                                marks: ["Off", "Low", "Mid", "High"],
                                label: "Fan",
                            ),
                            HardwareKnob(
                                6.0,
                                range: (0.0, 10.0),
                                steps: 10,
                                kind: KnobKind::Skirted,
                                marks: ["0", "2", "4", "6", "8", "10"],
                                label: "Volume",
                            ),
                            HardwareKnob(
                                21.5,
                                range: (16.0, 26.0),
                                steps: 20,
                                kind: KnobKind::Halo,
                                precision: 1,
                                unit: "°",
                                marks: ["16", "26"],
                                label: "Heating",
                            ),
                        ],
                    )
                );
                let lamps = ui!(arena, t =>
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: 28.0,
                        children: [
                            HardwareKnob(
                                60.0,
                                steps: 15,
                                scale: KnobScale::Lamps,
                                finish: DeviceFinish::SpaceBlack,
                                style: HardwareStyle {
                                    glow: Some(Rgba::hex(0x4FD1FF)),
                                    ..Default::default()
                                },
                                label: "Send",
                                unit: "%",
                                readout: true,
                            ),
                            HardwareKnob(
                                40.0,
                                steps: 15,
                                scale: KnobScale::Lamps,
                                kind: KnobKind::Soft,
                                style: paint(0xC9452F, 0xFFE08A),
                                label: "Drive",
                                unit: "%",
                                readout: true,
                            ),
                            HardwareKnob(
                                25.0,
                                scale: KnobScale::None,
                                kind: KnobKind::Soft,
                                slide: true,
                                style: paint(0x2F6B57, 0xB8F5C8),
                                label: "Drag up",
                                unit: "%",
                                readout: true,
                            ),
                        ],
                    )
                );
                let metals = FINISHES.map(|finish| {
                    ui!(arena, t =>
                        HardwareKnob(
                            50.0,
                            finish: finish,
                            scale: KnobScale::None,
                            label: finish.label(),
                        )
                    )
                });
                let heights = [0.4, 1.0, 1.8].map(|height| {
                    ui!(arena, t =>
                        HardwareKnob(
                            30.0,
                            kind: KnobKind::Soft,
                            height: height,
                            tilt: DeviceTilt::AngleRight,
                            scale: KnobScale::None,
                            label: format!("height {height}"),
                        )
                    )
                });
                let (metals, heights) = (row(arena, metals.into()), row(arena, heights.into()));
                vec![
                    self.example_frame(
                        arena,
                        "Selectors",
                        "`.steps(3)` clicks from end to end in three steps, `.marks([..])` names them and `.sweep(180.0)` sets how far it turns.",
                        selectors,
                    ),
                    self.example_frame(
                        arena,
                        "Lamps and paint",
                        "`KnobScale::Lamps` lights up to the value. `HardwareStyle` paints the body and sets the lamp. The last one turns by dragging up.",
                        lamps,
                    ),
                    self.example_frame(
                        arena,
                        "Metals",
                        "The four finishes of `DeviceMockup`, so a knob can match a device.",
                        metals,
                    ),
                    self.example_frame(
                        arena,
                        "Height",
                        "`.height(..)` from a flat dial to a tall one, seen from one side with `.tilt(..)`.",
                        heights,
                    ),
                ]
            }
            ComponentId::HardwareSwitch => {
                let words = ui!(arena, t =>
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: 44.0,
                        children: [
                            HardwareSwitch(
                                "Master arm",
                                false,
                                kind: SwitchKind::Lever,
                                marks: ("ARM", "SAFE"),
                                style: HardwareStyle {
                                    glow: Some(Rgba::hex(0xFF4B3A)),
                                    ..Default::default()
                                },
                            ),
                            HardwareSwitch(
                                "Hold",
                                true,
                                kind: SwitchKind::Slide,
                                marks: ("HOLD", "PLAY"),
                            ),
                            HardwareSwitch(
                                "Kitchen",
                                true,
                                kind: SwitchKind::Breaker,
                                marks: ("16 A", "0"),
                            ),
                        ],
                    )
                );
                let paints = [
                    ("Stop", SwitchKind::Push, paint(0xC2352B, 0xFFB4A8)),
                    ("Pump", SwitchKind::Rocker, paint(0x9E1F1A, 0xFF5A46)),
                    ("Fog", SwitchKind::Rocker, paint(0x1F5F3A, 0x6BFF9E)),
                    ("Porch", SwitchKind::Wall, paint(0xE9DFC8, 0xFFB340)),
                ]
                .map(|(name, kind, style)| {
                    ui!(arena, t => HardwareSwitch(name, true, kind: kind, style: style))
                });
                let metals = FINISHES.map(|finish| {
                    ui!(arena, t =>
                        HardwareSwitch(
                            finish.label(),
                            true,
                            kind: SwitchKind::Push,
                            finish: finish,
                        )
                    )
                });
                let feel = [("Soft", 0.0), ("Normal", 0.5), ("Stiff", 1.0)].map(|(name, how)| {
                    ui!(arena, t =>
                        HardwareSwitch(name, false, kind: SwitchKind::Lever, stiffness: how)
                    )
                });
                let paints = row(arena, paints.into());
                let (metals, feel) = (row(arena, metals.into()), row(arena, feel.into()));
                vec![
                    self.example_frame(
                        arena,
                        "Words",
                        "`.marks(\"ARM\", \"SAFE\")` prints a word at each side.",
                        words,
                    ),
                    self.example_frame(
                        arena,
                        "Paint and lamps",
                        "`HardwareStyle { body, glow, .. }` colours the part you press and the light in it.",
                        paints,
                    ),
                    self.example_frame(
                        arena,
                        "Metals",
                        "`.finish(..)` changes the ring, nut or plate.",
                        metals,
                    ),
                    self.example_frame(
                        arena,
                        "Feel",
                        "`.stiffness(..)` sets how hard the lever snaps over.",
                        feel,
                    ),
                ]
            }
            _ => Vec::new(),
        }
    }
}
