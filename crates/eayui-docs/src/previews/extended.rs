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
    DatePicker, DialogSize, DialogTone, Drawer, DropdownMenu, Dropzone, Empty, FormField,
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

pub(super) fn build_extended_preview(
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
        ComponentId::Calendar => Calendar::new(2026, state.calendar_month)
            .selected_day(state.calendar_day)
            .on_navigate(ACT_PREVIEW_CAL_PREV, ACT_PREVIEW_CAL_NEXT)
            .on_select_day_base(ACT_PREVIEW_CAL_DAY_BASE)
            .build(arena, theme),
        ComponentId::DatePicker => DatePicker::new(2026, state.calendar_month)
            .selected_day(state.calendar_day)
            .open(state.date_picker_open)
            .on_toggle(ACT_PREVIEW_DATE_TOGGLE)
            .on_dismiss(ACT_PREVIEW_DATE_TOGGLE)
            .on_navigate(ACT_PREVIEW_CAL_PREV, ACT_PREVIEW_CAL_NEXT)
            .on_select_day_base(ACT_PREVIEW_CAL_DAY_BASE)
            .build(arena, theme),
        ComponentId::Combobox => Combobox::new(
            [
                ComboboxOption::new("eayui-core (wgpu)", ACT_PREVIEW_COMBO_OPT_BASE),
                ComboboxOption::new("taffy Flexbox", ACT_PREVIEW_COMBO_OPT_BASE + 1),
                ComboboxOption::new("cosmic-text", ACT_PREVIEW_COMBO_OPT_BASE + 2),
                ComboboxOption::new("winit 0.30", ACT_PREVIEW_COMBO_OPT_BASE + 3),
            ],
            state.combobox_selected,
            "",
        )
        .open(state.combobox_open)
        .on_toggle(ACT_PREVIEW_COMBO_TOGGLE)
        .on_dismiss(ACT_PREVIEW_COMBO_TOGGLE)
        .build(arena, theme),
        ComponentId::FormField => {
            let input = TextInput::new(&state.input_value)
                .placeholder("eay-workspace")
                .on_click(ACT_PREVIEW_INPUT)
                .build(arena, theme);
            let field = FormField::new("Workspace Name", input)
                .required(true)
                .description("Used as the display title in your EAY desktop shell.")
                .build(arena, theme);
            div().col().w(bar_w).child(field).build(arena)
        }
        ComponentId::InputOtp => InputOtp::new("482910", 6)
            .separator_after(Some(3))
            .size(state.size)
            .state(state.control_state)
            .build(arena, theme),
        ComponentId::Label => {
            let l1 = Label::new("Email address")
                .required(true)
                .build(arena, theme);
            let l2 = Label::new("Read-only token")
                .disabled(true)
                .build(arena, theme);
            div()
                .col()
                .gap(theme.space.sm)
                .children([l1, l2])
                .build(arena)
        }
        ComponentId::AlertDialog => {
            let btn = Button::new("Delete Workspace")
                .variant(ButtonVariant::Danger)
                .on_click(ACT_PREVIEW_OPEN_ALERT_DIALOG)
                .build(arena, theme);
            let note = text(
                arena,
                "Opens a high-emphasis confirmation overlay with Cancel & Continue.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .row()
                .items_center()
                .gap(theme.space.md)
                .children([btn, note])
                .build(arena)
        }
        ComponentId::DropdownMenu => DropdownMenu::new(
            "Open Menu v",
            [
                MenuItem::new("Profile", ACT_PREVIEW_DROPDOWN_TOGGLE).shortcut("Cmd+P"),
                MenuItem::new("Billing", ACT_PREVIEW_DROPDOWN_TOGGLE).shortcut("Cmd+B"),
                MenuItem::new("Settings", ACT_PREVIEW_DROPDOWN_TOGGLE).shortcut("Cmd+,"),
                MenuItem::new("Log out", ACT_PREVIEW_DROPDOWN_TOGGLE).destructive(true),
            ],
        )
        .open(state.dropdown_open)
        .on_toggle(ACT_PREVIEW_DROPDOWN_TOGGLE)
        .on_dismiss(ACT_PREVIEW_DROPDOWN_TOGGLE)
        .build(arena, theme),
        ComponentId::ContextMenu => {
            let surface = div()
                .col()
                .w(bar_w)
                .h(100.0)
                .items_center()
                .justify_center()
                .bg(theme.colors.elevated)
                .hover_bg(theme.colors.hover)
                .border(1.0, theme.colors.border_strong)
                .rounded(theme.radius.md)
                .on_click(ACT_PREVIEW_CONTEXT_TOGGLE)
                .child(text(
                    arena,
                    "Click here to toggle ContextMenu",
                    theme.colors.text_muted,
                    theme.type_scale.small,
                ))
                .build(arena);
            ContextMenu::new(
                surface,
                [
                    MenuItem::new("Inspect Element", ACT_PREVIEW_CONTEXT_TOGGLE).shortcut("Cmd+I"),
                    MenuItem::new("Copy NodeId", ACT_PREVIEW_CONTEXT_TOGGLE).shortcut("Cmd+C"),
                    MenuItem::new("Remove", ACT_PREVIEW_CONTEXT_TOGGLE).destructive(true),
                ],
            )
            .open(state.context_open)
            .on_dismiss(ACT_PREVIEW_CONTEXT_TOGGLE)
            .build(arena, theme)
        }
        ComponentId::Popover => {
            let trig = Button::new(if state.popover_open {
                "Close Popover"
            } else {
                "Open Popover"
            })
            .variant(ButtonVariant::Secondary)
            .on_click(ACT_PREVIEW_POPOVER_TOGGLE)
            .build(arena, theme);
            let content = div()
                .col()
                .gap(theme.space.xs)
                .children([
                    text_semibold(
                        arena,
                        "Dimensions",
                        theme.colors.text,
                        theme.type_scale.body,
                    ),
                    text(
                        arena,
                        "Set the width and height for the GPU layer.",
                        theme.colors.text_muted,
                        theme.type_scale.caption,
                    ),
                ])
                .build(arena);
            Popover::new(trig, content)
                .open(state.popover_open)
                .on_dismiss(ACT_PREVIEW_POPOVER_TOGGLE)
                .build(arena, theme)
        }
        ComponentId::HoverCard => {
            let trig = Button::new("@eay-core")
                .variant(ButtonVariant::Ghost)
                .on_click(ACT_PREVIEW_HOVERCARD_TOGGLE)
                .build(arena, theme);
            let av = Avatar::new("Eay Core")
                .size(ControlSize::Md)
                .status(AvatarStatus::Online)
                .build(arena, theme);
            let copy = div()
                .col()
                .gap(2.0)
                .children([
                    text_semibold(
                        arena,
                        "@eay-core",
                        theme.colors.text,
                        theme.type_scale.small,
                    ),
                    text(
                        arena,
                        "Pure Rust GPU UI engine & design system.",
                        theme.colors.text_muted,
                        theme.type_scale.caption,
                    ),
                ])
                .build(arena);
            let card_body = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([av, copy])
                .build(arena);
            HoverCard::new(trig, card_body)
                .visible(state.hover_card_open)
                .build(arena, theme)
        }
        ComponentId::Menubar => Menubar::new(
            [
                MenubarMenu::new(
                    "File",
                    ACT_PREVIEW_MENUBAR_BASE,
                    [
                        MenuItem::new("New Tab", ACT_PREVIEW_MENUBAR_BASE).shortcut("Cmd+T"),
                        MenuItem::new("New Window", ACT_PREVIEW_MENUBAR_BASE).shortcut("Cmd+N"),
                    ],
                ),
                MenubarMenu::new(
                    "Edit",
                    ACT_PREVIEW_MENUBAR_BASE + 1,
                    [
                        MenuItem::new("Undo", ACT_PREVIEW_MENUBAR_BASE + 1).shortcut("Cmd+Z"),
                        MenuItem::new("Redo", ACT_PREVIEW_MENUBAR_BASE + 1).shortcut("Shift+Cmd+Z"),
                    ],
                ),
                MenubarMenu::new(
                    "View",
                    ACT_PREVIEW_MENUBAR_BASE + 2,
                    [
                        MenuItem::new("Toggle Sidebar", ACT_PREVIEW_MENUBAR_BASE + 2)
                            .shortcut("Cmd+B"),
                    ],
                ),
            ],
            state.menubar_active,
        )
        .build(arena, theme),
        ComponentId::NavigationMenu => {
            let panel = text(
                arena,
                match state.nav_menu_active {
                    0 => "Getting Started: Install eayui-core & eayui-components via Cargo.",
                    1 => "Components: 49 GPU-instanced builders with full shadcn/ui parity.",
                    _ => "Themes: Monochrome Dark, Light, Cobalt & TOML theme loader.",
                },
                theme.colors.text_secondary,
                theme.type_scale.small,
            );
            NavigationMenu::new(
                [
                    NavMenuItem::new("Getting Started", ACT_PREVIEW_NAVMENU_BASE),
                    NavMenuItem::new("Components", ACT_PREVIEW_NAVMENU_BASE + 1),
                    NavMenuItem::new("Themes", ACT_PREVIEW_NAVMENU_BASE + 2),
                ],
                Some(state.nav_menu_active),
            )
            .panel(panel)
            .build(arena, theme)
        }
        ComponentId::AspectRatio => {
            let inner = text_semibold(
                arena,
                "16 : 9 GPU Surface",
                theme.colors.text_secondary,
                theme.type_scale.body,
            );
            AspectRatio::new(bar_w, 16.0 / 9.0, inner).build(arena, theme)
        }
        ComponentId::Collapsible => {
            let body = div()
                .col()
                .gap(theme.space.xs)
                .children([
                    div()
                        .p(theme.space.sm)
                        .bg(theme.colors.elevated)
                        .border(1.0, theme.colors.border)
                        .rounded(theme.radius.sm)
                        .child(text(
                            arena,
                            "eayui-core",
                            theme.colors.text,
                            theme.type_scale.small,
                        ))
                        .build(arena),
                    div()
                        .p(theme.space.sm)
                        .bg(theme.colors.elevated)
                        .border(1.0, theme.colors.border)
                        .rounded(theme.radius.sm)
                        .child(text(
                            arena,
                            "eayui-components",
                            theme.colors.text,
                            theme.type_scale.small,
                        ))
                        .build(arena),
                ])
                .build(arena);
            let coll = Collapsible::new(
                "@eay-core starred 2 crates",
                state.collapsible_open,
                ACT_PREVIEW_COLLAPSIBLE_TOGGLE,
            )
            .body(body)
            .build(arena, theme);
            div().col().w(bar_w).child(coll).build(arena)
        }
        ComponentId::Pagination => Pagination::new(
            state.current_page,
            10,
            ACT_PREVIEW_PAGE_PREV,
            ACT_PREVIEW_PAGE_NEXT,
            ACT_PREVIEW_PAGE_BASE,
        )
        .build(arena, theme),
        ComponentId::Resizable => {
            let left = text_semibold(
                arena,
                "Sidebar Pane",
                theme.colors.text,
                theme.type_scale.small,
            );
            let right = text_semibold(
                arena,
                "Main Canvas (click divider)",
                theme.colors.text_secondary,
                theme.type_scale.small,
            );
            Resizable::new(stage_w, 150.0, state.resizable_ratio, left, right)
                .on_step_split(ACT_PREVIEW_RESIZABLE_STEP)
                .build(arena, theme)
        }
        ComponentId::ScrollArea => {
            let rows: Vec<NodeId> = (1..=14)
                .map(|i| {
                    text(
                        arena,
                        format!("v0.1.{i} — Release changelog entry"),
                        theme.colors.text_secondary,
                        theme.type_scale.small,
                    )
                })
                .collect();
            ScrollArea::new(SCROLL_PREVIEW_AREA, 150.0)
                .width(bar_w)
                .children(rows)
                .build(arena, theme)
        }
        ComponentId::Sidebar => {
            let sub_names = ["History", "Starred", "Settings"];
            let user_footer = UserTile::new("shadcn")
                .subtitle("m@example.com")
                .status(AvatarStatus::Online)
                .compact(state.sidebar_collapsed)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let side = Sidebar::new([
                SidebarGroup::new(
                    "Platform",
                    [
                        SidebarItem::new("Playground", true, ACT_PREVIEW_SIDEBAR_EXPAND_CHILD)
                            .icon(IconKind::Grid)
                            .expanded(state.sidebar_playground_open)
                            .children([
                                SidebarSubItem::new(
                                    "History",
                                    state.sidebar_active_sub == 0,
                                    ACT_PREVIEW_SIDEBAR_SUB_BASE,
                                ),
                                SidebarSubItem::new(
                                    "Starred",
                                    state.sidebar_active_sub == 1,
                                    ACT_PREVIEW_SIDEBAR_SUB_BASE + 1,
                                ),
                                SidebarSubItem::new(
                                    "Settings",
                                    state.sidebar_active_sub == 2,
                                    ACT_PREVIEW_SIDEBAR_SUB_BASE + 2,
                                ),
                            ]),
                        SidebarItem::new("Models", false, ACT_PREVIEW_SECONDARY)
                            .icon(IconKind::Copy),
                        SidebarItem::new("Documentation", false, ACT_PREVIEW_SECONDARY)
                            .icon(IconKind::Search),
                    ],
                ),
                SidebarGroup::new(
                    "Projects",
                    [
                        SidebarItem::new("Design Engineering", false, ACT_PREVIEW_SECONDARY)
                            .badge("3"),
                    ],
                ),
            ])
            .id(3)
            .width(210.0)
            .collapsed(state.sidebar_collapsed)
            .footer(user_footer)
            .build(arena, theme);

            let crumb = Breadcrumb::new([
                BreadcrumbItem::link("Playground", ACT_PREVIEW_SIDEBAR_EXPAND_CHILD),
                BreadcrumbItem::current(sub_names[state.sidebar_active_sub % 3]),
            ])
            .build(arena, theme);
            let nav = Navbar::new()
                .height(44.0)
                .on_toggle_sidebar(ACT_PREVIEW_SIDEBAR_COLLAPSE)
                .left([crumb])
                .build(arena, theme);

            let cards: Vec<NodeId> = (0..3)
                .map(|_| {
                    div()
                        .h(56.0)
                        .bg(theme.colors.surface)
                        .border(1.0, theme.colors.border)
                        .rounded(theme.radius.md)
                        .build(arena)
                })
                .collect();
            let grid = LayoutGrid::new(3, cards)
                .gap(theme.space.sm)
                .build(arena, theme);
            let shell = AppShell::new(side, nav, grid).build(arena, theme);
            div().col().w(stage_w.max(460.0)).child(shell).build(arena)
        }
        _ => return None,
    };
    Some(node)
}
