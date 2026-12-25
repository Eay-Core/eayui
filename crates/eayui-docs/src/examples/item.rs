//! Interactive hero preview and core examples for `/docs/components/item`.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::*;
use eayui_components::{
    AlertBanner, Avatar, AvatarGroup, Button, ButtonSize, ButtonVariant, ControlSize, Icon,
    IconKind, Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemSize, ItemTitle,
    ItemVariant, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

/// Hero preview matching shadcn Base-Nova `item-demo`.
pub(crate) fn build_item_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let c = &theme.colors;
    let s = &state.ig_item;
    let w = (arena.viewport_width - 540.0).clamp(300.0, 440.0);
    let action_lbl = if s.item_basic_clicks == 0 {
        "Action".to_string()
    } else {
        format!("Action ({})", s.item_basic_clicks)
    };

    ui!(arena, theme =>
        Column(
            w: w,
            gap: theme.space.sm,
            children: [
                Item(
                    variant: ItemVariant::Outline,
                    width: w,
                    content: ItemContent(
                        [
                            ItemTitle("Basic Item"),
                            ItemDescription("A simple item with title and description."),
                        ],
                    ),
                    actions: ItemActions(
                        [
                            Button(
                                action_lbl,
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Item(
                                    crate::ItemMsg::BasicAction,
                                )),
                            ),
                        ],
                    ),
                ),
                Item(
                    variant: ItemVariant::Outline,
                    size: ItemSize::Sm,
                    width: w,
                    media: ItemMedia(Icon(IconKind::Check, size: 15.0, color: c.success)),
                    content: ItemContent(
                        [
                            ItemTitle(
                                if s.item_verified_clicked {
                                    "Profile verification details opened."
                                } else {
                                    "Your profile has been verified."
                                },
                            ),
                        ],
                    ),
                    actions: ItemActions(
                        [Icon(IconKind::ChevronRight, size: 14.0, color: c.text_muted)],
                    ),
                    as_link: crate::Msg::Demo(crate::DemoMsg::Item(crate::ItemMsg::VerifiedClick)),
                ),
            ],
        )
    )
}

impl DocsApp {
    pub(crate) fn examples_item(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let mut cards = vec![
            self.item_ex_composition(arena),
            self.item_ex_vs_field(arena),
            self.item_ex_variant(arena),
            self.item_ex_size(arena),
            self.item_ex_icon(arena),
            self.item_ex_avatar(arena),
        ];
        cards.extend(self.examples_item_extra(arena));
        cards
    }

