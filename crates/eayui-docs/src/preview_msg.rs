//! Messages of the component pages: the preview matrix, the live previews,
//! and the examples under them.
//!
//! One variant per former `ACT_PREVIEW_*`, `ACT_MATRIX_*`, and `ACT_COMP_*`
//! constant; a `*_BASE` family becomes a variant that carries its index.
//! [`PreviewMsg::action_id`] maps a message back to its old id, so the
//! existing numeric handlers run unchanged while the portal migrates.

use super::previews::*;
use crate::anchors::*;
use eayui_core::{ActionId, Message};

/// What a click or drag on a component page asks the app to do.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PreviewMsg {
    /// Formerly `ACT_COMP_INSTALL_TAB_BASE`.
    InstallTab(usize),
    /// Formerly `ACT_COMP_INSTALL_COPY`.
    InstallCopy,
    /// Formerly `ACT_COMP_FAQ_BASE`.
    Faq(usize),
    /// Formerly `ACT_MATRIX_SIZE_SM`.
    SizeSm,
    /// Formerly `ACT_MATRIX_SIZE_MD`.
    SizeMd,
    /// Formerly `ACT_MATRIX_SIZE_LG`.
    SizeLg,
    /// Formerly `ACT_MATRIX_STATE_DEFAULT`.
    StateDefault,
    /// Formerly `ACT_MATRIX_STATE_FOCUSED`.
    StateFocused,
    /// Formerly `ACT_MATRIX_STATE_DISABLED`.
    StateDisabled,
    /// Formerly `ACT_MATRIX_STATE_INVALID`.
    StateInvalid,
    /// Primary button preview click action.
    Primary,
    /// Switch preview toggle action.
    Switch,
    /// Base action ID for Tabs preview (`ACT_PREVIEW_TABS_BASE + index`).
    Tabs(usize),
    /// TextInput preview focus action.
    Input,
    /// SplitDrawer preview open action.
    OpenDrawer,
    /// CommandPalette preview open action.
    OpenPalette,
    /// Base action ID for TreemapCanvas cells.
    Treemap(usize),
    /// Checkbox cycle action (`Unchecked -> Checked -> Indeterminate`).
    Checkbox,
    /// Base action ID for RadioGroup preview (`ACT_PREVIEW_RADIO_BASE + index`).
    Radio(usize),
    /// Slider step-cycle action on click.
    SliderStep,
    /// Stepper decrement action.
    StepperDec,
    /// Stepper increment action.
    StepperInc,
    /// TextArea focus toggle action.
    Textarea,
    /// Select open/close toggle action.
    SelectToggle,
    /// Select scrim dismiss action.
    SelectDismiss,
    /// Base action ID for Select options (`ACT_PREVIEW_SELECT_OPT_BASE + index`).
    SelectOpt(usize),
    /// Surface opacity slider drag action.
    SliderOpacity,
    /// Base action ID for Accordion sections (`ACT_PREVIEW_ACCORDION_BASE + index`).
    Accordion(usize),
    /// Modal preview open action.
    OpenModal,
    /// Toast dismiss/reset toggle action.
    ToastToggle,
    /// Tooltip visibility toggle action.
    TooltipToggle,
    /// Base action ID for DataTable row clicks (`ACT_PREVIEW_TABLE_ROW_BASE + index`).
    TableRow(usize),
    /// Calendar / DatePicker prev month action.
    CalPrev,
    /// Calendar / DatePicker next month action.
    CalNext,
    /// Base action ID for Calendar day clicks (`ACT_PREVIEW_CAL_DAY_BASE + (day - 1)`).
    CalDay(usize),
    /// DatePicker open toggle action.
    DateToggle,
    /// Combobox open toggle action.
    ComboToggle,
    /// Base action ID for Combobox options.
    ComboOpt(usize),
    /// AlertDialog preview open action.
    OpenAlertDialog,
    /// DropdownMenu toggle action.
    DropdownToggle,
    /// ContextMenu toggle action.
    ContextToggle,
    /// Popover toggle action.
    PopoverToggle,
    /// HoverCard toggle action.
    HovercardToggle,
    /// Base action ID for Menubar top-level menus.
    Menubar(usize),
    /// Base action ID for NavigationMenu links.
    Navmenu(usize),
    /// Collapsible toggle action.
    CollapsibleToggle,
    /// Pagination previous action.
    PagePrev,
    /// Pagination next action.
    PageNext,
    /// Base action ID for Pagination page buttons.
    Page(usize),
    /// Resizable split handle step action.
    ResizableStep,
    /// Carousel previous slide action.
    CarouselPrev,
    /// Carousel next slide action.
    CarouselNext,
    /// Base action ID for main Carousel dot selection (`ACT_PREVIEW_CAROUSEL_DOT_BASE + idx`).
    CarouselDot(usize),
    /// Main Carousel drag/swipe scrub action.
    CarouselScrub,
    /// Main Carousel loop toggle action.
    CarouselLoopToggle,
    /// Carousel Sizes (basis-1/3) previous action.
    CarouselSizePrev,
    /// Carousel Sizes (basis-1/3) next action.
    CarouselSizeNext,
    /// Carousel Spacing previous action.
    CarouselSpacePrev,
    /// Carousel Spacing next action.
    CarouselSpaceNext,
    /// Carousel Vertical orientation previous action.
    CarouselVertPrev,
    /// Carousel Vertical orientation next action.
    CarouselVertNext,
    /// Carousel API demo previous action.
    CarouselApiPrev,
    /// Carousel API demo next action.
    CarouselApiNext,
    /// Base action ID for Carousel API demo dots (`ACT_PREVIEW_CAROUSEL_API_DOT_BASE + idx`).
    CarouselApiDot(usize),
    /// Carousel Autoplay plugin previous action.
    CarouselAutoPrev,
    /// Carousel Autoplay plugin next action.
    CarouselAutoNext,
    /// Carousel Autoplay plugin pause/resume toggle action.
    CarouselAutoToggle,
    /// Carousel RTL demo previous action.
    CarouselRtlPrev,
    /// Carousel RTL demo next action.
    CarouselRtlNext,
    /// Chart kind cycle action (`Bar -> GroupedBar -> Area -> Sparkline -> HorizontalBar`).
    ChartToggle,
    /// Base action ID for DataTable column header sorting (`ACT_PREVIEW_TABLE_SORT_BASE + col`).
    TableSort(usize),
    /// DataTable toggle-all row selection action.
    TableToggleAll,
    /// Base action ID for DataTable status filter chips (`All`, `Paid`, `Pending`, `Failed`).
    TableFilter(usize),
    /// DataTable previous page action.
    TablePagePrev,
    /// DataTable next page action.
    TablePageNext,
    /// DataTable compact density toggle action.
    TableCompact,
    /// Base action ID for Chart category selection (`ACT_PREVIEW_CHART_SELECT_BASE + idx`).
    ChartSelect(usize),
    /// Base action ID for Chart multi-series legend toggle (`ACT_PREVIEW_CHART_SERIES_BASE + series`).
    ChartSeries(usize),
    /// Base action ID for HorizontalBar Chart selection on `/charts`.
    ChartHoriz(usize),
    /// Sidebar collapse-to-icons toggle action.
    SidebarCollapse,
    /// Sidebar nested `Playground` group expand/collapse toggle action.
    SidebarExpandChild,
    /// Base action ID for Sidebar nested child selection (`History`, `Starred`, `Settings`).
    SidebarSub(usize),
    /// Base action ID for Chart fill pattern switcher (`Solid`, `Striped`, `Dotted`, `Gradient`).
    ChartPattern(usize),
    /// Base action ID for Pie/Donut slice selection.
    ChartPie(usize),
    /// Replay action for `Animate` / `AnimateGroup` live preview.
    AnimateReplay,
    /// Base action ID for `AnimatePreset` selector (`631..637`).
    AnimatePreset(usize),
    /// Open `Sheet` slide-over overlay action.
    OpenSheet,
    /// Base action ID for `SheetSide` selector (`661..665`: Right, Left, Top, Bottom).
    SheetSide(usize),
    /// Copy action inside `CodeBlock` preview.
    CodeCopy,
    /// Base action ID for `TreeView` folder expand/collapse toggles (`666..670`).
    TreeToggle(usize),
    /// Base action ID for `TreeView` leaf selection (`670..678`).
    TreeSelect(usize),
    /// Base action ID for `Steps` active step selection (`680..684`).
    Steps(usize),
    /// Orientation toggle (`Horizontal` / `Vertical`) for `Steps` preview.
    StepsOrient,
    /// Base action ID for `Rating` star selection (`685..690`).
    Rating(usize),
    /// Base action ID for `ColorPicker` swatch selection (`690..696`).
    Color(usize),
    /// Step `Meter` usage level action.
    MeterStep,
    /// Toggle segmented vs continuous `Meter` mode action.
    MeterSegments,
    /// Base action ID for toggling `Chips` active state (`700..704`).
    ChipToggle(usize),
    /// Base action ID for toggling `MultiSelect` options (`704..708`).
    MultiselectOpt(usize),
    /// Base action ID for dismissing `Sonner` toasts (`708..710`).
    SonnerDismiss(usize),
    /// Restore dismissed `Sonner` toasts action.
    SonnerReset,
    /// Base action ID for selecting a tab in `InteractiveTabs` preview (`715..719`).
    ItabsSelect(usize),
    /// Base action ID for closing a tab in `InteractiveTabs` preview (`720..724`).
    ItabsClose(usize),
    /// Base action ID for switching `TabVariant` (`725..728`: Underline, Pill, Enclosed).
    ItabsVariant(usize),
    /// Restore all closable tabs in `InteractiveTabs` preview.
    ItabsReset,
    /// Open `ModalDialog` live overlay preview.
    MdialogOpen,
    /// Base action ID for selecting `DialogSize` (`731..735`: Sm, Md, Lg, Xl).
    MdialogSize(usize),
    /// Base action ID for selecting `DialogTone` (`735..739`: Neutral, Info, Warning, Destructive).
    MdialogTone(usize),
    /// Toggle scrim click dismissal for `ModalDialog` preview.
    MdialogScrimToggle,
    /// Base action ID for selecting a `TypesetPreset` inside the `Typeset` preview (`+0..+4`).
    TypesetPreset(usize),
    /// Action ID for jumping from the `Typeset` preview to the full Typeset Builder page.
    TypesetOpenBuilder,
    /// Base action ID for clicking an avatar to open its smooth detail popup (`840..844`).
    AvatarOpen(usize),
    /// Dismiss action ID for closing the `AvatarDetailPopup` overlay.
    AvatarClosePopup,
    /// Toggle enabling/disabling the click-to-view `AvatarDetailPopup`.
    AvatarPopupToggle,
    /// Toggle disabled/enabled state on the interactive `Avatar`.
    AvatarDisabledToggle,
    /// Toggle `AvatarImage` loaded state vs `AvatarFallback` initials.
    AvatarImageToggle,
    /// Toggle `AvatarShape::Circle` vs `AvatarShape::RoundedSquare`.
    AvatarShapeToggle,
    /// Base action ID for selecting `AvatarSize` (`850..853`: Sm, Default, Lg).
    AvatarSize(usize),
    /// Cycle `AvatarBadge` mode (`None`, `Green Online`, `Amber Away`, `Plus Icon`).
    AvatarBadgeCycle,
    /// Toggle outer accent ring on the interactive `Avatar`.
    AvatarRingToggle,
    /// Cycle custom accent tint colour for `AvatarImage` / `AvatarFallback`.
    AvatarTintCycle,
    /// Toggle the `Avatar` Dropdown demo menu.
    AvatarDropdownToggle,
    /// Base action ID for selecting an item inside the `Avatar` Dropdown demo (`858..862`).
    AvatarDropdownItem(usize),
    /// Hover action ID for the primary interactive `Tooltip` demo trigger.
    TooltipHoverDemo,
    /// Hover action ID for the `Tooltip` Side: Top example.
    TooltipHoverTop,
    /// Hover action ID for the `Tooltip` Side: Right example.
    TooltipHoverRight,
    /// Hover action ID for the `Tooltip` Side: Bottom example.
    TooltipHoverBottom,
    /// Hover action ID for the `Tooltip` Side: Left example.
    TooltipHoverLeft,
    /// Hover action ID for the `Tooltip` Keyboard Shortcut: Save example.
    TooltipHoverKbd1,
    /// Hover action ID for the `Tooltip` Keyboard Shortcut: Search example.
    TooltipHoverKbd2,
    /// Hover action ID for the `Tooltip` Keyboard Shortcut: Copy example.
    TooltipHoverKbd3,
    /// Hover action ID for the `Tooltip` Disabled Button example.
    TooltipHoverDisabled,
    /// Hover action ID for the `Tooltip` RTL: Start/Right example.
    TooltipHoverRtl1,
    /// Hover action ID for the `Tooltip` RTL: End/Left example.
    TooltipHoverRtl2,
    /// Hover action ID for the `Tooltip` RTL: Shortcut example.
    TooltipHoverRtl3,
    /// Base action ID for selecting the main `Tooltip` preview side (`882..886`: Top, Right, Bottom, Left).
    TooltipSide(usize),
    /// Toggle showing the directional caret arrow in the main `Tooltip` preview.
    TooltipArrowToggle,
    /// Toggle keeping the main `Tooltip` preview pinned open vs hover-only.
    TooltipPinToggle,
    /// Base action ID for toggling `DataTable` column visibility (`890..894`).
    TableColVis(usize),
    /// Base action ID for moving a `DataTable` column left (`894..898`, keyed by base col ID).
    TableColLeft(usize),
    /// Base action ID for moving a `DataTable` column right (`898..902`, keyed by base col ID).
    TableColRight(usize),
    /// Base action ID for moving a `DataTable` row up (`902..910`, keyed by row ID).
    TableRowUp(usize),
    /// Base action ID for moving a `DataTable` row down (`910..918`, keyed by row ID).
    TableRowDown(usize),
    /// Base action ID for opening the `•••` row action inspector (`918..926`, keyed by row ID).
    TableRowAction(usize),
    /// Copy Payment ID action inside the `DataTable` row action inspector bar.
    TableRowActionCopy,
    /// View Customer action inside the `DataTable` row action inspector bar.
    TableRowActionView,
    /// Close the `DataTable` row action inspector bar.
    TableRowActionClose,
    /// Cycle `DataTable` viewport mode (`Paged` -> `Sticky Header` -> `Fixed Scroll`).
    TableStickyMode,
    /// Base action ID for `DataTable` rows-per-page chips (`930..933`: 4, 6, 8).
    TablePageSize(usize),
    /// Reset `DataTable` sort, filters, column visibility, column order, and row order.
    TableReset,
    /// Toggle the `DataTable` Columns visibility checklist dropdown popover.
    TableColsMenu,
    /// Vertical drag-and-drop row reordering action for the main `DataTable` preview.
    TableRowDrag,
    /// Horizontal drag-and-drop column reordering action for the main `DataTable` preview.
    TableColDrag,
    /// Vertical drag-and-drop row reordering action for the `DataTable` Reordering example.
    TableExRowDrag,
    /// Horizontal drag-and-drop column reordering action for the `DataTable` Reordering example.
    TableExColDrag,
    /// Base action ID for inline one-click row ID copy buttons (`2920..2928`, keyed by row ID).
    TableRowQuickCopy(usize),
    /// Base action ID for opening shadcn `Dialog` live demo presets (`940..946`).
    DialogPreset(usize),
    /// Close action ID for the animated shadcn `Dialog` demo overlay.
    DialogClose,
    /// Open the animated Base UI `Drawer` demo overlay.
    ShadcnDrawerOpen,
    /// Close the animated Base UI `Drawer` demo overlay.
    ShadcnDrawerClose,
    /// Base action ID for opening `Drawer` from a specific edge (`952..956`: Down, Up, Right, Left).
    ShadcnDrawerDir(usize),
    /// Toggle swipe handle pill visibility on the Base UI `Drawer` demo.
    ShadcnDrawerHandle,
    /// Toggle modal vs non-modal mode on the Base UI `Drawer` demo.
    ShadcnDrawerModal,
    /// Toggle pointer-dismissal locking on the Base UI `Drawer` demo.
    ShadcnDrawerLock,
    /// Open the nested child `Drawer` stacked above the parent drawer.
    ShadcnDrawerNestedOpen,
    /// Close the nested child `Drawer`.
    ShadcnDrawerNestedClose,
    /// Toggle snap points (`35%`, `62%`, `88%`) on the Base UI `Drawer` demo.
    ShadcnDrawerSnapToggle,
    /// Base action ID for selecting a `Drawer` snap point (`962..965`).
    ShadcnDrawerSnap(usize),
    /// Decrement the daily Move Goal inside the `Drawer` demo.
    ShadcnDrawerGoalDec,
    /// Increment the daily Move Goal inside the `Drawer` demo.
    ShadcnDrawerGoalInc,
    /// Open the `Drawer` configured with a live nested child trigger.
    ShadcnDrawerOpenNestedDemo,
    /// Base action ID for `TreemapCanvas` pattern mode chips (`2910..2915`).
    TreemapPattern(usize),
    /// Action ID to replay the `TreemapCanvas` staggered entrance animation.
    TreemapReplay,
    /// Focuses the inline search box on `/docs/components`.
    SearchFocus,
    /// Clears search query and category filter on `/docs/components`.
    SearchClear,
    /// Selects "All" categories on `/docs/components`.
    CatAll,
    /// Base action ID for category filter pills on `/docs/components` (`2943..2948`).
    Cat(usize),
    /// Base action ID for quick presets inside the main `DatePicker` demo (`2000..2004`).
    DpPreset(usize),
    /// Clears the selected date in the main `DatePicker` demo.
    DpClear,
}

