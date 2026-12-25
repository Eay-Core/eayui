//! Scroll-down "Examples & Variants" for `VinylRecord` and `LyricsView`.

use crate::DocsApp;
use crate::catalog::ComponentId;
use crate::previews::music_view::{SONG, SONG_LINES, picture, song_time};
use eayui_components::{
    DeviceFinish, LyricsMotion, LyricsView, LyricsViewStyle, VinylKind, VinylRecord, VinylStyle, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    pub(super) fn examples_music(&self, arena: &mut UiArena, id: ComponentId) -> Vec<NodeId> {
        let t = &self.theme;
        let row = |arena: &mut UiArena, kids: Vec<NodeId>| {
            ui!(arena, t =>
                Row(w_full, wrap, items_center, justify_center, gap: 36.0, children: [..kids])
            )
        };
        match id {
            ComponentId::VinylRecord => {
                let sleeves = [("Dusk", 0), ("Valley", 2)].map(|(name, photo)| {
                    let front = picture(arena, t, photo, 190.0 * 1.04);
                    let print = picture(arena, t, photo, 190.0 * 0.36);
                    ui!(arena, t =>
                        VinylRecord(photo == 0, size: 190.0, sleeve: front, cover: print, label: name)
                    )
                });
                let decks = [
                    ("Walnut", 0x6B4226, 0xE8B04B, VinylKind::Classic),
                    ("Mint", 0x9FD3C0, 0xF26B5E, VinylKind::Splatter),
                ]
                .map(|(name, deck, label, kind)| {
                    let style = VinylStyle {
                        deck: Some(Rgba::hex(deck)),
                        label: Some(Rgba::hex(label)),
                        ..Default::default()
                    };
                    ui!(arena, t =>
                        VinylRecord(true, size: 190.0, deck: true, kind: kind, label: name, style: style)
                    )
                });
                let paints = [
                    ("Red", 0xB3261E, 0xF6D7A7),
                    ("Blue", 0x1F4E8C, 0xE4ECFB),
                    ("Cream", 0xE8DFC8, 0x3B1F4A),
                ]
                .map(|(name, record, label)| {
                    let style = VinylStyle {
                        record: Some(Rgba::hex(record)),
                        label: Some(Rgba::hex(label)),
                        ..Default::default()
                    };
                    ui!(arena, t =>
                        VinylRecord(true, size: 150.0, arm: false, label: name, style: style)
                    )
                });
                let speeds = [("LP", 100.0 / 3.0), ("Single", 45.0), ("Shellac", 78.0)];
                let speeds = speeds.map(|(name, rpm)| {
                    let print = picture(arena, t, 1, 150.0 * 0.36);
                    ui!(arena, t =>
                        VinylRecord(true, size: 150.0, rpm: rpm, arm: false, cover: print, label: name)
                    )
                });
                let arms = [DeviceFinish::SpaceBlack, DeviceFinish::DesertGold].map(|finish| {
                    ui!(arena, t =>
                        VinylRecord(false, size: 180.0, finish: finish, label: finish.label())
                    )
                });
                let (paints, speeds) = (row(arena, paints.into()), row(arena, speeds.into()));
                let arms = row(arena, arms.into());
                let (sleeves, decks) = (row(arena, sleeves.into()), row(arena, decks.into()));
                vec![
                    self.example_frame(
                        arena,
                        "Out of its sleeve",
                        "`.sleeve(front)`: it slides out while it plays and back in when it stops. Tap one.",
                        sleeves,
                    ),
                    self.example_frame(
                        arena,
                        "On a deck",
                        "`.deck(true)`, painted with `VinylStyle { deck, .. }`. The lamp shows that it plays.",
                        decks,
                    ),
                    self.example_frame(
                        arena,
                        "Coloured vinyl",
                        "`VinylStyle { record, label }` presses it in any colour. `.arm(false)` leaves the arm out.",
                        paints,
                    ),
                    self.example_frame(
                        arena,
                        "Speed",
                        "`.rpm(..)`: 33.3, 45 and 78 turns a minute.",
                        speeds,
                    ),
                    self.example_frame(
                        arena,
                        "Arms",
                        "`.finish(..)` sets the metal. Click one to put the needle down.",
                        arms,
                    ),
                ]
            }
            ComponentId::LyricsView => {
                let at = song_time(arena);
                let style = LyricsViewStyle {
                    sung: Some(t.colors.accent),
                    ..Default::default()
                };
                let mut frames = [
                    (
                        "Karaoke",
                        "`LyricsMotion::Sweep` runs the colour through the letters.",
                        LyricsMotion::Sweep,
                    ),
                    (
                        "Follow the ball",
                        "`LyricsMotion::Ball` hops from word to word, also into the next row.",
                        LyricsMotion::Ball,
                    ),
                    (
                        "Wave",
                        "`LyricsMotion::Wave` runs through single letters.",
                        LyricsMotion::Wave,
                    ),
                    (
                        "Pop",
                        "`LyricsMotion::Pop` brings in word after word and keeps the next line secret.",
                        LyricsMotion::Pop,
                    ),
                    (
                        "Typed",
                        "`LyricsMotion::Type` writes the line letter by letter.",
                        LyricsMotion::Type,
                    ),
                    (
                        "Line by line",
                        "`LyricsMotion::Line` lights a line up at once, for songs without exact times.",
                        LyricsMotion::Line,
                    ),
                ]
                .map(|(title, about, motion)| {
                    let words = ui!(arena, t =>
                        LyricsView(SONG_LINES, at, height: 150.0, text_size: 22.0, motion: motion)
                    );
                    self.example_frame(arena, title, about, words)
                })
                .to_vec();
                let big = ui!(arena, t =>
                    LyricsView(
                        SONG_LINES,
                        (at + 9.0) % SONG,
                        height: 240.0,
                        text_size: 34.0,
                        style: style,
                    )
                );
                frames.push(self.example_frame(
                    arena,
                    "Sing along",
                    "Large words in the accent colour. An empty line is a pause.",
                    big,
                ));
                frames
            }
            _ => Vec::new(),
        }
    }
}
