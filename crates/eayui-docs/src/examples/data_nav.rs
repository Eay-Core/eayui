use crate::DocsApp;
use eayui_components::{
    AvatarStatus, IconKind, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem, UserTile,
};
use eayui_core::{NodeId, UiArena, div};

impl DocsApp {
    pub(super) fn examples_sidebar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let collapsed = Sidebar::new([SidebarGroup::new(
            "Platform",
            [
                SidebarItem::new("Dashboard", true, crate::previews::ACT_PREVIEW_SECONDARY)
                    .icon(IconKind::Grid),
                SidebarItem::new("Search", false, crate::previews::ACT_PREVIEW_SECONDARY)
                    .icon(IconKind::Search),
                SidebarItem::new("Docs", false, crate::previews::ACT_PREVIEW_SECONDARY)
                    .icon(IconKind::Copy),
            ],
        )])
        .collapsed(true)
        .footer(
            UserTile::new("nannndev")
                .compact(true)
                .status(AvatarStatus::Online)
                .build(arena, t),
        )
        .build(arena, t);

        let nested = Sidebar::new([SidebarGroup::new(
            "Workspace",
            [
                SidebarItem::new("Playground", true, crate::previews::ACT_PREVIEW_SECONDARY)
                    .icon(IconKind::Grid)
                    .expanded(true)
                    .children([
                        SidebarSubItem::new(
                            "History",
                            true,
                            crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                        SidebarSubItem::new(
                            "Starred",
                            false,
                            crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                    ]),
            ],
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
