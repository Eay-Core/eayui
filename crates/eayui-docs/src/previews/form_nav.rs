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
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList,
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
    let component = id;
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let _ = (component, stage_w, bar_w);
    let node = match id {
        ComponentId::Button => {
            let icon_sz = match state.size {
                ControlSize::Sm => ButtonSize::IconSm,
                ControlSize::Md => ButtonSize::Icon,
                ControlSize::Lg => ButtonSize::IconLg,
            };
            let make_btn = |arena: &mut UiArena, lbl: &str, v: ButtonVariant, act: ActionId| {
                Button::new(lbl)
                    .variant(v)
                    .size(state.size)
                    .focused(state.control_state.focused)
                    .disabled(state.control_state.disabled)
                    .on_click(act)
                    .build(arena, theme)
            };
            let hero_out = make_btn(arena, "Button", ButtonVariant::Outline, ACT_PREVIEW_PRIMARY);
            let hero_icon = Button::new("")
                .variant(ButtonVariant::Outline)
                .size(icon_sz)
                .leading_icon(IconKind::ArrowRight)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            let b_pri = make_btn(
                arena,
                "Primary",
                ButtonVariant::Primary,
                ACT_PREVIEW_PRIMARY,
            );
            let b_sec = make_btn(
                arena,
                "Secondary",
                ButtonVariant::Secondary,
                ACT_PREVIEW_SECONDARY,
            );
            let b_gh = make_btn(arena, "Ghost", ButtonVariant::Ghost, ACT_PREVIEW_SECONDARY);
            let b_dn = make_btn(
                arena,
                "Destructive",
                ButtonVariant::Danger,
                ACT_PREVIEW_SECONDARY,
            );
            let b_ln = make_btn(arena, "Link", ButtonVariant::Link, ACT_PREVIEW_SECONDARY);
            let top_row = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children([hero_out, hero_icon])
                .build(arena);
            let variants_row = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([b_pri, b_sec, b_gh, b_dn, b_ln])
                .build(arena);
            let counter = text(
                arena,
                format!("Clicks: {}", state.button_clicks),
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .col()
                .items_center()
                .gap(theme.space.md)
                .children([top_row, variants_row, counter])
                .build(arena)
        }
        ComponentId::Checkbox => {
            let state_label = match state.checkbox_state {
                CheckboxState::Unchecked => "Unchecked (click to cycle)",
                CheckboxState::Checked => "Checked (click to cycle)",
                CheckboxState::Indeterminate => "Indeterminate (click to cycle)",
            };
            let cb1 = Checkbox::new(state.checkbox_state)
                .label(state_label)
                .size(state.size)
                .state(state.control_state)
                .on_click(ACT_PREVIEW_CHECKBOX)
                .build(arena, theme);
            let cb2 = Checkbox::new(CheckboxState::Indeterminate)
                .label("Select all workspace crates")
                .size(state.size)
                .state(state.control_state)
                .on_click(ACT_PREVIEW_CHECKBOX)
                .build(arena, theme);
            div()
                .col()
                .gap(theme.space.sm)
                .children([cb1, cb2])
                .build(arena)
        }
        ComponentId::RadioGroup => {
            let vertical = RadioGroup::new(
                [
                    RadioItem::new("Metal (macOS)", ACT_PREVIEW_RADIO_BASE)
                        .description("Native Apple Silicon GPU backend"),
                    RadioItem::new("Vulkan (Linux / Win)", ACT_PREVIEW_RADIO_BASE + 1)
                        .description("Cross-platform low-overhead API"),
                    RadioItem::new("WebGPU / WebGL2", ACT_PREVIEW_RADIO_BASE + 2)
                        .description("Browser WASM canvas target"),
                ],
                Some(state.radio_selected),
            )
            .orientation(RadioOrientation::Vertical)
            .size(state.size)
            .state(state.control_state)
            .build(arena, theme);
            div().col().gap(theme.space.md).child(vertical).build(arena)
        }
        ComponentId::Select => {
            let sel = Select::new(
                [
                    SelectOption::new("Monochrome Dark", ACT_PREVIEW_SELECT_OPT_BASE)
                        .detail("Default"),
                    SelectOption::new("Alabaster Light", ACT_PREVIEW_SELECT_OPT_BASE + 1)
                        .detail("WCAG AA"),
                    SelectOption::new("Cobalt Accent", ACT_PREVIEW_SELECT_OPT_BASE + 2)
                        .detail("Brand"),
                ],
                state.select_selected,
            )
            .label("Theme Preset")
            .placeholder("Choose a preset...")
            .open(state.select_open)
            .size(state.size)
            .state(state.control_state)
            .on_toggle(ACT_PREVIEW_SELECT_TOGGLE)
            .on_dismiss(ACT_PREVIEW_SELECT_DISMISS)
            .build(arena, theme);
            div().col().gap(theme.space.sm).child(sel).build(arena)
        }
        ComponentId::Slider => {
            let s1 = Slider::new(state.slider_value, 0.0, 100.0)
                .step(5.0)
                .width(bar_w)
                .label("Render Scale (%) — drag or click track")
                .size(state.size)
                .state(state.control_state)
                .on_change(ACT_PREVIEW_SLIDER_STEP)
                .build(arena, theme);
            let s2 = Slider::new(state.slider_opacity, 0.0, 1.0)
                .step(0.05)
                .width(bar_w)
                .label("Surface Opacity — drag or click track")
                .size(state.size)
                .state(state.control_state)
                .on_change(ACT_PREVIEW_SLIDER_OPACITY)
                .build(arena, theme);
            div()
                .col()
                .gap(theme.space.md)
                .children([s1, s2])
                .build(arena)
        }
        ComponentId::Stepper => {
            let st = Stepper::new(state.stepper_value, 0, 10)
                .label("Worker Threads (0..10)")
                .size(state.size)
                .state(state.control_state)
                .on_decrement(ACT_PREVIEW_STEPPER_DEC)
                .on_increment(ACT_PREVIEW_STEPPER_INC)
                .build(arena, theme);
            div().row().child(st).build(arena)
        }
        ComponentId::Switch => {
            let sw = Switch::new(
                if state.switch_on {
                    "GPU vsync enabled"
                } else {
                    "GPU vsync disabled"
                },
                state.switch_on,
            )
            .size(state.size)
            .focused(state.control_state.focused)
            .disabled(state.control_state.disabled)
            .on_click(ACT_PREVIEW_SWITCH)
            .build(arena, theme);
            div().row().child(sw).build(arena)
        }
        ComponentId::TextArea => TextArea::new(&state.textarea_value)
            .label("Release Notes")
            .placeholder("Write release notes...")
            .hint(if state.input_invalid {
                "Release notes cannot be empty"
            } else {
                "Click to focus and type multi-line text"
            })
            .min_rows(4)
            .size(state.size)
            .state(state.control_state)
            .invalid(state.input_invalid)
            .on_click(ACT_PREVIEW_TEXTAREA)
            .build(arena, theme),
        ComponentId::TextInput => TextInput::new(&state.input_value)
            .placeholder("Type a crate name...")
            .label("Workspace Crate")
            .hint(if state.input_invalid {
                "Crate name cannot be empty"
            } else {
                "Click input and type on your keyboard"
            })
            .size(state.size)
            .focused(state.control_state.focused)
            .disabled(state.control_state.disabled)
            .invalid(state.input_invalid)
            .on_click(ACT_PREVIEW_INPUT)
            .build(arena, theme),
        ComponentId::Accordion => {
            let b0 = text(
                arena,
                "Yes. Every control enforces WCAG AA contrast ratios and 2px keyboard focus rings.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let b1 = text(
                arena,
                "Yes. Styled with monochrome zinc tokens and per-instance *Style overrides.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let b2 = text(
                arena,
                "Yes. GPU-instanced SDF rendering with cubic ease-out hover transitions at 120 FPS.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let acc = Accordion::new([
                AccordionItem::new(
                    "Is it accessible?",
                    state.accordion_open[0],
                    ACT_PREVIEW_ACCORDION_BASE,
                )
                .body(b0),
                AccordionItem::new(
                    "Is it styled?",
                    state.accordion_open[1],
                    ACT_PREVIEW_ACCORDION_BASE + 1,
                )
                .body(b1),
                AccordionItem::new(
                    "Is it animated?",
                    state.accordion_open[2],
                    ACT_PREVIEW_ACCORDION_BASE + 2,
                )
                .body(b2),
            ])
            .build(arena, theme);
            div().col().w(stage_w).child(acc).build(arena)
        }
        ComponentId::Breadcrumb => {
            let bc1 = Breadcrumb::new([
                BreadcrumbItem::link("Workspace", ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::link("Crates", ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::link("eayui-components", ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::current("navigation.rs"),
            ])
            .build(arena, theme);
            let bc2 = Breadcrumb::new([
                BreadcrumbItem::link("Docs", ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::link("Components", ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::current("Breadcrumb"),
            ])
            .separator(">")
            .build(arena, theme);
            div()
                .col()
                .gap(theme.space.md)
                .children([bc1, bc2])
                .build(arena)
        }
        ComponentId::Separator => {
            let top = text(
                arena,
                "Section A — Monochrome surface",
                theme.colors.text,
                theme.type_scale.body,
            );
            let h_sep = Separator::horizontal().margin(4.0).build(arena, theme);
            let left = text(
                arena,
                "Docs",
                theme.colors.text_secondary,
                theme.type_scale.small,
            );
            let v_sep = Separator::vertical().length(16.0).build(arena, theme);
            let mid = text(
                arena,
                "Components",
                theme.colors.text_secondary,
                theme.type_scale.small,
            );
            let v_sep2 = Separator::vertical().length(16.0).build(arena, theme);
            let right = text(
                arena,
                "Themes",
                theme.colors.text_secondary,
                theme.type_scale.small,
            );
            let row = div()
                .row()
                .gap(theme.space.sm)
                .children([left, v_sep, mid, v_sep2, right])
                .build(arena);
            div()
                .col()
                .gap(theme.space.sm)
                .children([top, h_sep, row])
                .build(arena)
        }
        ComponentId::Tabs => Tabs::new(
            [
                ("Overview", ACT_PREVIEW_TABS_BASE),
                ("Tokens", ACT_PREVIEW_TABS_BASE + 1),
                ("Layout", ACT_PREVIEW_TABS_BASE + 2),
                ("Shaders", ACT_PREVIEW_TABS_BASE + 3),
            ],
            state.active_tab,
        )
        .size(state.size)
        .build(arena, theme),
        ComponentId::AlertBanner => {
            let a1 = AlertBanner::new(
                "Build Healthy",
                "Workspace compiled cleanly for both native Metal/Vulkan and wasm32-unknown-unknown.",
            )
            .tone(BadgeTone::Success)
            .build(arena, theme);
            let a2 = AlertBanner::new(
                "WebGL2 Fallback",
                "WebGL2 backend active when WebGPU adapter is unavailable.",
            )
            .tone(BadgeTone::Warning)
            .build(arena, theme);
            div()
                .col()
                .gap(theme.space.sm)
                .children([a1, a2])
                .build(arena)
        }
        ComponentId::CommandPalette => {
            let btn = Button::new("Open CommandPalette (Cmd+K)")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_PALETTE)
                .build(arena, theme);
            let note = text(
                arena,
                "Press Cmd+K / F1 anywhere in eayui-docs to search all 28 components.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .row()
                .gap(theme.space.md)
                .children([btn, note])
                .build(arena)
        }
        ComponentId::Modal => {
            let edit_btn = Button::new("Edit Profile")
                .variant(ButtonVariant::Outline)
                .on_click(ACT_PREVIEW_DIALOG_PRESET_BASE)
                .build(arena, theme);
            let modal_btn = Button::new("Open Release Modal")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_MODAL)
                .build(arena, theme);
            let row = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([edit_btn, modal_btn])
                .build(arena);
            let note = text(
                arena,
                "Smooth GPU spring open & close animations with scrim dismissal, Esc support, and shadcn/Base UI variants below.",
                theme.colors.text_muted,
                theme.type_scale.caption,
            );
            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([row, note])
                .build(arena)
        }
        ComponentId::SplitDrawer => {
            let btn = Button::new("Open SplitDrawer")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_DRAWER)
                .build(arena, theme);
            let note = text(
                arena,
                "Opens a z-layered right slide-over panel with dismissal scrim.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .row()
                .gap(theme.space.md)
                .children([btn, note])
                .build(arena)
        }
        ComponentId::Toast => {
            let mut items = Vec::new();
            if state.toast_visible {
                items.push(
                    Toast::new("Deployment Ready", "eayui-docs WASM bundle built in 1.8s.")
                        .tone(ToastTone::Success)
                        .on_dismiss(ACT_PREVIEW_TOAST_TOGGLE)
                        .build(arena, theme),
                );
            } else {
                items.push(
                    Button::new("Restore Dismissed Toast")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_TOAST_TOGGLE)
                        .build(arena, theme),
                );
            }
            items.push(
                Toast::new("Info", "Monochrome theme preset active.")
                    .tone(ToastTone::Info)
                    .build(arena, theme),
            );
            items.push(
                Toast::new("Warning", "Frame budget exceeded 8ms during shader warmup.")
                    .tone(ToastTone::Warning)
                    .build(arena, theme),
            );
            items.push(
                Toast::new("Error", "Could not connect to remote telemetry endpoint.")
                    .tone(ToastTone::Danger)
                    .build(arena, theme),
            );
            div().col().gap(theme.space.sm).children(items).build(arena)
        }
        ComponentId::Tooltip => {
            let provider = TooltipProvider::new()
                .delay_duration(120)
                .side_offset(8.0)
                .arrow(state.tooltip_arrow);

            let trigger = Button::new("Hover")
                .variant(ButtonVariant::Outline)
                .on_click(ACT_PREVIEW_TOOLTIP_HOVER_DEMO)
                .build(arena, theme);

            let tip = Tooltip::from_content(
                TooltipContent::new("Add to library")
                    .side(state.tooltip_side)
                    .arrow(state.tooltip_arrow),
                trigger,
            )
            .provider(provider)
            .hover_action(ACT_PREVIEW_TOOLTIP_HOVER_DEMO)
            .visible(state.tooltip_pinned)
            .build(arena, theme);

            let stage = div()
                .row()
                .items_center()
                .justify_center()
                .py(36.0)
                .px(48.0)
                .child(tip)
                .build(arena);

            let sides = [
                ("Top", TooltipPlacement::Top, 0 as ActionId),
                ("Right", TooltipPlacement::Right, 1 as ActionId),
                ("Bottom", TooltipPlacement::Bottom, 2 as ActionId),
                ("Left", TooltipPlacement::Left, 3 as ActionId),
            ];
            let mut side_btns = Vec::with_capacity(4);
            for (lbl, placement, offset) in sides {
                let active = state.tooltip_side == placement;
                side_btns.push(
                    Button::new(lbl)
                        .variant(if active {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_TOOLTIP_SIDE_BASE + offset)
                        .build(arena, theme),
                );
            }

            let arrow_btn = Button::new(if state.tooltip_arrow {
                "Arrow: On"
            } else {
                "Arrow: Off"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TOOLTIP_ARROW_TOGGLE)
            .build(arena, theme);

            let pin_btn = Button::new(if state.tooltip_pinned {
                "Pinned: On"
            } else {
                "Hover Only"
            })
            .variant(if state.tooltip_pinned {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TOOLTIP_PIN_TOGGLE)
            .build(arena, theme);

            let controls = div()
                .row()
                .items_center()
                .justify_center()
                .gap(theme.space.xs)
                .children(side_btns)
                .child(arrow_btn)
                .child(pin_btn)
                .build(arena);

            let hint = text(
                arena,
                "Hover over the button to see the GPU spring-animated tooltip glide smoothly with zero layout shift.",
                theme.colors.text_muted,
                theme.type_scale.caption,
            );

            div()
                .col()
                .items_center()
                .gap(theme.space.md)
                .children([stage, controls, hint])
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
