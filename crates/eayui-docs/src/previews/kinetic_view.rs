//! Live preview stages for the kinetic components: `KineticText`, `ScrambleText`,
//! `SpinText` and `SwipeDeck`.

use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonVariant, ControlSize, Icon, IconKind, KineticMotion, KineticText, ScrambleText,
    SpinText, SwipeDeck, ui,
};
use eayui_core::{Action, EayTheme, NodeId, UiArena, auto_step_action};

const DECODE_KEY: u64 = 0x4B49_0001;
const PHRASES: [&str; 3] = ["SIGNAL RECEIVED", "DECODING PAYLOAD", "ACCESS GRANTED"];
const PLACES: [(IconKind, &str, &str); 4] = [
    (IconKind::Mountain, "Ridge walk", "6 km · 3 hours"),
    (IconKind::Compass, "Old harbour", "2 km · 1 hour"),
    (IconKind::Waves, "North cove", "4 km · 2 hours"),
    (IconKind::Coffee, "Roastery row", "1 km · 45 minutes"),
];

/// Builds the live preview for the 4 kinetic components, `None` for any other id.
pub(crate) fn build_kinetic_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    let c = &theme.colors;
    let node = match id {
        ComponentId::KineticText => ui!(arena, theme =>
            Column(
                items_center,
                gap: theme.space.lg,
                py: theme.space.md,
                children: [
                    KineticText(
                        "Keep it moving",
                        motion: KineticMotion::Wave,
                        size: 44.0,
                        highlight: c.chart[0],
                    ),
                    KineticText(
                        "Every letter follows its own beat",
                        motion: KineticMotion::Bounce,
                        size: theme.type_scale.body,
                        color: c.text_muted,
                        period_secs: 2.4,
                        lag: 0.03,
                    ),
                ],
            )
        ),
        ComponentId::ScrambleText => {
            let run = arena.auto_int(DECODE_KEY, 0, 0, 30_000) as u64;
            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.lg,
                    py: theme.space.md,
                    children: [
                        ScrambleText(
                            0x5C01,
                            PHRASES[run as usize % PHRASES.len()],
                            size: 30.0,
                            noise: c.chart[0],
                            replay: run,
                        ),
                        Button(
                            "Next message",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Outline,
                            leading_icon: IconKind::Shuffle,
                            on_click: Action::from_id(auto_step_action(DECODE_KEY, 1)),
                        ),
                    ],
                )
            )
        }
        ComponentId::SpinText => ui!(arena, theme =>
            Row(
                justify_center,
                py: theme.space.sm,
                child: SpinText(
                    "BUILT WITH RUST • ",
                    repeat: 3,
                    diameter: 190.0,
                    child: Row(
                        items_center,
                        justify_center,
                        w: 72.0,
                        h: 72.0,
                        rounded: 36.0,
                        bg: c.accent,
                        child: Icon(IconKind::ArrowUpRight, size: 28.0, color: c.on_accent),
                    ),
                ),
            )
        ),
        ComponentId::SwipeDeck => ui!(arena, theme =>
            SwipeDeck(
                0x5D01,
                size: (240.0, 260.0),
                children: [
                    for (i, (icon, title, detail)) in PLACES.into_iter().enumerate() {
                        let tint = c.chart[i];
                        Column(
                            w_full,
                            h_full,
                            children: [
                                Row(
                                    grow: 1.0,
                                    items_center,
                                    justify_center,
                                    bg_linear: (
                                        150.0,
                                        c.elevated.lerp(tint, 0.55),
                                        c.elevated.lerp(tint, 0.15),
                                    ),
                                    child: Icon(icon, size: 56.0, color: c.text),
                                ),
                                Column(
                                    gap: 4.0,
                                    p: theme.space.md,
                                    children: [
                                        Text(title, size: 17.0, weight: SemiBold, color: c.text),
                                        Text(detail, size: 13.0, color: c.text_muted),
                                    ],
                                ),
                            ],
                        )
                    }
                ],
            )
        ),
        _ => return None,
    };
    Some(node)
}
