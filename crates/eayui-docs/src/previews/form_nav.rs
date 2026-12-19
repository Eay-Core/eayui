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
        ComponentId::Button => super::form_nav_button::button_matrix(arena, theme, state),
        ComponentId::Checkbox => {
            crate::examples::checkbox::build_checkbox_hero_preview(arena, theme, state)
        }
        ComponentId::RadioGroup => {
            let vertical = RadioGroup::new(
                [
                    RadioItem::new(
                        "Metal (macOS)",
                        eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Radio(0))),
                    )
                    .description("Native Apple Silicon GPU backend"),
                    RadioItem::new(
                        "Vulkan (Linux / Win)",
                        eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Radio(1))),
                    )
                    .description("Cross-platform low-overhead API"),
                    RadioItem::new(
                        "WebGPU / WebGL2",
                        eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Radio(2))),
                    )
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
            )
            .label("Theme Preset")
            .placeholder("Choose a preset...")
            .open(state.select_open)
            .size(state.size)
            .state(state.control_state)
            .on_toggle(eayui_core::Action::from(crate::Msg::Preview(
                crate::PreviewMsg::SelectToggle,
            )))
            .on_dismiss(eayui_core::Action::from(crate::Msg::Preview(
                crate::PreviewMsg::SelectDismiss,
            )))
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
                .on_change(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::SliderStep,
                )))
                .build(arena, theme);
            let s2 = Slider::new(state.slider_opacity, 0.0, 1.0)
                .step(0.05)
                .width(bar_w)
                .label("Surface Opacity — drag or click track")
                .size(state.size)
                .state(state.control_state)
                .on_change(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::SliderOpacity,
                )))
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
                .on_decrement(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::StepperDec,
                )))
                .on_increment(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::StepperInc,
                )))
                .build(arena, theme);
            div().row().child(st).build(arena)
        }
        ComponentId::Switch => {
            crate::examples::switch::build_switch_hero_preview(arena, theme, state)
        }
        ComponentId::TextArea => TextArea::new(&state.textarea_value)
            .label("Release Notes")
            .placeholder("Write release notes...")
            .hint(if state.input_invalid {
                "Release notes cannot be empty"
            } else {
                "Click, drag to select, Shift+arrows, Cmd+A / C / X / V"
            })
            .min_rows(4)
            .size(state.size)
            .state(state.control_state)
            .invalid(state.input_invalid)
            .build(arena, theme),
        ComponentId::TextInput => TextInput::new(&state.input_value)
            .placeholder("Type a crate name...")
            .label("Workspace Crate")
            .hint(if state.input_invalid {
                "Crate name cannot be empty"
            } else {
                "Click, drag or double-click to select, then type to replace"
            })
            .size(state.size)
            .focused(state.control_state.focused)
            .disabled(state.control_state.disabled)
            .invalid(state.input_invalid)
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
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Accordion(0))),
                )
                .body(b0),
                AccordionItem::new(
                    "Is it styled?",
                    state.accordion_open[1],
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Accordion(1))),
                )
                .body(b1),
                AccordionItem::new(
                    "Is it animated?",
                    state.accordion_open[2],
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Accordion(2))),
                )
                .body(b2),
            ])
            .build(arena, theme);
            div().col().w(stage_w).child(acc).build(arena)
        }
        ComponentId::Breadcrumb => {
            let bc1 = Breadcrumb::new([
                BreadcrumbItem::link("Workspace", crate::previews::ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::link("Crates", crate::previews::ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::link("eayui-components", crate::previews::ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::current("navigation.rs"),
            ])
            .build(arena, theme);
            let bc2 = Breadcrumb::new([
                BreadcrumbItem::link("Docs", crate::previews::ACT_PREVIEW_SECONDARY),
                BreadcrumbItem::link("Components", crate::previews::ACT_PREVIEW_SECONDARY),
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
        ComponentId::Tabs => crate::examples::tabs::build_tabs_hero_preview(arena, theme, state),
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
                .on_click(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::OpenPalette,
                )))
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
                .on_click(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::DialogPreset(0),
                )))
                .build(arena, theme);
            let modal_btn = Button::new("Open Release Modal")
                .variant(ButtonVariant::Primary)
                .on_click(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::OpenModal,
                )))
                .build(arena, theme);
            let row = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([edit_btn, modal_btn])
                .build(arena);
            let note = text(
                arena,
                "Smooth GPU spring open & close animations with scrim dismissal, Esc support, and interactive dialog variants below.",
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
                .on_click(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::OpenDrawer,
                )))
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
                        .on_dismiss(eayui_core::Action::from(crate::Msg::Preview(
                            crate::PreviewMsg::ToastToggle,
                        )))
                        .build(arena, theme),
                );
            } else {
                items.push(
                    Button::new("Restore Dismissed Toast")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Sm)
                        .on_click(eayui_core::Action::from(crate::Msg::Preview(
                            crate::PreviewMsg::ToastToggle,
                        )))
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
                .on_click(eayui_core::Action::from(crate::Msg::Preview(
                    crate::PreviewMsg::TooltipHoverDemo,
                )))
                .build(arena, theme);

            let tip = Tooltip::from_content(
                TooltipContent::new("Add to library")
                    .side(state.tooltip_side)
                    .arrow(state.tooltip_arrow),
                trigger,
            )
            .provider(provider)
            .hover_action(eayui_core::Action::from(crate::Msg::Preview(
                crate::PreviewMsg::TooltipHoverDemo,
            )))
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
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::TooltipSide(
                            offset as usize,
                        )))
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
            .on_click(eayui_core::Action::from(crate::Msg::Preview(
                crate::PreviewMsg::TooltipArrowToggle,
            )))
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
            .on_click(eayui_core::Action::from(crate::Msg::Preview(
                crate::PreviewMsg::TooltipPinToggle,
            )))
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
