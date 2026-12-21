//! Live preview stages for the motion-first components: `TextReveal`,
//! `RollingNumber`, `LoadingDots`, `Swap`, `Magnetic` and `Confetti`.

use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonVariant, Confetti, ControlSize, DotsMotion, Icon, IconKind, LoadingDots,
    Magnetic, RevealUnit, RollingNumber, Swap, SwapMotion, TextReveal,
};
use eayui_core::{
    AccessRole, Accessible, CursorStyle, EayTheme, NodeId, UiArena, auto_step_action,
    auto_toggle_action, div, text,
};

const REPLAY_KEY: u64 = 0x4D46_0001;
const NUMBER_KEY: u64 = 0x4D46_0002;
const BURST_KEY: u64 = 0x4D46_0003;
const SWAP_KEY: u64 = 0x4D46_0010;

/// Small ghost button that steps auto integer `key` by `delta`.
pub(crate) fn step_button(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    key: u64,
    delta: i16,
) -> NodeId {
    Button::new(label.to_owned())
        .size(ControlSize::Sm)
        .variant(ButtonVariant::Outline)
        .on_click(eayui_core::Action::from_id(auto_step_action(key, delta)))
        .build(arena, theme)
}

/// A demo cell: `content` over a muted caption.
pub(crate) fn captioned(
    arena: &mut UiArena,
    theme: &EayTheme,
    content: NodeId,
    caption: &str,
) -> NodeId {
    let label = text(arena, caption, theme.colors.text_muted, 12.0);
    let stage = div()
        .row()
        .items_center()
        .justify_center()
        .h(44.0)
        .child(content)
        .build(arena);
    div()
        .col()
        .items_center()
        .gap(8.0)
        .w(84.0)
        .children([stage, label])
        .build(arena)
}

/// A 44 px icon button that flips auto bool `key` and swaps `on` / `off` with `motion`.
pub(crate) fn swap_toggle(
    arena: &mut UiArena,
    theme: &EayTheme,
    key: u64,
    (on, off): (IconKind, IconKind),
    motion: SwapMotion,
) -> NodeId {
    let c = &theme.colors;
    let active = arena.auto_bool(key, false);
    let on = Icon::new(on).size(20.0).color(c.accent).build(arena, theme);
    let off = Icon::new(off).size(20.0).color(c.text).build(arena, theme);
    let swap = Swap::new(key, active, on, off).motion(motion).build(arena);
    div()
        .row()
        .items_center()
        .justify_center()
        .w(44.0)
        .h(44.0)
        .rounded(theme.radius.md)
        .bg(c.elevated)
        .border(1.0, c.border)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .press_scale(0.94)
        .accessible(Accessible::new(AccessRole::Button, "Toggle swap").checked(active))
        .on_click(eayui_core::Action::from_id(auto_toggle_action(key)))
        .child(swap)
        .build(arena)
}

/// Builds the live preview for the 6 motion-first components, `None` for any other id.
pub(crate) fn build_motion_fx_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    let c = &theme.colors;
    let node = match id {
        ComponentId::TextReveal => {
            // A new key restarts the entrance, so "Replay" just counts up.
            let run = arena.auto_int(REPLAY_KEY, 0, 0, 30_000) as u64;
            let headline = TextReveal::new(
                0x7E00_0000 + run * 256,
                "Interfaces that assemble themselves.",
            )
            .size(34.0)
            .centered(true)
            .build(arena, theme);
            let sub = TextReveal::new(
                0x7E80_0000 + run * 256,
                "Word by word, or letter by letter.",
            )
            .by(RevealUnit::Char)
            .size(theme.type_scale.body)
            .color(c.text_muted)
            .delay_ms(420)
            .centered(true)
            .build(arena, theme);
            let replay = Button::new("Replay")
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Outline)
                .leading_icon(IconKind::RefreshCw)
                .on_click(eayui_core::Action::from_id(auto_step_action(REPLAY_KEY, 1)))
                .build(arena, theme);
            div()
                .col()
                .items_center()
                .gap(theme.space.md)
                .w_full()
                .max_w(460.0)
                .children([headline, sub, replay])
                .build(arena)
        }
        ComponentId::RollingNumber => {
            let value = arena.auto_int(NUMBER_KEY, 48_209, 0, 9_999_999);
            let number = RollingNumber::new(0x0D0E, value as f64)
                .prefix("$")
                .size(48.0)
                .build(arena, theme);
            let steps = [("−250", -250), ("−1", -1), ("+1", 1), ("+1,250", 1_250)];
            let buttons: Vec<NodeId> = steps
                .into_iter()
                .map(|(label, delta)| step_button(arena, theme, label, NUMBER_KEY, delta))
                .collect();
            let bar = div().row().gap(8.0).children(buttons).build(arena);
            div()
                .col()
                .items_center()
                .gap(theme.space.lg)
                .children([number, bar])
                .build(arena)
        }
        ComponentId::LoadingDots => {
            let cells: Vec<NodeId> = [
                (DotsMotion::Bounce, "Bounce"),
                (DotsMotion::Pulse, "Pulse"),
                (DotsMotion::Fade, "Fade"),
            ]
            .into_iter()
            .map(|(motion, label)| {
                let dots = LoadingDots::new()
                    .motion(motion)
                    .size(8.0)
                    .color(c.accent)
                    .build(arena, theme);
                captioned(arena, theme, dots, label)
            })
            .collect();
            div().row().gap(theme.space.lg).children(cells).build(arena)
        }
        ComponentId::Swap => {
            let cells: Vec<NodeId> = [
                (
                    (IconKind::Moon, IconKind::Sun),
                    SwapMotion::Rotate,
                    "Rotate",
                ),
                (
                    (IconKind::Pause, IconKind::Play),
                    SwapMotion::Scale,
                    "Scale",
                ),
                ((IconKind::Close, IconKind::Menu), SwapMotion::Fade, "Fade"),
                (
                    (IconKind::Check, IconKind::Copy),
                    SwapMotion::Slide,
                    "Slide",
                ),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (icons, motion, label))| {
                let toggle = swap_toggle(arena, theme, SWAP_KEY + i as u64, icons, motion);
                captioned(arena, theme, toggle, label)
            })
            .collect();
            div().row().gap(theme.space.md).children(cells).build(arena)
        }
        ComponentId::Magnetic => {
            // Padding around the button widens the area that attracts it.
            let cta = Button::new("Get started")
                .trailing_icon(IconKind::ArrowRight)
                .build(arena, theme);
            let field = div().p(28.0).child(cta).build(arena);
            let pull = Magnetic::new(0x0A61, field).build(arena);
            let hint = text(
                arena,
                "Move the pointer near the button.",
                c.text_muted,
                12.0,
            );
            div()
                .col()
                .items_center()
                .gap(4.0)
                .children([pull, hint])
                .build(arena)
        }
        ComponentId::Confetti => {
            let bursts = arena.auto_int(BURST_KEY, 0, 0, 30_000) as u64;
            let button = Button::new("Mark as done")
                .leading_icon(IconKind::PartyPopper)
                .on_click(eayui_core::Action::from_id(auto_step_action(BURST_KEY, 1)))
                .build(arena, theme);
            let party = Confetti::new(0x0C0F, bursts, button).build(arena, theme);
            // Room for the burst to arc before it fades.
            div()
                .row()
                .justify_center()
                .py(56.0)
                .child(party)
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
