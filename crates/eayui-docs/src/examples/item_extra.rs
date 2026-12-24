//! Additional interactive examples for `/docs/components/item`:
//! Image, Group, Header, Link, Dropdown, and RTL.

use crate::DocsApp;
use crate::anchors::*;
use eayui_components::{
    Avatar, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ControlSize, Icon, IconKind, Item,
    ItemActions, ItemContent, ItemDescription, ItemDirection, ItemFooter, ItemGroup, ItemHeader,
    ItemMedia, ItemSeparator, ItemSize, ItemTitle, ItemVariant, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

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
                let cover = ui!(arena, t =>
                    Column(
                        w: 40.0,
                        h: 40.0,
                        items_center,
                        justify_center,
                        bg: tint,
                        child: Text(
                            mono,
                            color: Rgba::rgba8(255, 255, 255, 255),
                            size: 12.0,
                            weight: SemiBold,
                        ),
                    )
                );
                let media = ItemMedia::image(cover)
                    .size(40.0)
                    .tint(tint)
                    .build(arena, t);
                let dur_node = if active {
                    ui!(arena, t => Badge("Playing", tone: BadgeTone::Accent))
                } else {
                    ui!(arena, t =>
                        Text(dur, color: c.text_muted, size: t.type_scale.caption, family: Mono)
                    )
                };
                ui!(arena, t =>
                    Item(
                        variant: if active { ItemVariant::Muted } else { ItemVariant::Outline },
                        width: w,
                        media: media,
                        content: ItemContent(
                            [ItemTitle(title, semibold: active), ItemDescription(sub)],
                        ),
                        actions: ItemActions([dur_node]),
                        as_link: crate::Msg::Demo(crate::DemoMsg::Item(crate::ItemMsg::Track(idx))),
                    )
                )
            })
            .collect();

        let grp = ui!(arena, t => ItemGroup(rows, gap: 8.0, width: w));
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_IMAGE,
                child: self.example_frame(
                    arena,
                    "Image",
                    "Use ItemMedia::image(...) for album covers, product thumbnails, or media previews.",
                    grp,
                ),
            )
        )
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
                children.push(ui!(arena, t => ItemSeparator()));
            }
            let av = ui!(arena, t => Avatar(initials, size: ControlSize::Md));
            let invited = s.item_avatar_invited[idx];
            children.push(ui!(arena, t =>
                Item(
                    media: ItemMedia::avatar(av).build(arena, t),
                    content: ItemContent([ItemTitle(name), ItemDescription(email)]),
                    actions: ItemActions(
                        [
                            Button(
                                "",
                                a11y_label: if invited {
                                    format!("Invited {name}")
                                } else {
                                    format!("Invite {name}")
                                },
                                leading_icon: if invited {
                                    IconKind::Check
                                } else {
                                    IconKind::Plus
                                },
                                variant: if invited {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                                size: ButtonSize::IconSm,
                                rounded_full: true,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Item(crate::ItemMsg::Invite(
                                    idx,
                                ))),
                            ),
                        ],
                    ),
                )
            ));
        }

        let grp = ui!(arena, t => ItemGroup(children, bordered: true, gap: 0.0, width: w));
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_GROUP,
                child: self.example_frame(
                arena,
                "Group",
                "Stack related Items inside ItemGroup separated by hairline ItemSeparator lines.",
                grp,
                ),
            )
        )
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

        let grid = ui!(arena, t =>
            Row(
                wrap,
                justify_center,
                gap: t.space.sm,
                children: [
                    for (name, desc, lat, bg) in models.into_iter() {
                        Item(
                            variant: ItemVariant::Outline,
                            width: 172.0,
                            header: ItemHeader(
                                Row(
                                    w_full,
                                    h: 68.0,
                                    items_center,
                                    justify_center,
                                    bg: bg,
                                    border: (1.0, c.border),
                                    rounded: t.radius.sm,
                                    child: Icon(
                                        IconKind::Sparkles,
                                        size: 20.0,
                                        color: c.text_secondary,
                                    ),
                                ),
                            ),
                            content: ItemContent(
                                [ItemTitle(name, semibold: true), ItemDescription(desc)],
                            ),
                            footer: ItemFooter(
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    children: [
                                        Text(
                                            lat,
                                            color: c.text_muted,
                                            size: t.type_scale.caption,
                                            family: Mono,
                                        ),
                                        Badge("Ready", tone: BadgeTone::Neutral),
                                    ],
                                ),
                            ),
                        )
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_HEADER,
                child: self.example_frame(
                    arena,
                    "Header",
                    "Use ItemHeader and ItemFooter to place full-width artwork above and metadata below ItemContent.",
                    grid,
                ),
            )
        )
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

        let body = ui!(arena, t =>
            Column(
                gap: t.space.sm,
                children: [
                    for (i, (title, desc, ic)) in links.into_iter().enumerate() {
                        Item(
                            variant: ItemVariant::Outline,
                            width: w,
                            content: ItemContent([ItemTitle(title), ItemDescription(desc)]),
                            actions: ItemActions([Icon(ic, size: 14.0, color: c.text_muted)]),
                            as_link: crate::Msg::Demo(crate::DemoMsg::Item(crate::ItemMsg::Link(i))),
                        )
                    }
                    if !s.item_last_link.is_empty() {
                        Text(
                            format!("Navigated to: {}", s.item_last_link),
                            color: c.accent,
                            size: t.type_scale.caption,
                        )
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_LINK,
                child: self.example_frame(
                    arena,
                    "Link",
                    "Call Item::as_link(action_id) to apply interactive hover and click semantics to the entire row.",
                    body,
                ),
            )
        )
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

        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.xs,
                children: [
                    Button(
                        format!("Select: {active_name}"),
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        trailing_icon: IconKind::ChevronDown,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Item(crate::ItemMsg::DdToggle)),
                    ),
                    if s.item_dropdown_open {
                        let rows: Vec<NodeId> = people
                            .into_iter()
                            .enumerate()
                            .map(|(idx, (name, email, initials))| {
                                let selected = s.item_dropdown_selected == idx;
                                let av = ui!(arena, t => Avatar(initials, size: ControlSize::Sm));
                                let ct = ui!(arena, t =>
                                    ItemContent([ItemTitle(name), ItemDescription(email)])
                                );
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
                                    let chk = ui!(arena, t =>
                                        ItemActions(
                                            [
                                                Icon(IconKind::Check, size: 13.0, color: c.accent),
                                            ],
                                        )
                                    );
                                    builder = builder.actions(chk);
                                }
                                builder.build(arena, t)
                            })
                            .collect();
                        let popover = ui!(arena, t =>
                            Column(
                                w: 280.0,
                                p: 4.0,
                                gap: 2.0,
                                bg: c.surface,
                                border: (1.0, c.border_strong),
                                rounded: t.radius.md,
                                children: [..rows],
                            )
                        );
                        popover
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_DROPDOWN,
                child: self.example_frame(
                arena,
                "Dropdown",
                "Embed compact ItemSize::Xs rows inside a dropdown menu for rich profile pickers.",
                body,
                ),
            )
        )
    }

    fn item_ex_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 400.0;

        let media = ItemMedia::icon(IconKind::Info).build(arena, t);

        let body = ui!(arena, t =>
            Column(
                gap: t.space.sm,
                children: [
                    Item(
                        variant: ItemVariant::Outline,
                        direction: ItemDirection::Rtl,
                        width: w,
                        media: media,
                        content: ItemContent(
                            [
                                ItemTitle("العنصر الأساسي"),
                                ItemDescription(
                                    "عنصر مرن لعرض العنوان والوصف والإجراءات باللغة العربية.",
                                ),
                            ],
                            rtl: true,
                        ),
                        actions: ItemActions(
                            [
                                Button(
                                    "إجراء",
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
                        direction: ItemDirection::Rtl,
                        width: w,
                        media: ItemMedia(Icon(IconKind::Check, size: 15.0, color: c.success)),
                        content: ItemContent([ItemTitle("تم التحقق من ملفك الشخصي.")], rtl: true),
                        actions: ItemActions(
                            [Icon(IconKind::ChevronLeft, size: 14.0, color: c.text_muted)],
                        ),
                        as_link: crate::Msg::Demo(crate::DemoMsg::Item(crate::ItemMsg::VerifiedClick)),
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_ITEM_RTL,
                child: self.example_frame(
                arena,
                "RTL",
                "ItemDirection::Rtl mirrors media to the right edge, right-aligns ItemContent, and places actions on the left.",
                body,
                ),
            )
        )
    }
}
