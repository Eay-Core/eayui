#![allow(unused_imports)]
use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, Animate, AnimateGroup, AnimatePreset, AppShell,
    AspectRatio, Attachment, Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Breadcrumb,
    BreadcrumbItem, Button, ButtonGroup, ButtonVariant, Calendar, Card, Carousel, CarouselItem,
    Chart,
    ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChatMarker, ChatMessage, ChatRole,
    Checkbox, CheckboxState, ChipItem, Chips, CodeBlock, Collapsible, ColorPicker, ColorSwatch,
    ColumnAlign, Combobox, ComboboxOption, ContextMenu, ControlSize, ControlState, DataTable,
    DatePicker, DialogSize, DialogTone, Drawer, DrawerSwipeDirection, DropdownMenu, Dropzone, Empty,
    FormField,
    HoverCard, Icon, IconKind, InputGroup, InputOtp, InputPrompt, InteractiveTabItem,
    InteractiveTabs, Kbd, Label, LayoutGrid, MenuItem, Menubar, MenubarMenu, Meter, MeterTone,
    MultiSelect, MultiSelectOption, NavMenuItem, Navbar, NavigationMenu, Pagination, Popover,
    ProgressBar, RadioGroup, RadioItem, RadioOrientation, Rating, Resizable, ScrollArea, Select,
    SelectOption, Separator, SheetSide, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem,
    Skeleton, Slider, Sonner, SonnerItem, SortDirection, Spinner, StatTile, Status, StatusKind,
    StepItem, StepStatus, Stepper, Steps, StepsOrientation, Switch, TabVariant, Table,
    TableColumn, TableRow, Tabs, TextArea, TextInput, Timeline, TimelineItem, TimelineStatus,
    Toast, ToastTone, Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip,
    TooltipContent, TooltipPlacement, TooltipProvider, TreeNode, TreeView,
    TreemapCanvas, TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_bold, text_medium,
    text_semibold,
};

use super::actions::*;
use super::state::PreviewState;

