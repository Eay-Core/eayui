use crate::{
    ANCHOR_TOOLTIP_COMPOSITION, ANCHOR_TOOLTIP_DISABLED, ANCHOR_TOOLTIP_KEYBOARD,
    ANCHOR_TOOLTIP_RTL, ANCHOR_TOOLTIP_SIDE, DocsApp,
};
use eayui_components::{
    Button, ButtonVariant, IconKind, Tooltip, TooltipContent, TooltipDirection, TooltipPlacement,
    TooltipProvider, TooltipTrigger, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_tooltip(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let provider = TooltipProvider::new()
            .delay_duration(120)
            .side_offset(8.0)
            .arrow(true);

        // 1. Composition hierarchy
        let comp_tree = [
            (
                "TooltipProvider",
                "Shared root configuration for delay, side_offset, arrow, and direction",
            ),
            (
                "  └─ Tooltip",
                "Zero-layout-shift spring container wired to pointer hover",
            ),
            (
                "       ├─ TooltipTrigger",
                "Hover-sensor wrapper around any enabled or disabled node",
            ),
            (
                "       └─ TooltipContent",
                "Floating bubble with text, optional shortcut chip, side, and caret",
            ),
        ];
        let comp_body = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.xs,
                children: [
                    for (part, desc) in comp_tree {
                        let row = ui!(arena, t =>
                            Row(
                                items_center,
                                justify_between,
                                gap: t.space.md,
                                px: t.space.sm,
                                py: 6.0,
                                bg: c.canvas,
                                border: (1.0, c.border),
                                rounded: t.radius.sm,
                                children: [
                                    Text(
                                        part,
                                        color: c.text,
                                        size: t.type_scale.small,
                                        family: Mono,
                                    ),
                                    Text(desc, color: c.text_muted, size: t.type_scale.caption),
                                ],
                            )
                        );
                        row
                    }
                ],
            )
        );
        let sec_composition = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TOOLTIP_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Use TooltipProvider, Tooltip, TooltipTrigger, and TooltipContent to build accessible hover hints.",
                    comp_body,
                ),
            )
        );

        // 2. Side (Top, Right, Bottom, Left)
        let side_items = [
            (
                "Top",
                TooltipPlacement::Top,
                crate::Msg::Preview(crate::PreviewMsg::TooltipHoverTop),
            ),
            (
                "Right",
                TooltipPlacement::Right,
                crate::Msg::Preview(crate::PreviewMsg::TooltipHoverRight),
            ),
            (
                "Bottom",
                TooltipPlacement::Bottom,
                crate::Msg::Preview(crate::PreviewMsg::TooltipHoverBottom),
            ),
            (
                "Left",
                TooltipPlacement::Left,
                crate::Msg::Preview(crate::PreviewMsg::TooltipHoverLeft),
            ),
        ];
        let side_row = ui!(arena, t =>
            Row(
                items_center,
                justify_center,
                gap: t.space.lg,
                py: 34.0,
                children: [
                    for (label, side, act) in side_items {
                        let btn = ui!(arena, t =>
                            Button(label, variant: ButtonVariant::Outline, on_click: act)
                        );
                        let tip = Tooltip::from_content(
                            TooltipContent::new("Add to library").side(side),
                            btn,
                        )
                        .provider(provider)
                        .hover_action(act)
                        .build(arena, t);
                        tip
                    }
                ],
            )
        );
        let sec_side = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TOOLTIP_SIDE,
                child: self.example_frame(
                    arena,
                    "Side",
                    "Hover each button to preview smooth spring glides from Top, Right, Bottom, and Left.",
                    side_row,
                ),
            )
        );

        // 3. With Keyboard Shortcut
        let kbd_save = {
            let btn = ui!(arena, t =>
                Button(
                    "Save Changes",
                    variant: ButtonVariant::Outline,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TooltipHoverKbd1),
                )
            );
            Tooltip::from_content(
                TooltipContent::new("Save document")
                    .shortcut("Ctrl+S")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(provider)
            .hover_action(crate::Msg::Preview(crate::PreviewMsg::TooltipHoverKbd1))
            .build(arena, t)
        };
        let kbd_search = {
            let btn = ui!(arena, t =>
                Button(
                    "Search",
                    variant: ButtonVariant::Outline,
                    leading_icon: IconKind::Search,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TooltipHoverKbd2),
                )
            );
            Tooltip::from_content(
                TooltipContent::new("Command Palette")
                    .shortcut("Cmd+K")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(provider)
            .hover_action(crate::Msg::Preview(crate::PreviewMsg::TooltipHoverKbd2))
            .build(arena, t)
        };
        let kbd_copy = {
            let btn = ui!(arena, t =>
                Button(
                    "Copy",
                    variant: ButtonVariant::Outline,
                    leading_icon: IconKind::Copy,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TooltipHoverKbd3),
                )
            );
            Tooltip::from_content(
                TooltipContent::new("Copy snippet")
                    .shortcut("Cmd+C")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(provider)
            .hover_action(crate::Msg::Preview(crate::PreviewMsg::TooltipHoverKbd3))
            .build(arena, t)
        };
        let kbd_row = ui!(arena, t =>
            Row(
                items_center,
                justify_center,
                gap: t.space.md,
                py: 28.0,
                children: [kbd_save, kbd_search, kbd_copy],
            )
        );
        let sec_kbd = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TOOLTIP_KEYBOARD,
                child: self.example_frame(
                    arena,
                    "With Keyboard Shortcut",
                    "Pair TooltipContent::shortcut(...) to display high-contrast keycap badges inside the tooltip.",
                    kbd_row,
                ),
            )
        );

        // 4. Disabled Button wrapped inside TooltipTrigger span
        let disabled_btn = ui!(arena, t =>
            Button("Disabled", variant: ButtonVariant::Outline, disabled: true)
        );
        let disabled_trigger = TooltipTrigger::new(disabled_btn)
            .hover_action(crate::Msg::Preview(crate::PreviewMsg::TooltipHoverDisabled))
            .wrap_disabled(true);
        let disabled_stage = ui!(arena, t =>
            Column(
                items_center,
                justify_center,
                gap: t.space.sm,
                py: 28.0,
                children: [
                    Tooltip::from_trigger(
                        TooltipContent::new("This feature is currently unavailable")
                            .side(TooltipPlacement::Top),
                        disabled_trigger,
                    )
                    .provider(provider),
                    Text(
                        "Hover the disabled button — TooltipTrigger wraps it in a hover-sensor span.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_disabled = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TOOLTIP_DISABLED,
                child: self.example_frame(
                arena,
                "Disabled Button",
                "Wrap disabled buttons in TooltipTrigger so hover detection still fires cleanly.",
                disabled_stage,
                ),
            )
        );

        // 5. RTL (mirrored Left/Right sides & keycap ordering)
        let rtl_provider = provider.direction(TooltipDirection::Rtl);
        let rtl_start = {
            let btn = ui!(arena, t =>
                Button(
                    "Start (Side::Left -> Right)",
                    variant: ButtonVariant::Outline,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TooltipHoverRtl1),
                )
            );
            Tooltip::from_content(
                TooltipContent::new("Mirrored to visual right").side(TooltipPlacement::Left),
                btn,
            )
            .provider(rtl_provider)
            .hover_action(crate::Msg::Preview(crate::PreviewMsg::TooltipHoverRtl1))
            .build(arena, t)
        };
        let rtl_end = {
            let btn = ui!(arena, t =>
                Button(
                    "End (Side::Right -> Left)",
                    variant: ButtonVariant::Outline,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TooltipHoverRtl2),
                )
            );
            Tooltip::from_content(
                TooltipContent::new("Mirrored to visual left").side(TooltipPlacement::Right),
                btn,
            )
            .provider(rtl_provider)
            .hover_action(crate::Msg::Preview(crate::PreviewMsg::TooltipHoverRtl2))
            .build(arena, t)
        };
        let rtl_kbd = {
            let btn = ui!(arena, t =>
                Button(
                    "RTL Shortcut",
                    variant: ButtonVariant::Outline,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TooltipHoverRtl3),
                )
            );
            Tooltip::from_content(
                TooltipContent::new("Add to library")
                    .shortcut("Ctrl+L")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(rtl_provider)
            .hover_action(crate::Msg::Preview(crate::PreviewMsg::TooltipHoverRtl3))
            .build(arena, t)
        };
        let rtl_row = ui!(arena, t =>
            Row(
                items_center,
                justify_center,
                gap: t.space.md,
                py: 30.0,
                children: [rtl_start, rtl_kbd, rtl_end],
            )
        );
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TOOLTIP_RTL,
                child: self.example_frame(
                arena,
                "RTL",
                "Setting TooltipDirection::Rtl automatically mirrors Left/Right placements and reverses shortcut badge ordering.",
                rtl_row,
                ),
            )
        );

        vec![sec_composition, sec_side, sec_kbd, sec_disabled, sec_rtl]
    }
}
