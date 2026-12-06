//! Live interactive preview builders for all 49 `eayui-components` doc pages.

use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, AspectRatio, Avatar, AvatarShape, AvatarStatus, Badge,
    BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Calendar, Card, Carousel, Chart,
    ChartKind, ChartPoint, Checkbox, CheckboxState, Collapsible, ColumnAlign, Combobox,
    ComboboxOption, ContextMenu, ControlSize, ControlState, DataTable, DatePicker, DropdownMenu,
    FormField, HoverCard, InputOtp, Label, MenuItem, Menubar, MenubarMenu, NavMenuItem,
    NavigationMenu, Pagination, Popover, ProgressBar, RadioGroup, RadioItem, RadioOrientation,
    Resizable, ScrollArea, Select, SelectOption, Separator, Sidebar, SidebarGroup, SidebarItem,
    Skeleton, Slider, StatTile, Stepper, Switch, TableColumn, TableRow, Tabs, TextArea, TextInput,
    Toast, ToastTone, Tooltip, TooltipPlacement, TreemapCanvas, TreemapItem, TreemapTone,
    VirtualList,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, ScrollId, UiArena, div, text, text_bold, text_semibold,
};

/// Primary button preview click action.
pub const ACT_PREVIEW_PRIMARY: ActionId = 400;
/// Secondary/Ghost/Danger button preview click action.
pub const ACT_PREVIEW_SECONDARY: ActionId = 401;
/// Switch preview toggle action.
pub const ACT_PREVIEW_SWITCH: ActionId = 402;
/// Base action ID for Tabs preview (`ACT_PREVIEW_TABS_BASE + index`).
pub const ACT_PREVIEW_TABS_BASE: ActionId = 410;
/// TextInput preview focus action.
pub const ACT_PREVIEW_INPUT: ActionId = 420;
/// SplitDrawer preview open action.
pub const ACT_PREVIEW_OPEN_DRAWER: ActionId = 430;
/// CommandPalette preview open action.
pub const ACT_PREVIEW_OPEN_PALETTE: ActionId = 431;
/// Base action ID for TreemapCanvas cells.
pub const ACT_PREVIEW_TREEMAP_BASE: ActionId = 440;

/// Checkbox cycle action (`Unchecked -> Checked -> Indeterminate`).
pub const ACT_PREVIEW_CHECKBOX: ActionId = 450;
/// Base action ID for RadioGroup preview (`ACT_PREVIEW_RADIO_BASE + index`).
pub const ACT_PREVIEW_RADIO_BASE: ActionId = 452;
/// Slider step-cycle action on click.
pub const ACT_PREVIEW_SLIDER_STEP: ActionId = 460;
/// Stepper decrement action.
pub const ACT_PREVIEW_STEPPER_DEC: ActionId = 461;
/// Stepper increment action.
pub const ACT_PREVIEW_STEPPER_INC: ActionId = 462;
/// TextArea focus toggle action.
pub const ACT_PREVIEW_TEXTAREA: ActionId = 463;
/// Select open/close toggle action.
pub const ACT_PREVIEW_SELECT_TOGGLE: ActionId = 464;
/// Select scrim dismiss action.
pub const ACT_PREVIEW_SELECT_DISMISS: ActionId = 465;
/// Base action ID for Select options (`ACT_PREVIEW_SELECT_OPT_BASE + index`).
pub const ACT_PREVIEW_SELECT_OPT_BASE: ActionId = 466;
/// Base action ID for Accordion sections (`ACT_PREVIEW_ACCORDION_BASE + index`).
pub const ACT_PREVIEW_ACCORDION_BASE: ActionId = 472;
/// Modal preview open action.
pub const ACT_PREVIEW_OPEN_MODAL: ActionId = 476;
/// Toast dismiss/reset toggle action.
pub const ACT_PREVIEW_TOAST_TOGGLE: ActionId = 477;
/// Tooltip visibility toggle action.
pub const ACT_PREVIEW_TOOLTIP_TOGGLE: ActionId = 478;
/// Base action ID for DataTable row clicks (`ACT_PREVIEW_TABLE_ROW_BASE + index`).
pub const ACT_PREVIEW_TABLE_ROW_BASE: ActionId = 480;

