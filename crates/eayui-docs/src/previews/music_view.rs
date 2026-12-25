//! Live previews of `VinylRecord` and `LyricsView`.

use super::image_textures::{DEMO_PHOTOS, ensure_demo_photos};
use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonSize, ButtonVariant, Image, ImageShape, LyricsMotion, LyricsView, VinylKind,
    VinylRecord, ui,
};
use eayui_core::{Action, EayTheme, NodeId, UiArena, auto_set_action};

/// The motion picked in the preview.
const MOTION: u64 = 0x3417_1C50;

/// Seconds of the demo song.
pub(crate) const SONG: f32 = 32.0;
/// Words of the demo song. The empty line is a pause.
pub(crate) const SONG_LINES: [(f32, &str); 8] = [
    (0.0, "Leave the kettle on for me"),
    (4.0, "I am one more hill away"),
    (8.0, "All the windows on the sea"),
    (12.0, "turn to copper, turn to grey"),
    (16.0, ""),
    (20.0, "Leave the kettle on for me"),
    (24.0, "put a second cup beside"),
    (28.0, "I was never going to stay away"),
];

/// The demo song, played again and again.
pub(crate) fn song_time(arena: &mut UiArena) -> f32 {
    if arena.reduced_motion {
        return SONG_LINES[2].0;
    }
    arena.wants_continuous_frame = true;
    arena.elapsed_secs % SONG
}

/// A square picture, `side` wide.
pub(crate) fn picture(arena: &mut UiArena, theme: &EayTheme, photo: usize, side: f32) -> NodeId {
    ensure_demo_photos(arena);
    ui!(arena, theme =>
        Image(DEMO_PHOTOS[photo].id, size: (side, side), shape: ImageShape::Square, bordered: false)
    )
}

pub(super) fn build_music_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    let at = song_time(arena);
    let (shown, hint) = match id {
        ComponentId::VinylRecord => {
            // The deck is 1.42 times as wide as its record.
            let size = ((arena.viewport_width - 100.0) / 1.42).clamp(150.0, 250.0);
            let label = picture(arena, theme, 0, size * 0.36);
            let deck = ui!(arena, theme =>
                VinylRecord(
                    true,
                    size: size,
                    deck: true,
                    cover: label,
                    progress: at / SONG,
                    label: "On a deck",
                )
            );
            let kinds = VinylKind::ALL.map(|kind| {
                let print = picture(arena, theme, 3, 116.0 * kind.cover_share());
                let mut record = VinylRecord::new(true)
                    .kind(kind)
                    .size(116.0)
                    .arm(false)
                    .label(kind.label());
                if !matches!(kind, VinylKind::Splatter | VinylKind::CompactDisc) {
                    record = record.cover(print);
                }
                let (ink, size) = (theme.colors.text_secondary, theme.type_scale.small);
                ui!(arena, theme =>
                    Column(
                        items_center,
                        gap: 10.0,
                        children: [record, Text(kind.label(), color: ink, size: size)],
                    )
                )
            });
            let all = ui!(arena, theme =>
                Column(
                    w_full,
                    items_center,
                    gap: 32.0,
                    children: [
                        deck,
                        Row(w_full, wrap, justify_center, gap: 26.0, children: [..kinds]),
                    ],
                )
            );
            (
                all,
                "Tap one to play or stop it. Turn it by hand to feel its weight.",
            )
        }
        ComponentId::LyricsView => {
            let picked = arena.auto_int(MOTION, 2, 0, LyricsMotion::ALL.len() as i64 - 1) as usize;
            let motion = LyricsMotion::ALL[picked];
            let ways = LyricsMotion::ALL.iter().enumerate().map(|(i, m)| {
                Button::new(m.label())
                    .size(ButtonSize::Sm)
                    .variant(if i == picked {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .on_click(Action::from_id(auto_set_action(MOTION, i as u16)))
                    .build(arena, theme)
            });
            let ways: Vec<NodeId> = ways.collect();
            let words = ui!(arena, theme =>
                Column(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        Row(w_full, wrap, justify_center, gap: 4.0, children: [..ways]),
                        Container(
                            w_full,
                            max_w: 460.0,
                            child: LyricsView(SONG_LINES, at, text_size: 26.0, motion: motion),
                        ),
                    ],
                )
            );
            (words, "The song has 32 seconds and starts over.")
        }
        _ => return None,
    };
    Some(ui!(arena, theme =>
        Column(
            w_full,
            items_center,
            gap: theme.space.lg,
            children: [
                shown,
                Text(hint, color: theme.colors.text_muted, size: theme.type_scale.caption),
            ],
        )
    ))
}
