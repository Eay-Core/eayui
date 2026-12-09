//! Live interactive preview builders for all 83 `eayui-components` doc pages.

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
/// Surface opacity slider drag action.
pub const ACT_PREVIEW_SLIDER_OPACITY: ActionId = 470;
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
/// Base action ID for main Carousel dot selection (`ACT_PREVIEW_CAROUSEL_DOT_BASE + idx`).
pub const ACT_PREVIEW_CAROUSEL_DOT_BASE: ActionId = 800;
/// Main Carousel drag/swipe scrub action.
pub const ACT_PREVIEW_CAROUSEL_SCRUB: ActionId = 810;
/// Main Carousel loop toggle action.
pub const ACT_PREVIEW_CAROUSEL_LOOP_TOGGLE: ActionId = 811;
/// Carousel Sizes (basis-1/3) previous action.
pub const ACT_PREVIEW_CAROUSEL_SIZE_PREV: ActionId = 812;
/// Carousel Sizes (basis-1/3) next action.
pub const ACT_PREVIEW_CAROUSEL_SIZE_NEXT: ActionId = 813;
/// Carousel Spacing previous action.
pub const ACT_PREVIEW_CAROUSEL_SPACE_PREV: ActionId = 814;
/// Carousel Spacing next action.
pub const ACT_PREVIEW_CAROUSEL_SPACE_NEXT: ActionId = 815;
/// Carousel Vertical orientation previous action.
pub const ACT_PREVIEW_CAROUSEL_VERT_PREV: ActionId = 816;
/// Carousel Vertical orientation next action.
pub const ACT_PREVIEW_CAROUSEL_VERT_NEXT: ActionId = 817;
/// Carousel API demo previous action.
pub const ACT_PREVIEW_CAROUSEL_API_PREV: ActionId = 818;
/// Carousel API demo next action.
pub const ACT_PREVIEW_CAROUSEL_API_NEXT: ActionId = 819;
/// Base action ID for Carousel API demo dots (`ACT_PREVIEW_CAROUSEL_API_DOT_BASE + idx`).
pub const ACT_PREVIEW_CAROUSEL_API_DOT_BASE: ActionId = 820;
/// Carousel Autoplay plugin previous action.
pub const ACT_PREVIEW_CAROUSEL_AUTO_PREV: ActionId = 826;
/// Carousel Autoplay plugin next action.
pub const ACT_PREVIEW_CAROUSEL_AUTO_NEXT: ActionId = 827;
/// Carousel Autoplay plugin pause/resume toggle action.
pub const ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE: ActionId = 828;
/// Carousel RTL demo previous action.
pub const ACT_PREVIEW_CAROUSEL_RTL_PREV: ActionId = 829;
/// Carousel RTL demo next action.
pub const ACT_PREVIEW_CAROUSEL_RTL_NEXT: ActionId = 830;
/// Chart kind cycle action (`Bar -> GroupedBar -> Area -> Sparkline -> HorizontalBar`).
pub const ACT_PREVIEW_CHART_TOGGLE: ActionId = 575;
/// Base action ID for DataTable column header sorting (`ACT_PREVIEW_TABLE_SORT_BASE + col`).
pub const ACT_PREVIEW_TABLE_SORT_BASE: ActionId = 576;
/// DataTable toggle-all row selection action.
pub const ACT_PREVIEW_TABLE_TOGGLE_ALL: ActionId = 580;
/// Base action ID for DataTable status filter chips (`All`, `Paid`, `Pending`, `Failed`).
pub const ACT_PREVIEW_TABLE_FILTER_BASE: ActionId = 581;
/// DataTable previous page action.
pub const ACT_PREVIEW_TABLE_PAGE_PREV: ActionId = 585;
/// DataTable next page action.
pub const ACT_PREVIEW_TABLE_PAGE_NEXT: ActionId = 586;
/// DataTable compact density toggle action.
pub const ACT_PREVIEW_TABLE_COMPACT: ActionId = 587;
/// Base action ID for Chart category selection (`ACT_PREVIEW_CHART_SELECT_BASE + idx`).
pub const ACT_PREVIEW_CHART_SELECT_BASE: ActionId = 590;
/// Base action ID for Chart multi-series legend toggle (`ACT_PREVIEW_CHART_SERIES_BASE + series`).
pub const ACT_PREVIEW_CHART_SERIES_BASE: ActionId = 600;
/// Base action ID for HorizontalBar Chart selection on `/charts`.
pub const ACT_PREVIEW_CHART_HORIZ_BASE: ActionId = 604;
/// Sidebar collapse-to-icons toggle action.
pub const ACT_PREVIEW_SIDEBAR_COLLAPSE: ActionId = 610;
/// Sidebar nested `Playground` group expand/collapse toggle action.
pub const ACT_PREVIEW_SIDEBAR_EXPAND_CHILD: ActionId = 611;
/// Base action ID for Sidebar nested child selection (`History`, `Starred`, `Settings`).
pub const ACT_PREVIEW_SIDEBAR_SUB_BASE: ActionId = 612;
/// Base action ID for Chart fill pattern switcher (`Solid`, `Striped`, `Dotted`, `Gradient`).
pub const ACT_PREVIEW_CHART_PATTERN_BASE: ActionId = 620;
/// Base action ID for Pie/Donut slice selection.
pub const ACT_PREVIEW_CHART_PIE_BASE: ActionId = 624;
/// Replay action for `Animate` / `AnimateGroup` live preview.
pub const ACT_PREVIEW_ANIMATE_REPLAY: ActionId = 630;
/// Base action ID for `AnimatePreset` selector (`631..637`).
pub const ACT_PREVIEW_ANIMATE_PRESET_BASE: ActionId = 631;
/// Open `Sheet` slide-over overlay action.
pub const ACT_PREVIEW_OPEN_SHEET: ActionId = 660;
/// Base action ID for `SheetSide` selector (`661..665`: Right, Left, Top, Bottom).
pub const ACT_PREVIEW_SHEET_SIDE_BASE: ActionId = 661;
/// Copy action inside `CodeBlock` preview.
pub const ACT_PREVIEW_CODE_COPY: ActionId = 665;
/// Base action ID for `TreeView` folder expand/collapse toggles (`666..670`).
pub const ACT_PREVIEW_TREE_TOGGLE_BASE: ActionId = 666;
/// Base action ID for `TreeView` leaf selection (`670..678`).
pub const ACT_PREVIEW_TREE_SELECT_BASE: ActionId = 670;
/// Base action ID for `Steps` active step selection (`680..684`).
pub const ACT_PREVIEW_STEPS_BASE: ActionId = 680;
/// Orientation toggle (`Horizontal` / `Vertical`) for `Steps` preview.
pub const ACT_PREVIEW_STEPS_ORIENT: ActionId = 684;
/// Base action ID for `Rating` star selection (`685..690`).
pub const ACT_PREVIEW_RATING_BASE: ActionId = 685;
/// Base action ID for `ColorPicker` swatch selection (`690..696`).
pub const ACT_PREVIEW_COLOR_BASE: ActionId = 690;
/// Step `Meter` usage level action.
pub const ACT_PREVIEW_METER_STEP: ActionId = 696;
/// Toggle segmented vs continuous `Meter` mode action.
pub const ACT_PREVIEW_METER_SEGMENTS: ActionId = 697;
/// Base action ID for toggling `Chips` active state (`700..704`).
pub const ACT_PREVIEW_CHIP_TOGGLE_BASE: ActionId = 700;
/// Base action ID for toggling `MultiSelect` options (`704..708`).
pub const ACT_PREVIEW_MULTISELECT_OPT_BASE: ActionId = 704;
/// Base action ID for dismissing `Sonner` toasts (`708..710`).
pub const ACT_PREVIEW_SONNER_DISMISS_BASE: ActionId = 708;
/// Restore dismissed `Sonner` toasts action.
pub const ACT_PREVIEW_SONNER_RESET: ActionId = 710;
/// Base action ID for selecting a tab in `InteractiveTabs` preview (`715..719`).
pub const ACT_PREVIEW_ITABS_SELECT_BASE: ActionId = 715;
/// Base action ID for closing a tab in `InteractiveTabs` preview (`720..724`).
pub const ACT_PREVIEW_ITABS_CLOSE_BASE: ActionId = 720;
/// Base action ID for switching `TabVariant` (`725..728`: Underline, Pill, Enclosed).
pub const ACT_PREVIEW_ITABS_VARIANT_BASE: ActionId = 725;
/// Restore all closable tabs in `InteractiveTabs` preview.
pub const ACT_PREVIEW_ITABS_RESET: ActionId = 728;
/// Open `ModalDialog` live overlay preview.
pub const ACT_PREVIEW_MDIALOG_OPEN: ActionId = 730;
/// Base action ID for selecting `DialogSize` (`731..735`: Sm, Md, Lg, Xl).
pub const ACT_PREVIEW_MDIALOG_SIZE_BASE: ActionId = 731;
/// Base action ID for selecting `DialogTone` (`735..739`: Neutral, Info, Warning, Destructive).
pub const ACT_PREVIEW_MDIALOG_TONE_BASE: ActionId = 735;
/// Toggle scrim click dismissal for `ModalDialog` preview.
pub const ACT_PREVIEW_MDIALOG_SCRIM_TOGGLE: ActionId = 739;
/// Base action ID for selecting a `TypesetPreset` inside the `Typeset` preview (`+0..+4`).
pub const ACT_PREVIEW_TYPESET_PRESET_BASE: ActionId = 770;
/// Action ID for jumping from the `Typeset` preview to the full Typeset Builder page.
pub const ACT_PREVIEW_TYPESET_OPEN_BUILDER: ActionId = 775;
/// Base action ID for clicking an avatar to open its smooth detail popup (`840..844`).
pub const ACT_PREVIEW_AVATAR_OPEN_BASE: ActionId = 840;
/// Dismiss action ID for closing the `AvatarDetailPopup` overlay.
pub const ACT_PREVIEW_AVATAR_CLOSE_POPUP: ActionId = 845;
/// Toggle enabling/disabling the click-to-view `AvatarDetailPopup`.
pub const ACT_PREVIEW_AVATAR_POPUP_TOGGLE: ActionId = 846;
/// Toggle disabled/enabled state on the interactive `Avatar`.
pub const ACT_PREVIEW_AVATAR_DISABLED_TOGGLE: ActionId = 847;
/// Toggle `AvatarImage` loaded state vs `AvatarFallback` initials.
pub const ACT_PREVIEW_AVATAR_IMAGE_TOGGLE: ActionId = 848;
/// Toggle `AvatarShape::Circle` vs `AvatarShape::RoundedSquare`.
pub const ACT_PREVIEW_AVATAR_SHAPE_TOGGLE: ActionId = 849;
/// Base action ID for selecting `AvatarSize` (`850..853`: Sm, Default, Lg).
pub const ACT_PREVIEW_AVATAR_SIZE_BASE: ActionId = 850;
/// Cycle `AvatarBadge` mode (`None`, `Green Online`, `Amber Away`, `Plus Icon`).
pub const ACT_PREVIEW_AVATAR_BADGE_CYCLE: ActionId = 854;
/// Toggle outer accent ring on the interactive `Avatar`.
pub const ACT_PREVIEW_AVATAR_RING_TOGGLE: ActionId = 855;
/// Cycle custom accent tint colour for `AvatarImage` / `AvatarFallback`.
pub const ACT_PREVIEW_AVATAR_TINT_CYCLE: ActionId = 856;
/// Toggle the `Avatar` Dropdown demo menu.
pub const ACT_PREVIEW_AVATAR_DROPDOWN_TOGGLE: ActionId = 857;
/// Base action ID for selecting an item inside the `Avatar` Dropdown demo (`858..862`).
pub const ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE: ActionId = 858;
/// Hover action ID for the primary interactive `Tooltip` demo trigger.
pub const ACT_PREVIEW_TOOLTIP_HOVER_DEMO: ActionId = 870;
/// Hover action ID for the `Tooltip` Side: Top example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_TOP: ActionId = 871;
/// Hover action ID for the `Tooltip` Side: Right example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_RIGHT: ActionId = 872;
/// Hover action ID for the `Tooltip` Side: Bottom example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_BOTTOM: ActionId = 873;
/// Hover action ID for the `Tooltip` Side: Left example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_LEFT: ActionId = 874;
/// Hover action ID for the `Tooltip` Keyboard Shortcut: Save example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_KBD_1: ActionId = 875;
/// Hover action ID for the `Tooltip` Keyboard Shortcut: Search example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_KBD_2: ActionId = 876;
/// Hover action ID for the `Tooltip` Keyboard Shortcut: Copy example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_KBD_3: ActionId = 877;
/// Hover action ID for the `Tooltip` Disabled Button example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_DISABLED: ActionId = 878;
/// Hover action ID for the `Tooltip` RTL: Start/Right example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_RTL_1: ActionId = 879;
/// Hover action ID for the `Tooltip` RTL: End/Left example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_RTL_2: ActionId = 880;
/// Hover action ID for the `Tooltip` RTL: Shortcut example.
pub const ACT_PREVIEW_TOOLTIP_HOVER_RTL_3: ActionId = 881;
/// Base action ID for selecting the main `Tooltip` preview side (`882..886`: Top, Right, Bottom, Left).
pub const ACT_PREVIEW_TOOLTIP_SIDE_BASE: ActionId = 882;
/// Toggle showing the directional caret arrow in the main `Tooltip` preview.
pub const ACT_PREVIEW_TOOLTIP_ARROW_TOGGLE: ActionId = 886;
/// Toggle keeping the main `Tooltip` preview pinned open vs hover-only.
pub const ACT_PREVIEW_TOOLTIP_PIN_TOGGLE: ActionId = 887;