/// Calendar / DatePicker prev month action.
pub const ACT_PREVIEW_CAL_PREV: ActionId = 490;
/// Calendar / DatePicker next month action.
pub const ACT_PREVIEW_CAL_NEXT: ActionId = 491;
/// Base action ID for Calendar day clicks (`ACT_PREVIEW_CAL_DAY_BASE + (day - 1)`).
pub const ACT_PREVIEW_CAL_DAY_BASE: ActionId = 500;
/// DatePicker open toggle action.
pub const ACT_PREVIEW_DATE_TOGGLE: ActionId = 535;
/// Combobox open toggle action.
pub const ACT_PREVIEW_COMBO_TOGGLE: ActionId = 536;
/// Base action ID for Combobox options.
pub const ACT_PREVIEW_COMBO_OPT_BASE: ActionId = 537;
/// AlertDialog preview open action.
pub const ACT_PREVIEW_OPEN_ALERT_DIALOG: ActionId = 542;
/// DropdownMenu toggle action.
pub const ACT_PREVIEW_DROPDOWN_TOGGLE: ActionId = 543;
/// ContextMenu toggle action.
pub const ACT_PREVIEW_CONTEXT_TOGGLE: ActionId = 544;
/// Popover toggle action.
pub const ACT_PREVIEW_POPOVER_TOGGLE: ActionId = 545;
/// HoverCard toggle action.
pub const ACT_PREVIEW_HOVERCARD_TOGGLE: ActionId = 546;
/// Base action ID for Menubar top-level menus.
pub const ACT_PREVIEW_MENUBAR_BASE: ActionId = 547;
/// Base action ID for NavigationMenu links.
pub const ACT_PREVIEW_NAVMENU_BASE: ActionId = 550;
/// Collapsible toggle action.
pub const ACT_PREVIEW_COLLAPSIBLE_TOGGLE: ActionId = 555;
/// Pagination previous action.
pub const ACT_PREVIEW_PAGE_PREV: ActionId = 556;
/// Pagination next action.
pub const ACT_PREVIEW_PAGE_NEXT: ActionId = 557;
/// Base action ID for Pagination page buttons.
pub const ACT_PREVIEW_PAGE_BASE: ActionId = 560;
/// Resizable split handle step action.
pub const ACT_PREVIEW_RESIZABLE_STEP: ActionId = 572;
/// Carousel previous slide action.
pub const ACT_PREVIEW_CAROUSEL_PREV: ActionId = 573;
/// Carousel next slide action.
pub const ACT_PREVIEW_CAROUSEL_NEXT: ActionId = 574;
/// Chart kind toggle (`Bar` / `Sparkline`).
pub const ACT_PREVIEW_CHART_TOGGLE: ActionId = 575;

/// Scroll ID for the `VirtualList` live preview.
pub const SCROLL_PREVIEW_VIRTUAL: ScrollId = 20;
/// Scroll ID for the `ScrollArea` live preview.
pub const SCROLL_PREVIEW_AREA: ScrollId = 21;

