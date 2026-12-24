#![allow(unused_imports)]
use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, Animate, AnimateGroup, AnimatePreset, AppShell,
    AspectRatio, Attachment, Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Breadcrumb,
    BreadcrumbItem, Button, ButtonGroup, ButtonSize, ButtonVariant, Calendar, Card, Carousel,
    CarouselItem, Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChatMarker,
    ChatMessage, ChatRole, Checkbox, CheckboxState, ChipItem, Chips, CodeBlock, Collapsible,
    ColorPicker, ColorSwatch, ColumnAlign, Combobox, ComboboxOption, ContextMenu, ControlSize,
    ControlState, DataTable, DatePicker, DialogSize, DialogTone, Drawer, DropdownMenu, Dropzone,
    Empty, FormField, HoverCard, Icon, IconKind, InputGroup, InputOtp, InputPrompt,
    InteractiveTabItem, InteractiveTabs, Kbd, Label, LayoutGrid, MenuItem, Menubar, MenubarMenu,
    Meter, MeterTone, MultiSelect, MultiSelectOption, NavMenuItem, Navbar, NavigationMenu,
    Pagination, Popover, ProgressBar, RadioGroup, RadioItem, RadioOrientation, Rating, Resizable,
    ScrollArea, Select, SelectOption, Separator, SheetSide, Sidebar, SidebarGroup, SidebarItem,
    SidebarSubItem, Skeleton, Slider, Sonner, SonnerItem, SortDirection, Spinner, StatTile, Status,
    StatusKind, StepItem, StepStatus, Stepper, Steps, StepsOrientation, Switch, TabVariant, Table,
    TableColumn, TableRow, Tabs, TextArea, TextInput, Timeline, TimelineItem, TimelineStatus,
    Toast, ToastTone, Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip,
    TooltipContent, TooltipPlacement, TooltipProvider, TreeNode, TreeView, TreemapCanvas,
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList, ui,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_bold, text_medium,
    text_semibold,
};

use super::actions::*;
use super::state::PreviewState;

