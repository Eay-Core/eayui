//! Complete shadcn-compatible Button documentation sections for `/docs/components/button`.

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_BUTTON_AS_LINK, ANCHOR_BUTTON_CURSOR, ANCHOR_BUTTON_DEFAULT, ANCHOR_BUTTON_DESTRUCTIVE,
    ANCHOR_BUTTON_GHOST, ANCHOR_BUTTON_GROUP, ANCHOR_BUTTON_ICON, ANCHOR_BUTTON_LINK,
    ANCHOR_BUTTON_OUTLINE, ANCHOR_BUTTON_ROUNDED, ANCHOR_BUTTON_RTL, ANCHOR_BUTTON_SECONDARY,
    ANCHOR_BUTTON_SIZE, ANCHOR_BUTTON_SPINNER, ANCHOR_BUTTON_WITH_ICON,
};
use crate::catalog::{self, ComponentId};
use eayui_components::{
    AlertBanner, BadgeTone, Button, ButtonDirection, ButtonGroup, ButtonIconPosition, ButtonSize,
    ButtonStyle, ButtonVariant, IconKind, button_link, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    fn button_section(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        ui!(arena =>
            Column(
                w_full,
                anchor: anchor,
                child: self.example_frame(arena, title, desc, body),
            )
        )
    }

    pub(super) fn examples_button(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Cursor
        let cursor_demo = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Button(
                        "Hover to preview pointer feedback",
                        variant: ButtonVariant::Outline,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    Text(
                        "In eayui, any enabled Button with .on_click(...) automatically switches the native/WASM canvas cursor to pointer and triggers smooth GPU hover_bg interpolation.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_cursor = self.button_section(
            arena,
            ANCHOR_BUTTON_CURSOR,
            "Cursor",
            "Interactive buttons register pointer cursor hit-targets automatically; disabled and loading states restore the default cursor.",
            cursor_demo,
        );

        // 2. Size (xs / icon-xs, sm / icon-sm, default / icon, lg / icon-lg)
        let size_pair =
            |arena: &mut UiArena, label: &str, text_sz: ButtonSize, icon_sz: ButtonSize| {
                ui!(arena, t =>
                    Row(
                        items_center,
                        gap: t.space.xs,
                        children: [
                            Button(
                                label,
                                variant: ButtonVariant::Outline,
                                size: text_sz,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            Button(
                                "",
                                a11y_label: format!("{label} icon button"),
                                variant: ButtonVariant::Outline,
                                size: icon_sz,
                                leading_icon: IconKind::ArrowRight,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                        ],
                    )
                )
            };
        let size_grid = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                justify_center,
                gap: t.space.md,
                children: [
                    size_pair(arena, "Extra Small", ButtonSize::Xs, ButtonSize::IconXs),
                    size_pair(arena, "Small", ButtonSize::Sm, ButtonSize::IconSm),
                    size_pair(arena, "Default", ButtonSize::Default, ButtonSize::Icon),
                    size_pair(arena, "Large", ButtonSize::Lg, ButtonSize::IconLg),
                ],
            )
        );
        let sec_size = self.button_section(
            arena,
            ANCHOR_BUTTON_SIZE,
            "Size",
            "Use ButtonSize::Xs, Sm, Default, Lg for text buttons and IconXs, IconSm, Icon, IconLg for crisp square icon buttons.",
            size_grid,
        );

        // 3. Default (Primary)
        let def_btn = ui!(arena, t =>
            Button(
                "Button",
                variant: ButtonVariant::Primary,
                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
            )
        );
        let sec_default = self.button_section(
            arena,
            ANCHOR_BUTTON_DEFAULT,
            "Default",
            "Primary solid accent fill (`ButtonVariant::Primary`) for the highest-emphasis action.",
            def_btn,
        );

        // 4. Outline
        let out_btn = ui!(arena, t =>
            Button(
                "Outline",
                variant: ButtonVariant::Outline,
                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let sec_outline = self.button_section(
            arena,
            ANCHOR_BUTTON_OUTLINE,
            "Outline",
            "Transparent surface with a crisp hairline border (`ButtonVariant::Outline`).",
            out_btn,
        );

        // 5. Secondary
        let sec_btn = ui!(arena, t =>
            Button(
                "Secondary",
                variant: ButtonVariant::Secondary,
                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let sec_secondary = self.button_section(
            arena,
            ANCHOR_BUTTON_SECONDARY,
            "Secondary",
            "Elevated surface fill (`ButtonVariant::Secondary`) for supporting actions alongside a primary CTA.",
            sec_btn,
        );

        // 6. Ghost
        let ghost_btn = ui!(arena, t =>
            Button(
                "Ghost",
                variant: ButtonVariant::Ghost,
                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let sec_ghost = self.button_section(
            arena,
            ANCHOR_BUTTON_GHOST,
            "Ghost",
            "Minimal borderless action (`ButtonVariant::Ghost`) that reveals an elevated tint on hover.",
            ghost_btn,
        );

        // 7. Destructive
        let danger_btn = ui!(arena, t =>
            Button(
                "Destructive",
                variant: ButtonVariant::Danger,
                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let sec_destructive = self.button_section(
            arena,
            ANCHOR_BUTTON_DESTRUCTIVE,
            "Destructive",
            "Danger-tinted action (`ButtonVariant::Danger`) for irreversible delete or reset operations.",
            danger_btn,
        );

        // 8. Link
        let link_btn = ui!(arena, t =>
            Button(
                "Link",
                variant: ButtonVariant::Link,
                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let sec_link = self.button_section(
            arena,
            ANCHOR_BUTTON_LINK,
            "Link",
            "Inline text-only button (`ButtonVariant::Link`) with subtle accent underline rule.",
            link_btn,
        );

        // 9. Icon
        let icon_only = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                justify_center,
                gap: t.space.sm,
                children: [
                    Button(
                        "",
                        a11y_label: "Next",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        leading_icon: IconKind::ChevronRight,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "",
                        a11y_label: "Search",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Icon,
                        leading_icon: IconKind::Search,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "",
                        a11y_label: "Add",
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Icon,
                        leading_icon: IconKind::Plus,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                ],
            )
        );
        let sec_icon = self.button_section(
            arena,
            ANCHOR_BUTTON_ICON,
            "Icon",
            "Square icon-only triggers using ButtonSize::Icon and a GPU SDF IconKind glyph.",
            icon_only,
        );

        // 10. With Icon
        let with_icon_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                justify_center,
                gap: t.space.sm,
                children: [
                    Button(
                        "New Branch",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        leading_icon: IconKind::Plus,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    Button(
                        "Copy Link",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        leading_icon: IconKind::Copy,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "Continue",
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Sm,
                        trailing_icon: IconKind::ArrowRight,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                ],
            )
        );
        let sec_with_icon = self.button_section(
            arena,
            ANCHOR_BUTTON_WITH_ICON,
            "With Icon",
            "Place GPU icons at inline-start via .leading_icon(...) or inline-end via .trailing_icon(...).",
            with_icon_row,
        );

        // 11. Rounded
        let rounded_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                justify_center,
                gap: t.space.sm,
                children: [
                    Button(
                        "",
                        a11y_label: "Continue",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        rounded_full: true,
                        leading_icon: IconKind::ArrowRight,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "Pill Action",
                        variant: ButtonVariant::Primary,
                        rounded_full: true,
                        leading_icon: IconKind::Sparkles,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    Button(
                        "Custom Accent",
                        rounded_full: true,
                        style: ButtonStyle {
                            bg: Some(Rgba::hex(0x8B5CF6)),
                            fg: Some(Rgba::hex(0xFFFFFF)),
                            ..Default::default()
                        },
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        );
        let sec_rounded = self.button_section(
            arena,
            ANCHOR_BUTTON_ROUNDED,
            "Rounded",
            "Use .rounded_full(true) to make circular icon buttons or full-pill actions.",
            rounded_row,
        );

        // 12. Spinner
        let spinner_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                justify_center,
                gap: t.space.sm,
                children: [
                    Button(
                        "Generating",
                        variant: ButtonVariant::Outline,
                        loading: true,
                        loading_position: ButtonIconPosition::Start,
                    ),
                    Button(
                        "Downloading",
                        variant: ButtonVariant::Outline,
                        loading: true,
                        loading_position: ButtonIconPosition::End,
                    ),
                    Button("Please wait", variant: ButtonVariant::Primary, loading: true),
                ],
            )
        );
        let sec_spinner = self.button_section(
            arena,
            ANCHOR_BUTTON_SPINNER,
            "Spinner",
            "Render an animated GPU Spinner at Start (inline-start) or End (inline-end) while automatically disabling clicks.",
            spinner_row,
        );

        // 13. Button Group
        let bg_act = crate::Msg::SelectComponent(catalog::index_of(ComponentId::ButtonGroup));
        let grp_buttons = [
            ui!(arena, t =>
                Button(
                    "",
                    a11y_label: "Back",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    leading_icon: IconKind::ArrowLeft,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            ),
            ui!(arena, t =>
                Button(
                    "Archive",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            ),
            ui!(arena, t =>
                Button(
                    "Report",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            ),
            ui!(arena, t =>
                Button(
                    "Snooze",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    trailing_icon: IconKind::ChevronDown,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            ),
        ];
        let grp_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    ButtonGroup(grp_buttons),
                    Button(
                        "View ButtonGroup documentation",
                        variant: ButtonVariant::Link,
                        size: ButtonSize::Sm,
                        trailing_icon: IconKind::ArrowRight,
                        on_click: bg_act,
                    ),
                ],
            )
        );
        let sec_group = self.button_section(
            arena,
            ANCHOR_BUTTON_GROUP,
            "Button Group",
            "Compose split actions and segmented toolbars using ButtonGroup with shared hairline dividers.",
            grp_body,
        );
        let link_body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.sm,
                        children: [
                            // 14. As Link
                            button_link(
                                arena,
                                t,
                                "Login",
                                ButtonVariant::Outline,
                                ButtonSize::Default,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            button_link(
                                arena,
                                t,
                                "Get Started",
                                ButtonVariant::Primary,
                                ButtonSize::Default,
                                crate::Msg::Preview(crate::PreviewMsg::Primary),
                            ),
                        ],
                    ),
                    AlertBanner(
                        "Semantic Link Styling",
                        "Use button_link(...) or button_variants(theme, variant, size) to style navigation links as buttons without assigning button semantics to a link.",
                        tone: BadgeTone::Accent,
                    ),
                ],
            )
        );
        let sec_as_link = self.button_section(
            arena,
            ANCHOR_BUTTON_AS_LINK,
            "As Link",
            "Apply button styling to navigation links using button_variants(...) or the button_link(...) helper.",
            link_body,
        );
        let rtl_body = ui!(arena, t =>
            Column(
                items_end,
                gap: t.space.sm,
                children: [
                    // 15. RTL
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.sm,
                        children: [
                            Button(
                                "Continue",
                                variant: ButtonVariant::Primary,
                                direction: ButtonDirection::Rtl,
                                trailing_icon: IconKind::ArrowRight,
                                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                            ),
                            Button(
                                "Next Step",
                                variant: ButtonVariant::Outline,
                                direction: ButtonDirection::Rtl,
                                leading_icon: IconKind::ChevronRight,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            Button(
                                "Syncing",
                                variant: ButtonVariant::Secondary,
                                direction: ButtonDirection::Rtl,
                                loading: true,
                                loading_position: ButtonIconPosition::Start,
                            ),
                        ],
                    ),
                    Text(
                        "ButtonDirection::Rtl mirrors inline-start/end order and flips ArrowRight / ChevronRight glyphs automatically.",
                        color: c.text_muted,
                        size: 11.0,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_rtl = self.button_section(
            arena,
            ANCHOR_BUTTON_RTL,
            "RTL",
            "Right-to-left button composition with automatic icon mirroring and reversed start/end slots.",
            rtl_body,
        );

        vec![
            sec_cursor,
            sec_size,
            sec_default,
            sec_outline,
            sec_secondary,
            sec_ghost,
            sec_destructive,
            sec_link,
            sec_icon,
            sec_with_icon,
            sec_rounded,
            sec_spinner,
            sec_group,
            sec_as_link,
            sec_rtl,
        ]
    }
}
