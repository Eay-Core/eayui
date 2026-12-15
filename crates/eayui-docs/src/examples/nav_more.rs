use crate::DocsApp;
use crate::previews::{
    ACT_PREVIEW_ACCORDION_BASE, ACT_PREVIEW_COLLAPSIBLE_TOGGLE, ACT_PREVIEW_MENUBAR_BASE,
    ACT_PREVIEW_PAGE_BASE, ACT_PREVIEW_PAGE_NEXT, ACT_PREVIEW_PAGE_PREV, ACT_PREVIEW_PRIMARY,
    ACT_PREVIEW_SECONDARY,
};
use eayui_components::{
    Accordion, AccordionItem, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant,
    Collapsible, ControlSize, IconKind, Kbd, MenuItem, Menubar, MenubarMenu, Pagination,
    ScrollArea, Separator, ToggleGroup, ToggleGroupItem, Toolbar,
};
use eayui_core::{NodeId, ScrollId, UiArena, div, text, text_medium, text_semibold};

const SCROLL_EX_CHANGELOG: ScrollId = 9101;
const SCROLL_EX_LOGS: ScrollId = 9102;

impl DocsApp {
    pub(super) fn examples_accordion(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let open = self.preview.accordion_open;

        let faq = Accordion::new([
            AccordionItem::new(
                "How does GPU layout work?",
                open[0],
                ACT_PREVIEW_ACCORDION_BASE,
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
                ACT_PREVIEW_ACCORDION_BASE + 1,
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
                ACT_PREVIEW_ACCORDION_BASE + 2,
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
                ACT_PREVIEW_SECONDARY,
            )
            .body(badge_row),
            AccordionItem::new("Browser Compatibility Notes", false, ACT_PREVIEW_SECONDARY).body(
                text(
                    arena,
                    "Supports Chrome, Safari, Edge, and Firefox via WebGPU or WebGL2.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ),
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
            BreadcrumbItem::link("Home", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Components", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::current("Breadcrumb"),
        ])
        .build(arena, t);

        let custom_sep = Breadcrumb::new([
            BreadcrumbItem::link("eayui", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("crates", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("eayui-docs", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::current("examples"),
        ])
        .separator("›")
        .build(arena, t);

        let arrow_sep = Breadcrumb::new([
            BreadcrumbItem::link("Workspace", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Production", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Deployments", ACT_PREVIEW_SECONDARY),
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
            BreadcrumbItem::link("Root", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("...", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::link("Forms", ACT_PREVIEW_SECONDARY),
            BreadcrumbItem::current("Field"),
        ])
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
                "Compact ellipsis segment for deep multi-level routes.",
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
            ACT_PREVIEW_COLLAPSIBLE_TOGGLE,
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
        let expanded = Collapsible::new("Advanced GPU Pipeline Flags", true, ACT_PREVIEW_SECONDARY)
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
                    ACT_PREVIEW_MENUBAR_BASE,
                    [
                        MenuItem::new("New Workspace", ACT_PREVIEW_MENUBAR_BASE).shortcut("Cmd+N"),
                        MenuItem::new("Open Recent...", ACT_PREVIEW_MENUBAR_BASE).shortcut("Cmd+O"),
                        MenuItem::new("Save All", ACT_PREVIEW_MENUBAR_BASE).shortcut("Cmd+S"),
                    ],
                ),
                MenubarMenu::new(
                    "Edit",
                    ACT_PREVIEW_MENUBAR_BASE + 1,
                    [
                        MenuItem::new("Undo", ACT_PREVIEW_MENUBAR_BASE + 1).shortcut("Cmd+Z"),
                        MenuItem::new("Redo", ACT_PREVIEW_MENUBAR_BASE + 1).shortcut("Shift+Cmd+Z"),
                        MenuItem::new("Find in Files", ACT_PREVIEW_MENUBAR_BASE + 1)
                            .shortcut("Shift+Cmd+F"),
                    ],
                ),
                MenubarMenu::new(
                    "View",
                    ACT_PREVIEW_MENUBAR_BASE + 2,
                    [
                        MenuItem::new("Command Palette", ACT_PREVIEW_MENUBAR_BASE + 2)
                            .shortcut("Cmd+K"),
                        MenuItem::new("Toggle Sidebar", ACT_PREVIEW_MENUBAR_BASE + 2)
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
                    ACT_PREVIEW_SECONDARY,
                    [MenuItem::new("Zoom to Fit", ACT_PREVIEW_SECONDARY).shortcut("Shift+1")],
                ),
                MenubarMenu::new(
                    "Export",
                    ACT_PREVIEW_SECONDARY,
                    [MenuItem::new("Export PNG", ACT_PREVIEW_SECONDARY).shortcut("Cmd+E")],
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
            ACT_PREVIEW_PAGE_PREV,
            ACT_PREVIEW_PAGE_NEXT,
            ACT_PREVIEW_PAGE_BASE,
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
            ACT_PREVIEW_SECONDARY,
            ACT_PREVIEW_SECONDARY,
            ACT_PREVIEW_SECONDARY,
        )
        .build(arena, t);
        let end = Pagination::new(
            5,
            5,
            ACT_PREVIEW_SECONDARY,
            ACT_PREVIEW_SECONDARY,
            ACT_PREVIEW_SECONDARY,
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
            ToggleGroupItem::new("B", true, ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("I", true, ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("U", false, ACT_PREVIEW_SECONDARY),
        ])
        .size(ControlSize::Sm)
        .build(arena, t);
        let align = ToggleGroup::new([
            ToggleGroupItem::new("Left", true, ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Center", false, ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Right", false, ACT_PREVIEW_SECONDARY),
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
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
        ])
        .build(arena, t);

        let canvas_tb = Toolbar::new([
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .leading_icon(IconKind::Search)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .leading_icon(IconKind::Grid)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Separator::vertical().length(18.0).build(arena, t),
            Kbd::new("100%").build(arena, t),
            Separator::vertical().length(18.0).build(arena, t),
            Button::new("Run")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .leading_icon(IconKind::Sparkles)
                .on_click(ACT_PREVIEW_PRIMARY)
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
