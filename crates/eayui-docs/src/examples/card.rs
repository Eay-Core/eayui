use crate::{
    ANCHOR_CARD_COMPOSITION, ANCHOR_CARD_IMAGE, ANCHOR_CARD_RTL, ANCHOR_CARD_SIZE,
    ANCHOR_CARD_SPACING, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, CardDirection, CardSize, ControlSize, Empty,
    IconKind, Separator,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono};

impl DocsApp {
    pub(super) fn examples_card(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Composition anatomy diagram
        let comp_lines = [
            "Card",
            "├── CardHeader",
            "│   ├── CardTitle",
            "│   ├── CardDescription",
            "│   └── CardAction",
            "├── CardContent",
            "└── CardFooter",
        ];
        let comp_tree = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(
                comp_lines
                    .into_iter()
                    .map(|ln| text_mono(arena, ln, c.text_secondary, t.type_scale.small)),
            )
            .build(arena);
        let sec_composition = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CARD_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "Structured Card anatomy composed natively in Rust via Card, CardHeader, CardTitle, CardDescription, CardAction, CardContent, and CardFooter.",
                comp_tree,
            ))
            .build(arena);

        // 2. Size: Default (16px) vs Sm (12px)
        let card_default = Card::new("Default Card")
            .description("Uses CardSize::Default (16px --card-spacing).")
            .action(
                Badge::new("default")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            )
            .child(text(
                arena,
                "Standard rhythm for dashboards, forms, and feature panels.",
                c.text_muted,
                t.type_scale.small,
            ))
            .footer(
                Button::new("Action")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            )
            .width(270.0)
            .build(arena, t);

        let card_sm = Card::new("Small Card")
            .description("Uses CardSize::Sm (12px --card-spacing).")
            .action(Badge::new("sm").tone(BadgeTone::Accent).build(arena, t))
            .size(CardSize::Sm)
            .child(text(
                arena,
                "Tighter padding and section gaps for dense inspector panels.",
                c.text_muted,
                t.type_scale.small,
            ))
            .footer(
                Button::new("Compact Action")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            )
            .width(270.0)
            .build(arena, t);

        let size_row = div()
            .row()
            .items_start()
            .gap(t.space.md)
            .children([card_default, card_sm])
            .build(arena);
        let sec_size = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CARD_SIZE)
            .child(self.example_frame(
                arena,
                "Size (Default vs Sm)",
                "Use .size(CardSize::Sm) for compact 12px spacing compared to the 16px default.",
                size_row,
            ))
            .build(arena);

        // 3. Custom Spacing (--card-spacing) & Edge-to-Edge content above footer
        let custom_spacing_card = Card::new("Custom Spacing (24px)")
            .description("Overrides --card-spacing via .spacing(24.0) for airy editorial layout.")
            .spacing(24.0)
            .child(text(
                arena,
                "Header inset, content inset, section gap, and footer padding all derive from one spacing value.",
                c.text_muted,
                t.type_scale.small,
            ))
            .footer(
                Button::new("Save Layout")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
            )
            .width(280.0)
            .build(arena, t);

        let bleed_rows = [
            ("GPU Pipeline", "wgpu WebGPU/WebGL2"),
            ("Layout Engine", "taffy Flexbox"),
            ("Text Shaper", "cosmic-text Atlas"),
        ];
        let mut bleed_items = Vec::new();
        for (idx, (k, v)) in bleed_rows.into_iter().enumerate() {
            if idx > 0 {
                bleed_items.push(Separator::horizontal().build(arena, t));
            }
            let row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(16.0)
                .py(10.0)
                .children([
                    text_medium(arena, k, c.text, t.type_scale.small),
                    text_mono(arena, v, c.text_muted, t.type_scale.caption),
                ])
                .build(arena);
            bleed_items.push(row);
        }
        let bleed_list = div()
            .col()
            .w_full()
            .bg(c.canvas)
            .children(bleed_items)
            .build(arena);

        let edge_card = Card::new("Edge-to-Edge Content")
            .description("Full-bleed rows flush with card borders and footer.")
            .header_border(true)
            .edge_to_edge(bleed_list)
            .footer(
                Button::new("View Details")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            )
            .width(280.0)
            .build(arena, t);

        let spacing_row = div()
            .row()
            .items_start()
            .gap(t.space.md)
            .children([custom_spacing_card, edge_card])
            .build(arena);
        let sec_spacing = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CARD_SPACING)
            .child(self.example_frame(
                arena,
                "Spacing & Edge-to-Edge",
                "Tune --card-spacing with .spacing(px) or bleed content flush to borders above a footer with .edge_to_edge(node).",
                spacing_row,
            ))
            .build(arena);

        // 4. Image / Media Card (flush top cover with pt-0)
        let cover_media = div()
            .col()
            .w_full()
            .h(132.0)
            .p(t.space.md)
            .justify_between()
            .bg(c.elevated)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        Badge::new("Featured")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                        text_mono(arena, "16:9 Cover", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .items_end()
                    .gap(8.0)
                    .children([
                        div()
                            .w(28.0)
                            .h(44.0)
                            .bg(c.accent)
                            .rounded(t.radius.sm)
                            .build(arena),
                        div()
                            .w(28.0)
                            .h(62.0)
                            .bg(c.border_strong)
                            .rounded(t.radius.sm)
                            .build(arena),
                        div()
                            .w(28.0)
                            .h(34.0)
                            .bg(c.border)
                            .rounded(t.radius.sm)
                            .build(arena),
                        div()
                            .w(28.0)
                            .h(54.0)
                            .bg(c.accent)
                            .rounded(t.radius.sm)
                            .build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let image_card = Card::new("Design systems meetup")
            .description("A practical talk on pure Rust GPU primitives, typography rhythm, and composable state.")
            .action(Badge::new("Event").tone(BadgeTone::Neutral).build(arena, t))
            .media(cover_media)
            .footer(
                Button::new("View Event")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
            )
            .width(340.0)
            .build(arena, t);
        let sec_image = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CARD_IMAGE)
            .child(self.example_frame(
                arena,
                "Image / Media Card",
                "Attach a top cover banner with .media(node) to render flush against top rounded corners (pt-0).",
                image_card,
            ))
            .build(arena);

        // 5. RTL Card (CardDirection::Rtl)
        let rtl_card = Card::new("RTL Card — Right-to-Left")
            .description("Header action flips to the left and content/footer align right-to-left.")
            .action(
                Button::new("Action")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            )
            .direction(CardDirection::Rtl)
            .child(text(
                arena,
                "Enable directional layout mirroring via .direction(CardDirection::Rtl).",
                c.text_muted,
                t.type_scale.small,
            ))
            .footer_children([
                Button::new("Confirm")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
                Button::new("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .width(360.0)
            .build(arena, t);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CARD_RTL)
            .child(self.example_frame(
                arena,
                "RTL Support",
                "Mirror header title/action ordering, content alignment, and footer buttons with CardDirection::Rtl.",
                rtl_card,
            ))
            .build(arena);

        // 6. Bonus Empty State Card
        let empty = Empty::new("No deployments yet")
            .description("Push a commit to main to trigger your first GPU WASM release.")
            .icon(IconKind::Plus)
            .actions([
                Button::new("Create Release")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
                Button::new("Read Docs")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena, t);
        let sec_empty = self.example_frame(
            arena,
            "Empty State Card (Empty)",
            "Structured Empty state with icon emblem, description, and CTA buttons.",
            empty,
        );

        vec![
            sec_composition,
            sec_size,
            sec_spacing,
            sec_image,
            sec_rtl,
            sec_empty,
        ]
    }
}
