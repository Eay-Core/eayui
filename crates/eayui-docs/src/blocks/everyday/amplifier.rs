//! The front of an amplifier: its knobs bend the curve on its screen.

use super::*;
use eayui_components::{
    HardwareKnob, HardwareStyle, HardwareSwitch, KnobKind, KnobScale, SwitchKind, ui,
};
use eayui_core::{Canvas, auto_drag_action};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            386,
            "music-amplifier",
            "Amplifier",
            "Amplifier with Real Knobs",
        ),
        (BlockCategory::Music, "Hardware"),
        "Knobs and levers that click into place, and a curve that shows what they do.",
        "Bass, middle and treble bend the curve, volume lifts it. Each knob clicks through its steps and gives a little at its ends. Switch the power off and the lamps go out.",
        &["hardware-knob", "hardware-switch"],
    ),
    amplifier,
)];

/// Name, start and place on the curve, `0.0` low to `1.0` high.
const TONES: [(&str, f32, f32); 3] = [
    ("Bass", 0.7, 0.16),
    ("Middle", 0.4, 0.5),
    ("Treble", 0.6, 0.84),
];
const AMBER: u32 = 0xFF9A3D;

/// How loud the tone at `x` is, `0.0..=1.0`.
fn response(x: f32, volume: f32, tones: [f32; 3]) -> f32 {
    let bend = TONES.iter().zip(tones).map(|((_, _, at), gain)| {
        let far = (x - at) / 0.17;
        (gain - 0.5) * (-far * far).exp()
    });
    // Speakers fall off at both ends.
    let edge = (x * 9.0).min((1.0 - x) * 7.0).clamp(0.0, 1.0);
    ((0.12 + volume * 0.5 + bend.sum::<f32>() * 0.62) * edge).clamp(0.02, 1.0)
}

fn amplifier(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let on = flag(arena, cx.i, 0, true);
    let bright = flag(arena, cx.i, 1, false);
    let volume = arena.auto_ratio(key(cx.i, 2), 0.6);
    let tones = [0, 1, 2].map(|k| arena.auto_ratio(key(cx.i, 3 + k as u64), TONES[k].1));
    let amber = Rgba::hex(AMBER);
    let power = arena.animate_spring(key(cx.i, 9), f32::from(u8::from(on)));

    let wide = (cx.w - if cx.narrow() { 72.0 } else { 104.0 }).clamp(180.0, 900.0);
    let high = 96.0;
    let bars = (wide / 7.0) as usize;
    let screen = Canvas::new(wide, high).paint(|p| {
        for k in 1..4 {
            let y = high * k as f32 / 4.0;
            p.line((0.0, y), (wide, y), 1.0, amber.with_alpha(0.09));
        }
        for k in 0..bars {
            let x = (k as f32 + 0.5) / bars as f32;
            let mut level = response(x, volume, tones);
            if bright {
                level = (level + 0.16 * x).min(1.0);
            }
            let tall = (level * power.clamp(0.0, 1.0) * (high - 8.0)).max(1.5);
            let color = amber.with_alpha(0.3 + 0.7 * level * power.clamp(0.0, 1.0));
            p.fill_rounded_rect([x * wide - 2.0, high - tall, 4.0, tall], 2.0, color);
        }
    });

    let small = if cx.narrow() { 58.0 } else { 78.0 };
    let glow = HardwareStyle {
        glow: Some(if on { amber } else { c.text_muted }),
        ..Default::default()
    };
    let tone_knobs = [0, 1, 2].map(|k| {
        let turn = Action::from_id(auto_drag_action(key(cx.i, 3 + k as u64)));
        ui!(arena, t =>
            HardwareKnob(
                tones[k] * 10.0,
                range: (0.0, 10.0),
                steps: 20,
                kind: KnobKind::Skirted,
                size: small,
                label: TONES[k].0,
                style: glow,
                on_drag: turn,
            )
        )
    });
    let volume_turn = Action::from_id(auto_drag_action(key(cx.i, 2)));
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg_gradient: Gradient::linear(180.0, c.elevated, c.surface),
            p: if cx.narrow() { 18.0 } else { 28.0 },
            gap: 24.0,
            children: [
                Container(
                    w_full,
                    p: 12.0,
                    rounded: t.radius.md,
                    bg: Rgba::hex(0x0B0A09),
                    border: (1.0, c.border),
                    items_center,
                    child: screen.build(arena),
                ),
                Row(
                    w_full,
                    wrap,
                    items_center,
                    justify_center,
                    gap: if cx.narrow() { 18.0 } else { 34.0 },
                    children: [
                        Row(items_end, gap: small * 0.16, children: [..tone_knobs]),
                        Row(
                            items_end,
                            gap: small * 0.3,
                            children: [
                                HardwareSwitch(
                                    "Power",
                                    on,
                                    kind: SwitchKind::Rocker,
                                    size: small,
                                    on_click: toggle(cx.i, 0),
                                ),
                                HardwareKnob(
                                    volume * 10.0,
                                    range: (0.0, 10.0),
                                    steps: 20,
                                    size: small * 1.3,
                                    scale: KnobScale::Lamps,
                                    label: "Volume",
                                    style: glow,
                                    on_drag: volume_turn,
                                ),
                                HardwareSwitch(
                                    "Bright",
                                    bright,
                                    kind: SwitchKind::Lever,
                                    size: small * 0.86,
                                    lamp: on,
                                    on_click: toggle(cx.i, 1),
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_knob_bends_only_its_part_of_the_curve() {
        let flat = [0.5; 3];
        let bass = [1.0, 0.5, 0.5];
        assert!(response(0.16, 0.5, bass) > response(0.16, 0.5, flat) + 0.2);
        assert!((response(0.84, 0.5, bass) - response(0.84, 0.5, flat)).abs() < 0.01);
        assert!(response(0.5, 0.9, flat) > response(0.5, 0.1, flat));
    }
}
