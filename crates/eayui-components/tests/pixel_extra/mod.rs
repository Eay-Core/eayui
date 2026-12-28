//! 10 additional GPU pixel regression scenes (#335):
//! DataTable, Charts + Sparkline, CodeEditor, Calendar, Modal, Select + Tooltip,
//! AppShell + Sidebar (dark & light), and RTL / BiDi text + layout mirroring.

use crate::pixel_scenes::SceneSpec;
use eayui_components::{
    AppShell, Badge, BadgeTone, Button, ButtonVariant, Calendar, Card, Chart, ChartKind,
    ChartPoint, CodeEditor, ColumnAlign, DataTable, IconKind, Modal, Navbar, Select, SelectOption,
    Sidebar, SidebarGroup, SidebarItem, SortDirection, Sparkline, SparklineTone, TableColumn,
    TableDirection, TableRow, Tooltip, TooltipPlacement,
};
use eayui_core::Action;
use eayui_core::element::{NodeId, UiArena, div, text, text_semibold};
use eayui_core::theme::EayTheme;

pub fn extra_scenes() -> Vec<SceneSpec> {
    vec![
        SceneSpec {
            name: "22_data_table_dark",
            dark: true,
            build: scene_data_table,
        },
        SceneSpec {
            name: "23_charts_bar_line_dark",
            dark: true,
            build: scene_charts_bar_line,
        },
        SceneSpec {
            name: "24_charts_donut_spark_light",
            dark: false,
            build: scene_charts_donut_spark,
        },
        SceneSpec {
            name: "25_code_editor_dark",
            dark: true,
            build: scene_code_editor,
        },
        SceneSpec {
            name: "26_calendar_dark",
            dark: true,
            build: scene_calendar,
        },
        SceneSpec {
            name: "27_modal_overlay_dark",
            dark: true,
            build: scene_modal_overlay,
        },
        SceneSpec {
            name: "28_select_tooltip_light",
            dark: false,
            build: scene_select_tooltip,
        },
        SceneSpec {
            name: "29_app_shell_sidebar_dark",
            dark: true,
            build: scene_app_shell,
        },
        SceneSpec {
            name: "30_app_shell_sidebar_light",
            dark: false,
            build: scene_app_shell,
        },
        SceneSpec {
            name: "31_rtl_bidi_text_dark",
            dark: true,
            build: scene_rtl_bidi,
        },
    ]
}

fn frame(arena: &mut UiArena, t: &EayTheme, children: Vec<NodeId>) -> NodeId {
    div()
        .col()
        .w_full()
        .h_full()
        .p(10.0)
        .gap(8.0)
        .bg(t.colors.canvas)
        .children(children)
        .build(arena)
}

fn scene_data_table(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let cols = [
        TableColumn::new("Service").sortable(Action::from_id(1)),
        TableColumn::new("Latency")
            .align(ColumnAlign::Right)
            .mono(true)
            .sortable(Action::from_id(2)),
        TableColumn::new("Status").align(ColumnAlign::Center),
    ];
    let rows = [
        TableRow::new(["edge-gw", "3.4 ms", "OK"]),
        TableRow::new(["shader-cdn", "6.8 ms", "OK"]).selected(true),
        TableRow::new(["auth-core", "11.2 ms", "WARN"]),
    ];
    let table = DataTable::new(cols, rows)
        .compact(true)
        .striped(true)
        .sort(1, SortDirection::Asc)
        .build(arena, t);
    frame(arena, t, vec![table])
}

fn scene_charts_bar_line(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let pts = [
        ChartPoint::new("M", 42.0),
        ChartPoint::new("T", 68.0),
        ChartPoint::new("W", 55.0),
        ChartPoint::new("T", 91.0),
        ChartPoint::new("F", 76.0),
    ];
    let bar = Chart::new(pts.clone())
        .kind(ChartKind::Bar)
        .size(116.0, 128.0)
        .title("Bar")
        .show_grid(true)
        .build(arena, t);
    let line = Chart::new(pts)
        .kind(ChartKind::Line)
        .size(116.0, 128.0)
        .title("Line")
        .show_grid(true)
        .build(arena, t);
    let row = div().row().gap(8.0).children([bar, line]).build(arena);
    frame(arena, t, vec![row])
}