pub(super) fn build_form_nav_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let node = match id {
        ComponentId::Button => super::form_nav_button::button_matrix(arena, theme, state),
        ComponentId::Checkbox => {
            crate::examples::checkbox::build_checkbox_hero_preview(arena, theme, state)
        }
        ComponentId::RadioGroup => ui!(arena, theme =>
            Column(
                gap: theme.space.md,
                child: RadioGroup(
                    [
                        RadioItem::new(
                            "Metal (macOS)",
                            eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::Radio(0),
                            )),
                        )
                        .description("Native Apple Silicon GPU backend"),
                        RadioItem::new(
                            "Vulkan (Linux / Win)",
                            eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::Radio(1),
                            )),
                        )
                        .description("Cross-platform low-overhead API"),
                        RadioItem::new(
                            "WebGPU / WebGL2",
                            eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::Radio(2),
                            )),
                        )
                        .description("Browser WASM canvas target"),
                    ],
                    Some(state.radio_selected),
                    orientation: RadioOrientation::Vertical,
                    size: state.size,
                    state: state.control_state,
                ),
            )
        ),
        ComponentId::Select => ui!(arena, theme =>
            Column(
                gap: theme.space.sm,
                child: Select(
                    [
                        SelectOption::new(
                            "Monochrome Dark",
                            eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::SelectOpt(0),
                            )),
                        )
                        .detail("Default"),
                        SelectOption::new(
                            "Alabaster Light",
                            eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::SelectOpt(1),
                            )),
                        )
                        .detail("WCAG AA"),
                        SelectOption::new(
                            "Cobalt Accent",
                            eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::SelectOpt(2),
                            )),
                        )
                        .detail("Brand"),
                    ],
                    state.select_selected,
                    label: "Theme Preset",
                    placeholder: "Choose a preset...",
                    open: state.select_open,
                    size: state.size,
                    state: state.control_state,
                    on_toggle: eayui_core::Action::from(crate::Msg::Preview(
                        crate::PreviewMsg::SelectToggle,
                    )),
                    on_dismiss: eayui_core::Action::from(crate::Msg::Preview(
                        crate::PreviewMsg::SelectDismiss,
                    )),
                ),
            )
        ),
        ComponentId::Slider => ui!(arena, theme =>
            Column(
                gap: theme.space.md,
                children: [
                    Slider(
                        state.slider_value,
                        0.0,
                        100.0,
                        step: 5.0,
                        width: bar_w,
                        label: "Render Scale (%) — drag or click track",
                        size: state.size,
                        state: state.control_state,
                        on_change: eayui_core::Action::from(crate::Msg::Preview(
                            crate::PreviewMsg::SliderStep,
                        )),
                    ),
                    Slider(
                        state.slider_opacity,
                        0.0,
                        1.0,
                        step: 0.05,
                        width: bar_w,
                        label: "Surface Opacity — drag or click track",
                        size: state.size,
                        state: state.control_state,
                        on_change: eayui_core::Action::from(crate::Msg::Preview(
                            crate::PreviewMsg::SliderOpacity,
                        )),
                    ),
                ],
            )
        ),
        ComponentId::Stepper => ui!(arena, theme =>
            Row(
                child: Stepper(
                    state.stepper_value,
                    0,
                    10,
                    label: "Worker Threads (0..10)",
                    size: state.size,
                    state: state.control_state,
                    on_decrement: eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::StepperDec)),
                    on_increment: eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::StepperInc)),
                ),
            )
        ),
        ComponentId::Switch => {
            crate::examples::switch::build_switch_hero_preview(arena, theme, state)
        }
        ComponentId::TextArea => ui!(arena, theme =>
            TextArea(
                &state.textarea_value,
                label: "Release Notes",
                placeholder: "Write release notes...",
                hint: if state.input_invalid {
                    "Release notes cannot be empty"
                } else {
                    "Click, drag to select, Shift+arrows, Cmd+A / C / X / V"
                },
                min_rows: 4,
                size: state.size,
                state: state.control_state,
                invalid: state.input_invalid,
            )
        ),
        ComponentId::TextInput => ui!(arena, theme =>
            TextInput(
                &state.input_value,
                placeholder: "Type a crate name...",
                label: "Workspace Crate",
                hint: if state.input_invalid {
                    "Crate name cannot be empty"
                } else {
                    "Click, drag or double-click to select, then type to replace"
                },
                size: state.size,
                focused: state.control_state.focused,
                disabled: state.control_state.disabled,
                invalid: state.input_invalid,
            )
        ),
        ComponentId::Accordion => {
            let b0 = ui!(arena, theme =>
                Text(
                    "Yes. Every control enforces WCAG AA contrast ratios and 2px keyboard focus rings.",
                    color: theme.colors.text_muted,
                    size: theme.type_scale.small,
                )
            );
            let b1 = ui!(arena, theme =>
                Text(
                    "Yes. Styled with monochrome zinc tokens and per-instance *Style overrides.",
                    color: theme.colors.text_muted,
                    size: theme.type_scale.small,
                )
            );
            let b2 = ui!(arena, theme =>
                Text(
                    "Yes. GPU-instanced SDF rendering with cubic ease-out hover transitions at 120 FPS.",
                    color: theme.colors.text_muted,
                    size: theme.type_scale.small,
                )
            );
            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    child: Accordion(
                        [
                            AccordionItem::new(
                                "Is it accessible?",
                                state.accordion_open[0],
                                eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::Accordion(0),
                                )),
                            )
                            .body(b0),
                            AccordionItem::new(
                                "Is it styled?",
                                state.accordion_open[1],
                                eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::Accordion(1),
                                )),
                            )
                            .body(b1),
                            AccordionItem::new(
                                "Is it animated?",
                                state.accordion_open[2],
                                eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::Accordion(2),
                                )),
                            )
                            .body(b2),
                        ],
                    ),
                )
            )
        }
        ComponentId::Breadcrumb => ui!(arena, theme =>
            Column(
                gap: theme.space.md,
                children: [
                    Breadcrumb(
                        [
                            BreadcrumbItem::link(
                                "Workspace",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::link("Crates", crate::previews::ACT_PREVIEW_SECONDARY),
                            BreadcrumbItem::link(
                                "eayui-components",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::current("navigation.rs"),
                        ],
                    ),
                    Breadcrumb(
                        [
                            BreadcrumbItem::link("Docs", crate::previews::ACT_PREVIEW_SECONDARY),
                            BreadcrumbItem::link(
                                "Components",
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            BreadcrumbItem::current("Breadcrumb"),
                        ],
                        separator: ">",
                    ),
                ],
            )
        ),
        ComponentId::Separator => ui!(arena, theme =>
            Column(
                gap: theme.space.sm,
                children: [
                    Text(
                        "Section A — Monochrome surface",
                        color: theme.colors.text,
                        size: theme.type_scale.body,
                    ),
                    Separator::horizontal().margin(4.0),
                    Row(
                        gap: theme.space.sm,
                        children: [
                            Text(
                                "Docs",
                                color: theme.colors.text_secondary,
                                size: theme.type_scale.small,
                            ),
                            Separator::vertical().length(16.0),
                            Text(
                                "Components",
                                color: theme.colors.text_secondary,
                                size: theme.type_scale.small,
                            ),
                            Separator::vertical().length(16.0),
                            Text(
                                "Themes",
                                color: theme.colors.text_secondary,
                                size: theme.type_scale.small,
                            ),
                        ],
                    ),
                ],
            )
        ),
        ComponentId::Tabs => crate::examples::tabs::build_tabs_hero_preview(arena, theme, state),
        ComponentId::AlertBanner => ui!(arena, theme =>
            Column(
                gap: theme.space.sm,
                children: [
                    AlertBanner(
                        "Build Healthy",
                        "Workspace compiled cleanly for both native Metal/Vulkan and wasm32-unknown-unknown.",
                        tone: BadgeTone::Success,
                    ),
                    AlertBanner(
                        "WebGL2 Fallback",
                        "WebGL2 backend active when WebGPU adapter is unavailable.",
                        tone: BadgeTone::Warning,
                    ),
                ],
            )
        ),
        ComponentId::CommandPalette => ui!(arena, theme =>
            Row(
                gap: theme.space.md,
                children: [
                    Button(
                        "Open CommandPalette (Cmd+K)",
                        variant: ButtonVariant::Primary,
                        on_click: eayui_core::Action::from(crate::Msg::Preview(
                            crate::PreviewMsg::OpenPalette,
                        )),
                    ),
                    Text(
                        "Press Cmd+K / F1 anywhere in eayui-docs to search all 28 components.",
                        color: theme.colors.text_muted,
                        size: theme.type_scale.small,
                    ),
                ],
            )
        ),
        ComponentId::Modal => ui!(arena, theme =>
            Column(
                items_center,
                gap: theme.space.sm,
                children: [
                    Row(
                        items_center,
                        gap: theme.space.sm,
                        children: [
                            Button(
                                "Edit Profile",
                                variant: ButtonVariant::Outline,
                                on_click: eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::DialogPreset(0),
                                )),
                            ),
                            Button(
                                "Open Release Modal",
                                variant: ButtonVariant::Primary,
                                on_click: eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::OpenModal,
                                )),
                            ),
                        ],
                    ),
                    Text(
                        "Smooth GPU spring open & close animations with scrim dismissal, Esc support, and interactive dialog variants below.",
                        color: theme.colors.text_muted,
                        size: theme.type_scale.caption,
                    ),
                ],
            )
        ),
        ComponentId::SplitDrawer => ui!(arena, theme =>
            Row(
                gap: theme.space.md,
                children: [
                    Button(
                        "Open SplitDrawer",
                        variant: ButtonVariant::Primary,
                        on_click: eayui_core::Action::from(crate::Msg::Preview(
                            crate::PreviewMsg::OpenDrawer,
                        )),
                    ),
                    Text(
                        "Opens a z-layered right slide-over panel with dismissal scrim.",
                        color: theme.colors.text_muted,
                        size: theme.type_scale.small,
                    ),
                ],
            )
        ),
        ComponentId::Toast => ui!(arena, theme =>
            Column(
                gap: theme.space.sm,
                children: [
                    if state.toast_visible {
                        Toast(
                            "Deployment Ready",
                            "eayui-docs WASM bundle built in 1.8s.",
                            tone: ToastTone::Success,
                            on_dismiss: eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::ToastToggle,
                            )),
                        )
                    } else {
                        Button(
                            "Restore Dismissed Toast",
                            variant: ButtonVariant::Secondary,
                            size: ControlSize::Sm,
                            on_click: eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::ToastToggle,
                            )),
                        )
                    }
                    Toast("Info", "Monochrome theme preset active.", tone: ToastTone::Info),
                    Toast(
                        "Warning",
                        "Frame budget exceeded 8ms during shader warmup.",
                        tone: ToastTone::Warning,
                    ),
                    Toast(
                        "Error",
                        "Could not connect to remote telemetry endpoint.",
                        tone: ToastTone::Danger,
                    ),
                ],
            )
        ),
        ComponentId::Tooltip => {
            let provider = TooltipProvider::new()
                .delay_duration(120)
                .side_offset(8.0)
                .arrow(state.tooltip_arrow);

            let trigger = ui!(arena, theme =>
                Button(
                    "Hover",
                    variant: ButtonVariant::Outline,
                    on_click: eayui_core::Action::from(crate::Msg::Preview(
                        crate::PreviewMsg::TooltipHoverDemo,
                    )),
                )
            );

            let sides = [
                ("Top", TooltipPlacement::Top, 0 as ActionId),
                ("Right", TooltipPlacement::Right, 1 as ActionId),
                ("Bottom", TooltipPlacement::Bottom, 2 as ActionId),
                ("Left", TooltipPlacement::Left, 3 as ActionId),
            ];

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.md,
                    children: [
                        Row(
                            items_center,
                            justify_center,
                            py: 36.0,
                            px: 48.0,
                            child: Tooltip::from_content(
                                TooltipContent::new("Add to library")
                                    .side(state.tooltip_side)
                                    .arrow(state.tooltip_arrow),
                                trigger,
                            )
                            .provider(provider)
                            .hover_action(eayui_core::Action::from(crate::Msg::Preview(
                                crate::PreviewMsg::TooltipHoverDemo,
                            )))
                            .visible(state.tooltip_pinned),
                        ),
                        Row(
                            items_center,
                            justify_center,
                            gap: theme.space.xs,
                            children: [
                                for (lbl, placement, offset) in sides {
                                    let active = state.tooltip_side == placement;
                                    Button(
                                        lbl,
                                        variant: if active {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::TooltipSide(
                                            offset as usize,
                                        )),
                                    )
                                }
                                Button(
                                    if state.tooltip_arrow { "Arrow: On" } else { "Arrow: Off" },
                                    variant: ButtonVariant::Secondary,
                                    size: ControlSize::Sm,
                                    on_click: eayui_core::Action::from(crate::Msg::Preview(
                                        crate::PreviewMsg::TooltipArrowToggle,
                                    )),
                                ),
                                Button(
                                    if state.tooltip_pinned { "Pinned: On" } else { "Hover Only" },
                                    variant: if state.tooltip_pinned {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    },
                                    size: ControlSize::Sm,
                                    on_click: eayui_core::Action::from(crate::Msg::Preview(
                                        crate::PreviewMsg::TooltipPinToggle,
                                    )),
                                ),
                            ],
                        ),
                        Text(
                            "Hover over the button to see the GPU spring-animated tooltip glide smoothly with zero layout shift.",
                            color: theme.colors.text_muted,
                            size: theme.type_scale.caption,
                        ),
                    ],
                )
            )
        }
        _ => return None,
    };
    Some(node)
}
