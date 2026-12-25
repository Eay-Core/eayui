//! Live previews of the fader, key, meter, tape, flip board and bank card.

use super::music_view::{SONG, song_time};
use crate::catalog::ComponentId;
use eayui_components::{
    BankCard, CassetteKind, CassetteTape, FlipBoard, HardwareFader, HardwareStyle, IconKind,
    Keycap, VuKind, VuMeter, ui,
};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

/// How loud a made-up song is right now, `0.0..=1.0`. Each `voice` sounds different.
pub(crate) fn loudness(arena: &mut UiArena, voice: usize) -> f32 {
    if arena.reduced_motion {
        return 0.6;
    }
    arena.wants_continuous_frame = true;
    let (at, v) = (arena.elapsed_secs, voice as f32);
    // A beat that dies away, over a melody that comes and goes.
    let beat = (at * (1.9 + 0.35 * v) + v * 0.37).fract();
    let melody = 0.5 + 0.5 * (at * 1.3 + v * 1.9).sin() * (at * 0.47 + v).cos();
    (0.22 + 0.5 * (-beat * 4.0).exp() + 0.3 * melody).clamp(0.0, 1.0)
}

/// Rows of a small keyboard: sign, width in keys, and an icon.
pub(crate) type KeyRow = &'static [(&'static str, f32, Option<IconKind>)];

pub(crate) const ROWS: [KeyRow; 4] = [
    &[
        ("Q", 1.0, None),
        ("W", 1.0, None),
        ("E", 1.0, None),
        ("R", 1.0, None),
        ("T", 1.0, None),
        ("Y", 1.0, None),
        ("U", 1.0, None),
        ("I", 1.0, None),
        ("O", 1.0, None),
        ("P", 1.0, None),
    ],
    &[
        ("A", 1.0, None),
        ("S", 1.0, None),
        ("D", 1.0, None),
        ("F", 1.0, None),
        ("G", 1.0, None),
        ("H", 1.0, None),
        ("J", 1.0, None),
        ("K", 1.0, None),
        ("L", 1.0, None),
    ],
    &[
        ("shift", 1.5, None),
        ("Z", 1.0, None),
        ("X", 1.0, None),
        ("C", 1.0, None),
        ("V", 1.0, None),
        ("B", 1.0, None),
        ("N", 1.0, None),
        ("M", 1.0, None),
        ("Delete", 1.5, Some(IconKind::ArrowLeft)),
    ],
    &[
        ("fn", 1.5, None),
        ("Space", 6.0, None),
        ("Return", 2.5, Some(IconKind::CornerDownLeft)),
    ],
];

fn keyboard(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let unit = ((arena.viewport_width - 80.0) / 10.6).clamp(24.0, 52.0);
    let mut rows = Vec::new();
    for row in ROWS {
        let keys = row.iter().map(|&(sign, wide, icon)| {
            // Paint marks the keys that do something else.
            let body = match sign {
                "Return" => Some(Rgba::hex(0xE8622C)),
                _ if wide > 1.0 && sign != "Space" => Some(Rgba::hex(0x4A5568)),
                _ => None,
            };
            let style = HardwareStyle {
                body,
                ..Default::default()
            };
            let mut key = Keycap::new(sign).size(unit).width(wide).style(style);
            if let Some(icon) = icon {
                key = key.icon(icon);
            }
            key.build(arena, theme)
        });
        let keys: Vec<_> = keys.collect();
        rows.push(ui!(arena, theme => Row(gap: 1.0, children: [..keys])));
    }
    ui!(arena, theme => Column(items_center, gap: 1.0, children: [..rows]))
}

pub(super) fn build_studio_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    let (kids, hint): (Vec<NodeId>, _) = match id {
        ComponentId::HardwareFader => {
            let bands = [
                ("60", 4.0),
                ("250", 1.0),
                ("1k", -3.0),
                ("4k", 2.0),
                ("16k", 6.0),
            ];
            let faders = bands.map(|(name, value)| {
                ui!(arena, theme =>
                    HardwareFader(
                        value,
                        range: (-12.0, 12.0),
                        length: 190.0,
                        label: name,
                        unit: " dB",
                        readout: true,
                    )
                )
            });
            (
                faders.into(),
                "Drag anywhere on a fader. It goes up and down from where it is.",
            )
        }
        ComponentId::Keycap => (
            vec![keyboard(arena, theme)],
            "Press a key and hold it: it stays down until you let go.",
        ),
        ComponentId::VuMeter => {
            let mut meters = Vec::new();
            for (voice, name) in ["L", "R"].into_iter().enumerate() {
                let level = loudness(arena, voice);
                meters.push(ui!(arena, theme => VuMeter(level, size: 230.0, label: name)));
            }
            for (voice, name) in ["1", "2", "3"].into_iter().enumerate() {
                let level = loudness(arena, voice + 2);
                meters.push(ui!(arena, theme =>
                    VuMeter(level, kind: VuKind::Ladder, size: 150.0, label: name)
                ));
            }
            (
                meters,
                "The needle has a weight: it swings after the sound and past it.",
            )
        }
        ComponentId::CassetteTape => {
            let at = song_time(arena) / SONG;
            let tapes = CassetteKind::ALL.map(|kind| {
                ui!(arena, theme =>
                    CassetteTape(
                        true,
                        kind: kind,
                        progress: at,
                        title: if kind == CassetteKind::Clear {
                            "Night drive"
                        } else {
                            "Copper Windows"
                        },
                    )
                )
            });
            (
                tapes.into(),
                "Tap a tape to stop it. The thin reel always turns faster.",
            )
        }
        ComponentId::FlipBoard => {
            arena.wants_continuous_frame |= !arena.reduced_motion;
            let secs = arena.elapsed_secs as u32;
            let time = format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60);
            let size = ((arena.viewport_width - 80.0) / 5.4).clamp(38.0, 96.0);
            let towns = ["LISBON", "OSAKA", "MONTREAL", "OSLO", "NAIROBI"];
            let town = towns[secs as usize / 4 % towns.len()];
            let small = (size * 0.5).max(28.0);
            let both = ui!(arena, theme =>
                Column(
                    items_center,
                    gap: 24.0,
                    children: [
                        FlipBoard(time, size: size),
                        FlipBoard(town, size: small, places: 9),
                    ],
                )
            );
            (vec![both], "Only the letters that change fall over.")
        }
        ComponentId::BankCard => {
            let size = (arena.viewport_width - 80.0).clamp(220.0, 360.0);
            let card = ui!(arena, theme =>
                BankCard(
                    "4242",
                    "Ada Lindqvist",
                    size: size,
                    bank: "Northwind",
                    expires: "09/29",
                )
            );
            (
                vec![card],
                "Move over it to tilt it, and tap it to turn it over.",
            )
        }
        _ => return None,
    };
    Some(ui!(arena, theme =>
        Column(
            w_full,
            items_center,
            gap: theme.space.lg,
            children: [
                Row(
                    w_full,
                    wrap,
                    items_center,
                    justify_center,
                    gap: 24.0,
                    children: [..kids],
                ),
                Text(hint, color: theme.colors.text_muted, size: theme.type_scale.caption),
            ],
        )
    ))
}
