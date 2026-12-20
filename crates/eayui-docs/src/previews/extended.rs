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
    DatePicker, DialogSize, DialogTone, Drawer, DropdownMenu, Dropzone, Empty, FormField,
    HoverCard, Icon, IconKind, InputGroup, InputOtp, InputPrompt, InteractiveTabItem,
    InteractiveTabs, Kbd, Label, LayoutGrid, MenuItem, Menubar, MenubarMenu, Meter, MeterTone,
    MultiSelect, MultiSelectOption, NavMenuItem, Navbar, NavigationMenu, Pagination, Popover,
    ProgressBar, RadioGroup, RadioItem, RadioOrientation, Rating, Resizable, ScrollArea, Select,
    SelectOption, Separator, SheetSide, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem,
    Skeleton, Slider, Sonner, SonnerItem, SortDirection, Spinner, StatTile, Status, StatusKind,
    StepItem, StepStatus, Stepper, Steps, StepsOrientation, Switch, TabVariant, Table, TableColumn,
    TableRow, Tabs, TextArea, TextInput, Timeline, TimelineItem, TimelineStatus, Toast, ToastTone,
    Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip, TooltipContent,
    TooltipPlacement, TooltipProvider, TreeNode, TreeView, TreemapCanvas, TreemapItem, TreemapTone,
    Typeset, TypesetPreset, UserTile, VirtualList,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_bold, text_medium,
    text_semibold,
};

