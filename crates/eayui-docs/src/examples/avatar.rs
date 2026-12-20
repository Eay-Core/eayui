use crate::previews::AVATAR_PROFILES;
use crate::{
    ANCHOR_AVATAR_BADGE, ANCHOR_AVATAR_BADGE_ICON, ANCHOR_AVATAR_BASIC, ANCHOR_AVATAR_COMPOSITION,
    ANCHOR_AVATAR_GROUP, ANCHOR_AVATAR_GROUP_COUNT, ANCHOR_AVATAR_GROUP_ICON, ANCHOR_AVATAR_SIZES,
    DocsApp,
};
use eayui_components::{
    Avatar, AvatarBadge, AvatarDirection, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarSize, IconKind,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_mono};

impl DocsApp {
    pub(super) fn examples_avatar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let popup_on = self.preview.avatar_popup_enabled;
        let is_disabled = self.preview.avatar_disabled;

        // 1. Composition diagrams (Avatar & AvatarGroup)
        let avatar_tree = [
            "Avatar",
            "├── AvatarImage (GPU portrait)",
            "├── AvatarFallback (initials)",
            "└── AvatarBadge (dot or IconKind)",
        ]
        .into_iter()
        .map(|l| text_mono(arena, l, c.text, t.type_scale.small))
        .collect::<Vec<_>>();
        let group_tree = [
            "AvatarGroup",
            "├── Avatar (Image + Fallback + Badge)",
            "├── Avatar (Image + Fallback + Badge)",
            "└── AvatarGroupCount (+3 or IconKind)",
        ]
        .into_iter()
        .map(|l| text_mono(arena, l, c.text, t.type_scale.small))
        .collect::<Vec<_>>();
        let comp_box = div()
            .row()
            .w_full()
            .gap(t.space.md)
            .children([
                div()
                    .col()
                    .grow(1.0)
                    .gap(4.0)
                    .p(t.space.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children(avatar_tree)
                    .build(arena),
                div()
                    .col()
                    .grow(1.0)
                    .gap(4.0)
                    .p(t.space.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children(group_tree)
                    .build(arena),
            ])
            .build(arena);
        let sec_comp = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "Use Avatar with AvatarImage, AvatarFallback, and AvatarBadge, or stack them in AvatarGroup with AvatarGroupCount.",
                comp_box,
            ))
            .build(arena);