/// Static user profile displayed across Avatar previews and the smooth detail popup.
#[derive(Debug, Clone, Copy)]
pub struct AvatarProfile {
    /// Display name.
    pub name: &'static str,
    /// Two-letter explicit fallback initials.
    pub initials: &'static str,
    /// Social/workspace handle.
    pub handle: &'static str,
    /// Role badge text.
    pub role: &'static str,
    /// Short bio line.
    pub bio: &'static str,
    /// Status text shown inside the detail popup.
    pub status_text: &'static str,
    /// Semantic badge tone for status.
    pub status_tone: BadgeTone,
    /// Seed string for procedural GPU portrait tint.
    pub src: &'static str,
}

/// Built-in sample user profiles for interactive Avatar demos and detail popups.
pub const AVATAR_PROFILES: [AvatarProfile; 4] = [
    AvatarProfile {
        name: "shadcn",
        initials: "CN",
        handle: "@shadcn",
        role: "Design Systems",
        bio: "Building accessible, composable UI primitives and monochrome design tokens.",
        status_text: "Online",
        status_tone: BadgeTone::Success,
        src: "github/shadcn.png",
    },
    AvatarProfile {
        name: "Max Leiter",
        initials: "LR",
        handle: "@maxleiter",
        role: "Core Maintainer",
        bio: "Working on high-throughput graphics pipelines, layout primitives, and tooling.",
        status_text: "Away",
        status_tone: BadgeTone::Warning,
        src: "github/maxleiter.png",
    },
    AvatarProfile {
        name: "Evil Rabbit",
        initials: "ER",
        handle: "@evilrabbit",
        role: "Visual Director",
        bio: "Crafting geometric identity systems, icons, and crisp spatial interfaces.",
        status_text: "In Review",
        status_tone: BadgeTone::Accent,
        src: "github/evilrabbit.png",
    },
    AvatarProfile {
        name: "Ada Lovelace",
        initials: "AL",
        handle: "@adalovelace",
        role: "GPU Architect",
        bio: "Designing pure-Rust WebGPU/WebGL2 render loops and 120 FPS spring physics.",
        status_text: "Online",
        status_tone: BadgeTone::Success,
        src: "github/adalovelace.png",
    },
];

