//! Live preview stages for the motion-first components: `TextReveal`,
//! `RollingNumber`, `LoadingDots`, `Swap`, `Magnetic` and `Confetti`.

use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonVariant, Confetti, ControlSize, DotsMotion, Icon, IconKind, LoadingDots,
    Magnetic, RevealUnit, RollingNumber, Swap, SwapMotion, TextReveal, ui,
};
use eayui_core::{
    AccessRole, Accessible, CursorStyle, EayTheme, NodeId, UiArena, auto_step_action,
    auto_toggle_action,
};

const REPLAY_KEY: u64 = 0x4D46_0001;
const NUMBER_KEY: u64 = 0x4D46_0002;
const BURST_KEY: u64 = 0x4D46_0003;
const SWAP_KEY: u64 = 0x4D46_0010;

/// A demo cell: `content` over a muted caption.
pub(crate) fn captioned(
    arena: &mut UiArena,
    theme: &EayTheme,
    content: NodeId,
    caption: &str,
) -> NodeId {
    ui!(arena, theme =>
        Column(
            items_center,
            gap: 8.0,
            w: 84.0,
            children: [
                Row(items_center, justify_center, h: 44.0, child: content),
                Text(caption, color: theme.colors.text_muted, size: 12.0),
            ],
        )
    )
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
    ui!(arena, theme =>
        Row(
            items_center,
            justify_center,
            w: 44.0,
            h: 44.0,
            rounded: theme.radius.md,
            bg: c.elevated,
            border: (1.0, c.border),
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            press_scale: 0.94,
            accessible: Accessible::new(AccessRole::Button, "Toggle swap").checked(active),
            on_click: eayui_core::Action::from_id(auto_toggle_action(key)),
            child: Swap(
                key,
                active,
                Icon(on, size: 20.0, color: c.accent),
                Icon(off, size: 20.0, color: c.text),
                motion: motion,
            ),
        )
    )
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
            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.md,
                    w_full,
                    max_w: 460.0,
                    children: [
                        TextReveal(
                            0x7E00_0000 + run * 256,
                            "Interfaces that assemble themselves.",
                            size: 34.0,
                            centered: true,
                        ),
                        TextReveal(
                            0x7E80_0000 + run * 256,
                            "Word by word, or letter by letter.",
                            by: RevealUnit::Char,
                            size: theme.type_scale.body,
                            color: c.text_muted,
                            delay_ms: 420,
                            centered: true,
                        ),
                        Button(
                            "Replay",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Outline,
                            leading_icon: IconKind::RefreshCw,
                            on_click: eayui_core::Action::from_id(auto_step_action(REPLAY_KEY, 1)),
                        ),
                    ],
                )
            )
        }
        ComponentId::RollingNumber => {
            let value = arena.auto_int(NUMBER_KEY, 48_209, 0, 9_999_999);
            let steps = [("−250", -250), ("−1", -1), ("+1", 1), ("+1,250", 1_250)];
            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.lg,
                    children: [
                        RollingNumber(0x0D0E, value as f64, prefix: "$", size: 48.0),
                        Row(
                            gap: 8.0,
                            children: [
                                for (label, delta) in steps.into_iter() {
                                    Button(
                                        label.to_owned(),
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Outline,
                                        on_click: eayui_core::Action::from_id(auto_step_action(
                                            NUMBER_KEY, delta,
                                        )),
                                    )
                                }
                            ],
                        ),
                    ],
                )
            )
        }
        ComponentId::LoadingDots => ui!(arena, theme =>
            Row(
                gap: theme.space.lg,
                children: [
                    for (motion, label) in [
                        (DotsMotion::Bounce, "Bounce"),
                        (DotsMotion::Pulse, "Pulse"),
                        (DotsMotion::Fade, "Fade"),
                    ]
                    .into_iter() {
                        let dots = ui!(arena, theme =>
                            LoadingDots(motion: motion, size: 8.0, color: c.accent)
                        );
                        captioned(arena, theme, dots, label)
                    }
                ],
            )
        ),
        ComponentId::Swap => ui!(arena, theme =>
            Row(
                gap: theme.space.md,
                children: [
                    for (i, (icons, motion, label)) in [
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
                    .enumerate() {
                        let toggle = swap_toggle(arena, theme, SWAP_KEY + i as u64, icons, motion);
                        captioned(arena, theme, toggle, label)
                    }
                ],
            )
        ),
        ComponentId::Magnetic => {
            // Padding around the button widens the area that attracts it.

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: 4.0,
                    children: [
                        Magnetic(
                            0x0A61,
                            Container(
                                p: 28.0,
                                child: Button("Get started", trailing_icon: IconKind::ArrowRight),
                            ),
                        ),
                        Text("Move the pointer near the button.", color: c.text_muted, size: 12.0),
                    ],
                )
            )
        }
        ComponentId::Confetti => {
            let bursts = arena.auto_int(BURST_KEY, 0, 0, 30_000) as u64;
            // Room for the burst to arc before it fades.
            ui!(arena, theme =>
                Row(
                    justify_center,
                    py: 56.0,
                    child: Confetti(
                        0x0C0F,
                        bursts,
                        Button(
                            "Mark as done",
                            leading_icon: IconKind::PartyPopper,
                            on_click: eayui_core::Action::from_id(auto_step_action(BURST_KEY, 1)),
                        ),
                    ),
                )
            )
        }
        _ => return None,
    };
    Some(node)
}
