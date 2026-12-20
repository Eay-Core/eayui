//! Analytics dashboard showcasing `AppShell`, GPU `Chart` (`Bar`, `Line`, `Donut`),
//! searchable/sortable `DataTable`, and `CalendarHeatmap`.
//!
//! ```bash
//! cargo run -p eayui-dashboard
//! ```

mod table;

use eayui_components::{
    AppShell, Badge, BadgeTone, Button, ButtonVariant, CalendarHeatmap, Card, Chart, ChartKind,
    ChartPoint, ControlSize, IconKind, Image, Navbar, Sidebar, SidebarGroup, SidebarItem, StatTile,
    ui,
};
use eayui_core::{
    EayApp, EayTheme, ImageId, Message, NodeId, Result, ScrollId, UiArena, decode_rgba8, run_app,
};
use table::{ServiceRow, ServiceTable, TableMsg};
use winit::keyboard::{ModifiersState, NamedKey};

const SCROLL_BODY: ScrollId = 81;

const PRIMARY_SERVICES: [ServiceRow; 6] = [
    ["eay-edge-gw", "ap-southeast-1", "4.1 ms", "Healthy"],
    ["eay-shader-cdn", "us-east-1", "6.8 ms", "Healthy"],
    ["eay-auth-core", "eu-central-1", "11.2 ms", "Healthy"],
    ["eay-metrics-db", "us-west-2", "18.5 ms", "Degraded"],
    ["eay-wasm-host", "ap-northeast-1", "3.4 ms", "Healthy"],
    ["eay-worker-01", "eu-west-1", "9.0 ms", "Healthy"],
];

const CANARY_SERVICES: [ServiceRow; 6] = [
    ["eay-edge-gw-next", "ap-southeast-1", "3.8 ms", "Healthy"],
    ["eay-shader-v2", "us-east-1", "5.9 ms", "Healthy"],
    ["eay-auth-passkey", "eu-central-1", "10.4 ms", "Healthy"],
    ["eay-metrics-ingest", "us-west-2", "14.2 ms", "Healthy"],
    ["eay-wasm-wgpu", "ap-northeast-1", "3.1 ms", "Healthy"],
    ["eay-worker-canary", "eu-west-1", "16.7 ms", "Degraded"],
];

/// Everything that can happen in this app.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    Nav(Tab),
    ToggleTheme,
    Chart(ChartKind),
    /// Events from the primary cluster's reusable [`ServiceTable`].
    PrimaryTable(TableMsg),
    /// Events from the canary cluster's reusable [`ServiceTable`].
    CanaryTable(TableMsg),
}

impl Message for Msg {}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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
    primary_table: ServiceTable,
    canary_table: ServiceTable,
}

impl DashboardApp {
    fn new() -> Self {
        Self {
            tab: Tab::Overview,
            dark: true,
            theme: EayTheme::dark(),
            chart_kind: ChartKind::Bar,
            primary_table: ServiceTable::new(),
            canary_table: ServiceTable::new(),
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
                                Button("Bar", variant: if self.chart_kind == ChartKind::Bar { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: Msg::Chart(ChartKind::Bar)),
                                Button("Line", variant: if self.chart_kind == ChartKind::Line { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: Msg::Chart(ChartKind::Line)),
                                Button("Donut", variant: if self.chart_kind == ChartKind::Donut { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: Msg::Chart(ChartKind::Donut)),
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
        let primary = self.primary_table.view(
            arena,
            t,
            "Primary Cluster",
            "Independent sort, filter, and paging state via Msg::PrimaryTable",
            &PRIMARY_SERVICES,
            Msg::PrimaryTable,
        );
        let canary = self.canary_table.view(
            arena,
            t,
            "Canary Cluster",
            "Second instance of the same ServiceTable via Msg::CanaryTable — no manual id ranges",
            &CANARY_SERVICES,
            Msg::CanaryTable,
        );

        ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.lg,
                children: [primary, canary],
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
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — Analytics Dashboard"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Nav(tab) => self.tab = tab,
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
            Msg::Chart(kind) => self.chart_kind = kind,
            Msg::PrimaryTable(tm) => {
                if matches!(tm, TableMsg::FocusFilter) {
                    self.canary_table.blur();
                }
                self.primary_table.update(tm, PRIMARY_SERVICES.len());
            }
            Msg::CanaryTable(tm) => {
                if matches!(tm, TableMsg::FocusFilter) {
                    self.primary_table.blur();
                }
                self.canary_table.update(tm, CANARY_SERVICES.len());
            }
        }
    }

    fn on_text_input(&mut self, text: &str) {
        if self.primary_table.is_focused() {
            self.primary_table.push_filter(text);
        } else if self.canary_table.is_focused() {
            self.canary_table.push_filter(text);
        }
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        if key == NamedKey::Escape {
            self.primary_table.blur();
            self.canary_table.blur();
        } else if key == NamedKey::Backspace {
            if self.primary_table.is_focused() {
                self.primary_table.pop_filter();
            } else if self.canary_table.is_focused() {
                self.canary_table.pop_filter();
            }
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
                            Text("v0.21 GPU Engine", size: t.type_scale.caption, color: t.colors.text_muted),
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
                                SidebarItem::new("Overview", self.tab == Tab::Overview, Msg::Nav(Tab::Overview))
                                    .icon(IconKind::Grid),
                                SidebarItem::new("Deployments", self.tab == Tab::Deployments, Msg::Nav(Tab::Deployments))
                                    .icon(IconKind::File),
                                SidebarItem::new("Activity", self.tab == Tab::Activity, Msg::Nav(Tab::Activity))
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
                            on_click: Msg::ToggleTheme,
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
