//! Scroll-down "Examples & Variants" for `TextReveal`, `RollingNumber`,
//! `LoadingDots`, `Swap`, `Magnetic` and `Confetti`.

use crate::DocsApp;
use crate::catalog::ComponentId;
use crate::previews::{captioned, step_button, swap_toggle};
use eayui_components::{
    AnimatePreset, Button, ButtonVariant, Confetti, ControlSize, DotsMotion, Icon, IconKind,
    LoadingDots, Magnetic, RevealUnit, RollingNumber, SwapMotion, TextReveal,
};
use eayui_core::{NodeId, Spring, UiArena, auto_step_action, div, text};

const REPLAY_KEY: u64 = 0x4D46_0101;
const PERCENT_KEY: u64 = 0x4D46_0102;
const PUFF_KEY: u64 = 0x4D46_0103;
const SWAP_KEY: u64 = 0x4D46_0110;

impl DocsApp {
    pub(super) fn examples_motion_fx(&self, arena: &mut UiArena, id: ComponentId) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        match id {
            ComponentId::TextReveal => {
                let run = arena.auto_int(REPLAY_KEY, 0, 0, 30_000) as u64;
                let title = TextReveal::new(0x7F00_0000 + run * 256, "Letter by letter")
                    .by(RevealUnit::Char)
                    .preset(AnimatePreset::Pop)
                    .stagger_ms(35)
                    .size(28.0)
                    .color(c.accent)
                    .build(arena, t);
                let replay = step_button(arena, t, "Replay", REPLAY_KEY, 1);
                let ex = div()
                    .col()
                    .items_center()
                    .gap(t.space.md)
                    .children([title, replay])
                    .build(arena);
                vec![self.example_frame(
                    arena,
                    "Letters with a pop",
                    "`.by(RevealUnit::Char).preset(AnimatePreset::Pop).stagger_ms(35)`. Give it a new key to replay; add `.on_view(true)` to wait until it scrolls into view.",
                    ex,
                )]
            }
            ComponentId::RollingNumber => {
                let tenths = arena.auto_int(PERCENT_KEY, 986, 0, 1_000);
                let number = RollingNumber::new(0x0D0F, tenths as f64 / 10.0)
                    .decimals(1)
                    .suffix("%")
                    .size(32.0)
                    .color(c.success)
                    .spring(Spring::BOUNCY)
                    .build(arena, t);
                let down = step_button(arena, t, "−2.5", PERCENT_KEY, -25);
                let up = step_button(arena, t, "+0.1", PERCENT_KEY, 1);
                let bar = div().row().gap(8.0).children([down, up]).build(arena);
                let ex = div()
                    .col()
                    .items_center()
                    .gap(t.space.md)
                    .children([number, bar])
                    .build(arena);
                vec![self.example_frame(
                    arena,
                    "Decimals, suffix and a bouncy spring",
                    "`.decimals(1).suffix(\"%\").spring(Spring::BOUNCY)`. Digits roll down when the value falls.",
                    ex,
                )]
            }
            ComponentId::LoadingDots => {
                let dots = LoadingDots::new().size(5.0).build(arena, t);
                let bubble = div()
                    .row()
                    .items_center()
                    .px(14.0)
                    .py(8.0)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .rounded(16.0)
                    .child(dots)
                    .build(arena);
                let typing = captioned(arena, t, bubble, "Typing");
                let many = LoadingDots::new()
                    .count(5)
                    .size(6.0)
                    .motion(DotsMotion::Pulse)
                    .period_secs(1.6)
                    .color(c.accent)
                    .build(arena, t);
                let many = captioned(arena, t, many, "Five dots");
                let ex = div()
                    .row()
                    .gap(t.space.lg)
                    .children([typing, many])
                    .build(arena);
                vec![self.example_frame(
                    arena,
                    "Typing bubble and a longer row",
                    "Drop the default dots into any chat bubble; `.count(5).period_secs(1.6)` slows a longer row down.",
                    ex,
                )]
            }
            ComponentId::Swap => {
                let save = swap_toggle(
                    arena,
                    t,
                    SWAP_KEY,
                    (IconKind::BookmarkCheck, IconKind::Bookmark),
                    SwapMotion::Scale,
                );
                let sound = swap_toggle(
                    arena,
                    t,
                    SWAP_KEY + 1,
                    (IconKind::VolumeX, IconKind::Volume2),
                    SwapMotion::Slide,
                );
                let lock = swap_toggle(
                    arena,
                    t,
                    SWAP_KEY + 2,
                    (IconKind::Lock, IconKind::Unlock),
                    SwapMotion::Rotate,
                );
                let ex = div()
                    .row()
                    .gap(t.space.md)
                    .children([save, sound, lock])
                    .build(arena);
                vec![self.example_frame(
                    arena,
                    "Any pair of nodes",
                    "The click handler lives on the parent; `Swap` only draws the change. The hidden node leaves the tree once it has faded out.",
                    ex,
                )]
            }
            ComponentId::Magnetic => {
                let icon = Icon::new(IconKind::ArrowUpRight)
                    .size(22.0)
                    .color(c.on_accent)
                    .build(arena, t);
                let disc = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .w(56.0)
                    .h(56.0)
                    .rounded(28.0)
                    .bg(c.accent)
                    .child(icon)
                    .build(arena);
                let field = div().p(32.0).child(disc).build(arena);
                let ex = Magnetic::new(0x0A62, field)
                    .strength(0.5)
                    .max_offset(18.0)
                    .spring(Spring::BOUNCY)
                    .build(arena);
                vec![self.example_frame(
                    arena,
                    "Stronger pull with a bouncy return",
                    "`.strength(0.5).max_offset(18.0).spring(Spring::BOUNCY)` on a round call-to-action.",
                    ex,
                )]
            }
            ComponentId::Confetti => {
                let bursts = arena.auto_int(PUFF_KEY, 0, 0, 30_000) as u64;
                let like = Button::new("Like")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .leading_icon(IconKind::Heart)
                    .on_click(eayui_core::Action::from_id(auto_step_action(PUFF_KEY, 1)))
                    .build(arena, t);
                let puff = Confetti::new(0x0C10, bursts, like)
                    .count(14)
                    .power(260.0)
                    .gravity(0.0)
                    .duration_ms(700)
                    .particle_size(6.0)
                    .colors([c.danger, c.warning, c.accent])
                    .build(arena, t);
                let hint = text(arena, "Click to like.", c.text_muted, 12.0);
                let ex = div()
                    .col()
                    .items_center()
                    .gap(t.space.md)
                    .py(t.space.lg)
                    .children([puff, hint])
                    .build(arena);
                vec![self.example_frame(
                    arena,
                    "Weightless puff in custom colours",
                    "`.gravity(0.0).power(260.0).duration_ms(700).colors([..])` for a quick reaction instead of a celebration.",
                    ex,
                )]
            }
            _ => Vec::new(),
        }
    }
}
