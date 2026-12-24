//! Live previews of `HardwareKnob` and `HardwareSwitch`: every shape next to each other.

use crate::catalog::ComponentId;
use eayui_components::{HardwareKnob, HardwareSwitch, KnobKind, SwitchKind, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub(super) fn build_hardware_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    let (kids, hint) = match id {
        ComponentId::HardwareKnob => {
            let values = [70.0, 35.0, 55.0, 80.0, 64.0, 20.0];
            let knobs = KnobKind::ALL.into_iter().zip(values);
            let knobs: Vec<_> = knobs
                .map(|(kind, value)| {
                    ui!(arena, theme =>
                        HardwareKnob(
                            value,
                            kind: kind,
                            steps: if kind == KnobKind::Pointer { 5 } else { 20 },
                            endless: kind == KnobKind::Jog,
                            size: 88.0,
                            label: kind.label(),
                        )
                    )
                })
                .collect();
            (
                knobs,
                "Drag around a knob to turn it. It clicks at every step.",
            )
        }
        ComponentId::HardwareSwitch => {
            let switches = SwitchKind::ALL.into_iter().enumerate();
            let switches: Vec<_> = switches
                .map(|(i, kind)| {
                    ui!(arena, theme =>
                        HardwareSwitch(kind.label(), i % 2 == 0, kind: kind, size: 96.0)
                    )
                })
                .collect();
            (switches, "Click one, or drag its handle over.")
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
                    items_end,
                    justify_center,
                    gap: 24.0,
                    children: [..kids],
                ),
                Text(hint, color: theme.colors.text_muted, size: theme.type_scale.caption),
            ],
        )
    ))
}
