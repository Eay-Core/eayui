//! Additional interactive examples for `/docs/components/item`:
//! Image, Group, Header, Link, Dropdown, and RTL.

use crate::DocsApp;
use crate::anchors::*;
use eayui_components::{
    Avatar, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ControlSize, Icon, IconKind, Item,
    ItemActions, ItemContent, ItemDescription, ItemDirection, ItemFooter, ItemGroup, ItemHeader,
    ItemMedia, ItemSeparator, ItemSize, ItemTitle, ItemVariant,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_mono, text_semibold};

impl DocsApp {
    pub(super) fn examples_item_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.item_ex_image(arena),
            self.item_ex_group(arena),
            self.item_ex_header(arena),
            self.item_ex_link(arena),
            self.item_ex_dropdown(arena),
            self.item_ex_rtl(arena),
        ]
    }

    fn item_ex_image(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 400.0;

        let tracks = [
            (
                "Midnight City Lights",
                "Neon Dreams — Electric Nights",
                "3:45",
                Rgba::rgba8(59, 130, 246, 220),
                "MC",
            ),
            (
                "Coffee Shop Conversations",
                "The Morning Brew — Urban Stories",
                "4:05",
                Rgba::rgba8(245, 158, 11, 220),
                "CS",
            ),
            (
                "Digital Rain",
                "Cyber Symphony — Binary Beats",
                "3:30",
                Rgba::rgba8(139, 92, 246, 220),
                "DR",
            ),
        ];

        let rows: Vec<NodeId> = tracks
            .into_iter()
            .enumerate()
            .map(|(idx, (title, sub, dur, tint, mono))| {
                let active = s.item_active_track == idx;
                let cover = div()
                    .col()
                    .w(40.0)
                    .h(40.0)
                    .items_center()
                    .justify_center()
                    .bg(tint)
                    .child(text_semibold(
                        arena,
                        mono,
                        Rgba::rgba8(255, 255, 255, 255),
                        12.0,
                    ))
                    .build(arena);
                let media = ItemMedia::image(cover)
                    .size(40.0)
                    .tint(tint)
                    .build(arena, t);
                let ct = ItemContent::new([
                    ItemTitle::new(title).semibold(active).build(arena, t),
                    ItemDescription::new(sub).build(arena, t),
                ])
                .build(arena);
                let dur_node = if active {
                    Badge::new("Playing")
                        .tone(BadgeTone::Accent)
                        .build(arena, t)
                } else {
                    text_mono(arena, dur, c.text_muted, t.type_scale.caption)
                };
                let act = ItemActions::new([dur_node]).build(arena);
                Item::new()
                    .variant(if active {
                        ItemVariant::Muted
                    } else {
                        ItemVariant::Outline
                    })
                    .width(w)
                    .media(media)
                    .content(ct)
                    .actions(act)
                    .as_link(crate::Msg::Demo(crate::DemoMsg::Item(
                        crate::ItemMsg::Track(idx),
                    )))
                    .build(arena, t)
            })
            .collect();

        let grp = ItemGroup::new(rows).gap(8.0).width(w).build(arena, t);
        let card = self.example_frame(
            arena,
            "Image",
            "Use ItemMedia::image(...) for album covers, product thumbnails, or media previews.",
            grp,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_IMAGE)
            .child(card)
            .build(arena)
    }

    fn item_ex_group(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let s = &self.preview.ig_item;
        let w = 400.0;

        let people = [
            ("nannndev", "github.com/Eay-Core/eayui", "ND"),
            ("maxleiter", "@maxleiter", "ML"),
            ("evilrabbit", "@evilrabbit", "ER"),
        ];

        let mut children = Vec::new();
        for (idx, (name, email, initials)) in people.into_iter().enumerate() {
            if idx > 0 {
                children.push(ItemSeparator::new().build(arena, t));
            }
            let av = Avatar::new(initials).size(ControlSize::Md).build(arena, t);
            let ct = ItemContent::new([
                ItemTitle::new(name).build(arena, t),
                ItemDescription::new(email).build(arena, t),
            ])
            .build(arena);
            let invited = s.item_avatar_invited[idx];
            let act = ItemActions::new([Button::new("")
                .a11y_label(if invited {
                    format!("Invited {name}")
                } else {
                    format!("Invite {name}")
                })
                .leading_icon(if invited {
                    IconKind::Check
                } else {
                    IconKind::Plus
                })
                .variant(if invited {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::IconSm)
                .rounded_full(true)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
                    crate::ItemMsg::Invite(idx),
                )))
                .build(arena, t)])
            .build(arena);
            children.push(
                Item::new()
                    .media(ItemMedia::avatar(av).build(arena, t))
                    .content(ct)
                    .actions(act)
                    .build(arena, t),
            );
        }

        let grp = ItemGroup::new(children)
            .bordered(true)
            .gap(0.0)
            .width(w)
            .build(arena, t);

        let card = self.example_frame(
            arena,
            "Group",
            "Stack related Items inside ItemGroup separated by hairline ItemSeparator lines.",
            grp,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_GROUP)
            .child(card)
            .build(arena)
    }

    fn item_ex_header(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let models = [
            (
                "v0-1.5-sm",
                "Everyday tasks and UI generation.",
                "48ms",
                Rgba::rgba8(56, 189, 248, 45),
            ),
            (
                "v0-1.5-lg",
                "Advanced thinking and reasoning.",
                "112ms",
                Rgba::rgba8(168, 85, 247, 45),
            ),
            (
                "v0-2.0-pro",
                "Open source model for code & UI.",
                "74ms",
                Rgba::rgba8(34, 197, 94, 45),
            ),
        ];

        let cards: Vec<NodeId> = models
            .into_iter()
            .map(|(name, desc, lat, bg)| {
                let banner = div()
                    .row()
                    .w_full()
                    .h(68.0)
                    .items_center()
                    .justify_center()
                    .bg(bg)
                    .border(1.0, c.border)
                    .rounded(t.radius.sm)
                    .child(
                        Icon::new(IconKind::Sparkles)
                            .size(20.0)
                            .color(c.text_secondary)
                            .build(arena, t),
                    )
                    .build(arena);
                let hdr = ItemHeader::new(banner).build(arena);
                let ct = ItemContent::new([
                    ItemTitle::new(name).semibold(true).build(arena, t),
                    ItemDescription::new(desc).build(arena, t),
                ])
                .build(arena);
                let ftr = ItemFooter::new(
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .children([
                            text_mono(arena, lat, c.text_muted, t.type_scale.caption),
                            Badge::new("Ready").tone(BadgeTone::Neutral).build(arena, t),
                        ])
                        .build(arena),
                )
                .build(arena);

                Item::new()
                    .variant(ItemVariant::Outline)
                    .width(172.0)
                    .header(hdr)
                    .content(ct)
                    .footer(ftr)
                    .build(arena, t)
            })
            .collect();

        let grid = div()
            .row()
            .wrap()
            .justify_center()
            .gap(t.space.sm)
            .children(cards)
            .build(arena);

        let card = self.example_frame(
            arena,
            "Header",
            "Use ItemHeader and ItemFooter to place full-width artwork above and metadata below ItemContent.",
            grid,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_HEADER)
            .child(card)
            .build(arena)
    }

    fn item_ex_link(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 400.0;

        let links = [
            (
                "Visit our documentation",
                "Learn how to get started with our GPU components.",
                IconKind::ChevronRight,
            ),
            (
                "External resource",
                "Opens in a new tab with security attributes.",
                IconKind::ArrowRight,
            ),
        ];

        let mut rows: Vec<NodeId> = links
            .into_iter()
            .enumerate()
            .map(|(i, (title, desc, ic))| {
                let ct = ItemContent::new([
                    ItemTitle::new(title).build(arena, t),
                    ItemDescription::new(desc).build(arena, t),
                ])
                .build(arena);
                let act = ItemActions::new([Icon::new(ic)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t)])
                .build(arena);
                Item::new()
                    .variant(ItemVariant::Outline)
                    .width(w)
                    .content(ct)
                    .actions(act)
                    .as_link(crate::Msg::Demo(crate::DemoMsg::Item(
                        crate::ItemMsg::Link(i),
                    )))
                    .build(arena, t)
            })
            .collect();

        if !s.item_last_link.is_empty() {
            rows.push(text(
                arena,
                format!("Navigated to: {}", s.item_last_link),
                c.accent,
                t.type_scale.caption,
            ));
        }

        let body = div().col().gap(t.space.sm).children(rows).build(arena);
        let card = self.example_frame(
            arena,
            "Link",
            "Call Item::as_link(action_id) to apply interactive hover and click semantics to the entire row.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_LINK)
            .child(card)
            .build(arena)
    }

    fn item_ex_dropdown(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let people = [
            ("nannndev", "github.com/Eay-Core/eayui", "ND"),
            ("maxleiter", "@maxleiter", "ML"),
            ("evilrabbit", "@evilrabbit", "ER"),
        ];
        let active_name = people[s.item_dropdown_selected.min(people.len() - 1)].0;

        let trigger = Button::new(format!("Select: {active_name}"))
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .trailing_icon(IconKind::ChevronDown)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
                crate::ItemMsg::DdToggle,
            )))
            .build(arena, t);

        let mut parts = vec![trigger];
        if s.item_dropdown_open {
            let rows: Vec<NodeId> = people
                .into_iter()
                .enumerate()
                .map(|(idx, (name, email, initials))| {
                    let selected = s.item_dropdown_selected == idx;
                    let av = Avatar::new(initials).size(ControlSize::Sm).build(arena, t);
                    let ct = ItemContent::new([
                        ItemTitle::new(name).build(arena, t),
                        ItemDescription::new(email).build(arena, t),
                    ])
                    .build(arena);
                    let mut builder = Item::new()
                        .size(ItemSize::Xs)
                        .variant(if selected {
                            ItemVariant::Muted
                        } else {
                            ItemVariant::Default
                        })
                        .media(ItemMedia::avatar(av).build(arena, t))
                        .content(ct)
                        .as_link(crate::Msg::Demo(crate::DemoMsg::Item(
                            crate::ItemMsg::DdOpt(idx),
                        )));
                    if selected {
                        let chk = ItemActions::new([Icon::new(IconKind::Check)
                            .size(13.0)
                            .color(c.accent)
                            .build(arena, t)])
                        .build(arena);
                        builder = builder.actions(chk);
                    }
                    builder.build(arena, t)
                })
                .collect();

            let popover = div()
                .col()
                .w(280.0)
                .p(4.0)
                .gap(2.0)
                .bg(c.surface)
                .border(1.0, c.border_strong)
                .rounded(t.radius.md)
                .children(rows)
                .build(arena);
            parts.push(popover);
        }

        let body = div()
            .col()
            .items_center()
            .gap(t.space.xs)
            .children(parts)
            .build(arena);

        let card = self.example_frame(
            arena,
            "Dropdown",
            "Embed compact ItemSize::Xs rows inside a dropdown menu for rich profile pickers.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_DROPDOWN)
            .child(card)
            .build(arena)
    }

    fn item_ex_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 400.0;

        let media = ItemMedia::icon(IconKind::Info).build(arena, t);
        let ct = ItemContent::new([
            ItemTitle::new("العنصر الأساسي").build(arena, t),
            ItemDescription::new("عنصر مرن لعرض العنوان والوصف والإجراءات باللغة العربية.")
                .build(arena, t),
        ])
        .rtl(true)
        .build(arena);
        let act = ItemActions::new([Button::new("إجراء")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Item(
                crate::ItemMsg::BasicAction,
            )))
            .build(arena, t)])
        .build(arena);
        let rtl_card = Item::new()
            .variant(ItemVariant::Outline)
            .direction(ItemDirection::Rtl)
            .width(w)
            .media(media)
            .content(ct)
            .actions(act)
            .build(arena, t);

        let verified = Item::new()
            .variant(ItemVariant::Outline)
            .size(ItemSize::Sm)
            .direction(ItemDirection::Rtl)
            .width(w)
            .media(
                ItemMedia::new(
                    Icon::new(IconKind::Check)
                        .size(15.0)
                        .color(c.success)
                        .build(arena, t),
                )
                .build(arena, t),
            )
            .content(
                ItemContent::new([ItemTitle::new("تم التحقق من ملفك الشخصي.").build(arena, t)])
                    .rtl(true)
                    .build(arena),
            )
            .actions(
                ItemActions::new([Icon::new(IconKind::ChevronLeft)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t)])
                .build(arena),
            )
            .as_link(crate::Msg::Demo(crate::DemoMsg::Item(
                crate::ItemMsg::VerifiedClick,
            )))
            .build(arena, t);

        let body = div()
            .col()
            .gap(t.space.sm)
            .children([rtl_card, verified])
            .build(arena);

        let card = self.example_frame(
            arena,
            "RTL",
            "ItemDirection::Rtl mirrors media to the right edge, right-aligns ItemContent, and places actions on the left.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_ITEM_RTL)
            .child(card)
            .build(arena)
    }
}