pub(super) fn build_visuals_shadcn_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let component = id;
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let _ = (component, stage_w, bar_w);
    let node = match id {
        ComponentId::Carousel => {
            let slides: Vec<NodeId> = [
                ("1", "120 FPS Spring Track", "Critically-damped GPU glide"),
                ("2", "Drag & Swipe Scrubbing", "Drag across the stage or click dots"),
                ("3", "Multi-Item Basis", "1/2, 1/3, and custom spacing"),
                ("4", "Vertical & RTL Axes", "Mirrored controls & vertical motion"),
                ("5", "Autoplay & CarouselApi", "Zero WebView, 100% pure Rust"),
            ]
            .into_iter()
            .map(|(num, title, sub)| {
                let inner = div()
                    .col()
                    .items_center()
                    .justify_center()
                    .gap(6.0)
                    .children([
                        text_bold(arena, num, theme.colors.text, 34.0),
                        text_semibold(arena, title, theme.colors.text, theme.type_scale.small),
                        text(arena, sub, theme.colors.text_muted, theme.type_scale.caption),
                    ])
                    .build(arena);
                CarouselItem::new(inner).build(arena, theme)
            })
            .collect();

            let carousel = Carousel::new(
                slides,
                state.carousel_slide,
                ACT_PREVIEW_CAROUSEL_PREV,
                ACT_PREVIEW_CAROUSEL_NEXT,
            )
            .id(0xCA05_0001)
            .size(bar_w.min(340.0), 188.0)
            .loop_slides(state.carousel_loop)
            .on_select_dot(ACT_PREVIEW_CAROUSEL_DOT_BASE)
            .on_scrub(ACT_PREVIEW_CAROUSEL_SCRUB)
            .show_counter(true)
            .build(arena, theme);

            let loop_btn = Button::new(if state.carousel_loop {
                "Loop: On"
            } else {
                "Loop: Off"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_CAROUSEL_LOOP_TOGGLE)
            .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([carousel, loop_btn])
                .build(arena)
        }
        ComponentId::Chart => {
            let mode_names = [
                "Bar",
                "Grouped Bar",
                "Wave",
                "Donut",
                "Pie",
                "Area",
                "Sparkline",
                "Horizontal",
            ];
            let pattern_names = ["Solid", "Striped", "Dotted", "Gradient"];
            let pattern = match state.chart_pattern_idx % 4 {
                1 => ChartFillPattern::Striped,
                2 => ChartFillPattern::Dotted,
                3 => ChartFillPattern::Gradient,
                _ => ChartFillPattern::Solid,
            };
            let mode_idx = state.chart_kind_idx % mode_names.len();
            let toggle = Button::new(format!("Mode: {} (cycle)", mode_names[mode_idx]))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_CHART_TOGGLE)
                .build(arena, theme);
            let pat_btns: Vec<NodeId> = pattern_names
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    Button::new(*lbl)
                        .variant(if state.chart_pattern_idx % 4 == i {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_CHART_PATTERN_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();
            let controls = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .children([toggle, div().row().gap(4.0).children(pat_btns).build(arena)])
                .build(arena);

            let chart = match mode_idx {
                1 => Chart::multi_series(
                    ["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
                    [
                        ChartSeries::new(
                            "Desktop",
                            theme.colors.accent,
                            [186.0, 305.0, 237.0, 173.0, 289.0, 340.0],
                        )
                        .hidden(state.chart_series_hidden[0])
                        .on_toggle(ACT_PREVIEW_CHART_SERIES_BASE),
                        ChartSeries::new(
                            "Mobile",
                            theme.colors.success,
                            [80.0, 200.0, 120.0, 190.0, 160.0, 210.0],
                        )
                        .hidden(state.chart_series_hidden[1])
                        .on_toggle(ACT_PREVIEW_CHART_SERIES_BASE + 1),
                    ],
                )
                .id(101)
                .pattern(pattern)
                .size(stage_w, 120.0)
                .title("Grouped Bar — Desktop vs Mobile")
                .subtitle("Click legend pills or bars to inspect")
                .selected(state.chart_selected)
                .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
                .build(arena, theme),
                2 => Chart::new([
                    ChartPoint::new("Jan", 110.0),
                    ChartPoint::new("Feb", 240.0),
                    ChartPoint::new("Mar", 180.0),
                    ChartPoint::new("Apr", 310.0),
                    ChartPoint::new("May", 220.0),
                    ChartPoint::new("Jun", 340.0),
                ])
                .kind(ChartKind::Wave)
                .id(102)
                .color(theme.colors.accent)
                .size(stage_w, 120.0)
                .title("Wave Chart — Smooth Signal Curve")
                .subtitle("Cosine-interpolated GPU wave with spawn animation")
                .selected(state.chart_selected)
                .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
                .build(arena, theme),
                3 | 4 => Chart::new([
                    ChartPoint::new("Desktop", 54.0),
                    ChartPoint::new("Mobile", 28.0),
                    ChartPoint::new("Tablet", 12.0),
                    ChartPoint::new("CLI", 6.0),
                ])
                .kind(if mode_idx == 3 {
                    ChartKind::Donut
                } else {
                    ChartKind::Pie
                })
                .id(103 + mode_idx as u64)
                .value_suffix("%")
                .size(stage_w, 140.0)
                .title(if mode_idx == 3 {
                    "Donut Chart — Traffic Share"
                } else {
                    "Pie Chart — Traffic Share"
                })
                .selected(state.chart_pie_selected)
                .on_select_base(ACT_PREVIEW_CHART_PIE_BASE)
                .build(arena, theme),
                7 => Chart::new([
                    ChartPoint::new("eayui-core", 42.0),
                    ChartPoint::new("components", 31.0),
                    ChartPoint::new("eayui-docs", 18.0),
                    ChartPoint::new("shaders", 9.0),
                ])
                .kind(ChartKind::HorizontalBar)
                .id(107)
                .pattern(pattern)
                .value_suffix("%")
                .size(stage_w, 120.0)
                .title("Horizontal Bar — Crate Footprint")
                .selected(state.chart_horiz_selected)
                .on_select_base(ACT_PREVIEW_CHART_HORIZ_BASE)
                .build(arena, theme),
                _ => {
                    let kind = match mode_idx {
                        5 => ChartKind::Area,
                        6 => ChartKind::Sparkline,
                        _ => ChartKind::Bar,
                    };
                    Chart::new([
                        ChartPoint::new("Jan", 186.0),
                        ChartPoint::new("Feb", 305.0),
                        ChartPoint::new("Mar", 237.0),
                        ChartPoint::new("Apr", 173.0),
                        ChartPoint::new("May", 289.0),
                        ChartPoint::new("Jun", 340.0),
                    ])
                    .kind(kind)
                    .id(100 + mode_idx as u64)
                    .pattern(pattern)
                    .size(stage_w, 120.0)
                    .title("Monthly Active Developers")
                    .subtitle("Switch Solid / Striped / Dotted / Gradient patterns")
                    .selected(state.chart_selected)
                    .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
                    .build(arena, theme)
                }
            };
            div()
                .col()
                .gap(theme.space.sm)
                .children([controls, chart])
                .build(arena)
        }
        ComponentId::Toggle => div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([
                Toggle::new("Bold", state.switch_on)
                    .on_click(ACT_PREVIEW_SWITCH)
                    .build(arena, theme),
                Toggle::new("Italic", !state.switch_on)
                    .variant(ToggleVariant::Outline)
                    .icon(IconKind::Check)
                    .on_click(ACT_PREVIEW_SWITCH)
                    .build(arena, theme),
            ])
            .build(arena),
        ComponentId::ToggleGroup => ToggleGroup::new([
            ToggleGroupItem::new("Day", state.active_tab == 0, ACT_PREVIEW_TABS_BASE)
                .icon(IconKind::Grid),
            ToggleGroupItem::new("Week", state.active_tab == 1, ACT_PREVIEW_TABS_BASE + 1),
            ToggleGroupItem::new("Month", state.active_tab == 2, ACT_PREVIEW_TABS_BASE + 2),
        ])
        .build(arena, theme),
        ComponentId::Drawer => {
            let open_btn = Button::new("Open Drawer")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_SHADCN_DRAWER_OPEN)
                .build(arena, theme);
            let nested_btn = Button::new("Nested Drawer")
                .variant(ButtonVariant::Outline)
                .on_click(ACT_PREVIEW_SHADCN_DRAWER_OPEN_NESTED_DEMO)
                .build(arena, theme);
            let snap_btn = Button::new("Snap Points")
                .variant(ButtonVariant::Secondary)
                .on_click(ACT_PREVIEW_SHADCN_DRAWER_SNAP_TOGGLE)
                .build(arena, theme);
            let primary_row = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children([open_btn, nested_btn, snap_btn])
                .build(arena);

            let dir_items = [
                ("Bottom", DrawerSwipeDirection::Down, 0u64),
                ("Top", DrawerSwipeDirection::Up, 1u64),
                ("Right", DrawerSwipeDirection::Right, 2u64),
                ("Left", DrawerSwipeDirection::Left, 3u64),
            ];
            let dir_row = div()
                .row()
                .items_center()
                .gap(4.0)
                .children(dir_items.into_iter().map(|(lbl, dir, off)| {
                    Button::new(lbl)
                        .variant(if state.shadcn_drawer_dir == dir {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_SHADCN_DRAWER_DIR_BASE + off)
                        .build(arena, theme)
                }))
                .build(arena);

            let hint = text(
                arena,
                format!(
                    "Current Move Goal: {} cal/day — slides smoothly from any edge with GPU spring physics.",
                    state.shadcn_drawer_goal
                ),
                theme.colors.text_muted,
                theme.type_scale.caption,
            );
            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([primary_row, dir_row, hint])
                .build(arena)
        }
        ComponentId::Sonner => {
            let mut items = Vec::new();
            if !state.sonner_dismissed[0] {
                items.push(
                    SonnerItem::new("Release v0.10.0 published")
                        .description("80 Pure Rust GPU components compiled to WebAssembly.")
                        .tone(ToastTone::Success)
                        .action("Inspect", ACT_PREVIEW_PRIMARY)
                        .on_dismiss(ACT_PREVIEW_SONNER_DISMISS_BASE),
                );
            }
            if !state.sonner_dismissed[1] {
                items.push(
                    SonnerItem::new("Shader atlas updated")
                        .description("Inter + JetBrains Mono glyph cache warmed in 0.4ms.")
                        .tone(ToastTone::Info)
                        .on_dismiss(ACT_PREVIEW_SONNER_DISMISS_BASE + 1),
                );
            }
            if items.is_empty() {
                Button::new("Restore Notifications")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_SONNER_RESET)
                    .build(arena, theme)
            } else {
                Sonner::new(items)
                    .width(stage_w.min(380.0))
                    .build(arena, theme)
            }
        }
        ComponentId::Table => {
            let tbl = Table::new(
                ["Invoice", "Status", "Method", "Amount"],
                [
                    ["INV-001", "Paid", "Credit Card", "$250.00"],
                    ["INV-002", "Pending", "PayPal", "$150.00"],
                    ["INV-003", "Paid", "Wire", "$550.00"],
                ],
            )
            .caption("A list of your recent invoices.")
            .build(arena, theme);
            div().col().w(stage_w).child(tbl).build(arena)
        }
        ComponentId::Spinner => div()
            .row()
            .items_center()
            .gap(theme.space.lg)
            .children([
                Spinner::new().size(16.0).build(arena, theme),
                Spinner::new()
                    .size(22.0)
                    .color(theme.colors.accent)
                    .build(arena, theme),
                Spinner::new()
                    .size(28.0)
                    .color(theme.colors.success)
                    .build(arena, theme),
            ])
            .build(arena),
        ComponentId::Empty => {
            let e = Empty::new("No workspaces found")
                .description("Create a new Pure Rust GPU workspace to begin.")
                .icon(IconKind::Plus)
                .actions([Button::new("New Workspace")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, theme)])
                .build(arena, theme);
            div().col().w(stage_w).child(e).build(arena)
        }
        ComponentId::InputGroup => {
            let inp = TextInput::new("eayui.dev")
                .placeholder("domain.com")
                .build(arena, theme);
            InputGroup::new(inp)
                .leading_text("https://")
                .trailing(Kbd::new("Enter").build(arena, theme))
                .width(bar_w)
                .build(arena, theme)
        }
        ComponentId::Kbd => div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([
                Kbd::new("Cmd").build(arena, theme),
                Kbd::new("Shift").build(arena, theme),
                Kbd::new("K").build(arena, theme),
                Kbd::new("Esc").build(arena, theme),
            ])
            .build(arena),
        ComponentId::Navbar => {
            let nav = Navbar::new()
                .on_toggle_sidebar(ACT_PREVIEW_SIDEBAR_COLLAPSE)
                .left([Breadcrumb::new([
                    BreadcrumbItem::link("Workspace", ACT_PREVIEW_SECONDARY),
                    BreadcrumbItem::current("Analytics"),
                ])
                .build(arena, theme)])
                .right([Button::new("Deploy")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, theme)])
                .build(arena, theme);
            div().col().w(stage_w).child(nav).build(arena)
        }
        ComponentId::UserTile => div()
            .col()
            .w(260.0)
            .gap(theme.space.sm)
            .children([
                UserTile::new("shadcn")
                    .subtitle("m@example.com")
                    .status(AvatarStatus::Online)
                    .bordered(true)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, theme),
                UserTile::new("Ada Lovelace")
                    .subtitle("GPU Architect")
                    .status(AvatarStatus::Away)
                    .bordered(true)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, theme),
            ])
            .build(arena),
        ComponentId::LayoutGrid => {
            let tiles: Vec<NodeId> = (1..=6)
                .map(|i| {
                    div()
                        .row()
                        .h(52.0)
                        .items_center()
                        .justify_center()
                        .bg(theme.colors.surface)
                        .border(1.0, theme.colors.border)
                        .rounded(theme.radius.md)
                        .child(text(
                            arena,
                            format!("Cell {i}"),
                            theme.colors.text_secondary,
                            theme.type_scale.caption,
                        ))
                        .build(arena)
                })
                .collect();
            let g = LayoutGrid::new(3, tiles)
                .gap(theme.space.sm)
                .build(arena, theme);
            div().col().w(stage_w).child(g).build(arena)
        }
        ComponentId::AppShell => {
            let side = Sidebar::new([SidebarGroup::new(
                "App",
                [
                    SidebarItem::new("Overview", true, ACT_PREVIEW_SECONDARY).icon(IconKind::Grid),
                    SidebarItem::new("Metrics", false, ACT_PREVIEW_SECONDARY)
                        .icon(IconKind::Search),
                ],
            )])
            .width(150.0)
            .build(arena, theme);
            let nav = Navbar::new()
                .height(40.0)
                .left([text_semibold(
                    arena,
                    "AppShell Frame",
                    theme.colors.text,
                    theme.type_scale.caption,
                )])
                .build(arena, theme);
            let body = div()
                .row()
                .h(84.0)
                .items_center()
                .justify_center()
                .bg(theme.colors.surface)
                .border(1.0, theme.colors.border)
                .rounded(theme.radius.md)
                .child(text(
                    arena,
                    "Main Content Slot",
                    theme.colors.text_muted,
                    theme.type_scale.small,
                ))
                .build(arena);
            let shell = AppShell::new(side, nav, body).build(arena, theme);
            div().col().w(stage_w).child(shell).build(arena)
        }
        _ => return None,
    };
    Some(node)
}
