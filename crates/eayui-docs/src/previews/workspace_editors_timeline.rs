use eayui_components::ui;
use eayui_components::{
    Button, ButtonSize, ButtonVariant, IconKind, Timeline, TimelineItem, TimelineMarker,
    TimelineOrientation, TimelineRailStyle, TimelineStatus,
};
use eayui_core::{EayTheme, NodeId, UiArena, auto_set_action, auto_toggle_action};

/// Live Timeline preview with orientation, rail, and marker controls.
pub(super) fn timeline_preview(arena: &mut UiArena, theme: &EayTheme, stage_w: f32) -> NodeId {
    const K_HORIZ: u64 = 0x746C_7072_0001;
    const K_RAIL: u64 = 0x746C_7072_0002;
    const K_MARKER: u64 = 0x746C_7072_0003;
    const K_ACTIVE: u64 = 0x746C_7072_0004;
    let horiz = arena.auto_bool(K_HORIZ, false);
    let rail_idx = arena.auto_int(K_RAIL, 0, 0, 4) as usize;
    let marker_idx = arena.auto_int(K_MARKER, 2, 0, 3) as usize;
    let active_idx = arena.auto_int(K_ACTIVE, 1, 0, 2) as usize;
    let rails = [
        ("Solid", TimelineRailStyle::Solid),
        ("Dashed", TimelineRailStyle::Dashed),
        ("Dotted", TimelineRailStyle::Dotted),
        ("Thick", TimelineRailStyle::Thick),
        ("Gradient", TimelineRailStyle::Gradient),
    ];
    let markers = [
        ("Dot", TimelineMarker::Dot),
        ("Number", TimelineMarker::Numbered),
        ("Icon", TimelineMarker::Icon),
        ("Ring", TimelineMarker::Ring),
    ];
    ui!(arena, theme =>
        Column(
            w: stage_w,
            gap: theme.space.md,
            children: [
                Row(
                    wrap,
                    w_full,
                    gap: 4.0,
                    children: [
                        Button(
                            if horiz { "Horizontal" } else { "Vertical" },
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            on_click: eayui_core::Action::from_id(auto_toggle_action(K_HORIZ)),
                        ),
                        for (i, &(lbl, _)) in rails.iter().enumerate() {
                            Button(
                                lbl,
                                variant: if rail_idx == i {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Ghost
                                },
                                size: ButtonSize::Sm,
                                on_click: eayui_core::Action::from_id(auto_set_action(K_RAIL, i as u16)),
                            )
                        }
                        for (i, &(lbl, _)) in markers.iter().enumerate() {
                            Button(
                                lbl,
                                variant: if marker_idx == i {
                                    ButtonVariant::Outline
                                } else {
                                    ButtonVariant::Ghost
                                },
                                size: ButtonSize::Sm,
                                on_click: eayui_core::Action::from_id(auto_set_action(K_MARKER, i as u16)),
                            )
                        }
                    ],
                ),
                Timeline(
                    [
                        TimelineItem::new("Published eayui v0.22 WASM", "Just now")
                            .description("GPU-instanced components compiled with spring reveals and zero DOM.")
                            .status(TimelineStatus::Completed)
                            .icon(IconKind::Check)
                            .badge("Released")
                            .on_click(eayui_core::Action::from_id(auto_set_action(K_ACTIVE, 0))),
                        TimelineItem::new("Spring Motion & Theme Studio", "12m ago")
                            .description("Modal, Sheet, AlertDialog, Select, Toast, Sonner, and live presets.")
                            .status(TimelineStatus::Active)
                            .icon(IconKind::Sparkles)
                            .badge("Active")
                            .on_click(eayui_core::Action::from_id(auto_set_action(K_ACTIVE, 1))),
                        TimelineItem::new("Strict Clippy & Contrast Audit", "48m ago")
                            .description("Verified WCAG AA contrast across Dark and Light studio themes.")
                            .status(TimelineStatus::Neutral)
                            .icon(IconKind::ShieldCheck)
                            .on_click(eayui_core::Action::from_id(auto_set_action(K_ACTIVE, 2))),
                    ],
                    orientation: if horiz {
                        TimelineOrientation::Horizontal
                    } else {
                        TimelineOrientation::Vertical
                    },
                    rail_style: rails[rail_idx].1,
                    marker: markers[marker_idx].1,
                    active_index: active_idx,
                    anim_id: 0x746C_7072_0099,
                ),
            ],
        )
    )
}
