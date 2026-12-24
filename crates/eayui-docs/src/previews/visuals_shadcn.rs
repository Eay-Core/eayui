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
    TableCell, TableColumn, TableRow, Tabs, TextArea, TextInput, Timeline, TimelineItem,
    TimelineStatus, Toast, ToastTone, Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar,
    Tooltip, TooltipContent, TooltipPlacement, TooltipProvider, TreeNode, TreeView, TreemapCanvas,
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList, ui,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, auto_toggle_action, div, text, text_bold,
    text_medium, text_semibold,
};

use super::actions::*;
use super::state::PreviewState;

mod chart;

pub(super) fn build_visuals_shadcn_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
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
                ui!(arena, theme =>
                    CarouselItem(
                        Column(
                            items_center,
                            justify_center,
                            gap: 6.0,
                            children: [
                                Text(num, color: theme.colors.text, size: 34.0, weight: Bold),
                                Text(
                                    title,
                                    color: theme.colors.text,
                                    size: theme.type_scale.small,
                                    weight: SemiBold,
                                ),
                                Text(
                                    sub,
                                    color: theme.colors.text_muted,
                                    size: theme.type_scale.caption,
                                ),
                            ],
                        ),
                    )
                )
            })
            .collect();

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Carousel(
                            slides,
                            state.carousel_slide,
                            crate::Msg::Preview(crate::PreviewMsg::CarouselPrev),
                            crate::Msg::Preview(crate::PreviewMsg::CarouselNext),
                            id: 0xCA05_0001,
                            size: (bar_w.min(340.0), 188.0),
                            loop_slides: state.carousel_loop,
                            on_select_dot: |i| crate::Msg::Preview(crate::PreviewMsg::CarouselDot(i)),
                            on_scrub: crate::Msg::Preview(crate::PreviewMsg::CarouselScrub),
                            show_counter: true,
                        ),
                        Button(
                            if state.carousel_loop { "Loop: On" } else { "Loop: Off" },
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::CarouselLoopToggle),
                        ),
                    ],
                )
            )
        }
        ComponentId::Chart => chart::build_chart_preview(arena, theme, state, stage_w),
        ComponentId::Toggle => ui!(arena, theme =>
            Row(
                items_center,
                gap: theme.space.sm,
                children: [
                    Toggle(
                        "Bold",
                        state.switch_on,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Toggle(
                        "Italic",
                        !state.switch_on,
                        variant: ToggleVariant::Outline,
                        icon: IconKind::Check,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        ),
        ComponentId::ToggleGroup => ui!(arena, theme =>
            ToggleGroup(
                [
                    ToggleGroupItem::new(
                        "Day",
                        state.active_tab == 0,
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    )
                    .icon(IconKind::Grid),
                    ToggleGroupItem::new(
                        "Week",
                        state.active_tab == 1,
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    ToggleGroupItem::new(
                        "Month",
                        state.active_tab == 2,
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        ),
        ComponentId::Drawer => {
            let dir_items = [
                ("Bottom", DrawerSwipeDirection::Down, 0u64),
                ("Top", DrawerSwipeDirection::Up, 1u64),
                ("Right", DrawerSwipeDirection::Right, 2u64),
                ("Left", DrawerSwipeDirection::Left, 3u64),
            ];
            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            items_center,
                            gap: theme.space.xs,
                            children: [
                                Button(
                                    "Open Drawer",
                                    variant: ButtonVariant::Primary,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen),
                                ),
                                Button(
                                    "Nested Drawer",
                                    variant: ButtonVariant::Outline,
                                    on_click: crate::Msg::Preview(
                                        crate::PreviewMsg::ShadcnDrawerOpenNestedDemo,
                                    ),
                                ),
                                Button(
                                    "Snap Points",
                                    variant: ButtonVariant::Secondary,
                                    on_click: crate::Msg::Preview(
                                        crate::PreviewMsg::ShadcnDrawerSnapToggle,
                                    ),
                                ),
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 4.0,
                            children: [
                                for (lbl, dir, off) in dir_items.into_iter() {
                                    Button(
                                        lbl,
                                        variant: if state.shadcn_drawer_dir == dir {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerDir(
                                            off as usize,
                                        )),
                                    )
                                }
                            ],
                        ),
                        Text(
                            format!(
                                "Current Move Goal: {} cal/day — slides smoothly from any edge with GPU spring physics.",
                                state.shadcn_drawer_goal
                            ),
                            color: theme.colors.text_muted,
                            size: theme.type_scale.caption,
                        ),
                    ],
                )
            )
        }
        ComponentId::Sonner => {
            const K_STACKED: u64 = 0x534F_4E53_0001;
            let stacked = arena.auto_bool(K_STACKED, true);
            let mut items = Vec::new();
            if !state.sonner_dismissed[0] {
                items.push(
                    SonnerItem::new("Release v0.22.0 published")
                        .description(
                            "Pure Rust GPU components compiled to WebAssembly with spring reveals.",
                        )
                        .tone(ToastTone::Success)
                        .action("Inspect", crate::Msg::Preview(crate::PreviewMsg::Primary))
                        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::SonnerDismiss(0))),
                );
            }
            if !state.sonner_dismissed[1] {
                items.push(
                    SonnerItem::new("Shader atlas updated")
                        .description("Inter + JetBrains Mono glyph cache warmed in 0.4ms.")
                        .tone(ToastTone::Info)
                        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::SonnerDismiss(1))),
                );
            }
            if items.is_empty() {
                ui!(arena, theme =>
                    Button(
                        "Restore Notifications",
                        variant: ButtonVariant::Secondary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::SonnerReset),
                    )
                )
            } else {
                ui!(arena, theme =>
                    Column(
                        gap: theme.space.sm,
                        children: [
                            Button(
                                if stacked { "Stacked Depth" } else { "Expanded Stack" },
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                on_click: eayui_core::Action::from_id(auto_toggle_action(K_STACKED)),
                            ),
                            Sonner(
                                items,
                                width: stage_w.min(380.0),
                                stacked: stacked,
                                anim_id: 0x534F_4E53_0099,
                            ),
                        ],
                    )
                )
            }
        }
        ComponentId::Table => {
            let c = &theme.colors;
            let mk_member = |arena: &mut UiArena, name: &str, handle: &str| {
                ui!(arena, theme =>
                    Row(
                        w_full,
                        min_w: 0.0,
                        clip,
                        items_center,
                        gap: 8.0,
                        children: [
                            Avatar(name, size: ControlSize::Sm),
                            Column(
                                grow: 1.0,
                                min_w: 0.0,
                                clip,
                                children: [
                                    Text(
                                        name,
                                        color: c.text,
                                        size: theme.type_scale.small,
                                        weight: Medium,
                                    ),
                                    Text(handle, color: c.text_muted, size: 11.0),
                                ],
                            ),
                        ],
                    )
                )
            };
            let members = [
                (
                    "Nadia Kusuma",
                    "@nadia",
                    "Design Lead",
                    "Active",
                    BadgeTone::Success,
                    "$250.00",
                ),
                (
                    "Raka Pratama",
                    "@raka",
                    "Graphics Eng",
                    "Review",
                    BadgeTone::Warning,
                    "$180.00",
                ),
                (
                    "Clara Lindqvist",
                    "@clara",
                    "Product Ops",
                    "Active",
                    BadgeTone::Success,
                    "$540.00",
                ),
            ];
            let rows: Vec<[TableCell<'_>; 4]> = members
                .into_iter()
                .map(|(name, handle, role, st, tone, amt)| {
                    let member_node = mk_member(arena, name, handle);
                    let badge_node = ui!(arena, theme => Badge(st, tone: tone));
                    [
                        TableCell::node(member_node, name),
                        TableCell::text(role),
                        TableCell::node(badge_node, st),
                        TableCell::text(amt),
                    ]
                })
                .collect();
            ui!(arena, theme =>
                Column(
                    w_full,
                    max_w: 680.0,
                    min_w: 0.0,
                    child: Table(
                        ["Member", "Role", "Status", "Billing"],
                        rows,
                        caption: "Structured object cells inside lightweight Table via TableCell::node.",
                    ),
                )
            )
        }
        ComponentId::Spinner => ui!(arena, theme =>
            Row(
                items_center,
                gap: theme.space.lg,
                children: [
                    Spinner(size: 16.0),
                    Spinner(size: 22.0, color: theme.colors.accent),
                    Spinner(size: 28.0, color: theme.colors.success),
                ],
            )
        ),
        ComponentId::Empty => ui!(arena, theme =>
            Column(
                w: stage_w,
                child: Empty(
                    "No workspaces found",
                    description: "Create a new Pure Rust GPU workspace to begin.",
                    icon: IconKind::Plus,
                    actions: [
                        Button(
                            "New Workspace",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        ),
                    ],
                ),
            )
        ),
        ComponentId::InputGroup => {
            crate::examples::input_group::build_input_group_hero_preview(arena, theme, state)
        }
        ComponentId::Item => crate::examples::item::build_item_hero_preview(arena, theme, state),
        ComponentId::Kbd => ui!(arena, theme =>
            Row(
                items_center,
                gap: theme.space.sm,
                children: [
                    Kbd("Cmd"),
                    Kbd("Shift"),
                    Kbd("K"),
                    Kbd("Esc"),
                ],
            )
        ),
        ComponentId::Navbar => {
            // A small sidebar so the hamburger visibly collapses / expands something.

            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    gap: theme.space.sm,
                    children: [
                        Navbar(
                            on_toggle_sidebar: crate::Msg::Preview(crate::PreviewMsg::SidebarCollapse),
                            left: [
                                Breadcrumb(
                                    [
                                        BreadcrumbItem::link(
                                            "Workspace",
                                            crate::previews::ACT_PREVIEW_SECONDARY,
                                        ),
                                        BreadcrumbItem::current("Analytics"),
                                    ],
                                ),
                            ],
                            right: [
                                Button(
                                    "Deploy",
                                    variant: ButtonVariant::Primary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                                ),
                            ],
                        ),
                        Row(
                            w_full,
                            gap: theme.space.sm,
                            children: [
                                Sidebar(
                                    [SidebarGroup::new(
                                        "Workspace",
                                        [
                                            SidebarItem::new(
                                                "Analytics",
                                                true,
                                                crate::previews::ACT_PREVIEW_SECONDARY,
                                            )
                                            .icon(IconKind::Grid),
                                            SidebarItem::new(
                                                "Reports",
                                                false,
                                                crate::previews::ACT_PREVIEW_SECONDARY,
                                            )
                                            .icon(IconKind::Copy),
                                        ],
                                    )],
                                    id: 4,
                                    width: 180.0,
                                    collapsed: state.sidebar_collapsed,
                                ),
                                Container(
                                    grow: 1.0,
                                    min_h: 120.0,
                                    bg: theme.colors.surface,
                                    border: (1.0, theme.colors.border),
                                    rounded: theme.radius.md,
                                ),
                            ],
                        ),
                    ],
                )
            )
        }
        ComponentId::UserTile => ui!(arena, theme =>
            Column(
                w: 280.0,
                gap: theme.space.sm,
                children: [
                    UserTile(
                        "nannndev",
                        subtitle: "github.com/Eay-Core/eayui",
                        status: AvatarStatus::Online,
                        show_status_label: true,
                        bordered: true,
                        selected: true,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    UserTile(
                        "Ada Lovelace",
                        subtitle: "GPU Architect",
                        status: AvatarStatus::Away,
                        show_status_label: true,
                        bordered: true,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        ),
        ComponentId::LayoutGrid => {
            let tiles: Vec<NodeId> = (1..=6)
                .map(|i| {
                    ui!(arena, theme =>
                        Row(
                            h: 52.0,
                            items_center,
                            justify_center,
                            bg: theme.colors.surface,
                            border: (1.0, theme.colors.border),
                            rounded: theme.radius.md,
                            child: Text(
                                format!("Cell {i}"),
                                color: theme.colors.text_secondary,
                                size: theme.type_scale.caption,
                            ),
                        )
                    )
                })
                .collect();
            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    child: LayoutGrid(3, tiles, gap: theme.space.sm),
                )
            )
        }
        ComponentId::AppShell => ui!(arena, theme =>
            Column(
                w: stage_w,
                child: AppShell(
                    Sidebar(
                        [SidebarGroup::new(
                            "App",
                            [
                                SidebarItem::new(
                                    "Overview",
                                    true,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Grid),
                                SidebarItem::new(
                                    "Metrics",
                                    false,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Search),
                            ],
                        )],
                        width: 150.0,
                    ),
                    Navbar(
                        height: 40.0,
                        left: [
                            Text(
                                "AppShell Frame",
                                color: theme.colors.text,
                                size: theme.type_scale.caption,
                                weight: SemiBold,
                            ),
                        ],
                    ),
                    Row(
                        h: 84.0,
                        items_center,
                        justify_center,
                        bg: theme.colors.surface,
                        border: (1.0, theme.colors.border),
                        rounded: theme.radius.md,
                        child: Text(
                            "Main Content Slot",
                            color: theme.colors.text_muted,
                            size: theme.type_scale.small,
                        ),
                    ),
                ),
            )
        ),
        ComponentId::Questionnaire => {
            crate::examples::questionnaire::build_questionnaire_hero_preview(arena, theme, state)
        }
        _ => return None,
    };
    Some(node)
}
