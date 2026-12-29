//! Scroll-down "Examples & Variants" for `KineticText`, `ScrambleText`, `SpinText`
//! and `SwipeDeck`.

use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonVariant, ControlSize, Icon, IconKind, KineticMotion, KineticText, ScrambleOrder,
    ScrambleText, SpinText, SpinTextStyle, SwipeDeck, SwipeDeckStyle, ui,
};
use eayui_core::{Action, NodeId, Spring, UiArena, auto_step_action};

const ORDER_KEY: u64 = 0x4B49_0101;

impl DocsApp {
    pub(super) fn examples_kinetic(&self, arena: &mut UiArena, id: ComponentId) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        match id {
            ComponentId::KineticText => {
                let motions = [
                    (KineticMotion::Wave, "Wave"),
                    (KineticMotion::Bounce, "Bounce"),
                    (KineticMotion::Swing, "Swing"),
                    (KineticMotion::Pulse, "Pulse"),
                    (KineticMotion::Shake, "Shake"),
                ];
                let ex = ui!(arena, t =>
                    Row(
                        wrap,
                        justify_center,
                        gap: t.space.xl,
                        py: t.space.sm,
                        children: [
                            for (i, (motion, name)) in motions.into_iter().enumerate() {
                                KineticText(name, motion: motion, size: 30.0, color: c.chart[i])
                            }
                        ],
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Five motions",
                    "`.motion(KineticMotion::Swing)` picks the loop. Tune it with `.amplitude(..)`, `.period_secs(..)` and `.lag(..)`.",
                    ex,
                )]
            }
            ComponentId::ScrambleText => {
                let run = arena.auto_int(ORDER_KEY, 0, 0, 30_000) as u64;
                let orders = [
                    (ScrambleOrder::Backward, "BACKWARD"),
                    (ScrambleOrder::Center, "FROM THE CENTRE"),
                    (ScrambleOrder::Random, "RANDOM ORDER"),
                ];
                let ex = ui!(arena, t =>
                    Column(
                        items_center,
                        gap: t.space.md,
                        children: [
                            for (i, (order, words)) in orders.into_iter().enumerate() {
                                ScrambleText(
                                    0x5C10 + i as u64,
                                    words,
                                    order: order,
                                    glyphs: "01",
                                    duration_ms: 1600,
                                    replay: run,
                                )
                            }
                            Button(
                                "Replay",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Outline,
                                leading_icon: IconKind::RefreshCw,
                                on_click: Action::from_id(auto_step_action(ORDER_KEY, 1)),
                            ),
                        ],
                    )
                );
                let hover = ui!(arena, t =>
                    Row(
                        wrap,
                        justify_center,
                        gap: t.space.xl,
                        children: [
                            for (i, link) in ["Work", "Studio", "Journal", "Contact"].into_iter().enumerate() {
                                ScrambleText(
                                    0x5C20 + i as u64,
                                    link,
                                    mono: false,
                                    on_hover: true,
                                    duration_ms: 600,
                                    size: 20.0,
                                )
                            }
                        ],
                    )
                );
                vec![
                    self.example_frame(
                        arena,
                        "Order and custom characters",
                        "`.order(ScrambleOrder::Center).glyphs(\"01\").replay(run)`. Bump the counter to play again.",
                        ex,
                    ),
                    self.example_frame(
                        arena,
                        "On hover, in the interface font",
                        "`.on_hover(true).mono(false)`. Each letter keeps its width, so neighbours stay put.",
                        hover,
                    ),
                ]
            }
            ComponentId::SpinText => {
                let ex = ui!(arena, t =>
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.xl,
                        children: [
                            SpinText(
                                "NOW OPEN • ",
                                repeat: 3,
                                diameter: 150.0,
                                reverse: true,
                                period_secs: 10.0,
                                style: SpinTextStyle {
                                    color: Some(c.on_accent),
                                    bg: Some(c.accent),
                                    ..Default::default()
                                },
                                child: Icon(IconKind::Coffee, size: 30.0, color: c.on_accent),
                            ),
                            SpinText(
                                "SLOW ROASTED",
                                arc: 150.0,
                                paused: true,
                                diameter: 150.0,
                                style: SpinTextStyle {
                                    border: Some(c.border_strong),
                                    ..Default::default()
                                },
                                child: Text("est. 2026", size: 14.0, color: c.text_muted),
                            ),
                        ],
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Filled disc and a partial arc",
                    "`SpinTextStyle { bg, border, .. }` draws a disc. `.arc(150.0).paused(true)` makes a still label.",
                    ex,
                )]
            }
            ComponentId::SwipeDeck => {
                let words = [
                    ("Hola", "Spanish"),
                    ("Ciao", "Italian"),
                    ("Halo", "Indonesian"),
                ];
                let ex = ui!(arena, t =>
                    SwipeDeck(
                        0x5D02,
                        size: (280.0, 150.0),
                        labels: ("Again", "Got it"),
                        tilt: 8.0,
                        spring: Spring::WOBBLY,
                        style: SwipeDeckStyle {
                            left: Some(c.warning),
                            right: Some(c.info),
                            ..Default::default()
                        },
                        children: [
                            for (word, language) in words {
                                Column(
                                    w_full,
                                    h_full,
                                    items_center,
                                    justify_center,
                                    gap: 4.0,
                                    children: [
                                        Text(word, size: 32.0, weight: SemiBold, color: c.text),
                                        Text(language, size: 13.0, color: c.text_muted),
                                    ],
                                )
                            }
                        ],
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Flash cards",
                    "`.labels(\"Again\", \"Got it\").tilt(8.0).spring(Spring::WOBBLY)` with custom side colours.",
                    ex,
                )]
            }
            _ => Vec::new(),
        }
    }
}