use super::actions::*;
use super::calendar_state::*;
use super::date_picker_actions::*;
use super::forms_demo_state::*;
use super::state::PreviewState;
use crate::examples::aspect_ratio::build_aspect_media_card;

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
        ComponentId::Calendar => Calendar::new(state.calendar_year, state.calendar_month)
            .selected_day(state.calendar_day)
            .today(Some(13))
            .on_navigate(
                crate::Msg::Preview(crate::PreviewMsg::CalPrev),
                crate::Msg::Preview(crate::PreviewMsg::CalNext),
            )
            .on_select_day_base(eayui_core::indexed(|i| {
                crate::Msg::Preview(crate::PreviewMsg::CalDay(i))
            }))
            .build(arena, theme),
        ComponentId::DatePicker => {
            let picker = DatePicker::new(state.calendar_year, state.calendar_month)
                .selected_day(state.calendar_day)
                .today(Some(13))
                .placeholder("Pick a date")
                .trigger_width(256.0)
                .open(state.date_picker_open)
                .presets([
                    eayui_components::DatePreset::new(
                        "Today",
                        crate::Msg::Preview(crate::PreviewMsg::DpPreset(0)),
                    ),
                    eayui_components::DatePreset::new(
                        "Tomorrow",
                        crate::Msg::Preview(crate::PreviewMsg::DpPreset(1)),
                    ),
                    eayui_components::DatePreset::new(
                        "In 3 days",
                        crate::Msg::Preview(crate::PreviewMsg::DpPreset(2)),
                    ),
                    eayui_components::DatePreset::new(
                        "In a week",
                        crate::Msg::Preview(crate::PreviewMsg::DpPreset(3)),
                    ),
                ])
                .on_toggle(crate::Msg::Preview(crate::PreviewMsg::DateToggle))
                .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::DateToggle))
                .on_navigate(
                    crate::Msg::Preview(crate::PreviewMsg::CalPrev),
                    crate::Msg::Preview(crate::PreviewMsg::CalNext),
                )
                .on_select_day_base(eayui_core::indexed(|i| {
                    crate::Msg::Preview(crate::PreviewMsg::CalDay(i))
                }))
                .build(arena, theme);
            let clear_btn = Button::new("Clear")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::DpClear))
                .build(arena, theme);
            let mut row_kids = vec![picker];
            if state.calendar_day.is_some() {
                row_kids.push(clear_btn);
            }
            div()
                .row()
                .items_start()
                .gap(theme.space.sm)
                .children(row_kids)
                .build(arena)
        }
        ComponentId::Combobox => {
            let inst = &state.forms_demo.combos[COMBO_SLOT_DEMO as usize];
            let base = combo_act_opt_base(COMBO_SLOT_DEMO);
            let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
            let opts: Vec<ComboboxOption<'static>> = frameworks
                .iter()
                .enumerate()
                .map(|(i, lbl)| ComboboxOption::new(*lbl, base + i as u64))
                .collect();
            let cb = Combobox::new(opts, inst.selected, inst.query.as_str())
                .placeholder("Select a framework")
                .show_clear(true)
                .auto_highlight(true)
                .open(inst.open)
                .focused(inst.open)
                .highlighted(inst.highlighted)
                .width(280.0)
                .on_toggle(combo_act_toggle(COMBO_SLOT_DEMO))
                .field_id(crate::fields_bridge::fid(crate::FocusedField::Combobox(
                    COMBO_SLOT_DEMO,
                )))
                .on_input_click(combo_act_focus(COMBO_SLOT_DEMO))
                .on_clear(combo_act_clear(COMBO_SLOT_DEMO))
                .on_dismiss(combo_act_dismiss(COMBO_SLOT_DEMO))
                .build(arena, theme);
            let note = text(
                arena,
                "Click to open with smooth spring reveal, type to filter live, or press Up/Down + Enter.",
                theme.colors.text_muted,
                theme.type_scale.caption,
            );
            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([cb, note])
                .build(arena)
        }
        ComponentId::FormField => {
            crate::examples::field::build_field_hero_preview(arena, theme, state)
        }
        ComponentId::InputOtp => InputOtp::new("482910", 6)
            .separator_after(Some(3))
            .size(state.size)
            .state(state.control_state)
            .build(arena, theme),
        ComponentId::Label => crate::examples::label::build_label_hero_preview(arena, theme, state),
        ComponentId::AlertDialog => {
            let btn = Button::new("Delete Workspace")
                .variant(ButtonVariant::Danger)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::OpenAlertDialog))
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
                MenuItem::new(
                    "Profile",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .shortcut("Cmd+P"),
                MenuItem::new(
                    "Billing",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .shortcut("Cmd+B"),
                MenuItem::new(
                    "Settings",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .shortcut("Cmd+,"),
                MenuItem::new(
                    "Log out",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .destructive(true),
            ],
        )
        .open(state.dropdown_open)
        .on_toggle(crate::Msg::Preview(crate::PreviewMsg::DropdownToggle))
        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::DropdownToggle))
        .build(arena, theme),
        ComponentId::ContextMenu => {
            crate::examples::context_menu::build_context_menu_hero_preview(arena, theme, state)
        }
        ComponentId::Popover => {
            crate::examples::popover::build_popover_hero_preview(arena, theme, state)
        }
        ComponentId::HoverCard => {
            let trig = Button::new("@eay-core")
                .variant(ButtonVariant::Ghost)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::HovercardToggle))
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
                    crate::Msg::Preview(crate::PreviewMsg::Menubar(0)),
                    [
                        MenuItem::new(
                            "New Tab",
                            crate::Msg::Preview(crate::PreviewMsg::Menubar(0)),
                        )
                        .shortcut("Cmd+T"),
                        MenuItem::new(
                            "New Window",
                            crate::Msg::Preview(crate::PreviewMsg::Menubar(0)),
                        )
                        .shortcut("Cmd+N"),
                    ],
                ),
                MenubarMenu::new(
                    "Edit",
                    crate::Msg::Preview(crate::PreviewMsg::Menubar(1)),
                    [
                        MenuItem::new("Undo", crate::Msg::Preview(crate::PreviewMsg::Menubar(1)))
                            .shortcut("Cmd+Z"),
                        MenuItem::new("Redo", crate::Msg::Preview(crate::PreviewMsg::Menubar(1)))
                            .shortcut("Shift+Cmd+Z"),
                    ],
                ),
                MenubarMenu::new(
                    "View",
                    crate::Msg::Preview(crate::PreviewMsg::Menubar(2)),
                    [MenuItem::new(
                        "Toggle Sidebar",
                        crate::Msg::Preview(crate::PreviewMsg::Menubar(2)),
                    )
                    .shortcut("Cmd+B")],
                ),
            ],
            state.menubar_active,
        )
        .build(arena, theme),
        ComponentId::NavigationMenu => {
            crate::examples::navigation_menu::build_nav_menu_hero_preview(arena, theme, state)
        }
        ComponentId::AspectRatio => {
            let presets = [
                (
                    "16:9",
                    16.0_f32 / 9.0,
                    bar_w.min(360.0),
                    "Widescreen 16 / 9",
                ),
                ("1:1", 1.0, 220.0, "Square 1 / 1"),
                ("9:16", 9.0 / 16.0, 148.0, "Portrait 9 / 16"),
                ("4:3", 4.0 / 3.0, 300.0, "Classic 4 / 3"),
            ];
            let (tag, ratio, card_w, caption) = presets[state.ar_ratio_idx % presets.len()];
            let btns: Vec<NodeId> = presets
                .iter()
                .enumerate()
                .map(|(idx, (lbl, _, _, _))| {
                    Button::new(*lbl)
                        .variant(if idx == state.ar_ratio_idx {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Ar(crate::ArMsg::Ratio(
                            idx,
                        ))))
                        .build(arena, theme)
                })
                .collect();
            let media = build_aspect_media_card(arena, theme, card_w, ratio, tag, caption, false);
            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([div().row().gap(6.0).children(btns).build(arena), media])
                .build(arena)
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
                crate::Msg::Preview(crate::PreviewMsg::CollapsibleToggle),
            )
            .body(body)
            .build(arena, theme);
            div().col().w(bar_w).child(coll).build(arena)
        }
        ComponentId::Pagination => Pagination::new(
            state.pagination.current,
            10,
            crate::Msg::Preview(crate::PreviewMsg::PagePrev),
            crate::Msg::Preview(crate::PreviewMsg::PageNext),
            eayui_core::indexed(|i| crate::Msg::Preview(crate::PreviewMsg::Page(i))),
        )
        .build(arena, theme),
        ComponentId::Resizable => {
            crate::examples::resizable::build_resizable_demo(arena, theme, state, stage_w)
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
            let user_footer = UserTile::new("nannndev")
                .subtitle("github.com/Eay-Core/eayui")
                .status(AvatarStatus::Online)
                .compact(state.sidebar_collapsed)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let side = Sidebar::new([
                SidebarGroup::new(
                    "Platform",
                    [
                        SidebarItem::new(
                            "Playground",
                            true,
                            crate::Msg::Preview(crate::PreviewMsg::SidebarExpandChild),
                        )
                        .icon(IconKind::Grid)
                        .expanded(state.sidebar_playground_open)
                        .children([
                            SidebarSubItem::new(
                                "History",
                                state.sidebar_active_sub == 0,
                                crate::Msg::Preview(crate::PreviewMsg::SidebarSub(0)),
                            ),
                            SidebarSubItem::new(
                                "Starred",
                                state.sidebar_active_sub == 1,
                                crate::Msg::Preview(crate::PreviewMsg::SidebarSub(1)),
                            ),
                            SidebarSubItem::new(
                                "Settings",
                                state.sidebar_active_sub == 2,
                                crate::Msg::Preview(crate::PreviewMsg::SidebarSub(2)),
                            ),
                        ]),
                        SidebarItem::new("Models", false, crate::previews::ACT_PREVIEW_SECONDARY)
                            .icon(IconKind::Copy),
                        SidebarItem::new(
                            "Documentation",
                            false,
                            crate::previews::ACT_PREVIEW_SECONDARY,
                        )
                        .icon(IconKind::Search),
                    ],
                ),
                SidebarGroup::new(
                    "Projects",
                    [SidebarItem::new(
                        "Design Engineering",
                        false,
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    )
                    .badge("3")],
                ),
            ])
            .id(3)
            .width(210.0)
            .resizable(true)
            .min_width(176.0)
            .max_width(300.0)
            .collapsed(state.sidebar_collapsed)
            .footer(user_footer)
            .build(arena, theme);

            let crumb = Breadcrumb::new([
                BreadcrumbItem::link(
                    "Playground",
                    crate::Msg::Preview(crate::PreviewMsg::SidebarExpandChild),
                ),
                BreadcrumbItem::current(sub_names[state.sidebar_active_sub % 3]),
            ])
            .build(arena, theme);
            let nav = Navbar::new()
                .height(44.0)
                .on_toggle_sidebar(crate::Msg::Preview(crate::PreviewMsg::SidebarCollapse))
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
