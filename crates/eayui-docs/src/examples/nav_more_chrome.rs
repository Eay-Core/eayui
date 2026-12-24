use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Kbd, ScrollArea, Separator,
    ToggleGroup, ToggleGroupItem, Toolbar, ui,
};
use eayui_core::{NodeId, ScrollId, UiArena};

const SCROLL_EX_CHANGELOG: ScrollId = 9101;
const SCROLL_EX_LOGS: ScrollId = 9102;

impl DocsApp {
    pub(super) fn examples_scroll_area(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let tags: Vec<NodeId> = (1..=16)
            .map(|i| {
                ui!(arena, t =>
                    Column(
                        w_full,
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                py: 4.0,
                                children: [
                                    Text(
                                        format!("v0.{}.0-beta", 20 - i),
                                        color: c.text,
                                        size: t.type_scale.small,
                                    ),
                                    Badge("tag", tone: BadgeTone::Neutral),
                                ],
                            ),
                            Separator::horizontal(),
                        ],
                    )
                )
            })
            .collect();
        let release_scroll = ScrollArea::new(SCROLL_EX_CHANGELOG, 170.0)
            .width(340.0)
            .children(tags)
            .build(arena, t);

        let logs: Vec<NodeId> = (1..=14)
            .map(|i| {
                ui!(arena, t =>
                    Text(
                        format!("[00:{i:02}.142] compiled shader pipeline #{i} (0.18ms)"),
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                    )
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
        let editorial = ui!(arena, t =>
            Column(
                w: 360.0,
                gap: 4.0,
                children: [
                    Text(
                        "eayui Primitives",
                        color: c.text,
                        size: t.type_scale.body,
                        weight: SemiBold,
                    ),
                    Text(
                        "An open-source Pure Rust GPU component library.",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                    Separator::horizontal().margin(8.0),
                    Row(
                        items_center,
                        gap: t.space.md,
                        children: [
                            Text("Blog", color: c.text, size: t.type_scale.small),
                            Separator::vertical().length(16.0),
                            Text("Docs", color: c.text, size: t.type_scale.small),
                            Separator::vertical().length(16.0),
                            Text("Source", color: c.text, size: t.type_scale.small),
                        ],
                    ),
                ],
            )
        );

        let menu_list = ui!(arena, t =>
            Column(
                w: 260.0,
                p: t.space.sm,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                gap: 6.0,
                children: [
                    Text("Account Settings", color: c.text, size: t.type_scale.small),
                    Text("API Tokens", color: c.text, size: t.type_scale.small),
                    Separator::horizontal().margin(2.0),
                    Text("Billing & Invoices", color: c.text, size: t.type_scale.small),
                    Separator::horizontal().margin(2.0),
                    Text("Sign Out", color: c.danger, size: t.type_scale.small),
                ],
            )
        );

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

        let fmt = ui!(arena, t =>
            ToggleGroup(
                [
                    ToggleGroupItem::new("B", true, crate::previews::ACT_PREVIEW_SECONDARY),
                    ToggleGroupItem::new("I", true, crate::previews::ACT_PREVIEW_SECONDARY),
                    ToggleGroupItem::new("U", false, crate::previews::ACT_PREVIEW_SECONDARY),
                ],
                size: ControlSize::Sm,
            )
        );
        let align = ui!(arena, t =>
            ToggleGroup(
                [
                    ToggleGroupItem::new("Left", true, crate::previews::ACT_PREVIEW_SECONDARY),
                    ToggleGroupItem::new("Center", false, crate::previews::ACT_PREVIEW_SECONDARY),
                    ToggleGroupItem::new("Right", false, crate::previews::ACT_PREVIEW_SECONDARY),
                ],
                size: ControlSize::Sm,
            )
        );
        let editor_tb = ui!(arena, t =>
            Toolbar(
                [
                    fmt,
                    Separator::vertical().length(18.0).build(arena, t),
                    align,
                    Separator::vertical().length(18.0).build(arena, t),
                    ui!(arena, t =>
                        Button(
                            "Publish",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        )
                    ),
                ],
            )
        );

        let canvas_tb = ui!(arena, t =>
            Toolbar(
                [
                    ui!(arena, t =>
                        Button(
                            "",
                            a11y_label: "Search",
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            leading_icon: IconKind::Search,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        )
                    ),
                    ui!(arena, t =>
                        Button(
                            "",
                            a11y_label: "Toggle grid",
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            leading_icon: IconKind::Grid,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        )
                    ),
                    Separator::vertical().length(18.0).build(arena, t),
                    ui!(arena, t => Kbd("100%")),
                    Separator::vertical().length(18.0).build(arena, t),
                    ui!(arena, t =>
                        Button(
                            "Run",
                            variant: ButtonVariant::Secondary,
                            size: ControlSize::Sm,
                            leading_icon: IconKind::Sparkles,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        )
                    ),
                ],
            )
        );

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
