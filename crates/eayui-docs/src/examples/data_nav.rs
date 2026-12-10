use crate::previews::{ACT_PREVIEW_SECONDARY, ACT_PREVIEW_TABS_BASE};
use crate::DocsApp;
use eayui_components::{
    AvatarStatus, IconKind, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem, ToggleGroup,
    ToggleGroupItem, UserTile,
};
use eayui_core::{NodeId, UiArena, div};

impl DocsApp {
    pub(super) fn examples_tabs(&self, arena: &mut UiArena) -> Vec<NodeId> {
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
            "Use ToggleGroup for 2-7 mutually exclusive or multi-select options.",
            tg,
        )]
    }

    pub(super) fn examples_sidebar(&self, arena: &mut UiArena) -> Vec<NodeId> {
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

}
