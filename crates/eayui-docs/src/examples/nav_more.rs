use crate::DocsApp;
use eayui_components::{
    Accordion, AccordionItem, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Collapsible, MenuItem,
    Menubar, MenubarMenu, Pagination, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_accordion(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let open = self.preview.accordion_open;
        let faq_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: Accordion(
                    [
                        AccordionItem::new(
                            "How does GPU layout work?",
                            open[0],
                            crate::Msg::Preview(crate::PreviewMsg::Accordion(0)),
                        )
                        .body(ui!(arena, t =>
                            Text(
                                "Taffy computes flexbox bounds in microseconds and submits instanced SDF quads to wgpu.",
                                color: c.text_muted,
                                size: t.type_scale.small,
                            )
                        )),
                        AccordionItem::new(
                            "Can I override component styles?",
                            open[1],
                            crate::Msg::Preview(crate::PreviewMsg::Accordion(1)),
                        )
                        .body(ui!(arena, t =>
                            Text(
                                "Every primitive reads semantic EayTheme tokens and supports per-instance overrides.",
                                color: c.text_muted,
                                size: t.type_scale.small,
                            )
                        )),
                        AccordionItem::new(
                            "Does it run on WebAssembly?",
                            open[2],
                            crate::Msg::Preview(crate::PreviewMsg::Accordion(2)),
                        )
                        .body(ui!(arena, t =>
                            Text(
                                "Yes — compile to wasm32-unknown-unknown with automatic WebGPU and WebGL2 fallback.",
                                color: c.text_muted,
                                size: t.type_scale.small,
                            )
                        )),
                    ],
                    id: 1,
                ),
            )
        );

        let badge_row = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                children: [
                    Badge("v0.10.0", tone: BadgeTone::Accent),
                    Text(
                        "85 components · 0 unsafe blocks in UI layer",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                ],
            )
        );
        let rich_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: Accordion(
                    [
                        AccordionItem::new(
                            "Release Highlights & Artifacts",
                            true,
                            crate::previews::ACT_PREVIEW_SECONDARY,
                        )
                        .body(badge_row),
                        AccordionItem::new(
                            "Browser Compatibility Notes",
                            false,
                            crate::previews::ACT_PREVIEW_SECONDARY,
                        )
                        .body(ui!(arena, t =>
                            Text(
                                "Supports Chrome, Safari, Edge, and Firefox via WebGPU or WebGL2.",
                                color: c.text_muted,
                                size: t.type_scale.small,
                            )
                        )),
                    ],
                    id: 2,
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Interactive FAQ Accordion",
                "Click headers to expand or collapse multiple sections simultaneously.",
                faq_wrap,
            ),
            self.example_frame(
                arena,
                "Rich Content Panels",
                "Accordion items accept arbitrary composed UI trees including badges and controls.",
                rich_wrap,
            ),
        ]
    }

    pub(super) fn examples_breadcrumb(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let seps = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    Breadcrumb(
                        [
                            BreadcrumbItem::link("Home", crate::previews::ACT_PREVIEW_SECONDARY),
                            BreadcrumbItem::link(
                                "Components",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::current("Breadcrumb"),
                        ],
                    ),
                    Breadcrumb(
                        [
                            BreadcrumbItem::link("eayui", crate::previews::ACT_PREVIEW_SECONDARY),
                            BreadcrumbItem::link("crates", crate::previews::ACT_PREVIEW_SECONDARY),
                            BreadcrumbItem::link(
                                "eayui-docs",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::current("examples"),
                        ],
                        separator: "›",
                    ),
                    Breadcrumb(
                        [
                            BreadcrumbItem::link(
                                "Workspace",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::link(
                                "Production",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::link(
                                "Deployments",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::current("rel-2026-12"),
                        ],
                        separator: "→",
                    ),
                ],
            )
        );

        let collapsed = ui!(arena, t =>
            Breadcrumb(
                [
                    BreadcrumbItem::link("Root", crate::previews::ACT_PREVIEW_SECONDARY),
                    BreadcrumbItem::link("Library", crate::previews::ACT_PREVIEW_SECONDARY),
                    BreadcrumbItem::link("Components", crate::previews::ACT_PREVIEW_SECONDARY),
                    BreadcrumbItem::link("Forms", crate::previews::ACT_PREVIEW_SECONDARY),
                    BreadcrumbItem::current("Field"),
                ],
                max_items: 3,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Slash, Chevron & Arrow Separators",
                "Customize separator glyphs to match editorial or filesystem paths.",
                seps,
            ),
            self.example_frame(
                arena,
                "Collapsed Deep Hierarchy",
                "max_items keeps the first and last segments and moves the rest into a menu.",
                collapsed,
            ),
        ]
    }

    pub(super) fn examples_collapsible(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let live_wrap = ui!(arena, t =>
            Column(
                w: 400.0,
                child: Collapsible(
                    "@eayui starred 3 repositories",
                    self.preview.collapsible_open,
                    crate::Msg::Preview(crate::PreviewMsg::CollapsibleToggle),
                    body: Column(
                        gap: t.space.xs,
                        children: [
                            for lbl in [
                                "eayui-core · 2.1 ms build",
                                "eayui-components · 85 primitives",
                                "eayui-docs · WASM live docs",
                            ]
                            .into_iter() {
                                Container(
                                    p: t.space.sm,
                                    bg: c.elevated,
                                    border: (1.0, c.border),
                                    rounded: t.radius.sm,
                                    child: Text(lbl, color: c.text, size: t.type_scale.small),
                                )
                            }
                        ],
                    ),
                ),
            )
        );
        let adv_wrap = ui!(arena, t =>
            Column(
                w: 400.0,
                child: Collapsible(
                    "Advanced GPU Pipeline Flags",
                    true,
                    crate::previews::ACT_PREVIEW_SECONDARY,
                    body: Column(
                        gap: t.space.xs,
                        p: t.space.sm,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.sm,
                        children: [
                            Text(
                                "MSAA Samples: 4x",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: Medium,
                            ),
                            Text(
                                "Present Mode: AutoVsync (120 Hz capped)",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                        ],
                    ),
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Interactive Repository List",
                "Click the trigger row to toggle the stacked repository cards.",
                live_wrap,
            ),
            self.example_frame(
                arena,
                "Expanded Advanced Settings Disclosure",
                "Ideal for progressive disclosure inside configuration forms.",
                adv_wrap,
            ),
        ]
    }

    pub(super) fn examples_menubar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let desktop = ui!(arena, t =>
            Menubar(
                [
                    MenubarMenu::new(
                        "File",
                        crate::Msg::Preview(crate::PreviewMsg::Menubar(0)),
                        [
                            MenuItem::new(
                                "New Workspace",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(0)),
                            )
                            .shortcut("Cmd+N"),
                            MenuItem::new(
                                "Open Recent...",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(0)),
                            )
                            .shortcut("Cmd+O"),
                            MenuItem::new(
                                "Save All",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(0)),
                            )
                            .shortcut("Cmd+S"),
                        ],
                    ),
                    MenubarMenu::new(
                        "Edit",
                        crate::Msg::Preview(crate::PreviewMsg::Menubar(1)),
                        [
                            MenuItem::new(
                                "Undo",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(1)),
                            )
                            .shortcut("Cmd+Z"),
                            MenuItem::new(
                                "Redo",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(1)),
                            )
                            .shortcut("Shift+Cmd+Z"),
                            MenuItem::new(
                                "Find in Files",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(1)),
                            )
                            .shortcut("Shift+Cmd+F"),
                        ],
                    ),
                    MenubarMenu::new(
                        "View",
                        crate::Msg::Preview(crate::PreviewMsg::Menubar(2)),
                        [
                            MenuItem::new(
                                "Command Palette",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(2)),
                            )
                            .shortcut("Cmd+K"),
                            MenuItem::new(
                                "Toggle Sidebar",
                                crate::Msg::Preview(crate::PreviewMsg::Menubar(2)),
                            )
                            .shortcut("Cmd+B"),
                        ],
                    ),
                ],
                self.preview.menubar_active,
            )
        );

        let compact = ui!(arena, t =>
            Menubar(
                [
                    MenubarMenu::new(
                        "Canvas",
                        crate::previews::ACT_PREVIEW_SECONDARY,
                        [
                            MenuItem::new("Zoom to Fit", crate::previews::ACT_PREVIEW_SECONDARY)
                                .shortcut("Shift+1"),
                        ],
                    ),
                    MenubarMenu::new(
                        "Export",
                        crate::previews::ACT_PREVIEW_SECONDARY,
                        [
                            MenuItem::new("Export PNG", crate::previews::ACT_PREVIEW_SECONDARY)
                                .shortcut("Cmd+E"),
                        ],
                    ),
                ],
                None,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Desktop Application Menubar",
                "Click File, Edit, or View to inspect dropdown menus with shortcut hints.",
                desktop,
            ),
            self.example_frame(
                arena,
                "Minimal Canvas Menubar",
                "Two-menu bar suited for embedded editors and preview toolbars.",
                compact,
            ),
        ]
    }

    pub(super) fn examples_pagination(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let live_col = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Pagination(
                        self.preview.pagination.current,
                        10,
                        crate::Msg::Preview(crate::PreviewMsg::PagePrev),
                        crate::Msg::Preview(crate::PreviewMsg::PageNext),
                        |i| crate::Msg::Preview(crate::PreviewMsg::Page(i)),
                    ),
                    Text(
                        format!(
                            "Showing page {} of 10 (100 total items)",
                            self.preview.pagination.current
                        ),
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let bounds = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    Pagination(
                        1,
                        5,
                        crate::Msg::Preview(crate::PreviewMsg::PagePrev),
                        crate::Msg::Preview(crate::PreviewMsg::PageNext),
                        |i| crate::Msg::Preview(crate::PreviewMsg::Page(i)),
                    ),
                    Pagination(
                        5,
                        5,
                        crate::Msg::Preview(crate::PreviewMsg::PagePrev),
                        crate::Msg::Preview(crate::PreviewMsg::PageNext),
                        |i| crate::Msg::Preview(crate::PreviewMsg::Page(i)),
                    ),
                ],
            )
        );

        let variants =
            crate::previews::pagination_demo::variant_frames(arena, t, &self.preview.pagination);
        let mut frames = vec![
            self.example_frame(
                arena,
                "Interactive 10-Page Bar",
                "Click page numbers or Previous / Next to step through results.",
                live_col,
            ),
            self.example_frame(
                arena,
                "First & Last Boundary States",
                "Automatically disables Previous on page 1 and Next on the final page.",
                bounds,
            ),
        ];
        for (title, desc, body) in variants {
            frames.push(self.example_frame(arena, title, desc, body));
        }
        frames
    }
}