/// Interactive state shared by component live previews.
pub struct PreviewState {
    /// Selected `ControlSize` for interactive matrix previews.
    pub size: ControlSize,
    /// Selected `ControlState` for interactive matrix previews.
    pub control_state: ControlState,
    /// Whether `TextInput` / `TextArea` invalid state is active.
    pub input_invalid: bool,
    /// Toggle value for the `Switch` preview.
    pub switch_on: bool,
    /// Active tab index for the `Tabs` preview.
    pub active_tab: usize,
    /// Current string in the `TextInput` preview.
    pub input_value: String,
    /// Current string in the `TextArea` preview.
    pub textarea_value: String,
    /// Click counter for the `Button` preview.
    pub button_clicks: u32,
    /// Selected treemap cell index.
    pub treemap_selected: Option<usize>,
    /// Whether the `SplitDrawer` demo is open.
    pub drawer_open: bool,
    /// Tri-state value for the `Checkbox` preview.
    pub checkbox_state: CheckboxState,
    /// Selected index for the `RadioGroup` preview.
    pub radio_selected: usize,
    /// Current numeric value for the `Slider` preview.
    pub slider_value: f32,
    /// Current integer value for the `Stepper` preview.
    pub stepper_value: i64,
    /// Whether the `Select` dropdown menu is open.
    pub select_open: bool,
    /// Selected option index for the `Select` preview.
    pub select_selected: Option<usize>,
    /// Expanded flags for the 3 `Accordion` preview sections.
    pub accordion_open: [bool; 3],
    /// Whether the `Modal` demo is open.
    pub modal_open: bool,
    /// Whether the dismissible `Toast` preview is visible.
    pub toast_visible: bool,
    /// Whether the `Tooltip` preview bubble is visible.
    pub tooltip_visible: bool,
    /// Last clicked row in the `DataTable` preview.
    pub table_selected_row: Option<usize>,
    /// Displayed month (`1..=12`) for `Calendar` / `DatePicker`.
    pub calendar_month: u32,
    /// Selected day (`1..=31`) for `Calendar` / `DatePicker`.
    pub calendar_day: Option<u32>,
    /// Whether `DatePicker` popover is open.
    pub date_picker_open: bool,
    /// Whether `Combobox` menu is open.
    pub combobox_open: bool,
    /// Selected index for `Combobox`.
    pub combobox_selected: Option<usize>,
    /// Whether `AlertDialog` overlay is open.
    pub alert_dialog_open: bool,
    /// Whether `DropdownMenu` is open.
    pub dropdown_open: bool,
    /// Whether `ContextMenu` is open.
    pub context_open: bool,
    /// Whether `Popover` is open.
    pub popover_open: bool,
    /// Whether `HoverCard` is visible.
    pub hover_card_open: bool,
    /// Active menu index for `Menubar`.
    pub menubar_active: Option<usize>,
    /// Active item index for `NavigationMenu`.
    pub nav_menu_active: usize,
    /// Whether `Collapsible` is expanded.
    pub collapsible_open: bool,
    /// Active 1-based page for `Pagination`.
    pub current_page: usize,
    /// Current split ratio for `Resizable`.
    pub resizable_ratio: f32,
    /// Active slide index for `Carousel`.
    pub carousel_slide: usize,
    /// Active kind for `Chart` (`Bar` vs `Sparkline`).
    pub chart_sparkline: bool,
}

impl Default for PreviewState {
    fn default() -> Self {
        Self {
            size: ControlSize::Md,
            control_state: ControlState::default(),
            input_invalid: false,
            switch_on: true,
            active_tab: 0,
            input_value: "eayui-core".to_string(),
            textarea_value: "Pure Rust GPU UI engine powered by wgpu, taffy, and cosmic-text."
                .to_string(),
            button_clicks: 0,
            treemap_selected: Some(0),
            drawer_open: false,
            checkbox_state: CheckboxState::Checked,
            radio_selected: 0,
            slider_value: 65.0,
            stepper_value: 4,
            select_open: false,
            select_selected: Some(0),
            accordion_open: [true, false, false],
            modal_open: false,
            toast_visible: true,
            tooltip_visible: true,
            table_selected_row: None,
            calendar_month: 6,
            calendar_day: Some(13),
            date_picker_open: false,
            combobox_open: false,
            combobox_selected: Some(0),
            alert_dialog_open: false,
            dropdown_open: false,
            context_open: false,
            popover_open: false,
            hover_card_open: true,
            menubar_active: Some(0),
            nav_menu_active: 0,
            collapsible_open: true,
            current_page: 2,
            resizable_ratio: 0.45,
            carousel_slide: 0,
            chart_sparkline: false,
        }
    }
}

