#![allow(unused_imports)]
use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, Animate, AnimateGroup, AnimatePreset, AppShell,
    AspectRatio, Attachment, Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Breadcrumb,
    BreadcrumbItem, Button, ButtonGroup, ButtonVariant, Calendar, Card, Carousel, CarouselItem,
    Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChatMarker, ChatMessage, ChatRole,
    Checkbox, CheckboxState, ChipItem, Chips, CodeBlock, Collapsible, ColorPicker, ColorSwatch,
    ColumnAlign, Combobox, ComboboxOption, ContextMenu, ControlSize, ControlState, DataTable,
    DatePicker, DialogSize, DialogTone, Drawer, DrawerSwipeDirection, DropdownMenu, Dropzone,
    Empty, FormField, HoverCard, Icon, IconKind, InputGroup, InputOtp, InputPrompt,
    InteractiveTabItem, InteractiveTabs, Kbd, Label, LayoutGrid, MenuItem, Menubar, MenubarMenu,
    Meter, MeterTone, MultiSelect, MultiSelectOption, NavMenuItem, Navbar, NavigationMenu,
    Pagination, Popover, ProgressBar, RadioGroup, RadioItem, RadioOrientation, Rating, Resizable,
    ScrollArea, Select, SelectOption, Separator, SheetSide, Sidebar, SidebarGroup, SidebarItem,
    SidebarSubItem, Skeleton, Slider, Sonner, SonnerItem, SortDirection, Spinner, StatTile, Status,
    StatusKind, StepItem, StepStatus, Stepper, Steps, StepsOrientation, Switch, TabVariant, Table,
    TableCell, TableColumn, TableRow, Tabs, TextArea, TextInput, Timeline, TimelineItem, TimelineStatus,
    Toast, ToastTone, Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip,
    TooltipContent, TooltipPlacement, TooltipProvider, TreeNode, TreeView, TreemapCanvas,
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList,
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
                (
                    "2",
                    "Drag & Swipe Scrubbing",
                    "Drag across the stage or click dots",
                ),
                ("3", "Multi-Item Basis", "1/2, 1/3, and custom spacing"),
                (
                    "4",
                    "Vertical & RTL Axes",
                    "Mirrored controls & vertical motion",
                ),
                (
                    "5",
                    "Autoplay & CarouselApi",
                    "Zero WebView, 100% pure Rust",
                ),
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
                        text(
                            arena,
                            sub,
                            theme.colors.text_muted,
                            theme.type_scale.caption,
                        ),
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
            let pal = eayui_components::chart_blue_palette();
            let mode_names = [
                "Grouped Bar",
                "Area (Smooth)",
                "Line (Dots)",
                "Donut + Text",
                "Radar",
                "Radial Gauge",
                "Negative Bar",
                "Horizontal",
            ];
            let mode_idx = state.chart_kind_idx % mode_names.len();
            let toggle = Button::new(format!("Chart: {} (cycle)", mode_names[mode_idx]))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_CHART_TOGGLE)
                .build(arena, theme);
            let library_btn = Button::new("Open Charts Library")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(super::charts_state::ACT_CHARTS_OPEN_LIBRARY)
                .build(arena, theme);
            let controls = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .children([toggle, library_btn])
                .build(arena);

            let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
            let desk = [186.0, 305.0, 237.0, 73.0, 209.0, 214.0];
            let mob = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];
            let chart = match mode_idx {
                1 => Chart::multi_series(
                    months,
                    [
                        ChartSeries::new("Mobile", pal[0], mob),
                        ChartSeries::new("Desktop", pal[2], desk),
                    ],
                )
                .kind(ChartKind::StackedArea)
                .curve(eayui_components::ChartCurve::Smooth)
                .legend_bottom(true)
                .show_y_axis(false)
                .size(stage_w, 140.0)
                .title("Area Chart - Desktop vs Mobile")
                .subtitle("Anti-aliased Catmull-Rom GPU spline with vertical gradient")
                .selected(state.chart_selected)
                .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
                .id(102)
                .build(arena, theme),
                2 => Chart::multi_series(
                    months,
                    [
                        ChartSeries::new("Desktop", pal[1], desk),
                        ChartSeries::new("Mobile", pal[0], mob),
                    ],
                )
                .kind(ChartKind::Line)
                .curve(eayui_components::ChartCurve::Smooth)
                .dot_style(eayui_components::ChartDotStyle::Dot)
                .legend_bottom(true)
                .show_y_axis(false)
                .size(stage_w, 140.0)
                .title("Line Chart - Multiple Series")
                .subtitle("Click any month column to inspect values")
                .selected(state.chart_selected)
                .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
                .id(103)
                .build(arena, theme),
                3 => Chart::new([
                    ChartPoint::new("Chrome", 275.0).color(pal[0]),
                    ChartPoint::new("Safari", 200.0).color(pal[1]),
                    ChartPoint::new("Firefox", 187.0).color(pal[2]),
                    ChartPoint::new("Edge", 173.0).color(pal[3]),
                    ChartPoint::new("Other", 90.0).color(pal[4]),
                ])
                .kind(ChartKind::Donut)
                .active_index(state.chart_pie_selected)
                .center_metric("1,125", "Visitors")
                .show_legend(true)
                .size(stage_w, 165.0)
                .title("Donut Chart - Browser Visitors")
                .on_select_base(ACT_PREVIEW_CHART_PIE_BASE)
                .id(104)
                .build(arena, theme),
                4 => Chart::multi_series(
                    months,
                    [
                        ChartSeries::new("Desktop", pal[0], desk),
                        ChartSeries::new("Mobile", pal[2], mob),
                    ],
                )
                .kind(ChartKind::Radar)
                .legend_bottom(true)
                .size(stage_w, 175.0)
                .title("Radar Chart - 6-Month Profile")
                .id(105)
                .build(arena, theme),
                5 => Chart::new([
                    ChartPoint::new("Desktop", 1260.0).color(pal[0]),
                    ChartPoint::new("Mobile", 570.0).color(pal[2]),
                ])
                .kind(ChartKind::Radial)
                .radial_mode(eayui_components::ChartRadialMode::StackedHalf)
                .center_metric("1,830", "Visitors")
                .size(stage_w, 165.0)
                .title("Radial Chart - Semi-Circle Gauge")
                .id(106)
                .build(arena, theme),
                6 => Chart::new([
                    ChartPoint::signed("Jan", 186.0).color(pal[1]),
                    ChartPoint::signed("Feb", 205.0).color(pal[1]),
                    ChartPoint::signed("Mar", -207.0).color(pal[3]),
                    ChartPoint::signed("Apr", 173.0).color(pal[1]),
                    ChartPoint::signed("May", -209.0).color(pal[3]),
                    ChartPoint::signed("Jun", 214.0).color(pal[1]),
                ])
                .kind(ChartKind::NegativeBar)
                .size(stage_w, 155.0)
                .title("Bar Chart - Negative Diverging")
                .id(107)
                .build(arena, theme),
                7 => Chart::new([
                    ChartPoint::new("Chrome", 275.0).color(pal[0]),
                    ChartPoint::new("Safari", 200.0).color(pal[1]),
                    ChartPoint::new("Firefox", 187.0).color(pal[2]),
                    ChartPoint::new("Edge", 173.0).color(pal[3]),
                    ChartPoint::new("Other", 90.0).color(pal[4]),
                ])
                .kind(ChartKind::HorizontalBar)
                .custom_labels(true)
                .size(stage_w, 155.0)
                .title("Horizontal Bar - Custom Labels")
                .selected(state.chart_horiz_selected)
                .on_select_base(ACT_PREVIEW_CHART_HORIZ_BASE)
                .id(108)
                .build(arena, theme),
                _ => Chart::multi_series(
                    months,
                    [
                        ChartSeries::new("Desktop", pal[2], desk)
                            .hidden(state.chart_series_hidden[0])
                            .on_toggle(ACT_PREVIEW_CHART_SERIES_BASE),
                        ChartSeries::new("Mobile", pal[0], mob)
                            .hidden(state.chart_series_hidden[1])
                            .on_toggle(ACT_PREVIEW_CHART_SERIES_BASE + 1),
                    ],
                )
                .kind(ChartKind::GroupedBar)
                .legend_bottom(true)
                .show_y_axis(false)
                .size(stage_w, 145.0)
                .title("Bar Chart - Desktop vs Mobile")
                .subtitle("Click bars or legend items to inspect and toggle series")
                .selected(state.chart_selected)
                .on_select_base(ACT_PREVIEW_CHART_SELECT_BASE)
                .id(101)
                .build(arena, theme),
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
            let c = &theme.colors;
            let mk_member = |arena: &mut UiArena, name: &str, handle: &str| {
                let av = Avatar::new(name).size(ControlSize::Sm).build(arena, theme);
                let col = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .clip()
                    .children([
                        text_medium(arena, name, c.text, theme.type_scale.small),
                        text(arena, handle, c.text_muted, 11.0),
                    ])
                    .build(arena);
                div()
                    .row()
                    .w_full()
                    .min_w(0.0)
                    .clip()
                    .items_center()
                    .gap(8.0)
                    .children([av, col])
                    .build(arena)
            };
            let members = [
                ("Nadia Kusuma", "@nadia", "Design Lead", "Active", BadgeTone::Success, "$250.00"),
                ("Raka Pratama", "@raka", "Graphics Eng", "Review", BadgeTone::Warning, "$180.00"),
                ("Clara Lindqvist", "@clara", "Product Ops", "Active", BadgeTone::Success, "$540.00"),
            ];
            let rows: Vec<[TableCell<'_>; 4]> = members
                .into_iter()
                .map(|(name, handle, role, st, tone, amt)| {
                    let member_node = mk_member(arena, name, handle);
                    let badge_node = Badge::new(st).tone(tone).build(arena, theme);
                    [
                        TableCell::node(member_node, name),
                        TableCell::text(role),
                        TableCell::node(badge_node, st),
                        TableCell::text(amt),
                    ]
                })
                .collect();
            let tbl = Table::new(["Member", "Role", "Status", "Billing"], rows)
                .caption("Structured object cells inside lightweight Table via TableCell::node.")
                .build(arena, theme);
            div().col().w_full().max_w(680.0).min_w(0.0).child(tbl).build(arena)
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
            crate::examples::input_group::build_input_group_hero_preview(arena, theme, state)
        }
        ComponentId::Item => crate::examples::item::build_item_hero_preview(arena, theme, state),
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
                UserTile::new("nannndev")
                    .subtitle("github.com/Eay-Core/eayui")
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
        ComponentId::Questionnaire => {
            crate::examples::questionnaire::build_questionnaire_hero_preview(arena, theme, state)
        }
        _ => return None,
    };
    Some(node)
}
