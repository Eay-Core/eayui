use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Kbd, ScrollArea, Separator,
    ToggleGroup, ToggleGroupItem, Toolbar,
};
use eayui_core::{NodeId, ScrollId, UiArena, div, text, text_semibold};

const SCROLL_EX_CHANGELOG: ScrollId = 9101;
const SCROLL_EX_LOGS: ScrollId = 9102;

impl DocsApp {
    pub(super) fn examples_scroll_area(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let tags: Vec<NodeId> = (1..=16)
            .map(|i| {
                let row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .py(4.0)
                    .children([
                        text(
                            arena,
                            format!("v0.{}.0-beta", 20 - i),
                            c.text,
                            t.type_scale.small,
                        ),
                        Badge::new("tag").tone(BadgeTone::Neutral).build(arena, t),
                    ])
                    .build(arena);
                let sep = Separator::horizontal().build(arena, t);
                div().col().w_full().children([row, sep]).build(arena)
            })
            .collect();
        let release_scroll = ScrollArea::new(SCROLL_EX_CHANGELOG, 170.0)
            .width(340.0)
            .children(tags)
            .build(arena, t);

        let logs: Vec<NodeId> = (1..=14)
            .map(|i| {
                text(
                    arena,
                    format!("[00:{i:02}.142] compiled shader pipeline #{i} (0.18ms)"),
                    c.text_secondary,
                    t.type_scale.caption,
                )
            })
            .collect();
        let log_scroll = ScrollArea::new(SCROLL_EX_LOGS, 130.0)
            .width(420.0)
            .children(logs)
            .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Release Tags Viewport",
                "Wheel-scrollable bordered list with per-row separators and badges.",
                release_scroll,
            ),
            self.example_frame(
                arena,
                "Build Output Stream",
                "Compact fixed-height scrollable log region with GPU clipping.",
                log_scroll,
            ),
        ]
    }

    pub(super) fn examples_separator(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let heading = text_semibold(arena, "eayui Primitives", c.text, t.type_scale.body);
        let sub = text(
            arena,
            "An open-source Pure Rust GPU component library.",
            c.text_muted,
            t.type_scale.small,
        );
        let h_sep = Separator::horizontal().margin(8.0).build(arena, t);
        let links = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                text(arena, "Blog", c.text, t.type_scale.small),
                Separator::vertical().length(16.0).build(arena, t),
                text(arena, "Docs", c.text, t.type_scale.small),
                Separator::vertical().length(16.0).build(arena, t),
                text(arena, "Source", c.text, t.type_scale.small),
            ])
            .build(arena);
        let editorial = div()
            .col()
            .w(360.0)
            .gap(4.0)
            .children([heading, sub, h_sep, links])
            .build(arena);

        let menu_list = div()
            .col()
            .w(260.0)
            .p(t.space.sm)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .gap(6.0)
            .children([
                text(arena, "Account Settings", c.text, t.type_scale.small),
                text(arena, "API Tokens", c.text, t.type_scale.small),
                Separator::horizontal().margin(2.0).build(arena, t),
                text(arena, "Billing & Invoices", c.text, t.type_scale.small),
                Separator::horizontal().margin(2.0).build(arena, t),
                text(arena, "Sign Out", c.danger, t.type_scale.small),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Horizontal & Vertical Composition",
                "Combines a horizontal section divider with vertical inline link separators.",
                editorial,
            ),
            self.example_frame(
                arena,
                "Menu Group Dividers",
                "Subtle 1px rules separating semantic command groups inside panels.",
                menu_list,
            ),
        ]
    }

    pub(super) fn examples_toolbar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let fmt = ToggleGroup::new([
            ToggleGroupItem::new("B", true, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("I", true, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("U", false, crate::previews::ACT_PREVIEW_SECONDARY),
        ])
        .size(ControlSize::Sm)
        .build(arena, t);
        let align = ToggleGroup::new([
            ToggleGroupItem::new("Left", true, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Center", false, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Right", false, crate::previews::ACT_PREVIEW_SECONDARY),
        ])
        .size(ControlSize::Sm)
        .build(arena, t);
        let editor_tb = Toolbar::new([
            fmt,
            Separator::vertical().length(18.0).build(arena, t),
            align,
            Separator::vertical().length(18.0).build(arena, t),
            Button::new("Publish")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
        ])
        .build(arena, t);

        let canvas_tb = Toolbar::new([
            Button::new("")
                .a11y_label("Search")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .leading_icon(IconKind::Search)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("")
                .a11y_label("Toggle grid")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .leading_icon(IconKind::Grid)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Separator::vertical().length(18.0).build(arena, t),
            Kbd::new("100%").build(arena, t),
            Separator::vertical().length(18.0).build(arena, t),
            Button::new("Run")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .leading_icon(IconKind::Sparkles)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
        ])
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Rich Text Formatting Toolbar",
                "Joins ToggleGroups, vertical Separators, and a primary Publish action.",
                editor_tb,
            ),
            self.example_frame(
                arena,
                "Canvas Inspector Toolbar",
                "Icon actions, zoom keycap readout, and secondary run button.",
                canvas_tb,
            ),
        ]
    }
}