/// Returns the optional custom accent colour for `avatar_tint_idx` (`0 = Auto`).
#[must_use]
pub fn avatar_custom_tint(idx: usize) -> Option<Rgba> {
    match idx % 5 {
        1 => Some(Rgba::rgba8(16, 185, 129, 255)),  // Emerald
        2 => Some(Rgba::rgba8(59, 130, 246, 255)),  // Sky
        3 => Some(Rgba::rgba8(139, 92, 246, 255)),  // Violet
        4 => Some(Rgba::rgba8(244, 63, 94, 255)),   // Rose
        _ => None,
    }
}

/// Returns the human-readable name for `avatar_tint_idx`.
#[must_use]
pub const fn avatar_tint_label(idx: usize) -> &'static str {
    match idx % 5 {
        1 => "Emerald",
        2 => "Sky",
        3 => "Violet",
        4 => "Rose",
        _ => "Auto",
    }
}

/// Returns the configured [`AvatarBadge`] for `avatar_badge_mode` (`0=None`, `1=Green`, `2=Amber`, `3=Plus`).
#[must_use]
pub fn avatar_custom_badge(mode: usize) -> Option<AvatarBadge> {
    match mode % 4 {
        1 => Some(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255))),
        2 => Some(AvatarBadge::new().bg(Rgba::rgba8(245, 158, 11, 255))),
        3 => Some(AvatarBadge::with_icon(IconKind::Plus)),
        _ => None,
    }
}

