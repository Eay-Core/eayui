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
    ButtonStyle, ButtonVariant, IconKind, button_link,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_mono};

impl DocsApp {
    fn button_section(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        let frame = self.example_frame(arena, title, desc, body);
        div()
            .col()
            .w_full()
            .anchor(anchor)
            .child(frame)
            .build(arena)
    }

    pub(super) fn examples_button(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Cursor
        let cursor_demo = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Hover to preview pointer feedback")
                    .variant(ButtonVariant::Outline)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
                text(
                    arena,
                    "In eayui, any enabled Button with .on_click(...) automatically switches the native/WASM canvas cursor to pointer and triggers smooth GPU hover_bg interpolation.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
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
                let b_text = Button::new(label)
                    .variant(ButtonVariant::Outline)
                    .size(text_sz)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t);
                let b_icon = Button::new("")
                    .a11y_label(format!("{label} icon button"))
                    .variant(ButtonVariant::Outline)
                    .size(icon_sz)
                    .leading_icon(IconKind::ArrowRight)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t);
                div()
                    .row()
                    .items_center()
                    .gap(t.space.xs)
                    .children([b_text, b_icon])
                    .build(arena)
            };
        let row_xs = size_pair(arena, "Extra Small", ButtonSize::Xs, ButtonSize::IconXs);
        let row_sm = size_pair(arena, "Small", ButtonSize::Sm, ButtonSize::IconSm);
        let row_md = size_pair(arena, "Default", ButtonSize::Default, ButtonSize::Icon);
        let row_lg = size_pair(arena, "Large", ButtonSize::Lg, ButtonSize::IconLg);
        let size_grid = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.md)
            .children([row_xs, row_sm, row_md, row_lg])
            .build(arena);
        let sec_size = self.button_section(
            arena,
            ANCHOR_BUTTON_SIZE,
            "Size",
            "Use ButtonSize::Xs, Sm, Default, Lg for text buttons and IconXs, IconSm, Icon, IconLg for crisp square icon buttons.",
            size_grid,
        );

        // 3. Default (Primary)
        let def_btn = Button::new("Button")
            .variant(ButtonVariant::Primary)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
            .build(arena, t);
        let sec_default = self.button_section(
            arena,
            ANCHOR_BUTTON_DEFAULT,
            "Default",
            "Primary solid accent fill (`ButtonVariant::Primary`) for the highest-emphasis action.",
            def_btn,
        );

        // 4. Outline
        let out_btn = Button::new("Outline")
            .variant(ButtonVariant::Outline)
            .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let sec_outline = self.button_section(
            arena,
            ANCHOR_BUTTON_OUTLINE,
            "Outline",
            "Transparent surface with a crisp hairline border (`ButtonVariant::Outline`).",
            out_btn,
        );

        // 5. Secondary
        let sec_btn = Button::new("Secondary")
            .variant(ButtonVariant::Secondary)
            .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let sec_secondary = self.button_section(
            arena,
            ANCHOR_BUTTON_SECONDARY,
            "Secondary",
            "Elevated surface fill (`ButtonVariant::Secondary`) for supporting actions alongside a primary CTA.",
            sec_btn,
        );

        // 6. Ghost
        let ghost_btn = Button::new("Ghost")
            .variant(ButtonVariant::Ghost)
            .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let sec_ghost = self.button_section(
            arena,
            ANCHOR_BUTTON_GHOST,
            "Ghost",
            "Minimal borderless action (`ButtonVariant::Ghost`) that reveals an elevated tint on hover.",
            ghost_btn,
        );

        // 7. Destructive
        let danger_btn = Button::new("Destructive")
            .variant(ButtonVariant::Danger)
            .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let sec_destructive = self.button_section(
            arena,
            ANCHOR_BUTTON_DESTRUCTIVE,
            "Destructive",
            "Danger-tinted action (`ButtonVariant::Danger`) for irreversible delete or reset operations.",
            danger_btn,
        );

        // 8. Link
        let link_btn = Button::new("Link")
            .variant(ButtonVariant::Link)
            .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let sec_link = self.button_section(
            arena,
            ANCHOR_BUTTON_LINK,
            "Link",
            "Inline text-only button (`ButtonVariant::Link`) with subtle accent underline rule.",
            link_btn,
        );

        // 9. Icon
        let icon_only = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .children([
                Button::new("")
                    .a11y_label("Next")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .leading_icon(IconKind::ChevronRight)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("")
                    .a11y_label("Search")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Icon)
                    .leading_icon(IconKind::Search)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("")
                    .a11y_label("Add")
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Icon)
                    .leading_icon(IconKind::Plus)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
            ])
            .build(arena);
        let sec_icon = self.button_section(
            arena,
            ANCHOR_BUTTON_ICON,
            "Icon",
            "Square icon-only triggers using ButtonSize::Icon and a GPU SDF IconKind glyph.",
            icon_only,
        );

        // 10. With Icon
        let with_icon_row = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .children([
                Button::new("New Branch")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .leading_icon(IconKind::Plus)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
                Button::new("Copy Link")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .leading_icon(IconKind::Copy)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Continue")
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Sm)
                    .trailing_icon(IconKind::ArrowRight)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
            ])
            .build(arena);
        let sec_with_icon = self.button_section(
            arena,
            ANCHOR_BUTTON_WITH_ICON,
            "With Icon",
            "Place GPU icons at inline-start via .leading_icon(...) or inline-end via .trailing_icon(...).",
            with_icon_row,
        );

        // 11. Rounded
        let rounded_row = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .children([
                Button::new("")
                    .a11y_label("Continue")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .rounded_full(true)
                    .leading_icon(IconKind::ArrowRight)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Pill Action")
                    .variant(ButtonVariant::Primary)
                    .rounded_full(true)
                    .leading_icon(IconKind::Sparkles)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
                Button::new("Custom Accent")
                    .rounded_full(true)
                    .style(ButtonStyle {
                        bg: Some(Rgba::hex(0x8B5CF6)),
                        fg: Some(Rgba::hex(0xFFFFFF)),
                        ..Default::default()
                    })
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);
        let sec_rounded = self.button_section(
            arena,
            ANCHOR_BUTTON_ROUNDED,
            "Rounded",
            "Use .rounded_full(true) to make circular icon buttons or full-pill actions.",
            rounded_row,
        );

        // 12. Spinner
        let spinner_row = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .children([
                Button::new("Generating")
                    .variant(ButtonVariant::Outline)
                    .loading(true)
                    .loading_position(ButtonIconPosition::Start)
                    .build(arena, t),
                Button::new("Downloading")
                    .variant(ButtonVariant::Outline)
                    .loading(true)
                    .loading_position(ButtonIconPosition::End)
                    .build(arena, t),
                Button::new("Please wait")
                    .variant(ButtonVariant::Primary)
                    .loading(true)
                    .build(arena, t),
            ])
            .build(arena);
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
            Button::new("")
                .a11y_label("Back")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::ArrowLeft)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Archive")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Report")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Snooze")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .trailing_icon(IconKind::ChevronDown)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ];
        let grp = ButtonGroup::new(grp_buttons).build(arena, t);
        let grp_link = Button::new("View ButtonGroup documentation")
            .variant(ButtonVariant::Link)
            .size(ButtonSize::Sm)
            .trailing_icon(IconKind::ArrowRight)
            .on_click(bg_act)
            .build(arena, t);
        let grp_body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([grp, grp_link])
            .build(arena);
        let sec_group = self.button_section(
            arena,
            ANCHOR_BUTTON_GROUP,
            "Button Group",
            "Compose split actions and segmented toolbars using ButtonGroup with shared hairline dividers.",
            grp_body,
        );

        // 14. As Link
        let link_out = button_link(
            arena,
            t,
            "Login",
            ButtonVariant::Outline,
            ButtonSize::Default,
            crate::previews::ACT_PREVIEW_SECONDARY,
        );
        let link_pri = button_link(
            arena,
            t,
            "Get Started",
            ButtonVariant::Primary,
            ButtonSize::Default,
            crate::Msg::Preview(crate::PreviewMsg::Primary),
        );
        let link_row = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .children([link_out, link_pri])
            .build(arena);
        let link_note = AlertBanner::new(
            "Semantic Link Styling",
            "Use button_link(...) or button_variants(theme, variant, size) to style navigation links as buttons without assigning button semantics to a link.",
        )
        .tone(BadgeTone::Accent)
        .build(arena, t);
        let link_body = div()
            .col()
            .w_full()
            .items_center()
            .gap(t.space.md)
            .children([link_row, link_note])
            .build(arena);
        let sec_as_link = self.button_section(
            arena,
            ANCHOR_BUTTON_AS_LINK,
            "As Link",
            "Apply button styling to navigation links using button_variants(...) or the button_link(...) helper.",
            link_body,
        );

        // 15. RTL
        let rtl_row = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.sm)
            .children([
                Button::new("Continue")
                    .variant(ButtonVariant::Primary)
                    .direction(ButtonDirection::Rtl)
                    .trailing_icon(IconKind::ArrowRight)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
                Button::new("Next Step")
                    .variant(ButtonVariant::Outline)
                    .direction(ButtonDirection::Rtl)
                    .leading_icon(IconKind::ChevronRight)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Syncing")
                    .variant(ButtonVariant::Secondary)
                    .direction(ButtonDirection::Rtl)
                    .loading(true)
                    .loading_position(ButtonIconPosition::Start)
                    .build(arena, t),
            ])
            .build(arena);
        let rtl_caption = text_mono(
            arena,
            "ButtonDirection::Rtl mirrors inline-start/end order and flips ArrowRight / ChevronRight glyphs automatically.",
            c.text_muted,
            11.0,
        );
        let rtl_body = div()
            .col()
            .items_end()
            .gap(t.space.sm)
            .children([rtl_row, rtl_caption])
            .build(arena);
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
