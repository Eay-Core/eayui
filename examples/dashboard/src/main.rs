//! Analytics dashboard showcasing `AppShell`, GPU `Chart` (`Bar`, `Line`, `Donut`),
//! searchable/sortable `DataTable`, and `CalendarHeatmap`.
//!
//! ```bash
//! cargo run -p eayui-dashboard
//! ```

use eayui_components::{
    AppShell, Badge, BadgeTone, Button, ButtonVariant, CalendarHeatmap, Card, Chart, ChartKind,
    ChartPoint, ColumnAlign, ControlSize, DataTable, IconKind, Image, Navbar, Sidebar,
    SidebarGroup, SidebarItem, SortDirection, StatTile, TableColumn, TableRow, TextInput, ui,
};
use eayui_core::{
    ActionId, EayApp, EayTheme, ImageId, NodeId, Result, ScrollId, UiArena, decode_rgba8, run_app,
};
use winit::keyboard::{ModifiersState, NamedKey};

const SCROLL_BODY: ScrollId = 81;
const ACT_NAV_OVERVIEW: ActionId = 1;
const ACT_NAV_DEPLOYMENTS: ActionId = 2;
const ACT_NAV_ACTIVITY: ActionId = 3;
const ACT_TOGGLE_THEME: ActionId = 10;
const ACT_CHART_BAR: ActionId = 20;
const ACT_CHART_LINE: ActionId = 21;
const ACT_CHART_DONUT: ActionId = 22;
const ACT_FOCUS_FILTER: ActionId = 30;
const ACT_SORT_BASE: ActionId = 40;
const ACT_PAGE_PREV: ActionId = 50;
const ACT_PAGE_NEXT: ActionId = 51;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Overview,
    Deployments,
    Activity,
}

struct DashboardApp {
    tab: Tab,
    dark: bool,
    theme: EayTheme,
    chart_kind: ChartKind,
    filter: String,
    filter_focused: bool,
    sort_col: usize,
    sort_dir: SortDirection,
    page: usize,
}

impl DashboardApp {
    fn new() -> Self {
        Self {
            tab: Tab::Overview,
            dark: true,
            theme: EayTheme::dark(),
            chart_kind: ChartKind::Bar,
            filter: String::new(),
            filter_focused: false,
            sort_col: 0,
            sort_dir: SortDirection::Asc,
            page: 1,
        }
    }

    fn overview(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let points = [
            ChartPoint::new("Mon", 42.0),
            ChartPoint::new("Tue", 68.0),
            ChartPoint::new("Wed", 55.0),
            ChartPoint::new("Thu", 91.0),
            ChartPoint::new("Fri", 78.0),
            ChartPoint::new("Sat", 64.0),
            ChartPoint::new("Sun", 85.0),
        ];

        let chart = Chart::new(points)
            .kind(self.chart_kind)
            .size(620.0, 220.0)
            .title("GPU Frame Throughput")
            .subtitle("Measured across Metal, Vulkan, DX12, and WebGPU")
            .value_suffix("k")
            .show_grid(true)
            .build(arena, t);

        ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.lg,
                children: [
                    Row(
                        wrap,
                        gap: t.space.md,
                        children: [
                            StatTile("Requests / min", "84.2k", tag: ("+12.4%", BadgeTone::Success)),
                            StatTile("P99 Frame", "1.4 ms", tag: ("120 FPS", BadgeTone::Accent)),
                            StatTile("Active Nodes", "1,024", tag: ("4 regions", BadgeTone::Neutral)),
                        ],
                    ),
                    Card(
                        "Throughput Visualization",
                        subtitle: "Switch between pure-GPU SDF Bar, Line, and Donut render modes",
                        action: Row(
                            gap: t.space.xs,
                            children: [
                                Button("Bar", variant: if self.chart_kind == ChartKind::Bar { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_CHART_BAR),
                                Button("Line", variant: if self.chart_kind == ChartKind::Line { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_CHART_LINE),
                                Button("Donut", variant: if self.chart_kind == ChartKind::Donut { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_CHART_DONUT),
                            ],
                        ),
                        children: [chart],
                    ),
                ],
            )
        )
    }

    fn deployments(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let columns = [
            TableColumn::new("Service").sortable(ACT_SORT_BASE),
            TableColumn::new("Region").sortable(ACT_SORT_BASE + 1),
            TableColumn::new("Latency")
                .align(ColumnAlign::Right)
                .sortable(ACT_SORT_BASE + 2),
            TableColumn::new("Status").sortable(ACT_SORT_BASE + 3),
        ];
        let rows = [
            TableRow::new(["eay-edge-gw", "ap-southeast-1", "4.1 ms", "Healthy"]),
            TableRow::new(["eay-shader-cdn", "us-east-1", "6.8 ms", "Healthy"]),
            TableRow::new(["eay-auth-core", "eu-central-1", "11.2 ms", "Healthy"]),
            TableRow::new(["eay-metrics-db", "us-west-2", "18.5 ms", "Degraded"]),
            TableRow::new(["eay-wasm-host", "ap-northeast-1", "3.4 ms", "Healthy"]),
            TableRow::new(["eay-worker-01", "eu-west-1", "9.0 ms", "Healthy"]),
        ];

        let toolbar = ui!(arena, t =>
            Row(
                w_full,
                justify_between,
                items_center,
                gap: t.space.md,
                children: [
                    TextInput(
                        self.filter.as_str(),
                        placeholder: "Filter services or regions...",
                        focused: self.filter_focused,
                        on_click: ACT_FOCUS_FILTER,
                    ),
                    Badge(format!("Page {}", self.page), tone: BadgeTone::Neutral),
                ],
            )
        );

        let table = DataTable::new(columns, rows)
            .toolbar(toolbar)
            .filter_query(self.filter.as_str())
            .sort(self.sort_col, self.sort_dir)
            .pagination(self.page, 4, ACT_PAGE_PREV, ACT_PAGE_NEXT)
            .build(arena, t);

        ui!(arena, t =>
            Card(
                "Deployments",
                subtitle: "Click column headers to sort · click filter input and type to search",
                children: [table],
            )
        )
    }

    fn activity(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let counts: Vec<f32> = (0..182)
            .map(|d| {
                let wave = ((d * 7 + (d % 5) * 3) % 11) as f32;
                if d % 7 == 0 { 0.0 } else { wave }
            })
            .collect();
        ui!(arena, t =>
            Card(
                "Build & Deploy Activity",
                subtitle: "26-week contribution density rendered via GPU instanced SDF rects",
                action: Badge("182 days", tone: BadgeTone::Success),
                children: [
                    CalendarHeatmap(counts),
                ],
            )
        )
    }
}

impl EayApp for DashboardApp {
    type Msg = ();

