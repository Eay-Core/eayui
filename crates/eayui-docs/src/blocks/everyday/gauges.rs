//! A boiler room: two controls, three needles, and a word when something is wrong.

use super::*;
use eayui_components::{HardwareFader, HardwareStyle, HardwareSwitch, SwitchKind, VuMeter, ui};
use eayui_core::{Spring, auto_drag_action};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            410,
            "monitoring-gauges",
            "Boiler Room",
            "Boiler Room with Needles",
        ),
        (BlockCategory::Monitoring, "Gauges"),
        "Heat, pressure and water on dials that move like the real thing.",
        "Turn the burner up and the heat follows slowly, then the pressure. Open the valve or start the pump to bring a needle back, and the line on top says what to do.",
        &["vu-meter", "hardware-fader", "hardware-switch", "badge"],
    ),
    boiler,
)];

/// What the needles say about the room, worst first.
fn verdict(pressure: f32, water: f32) -> (BadgeTone, &'static str, &'static str) {
    if pressure > 0.8 {
        (
            BadgeTone::Danger,
            "Too much pressure",
            "Open the valve or turn the burner down.",
        )
    } else if water < 0.3 {
        (
            BadgeTone::Warning,
            "Water is low",
            "Start the pump before it gets too hot.",
        )
    } else {
        (
            BadgeTone::Success,
            "All is well",
            "Nothing to do. Have a coffee.",
        )
    }
}

fn boiler(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let burner = arena.auto_ratio(key(cx.i, 0), 0.5);
    let valve = flag(arena, cx.i, 1, false);
    let pump = flag(arena, cx.i, 2, false);
    // Heat is slow, and everything else follows the heat.
    let slow = Spring::new(5.0, 4.6);
    let heat = arena.animate_spring_with(key(cx.i, 3), 0.12 + 0.8 * burner, slow);
    let push = heat * 1.12 - if valve { 0.42 } else { 0.0 };
    let pressure = arena.animate_spring_with(key(cx.i, 4), push.clamp(0.02, 1.0), slow);
    let fill = 0.78 - heat * 0.62 + if pump { 0.3 } else { 0.0 };
    let water = arena.animate_spring_with(key(cx.i, 5), fill.clamp(0.02, 1.0), slow);
    let (tone, word, todo) = verdict(pressure, water);

    let room = cx.w - if cx.narrow() { 34.0 } else { 58.0 };
    let size = if cx.narrow() {
        room.min(250.0)
    } else {
        ((room - 40.0) / 3.0).min(280.0)
    };
    let dials = [
        ("°C", heat, ["20", "40", "60", "80", "100", "120"]),
        ("bar", pressure, ["0", "2", "4", "6", "8", "10"]),
        ("% water", water, ["0", "20", "40", "60", "80", "100"]),
    ];
    let dials: Vec<_> = dials
        .into_iter()
        .map(|(unit, level, marks)| {
            ui!(arena, t => VuMeter(level, size: size, marks: marks, label: unit))
        })
        .collect();

    let flame = HardwareStyle {
        body: Some(Rgba::hex(0xC9452F)),
        glow: Some(Rgba::hex(0xFF9A4D)),
        ..Default::default()
    };
    let lever = |arena: &mut UiArena, name: &str, slot: u64, on: bool| {
        ui!(arena, t =>
            HardwareSwitch(
                name,
                on,
                kind: SwitchKind::Lever,
                size: 64.0,
                on_click: toggle(cx.i, slot),
            )
        )
    };
    let controls = ui!(arena, t =>
        Row(
            w_full,
            wrap,
            items_end,
            justify_center,
            gap: if cx.narrow() { 24.0 } else { 56.0 },
            p: 20.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                HardwareFader(
                    burner * 100.0,
                    length: 150.0,
                    style: flame,
                    label: "Burner",
                    unit: "%",
                    readout: true,
                    on_drag: Action::from_id(auto_drag_action(key(cx.i, 0))),
                ),
                lever(arena, "Valve", 1, valve),
                lever(arena, "Pump", 2, pump),
            ],
        )
    );
    let top = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                heading(arena, t, "Boiler room", todo, 22.0),
                Badge(word, tone: tone),
            ],
        )
    );
    let dials = ui!(arena, t =>
        Row(w_full, wrap, justify_center, gap: 20.0, children: [..dials])
    );
    page(arena, cx, vec![top, dials, controls])
}