/// Returns the human-readable label for `avatar_badge_mode`.
#[must_use]
pub const fn avatar_badge_label(mode: usize) -> &'static str {
    match mode % 4 {
        1 => "Green Dot",
        2 => "Amber Dot",
        3 => "Plus Icon",
        _ => "None",
    }
}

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
    /// Current opacity value (`0.0..=1.0`) for the second `Slider` preview.
    pub slider_opacity: f32,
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
    /// Active placement side for the interactive `Tooltip` preview.
    pub tooltip_side: TooltipPlacement,
    /// Whether the directional caret arrow is rendered on the `Tooltip` preview.
    pub tooltip_arrow: bool,
    /// Whether the main `Tooltip` preview stays pinned open (otherwise hover-only).
    pub tooltip_pinned: bool,
    /// Selected flags for the 8 rows in the interactive `DataTable` preview.
    pub table_selected: [bool; 8],
    /// Active sort column index for the `DataTable` preview.
    pub table_sort_col: usize,
    /// Active sort direction for the `DataTable` preview.
    pub table_sort_dir: SortDirection,
    /// Active status filter index (`0=All`, `1=Paid`, `2=Pending`, `3=Failed`).
    pub table_filter_idx: usize,
    /// Active 1-based page for the `DataTable` preview.
    pub table_page: usize,
    /// Compact density toggle for the `DataTable` preview.
    pub table_compact: bool,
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
    /// Active slide index for main `Carousel` preview.
    pub carousel_slide: usize,
    /// Whether main `Carousel` loops seamlessly at the ends.
    pub carousel_loop: bool,
    /// Active snap index for `Carousel` Sizes (`basis-1/3`) demo.
    pub carousel_size_slide: usize,
    /// Active snap index for `Carousel` Spacing demo.
    pub carousel_space_slide: usize,
    /// Active snap index for `Carousel` Vertical Orientation demo.
    pub carousel_vert_slide: usize,
    /// Active snap index for `Carousel` API & Events demo.
    pub carousel_api_slide: usize,
    /// Active base slide index for `Carousel` Autoplay plugin demo.
    pub carousel_auto_slide: usize,
    /// Whether the `Carousel` Autoplay plugin demo is paused.
    pub carousel_auto_paused: bool,
    /// Active snap index for `Carousel` RTL demo.
    pub carousel_rtl_slide: usize,
    /// Active chart mode index (`0=Bar`, `1=GroupedBar`, `2=Area`, `3=Sparkline`, `4=HorizontalBar`).
    pub chart_kind_idx: usize,
    /// Selected category index for interactive `Chart` readout.
    pub chart_selected: Option<usize>,
    /// Hidden flags for multi-series `Chart` legend toggles (`[Desktop, Mobile]`).
    pub chart_series_hidden: [bool; 2],
    /// Selected bar index for the HorizontalBar chart on `/charts`.
    pub chart_horiz_selected: Option<usize>,
    /// Whether the demo `Sidebar` is collapsed to icon-rail mode.
    pub sidebar_collapsed: bool,
    /// Whether the nested `Playground` item in `Sidebar` is expanded.
    pub sidebar_playground_open: bool,
    /// Active nested child index inside `Sidebar` (`0=History`, `1=Starred`, `2=Settings`).
    pub sidebar_active_sub: usize,
    /// Active fill pattern index for `Chart` (`0=Solid`, `1=Striped`, `2=Dotted`, `3=Gradient`).
    pub chart_pattern_idx: usize,
    /// Selected slice index for Pie/Donut charts.
    pub chart_pie_selected: Option<usize>,
    /// Generation counter incremented on "Replay" to re-trigger `Animate` / `AnimateGroup`.
    pub animate_replay_gen: u64,
    /// Selected `AnimatePreset` index (`0=Fade`, `1=SlideUp`, `2=SlideDown`, `3=SlideLeft`, `4=SlideRight`, `5=Pop`).
    pub animate_preset_idx: usize,
    /// Whether the `Sheet` overlay preview is open.
    pub sheet_open: bool,
    /// Active `SheetSide` for the `Sheet` preview.
    pub sheet_side: SheetSide,
    /// Whether the `CodeBlock` preview copy button shows `"Copied"`.
    pub code_block_copied: bool,
    /// Expanded flags for the 2 root folders in `TreeView` preview (`crates`, `docs`).
    pub tree_expanded: [bool; 2],
    /// Selected item index inside `TreeView` preview.
    pub tree_selected: usize,
    /// Active 0-based step index inside `Steps` preview.
    pub steps_current: usize,
    /// Whether `Steps` preview renders vertically.
    pub steps_vertical: bool,
    /// Current star value (`1..=5`) for `Rating` preview.
    pub rating_value: usize,
    /// Active swatch index (`0..6`) for `ColorPicker` preview.
    pub color_picker_selected: usize,
    /// Current fill percentage (`0.0..=100.0`) for `Meter` preview.
    pub meter_value: f32,
    /// Whether `Meter` preview uses segmented cells.
    pub meter_segmented: bool,
    /// Active flags for the 4 interactive `Chips` preview items.
    pub chips_active: [bool; 4],
    /// Selected flags for the 4 interactive `MultiSelect` preview options.
    pub multiselect_selected: [bool; 4],
    /// Dismissed flags for the 2 `Sonner` preview notifications.
    pub sonner_dismissed: [bool; 2],
    /// Active tab index in `InteractiveTabs` preview.
    pub itabs_active: usize,
    /// Selected visual variant for `InteractiveTabs` preview.
    pub itabs_variant: TabVariant,
    /// Open/visible flags for the 3 closable tabs in `InteractiveTabs` preview.
    pub itabs_open: [bool; 3],
    /// Whether the `ModalDialog` live overlay preview is open.
    pub mdialog_open: bool,
    /// Active `DialogSize` for `ModalDialog` preview.
    pub mdialog_size: DialogSize,
    /// Active `DialogTone` for `ModalDialog` preview.
    pub mdialog_tone: DialogTone,
    /// Whether clicking the scrim dismisses `ModalDialog` preview.
    pub mdialog_dismiss_scrim: bool,
    /// Active [`TypesetPreset`] in the `Typeset` component preview.
    pub typeset_preview_preset: TypesetPreset,
    /// Whether the smooth spring-animated `AvatarDetailPopup` is open.
    pub avatar_popup_open: bool,
    /// Active user profile index (`0..4`) inspected in `AvatarDetailPopup`.
    pub avatar_popup_user: usize,
    /// Enables/disables clicking avatars to open `AvatarDetailPopup`.
    pub avatar_popup_enabled: bool,
    /// Enables/disables interaction on the customizable `Avatar` preview.
    pub avatar_disabled: bool,
    /// Toggles `AvatarImage` (`true`) vs `AvatarFallback` initials (`false`).
    pub avatar_show_image: bool,
    /// Active shadcn/ui [`AvatarSize`] (`Sm`, `Default`, `Lg`).
    pub avatar_size: AvatarSize,
    /// Active [`AvatarShape`] (`Circle` or `RoundedSquare`).
    pub avatar_shape: AvatarShape,
    /// Active custom badge preset (`0=None`, `1=Green`, `2=Amber`, `3=Plus Icon`).
    pub avatar_badge_mode: usize,
    /// Whether the custom outer highlight ring is enabled.
    pub avatar_ring_enabled: bool,
    /// Custom tint index (`0=Auto`, `1=Emerald`, `2=Sky`, `3=Violet`, `4=Rose`).
    pub avatar_tint_idx: usize,
    /// Whether the `Avatar` Dropdown demo menu is open.
    pub avatar_dropdown_open: bool,
    /// Last selected action from the `Avatar` Dropdown demo menu.
    pub avatar_dropdown_selected: &'static str,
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
            slider_opacity: 0.75,
            stepper_value: 4,
            select_open: false,
            select_selected: Some(0),
            accordion_open: [true, false, false],
            modal_open: false,
            toast_visible: true,
            tooltip_visible: true,
            tooltip_side: TooltipPlacement::Top,
            tooltip_arrow: true,
            tooltip_pinned: false,
            table_selected: [true, false, true, false, false, false, false, false],
            table_sort_col: 0,
            table_sort_dir: SortDirection::Asc,
            table_filter_idx: 0,
            table_page: 1,
            table_compact: false,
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
            carousel_loop: true,
            carousel_size_slide: 0,
            carousel_space_slide: 0,
            carousel_vert_slide: 0,
            carousel_api_slide: 0,
            carousel_auto_slide: 0,
            carousel_auto_paused: false,
            carousel_rtl_slide: 0,
            chart_kind_idx: 0,
            chart_selected: Some(5),
            chart_series_hidden: [false, false],
            chart_horiz_selected: Some(0),
            sidebar_collapsed: false,
            sidebar_playground_open: true,
            sidebar_active_sub: 0,
            chart_pattern_idx: 1,
            chart_pie_selected: Some(0),
            animate_replay_gen: 1,
            animate_preset_idx: 1,
            sheet_open: false,
            sheet_side: SheetSide::Right,
            code_block_copied: false,
            tree_expanded: [true, true],
            tree_selected: 1,
            steps_current: 1,
            steps_vertical: false,
            rating_value: 4,
            color_picker_selected: 1,
            meter_value: 74.0,
            meter_segmented: true,
            chips_active: [true, true, false, false],
            multiselect_selected: [true, true, false, false],
            sonner_dismissed: [false, false],
            itabs_active: 0,
            itabs_variant: TabVariant::Underline,
            itabs_open: [true, true, true],
            mdialog_open: false,
            mdialog_size: DialogSize::Md,
            mdialog_tone: DialogTone::Info,
            mdialog_dismiss_scrim: true,
            typeset_preview_preset: TypesetPreset::Docs,
            avatar_popup_open: false,
            avatar_popup_user: 0,
            avatar_popup_enabled: true,
            avatar_disabled: false,
            avatar_show_image: true,
            avatar_size: AvatarSize::Default,
            avatar_shape: AvatarShape::Circle,
            avatar_badge_mode: 1,
            avatar_ring_enabled: false,
            avatar_tint_idx: 0,
            avatar_dropdown_open: false,
            avatar_dropdown_selected: "None",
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
        ComponentId::Avatar => {
            let tint = avatar_custom_tint(state.avatar_tint_idx);
            let p0 = AVATAR_PROFILES[0];
            let p1 = AVATAR_PROFILES[1];
            let p2 = AVATAR_PROFILES[2];

            // 1. Primary customizable avatar (reflects all live custom properties).
            let mut img0 = AvatarImage::new(p0.src, p0.handle).loaded(state.avatar_show_image);
            if let Some(col) = tint {
                img0 = img0.tint(col);
            }
            let mut av_main = Avatar::new(p0.name)
                .avatar_size(state.avatar_size)
                .shape(state.avatar_shape)
                .image(img0)
                .fallback(AvatarFallback::new(p0.initials))
                .ring(state.avatar_ring_enabled)
                .disabled(state.avatar_disabled)
                .popup_enabled(state.avatar_popup_enabled)
                .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE);
            if let Some(col) = tint {
                av_main = av_main.ring_color(col);
                if !state.avatar_show_image {
                    av_main = av_main.bg(col.with_alpha(0.22));
                }
            }
            if let Some(badge) = avatar_custom_badge(state.avatar_badge_mode) {
                av_main = av_main.badge(badge);
            }
            let main_node = av_main.build(arena, theme);

            // 2. Rounded avatar with emerald online badge (matching shadcn avatar-demo).
            let av_rounded = Avatar::new(p2.name)
                .avatar_size(state.avatar_size)
                .shape(AvatarShape::RoundedSquare)
                .image(AvatarImage::new(p2.src, p2.handle).loaded(state.avatar_show_image))
                .fallback(AvatarFallback::new(p2.initials))
                .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
                .disabled(state.avatar_disabled)
                .popup_enabled(state.avatar_popup_enabled)
                .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 2)
                .build(arena, theme);

            // 3. Overlapping AvatarGroup with AvatarGroupCount("+3") (matching shadcn avatar-demo).
            let grp_items = [0usize, 1, 2]
                .into_iter()
                .map(|i| {
                    let prof = AVATAR_PROFILES[i];
                    Avatar::new(prof.name)
                        .avatar_size(state.avatar_size)
                        .image(AvatarImage::new(prof.src, prof.handle).loaded(state.avatar_show_image))
                        .fallback(AvatarFallback::new(prof.initials))
                        .ring(true)
                        .disabled(state.avatar_disabled)
                        .popup_enabled(state.avatar_popup_enabled)
                        .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + i as ActionId)
                        .build(arena, theme)
                })
                .collect::<Vec<_>>();
            let grp_count = AvatarGroupCount::new("+3")
                .size(state.avatar_size)
                .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 3)
                .build(arena, theme);
            let grp = AvatarGroup::new(grp_items)
                .item_size(state.avatar_size.px())
                .overlap((state.avatar_size.px() * 0.25).round())
                .count(grp_count)
                .build(arena);

            let stage_row = div()
                .row()
                .items_center()
                .justify_center()
                .gap(theme.space.xl)
                .children([main_node, av_rounded, grp])
                .build(arena);

            let hint = text(
                arena,
                if state.avatar_disabled {
                    "Avatar is disabled — click interaction locked."
                } else if state.avatar_popup_enabled {
                    "Click any avatar above to open the smooth spring Detail Popup."
                } else {
                    "Click popup is disabled — toggle Popup: On below to inspect details."
                },
                theme.colors.text_muted,
                theme.type_scale.caption,
            );

            // Interactive custom-property toolbar (Row 1: Enable/Disable + Size).
            let popup_btn = Button::new(if state.avatar_popup_enabled {
                "Popup: Enabled"
            } else {
                "Popup: Disabled"
            })
            .variant(if state.avatar_popup_enabled {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_POPUP_TOGGLE)
            .build(arena, theme);

            let disabled_btn = Button::new(if state.avatar_disabled {
                "State: Disabled"
            } else {
                "State: Enabled"
            })
            .variant(if state.avatar_disabled {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_DISABLED_TOGGLE)
            .build(arena, theme);

            let size_btns = [
                ("Sm", AvatarSize::Sm, 0u64),
                ("Default", AvatarSize::Default, 1u64),
                ("Lg", AvatarSize::Lg, 2u64),
            ]
            .into_iter()
            .map(|(lbl, sz, idx)| {
                Button::new(lbl)
                    .variant(if state.avatar_size == sz {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_AVATAR_SIZE_BASE + idx)
                    .build(arena, theme)
            })
            .collect::<Vec<_>>();
            let size_group = div()
                .row()
                .items_center()
                .gap(2.0)
                .p(2.0)
                .bg(theme.colors.surface)
                .border(1.0, theme.colors.border)
                .rounded(theme.radius.sm)
                .children(size_btns)
                .build(arena);

            let ctrl_row_1 = div()
                .row()
                .items_center()
                .justify_center()
                .gap(theme.space.xs)
                .children([popup_btn, disabled_btn, size_group])
                .build(arena);

            // Row 2: Custom properties (Image/Fallback, Shape, Badge, Ring, Tint).
            let img_btn = Button::new(if state.avatar_show_image {
                "Mode: Image"
            } else {
                "Mode: Fallback"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_IMAGE_TOGGLE)
            .build(arena, theme);

            let shape_btn = Button::new(match state.avatar_shape {
                AvatarShape::Circle => "Shape: Circle",
                AvatarShape::RoundedSquare => "Shape: Rounded",
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_SHAPE_TOGGLE)
            .build(arena, theme);

            let badge_btn = Button::new(format!(
                "Badge: {}",
                avatar_badge_label(state.avatar_badge_mode)
            ))
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_BADGE_CYCLE)
            .build(arena, theme);

            let ring_btn = Button::new(if state.avatar_ring_enabled {
                "Ring: On"
            } else {
                "Ring: Off"
            })
            .variant(if state.avatar_ring_enabled {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_RING_TOGGLE)
            .build(arena, theme);

            let tint_btn = Button::new(format!("Tint: {}", avatar_tint_label(state.avatar_tint_idx)))
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_TINT_CYCLE)
                .build(arena, theme);

            let ctrl_row_2 = div()
                .row()
                .items_center()
                .justify_center()
                .gap(theme.space.xs)
                .children([img_btn, shape_btn, badge_btn, ring_btn, tint_btn])
                .build(arena);

            let _ = p1;
            div()
                .col()
                .items_center()
                .gap(theme.space.md)
                .children([stage_row, hint, ctrl_row_1, ctrl_row_2])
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
            let sign_up_action = Button::new("Sign Up")
                .variant(ButtonVariant::Link)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let email_field = div()
                .col()
                .w_full()
                .gap(6.0)
                .children([
                    text_medium(arena, "Email", theme.colors.text, theme.type_scale.small),
                    TextInput::new("m@example.com")
                        .placeholder("m@example.com")
                        .on_click(ACT_PREVIEW_INPUT)
                        .build(arena, theme),
                ])
                .build(arena);
            let pass_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_medium(arena, "Password", theme.colors.text, theme.type_scale.small),
                    text(
                        arena,
                        "Forgot your password?",
                        theme.colors.text_muted,
                        theme.type_scale.caption,
                    ),
                ])
                .build(arena);
            let pass_field = div()
                .col()
                .w_full()
                .gap(6.0)
                .children([
                    pass_row,
                    TextInput::new("••••••••••••")
                        .placeholder("Enter password")
                        .on_click(ACT_PREVIEW_INPUT)
                        .build(arena, theme),
                ])
                .build(arena);
            let login_btn = Button::new("Login")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Md)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            let google_btn = Button::new("Login with Google")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Md)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);

            Card::new("Login to your account")
                .description("Enter your email below to login to your account")
                .action(sign_up_action)
                .children([email_field, pass_field])
                .footer_children([login_btn, google_btn])
                .width(380.0)
                .build(arena, theme)
        }
        ComponentId::DataTable => {
            let filter_labels = ["All", "Paid", "Pending", "Failed"];
            let filter_query = if state.table_filter_idx == 0 {
                ""
            } else {
                filter_labels[state.table_filter_idx]
            };

            let filter_btns: Vec<NodeId> = filter_labels
                .iter()
                .enumerate()
                .map(|(idx, lbl)| {
                    Button::new(*lbl)
                        .variant(if state.table_filter_idx == idx {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_TABLE_FILTER_BASE + idx as u64)
                        .build(arena, theme)
                })
                .collect();
            let filter_row = div()
                .row()
                .items_center()
                .gap(4.0)
                .children(filter_btns)
                .build(arena);
            let compact_btn = Button::new(if state.table_compact {
                "Compact: On"
            } else {
                "Compact: Off"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TABLE_COMPACT)
            .build(arena, theme);
            let toolbar = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.sm)
                .children([filter_row, compact_btn])
                .build(arena);

            let dataset = [
                ("INV-001", "Paid", "Credit Card", "$250.00"),
                ("INV-002", "Pending", "PayPal", "$150.00"),
                ("INV-003", "Failed", "Bank Transfer", "$350.00"),
                ("INV-004", "Paid", "Credit Card", "$450.00"),
                ("INV-005", "Paid", "Wire", "$550.00"),
                ("INV-006", "Pending", "PayPal", "$200.00"),
                ("INV-007", "Paid", "Credit Card", "$1,250.00"),
                ("INV-008", "Failed", "Wire", "$95.00"),
            ];
            let all_selected = state.table_selected.iter().all(|&s| s);
            let rows: Vec<TableRow<'_>> = dataset
                .iter()
                .enumerate()
                .map(|(i, &(inv, st, method, amt))| {
                    TableRow::new([inv, st, method, amt])
                        .selected(state.table_selected[i])
                        .on_click(ACT_PREVIEW_TABLE_ROW_BASE + i as u64)
                })
                .collect();

            let table = DataTable::new(
                [
                    TableColumn::new("Invoice")
                        .width(96.0)
                        .sortable(ACT_PREVIEW_TABLE_SORT_BASE),
                    TableColumn::new("Status")
                        .width(86.0)
                        .align(ColumnAlign::Center)
                        .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 1),
                    TableColumn::new("Method").sortable(ACT_PREVIEW_TABLE_SORT_BASE + 2),
                    TableColumn::new("Amount")
                        .width(96.0)
                        .align(ColumnAlign::Right)
                        .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 3),
                ],
                rows,
            )
            .sort(state.table_sort_col, state.table_sort_dir)
            .filter_query(filter_query)
            .selectable(all_selected, ACT_PREVIEW_TABLE_TOGGLE_ALL)
            .compact(state.table_compact)
            .pagination(
                state.table_page,
                4,
                ACT_PREVIEW_TABLE_PAGE_PREV,
                ACT_PREVIEW_TABLE_PAGE_NEXT,
            )
            .toolbar(toolbar)
            .build(arena, theme);

            div().col().w(stage_w.max(460.0)).child(table).build(arena)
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
            let body_txt = text(
                arena,
                "Daily GPU frame target: 120 FPS (8.3 ms budget).",
                theme.colors.text_secondary,
                theme.type_scale.small,
            );
            let submit = Button::new("Save Goal")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            let cancel = Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            Drawer::new("Move Goal", ACT_PREVIEW_SECONDARY)
                .description("Set your daily performance target.")
                .child(body_txt)
                .footer_actions([cancel, submit])
                .max_width(stage_w)
                .build(arena, theme)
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
        ComponentId::ChatMessage => {
            let att = Attachment::new("shader.wgsl")
                .meta("4.2 KB")
                .build(arena, theme);
            let mk = ChatMarker::new("Today").build(arena, theme);
            let m1 = ChatMessage::new(
                "You",
                "Can eayui render 70 components natively in Pure Rust GPU?",
                ChatRole::User,
            )
            .timestamp("18:04")
            .id(1)
            .build(arena, theme);
            let m2 = ChatMessage::new(
                "Antigravity",
                "Yes! Every component runs on wgpu + taffy + cosmic-text at 120 FPS.",
                ChatRole::Assistant,
            )
            .timestamp("18:05")
            .attachments([att])
            .id(2)
            .build(arena, theme);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.sm)
                .children([mk, m1, m2])
                .build(arena)
        }
        ComponentId::InputPrompt => {
            let att = Attachment::new("Cargo.toml")
                .meta("1.1 KB")
                .on_remove(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let prompt = InputPrompt::new("", ACT_PREVIEW_PRIMARY)
                .model_badge("eayui-gpu")
                .attachments([att])
                .on_attach(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            div().col().w(stage_w).child(prompt).build(arena)
        }
        ComponentId::ButtonGroup => {
            let b1 = Button::new("Code")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            let b2 = Button::new("Preview")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let b3 = Button::new("Split")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            ButtonGroup::new([b1, b2, b3]).build(arena, theme)
        }
        ComponentId::Chips => {
            let labels = ["Rust", "wgpu", "WASM", "120 FPS"];
            let items: Vec<ChipItem<'_>> = labels
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    let mut item = ChipItem::new(*lbl, state.chips_active[i])
                        .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE + i as u64);
                    if state.chips_active[i] {
                        item = item.on_remove(ACT_PREVIEW_CHIP_TOGGLE_BASE + i as u64);
                    }
                    item
                })
                .collect();
            Chips::new(items).build(arena, theme)
        }
        ComponentId::Status => div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([
                Status::new("Online", StatusKind::Online).build(arena, theme),
                Status::new("Building", StatusKind::Building).build(arena, theme),
                Status::new("Degraded", StatusKind::Degraded).build(arena, theme),
                Status::new("Offline", StatusKind::Offline).build(arena, theme),
            ])
            .build(arena),
        ComponentId::MultiSelect => {
            let opts = ["Metal", "Vulkan", "WebGPU", "WebGL2"];
            let items: Vec<MultiSelectOption<'_>> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    MultiSelectOption::new(
                        *lbl,
                        state.multiselect_selected[i],
                        ACT_PREVIEW_MULTISELECT_OPT_BASE + i as u64,
                    )
                })
                .collect();
            MultiSelect::new(items, state.select_open, ACT_PREVIEW_SELECT_TOGGLE)
                .width(bar_w)
                .build(arena, theme)
        }
        ComponentId::Dropzone => {
            let dz = Dropzone::new("Drop WGSL shaders or assets here", ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            div().col().w(stage_w).child(dz).build(arena)
        }
        ComponentId::Toolbar => {
            let tg = ToggleGroup::new([
                ToggleGroupItem::new("B", true, ACT_PREVIEW_TABS_BASE),
                ToggleGroupItem::new("I", false, ACT_PREVIEW_TABS_BASE + 1),
                ToggleGroupItem::new("U", false, ACT_PREVIEW_TABS_BASE + 2),
            ])
            .size(ControlSize::Sm)
            .build(arena, theme);
            let sep = Separator::vertical().length(18.0).build(arena, theme);
            let kbd = Kbd::new("Cmd+S").build(arena, theme);
            let save = Button::new("Save")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            Toolbar::new([tg, sep, kbd, save]).build(arena, theme)
        }
        ComponentId::Animate | ComponentId::AnimateGroup => {
            let preset_names = [
                "Fade",
                "SlideUp",
                "SlideDown",
                "SlideLeft",
                "SlideRight",
                "Pop",
            ];
            let preset = match state.animate_preset_idx % 6 {
                0 => AnimatePreset::Fade,
                2 => AnimatePreset::SlideDown,
                3 => AnimatePreset::SlideLeft,
                4 => AnimatePreset::SlideRight,
                5 => AnimatePreset::Pop,
                _ => AnimatePreset::SlideUp,
            };
            let replay = Button::new("Replay Animation")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_ANIMATE_REPLAY)
                .build(arena, theme);
            let preset_btns: Vec<NodeId> = preset_names
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    Button::new(*lbl)
                        .variant(if state.animate_preset_idx % 6 == i {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_ANIMATE_PRESET_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();
            let controls = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .children([
                    replay,
                    div().row().gap(4.0).children(preset_btns).build(arena),
                ])
                .build(arena);

            let stage_node = if component == ComponentId::Animate {
                let card = Card::new("GPU Animated Card")
                    .subtitle("Pure Rust opacity + translate_y cubic ease-out at 120 FPS.")
                    .children([Badge::new(preset_names[state.animate_preset_idx % 6])
                        .tone(BadgeTone::Accent)
                        .build(arena, theme)])
                    .build(arena, theme);
                Animate::new(1000 + state.animate_replay_gen, card)
                    .preset(preset)
                    .duration_ms(380)
                    .distance(22.0)
                    .w_full(true)
                    .build(arena)
            } else {
                let items: Vec<NodeId> = [
                    ("01 · Layout Engine", "Taffy Flexbox with zero DOM overhead"),
                    (
                        "02 · SDF Shader",
                        "Instanced rounded rects & soft drop shadows",
                    ),
                    ("03 · Glyph Atlas", "Cached Inter & JetBrains Mono shaping"),
                    (
                        "04 · Stagger Motion",
                        "Per-node GPU opacity & cubic ease-out",
                    ),
                ]
                .into_iter()
                .map(|(ttl, sub)| {
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .px(theme.space.md)
                        .py(theme.space.sm)
                        .bg(theme.colors.surface)
                        .border(1.0, theme.colors.border)
                        .rounded(theme.radius.md)
                        .children([
                            text_semibold(arena, ttl, theme.colors.text, theme.type_scale.small),
                            text(
                                arena,
                                sub,
                                theme.colors.text_muted,
                                theme.type_scale.caption,
                            ),
                        ])
                        .build(arena)
                })
                .collect();
                AnimateGroup::new(2000 + state.animate_replay_gen, items)
                    .preset(preset)
                    .stagger_ms(70)
                    .duration_ms(360)
                    .distance(20.0)
                    .gap(theme.space.xs)
                    .build(arena)
            };

            div()
                .col()
                .w(stage_w.max(460.0))
                .gap(theme.space.md)
                .children([controls, stage_node])
                .build(arena)
        }
        ComponentId::Sheet => {
            let sides = [
                ("Right", SheetSide::Right),
                ("Left", SheetSide::Left),
                ("Top", SheetSide::Top),
                ("Bottom", SheetSide::Bottom),
            ];
            let side_btns: Vec<NodeId> = sides
                .iter()
                .enumerate()
                .map(|(i, (lbl, side))| {
                    Button::new(*lbl)
                        .variant(if state.sheet_side == *side {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_SHEET_SIDE_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();
            let open_btn = Button::new("Open Sheet Overlay")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_SHEET)
                .build(arena, theme);
            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([
                    div().row().gap(4.0).children(side_btns).build(arena),
                    open_btn,
                ])
                .build(arena)
        }
        ComponentId::CodeBlock => {
            let sample = "use eayui_components::{Button, ButtonVariant};\n\npub fn deploy_action(arena: &mut UiArena, theme: &EayTheme) -> NodeId {\n    Button::new(\"Compile WASM\")\n        .variant(ButtonVariant::Primary)\n        .on_click(ACT_BUILD)\n        .build(arena, theme)\n}";
            let cb = CodeBlock::new(sample)
                .filename("src/actions.rs")
                .language("rust")
                .copied(state.code_block_copied)
                .on_copy(ACT_PREVIEW_CODE_COPY)
                .build(arena, theme);
            div().col().w(stage_w).child(cb).build(arena)
        }
        ComponentId::TreeView => {
            let tv = TreeView::new([
                TreeNode::branch(
                    "crates",
                    state.tree_expanded[0],
                    ACT_PREVIEW_TREE_TOGGLE_BASE,
                    [
                        TreeNode::leaf("eayui-core/src/renderer.rs", ACT_PREVIEW_TREE_SELECT_BASE)
                            .selected(state.tree_selected == 0)
                            .badge("wgsl"),
                        TreeNode::leaf(
                            "eayui-components/src/lib.rs",
                            ACT_PREVIEW_TREE_SELECT_BASE + 1,
                        )
                        .selected(state.tree_selected == 1)
                        .badge("80"),
                        TreeNode::leaf("eayui-docs/src/lib.rs", ACT_PREVIEW_TREE_SELECT_BASE + 2)
                            .selected(state.tree_selected == 2)
                            .badge("wasm"),
                    ],
                ),
                TreeNode::branch(
                    "docs",
                    state.tree_expanded[1],
                    ACT_PREVIEW_TREE_TOGGLE_BASE + 1,
                    [
                        TreeNode::leaf("ARCHITECTURE.md", ACT_PREVIEW_TREE_SELECT_BASE + 3)
                            .selected(state.tree_selected == 3),
                        TreeNode::leaf("COMPONENTS.md", ACT_PREVIEW_TREE_SELECT_BASE + 4)
                            .selected(state.tree_selected == 4),
                    ],
                ),
            ])
            .build(arena, theme);
            div().col().w(stage_w).child(tv).build(arena)
        }
        ComponentId::Steps => {
            let labels = [
                ("Configure", "Tokens & layout"),
                ("Compile", "wasm32 release"),
                ("Verify", "80 unit tests"),
                ("Publish", "Serve WASM"),
            ];
            let items: Vec<StepItem<'_>> = labels
                .iter()
                .enumerate()
                .map(|(i, (ttl, desc))| {
                    let status = if i < state.steps_current {
                        StepStatus::Completed
                    } else if i == state.steps_current {
                        StepStatus::Current
                    } else {
                        StepStatus::Upcoming
                    };
                    StepItem::new(*ttl, status)
                        .description(*desc)
                        .on_click(ACT_PREVIEW_STEPS_BASE + i as u64)
                })
                .collect();
            let toggle = Button::new(if state.steps_vertical {
                "Orientation: Vertical (switch)"
            } else {
                "Orientation: Horizontal (switch)"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_STEPS_ORIENT)
            .build(arena, theme);
            let steps = Steps::new(items)
                .orientation(if state.steps_vertical {
                    StepsOrientation::Vertical
                } else {
                    StepsOrientation::Horizontal
                })
                .build(arena, theme);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.md)
                .children([toggle, steps])
                .build(arena)
        }
        ComponentId::Timeline => {
            let tl = Timeline::new([
                TimelineItem::new("Published eayui v0.10.0 WASM", "Just now")
                    .description("80 Pure Rust GPU components bundled with cosmic-text glyph atlas.")
                    .status(TimelineStatus::Completed)
                    .badge("Released"),
                TimelineItem::new("Expanded GPU SDF Icon Set", "12m ago")
                    .description("Added 15 geometric icons including Star, Folder, Sun, Moon, Command.")
                    .status(TimelineStatus::Active)
                    .badge("26 icons"),
                TimelineItem::new("Strict Clippy & Contrast Audit", "48m ago")
                    .description("Verified WCAG AA monochrome contrast on Dark and Light presets.")
                    .status(TimelineStatus::Neutral),
            ])
            .build(arena, theme);
            div().col().w(stage_w).child(tl).build(arena)
        }
        ComponentId::Rating => Rating::new(state.rating_value, 5)
            .label("GPU Engine Craft")
            .size(state.size)
            .read_only(state.control_state.disabled)
            .on_select_base(ACT_PREVIEW_RATING_BASE)
            .build(arena, theme),
        ComponentId::ColorPicker => {
            let swatches = [
                ColorSwatch::new("Monochrome", theme.colors.text),
                ColorSwatch::new("Cobalt", Rgba::hex(0x3B82F6)),
                ColorSwatch::new("Violet", Rgba::hex(0x8B5CF6)),
                ColorSwatch::new("Emerald", Rgba::hex(0x10B981)),
                ColorSwatch::new("Rose", Rgba::hex(0xF43F5E)),
                ColorSwatch::new("Amber", Rgba::hex(0xF59E0B)),
            ];
            let picker = ColorPicker::new(
                swatches,
                state.color_picker_selected,
                ACT_PREVIEW_COLOR_BASE,
            )
            .label("Accent Token Swatch")
            .build(arena, theme);
            div().col().w(bar_w).child(picker).build(arena)
        }
        ComponentId::Meter => {
            let step_btn = Button::new(format!(
                "Load: {}% (step +18%)",
                state.meter_value.round() as u32
            ))
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_METER_STEP)
            .build(arena, theme);
            let seg_btn = Button::new(if state.meter_segmented {
                "Style: Segmented"
            } else {
                "Style: Continuous"
            })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_METER_SEGMENTS)
            .build(arena, theme);
            let mut m1 = Meter::new("GPU VRAM Allocation", state.meter_value * 0.08, 8.0)
                .unit("GB")
                .width(bar_w)
                .tone(MeterTone::Auto);
            if state.meter_segmented {
                m1 = m1.segments(12);
            }
            let m2 = Meter::new("Glyph Atlas Occupancy", 42.0, 100.0)
                .width(bar_w)
                .tone(MeterTone::Accent);
            div()
                .col()
                .w(bar_w)
                .gap(theme.space.md)
                .children([
                    div().row().gap(theme.space.xs).children([step_btn, seg_btn]).build(arena),
                    m1.build(arena, theme),
                    m2.build(arena, theme),
                ])
                .build(arena)
        }
        ComponentId::InteractiveTabs => {
            let variants = [
                ("Underline", TabVariant::Underline),
                ("Pill", TabVariant::Pill),
                ("Enclosed", TabVariant::Enclosed),
            ];
            let variant_btns: Vec<NodeId> = variants
                .iter()
                .enumerate()
                .map(|(i, (lbl, var))| {
                    Button::new(*lbl)
                        .variant(if state.itabs_variant == *var {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_ITABS_VARIANT_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();

            let tab_defs: [(&str, IconKind, &str, &str, &str); 3] = [
                (
                    "Overview",
                    IconKind::Grid,
                    "82",
                    "Pure Rust GPU Workspace",
                    "All 82 eayui components render through wgpu instanced quads, Taffy flexbox, and cosmic-text.",
                ),
                (
                    "Shaders",
                    IconKind::Sparkles,
                    "WGSL",
                    "SDF Pipeline Active",
                    "Rounded corners, hairline borders, crisp shadows, and 26 SDF vector icons execute in a single pass.",
                ),
                (
                    "Tokens",
                    IconKind::Settings,
                    "AA",
                    "Semantic Theme Roles",
                    "Monochrome zinc tokens adapt live across Dark, Light, and custom accent presets.",
                ),
            ];

            let mut items = Vec::new();
            for (orig_idx, (label, icon, badge, heading, body_copy)) in
                tab_defs.iter().enumerate()
            {
                if !state.itabs_open[orig_idx] {
                    continue;
                }
                let rendered_idx = items.len();
                let panel = div()
                    .col()
                    .gap(theme.space.xs)
                    .children([
                        text_semibold(arena, *heading, theme.colors.text, theme.type_scale.label),
                        text(
                            arena,
                            *body_copy,
                            theme.colors.text_muted,
                            theme.type_scale.small,
                        ),
                    ])
                    .build(arena);
                items.push(
                    InteractiveTabItem::new(*label, ACT_PREVIEW_ITABS_SELECT_BASE + rendered_idx as u64)
                        .icon(*icon)
                        .badge(*badge)
                        .on_close(ACT_PREVIEW_ITABS_CLOSE_BASE + orig_idx as u64)
                        .panel(panel),
                );
            }
            items.push(InteractiveTabItem::new("Legacy", 0).disabled(true));

            let restore_btn = div()
                .row()
                .items_center()
                .justify_center()
                .p(5.0)
                .rounded(theme.radius.sm)
                .hover_bg(theme.colors.hover)
                .on_click(ACT_PREVIEW_ITABS_RESET)
                .child(
                    Icon::new(IconKind::Plus)
                        .size(13.0)
                        .color(theme.colors.text_muted)
                        .build(arena, theme),
                )
                .build(arena);

            let tabs_widget = InteractiveTabs::new(items, state.itabs_active)
                .variant(state.itabs_variant)
                .size(state.size)
                .trailing(restore_btn)
                .build(arena, theme);

            let mut col_children = vec![
                div()
                    .row()
                    .gap(theme.space.xs)
                    .children(variant_btns)
                    .build(arena),
                tabs_widget,
            ];
            if state.itabs_open.iter().all(|&open| !open) {
                let empty_btn = Button::new("Restore All Tabs")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_ITABS_RESET)
                    .build(arena, theme);
                col_children.push(empty_btn);
            }

            div()
                .col()
                .w(stage_w)
                .gap(theme.space.md)
                .children(col_children)
                .build(arena)
        }
        ComponentId::ModalDialog => {
            let sizes = [
                ("Sm", DialogSize::Sm),
                ("Md", DialogSize::Md),
                ("Lg", DialogSize::Lg),
                ("Xl", DialogSize::Xl),
            ];
            let size_btns: Vec<NodeId> = sizes
                .iter()
                .enumerate()
                .map(|(i, (lbl, sz))| {
                    Button::new(*lbl)
                        .variant(if state.mdialog_size == *sz {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_MDIALOG_SIZE_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();

            let tones = [
                ("Neutral", DialogTone::Neutral),
                ("Info", DialogTone::Info),
                ("Warning", DialogTone::Warning),
                ("Destructive", DialogTone::Destructive),
            ];
            let tone_btns: Vec<NodeId> = tones
                .iter()
                .enumerate()
                .map(|(i, (lbl, tn))| {
                    Button::new(*lbl)
                        .variant(if state.mdialog_tone == *tn {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_MDIALOG_TONE_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();

            let scrim_btn = Button::new(if state.mdialog_dismiss_scrim {
                "Backdrop Click: Dismiss"
            } else {
                "Backdrop Click: Locked"
            })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_MDIALOG_SCRIM_TOGGLE)
            .build(arena, theme);

            let open_btn = Button::new("Open Modal Dialog")
                .variant(if state.mdialog_tone == DialogTone::Destructive {
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Primary
                })
                .on_click(ACT_PREVIEW_MDIALOG_OPEN)
                .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([
                    div().row().gap(4.0).children(size_btns).build(arena),
                    div().row().gap(4.0).children(tone_btns).build(arena),
                    scrim_btn,
                    open_btn,
                ])
                .build(arena)
        }
        ComponentId::Typeset => {
            let preset_btns: Vec<NodeId> = TypesetPreset::ALL
                .iter()
                .enumerate()
                .map(|(i, &p)| {
                    Button::new(p.label())
                        .variant(if state.typeset_preview_preset == p {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_TYPESET_PRESET_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();
            let open_builder = Button::new("Open Typeset Builder")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_TYPESET_OPEN_BUILDER)
                .build(arena, theme);
            let top_bar = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    div().row().gap(4.0).children(preset_btns).build(arena),
                    open_builder,
                ])
                .build(arena);

            let sample = "\
## Pure Rust Typeset

Three controls — **size**, **leading**, and **flow** — drive headings, lists, blockquotes, and tables natively on the GPU.

- **Theme-native.** Inherits your active Dark, Light, or Cobalt palette.
- **Append-stable.** Built for streaming Markdown without layout shift.

```rust
Typeset::markdown(src).preset(TypesetPreset::Docs).build(arena, theme)
```
";
            let prose = Typeset::markdown(sample)
                .preset(state.typeset_preview_preset)
                .build(arena, theme);
            let card = div()
                .col()
                .w_full()
                .p(theme.space.lg)
                .bg(theme.colors.canvas)
                .border(1.0, theme.colors.border)
                .rounded(theme.radius.lg)
                .child(prose)
                .build(arena);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.md)
                .children([top_bar, card])
                .build(arena)
        }
    }
}
