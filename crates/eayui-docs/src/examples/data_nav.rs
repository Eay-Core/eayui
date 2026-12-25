use crate::DocsApp;
use eayui_components::{
    AvatarStatus, IconKind, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem, UserTile, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_sidebar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let pair = ui!(arena, t =>
            Row(
                items_start,
                gap: t.space.lg,
                children: [
                    Sidebar(
                        [SidebarGroup::new(
                            "Platform",
                            [
                                SidebarItem::new(
                                    "Dashboard",
                                    true,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Grid),
                                SidebarItem::new(
                                    "Search",
                                    false,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Search),
                                SidebarItem::new(
                                    "Docs",
                                    false,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Copy),
                            ],
                        )],
                        collapsed: true,
                        footer: UserTile("nannndev", compact: true, status: AvatarStatus::Online),
                    ),
                    Sidebar(
                        [SidebarGroup::new(
                            "Workspace",
                            [SidebarItem::new(
                                "Playground",
                                true,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            )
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
                            ])],
                        )],
                        width: 210.0,
                    ),
                ],
            )
        );

        vec![self.example_frame(
            arena,
            "Icon-Rail vs Nested Tree Sidebar",
            "Side-by-side comparison of collapsed icon mode and expanded nested children.",
            pair,
        )]
    }
}
