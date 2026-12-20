use eayui_components::{AvatarBadge, BadgeTone, IconKind};
use eayui_core::{ActionId, Rgba, ScrollId};

/// Primary button preview click action.
pub const ACT_PREVIEW_PRIMARY: ActionId = 400;
/// "No app handler" for example widgets: components given it keep their own
/// state in the arena (uncontrolled), buttons simply do nothing.
pub const ACT_PREVIEW_SECONDARY: eayui_core::Action =
    eayui_core::Action::from_id(eayui_core::AUTO_ACTION);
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
/// Base action ID for toggling `DataTable` column visibility (`890..894`).
pub const ACT_PREVIEW_TABLE_COL_VIS_BASE: ActionId = 890;
/// Base action ID for moving a `DataTable` column left (`894..898`, keyed by base col ID).
pub const ACT_PREVIEW_TABLE_COL_LEFT_BASE: ActionId = 894;
/// Base action ID for moving a `DataTable` column right (`898..902`, keyed by base col ID).
pub const ACT_PREVIEW_TABLE_COL_RIGHT_BASE: ActionId = 898;
/// Base action ID for moving a `DataTable` row up (`902..910`, keyed by row ID).
pub const ACT_PREVIEW_TABLE_ROW_UP_BASE: ActionId = 902;
/// Base action ID for moving a `DataTable` row down (`910..918`, keyed by row ID).
pub const ACT_PREVIEW_TABLE_ROW_DOWN_BASE: ActionId = 910;
/// Base action ID for opening the `•••` row action inspector (`918..926`, keyed by row ID).
pub const ACT_PREVIEW_TABLE_ROW_ACTION_BASE: ActionId = 918;
/// Copy Payment ID action inside the `DataTable` row action inspector bar.
pub const ACT_PREVIEW_TABLE_ROW_ACTION_COPY: ActionId = 926;
/// View Customer action inside the `DataTable` row action inspector bar.
pub const ACT_PREVIEW_TABLE_ROW_ACTION_VIEW: ActionId = 927;
/// Close the `DataTable` row action inspector bar.
pub const ACT_PREVIEW_TABLE_ROW_ACTION_CLOSE: ActionId = 928;
/// Cycle `DataTable` viewport mode (`Paged` -> `Sticky Header` -> `Fixed Scroll`).
pub const ACT_PREVIEW_TABLE_STICKY_MODE: ActionId = 929;
/// Base action ID for `DataTable` rows-per-page chips (`930..933`: 4, 6, 8).
pub const ACT_PREVIEW_TABLE_PAGE_SIZE_BASE: ActionId = 930;
/// Reset `DataTable` sort, filters, column visibility, column order, and row order.
pub const ACT_PREVIEW_TABLE_RESET: ActionId = 933;
/// Toggle the `DataTable` Columns visibility checklist dropdown popover.
pub const ACT_PREVIEW_TABLE_COLS_MENU: ActionId = 934;
/// Vertical drag-and-drop row reordering action for the main `DataTable` preview.
pub const ACT_PREVIEW_TABLE_ROW_DRAG: ActionId = 935;
/// Horizontal drag-and-drop column reordering action for the main `DataTable` preview.
pub const ACT_PREVIEW_TABLE_COL_DRAG: ActionId = 936;
/// Vertical drag-and-drop row reordering action for the `DataTable` Reordering example.
pub const ACT_PREVIEW_TABLE_EX_ROW_DRAG: ActionId = 937;
/// Horizontal drag-and-drop column reordering action for the `DataTable` Reordering example.
pub const ACT_PREVIEW_TABLE_EX_COL_DRAG: ActionId = 938;
/// Base action ID for inline one-click row ID copy buttons (`2920..2928`, keyed by row ID).
pub const ACT_PREVIEW_TABLE_ROW_QUICK_COPY_BASE: ActionId = 2920;
/// Base action ID for opening shadcn `Dialog` live demo presets (`940..946`).
pub const ACT_PREVIEW_DIALOG_PRESET_BASE: ActionId = 940;
/// Close action ID for the animated shadcn `Dialog` demo overlay.
pub const ACT_PREVIEW_DIALOG_CLOSE: ActionId = 946;
/// Open the animated Base UI `Drawer` demo overlay.
pub const ACT_PREVIEW_SHADCN_DRAWER_OPEN: ActionId = 950;
/// Close the animated Base UI `Drawer` demo overlay.
pub const ACT_PREVIEW_SHADCN_DRAWER_CLOSE: ActionId = 951;
/// Base action ID for opening `Drawer` from a specific edge (`952..956`: Down, Up, Right, Left).
pub const ACT_PREVIEW_SHADCN_DRAWER_DIR_BASE: ActionId = 952;
/// Toggle swipe handle pill visibility on the Base UI `Drawer` demo.
pub const ACT_PREVIEW_SHADCN_DRAWER_HANDLE: ActionId = 956;
/// Toggle modal vs non-modal mode on the Base UI `Drawer` demo.
pub const ACT_PREVIEW_SHADCN_DRAWER_MODAL: ActionId = 957;
/// Toggle pointer-dismissal locking on the Base UI `Drawer` demo.
pub const ACT_PREVIEW_SHADCN_DRAWER_LOCK: ActionId = 958;
/// Open the nested child `Drawer` stacked above the parent drawer.
pub const ACT_PREVIEW_SHADCN_DRAWER_NESTED_OPEN: ActionId = 959;
/// Close the nested child `Drawer`.
pub const ACT_PREVIEW_SHADCN_DRAWER_NESTED_CLOSE: ActionId = 960;
/// Toggle snap points (`35%`, `62%`, `88%`) on the Base UI `Drawer` demo.
pub const ACT_PREVIEW_SHADCN_DRAWER_SNAP_TOGGLE: ActionId = 961;
/// Base action ID for selecting a `Drawer` snap point (`962..965`).
pub const ACT_PREVIEW_SHADCN_DRAWER_SNAP_BASE: ActionId = 962;
/// Decrement the daily Move Goal inside the `Drawer` demo.
pub const ACT_PREVIEW_SHADCN_DRAWER_GOAL_DEC: ActionId = 965;
/// Increment the daily Move Goal inside the `Drawer` demo.
pub const ACT_PREVIEW_SHADCN_DRAWER_GOAL_INC: ActionId = 966;
/// Open the `Drawer` configured with a live nested child trigger.
pub const ACT_PREVIEW_SHADCN_DRAWER_OPEN_NESTED_DEMO: ActionId = 967;

