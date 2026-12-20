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
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList,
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
                crate::Msg::Preview(crate::PreviewMsg::CarouselPrev),
                crate::Msg::Preview(crate::PreviewMsg::CarouselNext),
            )
            .id(0xCA05_0001)
            .size(bar_w.min(340.0), 188.0)
            .loop_slides(state.carousel_loop)
            .on_select_dot(eayui_core::indexed(|i| {
                crate::Msg::Preview(crate::PreviewMsg::CarouselDot(i))
            }))
            .on_scrub(crate::Msg::Preview(crate::PreviewMsg::CarouselScrub))
            .show_counter(true)
            .build(arena, theme);

            let loop_btn = Button::new(if state.carousel_loop {
                "Loop: On"
            } else {
                "Loop: Off"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::CarouselLoopToggle))
            .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([carousel, loop_btn])
                .build(arena)
        }
        ComponentId::Chart => chart::build_chart_preview(arena, theme, state, stage_w),
        ComponentId::Toggle => div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([
                Toggle::new("Bold", state.switch_on)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, theme),
                Toggle::new("Italic", !state.switch_on)
                    .variant(ToggleVariant::Outline)
                    .icon(IconKind::Check)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, theme),
            ])
            .build(arena),
        ComponentId::ToggleGroup => ToggleGroup::new([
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
        ])
        .build(arena, theme),
        ComponentId::Drawer => {
            let open_btn = Button::new("Open Drawer")
                .variant(ButtonVariant::Primary)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen))
                .build(arena, theme);
            let nested_btn = Button::new("Nested Drawer")
                .variant(ButtonVariant::Outline)
                .on_click(crate::Msg::Preview(
                    crate::PreviewMsg::ShadcnDrawerOpenNestedDemo,
                ))
                .build(arena, theme);
            let snap_btn = Button::new("Snap Points")
                .variant(ButtonVariant::Secondary)
                .on_click(crate::Msg::Preview(
                    crate::PreviewMsg::ShadcnDrawerSnapToggle,
                ))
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
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerDir(
                            off as usize,
                        )))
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
                Button::new("Restore Notifications")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::SonnerReset))
                    .build(arena, theme)
            } else {
                let toggle = Button::new(if stacked {
                    "Stacked Depth"
                } else {
                    "Expanded Stack"
                })
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(auto_toggle_action(K_STACKED))
                .build(arena, theme);
                let stack = Sonner::new(items)
                    .width(stage_w.min(380.0))
                    .stacked(stacked)
                    .anim_id(0x534F_4E53_0099)
                    .build(arena, theme);
                div()
                    .col()
                    .gap(theme.space.sm)
                    .children([toggle, stack])
                    .build(arena)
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
            div()
                .col()
                .w_full()
                .max_w(680.0)
                .min_w(0.0)
                .child(tbl)
                .build(arena)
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
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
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
                .on_toggle_sidebar(crate::Msg::Preview(crate::PreviewMsg::SidebarCollapse))
                .left([Breadcrumb::new([
                    BreadcrumbItem::link("Workspace", crate::previews::ACT_PREVIEW_SECONDARY),
                    BreadcrumbItem::current("Analytics"),
                ])
                .build(arena, theme)])
                .right([Button::new("Deploy")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, theme)])
                .build(arena, theme);
            // A small sidebar so the hamburger visibly collapses / expands something.
            let side = Sidebar::new([SidebarGroup::new(
                "Workspace",
                [
                    SidebarItem::new("Analytics", true, crate::previews::ACT_PREVIEW_SECONDARY)
                        .icon(IconKind::Grid),
                    SidebarItem::new("Reports", false, crate::previews::ACT_PREVIEW_SECONDARY)
                        .icon(IconKind::Copy),
                ],
            )])
            .id(4)
            .width(180.0)
            .collapsed(state.sidebar_collapsed)
            .build(arena, theme);
            let body = div()
                .grow(1.0)
                .min_h(120.0)
                .bg(theme.colors.surface)
                .border(1.0, theme.colors.border)
                .rounded(theme.radius.md)
                .build(arena);
            let shell = div()
                .row()
                .w_full()
                .gap(theme.space.sm)
                .children([side, body])
                .build(arena);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.sm)
                .children([nav, shell])
                .build(arena)
        }
        ComponentId::UserTile => div()
            .col()
            .w(280.0)
            .gap(theme.space.sm)
            .children([
                UserTile::new("nannndev")
                    .subtitle("github.com/Eay-Core/eayui")
                    .status(AvatarStatus::Online)
                    .show_status_label(true)
                    .bordered(true)
                    .selected(true)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, theme),
                UserTile::new("Ada Lovelace")
                    .subtitle("GPU Architect")
                    .status(AvatarStatus::Away)
                    .show_status_label(true)
                    .bordered(true)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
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
                    SidebarItem::new("Overview", true, crate::previews::ACT_PREVIEW_SECONDARY)
                        .icon(IconKind::Grid),
                    SidebarItem::new("Metrics", false, crate::previews::ACT_PREVIEW_SECONDARY)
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