/// Builds the live interactive preview node for `component` using real `eayui-components`.
pub fn build_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    component: ComponentId,
    state: &PreviewState,
) -> NodeId {
    let vw = arena.viewport_width;
    let stage_w = if vw >= 1120.0 {
        440.0
    } else if vw >= 800.0 {
        (vw - 360.0).clamp(260.0, 420.0)
    } else {
        (vw - 96.0).clamp(220.0, 380.0)
    };
    let bar_w = stage_w.min(340.0);
    match component {
        ComponentId::Button => {
            let b1 = Button::new("Primary")
                .variant(ButtonVariant::Primary)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            let b2 = Button::new("Secondary")
                .variant(ButtonVariant::Secondary)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let b3 = Button::new("Ghost")
                .variant(ButtonVariant::Ghost)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let b4 = Button::new("Danger")
                .variant(ButtonVariant::Danger)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let row = div()
                .row()
                .gap(theme.space.sm)
                .children([b1, b2, b3, b4])
                .build(arena);
            let counter = text(
                arena,
                format!("Clicks: {}", state.button_clicks),
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .col()
                .gap(theme.space.md)
                .children([row, counter])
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
                .label("Render Scale (%) — click track to step")
                .size(state.size)
                .state(state.control_state)
                .on_click(ACT_PREVIEW_SLIDER_STEP)
                .build(arena, theme);
            let s2 = Slider::new(0.75, 0.0, 1.0)
                .width(bar_w)
                .label("Surface Opacity")
                .size(state.size)
                .state(state.control_state)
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
            let btn = Button::new("Open Modal Dialog")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_MODAL)
                .build(arena, theme);
            let note = text(
                arena,
                "Opens a centered z-layered Modal with scrim & Esc dismissal.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .row()
                .gap(theme.space.md)
                .children([btn, note])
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
            let trigger = Button::new(if state.tooltip_visible {
                "Hide Tooltip"
            } else {
                "Show Tooltip"
            })
            .variant(ButtonVariant::Secondary)
            .on_click(ACT_PREVIEW_TOOLTIP_TOGGLE)
            .build(arena, theme);
            let tip = Tooltip::new("Shortcut: Cmd+K to open search", trigger)
                .visible(state.tooltip_visible)
                .placement(TooltipPlacement::Top)
                .build(arena, theme);
            div().row().child(tip).build(arena)
        }
        ComponentId::Avatar => {
            let a1 = Avatar::new("Ada Lovelace")
                .size(ControlSize::Sm)
                .status(AvatarStatus::Online)
                .build(arena, theme);
            let a2 = Avatar::new("Grace Hopper")
                .size(ControlSize::Md)
                .status(AvatarStatus::Away)
                .build(arena, theme);
            let a3 = Avatar::new("Linus Torvalds")
                .size(ControlSize::Lg)
                .status(AvatarStatus::Busy)
                .build(arena, theme);
            let a4 = Avatar::new("Eay Core")
                .size(ControlSize::Md)
                .shape(AvatarShape::RoundedSquare)
                .status(AvatarStatus::Offline)
                .build(arena, theme);
            div()
                .row()
                .gap(theme.space.md)
                .children([a1, a2, a3, a4])
                .build(arena)
        }
        ComponentId::Badge => {
            let n = Badge::new("Neutral")
                .tone(BadgeTone::Neutral)
                .build(arena, theme);
            let a = Badge::new("Accent")
                .tone(BadgeTone::Accent)
                .build(arena, theme);
            let s = Badge::new("Success")
                .tone(BadgeTone::Success)
                .build(arena, theme);
            let w = Badge::new("Warning")
                .tone(BadgeTone::Warning)
                .build(arena, theme);
            let d = Badge::new("Danger")
                .tone(BadgeTone::Danger)
                .build(arena, theme);
            div()
                .row()
                .gap(theme.space.sm)
                .children([n, a, s, w, d])
                .build(arena)
        }
        ComponentId::Card => {
            let desc = text(
                arena,
                "Cards wrap arbitrary Flexbox trees with theme.colors.surface and hairline border.",
                theme.colors.text_muted,
                theme.type_scale.body,
            );
            let badge = Badge::new("theme.colors.surface")
                .tone(BadgeTone::Neutral)
                .build(arena, theme);
            Card::new("Surface Card")
                .subtitle("Elevated container with semantic tokens")
                .children([desc, badge])
                .build(arena, theme)
        }
        ComponentId::DataTable => {
            let table = DataTable::new(
                [
                    TableColumn::new("Crate").width(150.0),
                    TableColumn::new("Role"),
                    TableColumn::new("Status")
                        .width(90.0)
                        .align(ColumnAlign::Center),
                    TableColumn::new("Nodes")
                        .width(80.0)
                        .align(ColumnAlign::Right),
                ],
                [
                    TableRow::new(["eayui-core", "GPU SDF & Taffy layout", "Stable", "69"])
                        .on_click(ACT_PREVIEW_TABLE_ROW_BASE),
                    TableRow::new(["eayui-components", "28 themed builders", "Stable", "51"])
                        .on_click(ACT_PREVIEW_TABLE_ROW_BASE + 1),
                    TableRow::new(["eayui-docs", "WASM & Native portal", "Active", "28"])
                        .on_click(ACT_PREVIEW_TABLE_ROW_BASE + 2),
                ],
            )
            .build(arena, theme);

            let status = text(
                arena,
                match state.table_selected_row {
                    Some(i) => format!("Clicked row #{}", i + 1),
                    None => "Click any row to trigger row on_click".to_string(),
                },
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .col()
                .gap(theme.space.sm)
                .children([table, status])
                .build(arena)
        }
        ComponentId::ProgressBar => {
            let p1 = ProgressBar::new(bar_w, 0.25).build(arena, theme);
            let p2 = ProgressBar::new(bar_w, 0.68).build(arena, theme);
            let p3 = ProgressBar::new(bar_w, 1.0).build(arena, theme);
            div()
                .col()
                .gap(theme.space.md)
                .children([p1, p2, p3])
                .build(arena)
        }
        ComponentId::Skeleton => {
            let avatar = Skeleton::circle(40.0).build(arena, theme);
            let l1 = Skeleton::line((bar_w - 64.0).max(120.0)).build(arena, theme);
            let l2 = Skeleton::line((bar_w - 110.0).max(90.0)).build(arena, theme);
            let lines = div()
                .col()
                .gap(theme.space.xs)
                .children([l1, l2])
                .build(arena);
            let header = div()
                .row()
                .items_center()
                .gap(theme.space.md)
                .children([avatar, lines])
                .build(arena);
            let block = Skeleton::block(bar_w, 72.0).build(arena, theme);
            div()
                .col()
                .gap(theme.space.md)
                .children([header, block])
                .build(arena)
        }
        ComponentId::StatTile => {
            let t1 = StatTile::new("Frame Time", "0.42 ms")
                .tag("120 FPS", BadgeTone::Success)
                .build(arena, theme);
            let t2 = StatTile::new("Draw Calls", "2").build(arena, theme);
            let t3 = StatTile::new("Components", "28")
                .tag("Pure Rust", BadgeTone::Accent)
                .build(arena, theme);
            div()
                .row()
                .gap(theme.space.md)
                .children([t1, t2, t3])
                .build(arena)
        }
        ComponentId::TreemapCanvas => {
            let items = [
                TreemapItem::new("eayui-core", 44.0)
                    .tone(TreemapTone::Accent)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE),
                TreemapItem::new("wgpu-hal", 26.0)
                    .tone(TreemapTone::Neutral)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 1),
                TreemapItem::new("cosmic-text", 18.0)
                    .tone(TreemapTone::Success)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 2),
                TreemapItem::new("taffy", 12.0)
                    .tone(TreemapTone::Warning)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 3),
            ];
            let canvas = TreemapCanvas::new(&items, stage_w, 180.0)
                .selected(state.treemap_selected)
                .build(arena, theme);
            let selected_lbl = state
                .treemap_selected
                .and_then(|i| items.get(i))
                .map(|it| format!("Selected cell: {} ({:.0}%)", it.label, it.weight))
                .unwrap_or_else(|| "Click any treemap cell to inspect".to_string());
            let caption = text(
                arena,
                selected_lbl,
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .col()
                .gap(theme.space.sm)
                .children([canvas, caption])
                .build(arena)
        }
        ComponentId::VirtualList => {
            let hdr = text(
                arena,
                "1,000,000 virtual rows (scroll with mouse wheel)",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let list = VirtualList::new(
                1_000_000,
                26.0,
                180.0,
                SCROLL_PREVIEW_VIRTUAL,
                |a, t, idx| {
                    let row_bg = if idx % 2 == 0 {
                        t.colors.surface
                    } else {
                        t.colors.elevated
                    };
                    let left = text(
                        a,
                        format!("Row #{idx:07} — O(viewport) arena nodes"),
                        t.colors.text,
                        t.type_scale.small,
                    );
                    div()
                        .row()
                        .h(26.0)
                        .px(t.space.sm)
                        .py(4.0)
                        .bg(row_bg)
                        .child(left)
                        .build(a)
                },
            )
            .build(arena, theme);
            div()
                .col()
                .gap(theme.space.xs)
                .children([hdr, list])
                .build(arena)
        }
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
        ComponentId::Sidebar => Sidebar::new([
            SidebarGroup::new(
                "Workspace",
                [
                    SidebarItem::new("Dashboard", true, ACT_PREVIEW_SECONDARY),
                    SidebarItem::new("Analytics", false, ACT_PREVIEW_SECONDARY),
                    SidebarItem::new("Settings", false, ACT_PREVIEW_SECONDARY),
                ],
            ),
            SidebarGroup::new(
                "Engine",
                [
                    SidebarItem::new("GPU Shaders", false, ACT_PREVIEW_SECONDARY),
                    SidebarItem::new("Glyph Atlas", false, ACT_PREVIEW_SECONDARY),
                ],
            ),
        ])
        .build(arena, theme),
        ComponentId::Carousel => {
            let slides: Vec<NodeId> = [
                "Slide 1 — 120 FPS SDF",
                "Slide 2 — 49 Components",
                "Slide 3 — Native & WASM",
            ]
            .into_iter()
            .map(|s| text_bold(arena, s, theme.colors.text, theme.type_scale.label))
            .collect();
            Carousel::new(
                slides,
                state.carousel_slide,
                ACT_PREVIEW_CAROUSEL_PREV,
                ACT_PREVIEW_CAROUSEL_NEXT,
            )
            .size(bar_w.min(300.0), 130.0)
            .build(arena, theme)
        }
        ComponentId::Chart => {
            let toggle = Button::new(if state.chart_sparkline {
                "Switch to Bar Chart"
            } else {
                "Switch to Sparkline"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_CHART_TOGGLE)
            .build(arena, theme);
            let chart = Chart::new([
                ChartPoint::new("Jan", 186.0),
                ChartPoint::new("Feb", 305.0),
                ChartPoint::new("Mar", 237.0),
                ChartPoint::new("Apr", 173.0),
                ChartPoint::new("May", 289.0),
                ChartPoint::new("Jun", 340.0),
            ])
            .kind(if state.chart_sparkline {
                ChartKind::Sparkline
            } else {
                ChartKind::Bar
            })
            .size(bar_w, 110.0)
            .title("Monthly Active Developers")
            .build(arena, theme);
            div()
                .col()
                .gap(theme.space.sm)
                .children([toggle, chart])
                .build(arena)
        }
    }
}