/// Drag the live `RangeSlider` track.
pub const ACT_PACK_RANGE: ActionId = 970;
/// Drag the stepped `RangeSlider` example (snaps to 10).
pub const ACT_PACK_RANGE_STEP: ActionId = 989;
/// Decrement the live `NumberInput`.
pub const ACT_PACK_NUM_DEC: ActionId = 971;
/// Increment the live `NumberInput`.
pub const ACT_PACK_NUM_INC: ActionId = 972;
/// Step the `TimePicker` hour down.
pub const ACT_PACK_HOUR_DN: ActionId = 973;
/// Step the `TimePicker` hour up.
pub const ACT_PACK_HOUR_UP: ActionId = 974;
/// Step the `TimePicker` minute down.
pub const ACT_PACK_MIN_DN: ActionId = 975;
/// Step the `TimePicker` minute up.
pub const ACT_PACK_MIN_UP: ActionId = 976;
/// Toggle AM/PM on the `TimePicker`.
pub const ACT_PACK_PERIOD: ActionId = 977;
/// Cycle the `Image` phase.
pub const ACT_PACK_IMAGE: ActionId = 978;
/// Decrease `CircularProgress`.
pub const ACT_PACK_PROG_DEC: ActionId = 979;
/// Increase `CircularProgress`.
pub const ACT_PACK_PROG_INC: ActionId = 980;
/// Toggle the `SplitButton` menu.
pub const ACT_PACK_SPLIT: ActionId = 981;
/// First `SplitButton` menu item (`982..985`).
pub const ACT_PACK_SPLIT_ITEM: ActionId = 982;
/// Toggle `CopyButton`.
pub const ACT_PACK_COPY: ActionId = 985;
/// Cycle `LogViewer` level filter.
pub const ACT_PACK_LOG: ActionId = 986;
/// Toggle the first `NotificationCenter` row.
pub const ACT_PACK_NOTICE: ActionId = 987;
/// Cycle the `StatusBar` trailing status.
pub const ACT_PACK_STATUS: ActionId = 988;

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
        name: "nannndev",
        initials: "ND",
        handle: "@nannndev",
        role: "Design Systems",
        bio: "Building accessible, composable UI primitives and monochrome design tokens.",
        status_text: "Online",
        status_tone: BadgeTone::Success,
        src: "github/nannndev.png",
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
        1 => Some(Rgba::rgba8(16, 185, 129, 255)), // Emerald
        2 => Some(Rgba::rgba8(59, 130, 246, 255)), // Sky
        3 => Some(Rgba::rgba8(139, 92, 246, 255)), // Violet
        4 => Some(Rgba::rgba8(244, 63, 94, 255)),  // Rose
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
/// Scroll ID for the main `DataTable` sticky/fixed-height preview viewport.
pub const SCROLL_PREVIEW_TABLE_MAIN: ScrollId = 22;
/// Scroll ID for the `DataTable` Sticky Header example section.
pub const SCROLL_PREVIEW_TABLE_STICKY: ScrollId = 23;
/// Scroll ID for the `DataTable` Fixed Height example section.
pub const SCROLL_PREVIEW_TABLE_FIXED: ScrollId = 24;
/// Scroll ID for the scrollable `Dialog` live demo body.
pub const SCROLL_PREVIEW_DIALOG_BODY: ScrollId = 25;
/// Scroll ID for the scrollable `Drawer` live demo body.
pub const SCROLL_PREVIEW_DRAWER_BODY: ScrollId = 26;