    fn title(&self) -> &str {
        "eayui — Analytics Dashboard"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        match action_id {
            ACT_NAV_OVERVIEW => self.tab = Tab::Overview,
            ACT_NAV_DEPLOYMENTS => self.tab = Tab::Deployments,
            ACT_NAV_ACTIVITY => self.tab = Tab::Activity,
            ACT_TOGGLE_THEME => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
            ACT_CHART_BAR => self.chart_kind = ChartKind::Bar,
            ACT_CHART_LINE => self.chart_kind = ChartKind::Line,
            ACT_CHART_DONUT => self.chart_kind = ChartKind::Donut,
            ACT_FOCUS_FILTER => self.filter_focused = true,
            id if (ACT_SORT_BASE..ACT_SORT_BASE + 4).contains(&id) => {
                let col = (id - ACT_SORT_BASE) as usize;
                if self.sort_col == col {
                    self.sort_dir = match self.sort_dir {
                        SortDirection::Asc => SortDirection::Desc,
                        SortDirection::Desc => SortDirection::Asc,
                    };
                } else {
                    self.sort_col = col;
                    self.sort_dir = SortDirection::Asc;
                }
            }
            ACT_PAGE_PREV => self.page = self.page.saturating_sub(1).max(1),
            ACT_PAGE_NEXT => self.page = (self.page + 1).min(2),
            _ => {}
        }
    }

    fn on_text_input(&mut self, text: &str) {
        if self.filter_focused {
            self.filter.push_str(text);
            self.page = 1;
        }
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        if key == NamedKey::Escape {
            self.filter_focused = false;
        } else if key == NamedKey::Backspace && self.filter_focused {
            self.filter.pop();
            self.page = 1;
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let title = match self.tab {
            Tab::Overview => "Overview",
            Tab::Deployments => "Deployments",
            Tab::Activity => "Activity",
        };
        let content = match self.tab {
            Tab::Overview => self.overview(arena, t),
            Tab::Deployments => self.deployments(arena, t),
            Tab::Activity => self.activity(arena, t),
        };
        let scrollable_body = ui!(arena, t =>
            Column(
                w_full,
                grow: 1.0,
                min_h: 0.0,
                clip,
                scroll_y: SCROLL_BODY,
                children: [content],
            )
        );

        let mark = brand_mark(arena, t, 28.0);
        let brand = ui!(arena, t =>
            Row(
                gap: t.space.sm,
                items_center,
                children: [
                    mark,
                    Column(
                        children: [
                            Text("EAY Telemetry", weight: SemiBold),
                            Text("v0.14 GPU Engine", size: t.type_scale.caption, color: t.colors.text_muted),
                        ],
                    ),
                ],
            )
        );

        ui!(arena, t =>
            AppShell(
                Sidebar(
                    [
                        SidebarGroup::new(
                            "Telemetry",
                            [
                                SidebarItem::new("Overview", self.tab == Tab::Overview, ACT_NAV_OVERVIEW)
                                    .icon(IconKind::Grid),
                                SidebarItem::new("Deployments", self.tab == Tab::Deployments, ACT_NAV_DEPLOYMENTS)
                                    .icon(IconKind::File),
                                SidebarItem::new("Activity", self.tab == Tab::Activity, ACT_NAV_ACTIVITY)
                                    .icon(IconKind::Calendar),
                            ],
                        ),
                    ],
                    width: 210.0,
                    header: brand,
                ),
                Navbar(
                    left: [Text(title, weight: SemiBold)],
                    right: [
                        Badge("Live", tone: BadgeTone::Success),
                        Button(
                            if self.dark { "Light" } else { "Dark" },
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: ACT_TOGGLE_THEME,
                        ),
                    ],
                ),
                scrollable_body,
            )
        )
    }
}

/// Registry key for the bundled eayui brand mark texture.
const BRAND_MARK: ImageId = ImageId(0xEA1B_0001);

/// The eayui brand mark (rounded app icon), decoded once into the arena's image registry.
fn brand_mark(arena: &mut UiArena, theme: &EayTheme, size: f32) -> NodeId {
    arena.images.ensure_with(BRAND_MARK, || {
        decode_rgba8(include_bytes!("../../../assets/brand/eayui-256.png"))
            .expect("bundled brand PNG decodes")
    });
    Image::new(BRAND_MARK)
        .size(size, size)
        .bordered(false)
        .build(arena, theme)
}

fn main() -> Result<()> {
    run_app(DashboardApp::new())
}