fn scene_charts_donut_spark(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let pts = [
        ChartPoint::new("GPU", 54.0),
        ChartPoint::new("Text", 28.0),
        ChartPoint::new("Layout", 18.0),
    ];
    let donut = Chart::new(pts)
        .kind(ChartKind::Donut)
        .size(124.0, 124.0)
        .title("Frame")
        .build(arena, t);
    let trend = [12.0, 18.0, 15.0, 26.0, 22.0, 31.0, 29.0, 38.0];
    let spark = Sparkline::new(&trend)
        .size(104.0, 44.0)
        .tone(SparklineTone::Success)
        .label("FPS")
        .value_text("120")
        .delta_text("+9%")
        .build(arena, t);
    let right = div()
        .col()
        .gap(10.0)
        .justify_center()
        .children([
            spark,
            Badge::new("WebGPU").tone(BadgeTone::Accent).build(arena, t),
        ])
        .build(arena);
    let row = div()
        .row()
        .gap(10.0)
        .items_center()
        .children([donut, right])
        .build(arena);
    frame(arena, t, vec![row])
}

fn scene_code_editor(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let snippet = "fn main() -> Result<()> {\n    let theme = EayTheme::dark();\n    run_app(App::new(theme))\n}";
    let editor = CodeEditor::new(snippet)
        .filename("main.rs")
        .language("rust")
        .cursor(1, 8)
        .focused(true)
        .height(176.0)
        .build(arena, t);
    frame(arena, t, vec![editor])
}

fn scene_calendar(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let cal = Calendar::new(2026, 12)
        .cell_size(20.0)
        .today(Some(28))
        .selected_range(Some((14, 19)))
        .booked_days([10, 11])
        .build(arena, t);
    let centered = div()
        .row()
        .w_full()
        .justify_center()
        .child(cal)
        .build(arena);
    frame(arena, t, vec![centered])
}

fn scene_modal_overlay(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let bg = Card::new("Workspace")
        .child(text(
            arena,
            "Background surface under scrim",
            t.colors.text_muted,
            12.0,
        ))
        .build(arena, t);
    let modal = Modal::new("Deploy v0.30", Action::from_id(90))
        .description("Publish native and WebAssembly artifacts?")
        .animated(false)
        .footer_action(
            Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .build(arena, t),
        )
        .footer_action(
            Button::new("Deploy")
                .variant(ButtonVariant::Primary)
                .build(arena, t),
        )
        .build(arena, t);
    div()
        .w_full()
        .h_full()
        .bg(t.colors.canvas)
        .children([frame(arena, t, vec![bg]), modal])
        .build(arena)
}

fn scene_select_tooltip(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let opts = [
        SelectOption::new("Metal (macOS)", Action::from_id(101)),
        SelectOption::new("Vulkan (Linux)", Action::from_id(102)),
        SelectOption::new("WebGPU (WASM)", Action::from_id(103)),
    ];
    let select = Select::new(opts, Some(0))
        .label("Backend")
        .open(true)
        .width(168.0)
        .build(arena, t);
    let trigger = Button::new("Info")
        .variant(ButtonVariant::Secondary)
        .build(arena, t);
    let tip = Tooltip::new("Zero webview", trigger)
        .visible(true)
        .placement(TooltipPlacement::Bottom)
        .build(arena, t);
    let row = div()
        .row()
        .w_full()
        .gap(16.0)
        .items_start()
        .children([select, tip])
        .build(arena);
    frame(arena, t, vec![row])
}

fn scene_app_shell(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let nav_group = SidebarGroup::new(
        "Workspace",
        [
            SidebarItem::new("Overview", true, Action::from_id(201)).icon(IconKind::Home),
            SidebarItem::new("Metrics", false, Action::from_id(202)).icon(IconKind::Activity),
        ],
    );
    let sidebar = Sidebar::new([nav_group]).width(120.0).build(arena, t);
    let navbar = Navbar::new()
        .left([text_semibold(arena, "eayui", t.colors.text, 13.0)])
        .right([Badge::new("v0.29").tone(BadgeTone::Accent).build(arena, t)])
        .build(arena, t);
    let content = div()
        .col()
        .w_full()
        .p(10.0)
        .gap(8.0)
        .children([Card::new("Cluster Health")
            .child(text(
                arena,
                "All nodes healthy at 120 FPS",
                t.colors.text_muted,
                11.0,
            ))
            .build(arena, t)])
        .build(arena);
    AppShell::new(sidebar, navbar, content).build(arena, t)
}

fn scene_rtl_bidi(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let title = text_semibold(arena, "مرحبا بالعالم — eayui RTL", t.colors.text, 14.0);
    let cols = [
        TableColumn::new("الخدمة"),
        TableColumn::new("الحالة").align(ColumnAlign::Right),
    ];
    let rows = [
        TableRow::new(["بوابة الشبكة", "نشط 99.9%"]),
        TableRow::new(["محرك الرسوم", "120 FPS"]),
    ];
    let rtl_table = DataTable::new(cols, rows)
        .compact(true)
        .direction(TableDirection::Rtl)
        .build(arena, t);
    let header_row = div().row().w_full().justify_end().child(title).build(arena);
    frame(arena, t, vec![header_row, rtl_table])
}