/// Live horizontal drag action for the main nested `Resizable` demo (`One` | `Two`/`Three`).
pub const ACT_RESIZABLE_DEMO_H: ActionId = 2900;
/// Live vertical drag action for the nested inner panel in the main `Resizable` demo (`Two` / `Three`).
pub const ACT_RESIZABLE_DEMO_V: ActionId = 2901;
/// Reset action restoring default split ratios across all `Resizable` demos.
pub const ACT_RESIZABLE_DEMO_RESET: ActionId = 2902;
/// Live vertical drag action for the `Resizable` Vertical example (`Header` / `Content`).
pub const ACT_RESIZABLE_VERT_DRAG: ActionId = 2903;
/// Live horizontal drag action for the `Resizable` Handle example (`Sidebar` / `Content`).
pub const ACT_RESIZABLE_HANDLE_DRAG: ActionId = 2904;
/// Live RTL-mirrored drag action for the `Resizable` RTL example (`Sidebar` / `Content`).
pub const ACT_RESIZABLE_RTL_DRAG: ActionId = 2905;
/// Base action ID for `TreemapCanvas` pattern mode chips (`2910..2915`).
pub const ACT_PREVIEW_TREEMAP_PATTERN_BASE: ActionId = 2910;
/// Action ID to replay the `TreemapCanvas` staggered entrance animation.
pub const ACT_PREVIEW_TREEMAP_REPLAY: ActionId = 2916;
/// Focuses the inline search box on `/docs/components`.
pub const ACT_COMP_SEARCH_FOCUS: ActionId = 2940;
/// Clears search query and category filter on `/docs/components`.
pub const ACT_COMP_SEARCH_CLEAR: ActionId = 2941;
/// Selects "All" categories on `/docs/components`.
pub const ACT_COMP_CAT_ALL: ActionId = 2942;
/// Base action ID for category filter pills on `/docs/components` (`2943..2948`).
pub const ACT_COMP_CAT_BASE: ActionId = 2943;
