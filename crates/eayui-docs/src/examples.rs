//! Scroll-down "Examples & Variants" sections for `/docs/components/<slug>`,
//! mirroring `v3.shadcn.com` per-component variant showcases in 100% Pure Rust GPU.

use crate::catalog::ComponentId;
use crate::previews::{
    ACT_PREVIEW_AVATAR_BADGE_CYCLE, ACT_PREVIEW_AVATAR_DISABLED_TOGGLE,
    ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE, ACT_PREVIEW_AVATAR_DROPDOWN_TOGGLE,
    ACT_PREVIEW_AVATAR_IMAGE_TOGGLE, ACT_PREVIEW_AVATAR_OPEN_BASE,
    ACT_PREVIEW_AVATAR_POPUP_TOGGLE, ACT_PREVIEW_AVATAR_RING_TOGGLE,
    ACT_PREVIEW_AVATAR_SHAPE_TOGGLE, ACT_PREVIEW_AVATAR_TINT_CYCLE,
    ACT_PREVIEW_CAROUSEL_API_DOT_BASE, ACT_PREVIEW_CAROUSEL_API_NEXT,
    ACT_PREVIEW_CAROUSEL_API_PREV, ACT_PREVIEW_CAROUSEL_AUTO_NEXT, ACT_PREVIEW_CAROUSEL_AUTO_PREV,
    ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE, ACT_PREVIEW_CAROUSEL_RTL_NEXT, ACT_PREVIEW_CAROUSEL_RTL_PREV,
    ACT_PREVIEW_CAROUSEL_SIZE_NEXT, ACT_PREVIEW_CAROUSEL_SIZE_PREV,
    ACT_PREVIEW_CAROUSEL_SPACE_NEXT, ACT_PREVIEW_CAROUSEL_SPACE_PREV,
    ACT_PREVIEW_CAROUSEL_VERT_NEXT, ACT_PREVIEW_CAROUSEL_VERT_PREV, ACT_PREVIEW_PRIMARY,
    ACT_PREVIEW_SECONDARY, ACT_PREVIEW_TABS_BASE, ACT_PREVIEW_TOOLTIP_HOVER_BOTTOM,
    ACT_PREVIEW_TOOLTIP_HOVER_DISABLED, ACT_PREVIEW_TOOLTIP_HOVER_KBD_1,
    ACT_PREVIEW_TOOLTIP_HOVER_KBD_2, ACT_PREVIEW_TOOLTIP_HOVER_KBD_3,
    ACT_PREVIEW_TOOLTIP_HOVER_LEFT, ACT_PREVIEW_TOOLTIP_HOVER_RIGHT,
    ACT_PREVIEW_TOOLTIP_HOVER_RTL_1, ACT_PREVIEW_TOOLTIP_HOVER_RTL_2,
    ACT_PREVIEW_TOOLTIP_HOVER_RTL_3, ACT_PREVIEW_TOOLTIP_HOVER_TOP, AVATAR_PROFILES,
    avatar_badge_label, avatar_custom_badge, avatar_custom_tint, avatar_tint_label,
};
use crate::{
    ANCHOR_AVATAR_BADGE, ANCHOR_AVATAR_BADGE_ICON, ANCHOR_AVATAR_BASIC, ANCHOR_AVATAR_COMPOSITION,
    ANCHOR_AVATAR_DROPDOWN, ANCHOR_AVATAR_GROUP, ANCHOR_AVATAR_GROUP_COUNT,
    ANCHOR_AVATAR_GROUP_ICON, ANCHOR_AVATAR_POPUP, ANCHOR_AVATAR_RTL, ANCHOR_AVATAR_SIZES,
    ANCHOR_CARD_COMPOSITION, ANCHOR_CARD_IMAGE, ANCHOR_CARD_RTL, ANCHOR_CARD_SIZE,
    ANCHOR_CARD_SPACING, ANCHOR_CAROUSEL_API, ANCHOR_CAROUSEL_COMPOSITION,
    ANCHOR_CAROUSEL_ORIENTATION, ANCHOR_CAROUSEL_PLUGINS, ANCHOR_CAROUSEL_RTL,
    ANCHOR_CAROUSEL_SIZES, ANCHOR_CAROUSEL_SPACING, ANCHOR_TOOLTIP_COMPOSITION,
    ANCHOR_TOOLTIP_DISABLED, ANCHOR_TOOLTIP_KEYBOARD, ANCHOR_TOOLTIP_RTL, ANCHOR_TOOLTIP_SIDE,
    DocsApp,
};
use eayui_components::{
    AlertBanner, Avatar, AvatarBadge, AvatarDirection, AvatarFallback, AvatarGroup,
    AvatarGroupCount, AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Button,
    ButtonStyle, ButtonVariant, Card, CardDirection, CardSize, Carousel, CarouselApi,
    CarouselDirection, CarouselItem, CarouselOrientation, Chart, ChartFillPattern, ChartKind,
    ChartPoint, ControlSize, DataTable, Empty, FormField, IconKind, InputGroup, Kbd, ProgressBar,
    Separator, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem, Spinner, Switch, TableColumn,
    TableRow, TextInput, ToggleGroup, ToggleGroupItem, Tooltip, TooltipContent, TooltipDirection,
    TooltipPlacement, TooltipProvider, TooltipTrigger, UserTile,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

impl DocsApp {
    /// Builds the scrollable "Examples & Variants" showcase section for `id`.
    pub(crate) fn render_component_examples(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Examples & Variants", c.text, t.type_scale.heading);
        let sep = Separator::horizontal().build(arena, t);

        let cards = match id {
            ComponentId::Button => self.examples_button(arena),
            ComponentId::Badge => self.examples_badge(arena),
            ComponentId::AlertBanner => self.examples_alert(arena),
            ComponentId::Avatar => self.examples_avatar(arena),
            ComponentId::TextInput | ComponentId::TextArea => self.examples_inputs(arena),
            ComponentId::Card => self.examples_card(arena),
            ComponentId::Carousel => self.examples_carousel(arena),
            ComponentId::Tabs => self.examples_tabs(arena),
            ComponentId::Chart => self.examples_chart(arena),
            ComponentId::DataTable => self.examples_data_table(arena),
            ComponentId::Sidebar => self.examples_sidebar(arena),
            ComponentId::Tooltip => self.examples_tooltip(arena),
            _ => self.examples_generic(arena),
        };

        let mut children = Vec::with_capacity(cards.len() + 2);
        children.push(hdr);
        children.push(sep);
        children.extend(cards);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(children)
            .build(arena)
    }

    fn example_frame(&self, arena: &mut UiArena, title: &str, desc: &str, body: NodeId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let stage = div()
            .row()
            .w_full()
            .items_center()
            .justify_center()
            .p(t.space.lg)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(body)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children([
                text_medium(arena, title, c.text, t.type_scale.small),
                text(arena, desc, c.text_muted, t.type_scale.caption),
                stage,
            ])
            .build(arena)
    }

    fn examples_button(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let variants_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Primary")
                    .variant(ButtonVariant::Primary)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Secondary")
                    .variant(ButtonVariant::Secondary)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Outline")
                    .variant(ButtonVariant::Outline)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Ghost")
                    .variant(ButtonVariant::Ghost)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Link")
                    .variant(ButtonVariant::Link)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Destructive")
                    .variant(ButtonVariant::Danger)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

        let icons_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("New Project")
                    .variant(ButtonVariant::Primary)
                    .leading_icon(IconKind::Plus)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Copy Link")
                    .variant(ButtonVariant::Outline)
                    .leading_icon(IconKind::Copy)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Continue")
                    .variant(ButtonVariant::Secondary)
                    .trailing_icon(IconKind::ChevronRight)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("")
                    .variant(ButtonVariant::Outline)
                    .leading_icon(IconKind::Search)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

        let loading_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Please wait")
                    .variant(ButtonVariant::Primary)
                    .loading(true)
                    .build(arena, t),
                Button::new("Syncing...")
                    .variant(ButtonVariant::Outline)
                    .loading(true)
                    .build(arena, t),
                Button::new("Disabled")
                    .variant(ButtonVariant::Secondary)
                    .disabled(true)
                    .build(arena, t),
            ])
            .build(arena);

        let sizes_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Small")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Default (Md)")
                    .size(ControlSize::Md)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Large")
                    .size(ControlSize::Lg)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Custom Pill")
                    .style(ButtonStyle {
                        bg: Some(Rgba::hex(0x8B5CF6)),
                        fg: Some(Rgba::hex(0xFFFFFF)),
                        radius: Some(99.0),
                        ..Default::default()
                    })
                    .build(arena, t),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "All Variants",
                "Primary, Secondary, Outline, Ghost, Link, and Destructive weights.",
                variants_row,
            ),
            self.example_frame(
                arena,
                "With Icons & Icon-Only",
                "Compose GPU IconKind glyphs at leading or trailing positions.",
                icons_row,
            ),
            self.example_frame(
                arena,
                "Loading & Disabled States",
                "Composes animated GPU Spinner + automatic click suppression.",
                loading_row,
            ),
            self.example_frame(
                arena,
                "Sizes & Per-Instance Style Override",
                "ControlSize tiers (Sm, Md, Lg) plus custom ButtonStyle overrides.",
                sizes_row,
            ),
        ]
    }

    fn examples_badge(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let tones = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Badge::new("Neutral")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new("Accent").tone(BadgeTone::Accent).build(arena, t),
                Badge::new("Success")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
                Badge::new("Warning")
                    .tone(BadgeTone::Warning)
                    .build(arena, t),
                Badge::new("Danger").tone(BadgeTone::Danger).build(arena, t),
            ])
            .build(arena);

        let kbds = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Kbd::new("Cmd+K").build(arena, t),
                Kbd::new("Shift").build(arena, t),
                Kbd::new("Esc").build(arena, t),
                Kbd::new("Enter").build(arena, t),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Semantic Tones",
                "Status badges derived from theme semantic color roles.",
                tones,
            ),
            self.example_frame(
                arena,
                "Keyboard Shortcut Keycaps (Kbd)",
                "Monospace shortcut indicators for command palettes and toolbars.",
                kbds,
            ),
        ]
    }

    fn examples_alert(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let stack = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                AlertBanner::new(
                    "Heads up!",
                    "You can add components with cargo add eayui-components.",
                )
                .tone(BadgeTone::Accent)
                .build(arena, t),
                AlertBanner::new(
                    "Build Passed",
                    "All 151 workspace tests passed with 0 clippy warnings.",
                )
                .tone(BadgeTone::Success)
                .build(arena, t),
                AlertBanner::new(
                    "Deprecation Notice",
                    "Legacy raw action hover is replaced by per-NodeId tracking.",
                )
                .tone(BadgeTone::Warning)
                .build(arena, t),
                AlertBanner::new(
                    "Error",
                    "Your session expired. Please re-authenticate to continue.",
                )
                .tone(BadgeTone::Danger)
                .build(arena, t),
            ])
            .build(arena);

        vec![self.example_frame(
            arena,
            "All Semantic Callout Variants",
            "Accent, Success, Warning, and Danger alert banners.",
            stack,
        )]
    }

    fn examples_avatar(&self, arena: &mut UiArena) -> Vec<NodeId> {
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
            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
            .build(arena, t);
        let basic_fb = Avatar::new(p0.name)
            .avatar_size(AvatarSize::Default)
            .image(AvatarImage::new(p0.src, p0.handle).loaded(false))
            .fallback(AvatarFallback::new(p0.initials))
            .popup_enabled(popup_on)
            .disabled(is_disabled)
            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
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
                    .image(AvatarImage::new(AVATAR_PROFILES[0].src, "@shadcn"))
                    .fallback(AvatarFallback::new("CN"))
                    .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
                    .popup_enabled(popup_on)
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
                    .build(arena, t),
                Avatar::new(AVATAR_PROFILES[1].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[1].src, "@maxleiter"))
                    .fallback(AvatarFallback::new("LR"))
                    .badge(AvatarBadge::new().bg(Rgba::rgba8(245, 158, 11, 255)))
                    .popup_enabled(popup_on)
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 1)
                    .build(arena, t),
                Avatar::new(AVATAR_PROFILES[2].name)
                    .avatar_size(AvatarSize::Lg)
                    .image(AvatarImage::new(AVATAR_PROFILES[2].src, "@evilrabbit"))
                    .fallback(AvatarFallback::new("ER"))
                    .badge(AvatarBadge::new().bg(Rgba::rgba8(239, 68, 68, 255)))
                    .popup_enabled(popup_on)
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 2)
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
                    .image(AvatarImage::new(AVATAR_PROFILES[0].src, "@shadcn"))
                    .fallback(AvatarFallback::new("CN"))
                    .badge(AvatarBadge::with_icon(IconKind::Plus))
                    .popup_enabled(popup_on)
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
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
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 3)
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
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 2)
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
                        .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + i as ActionId)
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
            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 3)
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
            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 3)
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
                            .image(AvatarImage::new(p0.src, "@shadcn"))
                            .fallback(AvatarFallback::new("CN"))
                            .popup_enabled(popup_on)
                            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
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
                            .image(AvatarImage::new(p0.src, "@shadcn"))
                            .fallback(AvatarFallback::new("CN"))
                            .popup_enabled(popup_on)
                            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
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
                            .image(AvatarImage::new(p0.src, "@shadcn"))
                            .fallback(AvatarFallback::new("CN"))
                            .popup_enabled(popup_on)
                            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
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
                "Use .avatar_size(AvatarSize::Sm | Default | Lg) to match shadcn/ui's 24px, 32px, and 40px tiers.",
                sizes_row,
            ))
            .build(arena);

        // 9. Dropdown (Avatar trigger opening a smooth spring-animated floating menu)
        let dd_trigger = Avatar::new(p0.name)
            .avatar_size(AvatarSize::Lg)
            .image(AvatarImage::new(p0.src, "@shadcn"))
            .fallback(AvatarFallback::new("CN"))
            .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
            .on_click(ACT_PREVIEW_AVATAR_DROPDOWN_TOGGLE)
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
                    .on_click(ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE + offset)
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
                    text(arena, "Selected action:", c.text_muted, t.type_scale.caption),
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
            .image(AvatarImage::new(p0.src, "@shadcn"))
            .fallback(AvatarFallback::new("CN"))
            .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
            .direction(AvatarDirection::Rtl)
            .popup_enabled(popup_on)
            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
            .build(arena, t);
        let rtl_icon = Avatar::new(AVATAR_PROFILES[3].name)
            .avatar_size(AvatarSize::Lg)
            .image(AvatarImage::new(AVATAR_PROFILES[3].src, "@adalovelace"))
            .fallback(AvatarFallback::new("AL"))
            .badge(AvatarBadge::with_icon(IconKind::Plus))
            .direction(AvatarDirection::Rtl)
            .popup_enabled(popup_on)
            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 3)
            .build(arena, t);
        let rtl_cnt = AvatarGroupCount::new("+3")
            .size(AvatarSize::Default)
            .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 3)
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
                let mut img = AvatarImage::new(prof.src, prof.handle)
                    .loaded(self.preview.avatar_show_image);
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
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + i as ActionId);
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
                .on_click(ACT_PREVIEW_AVATAR_POPUP_TOGGLE)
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
                .on_click(ACT_PREVIEW_AVATAR_DISABLED_TOGGLE)
                .build(arena, t),
                Button::new(if self.preview.avatar_show_image {
                    "Image -> Fallback"
                } else {
                    "Fallback -> Image"
                })
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_IMAGE_TOGGLE)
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
                .on_click(ACT_PREVIEW_AVATAR_SHAPE_TOGGLE)
                .build(arena, t),
                Button::new(format!(
                    "Badge: {}",
                    avatar_badge_label(self.preview.avatar_badge_mode)
                ))
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_BADGE_CYCLE)
                .build(arena, t),
                Button::new(if self.preview.avatar_ring_enabled {
                    "Ring: On"
                } else {
                    "Ring: Off"
                })
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_RING_TOGGLE)
                .build(arena, t),
                Button::new(format!(
                    "Tint: {}",
                    avatar_tint_label(self.preview.avatar_tint_idx)
                ))
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_TINT_CYCLE)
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
                UserTile::new("shadcn")
                    .subtitle("m@example.com")
                    .status(AvatarStatus::Online)
                    .bordered(true)
                    .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE)
                    .build(arena, t),
            )
            .build(arena);
        let sec_tile = self.example_frame(
            arena,
            "UserTile Composition",
            "Sidebar/header profile tile pairing Avatar, display name, and email (click to open detail popup).",
            tile,
        );

        vec![
            sec_comp,
            sec_basic,
            sec_badge,
            sec_badge_icon,
            sec_group,
            sec_group_count,
            sec_group_icon,
            sec_sizes,
            sec_dropdown,
            sec_rtl,
            sec_popup,
            sec_tile,
        ]
    }

    fn examples_inputs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let url_in = TextInput::new("eayui.dev")
            .placeholder("example.com")
            .build(arena, t);
        let url_grp = InputGroup::new(url_in)
            .leading_text("https://")
            .trailing(Kbd::new("Enter").build(arena, t))
            .width(360.0)
            .build(arena, t);

        let search_in = TextInput::new("")
            .placeholder("Search 49 components...")
            .build(arena, t);
        let search_grp = InputGroup::new(search_in)
            .leading_icon(IconKind::Search)
            .trailing(
                Button::new("Go")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Primary)
                    .build(arena, t),
            )
            .width(360.0)
            .build(arena, t);

        let invalid_in = TextInput::new("invalid-email")
            .invalid(true)
            .build(arena, t);
        let field = FormField::new("Workspace Email", invalid_in)
            .required(true)
            .error("Please enter a valid email address.")
            .build(arena, t);

        let field_wrap = div().w(360.0).child(field).build(arena);

        vec![
            self.example_frame(
                arena,
                "InputGroup with Prefix & Kbd Addon",
                "Leading text addon and trailing keyboard hint.",
                url_grp,
            ),
            self.example_frame(
                arena,
                "InputGroup with Icon & Inline Action Button",
                "Search icon + embedded primary action button.",
                search_grp,
            ),
            self.example_frame(
                arena,
                "FormField Validation Error State",
                "Structured label, required indicator, invalid input, and error message.",
                field_wrap,
            ),
        ]
    }

    fn examples_card(&self, arena: &mut UiArena) -> Vec<NodeId> {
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
                "Structured shadcn/ui Card anatomy composed natively in Rust via Card, CardHeader, CardTitle, CardDescription, CardAction, CardContent, and CardFooter.",
                comp_tree,
            ))
            .build(arena);

        // 2. Size: Default (16px) vs Sm (12px)
        let card_default = Card::new("Default Card")
            .description("Uses CardSize::Default (16px --card-spacing).")
            .action(Badge::new("default").tone(BadgeTone::Neutral).build(arena, t))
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
                    .on_click(ACT_PREVIEW_SECONDARY)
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
                    .on_click(ACT_PREVIEW_SECONDARY)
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
                    .on_click(ACT_PREVIEW_PRIMARY)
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
                    .on_click(ACT_PREVIEW_SECONDARY)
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
                        Badge::new("Featured").tone(BadgeTone::Accent).build(arena, t),
                        text_mono(arena, "16:9 Cover", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .items_end()
                    .gap(8.0)
                    .children([
                        div().w(28.0).h(44.0).bg(c.accent).rounded(t.radius.sm).build(arena),
                        div().w(28.0).h(62.0).bg(c.border_strong).rounded(t.radius.sm).build(arena),
                        div().w(28.0).h(34.0).bg(c.border).rounded(t.radius.sm).build(arena),
                        div().w(28.0).h(54.0).bg(c.accent).rounded(t.radius.sm).build(arena),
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
                    .on_click(ACT_PREVIEW_PRIMARY)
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
                    .on_click(ACT_PREVIEW_SECONDARY)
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
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_SECONDARY)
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
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Read Docs")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena, t);
        let sec_empty = self.example_frame(
            arena,
            "Empty State Card (Empty)",
            "Structured shadcn Empty state with icon emblem, description, and CTA buttons.",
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

    fn examples_carousel(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // Helper for numbered square-like carousel cards matching shadcn's 1..=5 cards.
        let make_num_slides = |arena: &mut UiArena, count: usize, subtitle: &str| -> Vec<NodeId> {
            (1..=count)
                .map(|n| {
                    let body = div()
                        .col()
                        .items_center()
                        .justify_center()
                        .gap(4.0)
                        .children([
                            text_bold(arena, &n.to_string(), c.text, 26.0),
                            text(arena, subtitle, c.text_muted, t.type_scale.caption),
                        ])
                        .build(arena);
                    CarouselItem::new(body).build(arena, t)
                })
                .collect()
        };

        // 1. Composition anatomy diagram
        let comp_lines = [
            "Carousel",
            "├── CarouselContent (spring-animated clipped track)",
            "│   ├── CarouselItem",
            "│   └── CarouselItem",
            "├── CarouselPrevious (ArrowLeft / ChevronUp)",
            "└── CarouselNext (ArrowRight / ChevronDown)",
        ];
        let comp_nodes: Vec<NodeId> = comp_lines
            .into_iter()
            .map(|line| text_mono(arena, line, c.text, t.type_scale.small))
            .collect();
        let comp_box = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(comp_nodes)
            .build(arena);
        let sec_composition = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "Compose Carousel with CarouselItem slides, CarouselPrevious/CarouselNext buttons, and CarouselOptions.",
                comp_box,
            ))
            .build(arena);

        // 2. Sizes (basis-1/3)
        let size_slides = make_num_slides(arena, 5, "basis-1/3");
        let size_carousel = Carousel::new(
            size_slides,
            self.preview.carousel_size_slide,
            ACT_PREVIEW_CAROUSEL_SIZE_PREV,
            ACT_PREVIEW_CAROUSEL_SIZE_NEXT,
        )
        .id(0xCA05_0010)
        .size(440.0, 148.0)
        .basis(1.0 / 3.0)
        .spacing(12.0)
        .loop_slides(false)
        .build(arena, t);
        let sec_sizes = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_SIZES)
            .child(self.example_frame(
                arena,
                "Sizes (basis-1/3)",
                "Use .basis(1.0 / 3.0) to show 3 items side-by-side in the viewport with smooth spring steps.",
                size_carousel,
            ))
            .build(arena);

        // 3. Spacing (pl-4 / -ml-4 -> 16px)
        let space_slides = make_num_slides(arena, 5, "gap 16px");
        let space_carousel = Carousel::new(
            space_slides,
            self.preview.carousel_space_slide,
            ACT_PREVIEW_CAROUSEL_SPACE_PREV,
            ACT_PREVIEW_CAROUSEL_SPACE_NEXT,
        )
        .id(0xCA05_0020)
        .size(440.0, 148.0)
        .basis(0.5)
        .spacing(16.0)
        .loop_slides(false)
        .build(arena, t);
        let sec_spacing = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_SPACING)
            .child(self.example_frame(
                arena,
                "Spacing (16px)",
                "Set .spacing(16.0) alongside .basis(0.5) to control the gutter between adjacent items.",
                space_carousel,
            ))
            .build(arena);

        // 4. Orientation (Vertical)
        let vert_slides = make_num_slides(arena, 5, "vertical");
        let vert_carousel = Carousel::new(
            vert_slides,
            self.preview.carousel_vert_slide,
            ACT_PREVIEW_CAROUSEL_VERT_PREV,
            ACT_PREVIEW_CAROUSEL_VERT_NEXT,
        )
        .id(0xCA05_0030)
        .size(340.0, 200.0)
        .basis(0.5)
        .spacing(10.0)
        .orientation(CarouselOrientation::Vertical)
        .loop_slides(false)
        .build(arena, t);
        let sec_orientation = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_ORIENTATION)
            .child(self.example_frame(
                arena,
                "Orientation (Vertical)",
                "Pass .orientation(CarouselOrientation::Vertical) to slide along the Y axis with ChevronUp/ChevronDown buttons.",
                vert_carousel,
            ))
            .build(arena);

        // 5. API & Events (CarouselApi live state readout)
        let mut api = CarouselApi::new(5).with_loop(false);
        api.scroll_to(self.preview.carousel_api_slide);
        let api_slides = make_num_slides(arena, 5, "CarouselApi");
        let api_carousel = Carousel::new(
            api_slides,
            api.selected_snap(),
            ACT_PREVIEW_CAROUSEL_API_PREV,
            ACT_PREVIEW_CAROUSEL_API_NEXT,
        )
        .id(0xCA05_0040)
        .size(360.0, 152.0)
        .loop_slides(false)
        .show_counter(true)
        .on_select_dot(ACT_PREVIEW_CAROUSEL_API_DOT_BASE)
        .build(arena, t);

        let api_status = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Badge::new(format!("snap: {}", api.selected_snap()))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new(format!("count: {}", api.snap_count()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new(format!("canPrev: {}", api.can_scroll_prev()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new(format!("canNext: {}", api.can_scroll_next()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let api_stack = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([api_carousel, api_status])
            .build(arena);
        let sec_api = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_API)
            .child(self.example_frame(
                arena,
                "API & Events (CarouselApi)",
                "Track selected_snap(), snap_count(), can_scroll_prev(), and can_scroll_next() with clickable dots.",
                api_stack,
            ))
            .build(arena);

        // 6. Plugins (Autoplay)
        let auto_slides = [
            ("GPU Spring", "Critically damped 120 FPS glide"),
            ("Zero React", "Pure Rust wgpu + taffy layout"),
            ("Autoplay", "Timed advance with live progress bar"),
            ("Looping", "Seamless wrap-around slide index"),
        ]
        .into_iter()
        .enumerate()
        .map(|(idx, (title, sub))| {
            let body = div()
                .col()
                .items_center()
                .justify_center()
                .gap(4.0)
                .children([
                    Badge::new(format!("0{}", idx + 1))
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                    text_semibold(arena, title, c.text, t.type_scale.body),
                    text(arena, sub, c.text_muted, t.type_scale.caption),
                ])
                .build(arena);
            CarouselItem::new(body).elevated(true).build(arena, t)
        })
        .collect::<Vec<_>>();

        let auto_carousel = Carousel::new(
            auto_slides,
            self.preview.carousel_auto_slide,
            ACT_PREVIEW_CAROUSEL_AUTO_PREV,
            ACT_PREVIEW_CAROUSEL_AUTO_NEXT,
        )
        .id(0xCA05_0050)
        .size(360.0, 156.0)
        .loop_slides(true)
        .autoplay(2.6, self.preview.carousel_auto_paused)
        .build(arena, t);

        let auto_ctrl = Button::new(if self.preview.carousel_auto_paused {
            "Resume Autoplay"
        } else {
            "Pause Autoplay"
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE)
        .build(arena, t);

        let auto_stack = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([auto_carousel, auto_ctrl])
            .build(arena);
        let sec_plugins = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_PLUGINS)
            .child(self.example_frame(
                arena,
                "Plugins (Autoplay)",
                "Enable .autoplay(delay_secs, paused) for smooth timed progression with a GPU progress bar.",
                auto_stack,
            ))
            .build(arena);

        // 7. RTL (Right-to-Left)
        let rtl_slides = make_num_slides(arena, 5, "dir=\"rtl\"");
        let rtl_carousel = Carousel::new(
            rtl_slides,
            self.preview.carousel_rtl_slide,
            ACT_PREVIEW_CAROUSEL_RTL_PREV,
            ACT_PREVIEW_CAROUSEL_RTL_NEXT,
        )
        .id(0xCA05_0060)
        .size(380.0, 148.0)
        .basis(0.5)
        .spacing(12.0)
        .direction(CarouselDirection::Rtl)
        .loop_slides(false)
        .show_counter(true)
        .build(arena, t);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_RTL)
            .child(self.example_frame(
                arena,
                "RTL (Right-to-Left)",
                "Set .direction(CarouselDirection::Rtl) to reverse slide progression and mirror navigation arrows.",
                rtl_carousel,
            ))
            .build(arena);

        vec![
            sec_composition,
            sec_sizes,
            sec_spacing,
            sec_orientation,
            sec_api,
            sec_plugins,
            sec_rtl,
        ]
    }

    fn examples_tabs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let tg = ToggleGroup::new([
            ToggleGroupItem::new("Day", self.preview.active_tab == 0, ACT_PREVIEW_TABS_BASE)
                .icon(IconKind::Grid),
            ToggleGroupItem::new(
                "Week",
                self.preview.active_tab == 1,
                ACT_PREVIEW_TABS_BASE + 1,
            ),
            ToggleGroupItem::new(
                "Month",
                self.preview.active_tab == 2,
                ACT_PREVIEW_TABS_BASE + 2,
            ),
        ])
        .build(arena, t);

        vec![self.example_frame(
            arena,
            "ToggleGroup Segmented Control",
            "Use ToggleGroup for 2–7 mutually exclusive or multi-select options.",
            tg,
        )]
    }

    fn examples_chart(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let pts = [
            ChartPoint::new("Q1", 64.0),
            ChartPoint::new("Q2", 92.0),
            ChartPoint::new("Q3", 78.0),
            ChartPoint::new("Q4", 118.0),
        ];
        let striped = Chart::new(pts.clone())
            .kind(ChartKind::Bar)
            .pattern(ChartFillPattern::Striped)
            .size(210.0, 90.0)
            .title("Striped Pattern")
            .build(arena, t);
        let dotted = Chart::new(pts)
            .kind(ChartKind::Bar)
            .pattern(ChartFillPattern::Dotted)
            .color(c.success)
            .size(210.0, 90.0)
            .title("Dotted Pattern")
            .build(arena, t);
        let pair = div()
            .row()
            .gap(t.space.md)
            .children([striped, dotted])
            .build(arena);

        let wave = Chart::new([
            ChartPoint::new("M", 30.0),
            ChartPoint::new("T", 80.0),
            ChartPoint::new("W", 55.0),
            ChartPoint::new("T", 95.0),
            ChartPoint::new("F", 70.0),
        ])
        .kind(ChartKind::Wave)
        .size(430.0, 95.0)
        .title("Wave Signal Curve")
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Custom Bar Patterns (Striped & Dotted)",
                "Apply ChartFillPattern::Solid, Striped, Dotted, or Gradient.",
                pair,
            ),
            self.example_frame(
                arena,
                "Wave Chart Variant",
                "Smooth cosine-interpolated wave curve with translucent wash.",
                wave,
            ),
        ]
    }

    fn examples_data_table(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let empty_tbl = DataTable::new(
            [
                TableColumn::new("Invoice").width(110.0),
                TableColumn::new("Status"),
                TableColumn::new("Amount"),
            ],
            Vec::<TableRow<'_>>::new(),
        )
        .empty_message("No matching invoices found.")
        .build(arena, t);

        let tbl_wrap = div().w_full().child(empty_tbl).build(arena);
        vec![self.example_frame(
            arena,
            "Empty State Variant",
            "Graceful centered empty message when filters return zero rows.",
            tbl_wrap,
        )]
    }

    fn examples_sidebar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let collapsed = Sidebar::new([SidebarGroup::new(
            "Platform",
            [
                SidebarItem::new("Dashboard", true, ACT_PREVIEW_SECONDARY).icon(IconKind::Grid),
                SidebarItem::new("Search", false, ACT_PREVIEW_SECONDARY).icon(IconKind::Search),
                SidebarItem::new("Docs", false, ACT_PREVIEW_SECONDARY).icon(IconKind::Copy),
            ],
        )])
        .collapsed(true)
        .footer(
            UserTile::new("shadcn")
                .compact(true)
                .status(AvatarStatus::Online)
                .build(arena, t),
        )
        .build(arena, t);

        let nested = Sidebar::new([SidebarGroup::new(
            "Workspace",
            [SidebarItem::new("Playground", true, ACT_PREVIEW_SECONDARY)
                .icon(IconKind::Grid)
                .expanded(true)
                .children([
                    SidebarSubItem::new("History", true, ACT_PREVIEW_SECONDARY),
                    SidebarSubItem::new("Starred", false, ACT_PREVIEW_SECONDARY),
                ])],
        )])
        .width(210.0)
        .build(arena, t);

        let pair = div()
            .row()
            .items_start()
            .gap(t.space.lg)
            .children([collapsed, nested])
            .build(arena);

        vec![self.example_frame(
            arena,
            "Icon-Rail vs Nested Tree Sidebar",
            "Side-by-side comparison of collapsed icon mode and expanded nested children.",
            pair,
        )]
    }

    fn examples_tooltip(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let provider = TooltipProvider::new()
            .delay_duration(120)
            .side_offset(8.0)
            .arrow(true);

        // 1. Composition hierarchy
        let comp_tree = [
            ("TooltipProvider", "Shared root configuration for delay, side_offset, arrow, and direction"),
            ("  └─ Tooltip", "Zero-layout-shift spring container wired to pointer hover"),
            ("       ├─ TooltipTrigger", "Hover-sensor wrapper around any enabled or disabled node"),
            ("       └─ TooltipContent", "Floating bubble with text, optional shortcut chip, side, and caret"),
        ];
        let mut comp_rows = Vec::with_capacity(comp_tree.len());
        for (part, desc) in comp_tree {
            let row = div()
                .row()
                .items_center()
                .justify_between()
                .gap(t.space.md)
                .px(t.space.sm)
                .py(6.0)
                .bg(c.canvas)
                .border(1.0, c.border)
                .rounded(t.radius.sm)
                .child(text_mono(arena, part, c.text, t.type_scale.small))
                .child(text(arena, desc, c.text_muted, t.type_scale.caption))
                .build(arena);
            comp_rows.push(row);
        }
        let comp_body = div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children(comp_rows)
            .build(arena);
        let sec_composition = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TOOLTIP_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "Use TooltipProvider, Tooltip, TooltipTrigger, and TooltipContent to build accessible hover hints.",
                comp_body,
            ))
            .build(arena);

        // 2. Side (Top, Right, Bottom, Left)
        let side_items = [
            ("Top", TooltipPlacement::Top, ACT_PREVIEW_TOOLTIP_HOVER_TOP),
            (
                "Right",
                TooltipPlacement::Right,
                ACT_PREVIEW_TOOLTIP_HOVER_RIGHT,
            ),
            (
                "Bottom",
                TooltipPlacement::Bottom,
                ACT_PREVIEW_TOOLTIP_HOVER_BOTTOM,
            ),
            (
                "Left",
                TooltipPlacement::Left,
                ACT_PREVIEW_TOOLTIP_HOVER_LEFT,
            ),
        ];
        let mut side_nodes = Vec::with_capacity(side_items.len());
        for (label, side, act) in side_items {
            let btn = Button::new(label)
                .variant(ButtonVariant::Outline)
                .on_click(act)
                .build(arena, t);
            let tip = Tooltip::from_content(
                TooltipContent::new("Add to library").side(side),
                btn,
            )
            .provider(provider)
            .hover_action(act)
            .build(arena, t);
            side_nodes.push(tip);
        }
        let side_row = div()
            .row()
            .items_center()
            .justify_center()
            .gap(t.space.lg)
            .py(34.0)
            .children(side_nodes)
            .build(arena);
        let sec_side = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TOOLTIP_SIDE)
            .child(self.example_frame(
                arena,
                "Side",
                "Hover each button to preview smooth spring glides from Top, Right, Bottom, and Left.",
                side_row,
            ))
            .build(arena);

        // 3. With Keyboard Shortcut
        let kbd_save = {
            let btn = Button::new("Save Changes")
                .variant(ButtonVariant::Outline)
                .on_click(ACT_PREVIEW_TOOLTIP_HOVER_KBD_1)
                .build(arena, t);
            Tooltip::from_content(
                TooltipContent::new("Save document")
                    .shortcut("Ctrl+S")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(provider)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_KBD_1)
            .build(arena, t)
        };
        let kbd_search = {
            let btn = Button::new("Search")
                .variant(ButtonVariant::Outline)
                .leading_icon(IconKind::Search)
                .on_click(ACT_PREVIEW_TOOLTIP_HOVER_KBD_2)
                .build(arena, t);
            Tooltip::from_content(
                TooltipContent::new("Command Palette")
                    .shortcut("Cmd+K")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(provider)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_KBD_2)
            .build(arena, t)
        };
        let kbd_copy = {
            let btn = Button::new("Copy")
                .variant(ButtonVariant::Outline)
                .leading_icon(IconKind::Copy)
                .on_click(ACT_PREVIEW_TOOLTIP_HOVER_KBD_3)
                .build(arena, t);
            Tooltip::from_content(
                TooltipContent::new("Copy snippet")
                    .shortcut("Cmd+C")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(provider)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_KBD_3)
            .build(arena, t)
        };
        let kbd_row = div()
            .row()
            .items_center()
            .justify_center()
            .gap(t.space.md)
            .py(28.0)
            .children([kbd_save, kbd_search, kbd_copy])
            .build(arena);
        let sec_kbd = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TOOLTIP_KEYBOARD)
            .child(self.example_frame(
                arena,
                "With Keyboard Shortcut",
                "Pair TooltipContent::shortcut(...) to display high-contrast keycap badges inside the tooltip.",
                kbd_row,
            ))
            .build(arena);

        // 4. Disabled Button wrapped inside TooltipTrigger span
        let disabled_btn = Button::new("Disabled")
            .variant(ButtonVariant::Outline)
            .disabled(true)
            .build(arena, t);
        let disabled_trigger = TooltipTrigger::new(disabled_btn)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_DISABLED)
            .wrap_disabled(true);
        let disabled_tip = Tooltip::from_trigger(
            TooltipContent::new("This feature is currently unavailable")
                .side(TooltipPlacement::Top),
            disabled_trigger,
        )
        .provider(provider)
        .build(arena, t);
        let disabled_stage = div()
            .col()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .py(28.0)
            .child(disabled_tip)
            .child(text(
                arena,
                "Hover the disabled button — TooltipTrigger wraps it in a hover-sensor span.",
                c.text_muted,
                t.type_scale.caption,
            ))
            .build(arena);
        let sec_disabled = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TOOLTIP_DISABLED)
            .child(self.example_frame(
                arena,
                "Disabled Button",
                "Wrap disabled buttons in TooltipTrigger so hover detection still fires cleanly.",
                disabled_stage,
            ))
            .build(arena);

        // 5. RTL (mirrored Left/Right sides & keycap ordering)
        let rtl_provider = provider.direction(TooltipDirection::Rtl);
        let rtl_start = {
            let btn = Button::new("Start (Side::Left -> Right)")
                .variant(ButtonVariant::Outline)
                .on_click(ACT_PREVIEW_TOOLTIP_HOVER_RTL_1)
                .build(arena, t);
            Tooltip::from_content(
                TooltipContent::new("Mirrored to visual right").side(TooltipPlacement::Left),
                btn,
            )
            .provider(rtl_provider)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_RTL_1)
            .build(arena, t)
        };
        let rtl_end = {
            let btn = Button::new("End (Side::Right -> Left)")
                .variant(ButtonVariant::Outline)
                .on_click(ACT_PREVIEW_TOOLTIP_HOVER_RTL_2)
                .build(arena, t);
            Tooltip::from_content(
                TooltipContent::new("Mirrored to visual left").side(TooltipPlacement::Right),
                btn,
            )
            .provider(rtl_provider)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_RTL_2)
            .build(arena, t)
        };
        let rtl_kbd = {
            let btn = Button::new("RTL Shortcut")
                .variant(ButtonVariant::Outline)
                .on_click(ACT_PREVIEW_TOOLTIP_HOVER_RTL_3)
                .build(arena, t);
            Tooltip::from_content(
                TooltipContent::new("Add to library")
                    .shortcut("Ctrl+L")
                    .side(TooltipPlacement::Top),
                btn,
            )
            .provider(rtl_provider)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_RTL_3)
            .build(arena, t)
        };
        let rtl_row = div()
            .row()
            .items_center()
            .justify_center()
            .gap(t.space.md)
            .py(30.0)
            .children([rtl_start, rtl_kbd, rtl_end])
            .build(arena);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TOOLTIP_RTL)
            .child(self.example_frame(
                arena,
                "RTL",
                "Setting TooltipDirection::Rtl automatically mirrors Left/Right placements and reverses shortcut badge ordering.",
                rtl_row,
            ))
            .build(arena);

        vec![sec_composition, sec_side, sec_kbd, sec_disabled, sec_rtl]
    }

    fn examples_generic(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let row = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                Spinner::new().size(18.0).build(arena, t),
                Switch::new("Enabled", true).build(arena, t),
                Kbd::new("Cmd+K").build(arena, t),
                ProgressBar::new(140.0, 0.65).build(arena, t),
            ])
            .build(arena);

        let card = Card::new("Composable Rust Primitives")
            .subtitle("Every component accepts theme tokens and per-instance *Style overrides.")
            .children([row])
            .build(arena, t);

        vec![self.example_frame(
            arena,
            "Composition & Theme Integration",
            "Combines cleanly with Spinner, Switch, Kbd, and ProgressBar.",
            card,
        )]
    }
}
