use crate::previews::{ACT_PREVIEW_SECONDARY, ACT_PREVIEW_TABS_BASE};
use crate::DocsApp;
use eayui_components::{
    AvatarStatus, Chart, ChartFillPattern, ChartKind, ChartPoint, DataTable, IconKind, Sidebar,
    SidebarGroup, SidebarItem, SidebarSubItem, TableColumn, TableRow, ToggleGroup, ToggleGroupItem,
    UserTile,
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
            "Use ToggleGroup for 2–7 mutually exclusive or multi-select options.",
            tg,
        )]
    }

    pub(super) fn examples_chart(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let pts = [
            ChartPoint::new("Q1", 64.0),
            ChartPoint::new("Q2", 92.0),
            ChartPoint::new("Q3", 78.0),
            ChartPoint::new("Q4", 118.0),
        ];
        let striped = Chart::new(pts.clone())
            .kind(ChartKind::Bar)
            .pattern(ChartFillPattern::Striped)
            .size(210.0, 90.0)
            .title("Striped Pattern")
            .build(arena, t);
        let dotted = Chart::new(pts)
            .kind(ChartKind::Bar)
            .pattern(ChartFillPattern::Dotted)
            .color(c.success)
            .size(210.0, 90.0)
            .title("Dotted Pattern")
            .build(arena, t);
        let pair = div()
            .row()
            .gap(t.space.md)
            .children([striped, dotted])
            .build(arena);

        let wave = Chart::new([
            ChartPoint::new("M", 30.0),
            ChartPoint::new("T", 80.0),
            ChartPoint::new("W", 55.0),
            ChartPoint::new("T", 95.0),
            ChartPoint::new("F", 70.0),
        ])
        .kind(ChartKind::Wave)
        .size(430.0, 95.0)
        .title("Wave Signal Curve")
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Custom Bar Patterns (Striped & Dotted)",
                "Apply ChartFillPattern::Solid, Striped, Dotted, or Gradient.",
                pair,
            ),
            self.example_frame(
                arena,
                "Wave Chart Variant",
                "Smooth cosine-interpolated wave curve with translucent wash.",
                wave,
            ),
        ]
    }

    pub(super) fn examples_data_table(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let empty_tbl = DataTable::new(
            [
                TableColumn::new("Invoice").width(110.0),
                TableColumn::new("Status"),
                TableColumn::new("Amount"),
            ],
            Vec::<TableRow<'_>>::new(),
        )
        .empty_message("No matching invoices found.")
        .build(arena, t);

        let tbl_wrap = div().w_full().child(empty_tbl).build(arena);
        vec![self.example_frame(
            arena,
            "Empty State Variant",
            "Graceful centered empty message when filters return zero rows.",
            tbl_wrap,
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