impl Message for PreviewMsg {}

impl PreviewMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::InstallTab(i) => ACT_COMP_INSTALL_TAB_BASE + i as ActionId,
            Self::InstallCopy => ACT_COMP_INSTALL_COPY,
            Self::Faq(i) => ACT_COMP_FAQ_BASE + i as ActionId,
            Self::SizeSm => ACT_MATRIX_SIZE_SM,
            Self::SizeMd => ACT_MATRIX_SIZE_MD,
            Self::SizeLg => ACT_MATRIX_SIZE_LG,
            Self::StateDefault => ACT_MATRIX_STATE_DEFAULT,
            Self::StateFocused => ACT_MATRIX_STATE_FOCUSED,
            Self::StateDisabled => ACT_MATRIX_STATE_DISABLED,
            Self::StateInvalid => ACT_MATRIX_STATE_INVALID,
            Self::Primary => ACT_PREVIEW_PRIMARY,
            Self::Switch => ACT_PREVIEW_SWITCH,
            Self::Tabs(i) => ACT_PREVIEW_TABS_BASE + i as ActionId,
            Self::Input => ACT_PREVIEW_INPUT,
            Self::OpenDrawer => ACT_PREVIEW_OPEN_DRAWER,
            Self::OpenPalette => ACT_PREVIEW_OPEN_PALETTE,
            Self::Treemap(i) => ACT_PREVIEW_TREEMAP_BASE + i as ActionId,
            Self::Checkbox => ACT_PREVIEW_CHECKBOX,
            Self::Radio(i) => ACT_PREVIEW_RADIO_BASE + i as ActionId,
            Self::SliderStep => ACT_PREVIEW_SLIDER_STEP,
            Self::StepperDec => ACT_PREVIEW_STEPPER_DEC,
            Self::StepperInc => ACT_PREVIEW_STEPPER_INC,
            Self::Textarea => ACT_PREVIEW_TEXTAREA,
            Self::SelectToggle => ACT_PREVIEW_SELECT_TOGGLE,
            Self::SelectDismiss => ACT_PREVIEW_SELECT_DISMISS,
            Self::SelectOpt(i) => ACT_PREVIEW_SELECT_OPT_BASE + i as ActionId,
            Self::SliderOpacity => ACT_PREVIEW_SLIDER_OPACITY,
            Self::Accordion(i) => ACT_PREVIEW_ACCORDION_BASE + i as ActionId,
            Self::OpenModal => ACT_PREVIEW_OPEN_MODAL,
            Self::ToastToggle => ACT_PREVIEW_TOAST_TOGGLE,
            Self::TooltipToggle => ACT_PREVIEW_TOOLTIP_TOGGLE,
            Self::TableRow(i) => ACT_PREVIEW_TABLE_ROW_BASE + i as ActionId,
            Self::CalPrev => ACT_PREVIEW_CAL_PREV,
            Self::CalNext => ACT_PREVIEW_CAL_NEXT,
            Self::CalDay(i) => ACT_PREVIEW_CAL_DAY_BASE + i as ActionId,
            Self::DateToggle => ACT_PREVIEW_DATE_TOGGLE,
            Self::ComboToggle => ACT_PREVIEW_COMBO_TOGGLE,
            Self::ComboOpt(i) => ACT_PREVIEW_COMBO_OPT_BASE + i as ActionId,
            Self::OpenAlertDialog => ACT_PREVIEW_OPEN_ALERT_DIALOG,
            Self::DropdownToggle => ACT_PREVIEW_DROPDOWN_TOGGLE,
            Self::ContextToggle => ACT_PREVIEW_CONTEXT_TOGGLE,
            Self::PopoverToggle => ACT_PREVIEW_POPOVER_TOGGLE,
            Self::HovercardToggle => ACT_PREVIEW_HOVERCARD_TOGGLE,
            Self::Menubar(i) => ACT_PREVIEW_MENUBAR_BASE + i as ActionId,
            Self::Navmenu(i) => ACT_PREVIEW_NAVMENU_BASE + i as ActionId,
            Self::CollapsibleToggle => ACT_PREVIEW_COLLAPSIBLE_TOGGLE,
            Self::PagePrev => ACT_PREVIEW_PAGE_PREV,
            Self::PageNext => ACT_PREVIEW_PAGE_NEXT,
            Self::Page(i) => ACT_PREVIEW_PAGE_BASE + i as ActionId,
            Self::ResizableStep => ACT_PREVIEW_RESIZABLE_STEP,
            Self::CarouselPrev => ACT_PREVIEW_CAROUSEL_PREV,
            Self::CarouselNext => ACT_PREVIEW_CAROUSEL_NEXT,
            Self::CarouselDot(i) => ACT_PREVIEW_CAROUSEL_DOT_BASE + i as ActionId,
            Self::CarouselScrub => ACT_PREVIEW_CAROUSEL_SCRUB,
            Self::CarouselLoopToggle => ACT_PREVIEW_CAROUSEL_LOOP_TOGGLE,
            Self::CarouselSizePrev => ACT_PREVIEW_CAROUSEL_SIZE_PREV,
            Self::CarouselSizeNext => ACT_PREVIEW_CAROUSEL_SIZE_NEXT,
            Self::CarouselSpacePrev => ACT_PREVIEW_CAROUSEL_SPACE_PREV,
            Self::CarouselSpaceNext => ACT_PREVIEW_CAROUSEL_SPACE_NEXT,
            Self::CarouselVertPrev => ACT_PREVIEW_CAROUSEL_VERT_PREV,
            Self::CarouselVertNext => ACT_PREVIEW_CAROUSEL_VERT_NEXT,
            Self::CarouselApiPrev => ACT_PREVIEW_CAROUSEL_API_PREV,
            Self::CarouselApiNext => ACT_PREVIEW_CAROUSEL_API_NEXT,
            Self::CarouselApiDot(i) => ACT_PREVIEW_CAROUSEL_API_DOT_BASE + i as ActionId,
            Self::CarouselAutoPrev => ACT_PREVIEW_CAROUSEL_AUTO_PREV,
            Self::CarouselAutoNext => ACT_PREVIEW_CAROUSEL_AUTO_NEXT,
            Self::CarouselAutoToggle => ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE,
            Self::CarouselRtlPrev => ACT_PREVIEW_CAROUSEL_RTL_PREV,
            Self::CarouselRtlNext => ACT_PREVIEW_CAROUSEL_RTL_NEXT,
            Self::ChartToggle => ACT_PREVIEW_CHART_TOGGLE,
            Self::TableSort(i) => ACT_PREVIEW_TABLE_SORT_BASE + i as ActionId,
            Self::TableToggleAll => ACT_PREVIEW_TABLE_TOGGLE_ALL,
            Self::TableFilter(i) => ACT_PREVIEW_TABLE_FILTER_BASE + i as ActionId,
            Self::TablePagePrev => ACT_PREVIEW_TABLE_PAGE_PREV,
            Self::TablePageNext => ACT_PREVIEW_TABLE_PAGE_NEXT,
            Self::TableCompact => ACT_PREVIEW_TABLE_COMPACT,
            Self::ChartSelect(i) => ACT_PREVIEW_CHART_SELECT_BASE + i as ActionId,
            Self::ChartSeries(i) => ACT_PREVIEW_CHART_SERIES_BASE + i as ActionId,
            Self::ChartHoriz(i) => ACT_PREVIEW_CHART_HORIZ_BASE + i as ActionId,
            Self::SidebarCollapse => ACT_PREVIEW_SIDEBAR_COLLAPSE,
            Self::SidebarExpandChild => ACT_PREVIEW_SIDEBAR_EXPAND_CHILD,
            Self::SidebarSub(i) => ACT_PREVIEW_SIDEBAR_SUB_BASE + i as ActionId,
            Self::ChartPattern(i) => ACT_PREVIEW_CHART_PATTERN_BASE + i as ActionId,
            Self::ChartPie(i) => ACT_PREVIEW_CHART_PIE_BASE + i as ActionId,
            Self::AnimateReplay => ACT_PREVIEW_ANIMATE_REPLAY,
            Self::AnimatePreset(i) => ACT_PREVIEW_ANIMATE_PRESET_BASE + i as ActionId,
            Self::OpenSheet => ACT_PREVIEW_OPEN_SHEET,
            Self::SheetSide(i) => ACT_PREVIEW_SHEET_SIDE_BASE + i as ActionId,
            Self::CodeCopy => ACT_PREVIEW_CODE_COPY,
            Self::TreeToggle(i) => ACT_PREVIEW_TREE_TOGGLE_BASE + i as ActionId,
            Self::TreeSelect(i) => ACT_PREVIEW_TREE_SELECT_BASE + i as ActionId,
            Self::Steps(i) => ACT_PREVIEW_STEPS_BASE + i as ActionId,
            Self::StepsOrient => ACT_PREVIEW_STEPS_ORIENT,
            Self::Rating(i) => ACT_PREVIEW_RATING_BASE + i as ActionId,
            Self::Color(i) => ACT_PREVIEW_COLOR_BASE + i as ActionId,
            Self::MeterStep => ACT_PREVIEW_METER_STEP,
            Self::MeterSegments => ACT_PREVIEW_METER_SEGMENTS,
            Self::ChipToggle(i) => ACT_PREVIEW_CHIP_TOGGLE_BASE + i as ActionId,
            Self::MultiselectOpt(i) => ACT_PREVIEW_MULTISELECT_OPT_BASE + i as ActionId,
            Self::SonnerDismiss(i) => ACT_PREVIEW_SONNER_DISMISS_BASE + i as ActionId,
            Self::SonnerReset => ACT_PREVIEW_SONNER_RESET,
            Self::ItabsSelect(i) => ACT_PREVIEW_ITABS_SELECT_BASE + i as ActionId,
            Self::ItabsClose(i) => ACT_PREVIEW_ITABS_CLOSE_BASE + i as ActionId,
            Self::ItabsVariant(i) => ACT_PREVIEW_ITABS_VARIANT_BASE + i as ActionId,
            Self::ItabsReset => ACT_PREVIEW_ITABS_RESET,
            Self::MdialogOpen => ACT_PREVIEW_MDIALOG_OPEN,
            Self::MdialogSize(i) => ACT_PREVIEW_MDIALOG_SIZE_BASE + i as ActionId,
            Self::MdialogTone(i) => ACT_PREVIEW_MDIALOG_TONE_BASE + i as ActionId,
            Self::MdialogScrimToggle => ACT_PREVIEW_MDIALOG_SCRIM_TOGGLE,
            Self::TypesetPreset(i) => ACT_PREVIEW_TYPESET_PRESET_BASE + i as ActionId,
            Self::TypesetOpenBuilder => ACT_PREVIEW_TYPESET_OPEN_BUILDER,
            Self::AvatarOpen(i) => ACT_PREVIEW_AVATAR_OPEN_BASE + i as ActionId,
            Self::AvatarClosePopup => ACT_PREVIEW_AVATAR_CLOSE_POPUP,
            Self::AvatarPopupToggle => ACT_PREVIEW_AVATAR_POPUP_TOGGLE,
            Self::AvatarDisabledToggle => ACT_PREVIEW_AVATAR_DISABLED_TOGGLE,
            Self::AvatarImageToggle => ACT_PREVIEW_AVATAR_IMAGE_TOGGLE,
            Self::AvatarShapeToggle => ACT_PREVIEW_AVATAR_SHAPE_TOGGLE,
            Self::AvatarSize(i) => ACT_PREVIEW_AVATAR_SIZE_BASE + i as ActionId,
            Self::AvatarBadgeCycle => ACT_PREVIEW_AVATAR_BADGE_CYCLE,
            Self::AvatarRingToggle => ACT_PREVIEW_AVATAR_RING_TOGGLE,
            Self::AvatarTintCycle => ACT_PREVIEW_AVATAR_TINT_CYCLE,
            Self::AvatarDropdownToggle => ACT_PREVIEW_AVATAR_DROPDOWN_TOGGLE,
            Self::AvatarDropdownItem(i) => ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE + i as ActionId,
            Self::TooltipHoverDemo => ACT_PREVIEW_TOOLTIP_HOVER_DEMO,
            Self::TooltipHoverTop => ACT_PREVIEW_TOOLTIP_HOVER_TOP,
            Self::TooltipHoverRight => ACT_PREVIEW_TOOLTIP_HOVER_RIGHT,
            Self::TooltipHoverBottom => ACT_PREVIEW_TOOLTIP_HOVER_BOTTOM,
            Self::TooltipHoverLeft => ACT_PREVIEW_TOOLTIP_HOVER_LEFT,
            Self::TooltipHoverKbd1 => ACT_PREVIEW_TOOLTIP_HOVER_KBD_1,
            Self::TooltipHoverKbd2 => ACT_PREVIEW_TOOLTIP_HOVER_KBD_2,
            Self::TooltipHoverKbd3 => ACT_PREVIEW_TOOLTIP_HOVER_KBD_3,
            Self::TooltipHoverDisabled => ACT_PREVIEW_TOOLTIP_HOVER_DISABLED,
            Self::TooltipHoverRtl1 => ACT_PREVIEW_TOOLTIP_HOVER_RTL_1,
            Self::TooltipHoverRtl2 => ACT_PREVIEW_TOOLTIP_HOVER_RTL_2,
            Self::TooltipHoverRtl3 => ACT_PREVIEW_TOOLTIP_HOVER_RTL_3,
            Self::TooltipSide(i) => ACT_PREVIEW_TOOLTIP_SIDE_BASE + i as ActionId,
            Self::TooltipArrowToggle => ACT_PREVIEW_TOOLTIP_ARROW_TOGGLE,
            Self::TooltipPinToggle => ACT_PREVIEW_TOOLTIP_PIN_TOGGLE,
            Self::TableColVis(i) => ACT_PREVIEW_TABLE_COL_VIS_BASE + i as ActionId,
            Self::TableColLeft(i) => ACT_PREVIEW_TABLE_COL_LEFT_BASE + i as ActionId,
            Self::TableColRight(i) => ACT_PREVIEW_TABLE_COL_RIGHT_BASE + i as ActionId,
            Self::TableRowUp(i) => ACT_PREVIEW_TABLE_ROW_UP_BASE + i as ActionId,
            Self::TableRowDown(i) => ACT_PREVIEW_TABLE_ROW_DOWN_BASE + i as ActionId,
            Self::TableRowAction(i) => ACT_PREVIEW_TABLE_ROW_ACTION_BASE + i as ActionId,
            Self::TableRowActionCopy => ACT_PREVIEW_TABLE_ROW_ACTION_COPY,
            Self::TableRowActionView => ACT_PREVIEW_TABLE_ROW_ACTION_VIEW,
            Self::TableRowActionClose => ACT_PREVIEW_TABLE_ROW_ACTION_CLOSE,
            Self::TableStickyMode => ACT_PREVIEW_TABLE_STICKY_MODE,
            Self::TablePageSize(i) => ACT_PREVIEW_TABLE_PAGE_SIZE_BASE + i as ActionId,
            Self::TableReset => ACT_PREVIEW_TABLE_RESET,
            Self::TableColsMenu => ACT_PREVIEW_TABLE_COLS_MENU,
            Self::TableRowDrag => ACT_PREVIEW_TABLE_ROW_DRAG,
            Self::TableColDrag => ACT_PREVIEW_TABLE_COL_DRAG,
            Self::TableExRowDrag => ACT_PREVIEW_TABLE_EX_ROW_DRAG,
            Self::TableExColDrag => ACT_PREVIEW_TABLE_EX_COL_DRAG,
            Self::TableRowQuickCopy(i) => ACT_PREVIEW_TABLE_ROW_QUICK_COPY_BASE + i as ActionId,
            Self::DialogPreset(i) => ACT_PREVIEW_DIALOG_PRESET_BASE + i as ActionId,
            Self::DialogClose => ACT_PREVIEW_DIALOG_CLOSE,
            Self::ShadcnDrawerOpen => ACT_PREVIEW_SHADCN_DRAWER_OPEN,
            Self::ShadcnDrawerClose => ACT_PREVIEW_SHADCN_DRAWER_CLOSE,
            Self::ShadcnDrawerDir(i) => ACT_PREVIEW_SHADCN_DRAWER_DIR_BASE + i as ActionId,
            Self::ShadcnDrawerHandle => ACT_PREVIEW_SHADCN_DRAWER_HANDLE,
            Self::ShadcnDrawerModal => ACT_PREVIEW_SHADCN_DRAWER_MODAL,
            Self::ShadcnDrawerLock => ACT_PREVIEW_SHADCN_DRAWER_LOCK,
            Self::ShadcnDrawerNestedOpen => ACT_PREVIEW_SHADCN_DRAWER_NESTED_OPEN,
            Self::ShadcnDrawerNestedClose => ACT_PREVIEW_SHADCN_DRAWER_NESTED_CLOSE,
            Self::ShadcnDrawerSnapToggle => ACT_PREVIEW_SHADCN_DRAWER_SNAP_TOGGLE,
            Self::ShadcnDrawerSnap(i) => ACT_PREVIEW_SHADCN_DRAWER_SNAP_BASE + i as ActionId,
            Self::ShadcnDrawerGoalDec => ACT_PREVIEW_SHADCN_DRAWER_GOAL_DEC,
            Self::ShadcnDrawerGoalInc => ACT_PREVIEW_SHADCN_DRAWER_GOAL_INC,
            Self::ShadcnDrawerOpenNestedDemo => ACT_PREVIEW_SHADCN_DRAWER_OPEN_NESTED_DEMO,
            Self::TreemapPattern(i) => ACT_PREVIEW_TREEMAP_PATTERN_BASE + i as ActionId,
            Self::TreemapReplay => ACT_PREVIEW_TREEMAP_REPLAY,
            Self::SearchFocus => ACT_COMP_SEARCH_FOCUS,
            Self::SearchClear => ACT_COMP_SEARCH_CLEAR,
            Self::CatAll => ACT_COMP_CAT_ALL,
            Self::Cat(i) => ACT_COMP_CAT_BASE + i as ActionId,
            Self::DpPreset(i) => ACT_PREVIEW_DP_PRESET_BASE + i as ActionId,
            Self::DpClear => ACT_PREVIEW_DP_CLEAR,
        }
    }
}
