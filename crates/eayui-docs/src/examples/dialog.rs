use crate::DocsApp;
use crate::anchors::{
    ANCHOR_DIALOG_COMPOSITION, ANCHOR_DIALOG_CUSTOM_CLOSE, ANCHOR_DIALOG_NO_CLOSE,
    ANCHOR_DIALOG_RTL, ANCHOR_DIALOG_SCROLLABLE, ANCHOR_DIALOG_STICKY_FOOTER,
};
use eayui_components::{Button, ButtonVariant, ControlSize};
use eayui_core::{NodeId, UiArena, div, text, text_mono};

impl DocsApp {
    pub(super) fn examples_dialog(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Composition
        let comp_tree = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_mono(
                    arena,
                    "ModalDialog::new(title, on_dismiss)",
                    c.text,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .description(subtitle)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .size(DialogSize::Sm | Md | Lg | Xl)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .show_close_button(bool) / .custom_close(node)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .scroll_body(scroll_id, max_height)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .direction(DialogDirection::Ltr | Rtl)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .build_animated(arena, theme, open, anim_id)",
                    c.accent,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let sec_comp = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DIALOG_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "ModalDialog and Modal compose a spring-animated backdrop scrim, header with optional icon/badge/close trigger, scrollable body slot, and split footer.",
                comp_tree,
            ))
            .build(arena);

        // 2. Custom Close Button
        let custom_btn = Button::new("Share Link Dialog")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogPreset(1)))
            .build(arena, t);
        let custom_hint = text(
            arena,
            "Replaces the default X icon with a custom Dismiss outline button via .custom_close(node).",
            c.text_muted,
            t.type_scale.caption,
        );
        let custom_body = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([custom_btn, custom_hint])
            .build(arena);
        let sec_custom = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DIALOG_CUSTOM_CLOSE)
            .child(self.example_frame(
                arena,
                "Custom Close Button",
                "Pass any custom NodeId to .custom_close(...) to override the default top-right close icon.",
                custom_body,
            ))
            .build(arena);

        // 3. No Close Button
        let no_close_btn = Button::new("Open No-Close Dialog")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogPreset(2)))
            .build(arena, t);
        let no_close_hint = text(
            arena,
            "Sets .show_close_button(false) so dismissal is handled cleanly through footer actions.",
            c.text_muted,
            t.type_scale.caption,
        );
        let no_close_body = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([no_close_btn, no_close_hint])
            .build(arena);
        let sec_no_close = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DIALOG_NO_CLOSE)
            .child(self.example_frame(
                arena,
                "No Close Button",
                "Hide the corner close button when the user should acknowledge explicit footer actions.",
                no_close_body,
            ))
            .build(arena);

        // 4. Sticky Footer
        let sticky_btn = Button::new("Open Sticky Footer Dialog")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogPreset(3)))
            .build(arena, t);
        let sticky_hint = text(
            arena,
            "Header and Accept/Close footer stay pinned while the terms body scrolls smoothly.",
            c.text_muted,
            t.type_scale.caption,
        );
        let sticky_body = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([sticky_btn, sticky_hint])
            .build(arena);
        let sec_sticky = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DIALOG_STICKY_FOOTER)
            .child(self.example_frame(
                arena,
                "Sticky Footer",
                "Combine .scroll_body(scroll_id, max_height) with .footer_actions(...) to keep CTAs visible at all times.",
                sticky_body,
            ))
            .build(arena);

        // 5. Scrollable Content
        let scroll_btn = Button::new("Open Scrollable Content")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogPreset(4)))
            .build(arena, t);
        let scroll_hint = text(
            arena,
            "Long-form content clipped inside a smooth GPU vertical scroll viewport.",
            c.text_muted,
            t.type_scale.caption,
        );
        let scroll_body = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([scroll_btn, scroll_hint])
            .build(arena);
        let sec_scroll = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DIALOG_SCROLLABLE)
            .child(self.example_frame(
                arena,
                "Scrollable Content",
                "Bound dialog height with .scroll_body(...) so lengthy copy never overflows the viewport.",
                scroll_body,
            ))
            .build(arena);

        // 6. RTL
        let rtl_btn = Button::new("Open RTL Dialog")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogPreset(5)))
            .build(arena, t);
        let rtl_hint = text(
            arena,
            "Mirrors header emblem, close button, form labels, and footer button order with DialogDirection::Rtl.",
            c.text_muted,
            t.type_scale.caption,
        );
        let rtl_body = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([rtl_btn, rtl_hint])
            .build(arena);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DIALOG_RTL)
            .child(self.example_frame(
                arena,
                "RTL",
                "Use .direction(DialogDirection::Rtl) for mirrored right-to-left dialog headers, fields, and footers.",
                rtl_body,
            ))
            .build(arena);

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