    fn item_ex_composition(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let tree = concat!(
            "ItemGroup\n",
            "├── Item (variant: Default | Outline | Muted, size: Default | Sm | Xs)\n",
            "│   ├── ItemHeader\n",
            "│   ├── ItemMedia (Default | Icon | Avatar | Image)\n",
            "│   ├── ItemContent\n",
            "│   │   ├── ItemTitle\n",
            "│   │   └── ItemDescription\n",
            "│   ├── ItemActions\n",
            "│   └── ItemFooter\n",
            "└── ItemSeparator"
        );
        let box_el = ui!(arena, t =>
            Column(
                w_full,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                child: Text(tree, color: c.text_secondary, size: t.type_scale.small, family: Mono),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Assemble Item rows flexibly with optional media, content, actions, headers, footers, and separators.",
                    box_el,
                ),
            )
        )
    }

    fn item_ex_vs_field(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let callout = ui!(arena, t =>
            AlertBanner(
                "Item vs Field",
                "Use Item to display rich content rows, media lists, notifications, and navigation cards. Use Field when building form inputs that require accessible labels, descriptions, and validation errors.",
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_VS_FIELD,
                child: self.example_frame(
                    arena,
                    "Item vs Field",
                    "Choose the right semantic container for display rows vs form controls.",
                    callout,
                ),
            )
        )
    }

    fn item_ex_variant(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let w = 400.0;

        let variants = [
            (
                ItemVariant::Default,
                "Default Variant",
                "Standard styling with subtle background and borders.",
            ),
            (
                ItemVariant::Outline,
                "Outline Variant",
                "Outlined style with clear borders and transparent background.",
            ),
            (
                ItemVariant::Muted,
                "Muted Variant",
                "Subdued appearance with muted colors for secondary content.",
            ),
        ];

        let body = ui!(arena, t =>
            Column(
                gap: t.space.sm,
                children: [
                    for (variant, title, desc) in variants.into_iter() {
                        Item(
                            variant: variant,
                            width: w,
                            content: ItemContent([ItemTitle(title), ItemDescription(desc)]),
                            actions: ItemActions(
                                [
                                    Button(
                                        "Open",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Item(
                                            crate::ItemMsg::BasicAction,
                                        )),
                                    ),
                                ],
                            ),
                        )
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_VARIANT,
                child: self.example_frame(
                    arena,
                    "Variant",
                    "Switch between Default, Outline, and Muted surface styles.",
                    body,
                ),
            )
        )
    }

    fn item_ex_size(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 400.0;

        let sizes = [
            (
                ItemSize::Default,
                "Default Size",
                "The standard size for most use cases.",
            ),
            (
                ItemSize::Sm,
                "Small Size",
                "A compact size for dense lists and sidebars.",
            ),
            (
                ItemSize::Xs,
                "Extra Small Size",
                "The most compact size available for tight menus.",
            ),
        ];

        let body = ui!(arena, t =>
            Column(
                gap: t.space.sm,
                children: [
                    for (sz, title, desc) in sizes.into_iter() {
                        Item(
                            variant: ItemVariant::Outline,
                            size: sz,
                            width: w,
                            media: ItemMedia(
                                Icon(IconKind::Folder, size: 15.0, color: c.text_secondary),
                            ),
                            content: ItemContent([ItemTitle(title), ItemDescription(desc)]),
                            actions: ItemActions(
                                [
                                    Icon(IconKind::ChevronRight, size: 14.0, color: c.text_muted),
                                ],
                            ),
                        )
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_SIZE,
                child: self.example_frame(
                    arena,
                    "Size",
                    "Adjust padding and gap density using ItemSize::Default, Sm, or Xs.",
                    body,
                ),
            )
        )
    }

    fn item_ex_icon(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 400.0;

        let media = ItemMedia::icon(IconKind::AlertTriangle)
            .tint(if s.item_security_enabled {
                c.success
            } else {
                c.warning
            })
            .build(arena, t);

        let item = ui!(arena, t =>
            Item(
                variant: ItemVariant::Outline,
                width: w,
                media: media,
                content: ItemContent(
                    [
                        ItemTitle("Security Alert"),
                        ItemDescription(
                            if s.item_security_enabled {
                                "Sign-in verified and trusted on this workstation."
                            } else {
                                "New login detected from an unknown device."
                            },
                        ),
                    ],
                ),
                actions: ItemActions(
                    [
                        Button(
                            if s.item_security_enabled { "Verified" } else { "Review" },
                            variant: if s.item_security_enabled {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Outline
                            },
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Item(
                                crate::ItemMsg::SecurityToggle,
                            )),
                        ),
                    ],
                ),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_ICON,
                child: self.example_frame(
                    arena,
                    "Icon",
                    "Use ItemMedia::icon(...) to render a framed GPU icon badge on the inline-start edge.",
                    item,
                ),
            )
        )
    }

    fn item_ex_avatar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let s = &self.preview.ig_item;
        let w = 400.0;

        // 1. Single Avatar item
        let av1 = ui!(arena, t => Avatar("Evil Rabbit", size: ControlSize::Md));

        // 2. AvatarGroup team item
        let grp = ui!(arena, t =>
            AvatarGroup(
                [
                    Avatar("CN", size: ControlSize::Sm),
                    Avatar("LR", size: ControlSize::Sm),
                    Avatar("ER", size: ControlSize::Sm),
                ],
            )
        );

        let body = ui!(arena, t =>
            Column(
                gap: t.space.sm,
                children: [
                    Item(
                        variant: ItemVariant::Outline,
                        width: w,
                        media: ItemMedia::avatar(av1).build(arena, t),
                        content: ItemContent(
                            [
                                ItemTitle("Evil Rabbit"),
                                ItemDescription("Last seen 5 months ago"),
                            ],
                        ),
                        actions: ItemActions(
                            [
                                Button(
                                    "",
                                    a11y_label: if s.item_avatar_invited[0] {
                                        "Invited Evil Rabbit"
                                    } else {
                                        "Invite Evil Rabbit"
                                    },
                                    leading_icon: if s.item_avatar_invited[0] {
                                        IconKind::Check
                                    } else {
                                        IconKind::Plus
                                    },
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::IconSm,
                                    rounded_full: true,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Item(
                                        crate::demo_msg::ItemMsg::Invite(0),
                                    )),
                                ),
                            ],
                        ),
                    ),
                    Item(
                        variant: ItemVariant::Outline,
                        width: w,
                        media: ItemMedia::avatar(grp).build(arena, t),
                        content: ItemContent(
                            [
                                ItemTitle("No Team Members"),
                                ItemDescription("Invite your team to collaborate on this project."),
                            ],
                        ),
                        actions: ItemActions(
                            [
                                Button(
                                    if s.item_avatar_invited[1] { "Invited" } else { "Invite" },
                                    variant: if s.item_avatar_invited[1] {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Item(
                                        crate::ItemMsg::Invite(1),
                                    )),
                                ),
                            ],
                        ),
                    ),
                    Text(
                        "Click the trailing action buttons to toggle invite states.",
                        color: t.colors.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_AVATAR,
                child: self.example_frame(
                    arena,
                    "Avatar",
                    "Pair ItemMedia::avatar(...) with single Avatar or stacked AvatarGroup nodes.",
                    body,
                ),
            )
        )
    }
}
