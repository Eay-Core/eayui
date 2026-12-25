use crate::{
    ANCHOR_CARD_COMPOSITION, ANCHOR_CARD_IMAGE, ANCHOR_CARD_RTL, ANCHOR_CARD_SIZE,
    ANCHOR_CARD_SPACING, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, CardDirection, CardSize, ControlSize, Empty,
    IconKind, Separator, ui,
};
use eayui_core::{NodeId, UiArena};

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
        let comp_tree = ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    for ln in comp_lines.into_iter() {
                        Text(ln, color: c.text_secondary, size: t.type_scale.small, family: Mono)
                    }
                ],
            )
        );
        let sec_composition = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CARD_COMPOSITION,
                child: self.example_frame(
                arena,
                "Composition",
                "Structured Card anatomy composed natively in Rust via Card, CardHeader, CardTitle, CardDescription, CardAction, CardContent, and CardFooter.",
                comp_tree,
                ),
            )
        );

        let size_row = ui!(arena, t =>
            Row(
                items_start,
                gap: t.space.md,
                children: [
                    // 2. Size: Default (16px) vs Sm (12px)
                    Card(
                        "Default Card",
                        description: "Uses CardSize::Default (16px --card-spacing).",
                        action: Badge("default", tone: BadgeTone::Neutral),
                        child: Text(
                            "Standard rhythm for dashboards, forms, and feature panels.",
                            color: c.text_muted,
                            size: t.type_scale.small,
                        ),
                        footer: Button(
                            "Action",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                        width: 270.0,
                    ),
                    Card(
                        "Small Card",
                        description: "Uses CardSize::Sm (12px --card-spacing).",
                        action: Badge("sm", tone: BadgeTone::Accent),
                        size: CardSize::Sm,
                        child: Text(
                            "Tighter padding and section gaps for dense inspector panels.",
                            color: c.text_muted,
                            size: t.type_scale.small,
                        ),
                        footer: Button(
                            "Compact Action",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                        width: 270.0,
                    ),
                ],
            )
        );
        let sec_size = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CARD_SIZE,
                child: self.example_frame(
                arena,
                "Size (Default vs Sm)",
                "Use .size(CardSize::Sm) for compact 12px spacing compared to the 16px default.",
                size_row,
                ),
            )
        );

        let bleed_rows = [
            ("GPU Pipeline", "wgpu WebGPU/WebGL2"),
            ("Layout Engine", "taffy Flexbox"),
            ("Text Shaper", "cosmic-text Atlas"),
        ];

        let spacing_row = ui!(arena, t =>
            Row(
                items_start,
                gap: t.space.md,
                children: [
                    // 3. Custom Spacing (--card-spacing) & Edge-to-Edge content above footer
                    Card(
                        "Custom Spacing (24px)",
                        description: "Overrides --card-spacing via .spacing(24.0) for airy editorial layout.",
                        spacing: 24.0,
                        child: Text(
                            "Header inset, content inset, section gap, and footer padding all derive from one spacing value.",
                            color: c.text_muted,
                            size: t.type_scale.small,
                        ),
                        footer: Button(
                            "Save Layout",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        ),
                        width: 280.0,
                    ),
                    Card(
                        "Edge-to-Edge Content",
                        description: "Full-bleed rows flush with card borders and footer.",
                        header_border: true,
                        edge_to_edge: Column(
                            w_full,
                            bg: c.canvas,
                            children: [
                                for (idx, (k, v)) in bleed_rows.into_iter().enumerate() {
                                    if idx > 0 {
                                        Separator::horizontal()
                                    }
                                    let row = ui!(arena, t =>
                                        Row(
                                            w_full,
                                            items_center,
                                            justify_between,
                                            px: 16.0,
                                            py: 10.0,
                                            children: [
                                                Text(
                                                    k,
                                                    color: c.text,
                                                    size: t.type_scale.small,
                                                    weight: Medium,
                                                ),
                                                Text(
                                                    v,
                                                    color: c.text_muted,
                                                    size: t.type_scale.caption,
                                                    family: Mono,
                                                ),
                                            ],
                                        )
                                    );
                                    row,
                                }
                            ],
                        ),
                        footer: Button(
                            "View Details",
                            variant: ButtonVariant::Secondary,
                            size: ControlSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                        width: 280.0,
                    ),
                ],
            )
        );
        let sec_spacing = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CARD_SPACING,
                child: self.example_frame(
                    arena,
                    "Spacing & Edge-to-Edge",
                    "Tune --card-spacing with .spacing(px) or bleed content flush to borders above a footer with .edge_to_edge(node).",
                    spacing_row,
                ),
            )
        );

        // 4. Image / Media Card (flush top cover with pt-0)
        let cover_media = ui!(arena, t =>
            Column(
                w_full,
                h: 132.0,
                p: t.space.md,
                justify_between,
                bg: c.elevated,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        items_center,
                        children: [
                            Badge("Featured", tone: BadgeTone::Accent),
                            Text(
                                "16:9 Cover",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                                family: Mono,
                            ),
                        ],
                    ),
                    Row(
                        w_full,
                        items_end,
                        gap: 8.0,
                        children: [
                            Container(w: 28.0, h: 44.0, bg: c.accent, rounded: t.radius.sm),
                            Container(w: 28.0, h: 62.0, bg: c.border_strong, rounded: t.radius.sm),
                            Container(w: 28.0, h: 34.0, bg: c.border, rounded: t.radius.sm),
                            Container(w: 28.0, h: 54.0, bg: c.accent, rounded: t.radius.sm),
                        ],
                    ),
                ],
            )
        );

        let image_card = ui!(arena, t =>
            Card(
                "Design systems meetup",
                description: "A practical talk on pure Rust GPU primitives, typography rhythm, and composable state.",
                action: Badge("Event", tone: BadgeTone::Neutral),
                media: cover_media,
                footer: Button(
                    "View Event",
                    variant: ButtonVariant::Primary,
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                ),
                width: 340.0,
            )
        );
        let sec_image = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CARD_IMAGE,
                child: self.example_frame(
                    arena,
                    "Image / Media Card",
                    "Attach a top cover banner with .media(node) to render flush against top rounded corners (pt-0).",
                    image_card,
                ),
            )
        );

        // 5. RTL Card (CardDirection::Rtl)
        let rtl_card = ui!(arena, t =>
            Card(
                "RTL Card — Right-to-Left",
                description: "Header action flips to the left and content/footer align right-to-left.",
                action: Button(
                    "Action",
                    variant: ButtonVariant::Outline,
                    size: ControlSize::Sm,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                ),
                direction: CardDirection::Rtl,
                child: Text(
                    "Enable directional layout mirroring via .direction(CardDirection::Rtl).",
                    color: c.text_muted,
                    size: t.type_scale.small,
                ),
                footer_children: [
                    Button(
                        "Confirm",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    Button(
                        "Cancel",
                        variant: ButtonVariant::Ghost,
                        size: ControlSize::Sm,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
                width: 360.0,
            )
        );
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CARD_RTL,
                child: self.example_frame(
                    arena,
                    "RTL Support",
                    "Mirror header title/action ordering, content alignment, and footer buttons with CardDirection::Rtl.",
                    rtl_card,
                ),
            )
        );

        // 6. Bonus Empty State Card
        let empty = ui!(arena, t =>
            Empty(
                "No deployments yet",
                description: "Push a commit to main to trigger your first GPU WASM release.",
                icon: IconKind::Plus,
                actions: [
                    Button(
                        "Create Release",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    Button(
                        "Read Docs",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        );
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
