use crate::previews::{
    AVATAR_PROFILES, avatar_badge_label, avatar_custom_badge, avatar_custom_tint, avatar_tint_label,
};
use crate::{ANCHOR_AVATAR_DROPDOWN, ANCHOR_AVATAR_POPUP, ANCHOR_AVATAR_RTL, DocsApp};
use eayui_components::{
    Avatar, AvatarBadge, AvatarDirection, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant,
    ControlSize, IconKind, Separator, UserTile, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    pub(super) fn examples_avatar_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let p0 = AVATAR_PROFILES[0];
        let p1 = AVATAR_PROFILES[1];
        let p2 = AVATAR_PROFILES[2];
        let p3 = AVATAR_PROFILES[3];
        let _ = (p1, p2, p3);
        let popup_on = self.preview.avatar_popup_enabled;
        let is_disabled = self.preview.avatar_disabled;
        let build_group_members = |arena: &mut UiArena, dir: AvatarDirection| -> Vec<NodeId> {
            [0usize, 1, 2]
                .into_iter()
                .map(|i| {
                    let p = AVATAR_PROFILES[i];
                    ui!(arena, t =>
                        Avatar(
                            p.name,
                            avatar_size: AvatarSize::Default,
                            image: AvatarImage::new(p.src, p.handle),
                            fallback: AvatarFallback::new(p.initials),
                            ring: true,
                            direction: dir,
                            popup_enabled: popup_on,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(i)),
                        )
                    )
                })
                .collect()
        };

        let dd_t = arena
            .animate_spring(
                0xA7A7_DD01,
                if self.preview.avatar_dropdown_open {
                    1.0
                } else {
                    0.0
                },
            )
            .clamp(0.0, 1.0);

        let dd_stack = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    // 9. Dropdown (Avatar trigger opening a smooth spring-animated floating menu)
                    Avatar(
                        p0.name,
                        avatar_size: AvatarSize::Lg,
                        image: AvatarImage::new(p0.src, "@nannndev"),
                        fallback: AvatarFallback::new("ND"),
                        badge: AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)),
                        on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarDropdownToggle),
                    ),
                    if self.preview.avatar_dropdown_open || dd_t > 0.02 {
                        let menu_rows = [
                            ("Profile", "Shift+P", false, 0u64),
                            ("Billing", "Cmd+B", false, 1u64),
                            ("Settings", "Cmd+,", false, 2u64),
                            ("Log out", "Shift+Q", true, 3u64),
                        ];
                        let menu_card = ui!(arena, t =>
                            Column(
                                w: 210.0,
                                gap: 2.0,
                                p: 4.0,
                                bg: c.surface,
                                border: (1.0, c.border_strong),
                                rounded: t.radius.md,
                                shadow_md,
                                opacity: dd_t,
                                translate: (0.0, (1.0 - dd_t) * -8.0),
                                children: [
                                    for (idx, (lbl, shortcut, destructive, offset)) in menu_rows.into_iter().enumerate() {
                                        if idx == 3 {
                                            Separator::horizontal()
                                        }
                                        let fg = if destructive { c.danger } else { c.text };
                                        let row = ui!(arena, t =>
                                            Row(
                                                w_full,
                                                items_center,
                                                justify_between,
                                                px: 10.0,
                                                py: 6.0,
                                                rounded: t.radius.sm,
                                                hover_bg: c.hover,
                                                on_click: crate::Msg::Preview(
                                                    crate::PreviewMsg::AvatarDropdownItem(
                                                        offset as usize,
                                                    ),
                                                ),
                                                children: [
                                                    Text(
                                                        lbl,
                                                        color: fg,
                                                        size: t.type_scale.small,
                                                        weight: Medium,
                                                    ),
                                                    Text(
                                                        shortcut,
                                                        color: c.text_muted,
                                                        size: 10.0,
                                                        family: Mono,
                                                    ),
                                                ],
                                            )
                                        );
                                        row,
                                    }
                                ],
                            )
                        );
                        menu_card
                    }
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            Text(
                                "Selected action:",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                            Badge(self.preview.avatar_dropdown_selected, tone: BadgeTone::Accent),
                        ],
                    ),
                ],
            )
        );
        let sec_dropdown = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_AVATAR_DROPDOWN,
                child: self.example_frame(
                    arena,
                    "Dropdown",
                    "Use Avatar directly as an interactive trigger for DropdownMenu (click the avatar to open).",
                    dd_stack,
                ),
            )
        );
        let rtl_row = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.xl,
                children: [
                    // 10. RTL (Mirrored badge corner + RTL AvatarGroup stacking)
                    Avatar(
                        p0.name,
                        avatar_size: AvatarSize::Lg,
                        image: AvatarImage::new(p0.src, "@nannndev"),
                        fallback: AvatarFallback::new("ND"),
                        badge: AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)),
                        direction: AvatarDirection::Rtl,
                        popup_enabled: popup_on,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)),
                    ),
                    Avatar(
                        AVATAR_PROFILES[3].name,
                        avatar_size: AvatarSize::Lg,
                        image: AvatarImage::new(AVATAR_PROFILES[3].src, "@adalovelace"),
                        fallback: AvatarFallback::new("AL"),
                        badge: AvatarBadge::with_icon(IconKind::Plus),
                        direction: AvatarDirection::Rtl,
                        popup_enabled: popup_on,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)),
                    ),
                    AvatarGroup(
                        build_group_members(arena, AvatarDirection::Rtl),
                        item_size: AvatarSize::Default.px(),
                        overlap: 8.0,
                        direction: AvatarDirection::Rtl,
                        count: AvatarGroupCount(
                            "+3",
                            size: AvatarSize::Default,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)),
                        ),
                    ),
                ],
            )
        );
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_AVATAR_RTL,
                child: self.example_frame(
                arena,
                "RTL (Right-to-Left)",
                "Set .direction(AvatarDirection::Rtl) to place AvatarBadge on the bottom-left and mirror AvatarGroup stacking.",
                rtl_row,
                ),
            )
        );

        // 11. Detail Popup & Custom Properties Playground
        let tint = avatar_custom_tint(self.preview.avatar_tint_idx);
        let team_cards = AVATAR_PROFILES
            .into_iter()
            .enumerate()
            .map(|(i, prof)| {
                let mut img =
                    AvatarImage::new(prof.src, prof.handle).loaded(self.preview.avatar_show_image);
                if let Some(col) = tint {
                    img = img.tint(col);
                }
                let mut av = Avatar::new(prof.name)
                    .avatar_size(AvatarSize::Lg)
                    .shape(self.preview.avatar_shape)
                    .image(img)
                    .fallback(AvatarFallback::new(prof.initials))
                    .ring(self.preview.avatar_ring_enabled)
                    .disabled(is_disabled)
                    .popup_enabled(popup_on)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(i)));
                if let Some(col) = tint {
                    av = av.ring_color(col);
                    if !self.preview.avatar_show_image {
                        av = av.bg(col.with_alpha(0.22));
                    }
                }
                if let Some(badge) = avatar_custom_badge(self.preview.avatar_badge_mode) {
                    av = av.badge(badge);
                }
                ui!(arena, t =>
                    Column(
                        items_center,
                        gap: 6.0,
                        px: 12.0,
                        py: 10.0,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            av,
                            Text(
                                prof.name,
                                color: c.text,
                                size: t.type_scale.caption,
                                weight: Medium,
                            ),
                            Text(prof.handle, color: c.text_muted, size: 10.0, family: Mono),
                        ],
                    )
                )
            })
            .collect::<Vec<_>>();

        let popup_stage = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    Row(items_center, justify_center, gap: t.space.md, children: [..team_cards]),
                    Column(
                        items_center,
                        gap: t.space.xs,
                        children: [
                            Row(
                                items_center,
                                justify_center,
                                gap: t.space.xs,
                                children: [
                                    Button(
                                        if popup_on {
                                            "Click Popup: On"
                                        } else {
                                            "Click Popup: Off"
                                        },
                                        variant: if popup_on {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(
                                            crate::PreviewMsg::AvatarPopupToggle,
                                        ),
                                    ),
                                    Button(
                                        if is_disabled {
                                            "Enable Avatars"
                                        } else {
                                            "Disable Avatars"
                                        },
                                        variant: if is_disabled {
                                            ButtonVariant::Danger
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(
                                            crate::PreviewMsg::AvatarDisabledToggle,
                                        ),
                                    ),
                                    Button(
                                        if self.preview.avatar_show_image {
                                            "Image -> Fallback"
                                        } else {
                                            "Fallback -> Image"
                                        },
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(
                                            crate::PreviewMsg::AvatarImageToggle,
                                        ),
                                    ),
                                ],
                            ),
                            Row(
                                items_center,
                                justify_center,
                                gap: t.space.xs,
                                children: [
                                    Button(
                                        match self.preview.avatar_shape {
                                            AvatarShape::Circle => "Shape: Circle",
                                            AvatarShape::RoundedSquare => "Shape: Rounded",
                                        },
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(
                                            crate::PreviewMsg::AvatarShapeToggle,
                                        ),
                                    ),
                                    Button(
                                        format!(
                                            "Badge: {}",
                                            avatar_badge_label(self.preview.avatar_badge_mode)
                                        ),
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarBadgeCycle),
                                    ),
                                    Button(
                                        if self.preview.avatar_ring_enabled {
                                            "Ring: On"
                                        } else {
                                            "Ring: Off"
                                        },
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarRingToggle),
                                    ),
                                    Button(
                                        format!(
                                            "Tint: {}",
                                            avatar_tint_label(self.preview.avatar_tint_idx)
                                        ),
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarTintCycle),
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        let sec_popup = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_AVATAR_POPUP,
                child: self.example_frame(
                    arena,
                    "Smooth Detail Popup & Custom Properties",
                    "Click any team avatar to launch the GPU spring-animated AvatarDetailPopup. Toggle popup enable/disable, avatar disable, shape, image/fallback, ring, badge, and custom tint live.",
                    popup_stage,
                ),
            )
        );

        // UserTile bonus composition
        let tile = ui!(arena, t =>
            Container(
                w: 240.0,
                child: UserTile(
                    "nannndev",
                    subtitle: "github.com/Eay-Core/eayui",
                    status: AvatarStatus::Online,
                    bordered: true,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)),
                ),
            )
        );
        let sec_tile = self.example_frame(
            arena,
            "UserTile Composition",
            "Sidebar/header profile tile pairing Avatar, display name, and email (click to open detail popup).",
            tile,
        );

        vec![sec_dropdown, sec_rtl, sec_popup, sec_tile]
    }
}
