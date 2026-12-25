use crate::DocsApp;
use crate::anchors::{
    ANCHOR_DIALOG_COMPOSITION, ANCHOR_DIALOG_CUSTOM_CLOSE, ANCHOR_DIALOG_NO_CLOSE,
    ANCHOR_DIALOG_RTL, ANCHOR_DIALOG_SCROLLABLE, ANCHOR_DIALOG_STICKY_FOOTER,
};
use eayui_components::{Button, ButtonVariant, ControlSize, ui};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_dialog(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Composition
        let comp_tree = ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Text(
                        "ModalDialog::new(title, on_dismiss)",
                        color: c.text,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .description(subtitle)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .size(DialogSize::Sm | Md | Lg | Xl)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .show_close_button(bool) / .custom_close(node)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .scroll_body(scroll_id, max_height)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .direction(DialogDirection::Ltr | Rtl)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .build_animated(arena, theme, open, anim_id)",
                        color: c.accent,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_comp = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DIALOG_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "ModalDialog and Modal compose a spring-animated backdrop scrim, header with optional icon/badge/close trigger, scrollable body slot, and split footer.",
                    comp_tree,
                ),
            )
        );
        let custom_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    // 2. Custom Close Button
                    Button(
                        "Share Link Dialog",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::DialogPreset(1)),
                    ),
                    Text(
                        "Replaces the default X icon with a custom Dismiss outline button via .custom_close(node).",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_custom = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DIALOG_CUSTOM_CLOSE,
                child: self.example_frame(
                    arena,
                    "Custom Close Button",
                    "Pass any custom NodeId to .custom_close(...) to override the default top-right close icon.",
                    custom_body,
                ),
            )
        );
        let no_close_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    // 3. No Close Button
                    Button(
                        "Open No-Close Dialog",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::DialogPreset(2)),
                    ),
                    Text(
                        "Sets .show_close_button(false) so dismissal is handled cleanly through footer actions.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_no_close = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DIALOG_NO_CLOSE,
                child: self.example_frame(
                    arena,
                    "No Close Button",
                    "Hide the corner close button when the user should acknowledge explicit footer actions.",
                    no_close_body,
                ),
            )
        );
        let sticky_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    // 4. Sticky Footer
                    Button(
                        "Open Sticky Footer Dialog",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::DialogPreset(3)),
                    ),
                    Text(
                        "Header and Accept/Close footer stay pinned while the terms body scrolls smoothly.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_sticky = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DIALOG_STICKY_FOOTER,
                child: self.example_frame(
                    arena,
                    "Sticky Footer",
                    "Combine .scroll_body(scroll_id, max_height) with .footer_actions(...) to keep CTAs visible at all times.",
                    sticky_body,
                ),
            )
        );
        let scroll_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    // 5. Scrollable Content
                    Button(
                        "Open Scrollable Content",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::DialogPreset(4)),
                    ),
                    Text(
                        "Long-form content clipped inside a smooth GPU vertical scroll viewport.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_scroll = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DIALOG_SCROLLABLE,
                child: self.example_frame(
                    arena,
                    "Scrollable Content",
                    "Bound dialog height with .scroll_body(...) so lengthy copy never overflows the viewport.",
                    scroll_body,
                ),
            )
        );
        let rtl_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    // 6. RTL
                    Button(
                        "Open RTL Dialog",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::DialogPreset(5)),
                    ),
                    Text(
                        "Mirrors header emblem, close button, form labels, and footer button order with DialogDirection::Rtl.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DIALOG_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Use .direction(DialogDirection::Rtl) for mirrored right-to-left dialog headers, fields, and footers.",
                    rtl_body,
                ),
            )
        );

        vec![
            sec_comp,
            sec_custom,
            sec_no_close,
            sec_sticky,
            sec_scroll,
            sec_rtl,
        ]
    }
}
