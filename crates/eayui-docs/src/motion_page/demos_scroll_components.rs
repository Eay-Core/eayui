//! Scroll-reveal and motion-component demos for the `/motion` page.

use crate::DocsApp;
use eayui_components::{
    AnimateGroup, AnimatePreset, AnimatedNumber, Button, ButtonVariant, ControlSize,
    KeyframePreset, Keyframes, Marquee, Typewriter,
};
use eayui_core::{FontWeight, NodeId, UiArena, div, text, text_semibold};

const REVEAL: [(&str, &str); 6] = [
    ("Plan", "Scope the release"),
    ("Design", "Flows & tokens"),
    ("Build", "Rust + wgpu"),
    ("Test", "Native & wasm"),
    ("Ship", "crates.io"),
    ("Learn", "Read the metrics"),
];

const REPLIES: [&str; 3] = [
    "Sure! eayui renders every glyph and shadow on the GPU, so the same Rust code runs natively and in the browser.",
    "Typewriter keeps typing from where it stopped when streamed tokens append to the text, so it suits AI chat replies.",
    "Turn on reduced motion and every component here jumps straight to its final state.",
];

const LOGOS: [&str; 6] = [
    "wgpu",
    "taffy",
    "winit",
    "naga",
    "cosmic-text",
    "wasm-bindgen",
];

impl DocsApp {
    pub(super) fn demo_reveal(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let replay = Button::new("Replay")
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Outline)
            .on_click(crate::Msg::from(
                crate::page_msg::MotionPageMsg::MotionReplay,
            ))
            .build(arena, t);
        let mut cards = Vec::new();
        for (i, (title, body)) in REVEAL.iter().enumerate() {
            let tone = c.chart[i % c.chart.len()];
            let title = text_semibold(arena, *title, c.text, 13.0);
            let body = text(arena, *body, c.text_muted, 11.5);
            cards.push(
                div()
                    .col()
                    .gap(4.0)
                    .p(t.space.md)
                    .rounded(t.radius.md)
                    .bg(tone.with_alpha(0.12))
                    .border(1.0, tone.with_alpha(0.45))
                    .children([title, body])
                    .build(arena),
            );
        }
        let group = AnimateGroup::new(0x5245_0000 ^ self.motion.replay, cards)
            .preset(AnimatePreset::SlideUp)
            .stagger_ms(80)
            .gap(t.space.sm)
            .on_view(true)
            .build(arena);
        div()
            .col()
            .gap(t.space.md)
            .child(replay)
            .child(group)
            .build(arena)
    }

    pub(super) fn demo_components(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let bump = self.motion.bump;
        let next = Button::new("New values")
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::MotionPageMsg::MotionBump))
            .build(arena, t);

        let mut stats = Vec::new();
        for (i, (label, number)) in [
            (
                "Revenue",
                AnimatedNumber::new(1, 48_250.0 + 3_175.0 * bump as f64)
                    .prefix("$")
                    .decimals(2),
            ),
            (
                "Active users",
                AnimatedNumber::new(2, 12_480.0 + 940.0 * (bump % 5) as f64),
            ),
            (
                "Conversion",
                AnimatedNumber::new(3, 3.2 + 0.7 * (bump % 4) as f64)
                    .decimals(1)
                    .suffix("%"),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let value = number
                .mono(true)
                .size(22.0)
                .weight(FontWeight::SemiBold)
                .color(c.chart[i % c.chart.len()])
                .build(arena, t);
            let label = text(arena, label, c.text_muted, 11.5);
            stats.push(
                div()
                    .col()
                    .gap(4.0)
                    .p(t.space.md)
                    .min_w(150.0)
                    .rounded(t.radius.md)
                    .border(1.0, c.border)
                    .children([label, value])
                    .build(arena),
            );
        }
        let stats = div()
            .row()
            .wrap()
            .gap(t.space.sm)
            .children(stats)
            .build(arena);

        let reply = REPLIES[bump as usize % REPLIES.len()];
        let typed = Typewriter::new(0x5459_0000 ^ bump, reply)
            .cps(45.0)
            .color(c.text_secondary)
            .build(arena, t);
        let bubble = div()
            .col()
            .w_full()
            .p(t.space.md)
            .rounded(t.radius.lg)
            .bg(c.accent_subtle)
            .child(typed)
            .build(arena);

        let strip = Marquee::new(0x4D51, |arena, theme| {
            let mut pills = Vec::new();
            for name in LOGOS {
                let label = text_semibold(arena, name, theme.colors.text_secondary, 12.5);
                pills.push(
                    div()
                        .px(12.0)
                        .py(6.0)
                        .rounded(999.0)
                        .border(1.0, theme.colors.border)
                        .child(label)
                        .build(arena),
                );
            }
            div().row().gap(12.0).children(pills).build(arena)
        })
        .speed(40.0)
        .build(arena, t);

        div()
            .col()
            .gap(t.space.lg)
            .children([next, stats, bubble, strip])
            .build(arena)
    }

    pub(super) fn demo_keyframes(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let play = Button::new("Play")
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::MotionPageMsg::MotionKeyframes,
            ))
            .build(arena, t);
        let mut tiles = Vec::new();
        for (i, preset) in KeyframePreset::ALL.into_iter().enumerate() {
            let tone = c.chart[i % c.chart.len()];
            let swatch = div()
                .w(44.0)
                .h(44.0)
                .rounded(t.radius.md)
                .bg(tone)
                .build(arena);
            let swatch = Keyframes::new((0x4B00 + i as u64) ^ (self.motion.kf_play << 8), swatch)
                .preset(preset)
                .build(arena);
            let label = text(arena, preset.label(), c.text_muted, 11.5);
            tiles.push(
                div()
                    .col()
                    .items_center()
                    .gap(t.space.sm)
                    .w(110.0)
                    .py(t.space.md)
                    .rounded(t.radius.md)
                    .border(1.0, c.border)
                    .children([swatch, label])
                    .build(arena),
            );
        }
        let tiles = div()
            .row()
            .wrap()
            .gap(t.space.sm)
            .children(tiles)
            .build(arena);
        // A looping sequence: the dot travels a square path, spinning on each edge.
        let dot = div().w(18.0).h(18.0).rounded(4.0).bg(c.accent).build(arena);
        let dot = Keyframes::new(0x4B10, dot)
            .duration_ms(3200)
            .repeat(true)
            .translate_x([
                (0.0, 0.0),
                (0.25, 120.0),
                (0.5, 120.0),
                (0.75, 0.0),
                (1.0, 0.0),
            ])
            .translate_y([
                (0.0, 0.0),
                (0.25, 0.0),
                (0.5, 60.0),
                (0.75, 60.0),
                (1.0, 0.0),
            ])
            .rotate([
                (0.0, 0.0),
                (0.25, 90.0),
                (0.5, 180.0),
                (0.75, 270.0),
                (1.0, 360.0),
            ])
            .build(arena);
        let path = div()
            .w(138.0)
            .h(78.0)
            .rounded(t.radius.sm)
            .border(1.0, c.border)
            .child(dot)
            .build(arena);
        div()
            .col()
            .gap(t.space.md)
            .children([play, tiles, path])
            .build(arena)
    }
}