        // 2. Basic (Image + Fallback side-by-side)
        let p0 = AVATAR_PROFILES[0];
        let basic_img = Avatar::new(p0.name)
            .avatar_size(AvatarSize::Default)
            .image(AvatarImage::new(p0.src, p0.handle).loaded(true))
            .fallback(AvatarFallback::new(p0.initials))
            .popup_enabled(popup_on)
            .disabled(is_disabled)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
            .build(arena, t);
        let basic_fb = Avatar::new(p0.name)
            .avatar_size(AvatarSize::Default)
            .image(AvatarImage::new(p0.src, p0.handle).loaded(false))
            .fallback(AvatarFallback::new(p0.initials))
            .popup_enabled(popup_on)
            .disabled(is_disabled)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
            .build(arena, t);
        let basic_row = div()
            .row()
            .items_center()
            .gap(t.space.xl)
            .children([
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        basic_img,
                        text(arena, "Image", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        basic_fb,
                        text(arena, "Fallback", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
            ])
            .build(arena);
        let sec_basic = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_BASIC)
            .child(self.example_frame(
                arena,
                "Basic",
                "A basic avatar component with an image and automatic initials fallback (click to view details).",
                basic_row,
            ))
            .build(arena);

        // 3. Badge (custom colored AvatarBadge)
        let badge_row = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([
                Avatar::new(AVATAR_PROFILES[0].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[0].src, "@nannndev"))
                    .fallback(AvatarFallback::new("ND"))
                    .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
                    .popup_enabled(popup_on)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
                    .build(arena, t),
                Avatar::new(AVATAR_PROFILES[1].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[1].src, "@maxleiter"))
                    .fallback(AvatarFallback::new("LR"))
                    .badge(AvatarBadge::new().bg(Rgba::rgba8(245, 158, 11, 255)))
                    .popup_enabled(popup_on)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(1)))
                    .build(arena, t),
                Avatar::new(AVATAR_PROFILES[2].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[2].src, "@evilrabbit"))
                    .fallback(AvatarFallback::new("ER"))
                    .badge(AvatarBadge::new().bg(Rgba::rgba8(239, 68, 68, 255)))
                    .popup_enabled(popup_on)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(2)))
                    .build(arena, t),
            ])
            .build(arena);
        let sec_badge = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_BADGE)
            .child(self.example_frame(
                arena,
                "Badge",
                "Use AvatarBadge positioned at the bottom-right with custom colors such as green-600, amber, or danger.",
                badge_row,
            ))
            .build(arena);

        // 4. Badge with Icon
        let badge_icon_row = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([
                Avatar::new(AVATAR_PROFILES[0].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[0].src, "@nannndev"))
                    .fallback(AvatarFallback::new("ND"))
                    .badge(AvatarBadge::with_icon(IconKind::Plus))
                    .popup_enabled(popup_on)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
                    .build(arena, t),
                Avatar::new(AVATAR_PROFILES[3].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[3].src, "@adalovelace"))
                    .fallback(AvatarFallback::new("AL"))
                    .badge(
                        AvatarBadge::with_icon(IconKind::Check)
                            .bg(Rgba::rgba8(22, 163, 74, 255))
                            .fg(Rgba::rgba8(255, 255, 255, 255)),
                    )
                    .popup_enabled(popup_on)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)))
                    .build(arena, t),
                Avatar::new(AVATAR_PROFILES[2].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[2].src, "@evilrabbit"))
                    .fallback(AvatarFallback::new("ER"))
                    .badge(
                        AvatarBadge::with_icon(IconKind::Sparkles)
                            .bg(Rgba::rgba8(139, 92, 246, 255))
                            .fg(Rgba::rgba8(255, 255, 255, 255)),
                    )
                    .popup_enabled(popup_on)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(2)))
                    .build(arena, t),
            ])
            .build(arena);
        let sec_badge_icon = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_BADGE_ICON)
            .child(self.example_frame(
                arena,
                "Badge with Icon",
                "Embed crisp GPU vector icons (Plus, Check, Sparkles) inside AvatarBadge.",
                badge_icon_row,
            ))
            .build(arena);

        // Helper for overlapping 3-member group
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

        // 5. Avatar Group
        let grp_basic = AvatarGroup::new(build_group_members(arena, AvatarDirection::Ltr))
            .item_size(AvatarSize::Default.px())
            .overlap(8.0)
            .build(arena);
        let sec_group = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_GROUP)
            .child(self.example_frame(
                arena,
                "Avatar Group",
                "Stack overlapping avatars cleanly with AvatarGroup; click any member to inspect their detail popup.",
                grp_basic,
            ))
            .build(arena);

        // 6. Avatar Group Count
        let cnt_text = AvatarGroupCount::new("+3")
            .size(AvatarSize::Default)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)))
            .build(arena, t);
        let grp_count = AvatarGroup::new(build_group_members(arena, AvatarDirection::Ltr))
            .item_size(AvatarSize::Default.px())
            .overlap(8.0)
            .count(cnt_text)
            .build(arena);
        let sec_group_count = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_GROUP_COUNT)
            .child(self.example_frame(
                arena,
                "Avatar Group Count",
                "Append AvatarGroupCount(\"+3\") to indicate additional hidden members in the group.",
                grp_count,
            ))
            .build(arena);

        // 7. Avatar Group with Icon
        let cnt_icon = AvatarGroupCount::icon(IconKind::Plus)
            .size(AvatarSize::Default)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)))
            .build(arena, t);
        let grp_icon = AvatarGroup::new(build_group_members(arena, AvatarDirection::Ltr))
            .item_size(AvatarSize::Default.px())
            .overlap(8.0)
            .count(cnt_icon)
            .build(arena);
        let sec_group_icon = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_GROUP_ICON)
            .child(self.example_frame(
                arena,
                "Avatar Group with Icon",
                "Use AvatarGroupCount::icon(IconKind::Plus) for an interactive invite/add action at the end of a group.",
                grp_icon,
            ))
            .build(arena);

        // 8. Sizes (Sm = 24px, Default = 32px, Lg = 40px)
        let sizes_row = div()
            .row()
            .items_center()
            .gap(t.space.xl)
            .children([
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        Avatar::new(p0.name)
                            .avatar_size(AvatarSize::Sm)
                            .image(AvatarImage::new(p0.src, "@nannndev"))
                            .fallback(AvatarFallback::new("ND"))
                            .popup_enabled(popup_on)
                            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
                            .build(arena, t),
                        text_mono(arena, "sm (24px)", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        Avatar::new(p0.name)
                            .avatar_size(AvatarSize::Default)
                            .image(AvatarImage::new(p0.src, "@nannndev"))
                            .fallback(AvatarFallback::new("ND"))
                            .popup_enabled(popup_on)
                            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
                            .build(arena, t),
                        text_mono(arena, "default (32px)", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        Avatar::new(p0.name)
                            .avatar_size(AvatarSize::Lg)
                            .image(AvatarImage::new(p0.src, "@nannndev"))
                            .fallback(AvatarFallback::new("ND"))
                            .popup_enabled(popup_on)
                            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)))
                            .build(arena, t),
                        text_mono(arena, "lg (40px)", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
            ])
            .build(arena);
        let sec_sizes = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AVATAR_SIZES)
            .child(self.example_frame(
                arena,
                "Sizes",
                "Use .avatar_size(AvatarSize::Sm | Default | Lg) for standard 24px, 32px, and 40px tiers.",
                sizes_row,
            ))
            .build(arena);

        let mut sections = vec![
            sec_comp,
            sec_basic,
            sec_badge,
            sec_badge_icon,
            sec_group,
            sec_group_count,
            sec_group_icon,
            sec_sizes,
        ];
        sections.extend(self.examples_avatar_extra(arena));
        sections
    }
}
