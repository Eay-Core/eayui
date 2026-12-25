//! A small recording studio: four channels with faders, their meters, and the tape they go to.

use super::carousel::clock;
use super::music::{play_button, time};
use super::*;
use crate::previews::studio_view::loudness;
use eayui_components::{
    CassetteTape, HardwareFader, HardwareKnob, HardwareStyle, HardwareSwitch, KnobKind, KnobScale,
    SwitchKind, VuKind, VuMeter, ui,
};
use eayui_core::auto_drag_action;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            404,
            "music-studio",
            "Studio Desk",
            "Studio Desk with Faders and Tape",
        ),
        (BlockCategory::Music, "Hardware"),
        "Four channels with a knob, a fader and a meter each, mixed down to a tape.",
        "Press play and the needles dance. A fader makes its channel louder, the knob moves it from left to right, and the switch mutes it. The tape winds from one reel to the other until the song is over.",
        &[
            "hardware-fader",
            "vu-meter",
            "cassette-tape",
            "hardware-knob",
            "hardware-switch",
        ],
    ),
    desk,
)];

/// Name, paint, fader and place between left and right to start with.
const CHANNELS: [(&str, u32, f32, f32); 4] = [
    ("Drums", 0xC9452F, 0.7, 0.5),
    ("Bass", 0x2F8F6B, 0.6, 0.5),
    ("Keys", 0x3B73C4, 0.5, 0.2),
    ("Voice", 0xD9A23B, 0.75, 0.65),
];
const SONG: f32 = 48.0;

fn desk(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let at = clock(arena, cx, 0, SONG);
    let runs = flag(arena, cx.i, 0, false);
    let mut mix = [0.0_f32; 2];
    let mut strips = Vec::with_capacity(CHANNELS.len());
    for (i, (name, body, gain, place)) in CHANNELS.into_iter().enumerate() {
        let slot = 10 + i as u64 * 4;
        let gain = arena.auto_ratio(key(cx.i, slot), gain);
        let place = arena.auto_ratio(key(cx.i, slot + 1), place);
        let on = flag(arena, cx.i, slot + 2, true);
        let sound = if runs && on {
            loudness(arena, i) * gain * 1.25
        } else {
            0.0
        };
        // Each side adds up the power of the channels.
        mix[0] += (sound * (1.0 - place)).powi(2);
        mix[1] += (sound * place).powi(2);
        let style = HardwareStyle {
            body: Some(Rgba::hex(body)),
            glow: Some(Rgba::hex(body).lerp(Rgba::hex(0xFFFFFF), 0.35)),
            ..Default::default()
        };
        strips.push(ui!(arena, t =>
            Column(
                items_center,
                gap: 12.0,
                p: 12.0,
                rounded: t.radius.md,
                bg: c.elevated,
                border: (1.0, c.border),
                children: [
                    HardwareKnob(
                        place * 100.0,
                        size: 40.0,
                        kind: KnobKind::Soft,
                        scale: KnobScale::Ticks,
                        steps: 20,
                        label: "L / R",
                        on_drag: Action::from_id(auto_drag_action(key(cx.i, slot + 1))),
                    ),
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            HardwareFader(
                                gain * 100.0,
                                length: 150.0,
                                style: style,
                                label: "Gain",
                                on_drag: Action::from_id(auto_drag_action(key(cx.i, slot))),
                            ),
                            VuMeter(sound, kind: VuKind::Ladder, size: 150.0, label: ""),
                        ],
                    ),
                    HardwareSwitch(
                        name,
                        on,
                        kind: SwitchKind::Push,
                        size: 40.0,
                        style: style,
                        on_click: toggle(cx.i, slot + 2),
                    ),
                ],
            )
        ));
    }
    let strips = ui!(arena, t =>
        Row(w_full, wrap, justify_center, gap: 12.0, children: [..strips])
    );

    let room = if cx.narrow() {
        cx.w - 34.0
    } else {
        (cx.w - 82.0) * 0.5
    };
    let wide = ((room - 12.0) * 0.5).clamp(110.0, 210.0);
    let meters = ["L", "R"].into_iter().zip(mix);
    let meters = meters.map(
        |(name, power)| ui!(arena, t => VuMeter(power.sqrt() * 1.15, size: wide, label: name)),
    );
    let meters: Vec<_> = meters.collect();
    let tape = ui!(arena, t =>
        CassetteTape(
            runs,
            size: room.clamp(200.0, 340.0),
            progress: at / SONG,
            title: "Rough mix, take 3",
            on_toggle: toggle(cx.i, 0),
        )
    );
    let left = vec![ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 16.0,
            children: [Row(gap: 12.0, children: [..meters])],
        )
    )];
    let right = vec![ui!(arena, t => Row(w_full, justify_center, child: tape))];
    let title = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                two_lines(arena, t, "Studio B", "Four channels to tape"),
                Text(
                    format!("{} of {}", time(at), time(SONG)),
                    color: c.text_muted,
                    size: 11.0,
                    family: Mono,
                    no_wrap,
                ),
                play_button(arena, cx, 0),
            ],
        )
    );
    let top = split(arena, cx, (left, 1.0), (right, 1.0));
    page(arena, cx, vec![title, top, strips])
}
