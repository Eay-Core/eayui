//! Scroll-down "Examples & Variants" for the fader, key, meter, tape, flip board and bank card.

use crate::DocsApp;
use crate::catalog::ComponentId;
use crate::previews::studio_view::loudness;
use eayui_components::{
    BankCard, BankCardStyle, CassetteKind, CassetteStyle, CassetteTape, DeviceFinish, FlipBoard,
    FlipBoardStyle, HardwareFader, HardwareStyle, IconKind, Keycap, VuKind, VuMeter, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

/// A paint and the lamp that goes with it.
fn paint(body: u32, glow: u32) -> HardwareStyle {
    HardwareStyle {
        body: Some(Rgba::hex(body)),
        glow: Some(Rgba::hex(glow)),
        ..Default::default()
    }
}

/// Title, text and what it shows.
type Example = (&'static str, &'static str, Vec<NodeId>);

impl DocsApp {
    pub(super) fn examples_studio(&self, arena: &mut UiArena, id: ComponentId) -> Vec<NodeId> {
        let examples = match id {
            ComponentId::HardwareFader => self.fader_examples(arena),
            ComponentId::Keycap => self.key_examples(arena),
            ComponentId::VuMeter => self.meter_examples(arena),
            ComponentId::CassetteTape => self.tape_examples(arena),
            ComponentId::FlipBoard => self.board_examples(arena),
            _ => self.card_examples(arena),
        };
        let t = &self.theme;
        let mut out = Vec::with_capacity(examples.len());
        for (title, about, kids) in examples {
            let row = ui!(arena, t =>
                Row(
                    w_full,
                    wrap,
                    items_center,
                    justify_center,
                    gap: 32.0,
                    children: [..kids],
                )
            );
            out.push(self.example_frame(arena, title, about, row));
        }
        out
    }

    fn fader_examples(&self, arena: &mut UiArena) -> Vec<Example> {
        let t = &self.theme;
        let marked = vec![
            ui!(arena, t =>
                HardwareFader(
                    2.0,
                    range: (0.0, 4.0),
                    steps: 4,
                    marks: ["Off", "Low", "Mid", "High", "Max"],
                    label: "Fan",
                )
            ),
            ui!(arena, t =>
                HardwareFader(75.0, marks: ["0", "50", "100"], label: "Main", unit: "%", readout: true)
            ),
        ];
        let paints = [
            ("Drums", 0xC9452F, 0xFFB35C),
            ("Bass", 0x2F6B57, 0x7CF5B0),
            ("Keys", 0x2D5B9E, 0x6FC3FF),
            ("Voice", 0xE4DCC8, 0xFF7AB8),
        ];
        let paints = paints.map(|(name, body, glow)| {
            ui!(arena, t => HardwareFader(60.0, style: paint(body, glow), label: name))
        });
        let metals = [
            DeviceFinish::Titanium,
            DeviceFinish::SpaceBlack,
            DeviceFinish::Silver,
            DeviceFinish::DesertGold,
        ];
        let metals = metals.map(|finish| {
            ui!(arena, t =>
                HardwareFader(40.0, length: 120.0, lamp: false, finish: finish, label: finish.label())
            )
        });
        vec![
            (
                "Steps and marks",
                "`.steps(4)` holds on to each step, `.marks([..])` prints words from the bottom up.",
                marked,
            ),
            (
                "Paint and light",
                "`HardwareStyle { body, glow, .. }` paints the cap and lights the slot.",
                paints.into(),
            ),
            (
                "Metals",
                "`.finish(..)`, a short `.length(..)` and `.lamp(false)`.",
                metals.into(),
            ),
        ]
    }

    fn key_examples(&self, arena: &mut UiArena) -> Vec<Example> {
        let t = &self.theme;
        let lit = [
            ("1", "!", 0x4FD1FF),
            ("2", "@", 0x8B7BFF),
            ("3", "#", 0xFF6FB5),
            ("4", "$", 0xFFB35C),
        ];
        let lit = lit.map(|(sign, second, glow)| {
            ui!(arena, t =>
                Keycap(sign, second: second, lit: true, size: 72.0, style: paint(0x26272C, glow))
            )
        });
        let media = [
            ("Back", IconKind::SkipBack),
            ("Play", IconKind::Play),
            ("Next", IconKind::SkipForward),
        ];
        let media = media.map(|(name, icon)| ui!(arena, t => Keycap(name, icon: icon, size: 72.0)));
        // The real keys would hold these down.
        let step = arena.elapsed_secs as usize % 3;
        arena.wants_continuous_frame |= !arena.reduced_motion;
        let combo = [("ctrl", 1.5), ("shift", 2.0), ("K", 1.0)];
        let combo = combo.into_iter().enumerate();
        let combo = combo
            .map(|(i, (sign, wide))| ui!(arena, t => Keycap(sign, width: wide, down: i <= step)));
        let combo = combo.collect();
        vec![
            (
                "Backlight",
                "`.lit(true)` lets light out under the key and through its signs; `.second(\"!\")` adds one.",
                lit.into(),
            ),
            (
                "Icons",
                "`.icon(..)` replaces the label, which screen readers still read.",
                media.into(),
            ),
            (
                "Held from outside",
                "`.down(true)` presses it, for example while the real key is held.",
                combo,
            ),
        ]
    }

    fn meter_examples(&self, arena: &mut UiArena) -> Vec<Example> {
        let t = &self.theme;
        let level = loudness(arena, 1);
        let dials = vec![
            ui!(arena, t => VuMeter(level, style: paint(0x6B4226, 0xFFB35C), label: "TAPE")),
            ui!(arena, t => VuMeter(level, style: paint(0xD8D2C4, 0x9FE3FF), label: "VU")),
            ui!(arena, t => VuMeter(0.0, lit: false, label: "OFF")),
        ];
        let other = vec![
            ui!(arena, t =>
                VuMeter(0.42, marks: ["E", "½", "F"], peak: 1.0, label: "FUEL")
            ),
            ui!(arena, t =>
                VuMeter(0.7, marks: ["0", "2", "4", "6", "8"], peak: 0.75, label: "RPM")
            ),
        ];
        let ladders = [0x48D67A, 0x4FD1FF, 0xC58BFF].into_iter().enumerate();
        let ladders = ladders.map(|(i, glow)| {
            let level = loudness(arena, i);
            let style = HardwareStyle {
                glow: Some(Rgba::hex(glow)),
                ..Default::default()
            };
            ui!(arena, t =>
                VuMeter(level, kind: VuKind::Ladder, size: 150.0, style: style, label: "")
            )
        });
        let ladders = ladders.collect();
        vec![
            (
                "Frames and light",
                "`HardwareStyle { body, glow, .. }` paints the frame and tints the light. `.lit(false)` switches it off.",
                dials,
            ),
            (
                "Other gauges",
                "`.marks([..])` and `.peak(..)` turn it into any gauge.",
                other,
            ),
            (
                "Ladders",
                "`VuKind::Ladder`. The lower lamps take the `glow` colour, the upper ones stay amber and red.",
                ladders,
            ),
        ]
    }

    fn tape_examples(&self, arena: &mut UiArena) -> Vec<Example> {
        let t = &self.theme;
        let paints = [
            ("Summer mix", 0xF2EFE6, 0xFFFFFF, 0xE8622C),
            ("Demo, take 4", 0x1F4E8C, 0xF1E9D2, 0xE0B23C),
            ("For Ines", 0xE58FB1, 0xFFF6EC, 0x6B4FA0),
        ];
        let paints = paints.map(|(title, shell, paper, stripe)| {
            let style = CassetteStyle {
                shell: Some(Rgba::hex(shell)),
                paper: Some(Rgba::hex(paper)),
                stripe: Some(Rgba::hex(stripe)),
            };
            ui!(arena, t => CassetteTape(false, size: 230.0, title: title, style: style))
        });
        let clear = [("Aqua", 0x35B6C9), ("Amber", 0xE59A2F)].map(|(title, shell)| {
            let style = CassetteStyle {
                shell: Some(Rgba::hex(shell)),
                ..Default::default()
            };
            ui!(arena, t =>
                CassetteTape(
                    true,
                    kind: CassetteKind::Clear,
                    size: 230.0,
                    progress: 0.4,
                    title: title,
                    side: "B",
                    style: style,
                )
            )
        });
        vec![
            (
                "Shells and paper",
                "`CassetteStyle { shell, paper, stripe }`. Tap one to play it.",
                paints.into(),
            ),
            (
                "Clear shells",
                "`CassetteKind::Clear` shows how much tape is left on each reel.",
                clear.into(),
            ),
        ]
    }

    fn board_examples(&self, arena: &mut UiArena) -> Vec<Example> {
        let t = &self.theme;
        arena.wants_continuous_frame |= !arena.reduced_motion;
        let turn = arena.elapsed_secs as usize / 5;
        let flights = [
            ("09:40", "LISBON", "GATE 4"),
            ("10:15", "OSAKA", "BOARDING"),
            ("10:55", "OSLO", "DELAYED"),
            ("11:20", "NAIROBI", "ON TIME"),
        ];
        let small = ((arena.viewport_width - 90.0) / 17.5).clamp(16.0, 34.0);
        let mut rows = Vec::new();
        for k in 0..3 {
            let (time, town, state) = flights[(turn + k) % flights.len()];
            let line = [(time, 5), (town, 8), (state, 8)].map(
                |(text, places)| ui!(arena, t => FlipBoard(text, size: small, places: places)),
            );
            rows.push(ui!(arena, t => Row(gap: small * 0.5, children: [..line])));
        }
        let rows = ui!(arena, t => Column(gap: 6.0, children: [..rows]));
        let score = turn % 10;
        let paints = [
            (0xF1EEE4, 0x1C1C20),
            (0xB3261E, 0xFFF3E0),
            (0x1D3B2F, 0xE9D9A6),
        ];
        let paints = paints.map(|(flap, ink)| {
            let style = FlipBoardStyle {
                flap: Some(Rgba::hex(flap)),
                ink: Some(Rgba::hex(ink)),
            };
            ui!(arena, t => FlipBoard(format!("{score:02}"), size: 84.0, style: style))
        });
        let speeds = [("Quick", 180.0), ("Normal", 420.0), ("Slow", 1200.0)];
        let speeds = speeds.map(|(name, ms)| {
            let (ink, size) = (t.colors.text_secondary, t.type_scale.small);
            ui!(arena, t =>
                Column(
                    items_center,
                    gap: 8.0,
                    children: [
                        FlipBoard(score.to_string(), size: 84.0, flip_ms: ms),
                        Text(name, color: ink, size: size),
                    ],
                )
            )
        });
        vec![
            (
                "Departures",
                "`.places(8)` keeps empty places after a short word. The letters fall one after the other.",
                vec![rows],
            ),
            (
                "Paint",
                "`FlipBoardStyle { flap, ink }`, here for the score of a game.",
                paints.into(),
            ),
            (
                "Speed",
                "`.flip_ms(..)` sets how long one flap falls.",
                speeds.into(),
            ),
        ]
    }

    fn card_examples(&self, arena: &mut UiArena) -> Vec<Example> {
        let t = &self.theme;
        let paints = [
            ("Graphite", 0x4A4D57, 0x111216),
            ("Coral", 0xFF7A59, 0xB02A5B),
            ("Sand", 0xF3E7CF, 0xD2B48A),
            ("Forest", 0x2F8F6B, 0x0E3B34),
        ];
        let paints = paints.map(|(bank, from, to)| {
            let style = BankCardStyle {
                from: Some(Rgba::hex(from)),
                to: Some(Rgba::hex(to)),
                ink: None,
            };
            ui!(arena, t =>
                BankCard("1881", "Noor Haddad", size: 260.0, bank: bank, expires: "02/30", style: style)
            )
        });
        let backs = vec![
            ui!(arena, t =>
                BankCard("4242", "Ada Lindqvist", size: 260.0, bank: "Northwind", flipped: true)
            ),
            ui!(arena, t =>
                BankCard(
                    "4242 4242 4242 4242",
                    "Ada Lindqvist",
                    size: 260.0,
                    bank: "Test card",
                    expires: "12/34",
                    code: "123",
                )
            ),
        ];
        vec![
            (
                "Colours",
                "`BankCardStyle { from, to, .. }`. The print turns dark on a light card by itself.",
                paints.into(),
            ),
            (
                "Front and back",
                "`.flipped(true)` starts on the back. Pass the last four digits for a card on file; the second one is a public test number.",
                backs,
            ),
        ]
    }
}
