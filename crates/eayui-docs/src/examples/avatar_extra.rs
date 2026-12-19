use crate::previews::{
    AVATAR_PROFILES, avatar_badge_label, avatar_custom_badge, avatar_custom_tint, avatar_tint_label,
};
use crate::{ANCHOR_AVATAR_DROPDOWN, ANCHOR_AVATAR_POPUP, ANCHOR_AVATAR_RTL, DocsApp};
use eayui_components::{
    Avatar, AvatarBadge, AvatarDirection, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant,
    ControlSize, IconKind, Separator, UserTile,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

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
                    Avatar::new(p.name)
                        .avatar_size(AvatarSize::Default)
                        .image(AvatarImage::new(p.src, p.handle))
                        .fallback(AvatarFallback::new(p.initials))
                        .ring(true)
                        .direction(dir)
                        .popup_enabled(popup_on)
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(i)))
                        .build(arena, t)
                })
                .collect()
        };
        // 9. Dropdown (Avatar trigger opening a smooth spring-animated floating menu)
        let dd_trigger = Avatar::new(p0.name)
            .avatar_size(AvatarSize::Lg)
            .image(AvatarImage::new(p0.src, "@nannndev"))
            .fallback(AvatarFallback::new("ND"))
            .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarDropdownToggle))
            .build(arena, t);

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

        let mut dd_children = vec![dd_trigger];
        if self.preview.avatar_dropdown_open || dd_t > 0.02 {
            let menu_rows = [
                ("Profile", "Shift+P", false, 0u64),
                ("Billing", "Cmd+B", false, 1u64),
                ("Settings", "Cmd+,", false, 2u64),
                ("Log out", "Shift+Q", true, 3u64),
            ];
            let mut item_nodes = Vec::new();
            for (idx, (lbl, shortcut, destructive, offset)) in menu_rows.into_iter().enumerate() {
                if idx == 3 {
                    item_nodes.push(Separator::horizontal().build(arena, t));
                }
                let fg = if destructive { c.danger } else { c.text };
                let row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(10.0)
                    .py(6.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarDropdownItem(
                        offset as usize,
                    )))
                    .children([
                        text_medium(arena, lbl, fg, t.type_scale.small),
                        text_mono(arena, shortcut, c.text_muted, 10.0),
                    ])
                    .build(arena);
                item_nodes.push(row);
            }
            let menu_card = div()
                .col()
                .w(210.0)
                .gap(2.0)
                .p(4.0)
                .bg(c.surface)
                .border(1.0, c.border_strong)
                .rounded(t.radius.md)
                .shadow_md()
                .opacity(dd_t)
                .translate(0.0, (1.0 - dd_t) * -8.0)
                .children(item_nodes)
                .build(arena);
            dd_children.push(menu_card);
        }

        dd_children.push(
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([
                    text(
                        arena,
                        "Selected action:",
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                    Badge::new(self.preview.avatar_dropdown_selected)
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                ])
                .build(arena),
        );

        let dd_stack = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children(dd_children)
            .build(arena);
        let sec_dropdown = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_DROPDOWN)
            .child(self.example_frame(
                arena,
                "Dropdown",
                "Use Avatar directly as an interactive trigger for DropdownMenu (click the avatar to open).",
                dd_stack,
            ))
            .build(arena);

        // 10. RTL (Mirrored badge corner + RTL AvatarGroup stacking)
        let rtl_single = Avatar::new(p0.name)
            .avatar_size(AvatarSize::Lg)
            .image(AvatarImage::new(p0.src, "@nannndev"))
            .fallback(AvatarFallback::new("ND"))
            .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
            .direction(AvatarDirection::Rtl)
            .popup_enabled(popup_on)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
            .build(arena, t);
        let rtl_icon = Avatar::new(AVATAR_PROFILES[3].name)
            .avatar_size(AvatarSize::Lg)
            .image(AvatarImage::new(AVATAR_PROFILES[3].src, "@adalovelace"))
            .fallback(AvatarFallback::new("AL"))
            .badge(AvatarBadge::with_icon(IconKind::Plus))
            .direction(AvatarDirection::Rtl)
            .popup_enabled(popup_on)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)))
            .build(arena, t);
        let rtl_cnt = AvatarGroupCount::new("+3")
            .size(AvatarSize::Default)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)))
            .build(arena, t);
        let rtl_group = AvatarGroup::new(build_group_members(arena, AvatarDirection::Rtl))
            .item_size(AvatarSize::Default.px())
            .overlap(8.0)
            .direction(AvatarDirection::Rtl)
            .count(rtl_cnt)
            .build(arena);
        let rtl_row = div()
            .row()
            .items_center()
            .gap(t.space.xl)
            .children([rtl_single, rtl_icon, rtl_group])
            .build(arena);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_RTL)
            .child(self.example_frame(
                arena,
                "RTL (Right-to-Left)",
                "Set .direction(AvatarDirection::Rtl) to place AvatarBadge on the bottom-left and mirror AvatarGroup stacking.",
                rtl_row,
            ))
            .build(arena);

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
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .px(12.0)
                    .py(10.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([
                        av.build(arena, t),
                        text_medium(arena, prof.name, c.text, t.type_scale.caption),
                        text_mono(arena, prof.handle, c.text_muted, 10.0),
                    ])
                    .build(arena)
            })
            .collect::<Vec<_>>();

        let popup_controls_row1 = div()
            .row()
            .items_center()
            .justify_center()
            .gap(t.space.xs)
            .children([
                Button::new(if popup_on {
                    "Click Popup: On"
                } else {
                    "Click Popup: Off"
                })
                .variant(if popup_on {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarPopupToggle))
                .build(arena, t),
                Button::new(if is_disabled {
                    "Enable Avatars"
                } else {
                    "Disable Avatars"
                })
                .variant(if is_disabled {
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Outline
                })
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarDisabledToggle))
                .build(arena, t),
                Button::new(if self.preview.avatar_show_image {
                    "Image -> Fallback"
                } else {
                    "Fallback -> Image"
                })
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarImageToggle))
                .build(arena, t),
            ])
            .build(arena);

        let popup_controls_row2 = div()
            .row()
            .items_center()
            .justify_center()
            .gap(t.space.xs)
            .children([
                Button::new(match self.preview.avatar_shape {
                    AvatarShape::Circle => "Shape: Circle",
                    AvatarShape::RoundedSquare => "Shape: Rounded",
                })
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarShapeToggle))
                .build(arena, t),
                Button::new(format!(
                    "Badge: {}",
                    avatar_badge_label(self.preview.avatar_badge_mode)
                ))
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarBadgeCycle))
                .build(arena, t),
                Button::new(if self.preview.avatar_ring_enabled {
                    "Ring: On"
                } else {
                    "Ring: Off"
                })
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarRingToggle))
                .build(arena, t),
                Button::new(format!(
                    "Tint: {}",
                    avatar_tint_label(self.preview.avatar_tint_idx)
                ))
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarTintCycle))
                .build(arena, t),
            ])
            .build(arena);

        let popup_controls = div()
            .col()
            .items_center()
            .gap(t.space.xs)
            .children([popup_controls_row1, popup_controls_row2])
            .build(arena);

        let popup_stage = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([
                div()
                    .row()
                    .items_center()
                    .justify_center()
                    .gap(t.space.md)
                    .children(team_cards)
                    .build(arena),
                popup_controls,
            ])
            .build(arena);

        let sec_popup = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_POPUP)
            .child(self.example_frame(
                arena,
                "Smooth Detail Popup & Custom Properties",
                "Click any team avatar to launch the GPU spring-animated AvatarDetailPopup. Toggle popup enable/disable, avatar disable, shape, image/fallback, ring, badge, and custom tint live.",
                popup_stage,
            ))
            .build(arena);

        // UserTile bonus composition
        let tile = div()
            .w(240.0)
            .child(
                UserTile::new("nannndev")
                    .subtitle("github.com/Eay-Core/eayui")
                    .status(AvatarStatus::Online)
                    .bordered(true)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
                    .build(arena, t),
            )
            .build(arena);
        let sec_tile = self.example_frame(
            arena,
            "UserTile Composition",
            "Sidebar/header profile tile pairing Avatar, display name, and email (click to open detail popup).",
            tile,
        );

        vec![sec_dropdown, sec_rtl, sec_popup, sec_tile]
    }
}
