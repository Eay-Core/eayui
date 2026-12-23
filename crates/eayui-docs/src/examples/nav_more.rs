use crate::DocsApp;
use eayui_components::{
    Accordion, AccordionItem, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Collapsible, MenuItem,
    Menubar, MenubarMenu, Pagination,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium};

impl DocsApp {
    pub(super) fn examples_accordion(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let open = self.preview.accordion_open;

        let faq = Accordion::new([
            AccordionItem::new(
                "How does GPU layout work?",
                open[0],
                crate::Msg::Preview(crate::PreviewMsg::Accordion(0)),
            )
            .body(text(
                arena,
                "Taffy computes flexbox bounds in microseconds and submits instanced SDF quads to wgpu.",
                c.text_muted,
                t.type_scale.small,
            )),
            AccordionItem::new(
                "Can I override component styles?",
                open[1],
                crate::Msg::Preview(crate::PreviewMsg::Accordion(1)),
            )
            .body(text(
                arena,
                "Every primitive reads semantic EayTheme tokens and supports per-instance overrides.",
                c.text_muted,
                t.type_scale.small,
            )),
            AccordionItem::new(
                "Does it run on WebAssembly?",
                open[2],
                crate::Msg::Preview(crate::PreviewMsg::Accordion(2)),
            )
            .body(text(
                arena,
                "Yes — compile to wasm32-unknown-unknown with automatic WebGPU and WebGL2 fallback.",
                c.text_muted,
                t.type_scale.small,
            )),
        ])
        .id(1)
        .build(arena, t);
        let faq_wrap = div().col().w(460.0).child(faq).build(arena);

        let badge_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Badge::new("v0.10.0")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                text(
                    arena,
                    "85 components · 0 unsafe blocks in UI layer",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);
        let rich = Accordion::new([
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
            .body(text(
                arena,
                "Supports Chrome, Safari, Edge, and Firefox via WebGPU or WebGL2.",
                c.text_muted,
                t.type_scale.small,
            )),
        ])
        .id(2)
        .build(arena, t);
        let rich_wrap = div().col().w(460.0).child(rich).build(arena);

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

        let default_bc = Breadcrumb::new([
            BreadcrumbItem::link("Home", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Components", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::current("Breadcrumb"),
        ])
        .build(arena, t);

        let custom_sep = Breadcrumb::new([
            BreadcrumbItem::link("eayui", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("crates", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("eayui-docs", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::current("examples"),
        ])
        .separator("›")
        .build(arena, t);

        let arrow_sep = Breadcrumb::new([
            BreadcrumbItem::link("Workspace", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Production", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Deployments", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::current("rel-2026-12"),
        ])
        .separator("→")
        .build(arena, t);

        let seps = div()
            .col()
            .gap(t.space.md)
            .children([default_bc, custom_sep, arrow_sep])
            .build(arena);

        let collapsed = Breadcrumb::new([
            BreadcrumbItem::link("Root", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Library", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Components", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Forms", crate::previews::ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::current("Field"),
        ])
        .max_items(3)
        .build(arena, t);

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

        let rows: Vec<NodeId> = [
            "eayui-core · 2.1 ms build",
            "eayui-components · 85 primitives",
            "eayui-docs · WASM live docs",
        ]
        .into_iter()
        .map(|lbl| {
            div()
                .p(t.space.sm)
                .bg(c.elevated)
                .border(1.0, c.border)
                .rounded(t.radius.sm)
                .child(text(arena, lbl, c.text, t.type_scale.small))
                .build(arena)
        })
        .collect();
        let body = div().col().gap(t.space.xs).children(rows).build(arena);
        let live = Collapsible::new(
            "@eayui starred 3 repositories",
            self.preview.collapsible_open,
            crate::Msg::Preview(crate::PreviewMsg::CollapsibleToggle),
        )
        .body(body)
        .build(arena, t);
        let live_wrap = div().col().w(400.0).child(live).build(arena);

        let adv_body = div()
            .col()
            .gap(t.space.xs)
            .p(t.space.sm)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.sm)
            .children([
                text_medium(arena, "MSAA Samples: 4x", c.text, t.type_scale.small),
                text(
                    arena,
                    "Present Mode: AutoVsync (120 Hz capped)",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let expanded = Collapsible::new(
            "Advanced GPU Pipeline Flags",
            true,
            crate::previews::ACT_PREVIEW_SECONDARY,
        )
        .body(adv_body)
        .build(arena, t);
        let adv_wrap = div().col().w(400.0).child(expanded).build(arena);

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

        let desktop = Menubar::new(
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
                        MenuItem::new("Undo", crate::Msg::Preview(crate::PreviewMsg::Menubar(1)))
                            .shortcut("Cmd+Z"),
                        MenuItem::new("Redo", crate::Msg::Preview(crate::PreviewMsg::Menubar(1)))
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
        .build(arena, t);

        let compact = Menubar::new(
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
        .build(arena, t);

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

        let live = Pagination::new(
            self.preview.pagination.current,
            10,
            crate::Msg::Preview(crate::PreviewMsg::PagePrev),
            crate::Msg::Preview(crate::PreviewMsg::PageNext),
            |i| crate::Msg::Preview(crate::PreviewMsg::Page(i)),
        )
        .build(arena, t);
        let caption = text(
            arena,
            format!(
                "Showing page {} of 10 (100 total items)",
                self.preview.pagination.current
            ),
            c.text_muted,
            t.type_scale.caption,
        );
        let live_col = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([live, caption])
            .build(arena);

        let start = Pagination::new(
            1,
            5,
            crate::Msg::Preview(crate::PreviewMsg::PagePrev),
            crate::Msg::Preview(crate::PreviewMsg::PageNext),
            |i| crate::Msg::Preview(crate::PreviewMsg::Page(i)),
        )
        .build(arena, t);
        let end = Pagination::new(
            5,
            5,
            crate::Msg::Preview(crate::PreviewMsg::PagePrev),
            crate::Msg::Preview(crate::PreviewMsg::PageNext),
            |i| crate::Msg::Preview(crate::PreviewMsg::Page(i)),
        )
        .build(arena, t);
        let bounds = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([start, end])
            .build(arena);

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
