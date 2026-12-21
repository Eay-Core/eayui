//! Interactive hero preview and core examples for `/docs/components/item`.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::*;
use eayui_components::{
    AlertBanner, Avatar, AvatarGroup, Button, ButtonSize, ButtonVariant, ControlSize, Icon,
    IconKind, Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemSize, ItemTitle,
    ItemVariant,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_mono};

/// Hero preview matching shadcn Base-Nova `item-demo`.
pub(crate) fn build_item_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let c = &theme.colors;
    let s = &state.ig_item;
    let w = (arena.viewport_width - 540.0).clamp(300.0, 440.0);

    let basic_content = ItemContent::new([
        ItemTitle::new("Basic Item").build(arena, theme),
        ItemDescription::new("A simple item with title and description.").build(arena, theme),
    ])
    .build(arena);
    let action_lbl = if s.item_basic_clicks == 0 {
        "Action".to_string()
    } else {
        format!("Action ({})", s.item_basic_clicks)
    };
    let basic_actions = ItemActions::new([Button::new(action_lbl)
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
            crate::ItemMsg::BasicAction,
        )))
        .build(arena, theme)])
    .build(arena);
    let basic_item = Item::new()
        .variant(ItemVariant::Outline)
        .width(w)
        .content(basic_content)
        .actions(basic_actions)
        .build(arena, theme);

    let verified_icon = ItemMedia::new(
        Icon::new(IconKind::Check)
            .size(15.0)
            .color(c.success)
            .build(arena, theme),
    )
    .build(arena, theme);
    let verified_content = ItemContent::new([ItemTitle::new(if s.item_verified_clicked {
        "Profile verification details opened."
    } else {
        "Your profile has been verified."
    })
    .build(arena, theme)])
    .build(arena);
    let verified_actions = ItemActions::new([Icon::new(IconKind::ChevronRight)
        .size(14.0)
        .color(c.text_muted)
        .build(arena, theme)])
    .build(arena);
    let verified_item = Item::new()
        .variant(ItemVariant::Outline)
        .size(ItemSize::Sm)
        .width(w)
        .media(verified_icon)
        .content(verified_content)
        .actions(verified_actions)
        .as_link(crate::Msg::Demo(crate::DemoMsg::Item(
            crate::ItemMsg::VerifiedClick,
        )))
        .build(arena, theme);

    div()
        .col()
        .w(w)
        .gap(theme.space.sm)
        .children([basic_item, verified_item])
        .build(arena)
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
        let box_el = div()
            .col()
            .w_full()
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(text_mono(arena, tree, c.text_secondary, t.type_scale.small))
            .build(arena);

        let card = self.example_frame(
            arena,
            "Composition",
            "Assemble Item rows flexibly with optional media, content, actions, headers, footers, and separators.",
            box_el,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_COMPOSITION)
            .child(card)
            .build(arena)
    }

    fn item_ex_vs_field(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let callout = AlertBanner::new(
            "Item vs Field",
            "Use Item to display rich content rows, media lists, notifications, and navigation cards. Use Field when building form inputs that require accessible labels, descriptions, and validation errors.",
        )
        .build(arena, t);

        let card = self.example_frame(
            arena,
            "Item vs Field",
            "Choose the right semantic container for display rows vs form controls.",
            callout,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_VS_FIELD)
            .child(card)
            .build(arena)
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

        let rows: Vec<NodeId> = variants
            .into_iter()
            .map(|(variant, title, desc)| {
                let ct = ItemContent::new([
                    ItemTitle::new(title).build(arena, t),
                    ItemDescription::new(desc).build(arena, t),
                ])
                .build(arena);
                let act = ItemActions::new([Button::new("Open")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
                        crate::ItemMsg::BasicAction,
                    )))
                    .build(arena, t)])
                .build(arena);
                Item::new()
                    .variant(variant)
                    .width(w)
                    .content(ct)
                    .actions(act)
                    .build(arena, t)
            })
            .collect();

        let body = div().col().gap(t.space.sm).children(rows).build(arena);
        let card = self.example_frame(
            arena,
            "Variant",
            "Switch between Default, Outline, and Muted surface styles.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_VARIANT)
            .child(card)
            .build(arena)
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

        let rows: Vec<NodeId> = sizes
            .into_iter()
            .map(|(sz, title, desc)| {
                let media = ItemMedia::new(
                    Icon::new(IconKind::Folder)
                        .size(15.0)
                        .color(c.text_secondary)
                        .build(arena, t),
                )
                .build(arena, t);
                let ct = ItemContent::new([
                    ItemTitle::new(title).build(arena, t),
                    ItemDescription::new(desc).build(arena, t),
                ])
                .build(arena);
                let act = ItemActions::new([Icon::new(IconKind::ChevronRight)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t)])
                .build(arena);
                Item::new()
                    .variant(ItemVariant::Outline)
                    .size(sz)
                    .width(w)
                    .media(media)
                    .content(ct)
                    .actions(act)
                    .build(arena, t)
            })
            .collect();

        let body = div().col().gap(t.space.sm).children(rows).build(arena);
        let card = self.example_frame(
            arena,
            "Size",
            "Adjust padding and gap density using ItemSize::Default, Sm, or Xs.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_SIZE)
            .child(card)
            .build(arena)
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
        let ct = ItemContent::new([
            ItemTitle::new("Security Alert").build(arena, t),
            ItemDescription::new(if s.item_security_enabled {
                "Sign-in verified and trusted on this workstation."
            } else {
                "New login detected from an unknown device."
            })
            .build(arena, t),
        ])
        .build(arena);
        let act = ItemActions::new([Button::new(if s.item_security_enabled {
            "Verified"
        } else {
            "Review"
        })
        .variant(if s.item_security_enabled {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Outline
        })
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
            crate::ItemMsg::SecurityToggle,
        )))
        .build(arena, t)])
        .build(arena);

        let item = Item::new()
            .variant(ItemVariant::Outline)
            .width(w)
            .media(media)
            .content(ct)
            .actions(act)
            .build(arena, t);

        let card = self.example_frame(
            arena,
            "Icon",
            "Use ItemMedia::icon(...) to render a framed GPU icon badge on the inline-start edge.",
            item,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_ICON)
            .child(card)
            .build(arena)
    }

    fn item_ex_avatar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let s = &self.preview.ig_item;
        let w = 400.0;

        // 1. Single Avatar item
        let av1 = Avatar::new("Evil Rabbit")
            .size(ControlSize::Md)
            .build(arena, t);
        let ct1 = ItemContent::new([
            ItemTitle::new("Evil Rabbit").build(arena, t),
            ItemDescription::new("Last seen 5 months ago").build(arena, t),
        ])
        .build(arena);
        let act1 = ItemActions::new([Button::new("")
            .a11y_label(if s.item_avatar_invited[0] {
                "Invited Evil Rabbit"
            } else {
                "Invite Evil Rabbit"
            })
            .leading_icon(if s.item_avatar_invited[0] {
                IconKind::Check
            } else {
                IconKind::Plus
            })
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .rounded_full(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
                crate::demo_msg::ItemMsg::Invite(0),
            )))
            .build(arena, t)])
        .build(arena);
        let item1 = Item::new()
            .variant(ItemVariant::Outline)
            .width(w)
            .media(ItemMedia::avatar(av1).build(arena, t))
            .content(ct1)
            .actions(act1)
            .build(arena, t);

        // 2. AvatarGroup team item
        let grp = AvatarGroup::new([
            Avatar::new("CN").size(ControlSize::Sm).build(arena, t),
            Avatar::new("LR").size(ControlSize::Sm).build(arena, t),
            Avatar::new("ER").size(ControlSize::Sm).build(arena, t),
        ])
        .build(arena);
        let ct2 = ItemContent::new([
            ItemTitle::new("No Team Members").build(arena, t),
            ItemDescription::new("Invite your team to collaborate on this project.")
                .build(arena, t),
        ])
        .build(arena);
        let act2 = ItemActions::new([Button::new(if s.item_avatar_invited[1] {
            "Invited"
        } else {
            "Invite"
        })
        .variant(if s.item_avatar_invited[1] {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Outline
        })
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
            crate::ItemMsg::Invite(1),
        )))
        .build(arena, t)])
        .build(arena);
        let item2 = Item::new()
            .variant(ItemVariant::Outline)
            .width(w)
            .media(ItemMedia::avatar(grp).build(arena, t))
            .content(ct2)
            .actions(act2)
            .build(arena, t);

        let body = div()
            .col()
            .gap(t.space.sm)
            .children([
                item1,
                item2,
                text(
                    arena,
                    "Click the trailing action buttons to toggle invite states.",
                    t.colors.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);

        let card = self.example_frame(
            arena,
            "Avatar",
            "Pair ItemMedia::avatar(...) with single Avatar or stacked AvatarGroup nodes.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_AVATAR)
            .child(card)
            .build(arena)
    }
}
